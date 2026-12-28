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
        // Empty objects and short nested paths are common. Keep the first
        // two children on the stack until we know a spill buffer is needed.
        let Some(first) = m.next_key::<&'de str>()? else {
            return Ok(Cell::Object(row.fields.len(), row.fields.len()));
        };
        let a = m.next_value_seed(Node(row, self.1 + 1))?;
        let Some(second) = m.next_key::<&'de str>()? else {
            let start = row.fields.len();
            if start >= 512 {
                return Err(M::Error::custom("wide projection"));
            }
            row.fields.push((first, a));
            return Ok(Cell::Object(start, start + 1));
        };
        if first == second {
            return Err(M::Error::custom("duplicate field"));
        }
        let b = m.next_value_seed(Node(row, self.1 + 1))?;
        let mut next = m.next_key::<&'de str>()?;
        if next.is_none() {
            let start = row.fields.len();
            if start > 510 {
                return Err(M::Error::custom("wide projection"));
            }
            row.fields.extend([(first, a), (second, b)]);
            return Ok(Cell::Object(start, start + 2));
        }
        // Keep flat siblings in their final storage. If a nested value
        // appends children, copy the parent prefix once, leaving all child
        // indices intact. Empty objects have no fields to relocate.
        let start = row.fields.len();
        if start > 510 {
            return Err(M::Error::custom("wide projection"));
        }
        row.fields.extend([(first, a), (second, b)]);
        let base = row.pending.len();
        let mut spilled = false;
        while let Some(key) = next {
            let siblings = if spilled { &row.pending[base..] } else { &row.fields[start..] };
            if siblings.len() >= 32
                || row.fields.len() >= 512
                || siblings.iter().any(|(k, _)| *k == key)
            {
                return Err(M::Error::custom("wide or duplicate field"));
            }
            let prior = row.fields.len();
            let value = m.next_value_seed(Node(row, self.1 + 1))?;
            if !spilled && prior != row.fields.len() {
                // Children refer to absolute indices. Leave the original
                // prefix in place and copy only its descriptors.
                row.pending.extend_from_slice(&row.fields[start..prior]);
                spilled = true;
            }
            if spilled {
                row.pending.push((key, value));
            } else {
                row.fields.push((key, value));
            }
            next = m.next_key::<&'de str>()?;
        }
        if !spilled {
            return Ok(Cell::Object(start, row.fields.len()));
        }
        let start = row.fields.len();
        if start + (row.pending.len() - base) > 512 {
            return Err(M::Error::custom("wide projection"));
        }
        row.fields.extend(row.pending.drain(base..));
        Ok(Cell::Object(start, row.fields.len()))
    }
}

// Resolve operator strings once for the entire projection.
#[derive(Clone, Copy, PartialEq)]
enum Test {
    And,
    Eq,
    Ne,
    Ge,
    Le,
    Gt,
    Lt,
}

// Resolve names while the owner is locked. A miss stays in its original
// branch so short-circuiting and untaken unsupported code remain observable.
enum Term<'a> {
    Miss,
    Slot(usize),
    Literal(Cell<'a>),
    Path(usize, Vec<&'a str>),
    Field(Box<Self>, &'a str),
    Has(Box<Self>, &'a str),
    Size(Box<Self>),
    Kind(Box<Self>),
    ObjectTest(Box<Self>, bool),
    Compare(Box<Self>, Test, Box<Self>),
}
enum Step<'a> {
    Miss,
    Set(usize, Term<'a>),
    Branch(Term<'a>, Vec<Self>, Vec<Self>),
}
struct Scope<'a> {
    names: Vec<&'a str>,
    env: &'a Environment,
    lexical: Option<&'a str>,
}

impl<'a> Scope<'a> {
    fn term(&self, e: &'a Expr, depth: usize) -> Term<'a> {
        use Term::*;
        if depth > 12 {
            return Miss;
        }
        let child = |v: &'a Expr| Box::new(self.term(v, depth + 1));
        match e {
            Expr::Identifier(n) => {
                self.names.iter().position(|k| *k == n.as_str()).map_or(Miss, Slot)
            }
            Expr::Int(n) => Literal(Cell::Number(*n)),
            Expr::Bool(b) => Literal(Cell::Bool(*b)),
            Expr::String(s) => Literal(Cell::Text(s)),
            Expr::IndexAccess { object, index } => {
                let Expr::String(key) = index.as_ref() else { return Miss };
                match self.term(object, depth + 1) {
                    Slot(i) => Path(i, vec![key]),
                    Path(i, mut keys) => {
                        keys.push(key);
                        Path(i, keys)
                    }
                    other => Field(Box::new(other), key),
                }
            }
            Expr::Call { function, args } => {
                let Expr::Identifier(n) = function.as_ref() else { return Miss };
                if self.lexical == Some(n.as_str())
                    || self.names.contains(&n.as_str())
                    || !self.env.module_native_is_unshadowed(n)
                {
                    return Miss;
                }
                match (n.as_str(), args.as_slice()) {
                    ("len", [v]) => Size(child(v)),
                    ("type", [v]) => Kind(child(v)),
                    ("has_key", [v, Expr::String(key)]) => Has(child(v), key),
                    _ => Miss,
                }
            }
            Expr::BinaryOp { left, op, right } => {
                let test = match op.as_str() {
                    "&&" => Test::And,
                    "==" => Test::Eq,
                    "!=" => Test::Ne,
                    ">=" => Test::Ge,
                    "<=" => Test::Le,
                    ">" => Test::Gt,
                    "<" => Test::Lt,
                    _ => return Miss,
                };
                let left = self.term(left, depth + 1);
                let right = self.term(right, depth + 1);
                match (left, test, right) {
                    (Kind(v), Test::Eq | Test::Ne, Literal(Cell::Text(name))) => {
                        ObjectTest(v, (name == "dict") == (test == Test::Eq))
                    }
                    (a, test, b) => Compare(Box::new(a), test, Box::new(b)),
                }
            }
            _ => Miss,
        }
    }

    fn block(&mut self, code: &'a [Stmt], depth: usize) -> Vec<Step<'a>> {
        if depth > 10 || code.len() > 32 {
            return vec![Step::Miss];
        }
        let base = self.names.len();
        let mut steps = Vec::with_capacity(code.len());
        for stmt in code {
            let step = match stmt {
                Stmt::Assign { target: Expr::Identifier(n), value } => {
                    // Resolve the RHS before making a new local visible.
                    let term = self.term(value, 0);
                    match self.names.iter().position(|k| *k == n.as_str()) {
                        Some(0) => Step::Miss,
                        Some(i) => Step::Set(i, term),
                        None if self.names.len() < 32
                            && n != "null"
                            && self.lexical != Some(n.as_str())
                            && !self.env.contains_binding(n) =>
                        {
                            self.names.push(n);
                            Step::Set(self.names.len() - 1, term)
                        }
                        _ => Step::Miss,
                    }
                }
                Stmt::If { condition, then_branch, else_branch } => Step::Branch(
                    self.term(condition, 0),
                    self.block(then_branch, depth + 1),
                    self.block(else_branch.as_deref().unwrap_or_default(), depth + 1),
                ),
                _ => Step::Miss,
            };
            steps.push(step);
        }
        if depth != 0 {
            self.names.truncate(base);
        }
        steps
    }
}

struct Eval<'a, 'b> {
    row: &'b Row<'a>,
    locals: &'b mut [Cell<'a>; 32],
}
impl<'a> Eval<'a, '_> {
    fn fields(&self, v: Cell<'a>) -> Option<&[(&'a str, Cell<'a>)]> {
        let Cell::Object(lo, hi) = v else { return None };
        self.row.fields.get(lo..hi)
    }
    // Leaf operands dominate predicates and projections. Keep their loads
    // inline without expanding the recursive expression evaluator.
    #[inline]
    fn operand(&self, e: &Term<'a>) -> Option<Cell<'a>> {
        match e {
            Term::Slot(i) => Some(self.locals[*i]),
            Term::Literal(v) => Some(*v),
            _ => self.expr(e),
        }
    }

    fn expr(&self, e: &Term<'a>) -> Option<Cell<'a>> {
        use Cell::*;
        use Term::*;
        Some(match e {
            Miss => return None,
            Slot(i) => self.locals[*i],
            Literal(v) => *v,
            Path(i, keys) => {
                // Resolve against the current row only, and only if this
                // branch is taken. Object field order can change per row.
                let mut value = self.locals[*i];
                for key in keys {
                    value = self.fields(value)?.iter().find(|(k, _)| k == key)?.1;
                }
                value
            }
            Field(v, key) => self.fields(self.operand(v)?)?.iter().find(|(k, _)| k == key)?.1,
            Has(v, key) => {
                let present = self.fields(self.operand(v)?)?.iter().any(|(k, _)| k == key);
                if crate::builtins::typed_builtins() {
                    Bool(present)
                } else {
                    Number(i64::from(present))
                }
            }
            Size(v) => Number(self.fields(self.operand(v)?)?.len() as i64),
            Kind(v) => {
                self.fields(self.operand(v)?)?;
                Text("dict")
            }
            ObjectTest(v, result) => {
                // Kind only projects objects. Other types must still retry
                // the ordinary evaluator, even for a negative comparison.
                self.fields(self.operand(v)?)?;
                Bool(*result)
            }
            Compare(left, op, right) => {
                let a = self.operand(left)?;
                if *op == Test::And && !truth(a)? {
                    return Some(Bool(false));
                }
                let b = self.operand(right)?;
                Bool(match (a, *op, b) {
                    (_, Test::And, v) => truth(v)?,
                    (Number(a), Test::Ge, Number(b)) => a >= b,
                    (Number(a), Test::Le, Number(b)) => a <= b,
                    (Number(a), Test::Gt, Number(b)) => a > b,
                    (Number(a), Test::Lt, Number(b)) => a < b,
                    (Number(a), Test::Eq | Test::Ne, Number(b)) => (a == b) == (*op == Test::Eq),
                    (Text(a), Test::Eq | Test::Ne, Text(b)) => (a == b) == (*op == Test::Eq),
                    _ => return None,
                })
            }
        })
    }
    fn block(&mut self, steps: &[Step<'a>]) -> Option<()> {
        for step in steps {
            match step {
                Step::Miss => return None,
                Step::Set(slot, value) => self.locals[*slot] = self.operand(value)?,
                Step::Branch(cond, yes, no) => {
                    self.block(if truth(self.expr(cond)?)? { yes } else { no })?
                }
            }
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
    code: Vec<Step<'a>>,
    columns: Vec<(Term<'a>, Vec<u8>)>,
    suffix: Vec<u8>,
}
// Narrow JSON subset for repeated record projections. Only consume exact
// punctuation, unescaped strings and unsigned integers. A miss discards the
// private buffer and restarts serde_json from byte zero.
struct Plain<'a>(&'a str);

impl<'a> Plain<'a> {
    #[inline]
    fn string(&mut self) -> Option<&'a str> {
        let s = self.0.strip_prefix('"')?;
        let end = s.as_bytes().iter().position(|&b| b <= 31 || b == b'"' || b == b'\\')?;
        self.0 = s[end..].strip_prefix('"')?;
        Some(&s[..end])
    }

    #[inline]
    fn number(&mut self) -> Option<Cell<'a>> {
        let bytes = self.0.as_bytes();
        let mut n = 0i64;
        let mut len = 0;
        for &byte in bytes {
            let digit = byte.wrapping_sub(b'0');
            if digit > 9 {
                break;
            }
            if len == 18 || (len > 0 && n == 0) {
                return None;
            }
            n = n * 10 + i64::from(digit);
            len += 1;
        }
        if len == 0 {
            return None;
        }
        self.0 = &self.0[len..];
        Some(Cell::Number(n))
    }

    fn object(&mut self, row: &mut Row<'a>, depth: usize) -> Option<Cell<'a>> {
        if depth > 12 {
            return None;
        }
        self.0 = self.0.strip_prefix('{')?;
        if let Some(rest) = self.0.strip_prefix('}') {
            self.0 = rest;
            return Some(Cell::Object(0, 0));
        }
        let base = row.pending.len();
        loop {
            let key = self.string()?;
            let siblings = &row.pending[base..];
            if siblings.len() >= 32 || siblings.iter().any(|(k, _)| *k == key) {
                return None;
            }
            self.0 = self.0.strip_prefix(':')?;
            self.0 = self.0.strip_prefix(' ').unwrap_or(self.0);
            if depth == 12 {
                return None;
            }
            let value = match self.0.as_bytes().first()? {
                b'{' if self.0.starts_with("{}") => {
                    self.0 = &self.0[2..];
                    Cell::Object(0, 0)
                }
                b'{' => self.object(row, depth + 1)?,
                b'"' => Cell::Text(self.string()?),
                _ => self.number()?,
            };
            if row.pending.len() + row.fields.len() >= 512 {
                return None;
            }
            if let Some(rest) = self.0.strip_prefix('}') {
                self.0 = rest;
                let start = row.fields.len();
                row.fields.extend_from_slice(&row.pending[base..]);
                row.pending.truncate(base);
                row.fields.push((key, value));
                return Some(Cell::Object(start, row.fields.len()));
            }
            row.pending.push((key, value));
            self.0 = self.0.strip_prefix(',')?;
            self.0 = self.0.strip_prefix(' ').unwrap_or(self.0);
        }
    }
}

impl<'a> Batch<'a> {
    fn plain(&self, input: &'a str) -> Option<String> {
        let mut parser = Plain(input.strip_prefix('[')?);
        let mut row = Row::default();
        let mut locals = [Cell::Bool(false); 32];
        let mut buf = self.buffer();
        loop {
            row.fields.clear();
            let root = parser.object(&mut row, 1)?;
            self.emit(&row, root, &mut locals, &mut buf)?;
            if parser.0 == "]" {
                break;
            }
            parser.0 = parser.0.strip_prefix(',')?;
            parser.0 = parser.0.strip_prefix(' ').unwrap_or(parser.0);
        }
        buf.push(b']');
        crate::runtime_limits::validated_text(buf)
    }

    fn buffer(&self) -> Vec<u8> {
        let reserve = self.input_bytes - self.input_bytes / 4;
        let mut buf = Vec::with_capacity(reserve.min(2 << 20));
        buf.push(b'[');
        buf
    }

    fn emit(
        &self,
        row: &Row<'a>,
        root: Cell<'a>,
        locals: &mut [Cell<'a>; 32],
        buf: &mut Vec<u8>,
    ) -> Option<()> {
        if !matches!(root, Cell::Object(..)) {
            return None;
        }
        locals[0] = root;
        let mut frame = Eval { row, locals };
        frame.block(&self.code)?;
        if buf.len() > 1 {
            buf.push(b',');
        }
        for (expr, prefix) in &self.columns {
            buf.extend_from_slice(prefix);
            match frame.operand(expr)? {
                Cell::Text(v) => serde_json::to_writer(&mut *buf, v).ok()?,
                Cell::Number(v) => buf.extend_from_slice(itoa::Buffer::new().format(v).as_bytes()),
                Cell::Bool(v) => buf.extend_from_slice(if v { b"true" } else { b"false" }),
                _ => return None,
            }
        }
        buf.extend_from_slice(&self.suffix);
        Some(())
    }
}

impl<'de> Visitor<'de> for Batch<'de> {
    type Value = String;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("array of records")
    }
    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<String, S::Error> {
        let mut row = Row::default();
        // Every reachable slot is initialized by a dominating assignment.
        let mut locals = [Cell::Bool(false); 32];
        let mut buf = self.buffer();
        loop {
            row.fields.clear();
            let Some(root) = seq.next_element_seed(Node(&mut row, 1))? else { break };
            self.emit(&row, root, &mut locals, &mut buf)
                .ok_or_else(|| S::Error::custom("non-scalar projection"))?;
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
    let mut scope = Scope { names: vec![param], env: &env, lexical: body.lexical_name.as_deref() };
    let code = scope.block(prefix, 0);
    // Fold punctuation and adjacent constant columns into a single copy
    // before each dynamic value. An empty result still emits both braces.
    let mut suffix = vec![b'{'];
    let mut dynamic = Vec::with_capacity(columns.len());
    for (i, (_, expr, bytes)) in columns.into_iter().enumerate() {
        if i != 0 {
            suffix.push(b',');
        }
        suffix.extend_from_slice(&bytes);
        if let Some(e) = expr {
            dynamic.push((scope.term(e, 0), std::mem::take(&mut suffix)));
        }
    }
    suffix.push(b'}');
    let batch = Batch { input_bytes: input.len(), code, columns: dynamic, suffix };
    if input.len() >= 1024 {
        if let Some(out) = batch.plain(input) {
            return Some(out);
        }
    }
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
    fn direct_decode_projection_grows_past_initial_reserve() {
        let interp = Interpreter::new();
        let f = callback(r#"return {"repeated":row["x"],"original":row["x"]}"#);
        let text = "猫".repeat(4096);
        let raw = serde_json::json!([{"x":text}]).to_string();
        let expected = serde_json::json!([{"original":text,"repeated":text}]);
        assert_eq!(project(&interp, &f, &raw).unwrap(), expected.to_string());
    }

    #[test]
    fn direct_decode_columns_keep_sorted_constants_and_dynamic_values() {
        let interp = Interpreter::new();
        for (body, expected) in [
            (r#"return {}"#, r#"[{},{}]"#),
            (r#"return {"b":"β","a":"a"}"#, r#"[{"a":"a","b":"β"},{"a":"a","b":"β"}]"#),
            (
                r#"return {"z":"end","b":row["b"],"a":"start"}"#,
                r#"[{"a":"start","b":-2,"z":"end"},{"a":"start","b":true,"z":"end"}]"#,
            ),
        ] {
            assert_eq!(
                project(&interp, &callback(body), r#"[{"b":-2},{"b":true}]"#).as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn direct_decode_plain_records_match_serde_and_reject_invalid_tails() {
        let raw = r#"[{"x":1, "group":{"a":{},"b":{}}, "s":"λ📦"}, {"x":23,"group":{},"s":"b"}]"#;
        let interp = Interpreter::new();
        let f = callback(r#"return {"x":row["x"],"n":len(row["group"]),"s":row["s"]}"#);
        let short = project(&interp, &f, raw).unwrap();
        let batch = format!("[{}]", vec![&raw[1..raw.len() - 1]; 32].join(", "));
        assert_eq!(
            project(&interp, &f, &batch).unwrap(),
            format!("[{}]", vec![&short[1..short.len() - 1]; 32].join(","))
        );
        for tail in [
            r#"{"x":01,"group":{},"s":"b"}"#,
            r#"{"x":2,"group":{"a":{},"a":{}},"s":"b"}"#,
            r#"{"x":2,"group":{},"s":"b",}"#,
            r#"{"x":2,"group":{},"s":"b"} garbage"#,
        ] {
            let invalid = format!("{},{}]", &batch[..batch.len() - 1], tail);
            assert!(project(&interp, &f, &invalid).is_none());
        }
        let negative = batch.replace(":23", ":-23");
        assert_eq!(
            project(&interp, &f, &negative).unwrap(),
            project(&interp, &f, &batch).unwrap().replace(":23", ":-23")
        );
        let simple =
            Batch { input_bytes: raw.len(), code: vec![], columns: vec![], suffix: b"{}".to_vec() };
        assert_eq!(simple.plain(raw).as_deref(), Some("[{},{}]"));
        for i in 0..raw.len() {
            for b in [0, 9, 10, 31, 32, b'"', b'\\', b'}', b'{', b':', b',', b'0', b'-', b'9', b']']
            {
                let mut bytes = raw.as_bytes().to_vec();
                bytes[i] = b;
                if let Ok(input) = std::str::from_utf8(&bytes) {
                    if simple.plain(input).is_some() {
                        assert!(
                            serde_json::from_str::<Vec<serde_json::Value>>(input).is_ok(),
                            "{input:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn direct_decode_small_maps_and_nested_spills() {
        let f = callback(r#"return {"n":len(row),"size":len(row["x"])}"#);
        let interp = Interpreter::new();
        let raw = r#"[{"x":{}},{"x":{"a":1},"y":2},{"y":{},"x":{"a":1,"b":2},"z":{"k":{}}},{"a":0,"b":1,"x":{"i":1,"j":2,"k":3}}]"#;
        assert_eq!(
            project(&interp, &f, raw).as_deref(),
            Some(r#"[{"n":1,"size":0},{"n":2,"size":1},{"n":3,"size":2},{"n":3,"size":3}]"#)
        );
        for raw in [r#"[{"x":{},"x":{}}]"#, r#"[{"x":{"a":0,"b":1,"a":2}}]"#] {
            assert!(project(&interp, &f, raw).is_none());
        }
    }

    #[test]
    fn direct_decode_late_nested_fields_keep_siblings_and_reject_duplicates() {
        let f = callback(r#"return {"n":len(row),"v":row["c"]["z"]["b"],"a":row["a"]}"#);
        let interp = Interpreter::new();
        let raw = r#"[{"a":9,"b":{},"c":{"x":1,"y":2,"z":{"b":7}},"d":4}]"#;
        assert_eq!(project(&interp, &f, raw).as_deref(), Some(r#"[{"a":9,"n":4,"v":7}]"#));
        assert!(project(&interp, &f, &raw.replace("\"d\":4", "\"a\":4")).is_none());
        assert!(project(&interp, &f, &raw.replace("\"z\":", "\"x\":")).is_none());
    }

    #[test]
    fn direct_decode_projection_tests_preserve_type_guards() {
        let interp = Interpreter::new();
        let f = callback(
            r#"return {"a":type(row["x"])!="dict", "b":type(row["x"])=="dict", "c":type(row["x"])!="str", "d":type(row["x"])=="str"}"#,
        );
        assert_eq!(
            project(&interp, &f, r#"[{"x":{}}]"#).as_deref(),
            Some(r#"[{"a":false,"b":true,"c":true,"d":false}]"#)
        );
        assert!(project(&interp, &f, r#"[{"x":{}},{"x":"ok"}]"#).is_none());
        let f = callback(r#"return {"a":1<2,"b":3<=3,"c":4>5,"d":4>=4,"e":2!=2,"f":"a"=="a"}"#);
        assert_eq!(
            project(&interp, &f, "[{}]").as_deref(),
            Some(r#"[{"a":true,"b":true,"c":false,"d":true,"e":false,"f":true}]"#)
        );
    }

    #[test]
    fn direct_decode_nested_paths_follow_each_row() {
        let interp = Interpreter::new();
        let f = callback(
            r#"
            n := 0
            if has_key(row,"a") { n = row["a"]["b"]["c"] }
            return {"answer":n}
        "#,
        );
        let input = r#"[{"a":{"b":{"c":1,"d":2}}},{},{"a":{"b":{"d":3,"c":4}}}]"#;
        assert_eq!(
            project(&interp, &f, input).as_deref(),
            Some(r#"[{"answer":1},{"answer":0},{"answer":4}]"#)
        );
        for bad in [r#"[{"a":{"b":1}}]"#, r#"[{"a":{"b":{}}}]"#] {
            assert!(project(&interp, &f, bad).is_none());
        }
    }

    #[test]
    fn direct_decode_slots_keep_branch_scope_and_short_circuit() {
        let interp = Interpreter::new();
        let f = callback(
            r#"
            n := 0
            if has_key(row,"left") { a := row["left"]; n = a }
            else { b := row["right"]; n = b }
            return {"answer":n}
        "#,
        );
        assert_eq!(
            project(&interp, &f, r#"[{"left":1},{"right":2},{"left":3}]"#).as_deref(),
            Some(r#"[{"answer":1},{"answer":2},{"answer":3}]"#)
        );
        let f = callback(
            r#"
            if has_key(row,"x") { hidden := 1 }
            return {"answer":hidden}
        "#,
        );
        assert!(project(&interp, &f, r#"[{"x":1},{}]"#).is_none());
        let f = callback(
            r#"
            if has_key(row,"x") && other(row) { return 0 }
            return {"answer":1}
        "#,
        );
        assert_eq!(project(&interp, &f, "[{}]").as_deref(), Some(r#"[{"answer":1}]"#));
        assert!(project(&interp, &f, r#"[{},{"x":1}]"#).is_none());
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
