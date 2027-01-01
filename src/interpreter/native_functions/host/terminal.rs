use super::*;
use crate::interpreter::native_functions::system;
use crossterm::{
    event::{self, Event, KeyEventKind},
    terminal,
};
use std::{
    io::IsTerminal,
    sync::{atomic::AtomicBool, Mutex},
    time::{Duration, Instant},
};
static TERMINAL: Mutex<()> = Mutex::new(());
struct Restore(bool);
impl Drop for Restore {
    fn drop(&mut self) {
        if self.0 {
            let _ = terminal::disable_raw_mode();
        }
    }
}
pub(super) fn call(name: &str, a: &[Value], cancel: Option<&AtomicBool>) -> io::Result<Value> {
    match (name, a) {
        ("terminal_is_tty", [Value::Str(s)]) => Ok(Value::Bool(match s.as_str() {
            "stdin" => io::stdin().is_terminal(),
            "stdout" => io::stdout().is_terminal(),
            "stderr" => io::stderr().is_terminal(),
            _ => return Err(invalid("unknown stream")),
        })),
        ("terminal_size", []) => {
            if !io::stdout().is_terminal() {
                return Ok(Value::Null);
            }
            let (w, h) = terminal::size()?;
            Ok(Value::array(vec![Value::Int(w.into()), Value::Int(h.into())]))
        }
        ("terminal_key", [Value::Int(ms)]) if (0..=60000).contains(ms) => {
            if !io::stdin().is_terminal() {
                return Err(invalid("terminal required"));
            }
            let _lock = TERMINAL.try_lock().map_err(|_| invalid("terminal busy"))?;
            system::install_process_signal_handler();
            let original = terminal::is_raw_mode_enabled()?;
            if !original {
                terminal::enable_raw_mode()?
            }
            let mut restore = Restore(!original);
            let result = read_key(Duration::from_millis(*ms as u64), cancel);
            if restore.0 {
                terminal::disable_raw_mode()?;
                restore.0 = false;
            }
            result
        }
        _ => Err(invalid("invalid terminal arguments")),
    }
}

fn read_key(timeout: Duration, cancel: Option<&AtomicBool>) -> io::Result<Value> {
    let start = Instant::now();
    loop {
        if system::process_cancel_signal().is_some()
            || cancel.is_some_and(|v| v.load(Ordering::Relaxed))
        {
            return Err(io::Error::other("interrupted"));
        }
        if event::poll(timeout.saturating_sub(start.elapsed()).min(Duration::from_millis(20)))? {
            if let Event::Key(k) = event::read()? {
                if k.kind != KeyEventKind::Release {
                    return Ok(Value::array(vec![
                        Value::str(k.code.to_string()),
                        Value::Int(k.modifiers.bits().into()),
                    ]));
                }
            }
        }
        if start.elapsed() >= timeout {
            return Ok(Value::Null);
        }
    }
}
