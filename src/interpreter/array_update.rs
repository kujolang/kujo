//! Evaluate small, functional array updates without materializing a chain of
//! interpreter environments. Never move from a caller, publish a binding or
//! enter an arbitrary callback. A guard miss drops the private frame, including
//! any writes, before the normal interpreter sees the original arguments.
use super::{ControlFlow, Environment, Interpreter, Value};
use crate::ast::{ArrayElement, Expr, Pattern, Stmt};
use crate::runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH as LIMIT;
use std::sync::{Arc, Mutex};

pub(super) fn try_update(
    interp: &Interpreter,
    owner: &Arc<Mutex<Environment>>,
    lexical: Option<&str>,
    params: &[String],
    args: &[Value],
    body: &[Stmt],
) -> Option<Value> {
    // Concentrate on wrappers that call an array transformation then consume
    // its result. Leave arbitrary calls, task boundaries and reentry alone.
    let eligible = match body.first() {
        Some(Stmt::Let { value: Expr::Call { .. }, .. }) => true,
        Some(Stmt::Let { value: Expr::ArrayLiteral(items), mutable: true, .. }) => {
            items.is_empty() && matches!(body.get(1), Some(Stmt::For { .. }))
        }
        _ => false,
    };
    if !eligible
        || interp.task_cancellation.is_some()
        || interp.control_flow != ControlFlow::None
        || interp.return_value.is_some()
        || interp.active_capture_index(owner).is_some()
        || interp.function_depth + 16 >= LIMIT
        || interp.call_stack.len() + 16 >= LIMIT
    {
        return None;
    }
    stacker::maybe_grow(512 * 1024, 2 * 1024 * 1024, || {
        let env = owner.try_lock().ok()?;
        if env.scopes.len() != 1 || env.has_live_capture() {
            return None;
        }
        let mut run = Run { interp, env: &env, steps: 2048, copies: 4096, arrays: 64 };
        let result = run.call(params, args, body, lexical, 0)?;
        matches!(result, Value::Array(_)).then_some(result)
    })
}

struct Run<'a> {
    interp: &'a Interpreter,
    env: &'a Environment,
    steps: usize,
    copies: usize,
    // Also bound chains of tiny nested results on speculative loops.
    arrays: usize,
}

struct Frame<'a> {
    locals: Vec<(&'a str, bool, Value)>,
    lexical: Option<&'a str>,
}

impl<'a> Frame<'a> {
    fn lookup(&self, name: &str) -> Option<usize> {
        self.locals.iter().position(|(key, _, _)| *key == name)
    }

    fn bind(&mut self, name: &'a str, mutable: bool, value: Value) -> Option<()> {
        if self.locals.len() >= 24
            || name == "null"
            || self.lexical == Some(name)
            || self.lookup(name).is_some()
        {
            return None;
        }
        self.locals.push((name, mutable, value));
        Some(())
    }
}

fn supported(v: &Value) -> bool {
    matches!(v, Value::Int(_) | Value::Str(_) | Value::Bool(_) | Value::Null | Value::Array(_))
}

// Value also stores large runtime-only variants. Reconstruct the small
// admissible variants directly into the destination, without calling the
// general Clone implementation or doing a separate validation pass.
fn extend_supported(out: &mut Vec<Value>, values: &[Value]) -> Option<()> {
    for value in values {
        match value {
            Value::Int(n) => out.push(Value::Int(*n)),
            Value::Str(s) => out.push(Value::Str(Arc::clone(s))),
            Value::Bool(b) => out.push(Value::Bool(*b)),
            Value::Null => out.push(Value::Null),
            Value::Array(a) => out.push(Value::Array(Arc::clone(a))),
            _ => return None,
        }
    }
    Some(())
}

// Copy a single edited path. Never increment and immediately decrement
// the reference count of the item being replaced or removed.
fn edited(
    values: &[Value],
    range: std::ops::Range<usize>,
    item: Option<Value>,
) -> Option<Vec<Value>> {
    let mut out = Vec::with_capacity(values.len() - range.len() + usize::from(item.is_some()));
    extend_supported(&mut out, &values[..range.start])?;
    if let Some(v) = item {
        out.push(v);
    }
    extend_supported(&mut out, &values[range.end..])?;
    Some(out)
}

impl Run<'_> {
    fn call(
        &mut self,
        params: &[String],
        args: &[Value],
        body: &[Stmt],
        lexical: Option<&str>,
        depth: usize,
    ) -> Option<Value> {
        if depth >= 12
            || params.len() != args.len()
            || params.len() > 4
            || !args.iter().all(supported)
        {
            return None;
        }
        let mut frame = Frame { locals: Vec::with_capacity(10), lexical };
        for (name, arg) in params.iter().zip(args) {
            frame.bind(name, false, arg.clone())?;
        }
        self.block(&mut frame, body, depth, 0)?
    }

    fn charge(&mut self, array: &[Value]) -> Option<()> {
        self.arrays = self.arrays.checked_sub(1)?;
        self.copies = self.copies.checked_sub(array.len() + 1)?;
        Some(())
    }

    fn block<'a>(
        &mut self,
        f: &mut Frame<'a>,
        stmts: &'a [Stmt],
        depth: usize,
        nesting: usize,
    ) -> Option<Option<Value>> {
        if nesting > 8 {
            return None;
        }
        let base = f.locals.len();
        for stmt in stmts {
            self.steps = self.steps.checked_sub(1)?;
            match stmt {
                Stmt::Let {
                    pattern: Pattern::Identifier(name),
                    mutable,
                    value,
                    type_annotation: None,
                } => {
                    f.bind(name, *mutable, self.expr(f, value, depth, 0)?)?;
                }
                Stmt::Assign { target, value } => {
                    let v = self.expr(f, value, depth, 0)?;
                    let (name, index) = match target {
                        Expr::Identifier(name) => (name, None),
                        Expr::IndexAccess { object, index } => {
                            let Expr::Identifier(name) = object.as_ref() else { return None };
                            let Value::Int(i) = self.expr(f, index, depth, 0)? else { return None };
                            (name, Some(usize::try_from(i).ok()?))
                        }
                        _ => return None,
                    };
                    let slot = f.lookup(name)?;
                    let (_, true, current) = &mut f.locals[slot] else { return None };
                    if let Some(i) = index {
                        let Value::Array(a) = current else { return None };
                        self.charge(a)?;
                        if !supported(a.get(i)?) {
                            return None;
                        }
                        if let Some(data) = Arc::get_mut(a) {
                            data[i] = v;
                        } else {
                            *a = Arc::new(edited(a, i..i + 1, Some(v))?);
                        }
                    } else {
                        *current = v;
                    }
                }
                Stmt::If { condition, then_branch, else_branch } => {
                    let Value::Bool(cond) = self.expr(f, condition, depth, 0)? else { return None };
                    let branch = if cond {
                        then_branch.as_slice()
                    } else {
                        else_branch.as_deref().unwrap_or_default()
                    };
                    if let Some(v) = self.block(f, branch, depth, nesting + 1)? {
                        return Some(Some(v));
                    }
                }
                Stmt::For { var, iterable, body } => {
                    // Retain the iterable snapshot even if its binding changes.
                    let Value::Array(items) = self.expr(f, iterable, depth, 0)? else {
                        return None;
                    };
                    if items.len() > 64 {
                        return None;
                    }
                    for item in items.iter() {
                        self.steps = self.steps.checked_sub(1)?;
                        if !supported(item) {
                            return None;
                        }
                        let base = f.locals.len();
                        f.bind(var, false, item.clone())?;
                        if let Some(v) = self.block(f, body, depth, nesting + 1)? {
                            return Some(Some(v));
                        }
                        f.locals.truncate(base);
                    }
                }
                Stmt::While { condition, body } => loop {
                    let Value::Bool(cond) = self.expr(f, condition, depth, 0)? else { return None };
                    if !cond {
                        break;
                    }
                    if let Some(v) = self.block(f, body, depth, nesting + 1)? {
                        return Some(Some(v));
                    }
                },
                Stmt::Return(Some(expr)) => return Some(Some(self.expr(f, expr, depth, 0)?)),
                _ => return None,
            }
        }
        f.locals.truncate(base);
        Some(None)
    }

    // A local or chain of simple subscripts needs no owned intermediate
    // arrays. Charge the same work as expr, even on a speculative miss.
    fn borrow<'a>(&mut self, f: &'a Frame<'_>, e: &Expr, nesting: usize) -> Option<&'a Value> {
        if nesting > 12 {
            return None;
        }
        self.steps = self.steps.checked_sub(1)?;
        match e {
            Expr::Identifier(n) => Some(&f.locals[f.lookup(n)?].2),
            Expr::IndexAccess { object, index } => {
                let Value::Array(a) = self.borrow(f, object, nesting + 1)? else { return None };
                let i = match index.as_ref() {
                    Expr::Int(i) => {
                        self.steps = self.steps.checked_sub(1)?;
                        *i
                    }
                    Expr::Identifier(_) => {
                        let Value::Int(i) = self.borrow(f, index, nesting + 1)? else {
                            return None;
                        };
                        *i
                    }
                    _ => return None,
                };
                let value = a.get(usize::try_from(i).ok()?)?;
                supported(value).then_some(value)
            }
            _ => None,
        }
    }

    fn expr(&mut self, f: &Frame<'_>, e: &Expr, depth: usize, nesting: usize) -> Option<Value> {
        self.steps = self.steps.checked_sub(1)?;
        if nesting > 12 {
            return None;
        }
        let child = nesting + 1;
        let result = match e {
            Expr::Int(i) => Value::Int(*i),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Identifier(n) if n == "null" => Value::Null,
            Expr::Identifier(n) => f.locals[f.lookup(n)?].2.clone(),
            Expr::IndexAccess { object, index } => {
                let owned;
                let source = if let Some(value) = self.borrow(f, object, child) {
                    value
                } else {
                    owned = self.expr(f, object, depth, child)?;
                    &owned
                };
                let Value::Array(a) = source else { return None };
                let Value::Int(i) = self.expr(f, index, depth, child)? else { return None };
                let v = a.get(usize::try_from(i).ok()?)?;
                if !supported(v) {
                    return None;
                }
                v.clone()
            }
            Expr::ArrayLiteral(items) if items.len() <= 16 => {
                self.arrays = self.arrays.checked_sub(1)?;
                let mut values = Vec::with_capacity(items.len());
                for item in items {
                    let ArrayElement::Single(expr) = item else { return None };
                    values.push(self.expr(f, expr, depth, child)?);
                }
                Value::array(values)
            }
            Expr::UnaryOp { op, operand } if op == "!" => {
                let Value::Bool(b) = self.expr(f, operand, depth, child)? else { return None };
                Value::Bool(!b)
            }
            Expr::BinaryOp { left, op, right } => {
                let a = self.expr(f, left, depth, child)?;
                match (op.as_str(), &a) {
                    ("&&", Value::Bool(false)) | ("||", Value::Bool(true)) => return Some(a),
                    ("&&" | "||", Value::Bool(_)) => {}
                    ("+" | "-" | "<" | ">" | "==" | "!=" | "<=" | ">=", _) => {}
                    _ => return None,
                }
                let b = self.expr(f, right, depth, child)?;
                if matches!((&a, &b), (Value::Array(_), Value::Array(_)))
                    || (matches!(op.as_str(), "+" | "-")
                        && !matches!((&a, &b), (Value::Int(_), Value::Int(_))))
                {
                    return None;
                }
                self.interp.binary_op_value(&a, op, &b)
            }
            Expr::Call { function, args } if args.len() <= 4 => {
                let Expr::Identifier(name) = function.as_ref() else { return None };
                if name == "null" || f.lexical == Some(name) || f.lookup(name).is_some() {
                    return None;
                }
                // Never bypass a module override, even for an otherwise
                // trivial read. Keep complex argument expressions on the
                // general path below.
                if matches!(name.as_str(), "len" | "index_of")
                    && self.env.module_native_is_unshadowed(name)
                    && Interpreter::native_function_capabilities(name).is_empty()
                {
                    match (name.as_str(), args.as_slice()) {
                        ("len", [a]) => {
                            if let Some(Value::Array(a)) = self.borrow(f, a, child) {
                                return Some(Value::Int(a.len() as i64));
                            }
                        }
                        ("index_of", [a, key]) => {
                            if let (Some(Value::Array(a)), Some(key)) =
                                (self.borrow(f, a, child), self.borrow(f, key, child))
                            {
                                return Some(Value::Int(crate::builtins::array_index_of(a, key)));
                            }
                        }
                        _ => {}
                    }
                }
                let mut inputs = Vec::with_capacity(args.len());
                for arg in args {
                    inputs.push(self.expr(f, arg, depth, child)?)
                }
                if let Some((params, body)) = self.env.module_helper(name) {
                    let code = body.get();
                    if let Some(v) = code
                        .array_reader(params)
                        .and_then(|p| p.evaluate(self.interp, self.env, params, &inputs))
                    {
                        v
                    } else {
                        stacker::maybe_grow(512 * 1024, 2 * 1024 * 1024, || {
                            self.call(params, &inputs, &code, None, depth + 1)
                        })?
                    }
                } else {
                    self.builtin(name, &inputs)?
                }
            }
            _ => return None,
        };
        supported(&result).then_some(result)
    }

    fn builtin(&mut self, name: &str, args: &[Value]) -> Option<Value> {
        if !self.env.module_native_is_unshadowed(name)
            || !Interpreter::native_function_capabilities(name).is_empty()
        {
            return None;
        }
        let Value::Array(a) = args.first()? else { return None };
        match (name, args) {
            ("push" | "append", [_, value]) => {
                self.charge(a)?;
                Some(Value::array(edited(a, a.len()..a.len(), Some(value.clone()))?))
            }
            ("len", [_]) => Some(Value::Int(a.len() as i64)),
            ("index_of", [_, key]) => Some(Value::Int(crate::builtins::array_index_of(a, key))),
            ("insert", [_, Value::Int(i), v]) => {
                self.charge(a)?;
                let i = crate::builtins::array_insert_index(a.len(), *i).ok()?;
                Some(Value::array(edited(a, i..i, Some(v.clone()))?))
            }
            ("remove_at", [_, Value::Int(i)]) => {
                self.charge(a)?;
                let i = crate::builtins::array_remove_index(a.len(), *i).ok()?;
                if !supported(&a[i]) {
                    return None;
                }
                let v = a[i].clone();
                let out = edited(a, i..i + 1, None)?;
                Some(Value::array(vec![Value::array(out), v]))
            }
            ("slice", [_, Value::Int(start), Value::Int(end)]) => {
                self.charge(a)?;
                let (lo, hi) = super::native_functions::collections::normalize_slice_bounds(
                    a.len(),
                    *start,
                    *end,
                );
                let mut out = Vec::with_capacity(hi - lo);
                extend_supported(&mut out, &a[lo..hi])?;
                Some(Value::array(out))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpreter::value::LeakyFunctionBody;

    fn parse(src: &str) -> Vec<Stmt> {
        let program = crate::parser::Parser::new(crate::lexer::tokenize(src).unwrap())
            .parse_with_diagnostics();
        assert!(program.diagnostics.is_empty(), "{src}");
        program.stmts
    }

    fn module() -> Arc<Mutex<Environment>> {
        let mut env = Environment::new();
        for n in ["len", "insert", "slice", "remove_at", "index_of", "push"] {
            env.define(n.into(), Value::NativeFunction(n.into()));
        }
        let code = parse(
            "if x == 0 { return a }\nlet b := insert(a, 0, x)\nreturn extend_front(b, x - 1)",
        );
        env.define(
            "extend_front".into(),
            Value::Function(vec!["a".into(), "x".into()], LeakyFunctionBody::new(code), None),
        );
        env.share_module_defaults();
        Arc::new(Mutex::new(env))
    }

    #[test]
    fn private_recursive_updates_preserve_inputs_and_match_interpreter() {
        let mut interp = Interpreter::new();
        let env = module();
        let args = [Value::array(vec![Value::Int(9)])];
        let names = vec!["a".into()];
        let code=parse("mut b := extend_front(a, 2)\nlet saved := b\nb[1] = 8\nreturn [b, saved, remove_at(b, 0)[0], slice(b, 0, 2)]");
        let result = try_update(&interp, &env, None, &names, &args, &code).unwrap();
        // Wrapping in a block forces ordinary interpreter execution.
        let slow =
            Value::Function(names, LeakyFunctionBody::new(vec![Stmt::Block(code)]), Some(env));
        let reference = interp.call_user_function(&slow, &args);
        assert!(Value::equals(&result, &reference), "{result:?} vs {reference:?}");
        assert!(Value::equals(&args[0], &Value::array(vec![Value::Int(9)])));
    }

    #[test]
    fn borrowed_nested_reads_check_types_bounds_and_native_overrides() {
        let interp = Interpreter::new();
        let env = module();
        let names = vec!["a".into()];
        let args = [Value::array(vec![Value::array(vec![Value::Int(9)])])];
        let run = |source: &str| try_update(&interp, &env, None, &names, &args, &parse(source));
        let source = "let i := len(a[0])\nlet k := 0\nreturn [i,index_of(a[k],a[k][0])]";
        assert!(Value::equals(
            &run(source).unwrap(),
            &Value::array(vec![Value::Int(1), Value::Int(0)])
        ));
        for invalid in ["let n := len(a[1])\nreturn [n]", "let n := len(a[0][0])\nreturn [n]"] {
            assert!(run(invalid).is_none());
        }
        env.lock().unwrap().define("len".into(), Value::Int(0));
        assert!(run(source).is_none());
    }

    #[test]
    fn bounded_array_iteration_keeps_its_snapshot_and_discards_partial_results() {
        let mut interp = Interpreter::new();
        let env = module();
        let names = vec!["a".to_string()];
        let args = [Value::array(vec![Value::Int(5), Value::Int(8)])];
        for source in [
            "mut r := []\nfor x in a { let y := x + 1\nr = push(r,y) }\nreturn r",
            "mut r := slice(a,0,2)\nfor x in r { r[1] = 0\nr = push(r,x) }\nreturn r",
        ] {
            let code = parse(source);
            let fast = try_update(&interp, &env, None, &names, &args, &code).unwrap();
            let slow = Value::Function(
                names.clone(),
                LeakyFunctionBody::new(vec![Stmt::Block(code)]),
                Some(env.clone()),
            );
            assert!(Value::equals(&fast, &interp.call_user_function(&slow, &args)));
        }
        let code = parse("mut r := []\nfor x in a { r = push(r,x) }\nreturn r");
        let long = [Value::array(vec![Value::Int(1); 65])];
        assert!(try_update(&interp, &env, None, &names, &long, &code).is_none());
        env.lock().unwrap().define("push".into(), Value::Int(0));
        assert!(try_update(&interp, &env, None, &names, &args, &code).is_none());
    }

    #[test]
    fn edited_paths_share_nested_arrays_and_refuse_unsupported_copies() {
        let child = Arc::new(vec![Value::Null]);
        let input =
            [Value::Array(child.clone()), Value::Bool(true), Value::Str(Arc::new("z".into()))];
        let out = edited(&input, 1..2, Some(Value::Int(3))).unwrap();
        assert!(matches!(&out[0], Value::Array(a) if Arc::ptr_eq(a,&child)));
        assert!(matches!(out[1], Value::Int(3)));
        assert!(matches!(input[1], Value::Bool(true)));
        assert!(matches!(&out[2], Value::Str(s) if **s=="z"));
        assert_eq!(edited(&input, 0..1, None).unwrap().len(), 2);
        assert_eq!(edited(&input, 3..3, Some(Value::Null)).unwrap().len(), 4);
        assert!(edited(&[Value::Int(0), Value::Float(1.0)], 0..0, None).is_none());
    }

    #[test]
    fn failed_array_update_is_private_and_falls_back() {
        let interp = Interpreter::new();
        let env = module();
        let names = vec!["a".into()];
        let args = [Value::array(vec![Value::Int(17)])];
        for tail in [
            "b[99] = 2",
            "outer = b",
            "print(b)",
            "while true { b = [b] }",
            "let c := extend_front(b, 99)",
        ] {
            let code = parse(&format!("mut b := slice(a, 0, 1)\nb[0] = 42\n{tail}\nreturn b"));
            assert!(try_update(&interp, &env, None, &names, &args, &code).is_none(), "{tail}");
            assert!(Value::equals(&args[0], &Value::array(vec![Value::Int(17)])));
        }
        let code = parse("let b := slice(a, 0, 1)\nreturn b");
        env.lock().unwrap().define("slice".into(), Value::Int(0));
        assert!(try_update(&interp, &env, None, &names, &args, &code).is_none());
    }
}
