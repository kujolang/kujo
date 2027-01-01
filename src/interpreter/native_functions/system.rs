#[cfg(windows)]
#[path = "process_job_windows.rs"]
pub(crate) mod command_job;
pub(crate) mod pipeline;

// File: src/interpreter/native_functions/system.rs
//
// System-related native functions (env vars, time, etc.)

use crate::builtins;
use crate::interpreter::{DictMap, Value};
use crate::runtime_limits;
#[cfg(unix)]
use process_wrap::std::{ChildWrapper, CommandWrap, ProcessSession};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
#[cfg(unix)]
use std::os::fd::AsFd;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
#[cfg(not(unix))]
use std::process::Child;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::mpsc::{SyncSender, TrySendError};
use std::sync::{Arc, Once};
use std::thread;
use std::time::{Duration, Instant};

const DEFAULT_PROCESS_TIMEOUT_MS: u64 = 30_000;
const DEFAULT_PROCESS_MAX_OUTPUT_BYTES: usize = 1024 * 1024;
const MAX_PROCESS_MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_PROCESS_STDIN_BYTES: usize = runtime_limits::MAX_FILE_IO_BYTES;
const PROCESS_POLL_INTERVAL_MS: u64 = 10;

#[derive(Clone)]
struct ProcessExecOptions {
    cwd: Option<String>,
    timeout_ms: u64,
    max_output_bytes: usize,
    inherit_env: bool,
    env_allow: Option<Vec<String>>,
    env_deny: Vec<String>,
    env: HashMap<String, String>,
    stream_channel: Option<SyncSender<Value>>,
    stream_stdout_path: Option<String>,
    stream_stderr_path: Option<String>,
    redact_values: Vec<String>,
    cancel_file: Option<String>,
    stdin_bytes: Option<Vec<u8>>,
}

impl Default for ProcessExecOptions {
    fn default() -> Self {
        Self {
            cwd: None,
            timeout_ms: DEFAULT_PROCESS_TIMEOUT_MS,
            max_output_bytes: DEFAULT_PROCESS_MAX_OUTPUT_BYTES,
            inherit_env: true,
            env_allow: None,
            env_deny: Vec::new(),
            env: HashMap::new(),
            stream_channel: None,
            stream_stdout_path: None,
            stream_stderr_path: None,
            redact_values: Vec::new(),
            cancel_file: None,
            stdin_bytes: None,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ProcessExecutionResult {
    pub(crate) exit_code: Option<i32>,
    pub(crate) success: bool,
    pub(crate) timed_out: bool,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: Vec<u8>,
    pub(crate) stdout_truncated: bool,
    pub(crate) stderr_truncated: bool,
    pub(crate) cancelled: bool,
}

static PROCESS_CANCEL_SIGNAL: AtomicI32 = AtomicI32::new(0);
static PROCESS_SIGNAL_HANDLER: Once = Once::new();

pub(crate) fn process_cancel_signal() -> Option<i32> {
    let signal = PROCESS_CANCEL_SIGNAL.load(Ordering::SeqCst);
    (signal != 0).then_some(signal)
}

#[cfg(unix)]
pub(crate) fn register_shutdown_signals(target: &'static AtomicI32) {
    use channel_sender::{generic::Sender, SendError};
    use signal_handler::register::{RegisterType, Registers};

    // The sender runs in signal context. Keep it to one lock-free atomic
    // operation so even two signals before the next poll retain the first.
    #[derive(Clone)]
    struct FirstSignal {
        target: &'static AtomicI32,
        signal: i32,
    }
    impl Sender<RegisterType> for FirstSignal {
        fn send(&self, _: RegisterType) -> Result<(), SendError<RegisterType>> {
            let _ =
                self.target.compare_exchange(0, self.signal, Ordering::SeqCst, Ordering::SeqCst);
            Ok(())
        }
    }

    for signal in [libc::SIGINT, libc::SIGTERM] {
        let mut signals = Registers::new();
        signals.insert(RegisterType::WaitForStop, vec![signal]);
        let _ = signals.register(FirstSignal { target, signal });
    }
}

pub(crate) fn install_process_signal_handler() {
    PROCESS_SIGNAL_HANDLER.call_once(|| {
        #[cfg(unix)]
        register_shutdown_signals(&PROCESS_CANCEL_SIGNAL);
    });
}

fn error_object(message: impl Into<String>) -> Value {
    Value::ErrorObject { message: message.into(), stack: Vec::new(), line: None, cause: None }
}

fn value_type_name(value: &Value) -> &'static str {
    match value {
        Value::Int(_) => "int",
        Value::Float(_) => "float",
        Value::Str(_) => "string",
        Value::Bool(_) => "bool",
        Value::Array(_) => "array",
        Value::Dict(_) | Value::FixedDict { .. } => "dict",
        Value::Null => "null",
        _ => "value",
    }
}

fn dict_entries(value: &Value) -> Option<Vec<(String, Value)>> {
    match value {
        Value::Dict(map) => {
            Some(map.iter().map(|(key, value)| (key.as_ref().to_string(), value.clone())).collect())
        }
        Value::FixedDict { keys, values } => Some(
            keys.iter()
                .zip(values.iter())
                .map(|(key, value)| (key.as_ref().to_string(), value.clone()))
                .collect(),
        ),
        _ => None,
    }
}

fn parse_string_list(value: &Value, field_name: &str) -> Result<Vec<String>, Value> {
    let Value::Array(items) = value else {
        return Err(Value::Error(format!(
            "{} must be an array of strings, got {}",
            field_name,
            value_type_name(value)
        )));
    };

    let mut parsed = Vec::with_capacity(items.len());
    for item in items.iter() {
        let Value::Str(text) = item else {
            return Err(Value::Error(format!("{} must be an array of strings", field_name)));
        };
        parsed.push(text.as_ref().to_string());
    }

    Ok(parsed)
}

fn parse_string_dict(value: &Value, field_name: &str) -> Result<HashMap<String, String>, Value> {
    let Some(entries) = dict_entries(value) else {
        return Err(Value::Error(format!(
            "{} must be a dict of string keys and values",
            field_name
        )));
    };

    let mut parsed = HashMap::new();
    for (key, value) in entries {
        match value {
            Value::Str(text) => {
                parsed.insert(key, text.as_ref().to_string());
            }
            _ => {
                return Err(Value::Error(format!(
                    "{} must contain only string values",
                    field_name
                )));
            }
        }
    }

    Ok(parsed)
}

fn parse_stream_channel(value: &Value) -> Result<SyncSender<Value>, Value> {
    let Value::Channel(channel) = value else {
        return Err(Value::Error("stream_channel must be a channel".to_string()));
    };
    channel.lock().map(|guard| guard.0.clone()).map_err(|_| {
        Value::Error("stream_channel is unavailable because its channel is poisoned".to_string())
    })
}

fn parse_positive_u64(value: &Value, field_name: &str) -> Result<u64, Value> {
    match value {
        Value::Int(number) if *number > 0 => Ok(*number as u64),
        Value::Float(number) if number.is_finite() && *number > 0.0 => Ok(*number as u64),
        _ => Err(Value::Error(format!("{} must be a positive number", field_name))),
    }
}

fn validate_shell_command_text(command_text: &str, surface: &str) -> Result<(), Value> {
    if command_text.trim().is_empty() {
        return Err(Value::Error(format!(
            "{} command must not be empty; use spawn_process([...]) for structured argv execution",
            surface
        )));
    }

    if command_text.contains('\0') {
        return Err(Value::Error(format!("{} command contains NUL byte", surface)));
    }

    if command_text.contains('\n') || command_text.contains('\r') {
        return Err(Value::Error(format!(
            "{} command contains newline; use spawn_process([...]) for structured argv execution",
            surface
        )));
    }

    Ok(())
}

fn parse_process_options(options: Option<&Value>) -> Result<ProcessExecOptions, Value> {
    let Some(options_value) = options else {
        return Ok(ProcessExecOptions::default());
    };

    let Some(entries) = dict_entries(options_value) else {
        return Err(Value::Error("process options must be provided as a dict".to_string()));
    };

    let mut options = ProcessExecOptions::default();

    for (key, value) in entries {
        match key.as_str() {
            "cwd" => {
                let Value::Str(path) = value else {
                    return Err(Value::Error("cwd must be a string".to_string()));
                };
                if path.is_empty() {
                    return Err(Value::Error("cwd must not be empty".to_string()));
                }
                options.cwd = Some(path.as_ref().clone());
            }
            "timeout_ms" => {
                options.timeout_ms = parse_positive_u64(&value, "timeout_ms")?;
            }
            "max_output_bytes" => {
                let parsed = parse_positive_u64(&value, "max_output_bytes")? as usize;
                if parsed > MAX_PROCESS_MAX_OUTPUT_BYTES {
                    return Err(Value::Error(format!(
                        "max_output_bytes exceeds the maximum supported size ({})",
                        MAX_PROCESS_MAX_OUTPUT_BYTES
                    )));
                }
                options.max_output_bytes = parsed;
            }
            "inherit_env" => match value {
                Value::Bool(flag) => options.inherit_env = flag,
                _ => {
                    return Err(Value::Error("inherit_env must be a boolean".to_string()));
                }
            },
            "env_allow" => {
                options.env_allow = Some(parse_string_list(&value, "env_allow")?);
            }
            "env_deny" => {
                options.env_deny = parse_string_list(&value, "env_deny")?;
            }
            "env" => {
                options.env = parse_string_dict(&value, "env")?;
            }
            "stream_channel" => {
                options.stream_channel = Some(parse_stream_channel(&value)?);
            }
            "stream_stdout_path" | "stream_stderr_path" | "cancel_file" => {
                let Value::Str(path) = value else {
                    return Err(Value::Error(format!("{} must be a string", key)));
                };
                if path.is_empty() {
                    return Err(Value::Error(format!("{} must not be empty", key)));
                }
                match key.as_str() {
                    "stream_stdout_path" => {
                        options.stream_stdout_path = Some(path.as_ref().clone())
                    }
                    "stream_stderr_path" => {
                        options.stream_stderr_path = Some(path.as_ref().clone())
                    }
                    "cancel_file" => options.cancel_file = Some(path.as_ref().clone()),
                    _ => unreachable!(),
                }
            }
            "redact_values" => {
                options.redact_values = parse_string_list(&value, "redact_values")?
                    .into_iter()
                    .filter(|value| !value.is_empty())
                    .collect();
            }
            "stdin" => {
                let bytes = match value {
                    Value::Str(text) => text.as_bytes().to_vec(),
                    Value::Bytes(bytes) => bytes.to_vec(),
                    _ => {
                        return Err(Value::Error("stdin must be a string or bytes".to_string()));
                    }
                };
                if bytes.len() > MAX_PROCESS_STDIN_BYTES {
                    return Err(Value::Error(format!(
                        "stdin exceeds the maximum supported size ({})",
                        MAX_PROCESS_STDIN_BYTES
                    )));
                }
                options.stdin_bytes = Some(bytes);
            }
            _ => {
                return Err(Value::Error(format!(
                    "unsupported process option '{}'; supported options are cwd, timeout_ms, max_output_bytes, inherit_env, env_allow, env_deny, env, stream_channel, stream_stdout_path, stream_stderr_path, redact_values, cancel_file, stdin",
                    key
                )));
            }
        }
    }

    Ok(options)
}

fn apply_env_policy(command: &mut Command, options: &ProcessExecOptions) {
    match &options.env_allow {
        Some(allow_list) => {
            command.env_clear();
            for key in allow_list {
                if let Some(value) = std::env::var_os(key) {
                    command.env(key, value);
                }
            }
        }
        None if !options.inherit_env => {
            command.env_clear();
        }
        None => {}
    }

    for key in &options.env_deny {
        command.env_remove(key);
    }

    for (key, value) in &options.env {
        command.env(key, value);
    }
}

struct StreamingRedactor {
    secrets: Vec<Vec<u8>>,
    pending: Vec<u8>,
}

impl StreamingRedactor {
    fn new(values: &[String]) -> Self {
        let mut secrets: Vec<Vec<u8>> = values
            .iter()
            .filter(|value| !value.is_empty())
            .map(|value| value.as_bytes().to_vec())
            .collect();
        secrets.sort_by_key(|value| std::cmp::Reverse(value.len()));
        Self { secrets, pending: Vec::new() }
    }

    fn push(&mut self, bytes: &[u8]) -> Vec<u8> {
        if self.secrets.is_empty() {
            return bytes.to_vec();
        }
        self.pending.extend_from_slice(bytes);
        self.drain_ready(false)
    }

    fn drain_ready(&mut self, finishing: bool) -> Vec<u8> {
        let mut output = Vec::new();
        let mut cursor = 0usize;
        while cursor < self.pending.len() {
            let remaining = &self.pending[cursor..];
            let has_incomplete_match = !finishing
                && self
                    .secrets
                    .iter()
                    .any(|secret| remaining.len() < secret.len() && secret.starts_with(remaining));
            if has_incomplete_match {
                break;
            }
            if let Some(secret) = self.secrets.iter().find(|secret| remaining.starts_with(secret)) {
                output.extend_from_slice(b"[REDACTED]");
                cursor += secret.len();
            } else {
                output.push(remaining[0]);
                cursor += 1;
            }
        }
        self.pending.drain(..cursor);

        if !finishing {
            if let Err(error) = std::str::from_utf8(&output) {
                if error.error_len().is_none() {
                    let incomplete = output.split_off(error.valid_up_to());
                    self.pending.splice(0..0, incomplete);
                }
            }
        }
        output
    }

    fn finish(&mut self) -> Vec<u8> {
        self.drain_ready(true)
    }
}

struct StreamSink {
    sender: Option<SyncSender<Value>>,
    file: Option<File>,
    stream_name: &'static str,
    max_output_bytes: usize,
    emitted_bytes: usize,
    sequence: u64,
    truncated: bool,
    cancel_flag: Arc<AtomicBool>,
}

impl StreamSink {
    fn new(
        sender: Option<SyncSender<Value>>,
        file_path: Option<String>,
        stream_name: &'static str,
        max_output_bytes: usize,
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<Option<Self>, String> {
        if sender.is_none() && file_path.is_none() {
            return Ok(None);
        }
        let file = file_path
            .map(|path| {
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .map_err(|error| error.to_string())
            })
            .transpose()?;
        Ok(Some(Self {
            sender,
            file,
            stream_name,
            max_output_bytes,
            emitted_bytes: 0,
            sequence: 0,
            truncated: false,
            cancel_flag,
        }))
    }

    fn send_event(&mut self, event: Value) {
        let Some(sender) = self.sender.take() else {
            return;
        };
        let mut event = event;
        loop {
            match sender.try_send(event) {
                Ok(()) => {
                    self.sender = Some(sender);
                    return;
                }
                Err(TrySendError::Disconnected(_)) => return,
                Err(TrySendError::Full(next)) => {
                    if self.cancel_flag.load(Ordering::SeqCst) {
                        return;
                    }
                    event = next;
                    thread::sleep(Duration::from_millis(PROCESS_POLL_INTERVAL_MS));
                }
            }
        }
    }

    fn emit(&mut self, bytes: &[u8]) -> Result<(), String> {
        if bytes.is_empty() {
            return Ok(());
        }
        if self.emitted_bytes >= self.max_output_bytes {
            self.truncated = true;
            return Ok(());
        }
        let remaining = self.max_output_bytes - self.emitted_bytes;
        let length = remaining.min(bytes.len());
        if length < bytes.len() {
            self.truncated = true;
        }
        let payload = &bytes[..length];
        self.emitted_bytes += length;
        if let Some(file) = &mut self.file {
            file.write_all(payload).map_err(|error| error.to_string())?;
            file.flush().map_err(|error| error.to_string())?;
        }
        if self.sender.is_some() {
            let mut fields = HashMap::new();
            fields.insert("stream".to_string(), Value::Str(Arc::new(self.stream_name.to_string())));
            fields.insert(
                "data".to_string(),
                Value::Str(Arc::new(String::from_utf8_lossy(payload).to_string())),
            );
            fields.insert("sequence".to_string(), Value::Int(self.sequence as i64));
            fields.insert("eof".to_string(), Value::Bool(false));
            self.sequence += 1;
            self.send_event(Value::Struct {
                name: "ProcessStreamEvent".to_string(),
                fields: fields.into(),
            });
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<(), String> {
        if let Some(file) = &mut self.file {
            file.flush().map_err(|error| error.to_string())?;
        }
        if self.sender.is_some() {
            let mut fields = HashMap::new();
            fields.insert("stream".to_string(), Value::Str(Arc::new(self.stream_name.to_string())));
            fields.insert("data".to_string(), Value::Str(Arc::new(String::new())));
            fields.insert("sequence".to_string(), Value::Int(self.sequence as i64));
            fields.insert("eof".to_string(), Value::Bool(true));
            self.send_event(Value::Struct {
                name: "ProcessStreamEvent".to_string(),
                fields: fields.into(),
            });
        }
        Ok(())
    }
}

#[cfg(unix)]
fn read_process_pipe(
    reader: &mut (impl Read + AsFd),
    chunk: &mut [u8],
    cancelled: &AtomicBool,
) -> std::io::Result<usize> {
    use rustix::event::{poll, PollFd, PollFlags, Timespec};
    const PIPE_CANCEL_POLL: Timespec = Timespec { tv_sec: 0, tv_nsec: 50_000_000 };
    while !cancelled.load(Ordering::SeqCst) {
        if poll(&mut [PollFd::new(&*reader, PollFlags::IN)], Some(&PIPE_CANCEL_POLL))? != 0 {
            return reader.read(chunk);
        }
    }
    Ok(0)
}

#[cfg(not(unix))]
fn read_process_pipe(
    reader: &mut impl Read,
    chunk: &mut [u8],
    _cancelled: &AtomicBool,
) -> std::io::Result<usize> {
    // On Windows the job owns all pipe writers and closes them when terminated.
    reader.read(chunk)
}

#[allow(clippy::too_many_arguments)]
fn collect_stream_with_limit(
    mut read: impl FnMut(&mut [u8]) -> std::io::Result<usize>,
    max_output_bytes: usize,
    stream_name: &'static str,
    stream_channel: Option<SyncSender<Value>>,
    stream_file_path: Option<String>,
    redact_values: Vec<String>,
    cancel_flag: Arc<AtomicBool>,
    mut full_output: Option<&mut File>,
) -> Result<(Vec<u8>, bool), String> {
    let mut collected = Vec::new();
    let mut truncated = false;
    let mut redactor = StreamingRedactor::new(&redact_values);
    let mut sink = StreamSink::new(
        stream_channel,
        stream_file_path,
        stream_name,
        max_output_bytes,
        cancel_flag,
    )?;
    let mut chunk = [0_u8; 8192];

    loop {
        let read_count = match read(&mut chunk) {
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.to_string()),
        };
        if 0 == read_count {
            break;
        }
        let bytes = &chunk[..read_count];
        let redacted;
        let output = if redactor.secrets.is_empty() {
            bytes
        } else {
            redacted = redactor.push(bytes);
            &redacted
        };
        if !output.is_empty() {
            if let Some(file) = &mut full_output {
                file.write_all(output).map_err(|e| e.to_string())?;
            }
            if let Some(sink) = &mut sink {
                sink.emit(output)?;
            }
            if collected.len() < max_output_bytes {
                let remaining = max_output_bytes - collected.len();
                let to_copy = remaining.min(output.len());
                collected.extend_from_slice(&output[..to_copy]);
                if to_copy < output.len() {
                    truncated = true;
                }
            } else {
                truncated = true;
            }
        }
    }

    let output = redactor.finish();
    if !output.is_empty() {
        if let Some(file) = &mut full_output {
            file.write_all(&output).map_err(|e| e.to_string())?;
        }
        if let Some(sink) = &mut sink {
            sink.emit(&output)?;
        }
        if collected.len() < max_output_bytes {
            let remaining = max_output_bytes - collected.len();
            let to_copy = remaining.min(output.len());
            collected.extend_from_slice(&output[..to_copy]);
            if to_copy < output.len() {
                truncated = true;
            }
        } else {
            truncated = true;
        }
    }
    if let Some(sink) = &mut sink {
        sink.finish()?;
        truncated |= sink.truncated;
    }

    Ok((collected, truncated))
}

fn render_command_for_error(program: &str, args: &[String]) -> String {
    if args.is_empty() {
        program.to_string()
    } else {
        format!("{} {}", program, args.join(" "))
    }
}

#[cfg(unix)]
type Child = Box<dyn ChildWrapper>;

#[cfg(unix)]
fn spawn_session(command: Command) -> std::io::Result<Child> {
    // Keep setsid isolation, but poll the leader and pipe drains independently.
    // Waiting on the entire group here would prevent the deadline loop running.
    Ok(CommandWrap::from(command).wrap(ProcessSession).spawn()?.into_inner())
}

fn take_output(
    child: &mut Child,
) -> (Option<std::process::ChildStdout>, Option<std::process::ChildStderr>) {
    #[cfg(unix)]
    {
        (child.stdout().take(), child.stderr().take())
    }
    #[cfg(not(unix))]
    {
        (child.stdout.take(), child.stderr.take())
    }
}

#[cfg(not(windows))]
fn terminate_process_tree(child: &mut Child) {
    #[cfg(unix)]
    {
        use rustix::process::{kill_process_group, Pid, Signal};
        if let Some(leader) = child.try_inner_child() {
            if kill_process_group(Pid::from_child(leader), Signal::KILL).is_ok() {
                return;
            }
        }
        // A leader that exited during pipe draining may already be reaped.
        // Signal a single PID only while it still belongs to our live child.
        if matches!(child.try_wait(), Ok(None)) {
            let _ = child.start_kill();
        }
    }
    #[cfg(not(unix))]
    let _ = child.kill();
}

#[cfg(unix)]
fn reopen_stdin_spool_read_only(spool: &tempfile::NamedTempFile) -> std::io::Result<File> {
    let reader = File::open(spool.path())?;
    let writer_metadata = spool.as_file().metadata()?;
    let reader_metadata = reader.metadata()?;
    if writer_metadata.dev() != reader_metadata.dev()
        || writer_metadata.ino() != reader_metadata.ino()
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "private stdin spool was replaced before reopening",
        ));
    }
    Ok(reader)
}

#[cfg(windows)]
fn reopen_stdin_spool_read_only(spool: &tempfile::NamedTempFile) -> std::io::Result<File> {
    use std::os::windows::io::AsHandle;
    use winx::file::{reopen_file, AccessMode, Flags, ShareMode};

    reopen_file(
        spool.as_file().as_handle(),
        AccessMode::FILE_GENERIC_READ,
        ShareMode::FILE_SHARE_DELETE | ShareMode::FILE_SHARE_READ | ShareMode::FILE_SHARE_WRITE,
        Flags::empty(),
    )
}

#[cfg(not(any(unix, windows)))]
fn reopen_stdin_spool_read_only(_spool: &tempfile::NamedTempFile) -> std::io::Result<File> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "process stdin spooling is supported only on Unix and Windows",
    ))
}

fn run_command_with_options(
    command: Command,
    options: &ProcessExecOptions,
    stdin_input: Option<Vec<u8>>,
    command_label: &str,
) -> Result<ProcessExecutionResult, Value> {
    run_command_with_spawn_error(
        command,
        options,
        stdin_input,
        command_label,
        Some(Duration::from_millis(options.timeout_ms)),
        |error| error_object(format!("Failed to spawn process '{}': {}", command_label, error)),
    )
}

pub(crate) fn run_workflow_process(
    command: Command,
    timeout: Option<Duration>,
    max_output_bytes: usize,
    command_label: &str,
) -> Result<ProcessExecutionResult, String> {
    let options = ProcessExecOptions { max_output_bytes, ..ProcessExecOptions::default() };
    run_command_with_spawn_error(command, &options, None, command_label, timeout, |error| {
        let action = if timeout.is_some() { "spawn" } else { "execute" };
        error_object(format!("Failed to {action} '{command_label}': {error}"))
    })
    .map_err(|error| match error {
        Value::ErrorObject { message, .. } => message,
        other => format!("{other:?}"),
    })
}

// Keep native callers' established spawn-error contracts without parsing text.
fn run_command_with_spawn_error(
    mut command: Command,
    options: &ProcessExecOptions,
    stdin_input: Option<Vec<u8>>,
    command_label: &str,
    timeout: Option<Duration>,
    spawn_error: impl FnOnce(std::io::Error) -> Value,
) -> Result<ProcessExecutionResult, Value> {
    install_process_signal_handler();
    apply_env_policy(&mut command, options);
    if let Some(cwd) = &options.cwd {
        command.current_dir(cwd);
    }

    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(input) = stdin_input {
        let mut spool = tempfile::NamedTempFile::new().map_err(|error| {
            error_object(format!(
                "Failed to create private stdin spool for '{}': {}",
                command_label, error
            ))
        })?;
        spool.write_all(&input).map_err(|error| {
            error_object(format!(
                "Failed to write private stdin spool for '{}': {}",
                command_label, error
            ))
        })?;
        let reader = reopen_stdin_spool_read_only(&spool).map_err(|error| {
            error_object(format!(
                "Failed to reopen private stdin spool read-only for '{}': {}",
                command_label, error
            ))
        })?;
        spool.close().map_err(|error| {
            error_object(format!(
                "Failed to unlink private stdin spool for '{}': {}",
                command_label, error
            ))
        })?;
        command.stdin(Stdio::from(reader));
    }

    #[cfg(windows)]
    let (mut child, job) = command_job::CommandJob::spawn(&mut command).map_err(spawn_error)?;
    #[cfg(unix)]
    let mut child = spawn_session(command).map_err(spawn_error)?;
    #[cfg(not(any(windows, unix)))]
    let mut child = command.spawn().map_err(spawn_error)?;

    let terminate = |child: &mut Child| -> Result<(), Value> {
        #[cfg(windows)]
        {
            let _ = child;
            job.terminate().map_err(|error| {
                error_object(format!(
                    "Failed to terminate process descendants '{}': {}",
                    command_label, error
                ))
            })?;
        }
        #[cfg(not(windows))]
        terminate_process_tree(child);
        Ok(())
    };

    let (stdout, stderr) = take_output(&mut child);
    let Some(mut stdout_reader) = stdout else {
        return Err(error_object(format!(
            "Failed to capture stdout for process '{}'",
            command_label
        )));
    };
    let Some(mut stderr_reader) = stderr else {
        return Err(error_object(format!(
            "Failed to capture stderr for process '{}'",
            command_label
        )));
    };

    let max_output_bytes = options.max_output_bytes;
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let stdout_handle = {
        let cancel_flag = cancel_flag.clone();
        let stream_channel = options.stream_channel.clone();
        let stream_file_path = options.stream_stdout_path.clone();
        let redact_values = options.redact_values.clone();
        thread::spawn(move || {
            collect_stream_with_limit(
                |chunk| read_process_pipe(&mut stdout_reader, chunk, &cancel_flag),
                max_output_bytes,
                "stdout",
                stream_channel,
                stream_file_path,
                redact_values,
                cancel_flag.clone(),
                None,
            )
        })
    };
    let stderr_handle = {
        let cancel_flag = cancel_flag.clone();
        let stream_channel = options.stream_channel.clone();
        let stream_file_path = options.stream_stderr_path.clone();
        let redact_values = options.redact_values.clone();
        thread::spawn(move || {
            collect_stream_with_limit(
                |chunk| read_process_pipe(&mut stderr_reader, chunk, &cancel_flag),
                max_output_bytes,
                "stderr",
                stream_channel,
                stream_file_path,
                redact_values,
                cancel_flag.clone(),
                None,
            )
        })
    };
    let start = Instant::now();
    let mut timed_out = false;
    let mut cancelled = false;

    let status = loop {
        match child.try_wait() {
            // A child can exit while descendants still own its pipe writers.
            // Keep cancellation and the deadline active until output is drained.
            Ok(Some(status)) if stdout_handle.is_finished() && stderr_handle.is_finished() => {
                break status;
            }
            Ok(_) => {
                let cancel_file_requested = options
                    .cancel_file
                    .as_ref()
                    .is_some_and(|path| std::path::Path::new(path).exists());
                if process_cancel_signal().is_some() || cancel_file_requested {
                    cancelled = true;
                    cancel_flag.store(true, Ordering::SeqCst);
                    terminate(&mut child)?;
                    match child.wait() {
                        Ok(status) => break status,
                        Err(error) => {
                            return Err(error_object(format!(
                                "Failed to terminate cancelled process '{}': {}",
                                command_label, error
                            )));
                        }
                    }
                }
                if timeout.is_some_and(|timeout| start.elapsed() >= timeout) {
                    timed_out = true;
                    cancel_flag.store(true, Ordering::SeqCst);
                    terminate(&mut child)?;
                    match child.wait() {
                        Ok(status) => break status,
                        Err(error) => {
                            return Err(error_object(format!(
                                "Failed to terminate timed-out process '{}': {}",
                                command_label, error
                            )));
                        }
                    }
                }

                thread::sleep(Duration::from_millis(PROCESS_POLL_INTERVAL_MS));
            }
            Err(error) => {
                return Err(error_object(format!(
                    "Failed while waiting for process '{}': {}",
                    command_label, error
                )));
            }
        }
    };

    let (stdout, stdout_truncated) = match stdout_handle.join() {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => {
            return Err(error_object(format!(
                "Failed to read stdout for process '{}': {}",
                command_label, error
            )));
        }
        Err(_) => {
            return Err(error_object(format!(
                "Failed to join stdout reader for process '{}'",
                command_label
            )));
        }
    };

    let (stderr, stderr_truncated) = match stderr_handle.join() {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => {
            return Err(error_object(format!(
                "Failed to read stderr for process '{}': {}",
                command_label, error
            )));
        }
        Err(_) => {
            return Err(error_object(format!(
                "Failed to join stderr reader for process '{}'",
                command_label
            )));
        }
    };
    Ok(ProcessExecutionResult {
        exit_code: status.code(),
        success: status.success() && !timed_out && !cancelled,
        timed_out,
        stdout,
        stderr,
        stdout_truncated,
        stderr_truncated,
        cancelled,
    })
}

/// GIF conversion shares process ownership, cancellation and bounded capture.
pub(super) fn run_gif_converter(command: Command) -> Value {
    run_gif_converter_with_options(command, &ProcessExecOptions::default())
}

fn run_gif_converter_with_options(mut command: Command, options: &ProcessExecOptions) -> Value {
    // Command::output previously supplied EOF rather than inherited interactive input.
    command.stdin(Stdio::null());
    let result = run_command_with_spawn_error(
        command,
        options,
        None,
        "gif2webp",
        Some(Duration::from_millis(options.timeout_ms)),
        |error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                Value::Error("gif_to_webp requires the 'gif2webp' CLI tool to be installed and available in PATH".to_string())
            } else {
                Value::Error(format!("gif_to_webp command failed: {}", error))
            }
        },
    );
    match result {
        Ok(output) if output.timed_out => {
            Value::Error(format!("gif_to_webp timed out after {}ms", options.timeout_ms))
        }
        Ok(output) if output.cancelled => Value::Error("gif_to_webp cancelled".to_string()),
        Ok(output) if output.success => Value::Bool(true),
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stderr = stderr.trim();
            if output.stderr_truncated {
                Value::Error(format!(
                    "gif_to_webp failed: {} [stderr truncated at {} bytes]",
                    stderr, options.max_output_bytes
                ))
            } else if stderr.is_empty() {
                Value::Error("gif_to_webp failed with unknown error".to_string())
            } else {
                Value::Error(format!("gif_to_webp failed: {}", stderr))
            }
        }
        Err(Value::ErrorObject { message, .. }) => {
            Value::Error(format!("gif_to_webp command failed: {}", message))
        }
        Err(error) => error,
    }
}

fn process_result_to_value(result: ProcessExecutionResult) -> Value {
    let mut fields = HashMap::new();
    fields.insert("exitcode".to_string(), Value::Int(i64::from(result.exit_code.unwrap_or(-1))));
    fields.insert(
        "stdout".to_string(),
        Value::Str(Arc::new(String::from_utf8_lossy(&result.stdout).to_string())),
    );
    fields.insert(
        "stderr".to_string(),
        Value::Str(Arc::new(String::from_utf8_lossy(&result.stderr).to_string())),
    );
    fields.insert("success".to_string(), Value::Bool(result.success));
    fields.insert("timed_out".to_string(), Value::Bool(result.timed_out));
    fields.insert("cancelled".to_string(), Value::Bool(result.cancelled));
    fields.insert("stdout_truncated".to_string(), Value::Bool(result.stdout_truncated));
    fields.insert("stderr_truncated".to_string(), Value::Bool(result.stderr_truncated));

    Value::Struct { name: "ProcessResult".to_string(), fields: fields.into() }
}

pub(super) fn cli_args() -> Value {
    let args = builtins::get_args();
    let values: Vec<Value> = args.into_iter().map(|value| Value::Str(Arc::new(value))).collect();
    Value::Array(Arc::new(values))
}

pub fn handle(name: &str, arg_values: &[Value]) -> Option<Value> {
    let result = match name {
        // Random functions
        "random" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "random() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Float(builtins::random())
        }

        "random_int" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(format!(
                    "random_int() expects 2 arguments (min, max), got {}",
                    arg_values.len()
                )));
            }

            if let (Some(min_val), Some(max_val)) = (arg_values.first(), arg_values.get(1)) {
                let min = match min_val {
                    Value::Int(n) => *n as f64,
                    Value::Float(n) => *n,
                    _ => {
                        return Some(Value::Error(
                            "random_int requires number arguments".to_string(),
                        ))
                    }
                };
                let max = match max_val {
                    Value::Int(n) => *n as f64,
                    Value::Float(n) => *n,
                    _ => {
                        return Some(Value::Error(
                            "random_int requires number arguments".to_string(),
                        ))
                    }
                };
                if !min.is_finite() || !max.is_finite() {
                    return Some(Value::Error(
                        "random_int requires finite number arguments".to_string(),
                    ));
                }
                if min > max {
                    return Some(Value::Error(
                        "random_int min must be less than or equal to max".to_string(),
                    ));
                }
                Value::Int(builtins::random_int(min, max) as i64)
            } else {
                Value::Error("random_int requires two number arguments: min and max".to_string())
            }
        }

        "random_choice" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "random_choice() expects 1 argument (array), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Array(arr)) = arg_values.first() {
                builtins::random_choice(arr)
            } else {
                Value::Error("random_choice requires an array argument".to_string())
            }
        }

        #[cfg(not(target_family = "wasm"))]
        "uuid_v4" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "uuid_v4() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Str(Arc::new(builtins::uuid_v4()))
        }

        "random_id" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "random_id() expects 1 argument (length), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Int(length)) = arg_values.first() {
                if *length < 0 {
                    Value::Error("random_id length must be >= 0".to_string())
                } else if *length as usize > runtime_limits::MAX_GENERATED_STRING_CHARS {
                    Value::Error(format!(
                        "random_id length exceeds maximum generated string length {}",
                        runtime_limits::MAX_GENERATED_STRING_CHARS
                    ))
                } else {
                    Value::Str(Arc::new(builtins::random_id(*length as usize)))
                }
            } else {
                Value::Error("random_id requires an integer length argument".to_string())
            }
        }

        // Random seed control (for deterministic testing)
        "set_random_seed" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "set_random_seed() expects 1 argument (seed), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Int(seed)) = arg_values.first() {
                builtins::set_random_seed(*seed as u64);
                Value::Null
            } else if let Some(Value::Float(seed)) = arg_values.first() {
                builtins::set_random_seed(*seed as u64);
                Value::Null
            } else {
                Value::Error("set_random_seed requires a number argument".to_string())
            }
        }

        "clear_random_seed" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "clear_random_seed() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            builtins::clear_random_seed();
            Value::Null
        }

        // Date/Time functions
        "now" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "now() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Float(builtins::now())
        }

        "now_utc" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "now_utc() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Str(Arc::new(builtins::now_utc()))
        }

        "now_unix" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "now_unix() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Int(builtins::now_unix())
        }

        "current_timestamp" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "current_timestamp() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Int(builtins::current_timestamp())
        }

        "performance_now" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "performance_now() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Float(builtins::performance_now())
        }

        "time_us" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "time_us() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Float(builtins::time_us())
        }

        "time_ns" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "time_ns() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            Value::Float(builtins::time_ns())
        }

        "format_duration" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "format_duration() expects 1 argument (milliseconds), got {}",
                    arg_values.len()
                )));
            }

            if let Some(ms_val) = arg_values.first() {
                let ms = match ms_val {
                    Value::Int(n) => *n as f64,
                    Value::Float(n) => *n,
                    _ => {
                        return Some(Value::Error(
                            "format_duration requires a number argument".to_string(),
                        ))
                    }
                };
                Value::Str(Arc::new(builtins::format_duration(ms)))
            } else {
                Value::Error(
                    "format_duration requires a number argument (milliseconds)".to_string(),
                )
            }
        }

        "elapsed" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(format!(
                    "elapsed() expects 2 arguments (start, end), got {}",
                    arg_values.len()
                )));
            }

            if let (Some(start_val), Some(end_val)) = (arg_values.first(), arg_values.get(1)) {
                let start = match start_val {
                    Value::Int(n) => *n as f64,
                    Value::Float(n) => *n,
                    _ => {
                        return Some(Value::Error("elapsed requires number arguments".to_string()))
                    }
                };
                let end = match end_val {
                    Value::Int(n) => *n as f64,
                    Value::Float(n) => *n,
                    _ => {
                        return Some(Value::Error("elapsed requires number arguments".to_string()))
                    }
                };
                Value::Float(builtins::elapsed(start, end))
            } else {
                Value::Error("elapsed requires two number arguments: start and end".to_string())
            }
        }

        "format_date" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(format!(
                    "format_date() expects 2 arguments (timestamp, format), got {}",
                    arg_values.len()
                )));
            }

            if let (Some(ts_val), Some(Value::Str(format))) =
                (arg_values.first(), arg_values.get(1))
            {
                let timestamp = match ts_val {
                    Value::Int(n) => *n as f64,
                    Value::Float(n) => *n,
                    _ => {
                        return Some(Value::Error(
                            "format_date requires a number timestamp".to_string(),
                        ))
                    }
                };
                Value::Str(Arc::new(builtins::format_date(timestamp, format.as_ref())))
            } else {
                Value::Error(
                    "format_date requires timestamp (number) and format (string)".to_string(),
                )
            }
        }

        "format_date_tz" => {
            if arg_values.len() != 3 {
                return Some(Value::Error(format!(
                    "format_date_tz() expects 3 arguments (timestamp, format, timezone), got {}",
                    arg_values.len()
                )));
            }

            if let (Some(ts_val), Some(Value::Str(format)), Some(Value::Str(timezone))) =
                (arg_values.first(), arg_values.get(1), arg_values.get(2))
            {
                let timestamp = match ts_val {
                    Value::Int(n) => *n as f64,
                    Value::Float(n) => *n,
                    _ => {
                        return Some(Value::Error(
                            "format_date_tz requires a number timestamp".to_string(),
                        ))
                    }
                };
                match builtins::format_date_tz(timestamp, format.as_ref(), timezone.as_ref()) {
                    Ok(formatted) => Value::Str(Arc::new(formatted)),
                    Err(message) => {
                        Value::ErrorObject { message, stack: Vec::new(), line: None, cause: None }
                    }
                }
            } else {
                Value::Error(
                    "format_date_tz requires timestamp (number), format (string), and timezone (string)"
                        .to_string(),
                )
            }
        }

        "parse_date" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(format!(
                    "parse_date() expects 2 arguments (date, format), got {}",
                    arg_values.len()
                )));
            }

            if let (Some(Value::Str(date_str)), Some(Value::Str(format))) =
                (arg_values.first(), arg_values.get(1))
            {
                match builtins::parse_date(date_str, format) {
                    Ok(timestamp) => Value::Float(timestamp),
                    Err(message) => {
                        Value::ErrorObject { message, stack: Vec::new(), line: None, cause: None }
                    }
                }
            } else {
                Value::Error("parse_date requires date string and format string".to_string())
            }
        }
        "parse_datetime" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "parse_datetime() expects 1 argument (RFC 3339 timestamp), got {}",
                    arg_values.len()
                )));
            }
            match &arg_values[0] {
                Value::Str(value) => match builtins::parse_datetime(value.as_ref()) {
                    Ok(timestamp) => Value::Float(timestamp),
                    Err(message) => {
                        Value::ErrorObject { message, stack: Vec::new(), line: None, cause: None }
                    }
                },
                _ => Value::Error("parse_datetime requires a string".to_string()),
            }
        }

        #[cfg(not(target_family = "wasm"))]
        "kv_set" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(format!(
                    "kv_set() expects 2 arguments (key, value), got {}",
                    arg_values.len()
                )));
            }

            if let (Some(Value::Str(key)), Some(Value::Str(value))) =
                (arg_values.first(), arg_values.get(1))
            {
                match builtins::kv_set(key.as_ref(), value.as_ref()) {
                    Ok(saved) => Value::Bool(saved),
                    Err(message) => Value::Error(message),
                }
            } else {
                Value::Error("kv_set requires key and value string arguments".to_string())
            }
        }

        #[cfg(not(target_family = "wasm"))]
        "kv_get" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "kv_get() expects 1 argument (key), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(key)) = arg_values.first() {
                match builtins::kv_get(key.as_ref()) {
                    Ok(Some(value)) => Value::Str(Arc::new(value)),
                    Ok(None) => Value::Null,
                    Err(message) => Value::Error(message),
                }
            } else {
                Value::Error("kv_get requires a key string argument".to_string())
            }
        }

        // System operation functions
        "env" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "env() expects 1 argument (variable name), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(var_name)) = arg_values.first() {
                Value::Str(Arc::new(builtins::get_env(var_name.as_ref())))
            } else {
                Value::Error("env requires a string argument (variable name)".to_string())
            }
        }

        "env_or" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(format!(
                    "env_or() expects 2 arguments (variable name, default value), got {}",
                    arg_values.len()
                )));
            }

            match (arg_values.first(), arg_values.get(1)) {
                (Some(Value::Str(var_name)), Some(Value::Str(default_value))) => Value::Str(
                    Arc::new(builtins::env_or(var_name.as_ref(), default_value.as_ref())),
                ),
                _ => Value::Error(
                    "env_or requires two string arguments (variable name, default value)"
                        .to_string(),
                ),
            }
        }

        "env_int" => {
            if !(1..=2).contains(&arg_values.len()) {
                return Some(Value::Error(format!(
                    "env_int() expects 1-2 arguments (variable name, optional default), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(var_name)) = arg_values.first() {
                match builtins::env_int(var_name.as_ref()) {
                    Ok(value) => Value::Int(value),
                    Err(message) => match arg_values.get(1) {
                        Some(Value::Int(default_value)) => Value::Int(*default_value),
                        Some(_) => {
                            Value::Error("env_int optional default must be an integer".to_string())
                        }
                        None => Value::ErrorObject {
                            message,
                            stack: Vec::new(),
                            line: None,
                            cause: None,
                        },
                    },
                }
            } else {
                Value::Error("env_int requires a string argument (variable name)".to_string())
            }
        }

        "env_float" => {
            if !(1..=2).contains(&arg_values.len()) {
                return Some(Value::Error(format!(
                    "env_float() expects 1-2 arguments (variable name, optional default), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(var_name)) = arg_values.first() {
                match builtins::env_float(var_name.as_ref()) {
                    Ok(value) => Value::Float(value),
                    Err(message) => match arg_values.get(1) {
                        Some(Value::Float(default_value)) => Value::Float(*default_value),
                        Some(Value::Int(default_value)) => Value::Float(*default_value as f64),
                        Some(_) => {
                            Value::Error("env_float optional default must be a number".to_string())
                        }
                        None => Value::ErrorObject {
                            message,
                            stack: Vec::new(),
                            line: None,
                            cause: None,
                        },
                    },
                }
            } else {
                Value::Error("env_float requires a string argument (variable name)".to_string())
            }
        }

        "env_bool" => {
            if !(1..=2).contains(&arg_values.len()) {
                return Some(Value::Error(format!(
                    "env_bool() expects 1-2 arguments (variable name, optional default), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(var_name)) = arg_values.first() {
                match builtins::env_bool(var_name.as_ref()) {
                    Ok(value) => Value::Bool(value),
                    Err(message) => match arg_values.get(1) {
                        Some(Value::Bool(default_value)) => Value::Bool(*default_value),
                        Some(_) => {
                            Value::Error("env_bool optional default must be a boolean".to_string())
                        }
                        None => Value::ErrorObject {
                            message,
                            stack: Vec::new(),
                            line: None,
                            cause: None,
                        },
                    },
                }
            } else {
                Value::Error("env_bool requires a string argument (variable name)".to_string())
            }
        }

        "env_required" => {
            if arg_values.len() != 1 {
                return Some(Value::Error(format!(
                    "env_required() expects 1 argument (variable name), got {}",
                    arg_values.len()
                )));
            }

            if let Some(Value::Str(var_name)) = arg_values.first() {
                match builtins::env_required(var_name.as_ref()) {
                    Ok(value) => Value::Str(Arc::new(value)),
                    Err(message) => {
                        Value::ErrorObject { message, stack: Vec::new(), line: None, cause: None }
                    }
                }
            } else {
                Value::Error("env_required requires a string argument (variable name)".to_string())
            }
        }

        "env_set" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(format!(
                    "env_set() expects 2 arguments (variable name, value), got {}",
                    arg_values.len()
                )));
            }

            match (arg_values.first(), arg_values.get(1)) {
                (Some(Value::Str(var_name)), Some(Value::Str(value))) => {
                    builtins::env_set(var_name.as_ref(), value.as_ref());
                    Value::Null
                }
                _ => Value::Error(
                    "env_set requires two string arguments (variable name, value)".to_string(),
                ),
            }
        }

        "env_list" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "env_list() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            let env_vars = builtins::env_list();
            let mut dict = DictMap::default();
            for (key, value) in env_vars {
                dict.insert(Arc::<str>::from(key), Value::Str(Arc::new(value)));
            }
            Value::Dict(Arc::new(dict))
        }

        "args" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "args() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            cli_args()
        }

        "arg_parser" => {
            if !arg_values.is_empty() {
                return Some(Value::Error(format!(
                    "arg_parser() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            let mut fields: HashMap<String, Value> = HashMap::new();
            fields.insert("_args".to_string(), Value::Array(Arc::new(Vec::new())));
            fields.insert("_app_name".to_string(), Value::Str(Arc::new(String::new())));
            fields.insert("_description".to_string(), Value::Str(Arc::new(String::new())));
            Value::Struct { name: "ArgParser".to_string(), fields: fields.into() }
        }

        "read_stdin" => {
            let limit = match arg_values {
                [Value::Int(limit)] if (1..=8_388_608).contains(limit) => *limit as usize,
                _ => {
                    return Some(Value::Error(
                        "read_stdin() expects one integer byte limit in 1..=8388608".to_string(),
                    ))
                }
            };
            match read_bounded_utf8(std::io::stdin().lock(), limit) {
                Ok(text) => Value::Str(Arc::new(text)),
                Err(message) => Value::Error(message),
            }
        }

        "input" => {
            if arg_values.len() > 1 {
                return Some(Value::Error("input() expects 0-1 arguments".to_string()));
            }

            let prompt = match arg_values.first() {
                Some(Value::Str(value)) => value.to_string(),
                Some(_) => {
                    return Some(Value::Error(
                        "input() requires a string prompt when provided".to_string(),
                    ))
                }
                None => String::new(),
            };

            print!("{}", prompt);
            let _ = std::io::stdout().flush();

            let mut input = String::new();
            match std::io::stdin().read_line(&mut input) {
                Ok(_) => Value::Str(Arc::new(input.trim_end().to_string())),
                Err(_) => Value::Str(Arc::new(String::new())),
            }
        }

        "exit" => {
            if arg_values.len() > 1 {
                return Some(Value::Error("exit() expects 0-1 arguments".to_string()));
            }

            let exit_code = match arg_values.first() {
                Some(Value::Int(code)) => *code as i32,
                Some(Value::Float(code)) => *code as i32,
                Some(_) => {
                    return Some(Value::Error(
                        "exit() requires a numeric exit code when provided".to_string(),
                    ))
                }
                None => 0,
            };

            std::process::exit(exit_code);
        }

        "sleep" => {
            if arg_values.len() != 1 {
                return Some(Value::Error("sleep() expects 1 argument".to_string()));
            }

            let millis = match arg_values.first() {
                Some(Value::Int(value)) => *value as f64,
                Some(Value::Float(value)) => *value,
                _ => return Some(Value::Error("sleep() requires a number argument".to_string())),
            };

            if !millis.is_finite() || millis >= u64::MAX as f64 {
                return Some(Value::Error(
                    "sleep() requires finite milliseconds within the supported range".to_string(),
                ));
            }
            if millis < 0.0 {
                return Some(Value::Error(
                    "sleep() requires non-negative milliseconds".to_string(),
                ));
            }

            builtins::sleep_ms(millis);
            Value::Int(0)
        }

        "execute" => {
            if arg_values.is_empty() || arg_values.len() > 2 {
                return Some(Value::Error(
                    "execute() expects 1-2 arguments (command, [options])".to_string(),
                ));
            }

            let Some(Value::Str(command)) = arg_values.first() else {
                return Some(Value::Error("execute() requires a string command".to_string()));
            };

            let mut options = match parse_process_options(arg_values.get(1)) {
                Ok(options) => options,
                Err(error) => return Some(error),
            };

            let command_text = command.as_ref().to_string();
            if let Err(error) = validate_shell_command_text(&command_text, "execute()") {
                return Some(error);
            }
            let process = if cfg!(target_os = "windows") {
                let mut cmd = Command::new("cmd");
                cmd.args(["/C", command_text.as_str()]);
                cmd
            } else {
                let mut cmd = Command::new("sh");
                cmd.arg("-c").arg(command_text.as_str());
                cmd
            };

            let stdin_input = options.stdin_bytes.take();
            let result = match run_command_with_options(
                process,
                &options,
                stdin_input,
                command_text.as_str(),
            ) {
                Ok(result) => result,
                Err(error) => return Some(error),
            };

            if result.timed_out {
                return Some(error_object(format!(
                    "execute() timed out after {}ms",
                    options.timeout_ms
                )));
            }

            if result.stdout_truncated || result.stderr_truncated {
                return Some(error_object(format!(
                    "execute() output exceeded max_output_bytes ({})",
                    options.max_output_bytes
                )));
            }

            if !result.success {
                return Some(error_object(format!(
                    "execute() command failed with exit code {}: {}",
                    result.exit_code.unwrap_or(-1),
                    String::from_utf8_lossy(&result.stderr)
                )));
            }

            Value::Str(Arc::new(String::from_utf8_lossy(&result.stdout).to_string()))
        }

        "execute_status" => {
            if arg_values.is_empty() || arg_values.len() > 2 {
                return Some(Value::Error(
                    "execute_status() expects 1-2 arguments (command, [options])".to_string(),
                ));
            }

            let Some(Value::Str(command)) = arg_values.first() else {
                return Some(Value::Error(
                    "execute_status() requires a string command".to_string(),
                ));
            };

            let mut options = match parse_process_options(arg_values.get(1)) {
                Ok(options) => options,
                Err(error) => return Some(error),
            };

            let command_text = command.as_ref().to_string();
            if let Err(error) = validate_shell_command_text(&command_text, "execute_status()") {
                return Some(error);
            }
            let process = if cfg!(target_os = "windows") {
                let mut cmd = Command::new("cmd");
                cmd.args(["/C", command_text.as_str()]);
                cmd
            } else {
                let mut cmd = Command::new("sh");
                cmd.arg("-c").arg(command_text.as_str());
                cmd
            };

            let stdin_input = options.stdin_bytes.take();
            match run_command_with_options(process, &options, stdin_input, command_text.as_str()) {
                Ok(result) => process_result_to_value(result),
                Err(error) => error,
            }
        }

        "spawn_process" => {
            if arg_values.is_empty() || arg_values.len() > 2 {
                return Some(Value::Error(
                    "spawn_process requires an array of command arguments and optional options"
                        .to_string(),
                ));
            }

            let mut options = match parse_process_options(arg_values.get(1)) {
                Ok(options) => options,
                Err(error) => return Some(error),
            };

            if let Some(Value::Array(args)) = arg_values.first() {
                if args.is_empty() {
                    return Some(Value::Error(
                        "spawn_process requires a non-empty array of command arguments".to_string(),
                    ));
                }

                let mut cmd_parts: Vec<String> = Vec::new();
                for arg in args.iter() {
                    if let Value::Str(s) = arg {
                        cmd_parts.push(s.as_ref().clone());
                    } else {
                        return Some(Value::Error(
                            "spawn_process requires an array of strings".to_string(),
                        ));
                    }
                }

                let program = &cmd_parts[0];
                let args_slice = &cmd_parts[1..];
                let mut command = Command::new(program);
                command.args(args_slice);
                let label = render_command_for_error(program, args_slice);

                let stdin_input = options.stdin_bytes.take();
                match run_command_with_options(command, &options, stdin_input, label.as_str()) {
                    Ok(result) => process_result_to_value(result),
                    Err(error) => error,
                }
            } else {
                Value::Error("spawn_process requires an array of command arguments".to_string())
            }
        }

        "pipe_commands" => {
            if arg_values.is_empty() || arg_values.len() > 2 {
                return Some(Value::Error(
                    "pipe_commands requires an array of command arrays and optional options"
                        .to_string(),
                ));
            }

            let mut options = match parse_process_options(arg_values.get(1)) {
                Ok(options) => options,
                Err(error) => return Some(error),
            };

            if let Some(Value::Array(commands)) = arg_values.first() {
                if commands.is_empty() {
                    return Some(Value::Error(
                        "pipe_commands requires a non-empty array of commands".to_string(),
                    ));
                }

                let mut parsed_commands: Vec<Vec<String>> = Vec::new();
                for cmd in commands.iter() {
                    if let Value::Array(args) = cmd {
                        let mut cmd_parts: Vec<String> = Vec::new();
                        for arg in args.iter() {
                            if let Value::Str(s) = arg {
                                cmd_parts.push(s.as_ref().clone());
                            } else {
                                return Some(Value::Error(
                                    "Each command must be an array of strings".to_string(),
                                ));
                            }
                        }

                        if cmd_parts.is_empty() {
                            return Some(Value::Error(
                                "Each command array must not be empty".to_string(),
                            ));
                        }

                        parsed_commands.push(cmd_parts);
                    } else {
                        return Some(Value::Error(
                            "pipe_commands requires an array of command arrays".to_string(),
                        ));
                    }
                }

                let mut previous_output = options.stdin_bytes.take();

                for cmd_parts in parsed_commands.iter() {
                    let program = &cmd_parts[0];
                    let args = &cmd_parts[1..];

                    let mut command = Command::new(program);
                    command.args(args);
                    let label = render_command_for_error(program, args);

                    let run_result = match run_command_with_options(
                        command,
                        &options,
                        previous_output.take(),
                        label.as_str(),
                    ) {
                        Ok(result) => result,
                        Err(error) => return Some(error),
                    };

                    if run_result.timed_out {
                        return Some(error_object(format!(
                            "Command '{}' timed out after {}ms",
                            cmd_parts.join(" "),
                            options.timeout_ms
                        )));
                    }

                    if run_result.stdout_truncated || run_result.stderr_truncated {
                        return Some(error_object(format!(
                            "Command '{}' output exceeded max_output_bytes ({})",
                            cmd_parts.join(" "),
                            options.max_output_bytes
                        )));
                    }

                    if !run_result.success {
                        return Some(error_object(format!(
                            "Command '{}' failed with exit code {}: {}",
                            cmd_parts.join(" "),
                            run_result.exit_code.unwrap_or(-1),
                            String::from_utf8_lossy(&run_result.stderr)
                        )));
                    }

                    previous_output = Some(run_result.stdout);
                }

                if let Some(output) = previous_output {
                    match String::from_utf8(output) {
                        Ok(result) => Value::Str(Arc::new(result)),
                        Err(e) => Value::ErrorObject {
                            message: format!("Failed to decode output as UTF-8: {}", e),
                            stack: Vec::new(),
                            line: None,
                            cause: None,
                        },
                    }
                } else {
                    Value::Str(Arc::new(String::new()))
                }
            } else {
                Value::Error("pipe_commands requires an array of command arrays".to_string())
            }
        }

        _ => return None,
    };

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::{handle, StreamingRedactor, MAX_PROCESS_STDIN_BYTES};
    use crate::interpreter::{DictMap, Value};
    use crate::runtime_limits;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::{Duration, Instant};

    fn string_value(value: &str) -> Value {
        Value::Str(Arc::new(value.to_string()))
    }

    #[cfg(unix)]
    #[test]
    fn cancelled_pipe_read_finishes_with_writer_open() {
        use std::io::Write;
        use std::os::unix::net::UnixStream;
        use std::sync::atomic::{AtomicBool, Ordering};

        let (mut reader, mut writer) = UnixStream::pair().unwrap();
        writer.write_all(b"x").unwrap();
        let cancelled = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        let reader_cancelled = Arc::clone(&cancelled);
        let worker = std::thread::spawn(move || {
            let mut byte = [0];
            assert_eq!(
                super::read_process_pipe(&mut reader, &mut byte, &reader_cancelled).unwrap(),
                1
            );
            assert_eq!(byte, [b'x']);
            ready_tx.send(()).unwrap();
            let result = super::read_process_pipe(&mut reader, &mut byte, &reader_cancelled);
            result_tx.send(result).unwrap();
        });
        ready_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        cancelled.store(true, Ordering::SeqCst);
        assert_eq!(result_rx.recv_timeout(Duration::from_secs(2)).unwrap().unwrap(), 0);
        worker.join().unwrap();
    }

    #[test]
    fn gif_converter_fixture() {
        let Ok(mode) = std::env::var("KUJO_GIF_CONVERTER_FIXTURE") else { return };
        use std::io::Write;
        match mode.as_str() {
            "success" => {}
            #[cfg(unix)]
            "session" => {
                use rustix::process::{getpgrp, getpid, getsid};
                assert_eq!(getsid(None).unwrap(), getpid());
                assert_eq!(getpgrp(), getpid());
            }
            #[cfg(unix)]
            "interrupt-first" | "terminate-first" => {
                use nix::sys::signal::{raise, Signal};
                super::install_process_signal_handler();
                crate::http_request_utils::install_routed_http_shutdown_handler();
                let (first, second) = if mode == "interrupt-first" {
                    (Signal::SIGINT, Signal::SIGTERM)
                } else {
                    (Signal::SIGTERM, Signal::SIGINT)
                };
                raise(first).unwrap();
                raise(second).unwrap();
                assert_eq!(super::process_cancel_signal(), Some(first as i32));
                assert!(crate::http_request_utils::routed_http_shutdown_requested());
            }
            "failure" => {
                eprint!("converter rejected input");
                std::process::exit(7);
            }
            "empty_failure" => std::process::exit(7),
            "large_failure" => {
                std::io::stdout().write_all(&vec![b'o'; 65536]).unwrap();
                std::io::stderr().write_all(&vec![b'e'; 65536]).unwrap();
                std::process::exit(7);
            }
            "timeout" => std::thread::sleep(Duration::from_secs(3)),
            _ => panic!("unknown fixture mode"),
        }
    }

    fn gif_fixture(mode: &str) -> std::process::Command {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            &format!("{}::gif_converter_fixture", module_path!().split_once("::").unwrap().1),
            "--nocapture",
        ]);
        command.env("KUJO_GIF_CONVERTER_FIXTURE", mode);
        command
    }

    #[cfg(unix)]
    #[test]
    fn managed_command_leads_a_new_session_and_process_group() {
        assert!(matches!(super::run_gif_converter(gif_fixture("session")), Value::Bool(true)));
    }

    #[cfg(unix)]
    #[test]
    fn first_shutdown_signal_survives_until_poll() {
        for mode in ["interrupt-first", "terminate-first"] {
            assert!(gif_fixture(mode).status().unwrap().success());
        }
    }

    #[test]
    fn gif_converter_preserves_success_and_errors() {
        assert!(matches!(super::run_gif_converter(gif_fixture("success")), Value::Bool(true)));
        for (mode, expected) in [
            ("failure", "gif_to_webp failed: converter rejected input"),
            ("empty_failure", "gif_to_webp failed with unknown error"),
        ] {
            assert!(
                matches!(super::run_gif_converter(gif_fixture(mode)), Value::Error(message) if message == expected)
            );
        }
        let directory = tempfile::tempdir().unwrap();
        let missing = std::process::Command::new(directory.path().join("missing-gif2webp"));
        assert!(
            matches!(super::run_gif_converter(missing), Value::Error(message) if message.contains("requires the 'gif2webp' CLI tool"))
        );
    }

    #[test]
    fn gif_converter_bounds_capture_and_reports_truncation() {
        let options = super::ProcessExecOptions { max_output_bytes: 1024, ..Default::default() };
        let result = super::run_gif_converter_with_options(gif_fixture("large_failure"), &options);
        assert!(
            matches!(result, Value::Error(message) if message == format!("gif_to_webp failed: {} [stderr truncated at 1024 bytes]", "e".repeat(1024)))
        );
    }

    #[test]
    fn gif_converter_honors_timeout_and_cancellation() {
        let mut options = super::ProcessExecOptions { timeout_ms: 100, ..Default::default() };
        let started = Instant::now();
        let result = super::run_gif_converter_with_options(gif_fixture("timeout"), &options);
        assert!(
            matches!(result, Value::Error(message) if message == "gif_to_webp timed out after 100ms")
        );
        assert!(started.elapsed() < Duration::from_secs(2), "deadline did not stop converter");
        let cancel = tempfile::NamedTempFile::new().unwrap();
        options.cancel_file = Some(cancel.path().to_string_lossy().into_owned());
        let result = super::run_gif_converter_with_options(gif_fixture("timeout"), &options);
        assert!(matches!(result, Value::Error(message) if message == "gif_to_webp cancelled"));
    }

    #[test]
    fn test_env_set_and_env_round_trip() {
        let key = "KUJO_NATIVE_SYSTEM_ENV_TEST";
        let value = "hardening_round_trip";

        let set_result = handle("env_set", &[string_value(key), string_value(value)]).unwrap();
        assert!(matches!(set_result, Value::Null));

        let get_result = handle("env", &[string_value(key)]).unwrap();
        match get_result {
            Value::Str(actual) => assert_eq!(actual.as_ref(), value),
            other => panic!("Expected Value::Str from env(), got {:?}", other),
        }
    }

    #[test]
    fn test_env_int_missing_variable_returns_error_object() {
        let missing_key = "KUJO_NATIVE_SYSTEM_MISSING_INT_TEST";
        std::env::remove_var(missing_key);

        let result = handle("env_int", &[string_value(missing_key)]).unwrap();
        match result {
            Value::ErrorObject { message, .. } => {
                assert!(message.contains("not found"));
            }
            other => panic!("Expected Value::ErrorObject from env_int(), got {:?}", other),
        }
    }

    #[test]
    fn test_typed_env_functions_accept_type_checked_defaults() {
        let int_key = "KUJO_NATIVE_SYSTEM_DEFAULT_INT_TEST";
        let float_key = "KUJO_NATIVE_SYSTEM_DEFAULT_FLOAT_TEST";
        let bool_key = "KUJO_NATIVE_SYSTEM_DEFAULT_BOOL_TEST";
        std::env::set_var(int_key, "not-an-int");
        std::env::remove_var(float_key);
        std::env::set_var(bool_key, "not-a-bool");

        let int_result = handle("env_int", &[string_value(int_key), Value::Int(17)]).unwrap();
        let float_result =
            handle("env_float", &[string_value(float_key), Value::Float(2.5)]).unwrap();
        let bool_result = handle("env_bool", &[string_value(bool_key), Value::Bool(true)]).unwrap();

        assert!(matches!(int_result, Value::Int(17)));
        assert!(matches!(float_result, Value::Float(value) if (value - 2.5).abs() < 1e-12));
        assert!(matches!(bool_result, Value::Bool(true)));

        std::env::remove_var(int_key);
        std::env::remove_var(float_key);
        std::env::remove_var(bool_key);
    }

    #[test]
    fn test_env_bool_invalid_value_returns_error_object() {
        let key = "KUJO_NATIVE_SYSTEM_ENV_BOOL_INVALID_TEST";
        std::env::set_var(key, "definitely-not-bool");

        let result = handle("env_bool", &[string_value(key)]).unwrap();
        match result {
            Value::ErrorObject { message, .. } => {
                assert!(message.contains("not a valid bool"));
            }
            other => panic!("Expected Value::ErrorObject from env_bool(), got {:?}", other),
        }
    }

    #[test]
    fn clock_sleep_rejects_non_finite_and_unrepresentable_durations() {
        for millis in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, u64::MAX as f64] {
            assert!(matches!(
                handle("sleep", &[Value::Float(millis)]).unwrap(),
                Value::Error(message) if message.contains("finite milliseconds within the supported range")
            ));
        }
        assert!(matches!(handle("sleep", &[Value::Int(0)]), Some(Value::Int(0))));
    }

    #[test]
    fn test_parse_date_invalid_input_returns_error_object() {
        let result =
            handle("parse_date", &[string_value("2026/05/16"), string_value("YYYY-MM-DD")])
                .unwrap();
        match result {
            Value::ErrorObject { message, .. } => {
                assert!(message.contains("parse_date failed"));
            }
            other => panic!("Expected Value::ErrorObject from parse_date(), got {:?}", other),
        }
    }

    #[test]
    fn test_args_returns_array() {
        let result = handle("args", &[]).unwrap();
        assert!(matches!(result, Value::Array(_)));
    }

    #[test]
    fn test_arg_parser_returns_struct_shape() {
        let result = handle("arg_parser", &[]).unwrap();

        match result {
            Value::Struct { name, fields } => {
                assert_eq!(name, "ArgParser");
                assert!(fields.contains_key("_args"));
                assert!(fields.contains_key("_app_name"));
                assert!(fields.contains_key("_description"));
            }
            other => panic!("Expected Value::Struct from arg_parser(), got {:?}", other),
        }
    }

    #[test]
    fn test_uuid_random_id_and_time_helpers() {
        let uuid = handle("uuid_v4", &[]).unwrap();
        assert!(
            matches!(uuid, Value::Str(value) if value.len() == 36 && value.chars().nth(14) == Some('4'))
        );

        let random_id = handle("random_id", &[Value::Int(12)]).unwrap();
        assert!(matches!(random_id, Value::Str(value) if value.len() == 12));

        let now_utc = handle("now_utc", &[]).unwrap();
        assert!(
            matches!(now_utc, Value::Str(value) if value.ends_with('Z') && value.contains('T'))
        );

        let now_unix = handle("now_unix", &[]).unwrap();
        assert!(matches!(now_unix, Value::Int(value) if value > 0));
    }

    #[test]
    fn test_kv_set_and_get_round_trip() {
        let kv_path = std::env::temp_dir().join(format!(
            "kujo_native_kv_store_{}.json",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock should be after UNIX_EPOCH")
                .as_nanos()
        ));

        std::env::set_var("KUJO_KV_PATH", kv_path.to_string_lossy().to_string());

        let set_result = handle("kv_set", &[string_value("device:android"), string_value("ok")])
            .expect("kv_set should return a value");
        assert!(matches!(set_result, Value::Bool(true)));

        let get_result = handle("kv_get", &[string_value("device:android")])
            .expect("kv_get should return a value");
        assert!(matches!(get_result, Value::Str(value) if value.as_ref() == "ok"));

        let missing_result =
            handle("kv_get", &[string_value("device:missing")]).expect("kv_get should return");
        assert!(matches!(missing_result, Value::Null));

        std::env::remove_var("KUJO_KV_PATH");
        let _ = std::fs::remove_file(kv_path);
    }

    #[test]
    fn test_random_time_env_and_args_api_strict_arity_rejects_extra_arguments() {
        let random_extra = handle("random", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            random_extra,
            Value::Error(message) if message.contains("random() expects 0 arguments")
        ));

        let random_int_extra =
            handle("random_int", &[Value::Int(1), Value::Int(2), Value::Int(3)]).unwrap();
        assert!(matches!(
            random_int_extra,
            Value::Error(message) if message.contains("random_int() expects 2 arguments")
        ));

        let uuid_extra = handle("uuid_v4", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            uuid_extra,
            Value::Error(message) if message.contains("uuid_v4() expects 0 arguments")
        ));

        let random_id_extra = handle("random_id", &[Value::Int(8), Value::Int(1)]).unwrap();
        assert!(matches!(
            random_id_extra,
            Value::Error(message) if message.contains("random_id() expects 1 argument")
        ));

        let now_utc_extra = handle("now_utc", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            now_utc_extra,
            Value::Error(message) if message.contains("now_utc() expects 0 arguments")
        ));

        let now_unix_extra = handle("now_unix", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            now_unix_extra,
            Value::Error(message) if message.contains("now_unix() expects 0 arguments")
        ));

        let kv_set_extra =
            handle("kv_set", &[string_value("k"), string_value("v"), Value::Int(1)]).unwrap();
        assert!(matches!(
            kv_set_extra,
            Value::Error(message) if message.contains("kv_set() expects 2 arguments")
        ));

        let kv_get_extra = handle("kv_get", &[string_value("k"), Value::Int(1)]).unwrap();
        assert!(matches!(
            kv_get_extra,
            Value::Error(message) if message.contains("kv_get() expects 1 argument")
        ));

        let format_duration_extra =
            handle("format_duration", &[Value::Int(10), Value::Int(1)]).unwrap();
        assert!(matches!(
            format_duration_extra,
            Value::Error(message) if message.contains("format_duration() expects 1 argument")
        ));

        let parse_date_extra = handle(
            "parse_date",
            &[string_value("1970-01-01"), string_value("YYYY-MM-DD"), Value::Int(1)],
        )
        .unwrap();
        assert!(matches!(
            parse_date_extra,
            Value::Error(message) if message.contains("parse_date() expects 2 arguments")
        ));

        let env_extra = handle("env", &[string_value("PATH"), Value::Int(1)]).unwrap();
        assert!(matches!(
            env_extra,
            Value::Error(message) if message.contains("env() expects 1 argument")
        ));

        let env_set_extra =
            handle("env_set", &[string_value("A"), string_value("B"), Value::Int(1)]).unwrap();
        assert!(matches!(
            env_set_extra,
            Value::Error(message) if message.contains("env_set() expects 2 arguments")
        ));

        let env_list_extra = handle("env_list", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            env_list_extra,
            Value::Error(message) if message.contains("env_list() expects 0 arguments")
        ));

        let args_extra = handle("args", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            args_extra,
            Value::Error(message) if message.contains("args() expects 0 arguments")
        ));

        let arg_parser_extra = handle("arg_parser", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            arg_parser_extra,
            Value::Error(message) if message.contains("arg_parser() expects 0 arguments")
        ));
    }

    #[test]
    fn test_random_helpers_reject_invalid_bounds_without_panicking() {
        let reversed = handle("random_int", &[Value::Int(10), Value::Int(1)]).unwrap();
        assert!(
            matches!(reversed, Value::Error(message) if message.contains("min must be less than or equal to max"))
        );

        let non_finite = handle("random_int", &[Value::Float(f64::NAN), Value::Int(1)]).unwrap();
        assert!(matches!(non_finite, Value::Error(message) if message.contains("finite number")));

        let too_large = handle(
            "random_id",
            &[Value::Int(runtime_limits::MAX_GENERATED_STRING_CHARS as i64 + 1)],
        )
        .unwrap();
        assert!(
            matches!(too_large, Value::Error(message) if message.contains("random_id length exceeds maximum generated string length"))
        );
    }

    #[test]
    fn test_spawn_process_rejects_invalid_argument_shape() {
        let non_array_result = handle("spawn_process", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            non_array_result,
            Value::Error(message) if message == "spawn_process requires an array of command arguments"
        ));

        let empty_args_result = handle("spawn_process", &[Value::Array(Arc::new(vec![]))]).unwrap();
        assert!(matches!(
            empty_args_result,
            Value::Error(message) if message == "spawn_process requires a non-empty array of command arguments"
        ));

        let invalid_elem_result =
            handle("spawn_process", &[Value::Array(Arc::new(vec![Value::Int(1)]))]).unwrap();
        assert!(matches!(
            invalid_elem_result,
            Value::Error(message) if message == "spawn_process requires an array of strings"
        ));
    }

    #[test]
    fn test_spawn_process_returns_process_result_struct() {
        let exe_path = std::env::current_exe().expect("current exe path should be available");
        let args = vec![
            Value::Str(Arc::new(exe_path.to_string_lossy().to_string())),
            Value::Str(Arc::new("--help".to_string())),
        ];

        let result = handle("spawn_process", &[Value::Array(Arc::new(args))]).unwrap();
        match result {
            Value::Struct { name, fields } => {
                assert_eq!(name, "ProcessResult");
                assert!(matches!(fields.get("exitcode"), Some(Value::Int(_))));
                assert!(matches!(fields.get("stdout"), Some(Value::Str(_))));
                assert!(matches!(fields.get("stderr"), Some(Value::Str(_))));
                assert!(matches!(fields.get("success"), Some(Value::Bool(true))));
                assert!(matches!(fields.get("timed_out"), Some(Value::Bool(false))));
                assert!(matches!(fields.get("cancelled"), Some(Value::Bool(false))));
                assert!(matches!(fields.get("stdout_truncated"), Some(Value::Bool(false))));
                assert!(matches!(fields.get("stderr_truncated"), Some(Value::Bool(false))));
            }
            other => panic!("Expected ProcessResult struct from spawn_process, got {:?}", other),
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_spawn_process_supports_working_directory() {
        let cwd = std::env::temp_dir();
        let expected_cwd = std::fs::canonicalize(&cwd).expect("temp directory should resolve");
        let args = vec![string_value("pwd")];
        let mut options = DictMap::default();
        options.insert(Arc::from("cwd"), string_value(cwd.to_string_lossy().as_ref()));
        let result = handle(
            "spawn_process",
            &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))],
        )
        .unwrap();
        match result {
            Value::Struct { fields, .. } => {
                assert!(matches!(fields.get("success"), Some(Value::Bool(true))));
                let Value::Str(stdout) = fields.get("stdout").expect("stdout field") else {
                    panic!("stdout should be a string")
                };
                assert_eq!(stdout.trim(), expected_cwd.to_string_lossy().as_ref());
            }
            other => panic!("expected ProcessResult, got {:?}", other),
        }
    }

    #[test]
    fn test_streaming_redactor_preserves_utf8_and_redacts_chunk_boundary() {
        let mut redactor = StreamingRedactor::new(&["秘密".to_string()]);
        let mut output = redactor.push("prefix-秘".as_bytes());
        output.extend(redactor.push("密-suffix-😀".as_bytes()));
        output.extend(redactor.finish());
        assert_eq!(String::from_utf8(output).unwrap(), "prefix-[REDACTED]-suffix-😀");
    }

    #[test]
    fn test_streaming_redactor_does_not_flush_partial_secret_prefix() {
        let mut redactor = StreamingRedactor::new(&["secret".to_string()]);
        let mut output =
            redactor.push(format!("{}secret{}", "A".repeat(16), "B".repeat(8)).as_bytes());
        output.extend(redactor.finish());

        let rendered = String::from_utf8(output).expect("redacted output should remain UTF-8");
        assert!(!rendered.contains("secret"));
        assert_eq!(rendered, format!("{}[REDACTED]{}", "A".repeat(16), "B".repeat(8)));
    }

    #[cfg(unix)]
    #[test]
    fn test_spawn_process_streams_redacted_events_with_backpressure() {
        let (sender, receiver) = mpsc::sync_channel(2);
        let channel = Value::Channel(Arc::new(Mutex::new((sender, receiver))));
        let mut options = DictMap::default();
        options.insert(Arc::from("stream_channel"), channel.clone());
        options.insert(
            Arc::from("redact_values"),
            Value::Array(Arc::new(vec![string_value("secret")])),
        );
        let args = vec![
            string_value("sh"),
            string_value("-c"),
            string_value("printf 'token-secret\\n'; printf 'err-secret\\n' >&2"),
        ];
        let worker = std::thread::spawn(move || {
            handle("spawn_process", &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))])
                .expect("spawn_process should return a result")
        });

        let receiver_channel = match &channel {
            Value::Channel(channel) => channel.clone(),
            _ => unreachable!(),
        };
        let mut events = Vec::new();
        let mut eof_streams = 0;
        // Keep the assertion bounded, but allow process/thread scheduling noise
        // when the full suite is running alongside other compile-heavy tests.
        let deadline = Instant::now() + Duration::from_secs(10);
        while eof_streams < 2 {
            let event = loop {
                let received = receiver_channel.lock().unwrap().1.try_recv();
                match received {
                    Ok(event) => break event,
                    Err(mpsc::TryRecvError::Empty) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    Err(mpsc::TryRecvError::Empty) => panic!("stream event should arrive"),
                    Err(mpsc::TryRecvError::Disconnected) => {
                        panic!("stream channel should remain connected")
                    }
                }
            };
            if matches!(
                &event,
                Value::Struct { fields, .. }
                    if matches!(fields.get("eof"), Some(Value::Bool(true)))
            ) {
                eof_streams += 1;
            }
            events.push(event);
        }
        let result = worker.join().expect("process worker should join");
        if let Value::Struct { fields, .. } = result {
            assert!(matches!(fields.get("success"), Some(Value::Bool(true))));
            assert!(matches!(
                fields.get("stdout"),
                Some(Value::Str(value)) if value.as_ref() == "token-[REDACTED]\n"
            ));
            assert!(matches!(
                fields.get("stderr"),
                Some(Value::Str(value)) if value.as_ref() == "err-[REDACTED]\n"
            ));
        } else {
            panic!("expected ProcessResult");
        }
        assert!(events.iter().any(|event| match event {
            Value::Struct { fields, .. } => fields.get("data").is_some_and(|data| {
                matches!(data, Value::Str(value) if value.contains("[REDACTED]"))
            }),
            _ => false,
        }));
        assert!(events.iter().any(|event| matches!(
            event,
            Value::Struct { fields, .. }
                if matches!(fields.get("eof"), Some(Value::Bool(true)))
        )));
    }

    #[cfg(unix)]
    #[test]
    fn test_spawn_process_cancel_file_terminates_child_and_reports_cancellation() {
        let cancel_path =
            std::env::temp_dir().join(format!("kujo-process-cancel-{}", std::process::id()));
        let _ = std::fs::remove_file(&cancel_path);
        let mut options = DictMap::default();
        options
            .insert(Arc::from("cancel_file"), string_value(cancel_path.to_string_lossy().as_ref()));
        let args = vec![string_value("sh"), string_value("-c"), string_value("sleep 5")];
        let started = std::time::Instant::now();
        let worker = std::thread::spawn(move || {
            handle("spawn_process", &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))])
                .expect("spawn_process should return a result")
        });
        std::thread::sleep(Duration::from_millis(50));
        std::fs::write(&cancel_path, "cancel").expect("cancel marker should be writable");
        let result = worker.join().expect("cancelled process worker should join");
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "descendant process kept cancellation pipes open"
        );
        let _ = std::fs::remove_file(cancel_path);
        match result {
            Value::Struct { fields, .. } => {
                assert!(matches!(fields.get("cancelled"), Some(Value::Bool(true))));
                assert!(matches!(fields.get("timed_out"), Some(Value::Bool(false))));
                assert!(matches!(fields.get("success"), Some(Value::Bool(false))));
            }
            other => panic!("expected ProcessResult, got {:?}", other),
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_spawn_process_accepts_bounded_binary_stdin() {
        let mut options = DictMap::default();
        options.insert(Arc::from("stdin"), Value::bytes(b"hello\0world".to_vec()));
        let args = vec![string_value("sh"), string_value("-c"), string_value("cat")];
        let result = handle(
            "spawn_process",
            &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))],
        )
        .expect("spawn_process should return a result");
        match result {
            Value::Struct { fields, .. } => {
                assert!(matches!(fields.get("success"), Some(Value::Bool(true))));
                assert!(matches!(
                    fields.get("stdout"),
                    Some(Value::Str(value)) if value.as_bytes() == b"hello\0world"
                ));
            }
            other => panic!("expected ProcessResult, got {:?}", other),
        }
    }

    #[test]
    fn test_process_stdin_rejects_oversized_input_before_spawn() {
        let mut options = DictMap::default();
        options.insert(Arc::from("stdin"), Value::bytes(vec![0_u8; MAX_PROCESS_STDIN_BYTES + 1]));
        let args = vec![string_value("definitely-not-executed")];
        let result = handle(
            "spawn_process",
            &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))],
        )
        .expect("spawn_process should reject options");
        assert!(matches!(
            result,
            Value::Error(message) if message.contains("stdin exceeds the maximum supported size")
        ));
    }

    #[test]
    fn test_process_stdin_child_helper() {
        if std::env::var_os("KUJO_PROCESS_STDIN_CHILD").is_none() {
            return;
        }
        use std::io::Read as _;
        let mut received = Vec::new();
        std::io::stdin().read_to_end(&mut received).expect("child should read stdin");
        assert_eq!(received, b"cross-platform\0stdin");
    }

    #[test]
    fn test_spawn_process_stdin_cross_platform() {
        let exe_path = std::env::current_exe().expect("current test executable should exist");
        let args = vec![
            string_value(exe_path.to_string_lossy().as_ref()),
            string_value("--exact"),
            string_value(
                "interpreter::native_functions::system::tests::test_process_stdin_child_helper",
            ),
            string_value("--nocapture"),
        ];
        let mut env = DictMap::default();
        env.insert(Arc::from("KUJO_PROCESS_STDIN_CHILD"), string_value("1"));
        let mut options = DictMap::default();
        options.insert(Arc::from("env"), Value::Dict(Arc::new(env)));
        options.insert(Arc::from("stdin"), Value::bytes(b"cross-platform\0stdin".to_vec()));
        let result = handle(
            "spawn_process",
            &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))],
        )
        .expect("spawn_process should return the child test result");
        assert!(matches!(
            result,
            Value::Struct { fields, .. }
                if matches!(fields.get("success"), Some(Value::Bool(true)))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn test_process_stdin_inherited_by_descendant_cannot_delay_completion() {
        let mut options = DictMap::default();
        options.insert(Arc::from("stdin"), Value::bytes(vec![b'A'; 1024 * 1024]));
        options.insert(Arc::from("timeout_ms"), Value::Int(100));
        let args = vec![
            string_value("sh"),
            string_value("-c"),
            string_value("(sleep 5) <&0 >&- 2>&- & exit 0"),
        ];
        let started = Instant::now();
        let result = handle(
            "spawn_process",
            &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))],
        )
        .expect("spawn_process should return a bounded result");
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(matches!(
            result,
            Value::Struct { fields, .. }
                if matches!(fields.get("timed_out"), Some(Value::Bool(false)))
                    && matches!(fields.get("success"), Some(Value::Bool(true)))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn test_process_stdin_broken_pipe_preserves_successful_result() {
        let mut options = DictMap::default();
        options.insert(Arc::from("stdin"), Value::bytes(vec![b'A'; 1024 * 1024]));
        let args =
            vec![string_value("sh"), string_value("-c"), string_value("head -c 1 >/dev/null")];
        let result = handle(
            "spawn_process",
            &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))],
        )
        .expect("spawn_process should preserve the child result");
        assert!(matches!(
            result,
            Value::Struct { fields, .. }
                if matches!(fields.get("success"), Some(Value::Bool(true)))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn test_process_stdin_descriptor_is_read_only() {
        let mut options = DictMap::default();
        options.insert(Arc::from("stdin"), Value::bytes(b"bounded".to_vec()));
        let args = vec![
            string_value("sh"),
            string_value("-c"),
            string_value("if printf X >&0 2>/dev/null; then exit 1; else exit 0; fi"),
        ];
        let result = handle(
            "spawn_process",
            &[Value::Array(Arc::new(args)), Value::Dict(Arc::new(options))],
        )
        .expect("spawn_process should return the child result");
        assert!(matches!(
            result,
            Value::Struct { fields, .. }
                if matches!(fields.get("success"), Some(Value::Bool(true)))
        ));
    }

    #[test]
    fn test_execute_status_returns_process_result_struct() {
        let result = handle("execute_status", &[string_value("echo kujo")]).unwrap();
        match result {
            Value::Struct { name, fields } => {
                assert_eq!(name, "ProcessResult");
                assert!(matches!(fields.get("exitcode"), Some(Value::Int(_))));
                assert!(matches!(fields.get("stdout"), Some(Value::Str(_))));
                assert!(matches!(fields.get("stderr"), Some(Value::Str(_))));
                assert!(matches!(fields.get("success"), Some(Value::Bool(_))));
                assert!(matches!(fields.get("timed_out"), Some(Value::Bool(_))));
                assert!(matches!(fields.get("cancelled"), Some(Value::Bool(false))));
                assert!(matches!(fields.get("stdout_truncated"), Some(Value::Bool(_))));
                assert!(matches!(fields.get("stderr_truncated"), Some(Value::Bool(_))));
            }
            other => panic!("Expected ProcessResult struct from execute_status, got {:?}", other),
        }
    }

    #[test]
    fn test_pipe_commands_rejects_invalid_argument_shape() {
        let non_array_result = handle("pipe_commands", &[Value::Int(1)]).unwrap();
        assert!(matches!(
            non_array_result,
            Value::Error(message) if message == "pipe_commands requires an array of command arrays"
        ));

        let empty_commands_result =
            handle("pipe_commands", &[Value::Array(Arc::new(vec![]))]).unwrap();
        assert!(matches!(
            empty_commands_result,
            Value::Error(message) if message == "pipe_commands requires a non-empty array of commands"
        ));

        let invalid_command_shape = handle(
            "pipe_commands",
            &[Value::Array(Arc::new(vec![Value::Str(Arc::new("echo".to_string()))]))],
        )
        .unwrap();
        assert!(matches!(
            invalid_command_shape,
            Value::Error(message) if message == "pipe_commands requires an array of command arrays"
        ));

        let invalid_command_arg = handle(
            "pipe_commands",
            &[Value::Array(Arc::new(vec![Value::Array(Arc::new(vec![Value::Int(1)]))]))],
        )
        .unwrap();
        assert!(matches!(
            invalid_command_arg,
            Value::Error(message) if message == "Each command must be an array of strings"
        ));
    }

    #[test]
    fn test_pipe_commands_returns_string_output_for_single_command_pipeline() {
        let exe_path = std::env::current_exe().expect("current exe path should be available");
        let command = Value::Array(Arc::new(vec![
            Value::Str(Arc::new(exe_path.to_string_lossy().to_string())),
            Value::Str(Arc::new("--help".to_string())),
        ]));

        let result = handle("pipe_commands", &[Value::Array(Arc::new(vec![command]))]).unwrap();
        assert!(matches!(result, Value::Str(_)));
    }

    #[test]
    fn test_process_api_strict_arity_rejects_extra_arguments() {
        let spawn_extra = handle(
            "spawn_process",
            &[
                Value::Array(Arc::new(vec![Value::Str(Arc::new("echo".to_string()))])),
                Value::Dict(Arc::new(DictMap::default())),
                Value::Int(1),
            ],
        )
        .unwrap();
        assert!(matches!(
            spawn_extra,
            Value::Error(message)
                if message
                    == "spawn_process requires an array of command arguments and optional options"
        ));

        let pipe_extra = handle(
            "pipe_commands",
            &[
                Value::Array(Arc::new(vec![Value::Array(Arc::new(vec![Value::Str(Arc::new(
                    "echo".to_string(),
                ))]))])),
                Value::Dict(Arc::new(DictMap::default())),
                Value::Int(1),
            ],
        )
        .unwrap();
        assert!(matches!(
            pipe_extra,
            Value::Error(message)
                if message
                    == "pipe_commands requires an array of command arrays and optional options"
        ));

        let execute_status_extra =
            handle("execute_status", &[string_value("echo ok"), Value::Int(1), Value::Int(2)])
                .unwrap();
        assert!(matches!(
            execute_status_extra,
            Value::Error(message)
                if message == "execute_status() expects 1-2 arguments (command, [options])"
        ));
    }
}

/// Read at most limit + 1 bytes; preserve whitespace and reject lossy decoding.
fn read_bounded_utf8(reader: impl Read, limit: usize) -> Result<String, String> {
    let mut bytes = Vec::new();
    reader
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "read_stdin() could not read input".to_string())?;
    if bytes.len() > limit {
        return Err("read_stdin() input exceeds byte limit".to_string());
    }
    String::from_utf8(bytes).map_err(|_| "read_stdin() input is not valid UTF-8".to_string())
}

#[cfg(test)]
mod bounded_stdin_tests {
    use super::read_bounded_utf8;
    use std::io::Cursor;

    #[test]
    fn bounded_stdin_preserves_exact_bytes_and_rejects_overflow_and_invalid_utf8() {
        assert_eq!(read_bounded_utf8(Cursor::new(b" a\n"), 3).unwrap(), " a\n");
        assert_eq!(read_bounded_utf8(Cursor::new(b""), 1).unwrap(), "");
        assert!(read_bounded_utf8(Cursor::new(b"abcd"), 3).unwrap_err().contains("exceeds"));
        assert!(read_bounded_utf8(Cursor::new([0xff]), 1).unwrap_err().contains("UTF-8"));
        let mut input = Cursor::new(b"abcdefgh");
        assert!(read_bounded_utf8(&mut input, 3).is_err());
        assert_eq!(input.position(), 4);
    }
}
