//! Per-interpreter handles. No global lookup and no handle reuse.
use super::{
    records::{self, error, LIMIT},
    Interpreter, Value,
};
use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write},
    sync::atomic::Ordering,
};
pub(crate) const BUILTINS: &[(&str, usize)] = &[
    ("stream_input", 1),
    ("stream_output", 2),
    ("stream_standard", 1),
    ("stream_read", 3),
    ("stream_write", 2),
    ("stream_seek", 2),
    ("stream_flush", 1),
    ("stream_close", 1),
    ("path_normalize", 1),
    ("path_relative", 2),
    ("glob_match", 2),
    ("tree_list", 1),
    ("tree_copy", 2),
    ("watch_start", 1),
    ("watch_poll", 1),
    ("watch_cancel", 1),
    ("child_start", 1),
    ("child_write", 2),
    ("child_eof", 1),
    ("child_read", 2),
    ("child_wait", 2),
    ("child_cancel", 1),
    ("terminal_is_tty", 1),
    ("terminal_size", 0),
    ("terminal_key", 1),
    // entries
];
#[derive(Default)]
pub(crate) struct Handles {
    // One exact pattern per interpreter. No path or match results are retained.
    last_glob: Option<Box<globset::GlobMatcher>>,
    next: i64,
    live: HashMap<i64, Resource>,
}
enum Resource {
    Process(Box<child::Managed>),
    Watcher(tree::Watch),
    Input(BufReader<File>),
    Output(File),
    Stdin,
    Stdout,
    Stderr,
}
impl Handles {
    fn insert(&mut self, v: Resource) -> Value {
        self.next += 1;
        self.live.insert(self.next, v);
        Value::Int(self.next)
    }
    fn get(&mut self, id: i64) -> io::Result<&mut Resource> {
        self.live.get_mut(&id).ok_or_else(|| invalid("closed handle"))
    }
}
fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg)
}
fn data(v: &Value) -> io::Result<&[u8]> {
    match v {
        Value::Str(s) => Ok(s.as_bytes()),
        Value::Bytes(b) => Ok(b),
        _ => Err(invalid("expected bytes or string")),
    }
}
fn chunk(r: &mut dyn BufRead, n: i64, sep: Option<u8>) -> io::Result<Value> {
    if !(1..=LIMIT as i64).contains(&n) {
        return Err(invalid("expected 1..8 MiB"));
    }
    let mut buf = Vec::new();
    if let Some(d) = sep {
        r.take(n as u64 + 1).read_until(d, &mut buf)?;
        if buf.len() > n as usize {
            return Err(invalid("record too long"));
        }
    } else {
        let bytes = r.fill_buf()?;
        let end = bytes.len().min(n as usize);
        buf.extend_from_slice(&bytes[..end]);
        r.consume(end)
    }
    Ok(if buf.is_empty() { Value::Null } else { Value::bytes(buf) })
}
fn run(i: &mut Interpreter, name: &str, args: &[Value]) -> io::Result<Value> {
    use Resource::*;
    if i.task_cancellation.as_ref().is_some_and(|v| v.load(Ordering::Relaxed)) {
        return Err(io::Error::other("cancelled"));
    }
    let h = &mut i.host;
    if matches!(
        name,
        "stream_input" | "stream_output" | "stream_standard" | "child_start" | "watch_start"
    ) && h.live.len() >= 64
    {
        return Err(invalid("handle limit"));
    }
    match (name, args) {
        (n, _) if n.starts_with("terminal_") => {
            terminal::call(name, args, i.task_cancellation.as_deref())
        }
        (n, _) if n.starts_with("child_") => {
            child::call(h, name, args, i.task_cancellation.as_deref())
        }
        (
            "path_normalize" | "path_relative" | "glob_match" | "tree_list" | "tree_copy"
            | "watch_start" | "watch_poll" | "watch_cancel",
            _,
        ) => tree::call(h, name, args),
        ("stream_input", [Value::Str(p)]) => {
            Ok(h.insert(Input(BufReader::new(File::open(p.as_str())?))))
        }
        ("stream_output", [Value::Str(p), Value::Bool(append)]) => Ok(h.insert(Output(
            File::options()
                .create(true)
                .write(true)
                .append(*append)
                .truncate(!append)
                .open(p.as_str())?,
        ))),
        ("stream_standard", [Value::Str(s)]) => Ok(h.insert(match s.as_str() {
            "stdin" => Stdin,
            "stdout" => Stdout,
            "stderr" => Stderr,
            _ => return Err(invalid("unknown stream")),
        })),
        ("stream_read", [Value::Int(id), Value::Int(n), delim]) => {
            let sep = match delim {
                Value::Null => None,
                Value::Int(v) => Some(u8::try_from(*v).map_err(|_| invalid("invalid delimiter"))?),
                _ => return Err(invalid("expected byte or null")),
            };
            match h.get(*id)? {
                Input(r) => chunk(r, *n, sep),
                Stdin => chunk(&mut io::stdin().lock(), *n, sep),
                _ => Err(invalid("not readable")),
            }
        }
        ("stream_write", [Value::Int(id), value]) => {
            let b = data(value)?;
            if b.len() > LIMIT {
                return Err(invalid("chunk too large"));
            }
            match h.get(*id)? {
                Output(w) => w.write_all(b)?,
                Stdout => return Ok(records::emit(i, value).unwrap_or_else(|e| e)),
                Stderr => io::stderr().lock().write_all(b)?,
                _ => return Err(invalid("not writable")),
            }
            Ok(Value::Null)
        }
        ("stream_seek", [Value::Int(id), Value::Int(n)]) if *n >= 0 => {
            let pos = SeekFrom::Start(*n as u64);
            match h.get(*id)? {
                Input(r) => r.seek(pos)?,
                Output(w) => w.seek(pos)?,
                _ => return Err(invalid("not seekable")),
            };
            Ok(Value::Null)
        }
        ("stream_close" | "stream_flush", [Value::Int(id)]) => {
            match h.get(*id)? {
                Output(w) => w.flush()?,
                Stdout => io::stdout().flush()?,
                Stderr => io::stderr().flush()?,
                Input(_) | Stdin => (),
                #[allow(unreachable_patterns)]
                _ => return Err(invalid("not a stream")),
            }
            if name == "stream_close" {
                h.live.remove(id);
            }
            Ok(Value::Null)
        }
        _ => Err(invalid(&format!("invalid arguments for {name}"))),
    }
}
pub(super) fn handle(i: &mut Interpreter, name: &str, args: &[Value]) -> Option<Value> {
    if name == "exit" && matches!(args, [] | [Value::Int(_)]) {
        i.host.live.clear();
    }
    if !BUILTINS.iter().any(|e| e.0 == name) {
        return None;
    }
    Some(run(i, name, args).unwrap_or_else(error))
}
mod child;
mod terminal;
mod tree;
