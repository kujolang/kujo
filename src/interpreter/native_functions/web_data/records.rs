//! Cursor positions refer to raw source bytes. Never decode an incomplete tail.
use super::*;

pub(super) fn read(args: &[Value]) -> Result<Value, String> {
    let csv = match text(&args[1])? {
        "csv" => true,
        "jsonl" => false,
        _ => return Err("expected csv or jsonl".into()),
    };
    let offset = match args[2] {
        Value::Int(n) if n >= 0 => n as u64,
        _ => return Err("invalid offset".into()),
    };
    let limit = size(&args[3], 65536)? as usize;
    let budget = size(&args[4], 1048576)? as usize;
    let mut file = regular(Path::new(text(&args[0])?), i64::MAX as u64)?;
    let total = file.metadata().map_err(io)?.len();
    if offset > total {
        return Err("offset beyond EOF".into());
    }
    file.seek(SeekFrom::Start(offset)).map_err(io)?;
    read_batch(file, offset, total, limit, budget, csv)
}

fn read_batch(
    mut file: impl Read,
    offset: u64,
    total: u64,
    limit: usize,
    budget: usize,
    csv: bool,
) -> Result<Value, String> {
    let n = (total - offset).min(budget as u64 + 1) as usize;
    // The byte limit is a ceiling. Small row requests rarely need all of it.
    let mut buf = Vec::new();
    let mut refill = |buf: &mut Vec<u8>| -> Result<(), String> {
        let old = buf.len();
        let next = n.min((old * 2).max(4096));
        // A final one-byte lookahead must not double the allocation.
        buf.reserve_exact(next - old);
        buf.resize(next, 0);
        file.read_exact(&mut buf[old..]).map_err(io)
    };
    let mut rows = Vec::new();
    let mut quoted = false;
    let mut end = 0;
    let mut count = 0;
    let mut i = 0;
    while i < n.min(budget) {
        if i == buf.len() {
            refill(&mut buf)?;
        }
        let byte = buf[i];
        i += 1;
        if csv && byte == b'"' {
            quoted = !quoted;
        }
        if !quoted && (byte == b'\n' || csv && byte == b'\r') {
            if byte == b'\r' && i == buf.len() && i < n {
                refill(&mut buf)?;
            }
            if byte == b'\r' && buf.get(i) == Some(&b'\n') {
                if i == budget {
                    break;
                }
                i += 1;
            }
        } else if offset + i as u64 != total {
            continue;
        }
        let start = end;
        end = i;
        let mut record = &buf[start..end];
        if offset == 0 && start == 0 {
            record = record.strip_prefix(b"\xef\xbb\xbf").unwrap_or(record);
        }
        if csv {
            if record.iter().all(|b| matches!(b, b'\r' | b'\n')) {
                continue;
            }
        } else {
            if record.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            let row = serde_json::from_slice(record).map_err(|e| {
                format!("invalid JSONL at byte {}, column {}", offset + start as u64, e.column())
            })?;
            rows.push(
                decoded(row).map_err(|_| {
                    format!("JSONL nesting limit at byte {}", offset + start as u64)
                })?,
            );
        }
        count += 1;
        if count == limit {
            break;
        }
    }
    if end == 0 && offset < total {
        return Err(format!("record at byte {offset} exceeds {budget} bytes"));
    }
    let rows = if csv {
        let body = std::str::from_utf8(&buf[..end])
            .map_err(|e| format!("invalid UTF-8 at byte {}", offset + e.valid_up_to() as u64))?;
        // csv::Reader strips a signature at the beginning of every new reader.
        // At a resumed cursor U+FEFF is field data. A skipped blank record
        // keeps the decoder from treating that field as an encoding marker.
        let prefixed;
        let body = if offset != 0 && body.starts_with("\u{feff}") {
            prefixed = format!("\n{body}");
            prefixed.as_str()
        } else {
            body
        };
        crate::builtins::parse_csv_rows(body)
            .map_err(|e| format!("CSV batch at byte {offset}: {e}"))?
    } else {
        Value::Array(Arc::new(rows))
    };
    let next = offset + end as u64;
    Ok(Value::Dict(Arc::new(
        [
            ("rows".into(), rows),
            ("offset".into(), Value::Int(next as i64)),
            ("eof".into(), Value::Bool(next == total)),
        ]
        .into_iter()
        .collect(),
    )))
}

#[test]
fn small_batches_do_not_read_the_full_budget() {
    let data = b"x,y\n".repeat(300_000);
    let mut cursor = std::io::Cursor::new(&data);
    read_batch(&mut cursor, 0, data.len() as u64, 1, 1_048_576, true).unwrap();
    assert_eq!(cursor.position(), 4096);
}
