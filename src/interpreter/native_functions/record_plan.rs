//! Reusable stream operators. The caller supplies already resolved columns,
//! paths and predicates. No language source is accepted by this layer.
use super::{
    callbacks,
    records::{emit, error, LIMIT},
    Interpreter, Value,
};
use crate::interpreter::DictMap;
use std::sync::Arc;

fn list(v: &Value) -> Result<&[Value], Value> {
    if let Value::Array(a) = v {
        Ok(a)
    } else {
        Err(error("expected array"))
    }
}
fn text(v: &Value) -> Result<&str, Value> {
    if let Value::Str(a) = v {
        Ok(a)
    } else {
        Err(error("expected string"))
    }
}
fn path(v: &Value) -> Result<&[Value], Value> {
    let path = list(v)?;
    if path.len() > 64 || path.iter().any(|key| !matches!(key, Value::Str(_) | Value::Int(_))) {
        return Err(error("invalid projection path"));
    }
    Ok(path)
}
fn lookup(mut v: &Value, keys: &[Value]) -> Result<Value, Value> {
    for key in keys {
        v = match (v, key) {
            (Value::Null, _) => return Ok(Value::Null),
            (Value::Dict(map), Value::Str(name)) => map.get(name.as_str()).unwrap_or(&Value::Null),
            (Value::Array(items), Value::Int(i)) => {
                let index = if *i < 0 { items.len() as i64 + *i } else { *i };
                items.get(index as usize).unwrap_or(&Value::Null)
            }
            _ => return Err(error("invalid index")),
        }
    }
    Ok(v.clone())
}
enum Projection<'a> {
    Get(&'a [Value]),
    Build(Vec<(&'a str, &'a [Value])>),
}
impl<'a> Projection<'a> {
    fn new(plan: &'a Value) -> Result<Self, Value> {
        let [op, args] = list(plan)? else { return Err(error("expected projection")) };
        match text(op)? {
            "get" => Ok(Self::Get(path(args)?)),
            "build" => {
                let mut fields = Vec::new();
                for pair in list(args)? {
                    let [name, keys] = list(pair)? else {
                        return Err(error("expected field and path"));
                    };
                    if fields.len() >= 512 {
                        return Err(error("field limit"));
                    }
                    fields.push((text(name)?, path(keys)?));
                }
                Ok(Self::Build(fields))
            }
            _ => Err(error("unknown projection")),
        }
    }
    fn apply(&self, item: &Value) -> Result<Value, Value> {
        match self {
            Self::Get(keys) => lookup(item, keys),
            Self::Build(fields) => {
                let mut object = DictMap::default();
                for (name, keys) in fields {
                    object.insert((*name).into(), lookup(item, keys)?);
                }
                Ok(Value::Dict(Arc::new(object)))
            }
        }
    }
}

struct Columns<'a> {
    delimiter: &'a str,
    convert: callbacks::Callback<'a>,
    key: usize,
    value: usize,
    totals: DictMap,
    budget: usize,
}
fn field<'a>(delimiter: &str, line: &'a str, n: usize) -> &'a str {
    if n == 0 {
        return line;
    }
    if delimiter == " " {
        line.split_whitespace().nth(n - 1).unwrap_or("")
    } else if line.is_empty() {
        ""
    } else {
        line.split(delimiter).nth(n - 1).unwrap_or("")
    }
}
impl Columns<'_> {
    fn add(&mut self, interp: &mut Interpreter, line: &str) -> Result<(), Value> {
        let key = field(self.delimiter, line, self.key);
        let raw = field(self.delimiter, line, self.value);
        let value = if let Some(n) = (raw.len() <= 18).then(|| raw.parse::<i64>().ok()).flatten() {
            Value::Int(n)
        } else {
            self.convert.invoke(interp, &[Value::str_ref(raw)])
        };
        if !self.totals.contains_key(key) {
            self.budget = self
                .budget
                .checked_sub(key.len() + 64)
                .ok_or_else(|| error("group budget exceeded"))?;
            self.totals.insert(key.into(), Value::Int(0));
        }
        let slot = self.totals.get_mut(key).unwrap();
        *slot = match (&*slot, value) {
            (Value::Int(a), Value::Int(b)) => {
                Value::Int(a.checked_add(b).ok_or_else(|| error("sum overflow"))?)
            }
            (Value::Float(a), Value::Int(b)) => Value::Float(a + b as f64),
            (Value::Int(a), Value::Float(b)) => Value::Float(*a as f64 + b),
            (Value::Float(a), Value::Float(b)) => Value::Float(a + b),
            (_, e @ (Value::Error(_) | Value::ErrorObject { .. })) => return Err(e),
            _ => return Err(error("expected numeric conversion")),
        };
        Ok(())
    }
}

struct Select<'a> {
    delimiter: &'a str,
    column: usize,
    divisor: i64,
    compare: &'a str,
    target: i64,
    output: usize,
    fallback: callbacks::Callback<'a>,
}

impl Select<'_> {
    fn matches(&mut self, interp: &mut Interpreter, line: &str) -> Result<bool, Value> {
        if self.compare == "all" {
            return Ok(true);
        }
        let token = field(self.delimiter, line, self.column);
        if let Some(mut n) = (token.len() <= 18).then(|| token.parse::<i64>().ok()).flatten() {
            if self.divisor != 0 {
                n %= self.divisor
            }
            return Ok(match self.compare {
                "==" => n == self.target,
                "!=" => n != self.target,
                ">" => n > self.target,
                ">=" => n >= self.target,
                "<" => n < self.target,
                "<=" => n <= self.target,
                _ => return Err(error("invalid comparison")),
            });
        }
        let args = [
            Value::str_ref(token),
            Value::Int(self.divisor),
            Value::str_ref(self.compare),
            Value::Int(self.target),
        ];
        match self.fallback.invoke(interp, &args) {
            Value::Bool(b) => Ok(b),
            e @ (Value::Error(_) | Value::ErrorObject { .. }) => Err(e),
            _ => Err(error("expected boolean predicate")),
        }
    }
}

enum Operation<'a> {
    Select(Select<'a>),
    Project(Projection<'a>),
    Sum(Columns<'a>),
    Count,
}
pub(super) struct Plan<'a> {
    op: Operation<'a>,
    count: i64,
    emitted: i64,
    last: Value,
}
impl<'a> Plan<'a> {
    pub(super) fn new(spec: &'a [Value]) -> Result<Self, Value> {
        let op = match spec {
            [name, sep, Value::Int(column), Value::Int(divisor), op, Value::Int(target), Value::Int(output), fallback]
                if text(name)? == "emit_field" =>
            {
                let delimiter = text(sep)?;
                let compare = text(op)?;
                if delimiter.chars().count() != 1
                    || *column < 0
                    || *output < 0
                    || !callbacks::callable(fallback)
                    || !matches!(compare, "all" | "==" | "!=" | ">" | ">=" | "<" | "<=")
                {
                    return Err(error("invalid field plan"));
                }
                Operation::Select(Select {
                    delimiter,
                    column: *column as usize,
                    divisor: *divisor,
                    compare,
                    target: *target,
                    output: *output as usize,
                    fallback: callbacks::Callback::new(fallback),
                })
            }
            [name, projection] if text(name)? == "emit_json" => {
                Operation::Project(Projection::new(projection)?)
            }
            [name, sep, Value::Int(key), Value::Int(value), convert]
                if text(name)? == "sum_fields" =>
            {
                let delimiter = text(sep)?;
                if delimiter.chars().count() != 1
                    || *key < 0
                    || *value < 0
                    || !callbacks::callable(convert)
                {
                    return Err(error("invalid column plan"));
                }
                Operation::Sum(Columns {
                    delimiter,
                    convert: callbacks::Callback::new(convert),
                    key: *key as usize,
                    value: *value as usize,
                    totals: DictMap::default(),
                    budget: LIMIT,
                })
            }
            [name] if text(name)? == "count" => Operation::Count,
            _ => return Err(error("invalid record plan")),
        };
        Ok(Self { op, count: 0, emitted: 0, last: Value::Null })
    }
    pub(super) fn apply(&mut self, interp: &mut Interpreter, item: Value) -> Result<bool, Value> {
        self.count += 1;
        match &mut self.op {
            Operation::Select(select) => {
                let line = text(&item)?;
                if select.matches(interp, line)? {
                    let selected = field(select.delimiter, line, select.output);
                    emit(interp, &Value::str(format!("{selected}\n")))?;
                    self.emitted += 1;
                }
                self.last = item;
            }
            Operation::Project(projection) => {
                self.emitted += 1;
                let value = projection.apply(&item)?;
                let mut line = crate::builtins::to_json(&value).map_err(error)?;
                line.push('\n');
                emit(interp, &Value::str(line))?;
                self.last = value;
            }
            Operation::Sum(cols) => {
                cols.add(interp, text(&item)?)?;
                self.last = item;
            }
            Operation::Count => {
                text(&item)?;
                self.last = item;
            }
        }
        Ok(true)
    }
    pub(super) fn finish(self) -> Value {
        let mut row = DictMap::default();
        row.insert("count".into(), Value::Int(self.count));
        row.insert("emitted".into(), Value::Int(self.emitted));
        row.insert("last".into(), self.last);
        if let Operation::Sum(cols) = self.op {
            row.insert("totals".into(), Value::Dict(Arc::new(cols.totals)));
        }
        Value::Dict(Arc::new(row))
    }
}
