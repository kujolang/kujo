//! Speculative, read-only path for imported record projections. No user code
//! runs here. On a miss the ordinary interpreter starts at the first unhandled
//! row, so earlier results stand and observable calls are never replayed.
pub(crate) mod stream;
use super::{ControlFlow, DictMap, Environment, Interpreter, Value};
use crate::ast::{DictElement, Expr, Pattern, Stmt};
use crate::runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH as LIMIT;
use std::sync::Arc;

pub(crate) fn prefix(interp: &Interpreter, func: &Value, rows: &[Value], out: &mut Vec<Value>) {
    let Value::Function(params, body, Some(owner)) = func else { return };
    let [param] = params.as_slice() else { return };
    if !matches!(rows.first(), Some(Value::Dict(_)))
        || interp.task_cancellation.is_some()
        || interp.active_capture_index(owner).is_some()
        || interp.return_value.is_some()
        || interp.control_flow != ControlFlow::None
        || interp.function_depth >= LIMIT
        || interp.call_stack.len() + 1 >= LIMIT
        || param == "null"
        || body.lexical_name.as_ref() == Some(param)
    {
        return;
    }
    let code = body.get();
    let Some(Stmt::Return(Some(Expr::DictLiteral(items)))) = code.last() else { return };
    // Prepare only immutable literal metadata, never a row or computed result.
    // Validate pointer identity so a different early return uses its own keys.
    if items.len() > 32 {
        return;
    }
    let mut fields = Vec::with_capacity(items.len());
    for item in items {
        let DictElement::Pair(Expr::String(key), expr) = item else { return };
        let constant = match expr {
            Expr::String(s) => Some(Value::Str(Arc::new(s.clone()))),
            _ => None,
        };
        fields.push((Arc::<str>::from(key.as_str()), expr, constant));
    }
    // Reproduce normal literal insertion order (including table growth) once.
    // Only constant fields and empty slots are cloned. Repeated keys still
    // require evaluating every expression in source order on the normal path.
    let template = if fields.len() >= 4 && rows.len() >= 16 {
        let mut map = DictMap::default();
        for (key, _, constant) in &fields {
            map.insert(key.clone(), constant.clone().unwrap_or(Value::Null));
        }
        (map.len() == fields.len()).then_some(map)
    } else {
        None
    };
    const NATIVES: [&str; 3] = ["len", "type", "has_key"];
    if NATIVES.iter().any(|name| !Interpreter::native_function_capabilities(name).is_empty()) {
        return;
    }
    stacker::maybe_grow(512 * 1024, 2 * 1024 * 1024, || {
        let mut locals = Vec::with_capacity(8);
        for row in rows {
            if !matches!(row, Value::Dict(_)) {
                break;
            }
            // Observe the same per-call module snapshot as the normal path.
            // No getters, mutable objects, native handlers or callbacks under this lock.
            let Ok(env) = owner.try_lock() else { break };
            if env.scopes.len() != 1 || env.has_live_capture() {
                break;
            }

            locals.clear();
            locals.push((param.as_str(), false, row.clone()));
            let mut frame = Frame {
                interp,
                items,
                fields: &fields,
                template: template.as_ref(),
                env: &env,
                locals: &mut locals,
                lexical: body.lexical_name.as_deref(),
            };
            let Some(Some(value)) = frame.block(&code, 0) else { break };
            out.push(value);
        }
    });
}

struct Frame<'a, 's> {
    interp: &'a Interpreter,
    items: &'a [DictElement],
    fields: &'a [(Arc<str>, &'a Expr, Option<Value>)],
    template: Option<&'a DictMap>,
    env: &'a Environment,
    locals: &'a mut Vec<(&'s str, bool, Value)>,
    lexical: Option<&'s str>,
}

impl<'s> Frame<'_, 's> {
    // Outer None requests fallback. Inner None is normal block fallthrough.
    fn block(&mut self, stmts: &'s [Stmt], depth: usize) -> Option<Option<Value>> {
        if depth > 12 {
            return None;
        }
        let base = self.locals.len();
        for stmt in stmts {
            match stmt {
                Stmt::Let {
                    pattern: Pattern::Identifier(name),
                    value,
                    mutable,
                    type_annotation: None,
                } => {
                    if self.locals.len() >= 32
                        || self.locals.iter().any(|(n, _, _)| *n == name.as_str())
                        || name == "null"
                        || self.lexical == Some(name.as_str())
                    {
                        return None;
                    }
                    let val = self.expr(value, depth + 1)?;
                    self.locals.push((name, *mutable, val));
                }
                Stmt::Assign { target: Expr::Identifier(name), value } => {
                    let val = self.expr(value, depth + 1)?;
                    // Both := and = lower to Assign. Only a fresh name creates
                    // a mutable local. An existing outer binding must be written
                    // through the normal capture publication machinery.
                    if let Some((_, mutable, slot)) =
                        self.locals.iter_mut().find(|(n, _, _)| *n == name.as_str())
                    {
                        if !*mutable {
                            return None;
                        }
                        *slot = val;
                    } else {
                        if self.locals.len() >= 32
                            || name == "null"
                            || self.lexical == Some(name.as_str())
                            || self.env.contains_binding(name)
                        {
                            return None;
                        }
                        self.locals.push((name, true, val));
                    }
                }
                Stmt::If { condition, then_branch, else_branch } => {
                    let branch = if self.expr(condition, depth + 1)?.is_truthy() {
                        then_branch.as_slice()
                    } else {
                        else_branch.as_deref().unwrap_or_default()
                    };
                    if let Some(ret) = self.block(branch, depth + 1)? {
                        return Some(Some(ret));
                    }
                }
                Stmt::Return(Some(expr)) => return Some(Some(self.expr(expr, depth + 1)?)),
                _ => return None,
            }
        }
        self.locals.truncate(base);
        Some(None)
    }

    // Read a literal path without taking ownership of intermediate dictionaries.
    // Reject other expressions before executing them so normal fallback remains safe.
    fn path(&self, expr: &Expr, depth: usize) -> Option<&Value> {
        if depth > 12 {
            return None;
        }
        match expr {
            Expr::Identifier(name) => {
                Some(&self.locals.iter().find(|(n, _, _)| *n == name.as_str())?.2)
            }
            Expr::IndexAccess { object, index } => {
                let Expr::String(key) = index.as_ref() else { return None };
                let Value::Dict(map) = self.path(object, depth + 1)? else { return None };
                map.get(key.as_str())
            }
            _ => None,
        }
    }

    fn native(&self, name: &str) -> bool {
        self.env.module_native_is_unshadowed(name)
            && !self.locals.iter().any(|(n, _, _)| *n == name)
            && self.lexical != Some(name)
    }

    fn expr(&self, expr: &Expr, depth: usize) -> Option<Value> {
        if depth > 12 {
            return None;
        }
        let eval = |e| self.expr(e, depth + 1);
        let result = match expr {
            Expr::Int(n) => Value::Int(*n),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::String(s) => Value::Str(Arc::new(s.clone())),
            Expr::Identifier(_) | Expr::IndexAccess { .. } => self.path(expr, depth)?.clone(),
            Expr::BinaryOp { left, op, right } => {
                // A successful type guard only accepts dictionaries in this
                // projection. Check native visibility before skipping both strings.
                if matches!(op.as_str(), "==" | "!=") && depth + 2 <= 12 {
                    if let (Expr::Call { function, args }, Expr::String(expected)) =
                        (left.as_ref(), right.as_ref())
                    {
                        if let (Expr::Identifier(name), [obj]) =
                            (function.as_ref(), args.as_slice())
                        {
                            if name == "type"
                                && self.native(name)
                                && matches!(self.path(obj, depth + 2), Some(Value::Dict(_)))
                            {
                                return Some(Value::Bool((expected == "dict") == (op == "==")));
                            }
                        }
                    }
                }
                // Comparisons between bound integer fields need neither temporary
                // Values nor the generic operator dispatch. A path miss remains
                // eligible for normal expression evaluation below.
                if let (Expr::Identifier(_), Expr::Identifier(_)) = (left.as_ref(), right.as_ref())
                {
                    if let (Some(a @ Value::Int(_)), Some(b @ Value::Int(_))) =
                        (self.path(left, depth + 1), self.path(right, depth + 1))
                    {
                        if matches!(op.as_str(), "<" | ">" | "<=" | ">=") {
                            return Value::compare_order(a, op, b).ok().map(Value::Bool);
                        }
                    }
                }
                let lhs = eval(left)?;
                if op == "&&" && !lhs.is_truthy() {
                    return Some(Value::Bool(false));
                }
                if !matches!(op.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=" | "&&") {
                    return None;
                }
                let rhs = eval(right)?;
                if matches!(lhs, Value::Dict(_)) || matches!(rhs, Value::Dict(_)) {
                    return None;
                }
                self.interp.binary_op_value(&lhs, op, &rhs)
            }
            Expr::Call { function, args } => {
                let Expr::Identifier(name) = function.as_ref() else { return None };
                if !matches!(name.as_str(), "len" | "type" | "has_key") || !self.native(name) {
                    return None;
                }
                match (name.as_str(), args.as_slice()) {
                    ("has_key", [obj, Expr::String(key)]) => {
                        let Value::Dict(dict) = self.path(obj, depth + 1)? else { return None };
                        crate::builtins::membership_result(dict.contains_key(key.as_str()))
                    }
                    ("len" | "type", [obj]) => {
                        let Value::Dict(dict) = self.path(obj, depth + 1)? else { return None };
                        if name == "len" {
                            Value::Int(dict.len() as i64)
                        } else {
                            Value::Str(Arc::new("dict".into()))
                        }
                    }
                    _ => return None,
                }
            }
            Expr::DictLiteral(items) if std::ptr::eq(items.as_slice(), self.items) => {
                if let Some(template) = self.template {
                    let mut dict = template.clone();
                    for (key, expr, constant) in self.fields {
                        if constant.is_none() {
                            *dict.get_mut(key.as_ref())? = eval(expr)?;
                        }
                    }
                    return Some(Value::Dict(Arc::new(dict)));
                }
                let mut dict = DictMap::default();
                for (key, expr, constant) in self.fields {
                    let value = match constant {
                        Some(v) => v.clone(),
                        None => eval(expr)?,
                    };
                    dict.insert(key.clone(), value);
                }
                Value::Dict(Arc::new(dict))
            }
            Expr::DictLiteral(items) => {
                let mut dict = DictMap::default();
                for item in items {
                    let DictElement::Pair(Expr::String(key), value) = item else { return None };
                    dict.insert(Arc::from(key.as_str()), eval(value)?);
                }
                Value::Dict(Arc::new(dict))
            }
            _ => return None,
        };
        matches!(result, Value::Int(_) | Value::Str(_) | Value::Bool(_) | Value::Dict(_))
            .then_some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins::{parse_json, to_json};
    use crate::interpreter::value::LeakyFunctionBody;
    use std::sync::Mutex;

    fn callback(source: &str) -> Value {
        let mut env = Environment::new();
        for n in ["type", "len", "has_key"] {
            env.define(n.into(), Value::NativeFunction(n.into()));
        }
        env.define("x".into(), Value::Int(0));
        env.share_module_defaults();
        let body = crate::parser::Parser::new(crate::lexer::tokenize(source).unwrap()).parse();
        assert!(!body.is_empty(), "invalid test source: {source}");
        Value::Function(
            vec!["row".into()],
            LeakyFunctionBody::new(body),
            Some(Arc::new(Mutex::new(env))),
        )
    }

    #[test]
    fn map_bridge_record_projection_matches_interpreter_and_stops_before_effects() {
        let f = callback(
            r#"
            count := 0
            if has_key(row,"extra") && unknown(row) { return 1 }
            if has_key(row,"items") {
                items := row["items"]
                if type(items) == "dict" { count = len(items) }
            }
            return {"count":count,"full":count >= row["config"]["limit"]}
        "#,
        );
        let Value::Array(rows) = parse_json(
            r#"[{"config":{"limit":1}},{"config":{"limit":2},"items":{"a":1,"b":2}},{"extra":1}]"#,
        )
        .unwrap() else {
            panic!()
        };
        let mut interp = Interpreter::new();
        let mut out = vec![];
        prefix(&interp, &f, &rows, &mut out);
        assert_eq!(out.len(), 2);
        for (row, value) in rows.iter().zip(out) {
            let expected = interp.call_user_function(&f, std::slice::from_ref(row));
            assert_eq!(to_json(&value).unwrap(), to_json(&expected).unwrap());
        }
        let Value::Function(_, _, Some(owner)) = &f else { panic!() };
        owner.lock().unwrap().define("has_key".into(), Value::Int(9));
        let mut out = vec![];
        prefix(&interp, &f, &rows, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn map_bridge_borrowed_paths_guard_type_and_missing_keys() {
        let f =
            callback(r#"return {"ok":type(row["a"]["b"]) != "array","size":len(row["a"]["b"])}"#);
        let Value::Array(rows) = parse_json(r#"[{"a":{"b":{"k":1}}},{"a":{}}]"#).unwrap() else {
            panic!()
        };
        let interp = Interpreter::new();
        let mut out = vec![];
        prefix(&interp, &f, &rows, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(to_json(&out[0]).unwrap(), r#"{"ok":true,"size":1}"#);
        let Value::Function(_, _, Some(owner)) = &f else { panic!() };
        owner.lock().unwrap().define("type".into(), Value::Int(1));
        out.clear();
        prefix(&interp, &f, &rows, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn map_bridge_record_templates_recompute_fields_and_stop_on_miss() {
        let f = callback(
            r#"return {"one":"x","two":row["n"],"three":row["n"] >= 8,"four":"y","five":len(row)}"#,
        );
        let mut rows: Vec<_> =
            (0..24).map(|i| parse_json(&format!(r#"{{"n":{i}}}"#)).unwrap()).collect();
        rows[20] = parse_json("{}").unwrap();
        let mut interp = Interpreter::new();
        let mut out = vec![];
        prefix(&interp, &f, &rows, &mut out);
        assert_eq!(out.len(), 20);
        for (row, value) in rows.iter().zip(out) {
            let expected = interp.call_user_function(&f, std::slice::from_ref(row));
            assert_eq!(to_json(&value).unwrap(), to_json(&expected).unwrap());
        }
        let dup = callback(r#"return {"one":row["missing"],"two":1,"three":2,"one":"x"}"#);
        let mut out = vec![];
        prefix(&interp, &dup, &rows, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn map_bridge_record_keys_follow_the_executed_return() {
        let f = callback(
            r#"if row["early"] { return {"a":"early"} }
            return {"b":"late","n":row["n"]}"#,
        );
        let Value::Array(rows) =
            parse_json(r#"[{"early":true},{"early":false,"n":1},{"early":false,"n":2}]"#).unwrap()
        else {
            panic!()
        };
        let mut out = vec![];
        prefix(&Interpreter::new(), &f, &rows, &mut out);
        assert_eq!(
            to_json(&Value::array(out)).unwrap(),
            r#"[{"a":"early"},{"b":"late","n":1},{"b":"late","n":2}]"#
        );
    }

    #[test]
    fn map_bridge_record_projection_rejects_unsafe_operations() {
        let rows = [parse_json(r#"{"n":3}"#).unwrap()];
        let interp = Interpreter::new();
        for source in [
            r#"return {"v":row["missing"]}"#,
            r#"return {"v":print(row)}"#,
            r#"x = 1
               return {"v":x}"#,
            r#"len := 5
               return {"v":len(row)}"#,
            r#"return {"v":row["n"] / 0}"#,
        ] {
            let mut out = vec![];
            prefix(&interp, &callback(source), &rows, &mut out);
            assert!(out.is_empty(), "{source}");
        }
    }
}
