//! Project one JSON object at a time for a terminal, unobservable input.
//! Only borrowed, bounded objects and scalar results are admitted. Unsupported
//! JSON, code or binding changes discard the buffer and retry normal decoding.
use super::*;
use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use std::fmt;

#[derive(Clone, Copy)]
enum Cell<'a> {
    Object(usize, usize),
    Number(i64),
    Text(&'a str),
    Bool(bool),
}

// Each object occupies a contiguous range, children before parents. Recycle
// the backing store across rows, including during nested object parsing.
#[derive(Default)]
struct Row<'a> {
    fields: Vec<(&'a str, Cell<'a>)>,
    pending: Vec<(&'a str, Cell<'a>)>,
}

struct Node<'r, 'a>(&'r mut Row<'a>, usize);
impl<'de> DeserializeSeed<'de> for Node<'_, 'de> {
    type Value = Cell<'de>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        if self.1 > 12 {
            return Err(D::Error::custom("deep projection"));
        }
        d.deserialize_any(self)
    }
}
impl<'de> Visitor<'de> for Node<'_, 'de> {
    type Value = Cell<'de>;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("simple record field")
    }
    fn visit_borrowed_str<E>(self, s: &'de str) -> Result<Self::Value, E> {
        Ok(Cell::Text(s))
    }
    fn visit_bool<E>(self, b: bool) -> Result<Self::Value, E> {
        Ok(Cell::Bool(b))
    }
    fn visit_i64<E>(self, i: i64) -> Result<Self::Value, E> {
        Ok(Cell::Number(i))
    }
    fn visit_u64<E: Error>(self, i: u64) -> Result<Self::Value, E> {
        i64::try_from(i).map(Cell::Number).map_err(E::custom)
    }
    fn visit_map<M: MapAccess<'de>>(self, mut m: M) -> Result<Self::Value, M::Error> {
        let row = self.0;
        let base = row.pending.len();
        while let Some(key) = m.next_key::<&'de str>()? {
            if row.pending.len() - base >= 32
                || row.fields.len() >= 512
                || row.pending[base..].iter().any(|(k, _)| *k == key)
            {
                return Err(M::Error::custom("wide or duplicate field"));
            }
            let value = m.next_value_seed(Node(row, self.1 + 1))?;
            row.pending.push((key, value));
        }
        let start = row.fields.len();
        row.fields.extend(row.pending.drain(base..));
        Ok(Cell::Object(start, row.fields.len()))
    }
}

struct Eval<'a, 'b> {
    row: &'b Row<'a>,
    natives: [bool; 3],
    locals: &'b mut Vec<(&'a str, Cell<'a>)>,
    env: &'b Environment,
    lexical: Option<&'b str>,
}

impl<'a> Eval<'a, '_> {
    fn fields(&self, v: Cell<'a>) -> Option<&[(&'a str, Cell<'a>)]> {
        let Cell::Object(lo, hi) = v else { return None };
        self.row.fields.get(lo..hi)
    }
    fn expr(&self, e: &'a Expr, depth: usize) -> Option<Cell<'a>> {
        if depth > 12 {
            return None;
        }
        let eval = |x: &'a Expr| self.expr(x, depth + 1);
        use Cell::*;
        Some(match e {
            Expr::Identifier(n) => self.locals.iter().find(|(k, _)| *k == n.as_str())?.1,
            Expr::Int(n) => Number(*n),
            Expr::Bool(b) => Bool(*b),
            Expr::String(s) => Text(s),
            Expr::IndexAccess { object, index } => {
                let Expr::String(key) = index.as_ref() else { return None };
                self.fields(eval(object)?)?.iter().find(|(k, _)| *k == key.as_str())?.1
            }
            Expr::Call { function, args } => {
                let Expr::Identifier(n) = function.as_ref() else { return None };
                if self.lexical == Some(n.as_str())
                    || self.locals.iter().any(|(k, _)| *k == n.as_str())
                    || !match n.as_str() {
                        "len" => self.natives[0],
                        "type" => self.natives[1],
                        "has_key" => self.natives[2],
                        _ => false,
                    }
                {
                    return None;
                }
                match (n.as_str(), args.as_slice()) {
                    ("len", [v]) => Number(self.fields(eval(v)?)?.len() as i64),
                    ("type", [v]) => {
                        self.fields(eval(v)?)?;
                        Text("dict")
                    }
                    ("has_key", [v, Expr::String(key)]) => Number(i64::from(
                        self.fields(eval(v)?)?.iter().any(|(k, _)| *k == key.as_str()),
                    )),
                    _ => return None,
                }
            }
            Expr::BinaryOp { left, op, right } => {
                let a = eval(left)?;
                if op == "&&" && !truth(a)? {
                    return Some(Bool(false));
                }
                let b = eval(right)?;
                Bool(match (a, op.as_str(), b) {
                    (_, "&&", v) => truth(v)?,
                    (Number(a), ">=", Number(b)) => a >= b,
                    (Number(a), "<=", Number(b)) => a <= b,
                    (Number(a), ">", Number(b)) => a > b,
                    (Number(a), "<", Number(b)) => a < b,
                    (Number(a), "==" | "!=", Number(b)) => (a == b) == (op == "=="),
                    (Text(a), "==" | "!=", Text(b)) => (a == b) == (op == "=="),
                    _ => return None,
                })
            }
            _ => return None,
        })
    }
    fn block(&mut self, code: &'a [Stmt], depth: usize) -> Option<()> {
        if depth > 10 {
            return None;
        }
        let base = self.locals.len();
        for stmt in code {
            match stmt {
                Stmt::Assign { target: Expr::Identifier(n), value } => {
                    let v = self.expr(value, 0)?;
                    if let Some(i) = self.locals.iter().position(|(k, _)| *k == n.as_str()) {
                        if i == 0 {
                            return None;
                        }
                        self.locals[i].1 = v;
                    } else {
                        if self.locals.len() >= 32
                            || n == "null"
                            || self.lexical == Some(n.as_str())
                            || self.env.contains_binding(n)
                        {
                            return None;
                        }
                        self.locals.push((n, v));
                    }
                }
                Stmt::If { condition, then_branch, else_branch } => {
                    let branch = if truth(self.expr(condition, 0)?)? {
                        then_branch.as_slice()
                    } else {
                        else_branch.as_deref().unwrap_or_default()
                    };
                    self.block(branch, depth + 1)?;
                }
                _ => return None,
            }
        }
        if depth != 0 {
            self.locals.truncate(base);
        }
        Some(())
    }
}
fn truth(v: Cell<'_>) -> Option<bool> {
    match v {
        Cell::Bool(b) => Some(b),
        Cell::Number(n) => Some(n != 0),
        _ => None,
    }
}

struct Batch<'a> {
    input_bytes: usize,
    env: &'a Environment,
    param: &'a str,
    lexical: Option<&'a str>,
    code: &'a [Stmt],
    columns: Vec<(&'a str, Option<&'a Expr>, Vec<u8>)>,
}
impl<'de> Visitor<'de> for Batch<'de> {
    type Value = String;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("array of records")
    }
    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<String, S::Error> {
        let natives = ["len", "type", "has_key"].map(|n| self.env.module_native_is_unshadowed(n));
        let mut row = Row::default();
        let mut locals = Vec::with_capacity(8);
        let mut buf = Vec::with_capacity(self.input_bytes.min(4 << 20));
        buf.push(b'[');
        let miss = || S::Error::custom("non-scalar projection");
        loop {
            row.fields.clear();
            let Some(root) = seq.next_element_seed(Node(&mut row, 1))? else { break };
            if !matches!(root, Cell::Object(..)) {
                return Err(miss());
            }
            locals.clear();
            locals.push((self.param, root));
            let mut frame = Eval {
                natives,
                row: &row,
                locals: &mut locals,
                env: self.env,
                lexical: self.lexical,
            };
            // Root bindings must survive through the final return expression.
            frame.block(self.code, 0).ok_or_else(miss)?;
            if buf.len() > 1 {
                buf.push(b',');
            }
            buf.push(b'{');
            for (i, (_, e, key)) in self.columns.iter().enumerate() {
                if i != 0 {
                    buf.push(b',');
                }
                buf.extend_from_slice(key);
                let Some(e) = e else { continue };
                match frame.expr(e, 0).ok_or_else(miss)? {
                    Cell::Text(v) => serde_json::to_writer(&mut buf, v),
                    Cell::Number(v) => serde_json::to_writer(&mut buf, &v),
                    Cell::Bool(v) => serde_json::to_writer(&mut buf, &v),
                    _ => return Err(miss()),
                }
                .map_err(S::Error::custom)?;
            }
            buf.push(b'}');
        }
        buf.push(b']');
        String::from_utf8(buf).map_err(S::Error::custom)
    }
}

pub(crate) fn project(interp: &Interpreter, func: &Value, input: &str) -> Option<String> {
    let Value::Function(params, body, Some(owner)) = func else { return None };
    let [param] = params.as_slice() else { return None };
    if interp.task_cancellation.is_some()
        || interp.active_capture_index(owner).is_some()
        || interp.return_value.is_some()
        || interp.control_flow != ControlFlow::None
        || interp.function_depth >= LIMIT
        || interp.call_stack.len() + 1 >= LIMIT
        || param == "null"
        || body.lexical_name.as_ref() == Some(param)
        || ["type", "len", "has_key"]
            .iter()
            .any(|n| !Interpreter::native_function_capabilities(n).is_empty())
    {
        return None;
    }
    let code = body.get();
    let (Stmt::Return(Some(Expr::DictLiteral(items))), prefix) = code.split_last()? else {
        return None;
    };
    if items.len() > 32 || prefix.len() > 32 {
        return None;
    }
    let mut columns = Vec::new();
    for item in items {
        let DictElement::Pair(Expr::String(k), e) = item else { return None };
        let mut key = serde_json::to_vec(k).ok()?;
        key.push(b':');
        // Constant strings can be escaped once with the column name.
        let expression = if let Expr::String(text) = e {
            serde_json::to_writer(&mut key, text).ok()?;
            None
        } else {
            Some(e)
        };
        columns.push((k.as_str(), expression, key));
    }
    columns.sort_unstable_by_key(|c| c.0);
    if columns.windows(2).any(|w| w[0].0 == w[1].0) {
        return None;
    }
    let env = owner.try_lock().ok()?;
    // The owner lock remains held during this effect-free visit. Validate
    // native identities once, while still checking per-row local shadows.
    if env.scopes.len() != 1 || env.has_live_capture() {
        return None;
    }
    let batch = Batch {
        input_bytes: input.len(),
        env: &env,
        param,
        lexical: body.lexical_name.as_deref(),
        code: prefix,
        columns,
    };
    let mut de = serde_json::Deserializer::from_str(input);
    let out = de.deserialize_seq(batch).ok()?;
    de.end().ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpreter::LeakyFunctionBody;
    use std::sync::Mutex;

    fn callback(src: &str) -> Value {
        let mut env = Environment::new();
        for n in ["type", "len", "has_key"] {
            env.define(n.into(), Value::NativeFunction(n.into()));
        }
        let body = crate::parser::Parser::new(crate::lexer::tokenize(src).unwrap()).parse();
        Value::Function(
            vec!["row".into()],
            LeakyFunctionBody::new(body),
            Some(Arc::new(Mutex::new(env))),
        )
    }
    #[test]
    fn direct_decode_stream_checks_duplicate_keys_and_guards_before_fallback() {
        let f = callback(
            r#"
            limit := row["settings"]["cap"]
            if has_key(row,"override") && other(row) {return 0}
            used := 0
            if has_key(row,"items") {
                entries := row["items"]
                if type(entries) == "dict" {used = len(entries)}
                else {used = other(entries)}
            }
            return {"used":used,"name":row["name"],"full":used >= limit}
        "#,
        );
        let input = r#"[{"settings":{"cap":2},"items":{"a":{},"b":{}},"name":"猫"},{"name":"b","settings":{"cap":3}}]"#;
        let mut interp = Interpreter::new();
        let actual = project(&interp, &f, input).unwrap();
        let Value::Array(rows) = crate::builtins::parse_json(input).unwrap() else { panic!() };
        let expected = Value::array(
            rows.iter().map(|r| interp.call_user_function(&f, std::slice::from_ref(r))).collect(),
        );
        assert_eq!(actual, crate::builtins::to_json(&expected).unwrap());
        for tail in [
            r#"{"settings":{"cap":1},"name":"a","name":"b"}"#,
            r#"{"settings":{"cap":1},"name":"a","override":1}"#,
            r#"{"settings":{"cap":1},"name":"a","items":[]}"#,
            r#"{"settings":{"cap":3.5},"name":"a"}"#,
            r#"{"settings":{"cap":1},"name":"a\nb"}"#,
            "null",
            "{}",
        ] {
            assert!(
                project(&interp, &f, &format!("[{},{}]", &input[1..input.len() - 1], tail))
                    .is_none(),
                "{tail}"
            );
        }
        assert!(project(&interp, &f, &format!("{input} true")).is_none());
        let Value::Function(_, _, Some(owner)) = &f else { panic!() };
        owner.lock().unwrap().define("len".into(), Value::Int(7));
        assert!(project(&interp, &f, input).is_none());
    }
}
