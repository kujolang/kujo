//! Bounded, effect-free interpreter path for array readers. Scalar temporaries
//! live in slots, and array/string operands borrow the caller's arguments.
//! A failed guard discards the slots and leaves normal evaluation untouched.
use super::{ControlFlow, Environment, Interpreter, Value};
use crate::ast::{Expr, Pattern, Stmt};
use crate::runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH as LIMIT;

const SLOTS: usize = 24;
#[derive(Clone, Copy)]
enum Cell<'a> {
    Int(i64),
    Bool(bool),
    Text(&'a std::sync::Arc<String>),
    Null,
    Array(&'a [Value]),
}

impl<'a> Cell<'a> {
    fn read(v: &'a Value) -> Option<Self> {
        Some(match v {
            Value::Int(i) => Self::Int(*i),
            Value::Bool(b) => Self::Bool(*b),
            Value::Str(s) => Self::Text(s),
            Value::Array(a) => Self::Array(a),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy)]
enum Op {
    Int(i64),
    Copy(usize),
    Null,
    Not(usize),
    Search(usize),
    Helper(usize),
    Len(usize),
    Read(usize, usize),
    ReadOffset(usize, usize, i64),
    AddImmediate(usize, i64),
    Binary(usize, Binary, usize),
    Branch(usize, usize),
    Jump(usize),
    Return(usize),
}

#[derive(Clone, Copy)]
enum Binary {
    Add,
    Sub,
    Div,
    Lt,
    Le,
    Eq,
    Ge,
    Gt,
}

#[derive(Clone)]
pub(super) struct Plan {
    params: Vec<String>,
    declarations: Vec<String>,
    code: Vec<(usize, Op)>,
    needs_len: bool,
    needs_search: bool,
    helper: Option<String>,
}

struct Builder<'a> {
    locals: Vec<(&'a str, bool)>,
    code: Vec<(usize, Op)>,
    needs_len: bool,
    needs_search: bool,
    helper: Option<String>,
    reads_array: bool,
}

impl<'a> Builder<'a> {
    fn bind(&mut self, name: &'a str, mutable: bool) -> Option<()> {
        if self.locals.len() >= SLOTS
            || matches!(name, "null" | "len" | "index_of")
            || self.slot(name).is_some()
        {
            return None;
        }
        self.locals.push((name, mutable));
        Some(())
    }

    fn slot(&self, name: &str) -> Option<usize> {
        self.locals.iter().position(|(n, _)| *n == name)
    }

    // Locals occupy slots strictly below all temporary destinations. Read
    // them directly instead of generating a Copy for every operand.
    fn operand(&mut self, expr: &Expr, dest: usize, depth: usize) -> Option<usize> {
        if let Expr::Identifier(name) = expr {
            if let Some(slot) = self.slot(name) {
                return Some(slot);
            }
        }
        self.expr(expr, dest, depth)?;
        Some(dest)
    }

    fn offset(&self, expr: &Expr) -> Option<(usize, i64)> {
        let Expr::BinaryOp { left, op, right } = expr else { return None };
        let (Expr::Identifier(name), Expr::Int(n)) = (left.as_ref(), right.as_ref()) else {
            return None;
        };
        let delta = match op.as_str() {
            "+" => *n,
            "-" => n.checked_neg()?,
            _ => return None,
        };
        Some((self.slot(name)?, delta))
    }

    fn expr(&mut self, expr: &Expr, dest: usize, depth: usize) -> Option<()> {
        if depth > 24 || dest >= SLOTS || self.code.len() >= 512 {
            return None;
        }
        let op = match expr {
            Expr::Identifier(name) if name == "null" => Op::Null,
            Expr::Identifier(name) => Op::Copy(self.slot(name)?),
            Expr::UnaryOp { op, operand } if op == "!" => {
                self.expr(operand, dest, depth + 1)?;
                Op::Not(dest)
            }
            Expr::Int(i) => Op::Int(*i),
            Expr::IndexAccess { object, index } => {
                self.reads_array = true;
                let source = self.operand(object, dest, depth + 1)?;
                if let Some((slot, offset)) = self.offset(index) {
                    Op::ReadOffset(source, slot, offset)
                } else {
                    Op::Read(source, self.operand(index, dest + 1, depth + 1)?)
                }
            }
            Expr::Call { function, args } if matches!(function.as_ref(), Expr::Identifier(n) if n == "len") =>
            {
                let [arg] = args.as_slice() else { return None };
                self.needs_len = true;
                Op::Len(self.operand(arg, dest, depth + 1)?)
            }
            Expr::Call { function, args } => {
                let Expr::Identifier(name) = function.as_ref() else { return None };
                let [a, b] = args.as_slice() else { return None };
                if self.slot(name).is_some() || name == "null" {
                    return None;
                }
                self.expr(a, dest, depth + 1)?;
                self.expr(b, dest + 1, depth + 1)?;
                if name == "index_of" {
                    self.needs_search = true;
                    Op::Search(dest)
                } else {
                    if self.helper.as_ref().is_some_and(|old| old != name) {
                        return None;
                    }
                    self.helper = Some(name.clone());
                    Op::Helper(dest)
                }
            }
            Expr::BinaryOp { left, op, right } => {
                let binary = match op.as_str() {
                    "+" => Binary::Add,
                    "-" => Binary::Sub,
                    "/" => Binary::Div,
                    "<" => Binary::Lt,
                    "<=" => Binary::Le,
                    "==" => Binary::Eq,
                    ">=" => Binary::Ge,
                    ">" => Binary::Gt,
                    _ => return None,
                };
                if let Some((slot, delta)) = self.offset(expr) {
                    Op::AddImmediate(slot, delta)
                } else {
                    let a = self.operand(left, dest, depth + 1)?;
                    let b = self.operand(right, dest + 1, depth + 1)?;
                    Op::Binary(a, binary, b)
                }
            }
            _ => return None,
        };
        self.code.push((dest, op));
        Some(())
    }

    fn block(&mut self, stmts: &'a [Stmt], depth: usize) -> Option<()> {
        if depth > 12 {
            return None;
        }
        let base = self.locals.len();
        for stmt in stmts {
            let tmp = self.locals.len();
            match stmt {
                Stmt::Let {
                    pattern: Pattern::Identifier(name),
                    value,
                    mutable,
                    type_annotation: None,
                } => {
                    self.expr(value, tmp, depth + 1)?;
                    self.bind(name, *mutable)?;
                }
                Stmt::Assign { target: Expr::Identifier(name), value } => {
                    let slot = self.slot(name)?;
                    if !self.locals[slot].1 {
                        return None;
                    }
                    if let Some((from, delta)) = self.offset(value) {
                        self.code.push((slot, Op::AddImmediate(from, delta)));
                    } else {
                        let from = self.operand(value, tmp, depth + 1)?;
                        self.code.push((slot, Op::Copy(from)));
                    }
                }
                Stmt::If { condition, then_branch: body, .. } | Stmt::While { condition, body } => {
                    let start = self.code.len();
                    self.expr(condition, tmp, depth + 1)?;
                    let branch = self.code.len();
                    self.code.push((0, Op::Branch(tmp, 0)));
                    self.block(body, depth + 1)?;
                    match stmt {
                        Stmt::While { .. } => self.code.push((0, Op::Jump(start))),
                        Stmt::If { else_branch: Some(other), .. } => {
                            let jump = self.code.len();
                            self.code.push((0, Op::Jump(0)));
                            self.code[branch].1 = Op::Branch(tmp, jump + 1);
                            self.block(other, depth + 1)?;
                            self.code[jump].1 = Op::Jump(self.code.len());
                            continue;
                        }
                        _ => {}
                    }
                    self.code[branch].1 = Op::Branch(tmp, self.code.len());
                }
                Stmt::Return(Some(expr)) => {
                    let from = self.operand(expr, tmp, depth + 1)?;
                    self.code.push((0, Op::Return(from)));
                }
                _ => return None,
            }
        }
        self.locals.truncate(base);
        Some(())
    }
}

impl Plan {
    pub(super) fn build(params: &[String], body: &[Stmt]) -> Option<Self> {
        let mut b = Builder {
            locals: vec![],
            code: vec![],
            needs_len: false,
            needs_search: false,
            helper: None,
            reads_array: false,
        };
        for param in params {
            b.bind(param, false)?;
        }
        b.block(body, 0)?;
        if !b.reads_array {
            return None;
        }
        Some(Self {
            params: params.to_vec(),
            declarations: body
                .iter()
                .filter_map(|stmt| match stmt {
                    Stmt::Let { pattern: Pattern::Identifier(name), .. } => Some(name.clone()),
                    _ => None,
                })
                .collect(),
            code: b.code,
            needs_len: b.needs_len,
            needs_search: b.needs_search,
            helper: b.helper,
        })
    }

    // The captured path is limited to a single inactive module snapshot. The
    // snapshot never escapes the lock and no callbacks or effects run under it.
    pub(super) fn imported(
        &self,
        interp: &Interpreter,
        params: &[String],
        args: &[Value],
        owner: &std::sync::Arc<std::sync::Mutex<Environment>>,
        lexical: Option<&str>,
    ) -> Option<Value> {
        if interp.active_capture_index(owner).is_some()
            || lexical.is_some_and(|n| {
                matches!(n, "len" | "index_of")
                    || self.helper.as_deref() == Some(n)
                    || self.params.iter().chain(&self.declarations).any(|p| p == n)
            })
        {
            return None;
        }
        let env = owner.try_lock().ok()?;
        if env.scopes.len() != 1 || env.has_live_capture() {
            return None;
        }
        self.evaluate(interp, &env, params, args)
    }

    // Only uncaptured, named calls after argument evaluation and arity checks.
    pub(super) fn run(
        &self,
        interp: &Interpreter,
        params: &[String],
        args: &[Value],
    ) -> Option<Value> {
        self.evaluate(interp, &interp.env, params, args)
    }

    pub(super) fn evaluate(
        &self,
        interp: &Interpreter,
        env: &Environment,
        params: &[String],
        args: &[Value],
    ) -> Option<Value> {
        if params != self.params
            || args.len() != params.len()
            || interp.task_cancellation.is_some()
            || interp.return_value.is_some()
            || interp.control_flow != ControlFlow::None
            || interp.function_depth + 2 >= LIMIT
            || interp.call_stack.len() + 2 >= LIMIT
        {
            return None;
        }
        let mut slots = [Cell::Int(0); SLOTS];
        for (v, arg) in slots.iter_mut().zip(args) {
            *v = Cell::read(arg)?;
        }
        let mut budget = 1024;
        match self.execute(env, slots, &mut budget)? {
            Cell::Int(i) => Some(Value::Int(i)),
            Cell::Bool(b) => Some(Value::Bool(b)),
            Cell::Null => Some(Value::Null),
            _ => None,
        }
    }

    fn execute<'a>(
        &self,
        env: &Environment,
        mut slots: [Cell<'a>; SLOTS],
        budget: &mut usize,
    ) -> Option<Cell<'a>> {
        use Cell::*;
        for (used, name) in [(self.needs_len, "len"), (self.needs_search, "index_of")] {
            if used
                && (!env.global_native_is_unshadowed(name)
                    || !Interpreter::native_function_capabilities(name).is_empty())
            {
                return None;
            }
        }
        // The environment stays borrowed throughout execution. Resolve an
        // immutable callee once per frame, never across calls or snapshots.
        let helper = if let Some(name) = &self.helper {
            let (params, body) = env.module_helper(name)?;
            if params.len() != 2 {
                return None;
            }
            Some((params, body.get()))
        } else {
            None
        };
        let helper = match &helper {
            Some((params, body)) => {
                let plan = body.array_reader(params)?;
                if plan.helper.is_some() || plan.params != **params {
                    return None;
                }
                Some(plan)
            }
            None => None,
        };
        let mut pc = 0;
        // Bound speculative work, including loops that do not terminate.
        while *budget > 0 {
            *budget -= 1;
            let &(to, op) = self.code.get(pc)?;
            pc += 1;
            slots[to] = match op {
                Op::Int(i) => Int(i),
                Op::Null => Null,
                Op::Not(i) => {
                    let Bool(b) = slots[i] else { return None };
                    Bool(!b)
                }
                Op::Search(i) => {
                    let Array(a) = slots[i] else { return None };
                    let key = match slots[i + 1] {
                        Int(n) => Value::Int(n),
                        Text(s) => Value::Str(s.clone()),
                        _ => return None,
                    };
                    Int(crate::builtins::array_index_of(a, &key))
                }
                Op::Helper(i) => {
                    let plan = helper?;
                    let mut nested = [Int(0); SLOTS];
                    nested[..2].copy_from_slice(&slots[i..i + 2]);
                    plan.execute(env, nested, budget)?
                }
                Op::Copy(s) => slots[s],
                Op::Len(s) => {
                    let Array(a) = slots[s] else { return None };
                    Int(a.len() as i64)
                }
                Op::AddImmediate(s, delta) => {
                    let Int(n) = slots[s] else { return None };
                    Int(n.checked_add(delta)?)
                }
                Op::ReadOffset(s, i, delta) => {
                    let (Array(a), Int(n)) = (slots[s], slots[i]) else { return None };
                    Cell::read(a.get(usize::try_from(n.checked_add(delta)?).ok()?)?)?
                }
                Op::Read(s, i) => {
                    let (Array(a), Int(index)) = (slots[s], slots[i]) else { return None };
                    Cell::read(a.get(usize::try_from(index).ok()?)?)?
                }
                Op::Binary(a, op, b) => {
                    use Binary::*;
                    match (slots[a], op, slots[b]) {
                        (Int(x), Add, Int(y)) => Int(x.checked_add(y)?),
                        (Int(x), Sub, Int(y)) => Int(x.checked_sub(y)?),
                        (Int(x), Div, Int(y)) => Int(x.checked_div(y)?),
                        (x, cmp, y) => {
                            let order = match (x, y) {
                                (Int(i), Int(j)) => i.cmp(&j),
                                (Text(i), Text(j)) => i.cmp(j),
                                _ => return None,
                            };
                            Bool(match cmp {
                                Lt => order.is_lt(),
                                Le => order.is_le(),
                                Eq => order.is_eq(),
                                Ge => order.is_ge(),
                                Gt => order.is_gt(),
                                _ => return None,
                            })
                        }
                    }
                }
                Op::Branch(s, target) => {
                    let Bool(cond) = slots[s] else { return None };
                    if !cond {
                        pc = target;
                    }
                    continue;
                }
                Op::Jump(target) => {
                    pc = target;
                    continue;
                }
                Op::Return(s) => return Some(slots[s]),
            };
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn plan(source: &str) -> Option<Plan> {
        let parsed = crate::parser::Parser::new(crate::lexer::tokenize(source).unwrap())
            .parse_with_diagnostics();
        assert!(parsed.diagnostics.is_empty(), "{source}");
        Plan::build(&["a".into(), "x".into()], &parsed.stmts)
    }

    #[test]
    fn local_array_loop_guards_lexical_bindings_and_dynamic_types() {
        let code = plan("mut i := 0\nwhile i < len(a) { let k := a[i]\nif k >= x { return i }\ni += 1 }\nreturn i").unwrap();
        let mut interp = Interpreter::new();
        let names = ["a".into(), "x".into()];
        let xs = Value::Array(Arc::new(vec![Value::Int(1), Value::Int(4)]));
        let args = [xs.clone(), Value::Int(3)];
        assert!(matches!(code.run(&interp, &names, &args), Some(Value::Int(1))));
        assert!(matches!(
            code.run(&interp, &names, &[xs.clone(), Value::Int(8)]),
            Some(Value::Int(2))
        ));
        assert!(code.run(&interp, &names, &[xs, Value::Float(1.5)]).is_none());
        assert!(code.run(&interp, &["x".into(), "a".into()], &args).is_none());
        interp.env.define("len".into(), Value::NativeFunction("print".into()));
        assert!(code.run(&interp, &names, &args).is_none());
    }

    #[test]
    fn direct_operands_preserve_order_and_checked_offsets() {
        let interp = Interpreter::new();
        let names = ["a".into(), "x".into()];
        let run = |src: &str, x| {
            plan(src).unwrap().run(
                &interp,
                &names,
                &[Value::array(vec![Value::Int(7), Value::Int(4)]), Value::Int(x)],
            )
        };
        let src = "mut i := x\ni += 1\nreturn (a[i - 1] - a[i]) + (a[x + 1] + x)";
        assert!(matches!(run(src, 0), Some(Value::Int(7))));
        for x in [i64::MAX, i64::MIN, -1, 1] {
            assert!(run(src, x).is_none());
        }
        assert!(run("return a[x + 1]", i64::MAX).is_none());
        assert!(run("return a[x - 1]", i64::MIN).is_none());
        assert!(run("return a[x] + 1", 2).is_none());
    }

    #[test]
    fn imported_reader_checks_helper_identity_and_shadowed_natives() {
        let mut interp = Interpreter::new();
        let module = &mut interp.env;
        let helper =
            crate::parser::Parser::new(crate::lexer::tokenize("return a[0] + x").unwrap()).parse();
        let names = vec!["a".to_owned(), "x".to_owned()];
        module.define(
            "offset".into(),
            Value::Function(
                names.clone(),
                super::super::value::LeakyFunctionBody::new(helper),
                None,
            ),
        );
        module.share_module_defaults();
        let reader =
            plan("let i := offset(a, x)\nif i < 0 { return null }\nreturn index_of(a, a[i])")
                .unwrap();
        let args = [Value::array(vec![Value::Int(0), Value::Int(7)]), Value::Int(1)];
        assert!(matches!(reader.run(&interp, &names, &args), Some(Value::Int(1))));
        interp.env.define("offset".into(), Value::Int(1));
        assert!(reader.run(&interp, &names, &args).is_none());
    }

    #[test]
    fn local_array_guard_misses_do_not_publish() {
        for src in [
            "a[0] = 1\nreturn a[0]",
            "return other(a[0])",
            "let b := a[0]\nb = x\nreturn b",
            "let x := a[0]\nreturn x",
            "counter += 1\nreturn a[0]",
        ] {
            assert!(plan(src).is_none(), "{src}");
        }
        let interp = Interpreter::new();
        let args = [Value::Array(Arc::new(vec![Value::Int(i64::MAX)])), Value::Int(1)];
        for src in [
            "return a[x]",
            "return a[0] + x",
            "return a[0] / 0",
            "while x > 0 { let k := a[0] }\nreturn x",
        ] {
            assert!(
                plan(src).unwrap().run(&interp, &["a".into(), "x".into()], &args).is_none(),
                "{src}"
            );
        }
    }
}
