//! Inline reachable, nonrecursive functions into typed register IR. Each
//! invocation has its own lexical scope, loop stack and return join.
mod batch;
use super::ir::{Arg, Bin, Cond, Op, Program};
use super::limits;
use crate::{
    ast::{Expr, Pattern, Stmt},
    lexer, parser,
};
use std::collections::BTreeMap;
use Arg::Imm;

type R<T> = Result<T, String>;
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ty {
    Int,
    Bool,
    Text,
    Unit,
    Arguments,
    Bytes,
    Vector,
    Integers(Vec<i64>),
    Functions(Vec<String>),
    Selected(Vec<String>),
}
use Ty::*;
#[derive(Clone, Debug)]
struct Value(Ty, Vec<Arg>);
impl Value {
    fn int(a: Arg) -> Self {
        Self(Int, vec![a])
    }
    fn unit() -> Self {
        Self(Unit, vec![])
    }
    fn word(&self) -> Arg {
        self.1[0]
    }
}

#[derive(Default)]
struct Frame {
    locals: Vec<(String, Value, bool)>,
    loops: Vec<(usize, usize)>,
    result: Option<Value>,
    end: usize,
    library: bool,
    entry: bool,
    depth: usize,
}
impl Frame {
    fn find(&self, name: &str) -> Option<usize> {
        self.locals.iter().rposition(|(n, _, _)| n == name)
    }
}
type Functions<'a> = BTreeMap<&'a str, &'a Stmt>;
struct Backend<'a> {
    batch: bool,
    user: Functions<'a>,
    lib: Functions<'a>,
    ir: Program,
    active: Vec<(bool, String)>,
    budget: usize,
    position: &'a std::cell::Cell<usize>,
    called: std::collections::BTreeSet<String>,
}
fn functions(stmts: &[Stmt]) -> R<Functions<'_>> {
    let mut out = BTreeMap::new();
    for stmt in stmts {
        if let Stmt::FuncDef { name, .. } = stmt {
            if out.insert(name.as_str(), stmt).is_some() {
                return Err(format!("duplicate function {name}"));
            }
        }
    }
    Ok(out)
}
#[cfg(test)]
pub(super) fn translate(
    program: &[Stmt],
    position: &std::cell::Cell<usize>,
    policy: super::Policy,
    optimize: bool,
) -> R<Program> {
    translate_profile(program, position, policy, optimize, false)
}
pub(super) fn translate_profile(
    program: &[Stmt],
    position: &std::cell::Cell<usize>,
    policy: super::Policy,
    optimize: bool,
    batch: bool,
) -> R<Program> {
    let source = if batch {
        concat!(include_str!("io.kujo"), "\n", include_str!("batch.kujo"))
    } else {
        include_str!("io.kujo")
    };
    let tokens = lexer::tokenize_with_file(source, Some("native library"))
        .map_err(|_| "invalid native library")?;
    let lib = parser::Parser::new(tokens).parse_without_ast_spans();
    if !lib.diagnostics.is_empty() {
        return Err("invalid native library".into());
    }
    let mut b = Backend {
        batch,
        user: functions(program)?,
        lib: functions(&lib.stmts)?,
        ir: Program::default(),
        active: vec![],
        budget: limits::EXPANSION,
        position,
        called: Default::default(),
    };
    b.ir.policy = policy;
    b.ir.buffered = batch;
    b.ir.unoptimized = !optimize;
    let mut f = Frame { entry: true, ..Frame::default() };
    b.block(&mut f, program)?;
    for (index, stmt) in program.iter().enumerate() {
        if let Stmt::FuncDef { name, .. } = stmt {
            if !b.called.contains(name) {
                position.set(index);
                return Err(format!("unverified unused function {name}"));
            }
        }
    }
    b.ir.effect(Op::Exit, &[Imm(0)]);
    b.ir.verify()?;
    if optimize {
        b.ir.simplify();
        b.ir.compact();
    }
    Ok(b.ir)
}
impl Backend<'_> {
    fn fresh(&mut self, value: &Value) -> Value {
        Value(value.0.clone(), value.1.iter().map(|_| self.ir.reg()).collect())
    }
    fn assign(&mut self, dst: &Value, src: &Value) -> R<()> {
        if dst.0 != src.0 {
            return Err("inconsistent native types".into());
        }
        for (&d, &s) in dst.1.iter().zip(&src.1) {
            self.ir.copy(d, s);
        }
        Ok(())
    }
    fn snapshot(&mut self, v: &Value) -> Value {
        let mut out = v.clone();
        for a in &mut out.1 {
            if matches!(a, Arg::Reg(_)) {
                let d = self.ir.reg();
                self.ir.copy(d, *a);
                *a = d;
            }
        }
        out
    }
    fn call(&mut self, lib: bool, name: &str, args: Vec<Value>) -> R<Value> {
        if !lib {
            self.called.insert(name.to_owned());
        }
        let functions = if lib { &self.lib } else { &self.user };
        let stmt = *functions.get(name).ok_or_else(|| format!("unknown native function {name}"))?;
        let Stmt::FuncDef {
            params,
            param_types,
            body,
            return_type: None,
            is_async: false,
            is_generator: false,
            ..
        } = stmt
        else {
            return Err(format!("unsupported function {name}"));
        };
        if params.len() != args.len() || param_types.iter().any(Option::is_some) {
            return Err(format!("invalid signature for {name}"));
        }
        let key = (lib, name.to_string());
        if self.active.contains(&key) {
            return Err(format!("recursive or too deep native call: {name}"));
        }
        limits::check(self.active.len() + 1, limits::CALLS, "call depth")?;
        self.active.push(key);
        let mut f = Frame { library: lib, end: self.ir.label(), ..Frame::default() };
        for (param, v) in params.iter().zip(args) {
            if f.find(param).is_some() {
                return Err("duplicate parameter".into());
            }
            f.locals.push((param.clone(), v, false));
        }
        let returns = self.block(&mut f, body)?;
        let v = f.result.unwrap_or_else(Value::unit);
        if !returns && v.0 != Unit {
            return Err(format!("{name} may fall through without a value"));
        }
        self.ir.effect(Op::Label(f.end), &[]);
        self.active.pop();
        Ok(v)
    }
    fn branch(&mut self, f: &mut Frame, e: &Expr, label: usize) -> R<()> {
        let start = self.ir.code.len();
        let v = self.value(f, e)?;
        if v.0 != Bool {
            return Err("expected a boolean condition".into());
        }
        self.ir.unless(v.word(), label, start);
        Ok(())
    }
    fn block(&mut self, f: &mut Frame, stmts: &[Stmt]) -> R<bool> {
        let base = f.locals.len();
        f.depth += 1;
        let mut returns = false;
        for (index, stmt) in stmts.iter().enumerate() {
            if f.entry && f.depth == 1 {
                self.position.set(index);
            }
            limits::charge(&mut self.budget, 1, "expansion")?;
            match stmt {
                Stmt::Import { .. } | Stmt::Export { .. } => {
                    return Err("native compilation excludes imports and exports".into());
                }
                Stmt::FuncDef { .. } if f.entry && f.depth == 1 => (),
                Stmt::Let {
                    pattern: Pattern::Identifier(name),
                    value,
                    type_annotation: None,
                    ..
                }
                | Stmt::Const { name, value, type_annotation: None } => {
                    if f.locals[base..].iter().any(|(n, _, _)| n == name)
                        || (!f.library && self.user.contains_key(name.as_str()))
                    {
                        return Err(format!("duplicate native binding {name}"));
                    }
                    let v = self.value(f, value)?;
                    let mutable = matches!(stmt, Stmt::Let { mutable: true, .. });
                    let slot = if mutable {
                        let d = self.fresh(&v);
                        self.assign(&d, &v)?;
                        d
                    } else {
                        v
                    };
                    f.locals.push((name.clone(), slot, mutable));
                }
                Stmt::Assign { target: Expr::IndexAccess { object, index }, value }
                    if self.batch =>
                {
                    self.store(f, object, index, value)?;
                }
                Stmt::Assign { target: Expr::Identifier(name), value } => {
                    let i = f.find(name).ok_or_else(|| format!("unknown native binding {name}"))?;
                    if f.locals[i].1 .0 == Vector {
                        self.append(f, i, value)?;
                        continue;
                    }
                    let v = self.value(f, value)?;
                    let (_, slot, mutable) = &mut f.locals[i];
                    if !*mutable {
                        return Err(format!("immutable binding {name}"));
                    }
                    self.assign(slot, &v)?;
                }
                Stmt::ExprStmt(e) => {
                    self.expr(f, e)?;
                }
                Stmt::Return(e) if !f.entry => {
                    let v = match e {
                        Some(Expr::Identifier(n))
                            if f.find(n).is_some_and(|i| f.locals[i].1 .0 == Vector) =>
                        {
                            f.locals[f.find(n).unwrap()].1.clone()
                        }
                        Some(e) => self.value(f, e)?,
                        None => Value::unit(),
                    };
                    let dst = f.result.get_or_insert_with(|| self.fresh(&v));
                    self.assign(dst, &v)?;
                    self.ir.effect(Op::Jump(f.end), &[]);
                    returns = true;
                }
                Stmt::If { condition, then_branch, else_branch } => {
                    if self.batch
                        && else_branch.is_none()
                        && self.conditional_update(f, condition, then_branch)?
                    {
                        continue;
                    }
                    let no = self.ir.label();
                    self.branch(f, condition, no)?;
                    let yes_returns = self.block(f, then_branch)?;
                    if let Some(other) = else_branch {
                        let done = self.ir.label();
                        if !yes_returns {
                            self.ir.effect(Op::Jump(done), &[]);
                        }
                        self.ir.effect(Op::Label(no), &[]);
                        let no_returns = self.block(f, other)?;
                        self.ir.effect(Op::Label(done), &[]);
                        returns |= yes_returns && no_returns;
                    } else {
                        self.ir.effect(Op::Label(no), &[]);
                    }
                }
                Stmt::While { condition, body } => {
                    let top = self.ir.label();
                    let end = self.ir.label();
                    self.ir.effect(Op::Label(top), &[]);
                    self.branch(f, condition, end)?;
                    f.loops.push((top, end));
                    self.block(f, body)?;
                    f.loops.pop();
                    self.ir.effect(Op::Jump(top), &[]);
                    self.ir.effect(Op::Label(end), &[]);
                }
                Stmt::Break | Stmt::Continue => {
                    let &(top, end) = f.loops.last().ok_or("loop control outside loop")?;
                    self.ir
                        .effect(Op::Jump(if matches!(stmt, Stmt::Break) { end } else { top }), &[]);
                }
                _ => return Err("unsupported native statement".into()),
            }
        }
        f.locals.truncate(base);
        f.depth -= 1;
        Ok(returns)
    }
    fn value(&mut self, f: &mut Frame, e: &Expr) -> R<Value> {
        let v = self.expr(f, e)?;
        if v.0 == Unit {
            return Err("expected a native value".into());
        }
        Ok(v)
    }
    fn expr(&mut self, f: &mut Frame, e: &Expr) -> R<Value> {
        limits::charge(&mut self.budget, 1, "expansion")?;
        match e {
            Expr::Int(n) => Ok(Value::int(Imm(*n))),
            Expr::Bool(b) => Ok(Value(Bool, vec![Imm(*b as i64)])),
            Expr::String(s) => Ok(Value(Text, vec![self.ir.literal(s), Imm(s.len() as i64)])),
            Expr::ArrayLiteral(items) if self.batch => self.array(f, items),
            Expr::IndexAccess { object, index } if self.batch => self.index(f, object, index),
            Expr::Identifier(n) => {
                let (_, v, mutable) =
                    &f.locals[f.find(n).ok_or_else(|| format!("unbound native name {n}"))?];
                if v.0 == Vector {
                    return Err("native vectors cannot be aliased".into());
                }
                Ok(if *mutable { self.snapshot(v) } else { v.clone() })
            }
            Expr::UnaryOp { op, operand } => {
                let a = self.value(f, operand)?;
                let inst = match (op.as_str(), &a.0) {
                    ("-", Int) => Op::Binary(Bin::Sub),
                    ("!", Bool) => Op::Compare(Cond::Eq),
                    _ => return Err("invalid unary op".into()),
                };
                Ok(Value(a.0.clone(), vec![self.ir.emit(inst, &[Imm(0), a.word()])]))
            }
            Expr::BinaryOp { op, left, right } => {
                let a = self.value(f, left)?;
                if self.batch && matches!(op.as_str(), "&&" | "||") && a.0 == Bool {
                    let result = self.ir.reg();
                    let end = self.ir.label();
                    self.ir.copy(result, a.word());
                    self.ir.effect(
                        Op::Branch(if op == "&&" { Cond::Eq } else { Cond::Ne }, end),
                        &[result, Imm(0)],
                    );
                    let b = self.value(f, right)?;
                    if b.0 != Bool {
                        return Err("expected boolean operand".into());
                    }
                    self.ir.copy(result, b.word());
                    self.ir.effect(Op::Label(end), &[]);
                    return Ok(Value(Bool, vec![result]));
                }
                let b = self.value(f, right)?;
                if a.0 != b.0 {
                    return Err("mixed types in native operation".into());
                }
                let args = [a.word(), b.word()];
                if a.0 == Text && matches!(op.as_str(), "==" | "!=") {
                    let eq = self.ir.emit(Op::EqualBytes, &[a.1[0], a.1[1], b.1[0], b.1[1]]);
                    let result = if op == "==" {
                        eq
                    } else {
                        self.ir.emit(Op::Compare(Cond::Eq), &[eq, Imm(0)])
                    };
                    return Ok(Value(Bool, vec![result]));
                }
                if self.batch && a.0 == Int && matches!(op.as_str(), "/" | "%") {
                    let kind = if op == "/" { Bin::SignedDiv } else { Bin::SignedRem };
                    return Ok(Value::int(self.ir.emit(Op::Binary(kind), &args)));
                }
                if a.0 == Int && matches!(op.as_str(), "+" | "-" | "*") {
                    let kind = match op.as_str() {
                        "+" if f.library => Bin::WrapAdd,
                        "-" if f.library => Bin::WrapSub,
                        "+" => Bin::Add,
                        "-" => Bin::Sub,
                        _ => Bin::Mul,
                    };
                    return Ok(Value::int(self.ir.emit(Op::Binary(kind), &args)));
                }
                let c = match (op.as_str(), a.0) {
                    ("==", Int | Bool) => Cond::Eq,
                    ("!=", Int | Bool) => Cond::Ne,
                    ("<", Int) => Cond::Lt,
                    ("<=", Int) => Cond::Le,
                    (">", Int) => Cond::Gt,
                    (">=", Int) => Cond::Ge,
                    _ => return Err("unsupported native operation".into()),
                };
                Ok(Value(Bool, vec![self.ir.emit(Op::Compare(c), &args)]))
            }
            Expr::Call { function, args } => {
                let Expr::Identifier(name) = function.as_ref() else {
                    return Err("expected named function".into());
                };
                if let Some(i) = f.find(name) {
                    if let Value(Selected(names), _) = f.locals[i].1.clone() {
                        let index = f.locals[i].1.word();
                        let values =
                            args.iter().map(|e| self.value(f, e)).collect::<R<Vec<_>>>()?;
                        return self.dispatch(&names, index, values);
                    }
                    return Err(format!("{name} is not callable"));
                }
                let values = args.iter().map(|e| self.value(f, e)).collect::<R<Vec<_>>>()?;
                if (if f.library { &self.lib } else { &self.user }).contains_key(name.as_str()) {
                    return self.call(f.library, name, values);
                }
                self.builtin(f, name, args, values)
            }
            _ => Err("unsupported native expression".into()),
        }
    }
    fn builtin(&mut self, f: &Frame, name: &str, args: &[Expr], v: Vec<Value>) -> R<Value> {
        // Check at the source call site, even in a branch that folds away.
        match name {
            "read_stdin" => self.ir.policy.require(super::Effect::Read)?,
            "print" => self.ir.policy.require(super::Effect::Write)?,
            _ => {}
        }
        let types: Vec<_> = v.iter().map(|a| a.0.clone()).collect();
        let words: Vec<_> = v.iter().flat_map(|a| a.1.iter().copied()).collect();
        match (name, types.as_slice()) {
            ("print", [Text]) => return self.call(true, "print_text", v),
            ("args", []) if self.batch => {
                return Ok(Value(Arguments, vec![self.ir.emit(Op::ArgCount, &[])]))
            }
            ("utf8_encode", [Text]) if self.batch => return Ok(Value(Bytes, words)),
            ("len", [Arguments]) => return Ok(Value::int(words[0])),
            ("len", [Bytes]) => return Ok(Value::int(words[1])),
            ("parse_int", [Text]) if self.batch => return self.call(true, "decimal", v),
            ("contains", [Integers(ns), Int]) => return Ok(self.contains(ns, words[1])),
            ("print", [Int]) if self.batch => return self.call(true, "print_line", v),
            ("print", [Int]) => return self.call(true, "print_int", v),
            ("print", [Bool]) => return self.call(true, "print_bool", v),
            ("len", [Text]) => return self.call(true, "scalar_count", v),
            ("read_stdin", [Int])
                if f.entry && f.depth == 1 && matches!(args[0], Expr::Int(1..=65536)) =>
            {
                let Expr::Int(n) = args[0] else { unreachable!() };
                return self.call(true, "input_text", vec![v[0].clone(), Value::int(Imm(n + 1))]);
            }
            _ if !f.library => return Err(format!("unsupported native call: {name}({types:?})")),
            _ => (),
        }
        // Only bundled Kujo source can reach these machine operations.
        let op = match (name, types.as_slice()) {
            ("syscall", _)
                if (1..=7).contains(&words.len())
                    && types.iter().all(|t| *t == Int)
                    && matches!(words[0], Imm(_)) =>
            {
                Op::Syscall
            }
            ("terminate", [Int]) => {
                self.ir.effect(Op::Exit, &words);
                return Ok(Value::unit());
            }
            ("buffer", [Int]) => {
                let Imm(n @ 1..=65537) = words[0] else {
                    return Err("invalid native buffer".into());
                };
                limits::check(self.ir.stack + n as usize, limits::BUFFERS, "stack buffer")?;
                return Ok(Value::int(self.ir.buffer(n as usize)));
            }
            ("store8", [Int, Int]) => {
                self.ir.effect(Op::Store(1), &words);
                return Ok(Value::unit());
            }
            ("load8", [Int]) => Op::Load(1),
            ("load32", [Int]) => Op::Load(4),
            ("bits_and", [Int, Int]) => Op::Binary(Bin::And),
            ("bits_or", [Int, Int]) => Op::Binary(Bin::Or),
            ("shift_left", [Int, Int]) if matches!(words[1], Imm(0..=63)) => Op::Binary(Bin::Shl),
            ("shift_right", [Int, Int]) if matches!(words[1], Imm(0..=63)) => Op::Binary(Bin::Shr),
            ("unsigned_divide", [Int, Int]) if matches!(words[1], Imm(1..)) => Op::Binary(Bin::Div),
            ("unsigned_remainder", [Int, Int]) if matches!(words[1], Imm(1..)) => {
                Op::Binary(Bin::Rem)
            }
            ("checked_subtract", [Int, Int]) => Op::Binary(Bin::Sub),
            ("unsigned_negate", [Int]) => {
                return Ok(Value::int(self.ir.emit(Op::Binary(Bin::WrapSub), &[Imm(0), words[0]])))
            }
            ("slice", [Int, Int]) => return Ok(Value(Text, words)),
            ("pointer", [Text]) => return Ok(Value::int(words[0])),
            ("byte_count", [Text]) => return Ok(Value::int(words[1])),
            _ => return Err(format!("invalid native intrinsic {name}")),
        };
        Ok(Value::int(self.ir.emit(op, &words)))
    }
}
