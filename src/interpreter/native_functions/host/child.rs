use super::*;
use crate::interpreter::native_functions::system;
use std::{
    process::{Child, Command, Stdio},
    sync::{atomic::AtomicBool, mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
#[derive(Default)]
struct Drain {
    bytes: Vec<u8>,
    done: bool,
    failed: bool,
}
type Pipe = Arc<Mutex<Drain>>;
fn drain(mut reader: impl Read + Send + 'static, pipe: Pipe) -> io::Result<()> {
    thread::Builder::new().spawn(move || {
        let mut buf = [0; 16384];
        loop {
            let result = reader.read(&mut buf);
            let mut d = pipe.lock().unwrap();
            match result {
                Ok(0) => {
                    d.done = true;
                    break;
                }
                Ok(n) if d.bytes.len() + n <= LIMIT => d.bytes.extend_from_slice(&buf[..n]),
                Err(ref e) if e.kind() == io::ErrorKind::Interrupted => continue,
                _ => {
                    d.failed = true;
                    break;
                }
            }
        }
    })?;
    Ok(())
}
#[derive(Default)]
struct Writes {
    pending: usize,
    failed: bool,
}

pub(super) struct Managed {
    writes: Arc<Mutex<Writes>>,
    child: Child,
    #[cfg(windows)]
    job: system::command_job::CommandJob,
    input: Option<mpsc::SyncSender<Vec<u8>>>,
    pipes: [Pipe; 2],
    status: Option<i32>,
}
impl Managed {
    fn start(args: &[Value]) -> io::Result<Self> {
        let mut words = Vec::new();
        let mut budget = LIMIT;
        for v in args {
            let Value::Str(s) = v else { return Err(invalid("argv requires strings")) };
            budget = budget.checked_sub(s.len() + 1).ok_or_else(|| invalid("argv limit"))?;
            words.push(s.as_str())
        }
        if words.is_empty() || words.len() > 65536 || words[0].is_empty() {
            return Err(invalid("invalid argv"));
        }
        let mut cmd = Command::new(words[0]);
        cmd.args(&words[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        system::install_process_signal_handler();
        #[cfg(windows)]
        let (child, job) = system::command_job::CommandJob::spawn(&mut cmd)?;
        #[cfg(not(windows))]
        let child = cmd.spawn()?;
        let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(2);
        let mut m = Self {
            writes: Default::default(),
            child,
            #[cfg(windows)]
            job,
            input: Some(tx),
            pipes: Default::default(),
            status: None,
        };
        let mut w = m.child.stdin.take().unwrap();
        let writes = m.writes.clone();
        thread::Builder::new().spawn(move || {
            for b in rx {
                // Never hold the queue lock during blocking pipe I/O.
                let result = w.write_all(&b);
                let mut state = writes.lock().unwrap();
                state.pending -= 1;
                if result.is_err() {
                    state.failed = true;
                    break;
                }
            }
        })?;
        drain(m.child.stdout.take().unwrap(), m.pipes[0].clone())?;
        drain(m.child.stderr.take().unwrap(), m.pipes[1].clone())?;
        Ok(m)
    }
    fn stop(&mut self) {
        self.input = None;
        if self.status.is_some() {
            return;
        }
        #[cfg(unix)]
        {
            use rustix::process::{kill_process_group, Pid, Signal};
            let _ = kill_process_group(Pid::from_child(&self.child), Signal::KILL);
        }
        #[cfg(windows)]
        let _ = self.job.terminate();
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.status = Some(-1);
    }
    fn wait(&mut self, ms: i64, cancel: Option<&AtomicBool>) -> io::Result<Value> {
        if !(0..=86400000).contains(&ms) {
            return Err(invalid("timeout out of range"));
        }
        let start = Instant::now();
        loop {
            if system::process_cancel_signal().is_some()
                || cancel.is_some_and(|v| v.load(Ordering::Relaxed))
            {
                self.stop();
                return Err(io::Error::other("cancelled"));
            }
            if self.pipes.iter().any(|p| p.lock().unwrap().failed) {
                self.stop();
                return Err(io::Error::other("child read failure or output limit"));
            }
            let (failed, pending) = {
                let writes = self.writes.lock().unwrap();
                (writes.failed, writes.pending)
            };
            if failed {
                self.stop();
                return Err(io::Error::other("child stdin write failed"));
            }
            if pending == 0 && self.pipes.iter().all(|p| p.lock().unwrap().done) {
                if let Some(s) = self.child.try_wait()? {
                    let code = s.code().unwrap_or(-1);
                    self.status = Some(code);
                    return Ok(Value::Int(code.into()));
                }
            }
            if start.elapsed().as_millis() >= ms as u128 {
                return Ok(Value::Null);
            }
            thread::sleep(Duration::from_millis(2))
        }
    }
}
impl Drop for Managed {
    fn drop(&mut self) {
        self.stop()
    }
}
pub(super) fn call(
    h: &mut Handles,
    name: &str,
    a: &[Value],
    cancel: Option<&AtomicBool>,
) -> io::Result<Value> {
    if let ("child_start", [Value::Array(argv)]) = (name, a) {
        return Ok(h.insert(Resource::Process(Box::new(Managed::start(argv)?))));
    }
    let Some((Value::Int(id), rest)) = a.split_first() else {
        return Err(invalid("expected child handle"));
    };
    let Resource::Process(c) = h.get(*id)? else { return Err(invalid("not a child")) };
    match (name, rest) {
        ("child_write", [value]) => {
            let b = data(value)?;
            if b.len() > LIMIT {
                return Err(invalid("input too large"));
            }
            let tx = c.input.as_ref().ok_or_else(|| invalid("closed stdin"))?;
            let mut writes = c.writes.lock().unwrap();
            if writes.failed {
                return Err(io::Error::other("child stdin write failed"));
            }
            match tx.try_send(b.to_vec()) {
                Ok(()) => {
                    writes.pending += 1;
                    Ok(Value::Bool(true))
                }
                Err(mpsc::TrySendError::Full(_)) => Ok(Value::Bool(false)),
                _ => Err(invalid("broken pipe")),
            }
        }
        ("child_eof", []) => {
            c.input = None;
            Ok(Value::Null)
        }
        ("child_read", [Value::Str(s)]) => {
            let p = match s.as_str() {
                "stdout" => 0,
                "stderr" => 1,
                _ => return Err(invalid("unknown pipe")),
            };
            let mut d = c.pipes[p].lock().unwrap();
            if d.failed {
                return Err(invalid("read failed or output limit"));
            }
            if d.bytes.is_empty() && d.done {
                return Ok(Value::Null);
            }
            Ok(Value::bytes(std::mem::take(&mut d.bytes)))
        }
        ("child_wait", [Value::Int(ms)]) => c.wait(*ms, cancel),
        ("child_cancel", []) => {
            h.live.remove(id);
            Ok(Value::Null)
        }
        _ => Err(invalid("invalid child arguments")),
    }
}
