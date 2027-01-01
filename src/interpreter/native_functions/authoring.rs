//! Small data transformations shared by the interpreter and bytecode VM.
#[cfg(not(target_family = "wasm"))]
use super::filesystem;
use super::{collections::sort_value_order, io, Interpreter, Value};
use crate::{
    builtins,
    interpreter::DictMap,
    runtime_limits::{MAX_FILE_IO_BYTES, MAX_GENERATED_SEQUENCE_ITEMS},
};
use std::{collections::HashSet, sync::Arc};

pub(crate) const HELP: &[(&str, &str, &str)] = &[
    ("read_json", "path", "value"),
    ("read_jsonl", "path", "array"),
    ("print_json", "value", "prints one JSON value"),
    ("write_json", "path,value", "bool; create only"),
    ("write_jsonl", "path,rows", "bool; create only"),
    ("graph_bfs", "edges,start", "array of reachable integer nodes in breadth-first order"),
    ("shortest_path", "edges,start,end", "array of nodes or empty if unreachable"),
    ("config_flag", "mapping,key", "bool; absent is false, present must be boolean"),
    ("lookup_many", "mapping,keys,fallback", "array in key order with defaults for missing keys"),
    ("where_eq", "rows,field,value", "matching rows in input order"),
    ("sum_field", "rows,field", "checked numeric total"),
    ("group_by", "rows,field", "dict of arrays"),
    ("count_by", "rows,field", "dict of counts"),
    ("sum_by", "rows,field,amountField", "dict of sums"),
    ("index_by", "rows,field", "dict; last wins"),
    ("distinct_by", "rows,field", "array; first wins"),
    ("pluck", "rows,field", "array of values"),
    ("sort_by_key", "rows,field", "array; ascending stable"),
    ("top_k", "rows,field,k", "array; descending stable"),
    ("weighted_rank", "rows,weights", "array; descending weighted sum"),
    ("text_chunks", "text,width,stride", "array of word chunks including partials"),
    (
        "fit_budget",
        "costs,limit,prefixCount",
        "array; prefix plus longest fitting contiguous suffix",
    ),
    ("batches", "items,size", "array of arrays including final partial"),
];

fn field(row: &Value, key: &str) -> Result<Value, String> {
    row.dictionary_get(key).ok_or_else(|| format!("missing field '{key}'"))
}

fn number(v: &Value) -> Result<f64, String> {
    match v {
        Value::Int(n) => Ok(*n as f64),
        Value::Float(n) if n.is_finite() => Ok(*n),
        _ => Err("expected a finite number".into()),
    }
}

fn add(a: &Value, b: &Value) -> Result<Value, String> {
    if let (Value::Int(x), Value::Int(y)) = (a, b) {
        return x.checked_add(*y).map(Value::Int).ok_or_else(|| "integer sum overflow".into());
    }
    let n = number(a)? + number(b)?;
    if !n.is_finite() {
        return Err("sum overflow".into());
    }
    Ok(Value::Float(n))
}

fn records(name: &str, rows: &[Value], key: &str, extra: &[Value]) -> Result<Value, String> {
    let mut map = DictMap::default();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for row in rows {
        let v = field(row, key)?;
        if name == "pluck" {
            out.push(v);
            continue;
        }
        let k: Arc<str> = match v {
            Value::Str(s) => Arc::from(s.as_str()),
            Value::Int(n) => Arc::from(n.to_string()),
            _ => return Err("group key must be a string or integer".into()),
        };
        match name {
            "group_by" => {
                if let Value::Array(a) = map.entry(k).or_insert_with(|| Value::array(vec![])) {
                    Arc::make_mut(a).push(row.clone())
                }
            }
            "index_by" => {
                map.insert(k, row.clone());
            }
            "distinct_by" => {
                if seen.insert(k) {
                    out.push(row.clone())
                }
            }
            "count_by" | "sum_by" => {
                let amount = match extra {
                    [Value::Str(s)] => field(row, s)?,
                    _ => Value::Int(1),
                };
                let slot = map.entry(k).or_insert(Value::Int(0));
                *slot = add(slot, &amount)?;
            }
            _ => unreachable!(),
        }
    }
    Ok(if matches!(name, "pluck" | "distinct_by") { Value::array(out) } else { Value::dict(map) })
}

fn ranked(
    rows: &[Value],
    key: Option<&str>,
    weights: &[(String, f64)],
    limit: usize,
    desc: bool,
) -> Result<Value, String> {
    let mut scored = Vec::with_capacity(rows.len());
    for row in rows {
        let score = if let Some(key) = key {
            field(row, key)?
        } else {
            let mut total = 0.;
            for (k, w) in weights {
                total += number(&field(row, k)?)? * w;
            }
            Value::Float(total)
        };
        if !matches!(score, Value::Str(_)) {
            number(&score)?;
        }
        scored.push((score, row));
    }
    scored.sort_by(
        |a, b| if desc { sort_value_order(&b.0, &a.0) } else { sort_value_order(&a.0, &b.0) },
    );
    Ok(Value::array(scored.into_iter().take(limit).map(|(_, r)| r.clone()).collect()))
}

fn budget(costs: &[Value], limit: i64, prefix: usize) -> Result<Value, String> {
    if prefix > costs.len() || limit < 0 {
        return Err("invalid budget or prefix".into());
    }
    let mut remaining = limit;
    let mut start = costs.len();
    for i in (0..prefix).chain((prefix..costs.len()).rev()) {
        let Value::Int(n) = costs[i] else { return Err("expected integer costs".into()) };
        if n < 0 {
            return Err("negative cost".into());
        }
        if i < prefix {
            if n > remaining {
                return Err("prefix exceeds budget".into());
            }
            remaining -= n;
        } else if i + 1 == start && n <= remaining {
            remaining -= n;
            start = i;
        }
    }
    Ok(Value::array([&costs[..prefix], &costs[start..]].concat()))
}

fn positive(n: i64) -> Result<usize, String> {
    usize::try_from(n)
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| "expected positive size and stride".into())
}

fn windows<T>(
    items: &[T],
    size: i64,
    step: i64,
    partial: bool,
    mut make: impl FnMut(&[T]) -> Value,
) -> Result<Value, String> {
    let size = positive(size)?;
    let step = positive(step)?;
    let mut out = Vec::new();
    let mut count = 0usize;
    for start in (0..items.len()).step_by(step) {
        let end = start.saturating_add(size).min(items.len());
        if !partial && end - start < size {
            break;
        }
        count = count.saturating_add(end - start);
        if count > MAX_GENERATED_SEQUENCE_ITEMS {
            return Err(format!("window output exceeds {MAX_GENERATED_SEQUENCE_ITEMS} elements"));
        }
        out.push(make(&items[start..end]));
    }
    Ok(Value::array(out))
}

// Sparse integer labels avoid allocating by maximum node ID. The queue
// doubles as deterministic discovery order, independent of hash iteration.
fn traverse(edges: &[Value], start: i64, target: Option<i64>) -> Result<Value, String> {
    use std::collections::HashMap;
    if edges.len() > MAX_GENERATED_SEQUENCE_ITEMS {
        return Err("too many edges".into());
    }
    let mut next = HashMap::<i64, Vec<i64>>::new();
    for edge in edges {
        let Value::Array(pair) = edge else { return Err("expected edge pairs".into()) };
        let [Value::Int(a), Value::Int(b)] = pair.as_slice() else {
            return Err("expected pairs of integer nodes".into());
        };
        next.entry(*a).or_default().push(*b);
    }
    let mut parent = HashMap::from([(start, start)]);
    let mut order = vec![start];
    let mut head = 0;
    while head < order.len() {
        let node = order[head];
        head += 1;
        if Some(node) == target {
            let mut path = vec![Value::Int(node)];
            let mut cursor = node;
            while cursor != start {
                cursor = parent[&cursor];
                path.push(Value::Int(cursor));
            }
            path.reverse();
            return Ok(Value::array(path));
        }
        for &dest in next.get(&node).into_iter().flatten() {
            if let std::collections::hash_map::Entry::Vacant(slot) = parent.entry(dest) {
                if order.len() >= MAX_GENERATED_SEQUENCE_ITEMS {
                    return Err("too many reachable nodes".into());
                }
                slot.insert(node);
                order.push(dest);
            }
        }
    }
    if target.is_some() {
        return Ok(Value::array(vec![]));
    }
    Ok(Value::array(order.into_iter().map(Value::Int).collect()))
}

fn run(interp: &mut Interpreter, name: &str, args: &[Value]) -> Result<Value, String> {
    use Value::{Array, Bool, Int, Str};
    match (name, args) {
        ("graph_bfs", [Array(edges), Int(start)]) => traverse(edges, *start, None),
        ("shortest_path", [Array(edges), Int(start), Int(end)]) => {
            traverse(edges, *start, Some(*end))
        }
        ("config_flag", [map, Str(key)]) if map.dictionary_len().is_some() => {
            match map.dictionary_get(key) {
                None => Ok(Bool(false)),
                Some(Bool(enabled)) => Ok(Bool(enabled)),
                Some(_) => Err("expected a boolean flag".into()),
            }
        }
        ("lookup_many", [map, Array(keys), fallback]) if map.dictionary_len().is_some() => {
            if keys.len() > MAX_GENERATED_SEQUENCE_ITEMS {
                return Err("too many keys".into());
            }
            let mut out = Vec::with_capacity(keys.len());
            for key in keys.iter() {
                let v = match key {
                    Str(s) => map.dictionary_get(s),
                    Int(i) => map.dictionary_get(&i.to_string()),
                    _ => return Err("expected text or integer keys".into()),
                };
                out.push(v.unwrap_or_else(|| fallback.clone()));
            }
            Ok(Value::array(out))
        }
        ("where_eq", [Array(rows), Str(key), expected]) => {
            let mut out = Vec::new();
            for row in rows.iter() {
                if Value::equals(&field(row, key)?, expected) {
                    if out.len() >= MAX_GENERATED_SEQUENCE_ITEMS {
                        return Err("too many matches".into());
                    }
                    out.push(row.clone());
                }
            }
            Ok(Value::array(out))
        }
        ("sum_field", [Array(rows), Str(key)]) => {
            rows.iter().try_fold(Int(0), |sum, row| add(&sum, &field(row, key)?))
        }
        #[cfg(not(target_family = "wasm"))]
        ("read_json" | "read_jsonl", [Str(path)]) => {
            let data = filesystem::read_text_value(path);
            let Str(text) = data else { return Ok(data) };
            if name == "read_json" {
                return builtins::parse_json(&text);
            }
            let mut rows = Vec::new();
            for (i, line) in text.lines().enumerate() {
                if i >= MAX_GENERATED_SEQUENCE_ITEMS {
                    return Err("too many JSONL records".into());
                }
                rows.push(builtins::parse_json(line).map_err(|e| format!("line {}: {e}", i + 1))?);
            }
            Ok(Value::array(rows))
        }
        ("print_json", [v]) => {
            Ok(io::handle(interp, "print", &[Value::str(builtins::to_json(v)?)]).unwrap())
        }
        #[cfg(not(target_family = "wasm"))]
        ("write_json" | "write_jsonl", [p @ Str(_), v]) => {
            let text = if name == "write_jsonl" {
                let Array(rows) = v else { return Err("expected array".into()) };
                let mut text = String::new();
                for row in rows.iter() {
                    text.push_str(&builtins::to_json(row)?);
                    text.push('\n');
                    if text.len() > MAX_FILE_IO_BYTES {
                        return Err("file size limit exceeded".into());
                    }
                }
                text
            } else {
                builtins::to_json(v)?
            };
            Ok(filesystem::handle(interp, "write_file", &[p.clone(), Value::str(text)]).unwrap())
        }
        ("windows", [Array(a), Int(n), Int(step), Bool(partial)]) => {
            windows(a, *n, *step, *partial, |v| Value::array(v.to_vec()))
        }
        ("batches", [Array(a), Int(n)]) => windows(a, *n, *n, true, |v| Value::array(v.to_vec())),
        ("text_chunks", [Str(s), Int(n), Int(step)]) => {
            let words: Vec<_> = s.split_whitespace().collect();
            let mut bytes = 0usize;
            let out = windows(&words, *n, *step, true, |v| {
                bytes = bytes
                    .saturating_add(v.iter().map(|s| s.len()).sum::<usize>())
                    .saturating_add(v.len() - 1);
                if bytes > MAX_FILE_IO_BYTES {
                    Value::Null
                } else {
                    Value::str(v.join(" "))
                }
            })?;
            if bytes > MAX_FILE_IO_BYTES {
                return Err("chunk output exceeds byte limit".into());
            }
            Ok(out)
        }
        ("fit_budget", [Array(costs), Int(limit), Int(prefix)]) => {
            budget(costs, *limit, usize::try_from(*prefix).map_err(|_| "invalid prefix")?)
        }
        ("weighted_rank", [Array(rows), w]) => {
            let mut keys = w.dictionary_keys().ok_or("expected dictionary weights")?;
            keys.sort();
            let mut weights = Vec::new();
            for k in keys {
                let weight = number(&field(w, &k)?)?;
                weights.push((k, weight));
            }
            ranked(rows, None, &weights, rows.len(), true)
        }
        ("sort_by_key", [Array(rows), Str(key)]) => ranked(rows, Some(key), &[], rows.len(), false),
        ("top_k", [Array(rows), Str(key), Int(k)]) if *k >= 0 => {
            ranked(rows, Some(key), &[], usize::try_from(*k).unwrap_or(usize::MAX), true)
        }
        ("sum_by", [Array(rows), Str(key), Str(_)]) => records(name, rows, key, &args[2..]),
        (
            "pluck" | "group_by" | "count_by" | "distinct_by" | "index_by",
            [Array(rows), Str(key)],
        ) => records(name, rows, key, &[]),
        _ => Err("invalid arguments".into()),
    }
}

pub(super) fn handle(interp: &mut Interpreter, name: &str, args: &[Value]) -> Option<Value> {
    if !(name == "windows" && args.len() == 4 || HELP.iter().any(|h| h.0 == name)) {
        return None;
    }
    Some(run(interp, name, args).unwrap_or_else(|e| Value::Error(format!("{name}(): {e}"))))
}
