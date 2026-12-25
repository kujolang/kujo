//! Direct OS pipes provide backpressure. Only stderr and the final stdout
//! cross into the parent. A partial startup owns exactly the children started.
use super::*;
use crate::interpreter::{capabilities::NativeCapability, Interpreter};
use std::path::Path;
use std::thread::JoinHandle;

type Drain = JoinHandle<Result<(Vec<u8>, bool), String>>;

struct Stage {
    child: Child,
    #[cfg(windows)]
    job: command_job::CommandJob,
}

#[derive(Default)]
struct Pipeline {
    stages: Vec<Stage>,
    drains: Vec<Drain>,
    stop: Arc<AtomicBool>,
    complete: bool,
}

impl Pipeline {
    fn terminate(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        for stage in &mut self.stages {
            #[cfg(windows)]
            if stage.job.terminate().is_err() {
                let _ = stage.child.kill();
            }
            #[cfg(not(windows))]
            terminate_process_tree(&mut stage.child);
        }
        for stage in &mut self.stages {
            let _ = stage.child.wait();
        }
        self.complete = true;
    }

    fn drain(
        &mut self,
        mut reader: impl Read + Send + 'static + PipeReader,
        options: &ProcessExecOptions,
        mut file: Option<File>,
    ) -> Result<(), Value> {
        let limit = options.max_output_bytes;
        let secrets = options.redact_values.clone();
        let stop = self.stop.clone();
        let handle = thread::Builder::new()
            .spawn(move || {
                collect_stream_with_limit(
                    |buf| read_process_pipe(&mut reader, buf, &stop),
                    limit,
                    "pipeline",
                    None,
                    None,
                    secrets,
                    stop.clone(),
                    file.as_mut(),
                )
            })
            .map_err(|e| error_object(format!("pipeline drain: {e}")))?;
        self.drains.push(handle);
        Ok(())
    }
}

#[cfg(not(unix))]
use std::marker::Unpin as PipeReader;
#[cfg(unix)]
use std::os::fd::AsFd as PipeReader;

impl Drop for Pipeline {
    fn drop(&mut self) {
        if !self.complete {
            self.terminate();
        }
        for handle in self.drains.drain(..) {
            let _ = handle.join();
        }
    }
}

fn fields<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::Dict(Arc::new(items.into_iter().map(|(k, v)| (k.into(), v)).collect()))
}

pub(crate) fn run(interp: &Interpreter, args: &[Value]) -> Result<Value, Value> {
    let Some(Value::Array(commands)) = args.first() else {
        return Err(error_object("pipe_bytes expects an array of argv arrays"));
    };
    if !(1..=32).contains(&commands.len()) {
        return Err(error_object("pipe_bytes expects 1..32 stages"));
    }
    let commands = commands
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let argv = parse_string_list(value, &format!("stage {i}"))?;
            if argv.first().is_none_or(String::is_empty) || argv.iter().any(|s| s.contains('\0')) {
                return Err(error_object(format!("invalid argv at stage {i}")));
            }
            Ok(argv)
        })
        .collect::<Result<Vec<_>, Value>>()?;
    let mut options = parse_process_options(args.get(1))?;
    if options.stream_channel.is_some() || options.stream_stderr_path.is_some() {
        return Err(error_object("pipe_bytes supports stream_stdout_path only"));
    }
    if options.cancel_file.is_some() {
        interp.require_capability(NativeCapability::FilesystemRead, "pipe_bytes")?;
    }
    let mut sink = if let Some(path) = &options.stream_stdout_path {
        interp.require_capability(NativeCapability::FilesystemWrite, "pipe_bytes")?;
        let path = Path::new(path);
        if path.exists() {
            return Err(error_object("pipeline destination exists"));
        }
        Some(
            tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
                .map_err(|e| error_object(format!("pipeline destination: {e}")))?,
        )
    } else {
        None
    };
    if options.redact_values.len() > 128
        || options.redact_values.iter().map(String::len).sum::<usize>() > 65536
    {
        return Err(error_object("pipeline redaction exceeds 128 strings or 65536 bytes"));
    }
    if options.max_output_bytes * (commands.len() + 1) > 64 * 1024 * 1024 {
        return Err(error_object("pipeline captures exceed 64 MiB total"));
    }
    install_process_signal_handler();
    let start = Instant::now();
    let mut pipeline = Pipeline::default();
    let mut input = match options.stdin_bytes.take() {
        Some(bytes) => {
            let mut spool =
                tempfile::NamedTempFile::new().map_err(|e| error_object(e.to_string()))?;
            spool.write_all(&bytes).map_err(|e| error_object(e.to_string()))?;
            let file =
                reopen_stdin_spool_read_only(&spool).map_err(|e| error_object(e.to_string()))?;
            spool.close().map_err(|e| error_object(e.to_string()))?;
            Stdio::from(file)
        }
        None => Stdio::null(),
    };
    let mut cancelled = false;
    let mut timed_out = false;
    let interrupted = || {
        process_cancel_signal().is_some()
            || options.cancel_file.as_ref().is_some_and(|p| Path::new(p).exists())
    };
    let expired = || start.elapsed() >= Duration::from_millis(options.timeout_ms);
    for (i, argv) in commands.iter().enumerate() {
        if interrupted() || expired() {
            return Err(error_object(format!("pipeline cancelled or timed out before stage {i}")));
        }
        let mut command = Command::new(&argv[0]);
        command.args(&argv[1..]).stdin(input).stdout(Stdio::piped()).stderr(Stdio::piped());
        apply_env_policy(&mut command, &options);
        if let Some(cwd) = &options.cwd {
            command.current_dir(cwd);
        }
        let spawn_error =
            |e: std::io::Error| error_object(format!("pipeline stage {i} failed to start: {e}"));
        #[cfg(windows)]
        let (child, job) = command_job::CommandJob::spawn(&mut command).map_err(spawn_error)?;
        #[cfg(unix)]
        let child = spawn_session(command).map_err(spawn_error)?;
        #[cfg(not(any(unix, windows)))]
        let child = command.spawn().map_err(spawn_error)?;
        pipeline.stages.push(Stage {
            child,
            #[cfg(windows)]
            job,
        });
        let (stdout, stderr) = take_output(&mut pipeline.stages[i].child);
        let (Some(stdout), Some(stderr)) = (stdout, stderr) else {
            return Err(error_object(format!("pipeline stage {i} missing output pipes")));
        };
        pipeline.drain(stderr, &options, None)?;
        if i + 1 == commands.len() {
            let writer = sink
                .as_mut()
                .map(|f| f.as_file().try_clone())
                .transpose()
                .map_err(|e| error_object(e.to_string()))?;
            pipeline.drain(stdout, &options, writer)?;
            break;
        }
        input = stdout.into();
    }

    loop {
        let mut done = pipeline.drains.iter().all(JoinHandle::is_finished);
        for (i, stage) in pipeline.stages.iter_mut().enumerate() {
            done &= stage
                .child
                .try_wait()
                .map_err(|e| error_object(format!("pipeline stage {i}: {e}")))?
                .is_some();
        }
        if done {
            pipeline.complete = true;
            break;
        }
        cancelled = interrupted();
        timed_out = !cancelled && expired();
        if cancelled || timed_out {
            pipeline.terminate();
            break;
        }
        thread::sleep(Duration::from_millis(PROCESS_POLL_INTERVAL_MS));
    }
    let mut streams = Vec::new();
    for (i, handle) in pipeline.drains.drain(..).enumerate() {
        streams.push(
            handle
                .join()
                .map_err(|_| error_object("pipeline drain panicked"))?
                .map_err(|e| error_object(format!("pipeline stream {i}: {e}")))?,
        );
    }
    let (stdout, truncated) = streams.pop().unwrap();
    let mut stages = Vec::new();
    let mut success = !timed_out && !cancelled;
    for (stage, (stderr, cut)) in pipeline.stages.iter_mut().zip(streams) {
        let status = stage.child.wait().map_err(|e| error_object(e.to_string()))?;
        success &= status.success();
        stages.push(fields([
            ("exitcode", Value::Int(status.code().unwrap_or(-1) as i64)),
            ("success", Value::Bool(status.success())),
            ("stderr", Value::bytes(stderr)),
            ("stderr_truncated", Value::Bool(cut)),
        ]));
    }
    if success {
        if let (Some(file), Some(path)) = (sink.take(), &options.stream_stdout_path) {
            file.persist_noclobber(path)
                .map_err(|e| error_object(format!("pipeline publish: {e}")))?;
        }
    }
    Ok(fields([
        ("success", Value::Bool(success)),
        ("stages", Value::Array(Arc::new(stages))),
        ("timed_out", Value::Bool(timed_out)),
        ("cancelled", Value::Bool(cancelled)),
        ("stdout", Value::bytes(stdout)),
        ("stdout_truncated", Value::Bool(truncated)),
    ]))
}
