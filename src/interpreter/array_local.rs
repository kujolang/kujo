//! Bounded, effect-free interpreter path for array readers. Scalar temporaries
//! live in slots, and array/string operands borrow the caller's arguments.
//! A failed guard discards the slots and leaves normal evaluation untouched.
use super::{ControlFlow, Interpreter, Value};
use crate::ast::{Expr, Pattern, Stmt};
use crate::runtime_limits::DEFAULT_MAX_INTERPRETER_CALL_DEPTH as LIMIT;

const SLOTS: usize = 24;
#[derive(Clone, Copy)]
enum Cell<'a> {
    Int(i64),
    Bool(bool),
    Text(&'a str),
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
    Len(usize),
    Read(usize, usize),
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
    code: Vec<(usize, Op)>,
    needs_len: bool,
}

struct Builder<'a> {
    locals: Vec<(&'a str, bool)>,
    code: Vec<(usize, Op)>,
    needs_len: bool,
    reads_array: bool,
}

impl<'a> Builder<'a> {
    fn bind(&mut self, name: &'a str, mutable: bool) -> Option<()> {
        if self.locals.len() >= SLOTS || matches!(name, "null" | "len") || self.slot(name).is_some()
        {
            return None;
        }
        self.locals.push((name, mutable));
        Some(())
    }

    fn slot(&self, name: &str) -> Option<usize> {
        self.locals.iter().position(|(n, _)| *n == name)
    }

    fn expr(&mut self, expr: &Expr, dest: usize, depth: usize) -> Option<()> {
        if depth > 24 || dest >= SLOTS || self.code.len() >= 512 {
            return None;
        }
        let op = match expr {
            Expr::Identifier(name) => Op::Copy(self.slot(name)?),
            Expr::Int(i) => Op::Int(*i),
            Expr::IndexAccess { object, index } => {
                self.reads_array = true;
                self.expr(object, dest, depth + 1)?;
                self.expr(index, dest + 1, depth + 1)?;
                Op::Read(dest, dest + 1)
            }
            Expr::Call { function, args } if matches!(function.as_ref(), Expr::Identifier(n) if n == "len") =>
            {
                let [arg] = args.as_slice() else { return None };
                self.needs_len = true;
                self.expr(arg, dest, depth + 1)?;
                Op::Len(dest)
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
                self.expr(left, dest, depth + 1)?;
                self.expr(right, dest + 1, depth + 1)?;
                Op::Binary(dest, binary, dest + 1)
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
                    self.expr(value, tmp, depth + 1)?;
                    self.code.push((slot, Op::Copy(tmp)));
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
                    self.expr(expr, tmp, depth + 1)?;
                    self.code.push((0, Op::Return(tmp)));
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
        let mut b = Builder { locals: vec![], code: vec![], needs_len: false, reads_array: false };
        for param in params {
            b.bind(param, false)?;
        }
        b.block(body, 0)?;
        if !b.reads_array {
            return None;
        }
        Some(Self { params: params.to_vec(), code: b.code, needs_len: b.needs_len })
    }

    // Only uncaptured, named calls after argument evaluation and arity checks.
    pub(super) fn run(
        &self,
        interp: &Interpreter,
        params: &[String],
        args: &[Value],
    ) -> Option<Value> {
        if params != self.params
            || args.len() != params.len()
            || interp.task_cancellation.is_some()
            || interp.return_value.is_some()
            || interp.control_flow != ControlFlow::None
            || interp.function_depth >= LIMIT
            || interp.call_stack.len() >= LIMIT
            || (self.needs_len
                && (!interp.env.global_native_is_unshadowed("len")
                    || !Interpreter::native_function_capabilities("len").is_empty()))
        {
            return None;
        }
        use Cell::*;
        let mut slots = [Int(0); SLOTS];
        for (v, arg) in slots.iter_mut().zip(args) {
            *v = Cell::read(arg)?;
        }
        let mut pc = 0;
        // Bound speculative work, including loops that do not terminate.
        for _ in 0..1024 {
            let &(to, op) = self.code.get(pc)?;
            pc += 1;
            slots[to] = match op {
                Op::Int(i) => Int(i),
                Op::Copy(s) => slots[s],
                Op::Len(s) => {
                    let Array(a) = slots[s] else { return None };
                    Int(a.len() as i64)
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
                Op::Return(s) => {
                    return match slots[s] {
                        Int(i) => Some(Value::Int(i)),
                        Bool(b) => Some(Value::Bool(b)),
                        _ => None,
                    }
                }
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
