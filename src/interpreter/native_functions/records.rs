//! Bounded records, raw output and no-follow metadata for embedded programs.
use super::{callbacks, search, Interpreter, Value};
use crate::interpreter::{DictMap, NativeCapability};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    sync::{atomic::Ordering, Arc},
};

pub(super) const LIMIT: usize = 8 * 1024 * 1024;
pub(super) fn error(e: impl std::fmt::Display) -> Value {
    Value::Error(e.to_string())
}

fn entry(path: &Value, follow: bool, children: bool, leaves: bool) -> Result<Value, Value> {
    let path = search::path_from_value(path)?;
    let meta =
        if follow { fs::metadata(&path) } else { fs::symlink_metadata(&path) }.map_err(error)?;
    let mut row = DictMap::default();
    row.insert("directory".into(), Value::Bool(meta.is_dir()));
    row.insert("size".into(), Value::Int(meta.len().try_into().map_err(error)?));
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        row.insert("device".into(), Value::str(meta.dev().to_string()));
        row.insert("id".into(), Value::str(format!("{}:{}", meta.dev(), meta.ino())));
        row.insert("links".into(), Value::Bool(meta.nlink() > 1));
        row.insert("blocks".into(), Value::Int(meta.blocks().try_into().map_err(error)?));
    }
    if children && meta.is_dir() {
        let mut paths = Vec::new();
        #[cfg(unix)]
        let (mut size, mut blocks) = (0u64, 0u64);
        let mut budget = LIMIT;
        for item in fs::read_dir(path).map_err(error)? {
            let child = item.map_err(error)?.path();
            budget = budget
                .checked_sub(child.as_os_str().len() + 64)
                .ok_or_else(|| error("directory exceeds 8 MiB"))?;
            // Preserve hard links, directories and failed reads for the caller.
            #[cfg(unix)]
            if leaves {
                use std::os::unix::fs::MetadataExt;
                if let Ok(m) = fs::symlink_metadata(&child) {
                    if !m.is_dir() && m.nlink() == 1 {
                        size = size.checked_add(m.len()).ok_or_else(|| error("size overflow"))?;
                        blocks = blocks
                            .checked_add(m.blocks())
                            .ok_or_else(|| error("block overflow"))?;
                        continue;
                    }
                }
            }
            paths.push(child);
        }
        #[cfg(unix)]
        if leaves {
            row.insert("leaf_size".into(), Value::Int(size.try_into().map_err(error)?));
            row.insert("leaf_blocks".into(), Value::Int(blocks.try_into().map_err(error)?));
        }
        paths.sort_unstable();
        row.insert(
            "children".into(),
            Value::array(paths.iter().map(|p| search::path_value(p)).collect::<Result<_, _>>()?),
        );
    }
    Ok(Value::Dict(Arc::new(row)))
}

// serde's streaming reader must see an error, never a synthetic EOF, at the limit.
struct Limited<R> {
    reader: R,
    used: std::rc::Rc<std::cell::Cell<usize>>,
}
impl<R: Read> Read for Limited<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = LIMIT - self.used.get();
        if left == 0 {
            return Err(io::Error::other("JSON value exceeds 8 MiB"));
        }
        let length = left.min(buf.len());
        let n = self.reader.read(&mut buf[..length])?;
        self.used.set(self.used.get() + n);
        Ok(n)
    }
}

fn fold(
    interp: &mut Interpreter,
    path: &Value,
    separator: &str,
    initial: &Value,
    visitor: &Value,
) -> Result<Value, Value> {
    let mut plan = match visitor {
        Value::Array(spec) if matches!(initial, Value::Null) => {
            Some(super::record_plan::Plan::new(spec)?)
        }
        f if callbacks::callable(f) => None,
        _ => return Err(error("expected a record callback or plan with null initial state")),
    };
    if !matches!(separator, "json" | "raw") && separator.len() != 1 {
        return Err(error("expected json, raw or one separator byte"));
    }
    let input: Box<dyn Read> = if matches!(path, Value::Null) {
        Box::new(io::stdin())
    } else {
        interp.require_capability(NativeCapability::FilesystemRead, "io_record_fold")?;
        let path = search::path_from_value(path)?;
        Box::new(fs::File::open(&path).map_err(|e| error(format!("{}: {e}", path.display())))?)
    };
    let mut reader = BufReader::with_capacity(65536, input);
    let mut callback = callbacks::Callback::new(visitor);
    let mut state = initial.clone();
    let mut apply = |record: Value| -> Result<bool, Value> {
        if interp.task_cancellation.as_ref().is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(error("cancelled"));
        }
        if let Some(plan) = &mut plan {
            return plan.apply(interp, record);
        }
        state = callback.invoke(interp, &[std::mem::replace(&mut state, Value::Null), record]);
        match &state {
            Value::Error(_) | Value::ErrorObject { .. } => Err(state.clone()),
            Value::Dict(d) => Ok(!matches!(d.get("stop"), Some(Value::Bool(true)))),
            _ => Ok(true),
        }
    };
    if separator == "raw" {
        let mut body = String::new();
        reader.take(LIMIT as u64 + 1).read_to_string(&mut body).map_err(error)?;
        if body.len() > LIMIT {
            return Err(error("raw input exceeds 8 MiB"));
        }
        apply(Value::str(body))?;
    } else if separator == "json" {
        let used = std::rc::Rc::new(std::cell::Cell::new(0));
        let stream = serde_json::Deserializer::from_reader(Limited { reader, used: used.clone() })
            .into_iter::<serde_json::Value>();
        for value in stream {
            used.set(0);
            if !apply(crate::builtins::json_to_kujo_value(value.map_err(error)?))? {
                break;
            }
        }
    } else {
        let sep = separator.as_bytes()[0];
        let mut buf = Vec::new();
        loop {
            buf.clear();
            let n =
                reader.by_ref().take(LIMIT as u64 + 1).read_until(sep, &mut buf).map_err(error)?;
            if n == 0 {
                break;
            }
            if n > LIMIT {
                return Err(error("record exceeds 8 MiB"));
            }
            if buf.last() == Some(&sep) {
                buf.pop();
            }
            let record = match std::str::from_utf8(&buf) {
                Ok(s) => Value::str_ref(s),
                Err(_) => Value::bytes(buf.clone()),
            };
            if !apply(record)? {
                break;
            }
        }
    }
    Ok(match plan {
        Some(plan) => plan.finish(),
        None => state,
    })
}

pub(super) fn emit(interp: &Interpreter, value: &Value) -> Result<Value, Value> {
    let data: &[u8] = match value {
        Value::Str(s) => s.as_bytes(),
        Value::Bytes(b) => b,
        _ => return Err(error("expected string or bytes")),
    };
    if data.len() > LIMIT {
        return Err(error("output exceeds 8 MiB"));
    }
    if let Some(output) = interp.output_buffer() {
        output.lock().map_err(|_| error("output unavailable"))?.extend_from_slice(data)
    } else {
        io::stdout().lock().write_all(data).map_err(error)?
    }
    Ok(Value::Null)
}

pub(super) fn handle(interp: &mut Interpreter, name: &str, args: &[Value]) -> Option<Value> {
    let result = match (name, args) {
        ("io_record_fold", [path, Value::Str(sep), state, visitor]) => {
            fold(interp, path, sep, state, visitor)
        }
        ("io_entry", [path, Value::Bool(follow), Value::Bool(children)]) => {
            entry(path, *follow, *children, false)
        }
        #[cfg(unix)]
        ("io_entry", [path, Value::Bool(false), Value::Str(mode)]) if mode.as_str() == "leaves" => {
            entry(path, false, true, true)
        }
        ("io_emit", [data]) => emit(interp, data),
        ("io_record_fold" | "io_entry" | "io_emit", _) => {
            Err(error(format!("invalid arguments for {name}")))
        }
        _ => return None,
    };
    Some(result.unwrap_or_else(|e| e))
}
