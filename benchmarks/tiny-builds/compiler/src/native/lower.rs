//! Lower reachable, nonrecursive functions into typed register IR. Each
//! invocation has its own lexical scope, loop stack and return join.
use super::ir::{Arg, Bin, Cond, Inst, Op, Program};
use crate::{
    ast::{Expr, Pattern, Stmt},
    lexer, parser,
};
use std::collections::BTreeMap;
use Arg::Imm;

type R<T> = Result<T, String>;
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ty {
    Int,
    Bool,
    Text,
    Unit,
    Input,
    Bytes,
    Reader,
    Request,
    Response,
    // A server carries its port followed by method/path text pairs.
    // Handler names are compile-time metadata and never enter the ELF.
    Server(Vec<String>),
    Route(String),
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
type Signature = (bool, String, Vec<Ty>);
#[derive(Default)]
struct Profile {
    uses: usize,
    instructions: usize,
    needs_entry_frame: bool,
}
struct Backend<'a> {
    profiles: BTreeMap<Signature, Profile>,
    shared: BTreeMap<Signature, (usize, Ty)>,
    bodies: Vec<Inst>,
    outline: bool,
    user: Functions<'a>,
    lib: Functions<'a>,
    ir: Program,
    active: Vec<(bool, String)>,
    allow_fs_read: bool,
    allow_fs_write: bool,
    allow_process_exec: bool,
    batch1_layout: bool,
    budget: usize,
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
pub(super) fn translate(
    program: &[Stmt],
    allow_fs_read: bool,
    allow_fs_write: bool,
    allow_process_exec: bool,
    batch1_layout: bool,
) -> R<Program> {
    let source = concat!(
        include_str!("io.kujo"),
        "\n",
        include_str!("http.kujo"),
        "\n",
        include_str!("stream.kujo")
    );
    let tokens = lexer::tokenize_with_file(source, Some("native library"))
        .map_err(|_| "invalid native library")?;
    let lib = parser::Parser::new(tokens).parse_with_diagnostics();
    if !lib.diagnostics.is_empty() {
        return Err("invalid native library".into());
    }
    let mut b = Backend {
        profiles: BTreeMap::new(),
        shared: BTreeMap::new(),
        bodies: vec![],
        outline: false,
        user: functions(program)?,
        lib: functions(&lib.stmts)?,
        ir: Program::default(),
        active: vec![],
        allow_fs_read,
        allow_fs_write,
        allow_process_exec,
        // Profiling visits every inlined call before helper sharing.
        batch1_layout,
        budget: 150_000,
    };
    let mut f = Frame { entry: true, ..Frame::default() };
    b.block(&mut f, program)?;
    b.ir.effect(Op::Exit, &[Imm(0)]);
    // Keep normal small programs inlined. For large programs, try a
    // second lowering that shares repeated scalar-returning helpers.
    // Retain the original IR if an operation needs compile-time arguments.
    let outline_threshold = if batch1_layout { 8000 } else { 600 };
    if b.ir.code.len() > outline_threshold {
        let original = std::mem::take(&mut b.ir);
        b.outline = true;
        b.budget = 75_000;
        if b.block(&mut Frame { entry: true, ..Frame::default() }, program).is_ok() {
            b.ir.effect(Op::Exit, &[Imm(0)]);
            b.ir.code.append(&mut b.bodies);
        } else {
            b.ir = original;
        }
    }
    b.ir.simplify();
    b.ir.compact();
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
        let sig = (lib, name.to_owned(), args.iter().map(|v| v.0.clone()).collect());
        if !self.outline {
            let start = self.ir.code.len();
            let stack = self.ir.stack;
            let result = self.inline(lib, name, args)?;
            let profile = self.profiles.entry(sig).or_default();
            profile.uses += 1;
            profile.instructions += self.ir.code.len() - start;
            profile.needs_entry_frame |= stack != self.ir.stack
                || !matches!(result.0, Int | Bool | Unit)
                || self.ir.code[start..].iter().any(|i| i.op == Op::InitialStack);
            return Ok(result);
        }
        let eligible = self
            .profiles
            .get(&sig)
            .is_some_and(|p| !p.needs_entry_frame && p.uses >= 2 && p.instructions >= p.uses * 12);
        let words: Vec<_> = args.iter().flat_map(|v| v.1.iter().copied()).collect();
        if !eligible || words.len() > 12 {
            return self.inline(lib, name, args);
        }
        let (label, ty) = if let Some(found) = self.shared.get(&sig) {
            found.clone()
        } else {
            let start = self.ir.code.len();
            let label = self.ir.label();
            self.ir.effect(Op::Label(label), &[]);
            self.ir.effect(Op::Enter, &[]);
            let mut params = args;
            for (index, arg) in params.iter_mut().flat_map(|v| &mut v.1).enumerate() {
                *arg = self.ir.emit(Op::Param(index), &[]);
            }
            let value = self.inline(lib, name, params)?;
            self.ir.effect(Op::Return(words.len()), &value.1);
            self.bodies.extend(self.ir.code.drain(start..));
            self.shared.insert(sig, (label, value.0.clone()));
            (label, value.0)
        };
        if ty == Unit {
            self.ir.effect(Op::Call(label), &words);
            Ok(Value::unit())
        } else {
            Ok(Value(ty, vec![self.ir.emit(Op::Call(label), &words)]))
        }
    }
    fn inline(&mut self, lib: bool, name: &str, args: Vec<Value>) -> R<Value> {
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
        if self.active.len() >= 32 || self.active.contains(&key) {
            return Err(format!("recursive or too deep native call: {name}"));
        }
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
        for stmt in stmts {
            self.budget = self.budget.checked_sub(1).ok_or("native expansion limit exceeded")?;
            match stmt {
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
                    let slot = if mutable && !matches!(v.0, Server(_)) {
                        let d = self.fresh(&v);
                        self.assign(&d, &v)?;
                        d
                    } else {
                        v
                    };
                    f.locals.push((name.clone(), slot, mutable));
                }
                Stmt::Assign { target: Expr::Identifier(name), value } => {
                    let i = f.find(name).ok_or_else(|| format!("unknown native binding {name}"))?;
                    let v = self.value(f, value)?;
                    let (_, slot, mutable) = &mut f.locals[i];
                    if !*mutable {
                        return Err(format!("immutable binding {name}"));
                    }
                    if matches!((&slot.0, &v.0), (Server(_), Server(_))) {
                        if f.depth != 1 {
                            return Err(
                                "server routes must be configured outside branches and loops"
                                    .into(),
                            );
                        }
                        *slot = v;
                    } else {
                        self.assign(slot, &v)?;
                    }
                }
                Stmt::ExprStmt(e) => {
                    self.expr(f, e)?;
                }
                Stmt::Return(e) if !f.entry => {
                    let v = match e {
                        Some(e) => self.value(f, e)?,
                        None => Value::unit(),
                    };
                    let dst = f.result.get_or_insert_with(|| self.fresh(&v));
                    self.assign(dst, &v)?;
                    self.ir.effect(Op::Jump(f.end), &[]);
                    returns = true;
                }
                Stmt::If { condition, then_branch, else_branch } => {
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
                Stmt::For { var, iterable, body } if f.library => {
                    let Value(Server(names), words) = self.value(f, iterable)? else {
                        return Err("expected server routes".into());
                    };
                    let done = self.ir.label();
                    for (name, fields) in names.into_iter().zip(words[1..].chunks_exact(4)) {
                        let next = self.ir.label();
                        f.locals.push((var.clone(), Value(Route(name), fields.to_vec()), false));
                        f.loops.push((next, done));
                        self.block(f, body)?;
                        f.loops.pop();
                        f.locals.pop();
                        self.ir.effect(Op::Label(next), &[]);
                    }
                    self.ir.effect(Op::Label(done), &[]);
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
        self.budget = self.budget.checked_sub(1).ok_or("native expansion limit exceeded")?;
        match e {
            Expr::Int(n) => Ok(Value::int(Imm(*n))),
            Expr::Bool(b) => Ok(Value(Bool, vec![Imm(*b as i64)])),
            Expr::String(s) => Ok(Value(Text, vec![self.ir.literal(s), Imm(s.len() as i64)])),
            Expr::Identifier(n) => {
                let (_, v, mutable) =
                    &f.locals[f.find(n).ok_or_else(|| format!("unbound native name {n}"))?];
                Ok(if *mutable && !matches!(v.0, Server(_)) { self.snapshot(v) } else { v.clone() })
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
            Expr::IndexAccess { object, index } => {
                let v = self.value(f, object)?;
                let Expr::String(k) = index.as_ref() else {
                    return Err("expected request field".into());
                };
                match (&v.0, k.as_str()) {
                    (Request, "method") => Ok(Value(Text, v.1[..2].to_vec())),
                    (Request, "path") => Ok(Value(Text, v.1[2..].to_vec())),
                    _ => Err("unsupported native field".into()),
                }
            }
            Expr::MethodCall { object, method, args } => {
                let Value(Server(mut handlers), mut fields) = self.value(f, object)? else {
                    return Err("expected a server".into());
                };
                match (method.as_str(), args.as_slice()) {
                    ("listen", []) => {
                        self.call(true, "serve", vec![Value(Server(handlers), fields)])
                    }
                    ("route", [verb, path, Expr::Identifier(name)]) => {
                        if handlers.len() >= 8
                            || f.find(name).is_some()
                            || !self.user.contains_key(name.as_str())
                        {
                            return Err("expected named callback and at most eight routes".into());
                        }
                        for e in [verb, path] {
                            let Value(Text, pair) = self.value(f, e)? else {
                                return Err("expected route text".into());
                            };
                            fields.extend(pair);
                        }
                        handlers.push(name.clone());
                        Ok(Value(Server(handlers), fields))
                    }
                    _ => Err("unsupported native method".into()),
                }
            }
            Expr::Call { function, args } => {
                let Expr::Identifier(name) = function.as_ref() else {
                    return Err("expected named function".into());
                };
                if f.find(name).is_some() {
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
        let types: Vec<_> = v.iter().map(|a| a.0.clone()).collect();
        let words: Vec<_> = v.iter().flat_map(|a| a.1.iter().copied()).collect();
        match (name, types.as_slice()) {
            ("native_hex", _) if !args.is_empty() => {
                let mut s = String::new();
                for arg in args {
                    let Expr::String(part) = arg else {
                        return Err("native_hex requires literals".into());
                    };
                    s.push_str(part);
                }
                if s.len() % 2 != 0 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
                    return Err("expected pairs of hexadecimal digits".into());
                }
                let data: Vec<u8> = (0..s.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
                    .collect();
                return Ok(Value(Text, vec![self.ir.bytes_literal(&data), Imm(data.len() as i64)]));
            }
            // The eight vector slots are separate from compiler-owned scratch
            // registers. Only bounds-checked loads/stores cross into memory.
            ("native_vec_load", [Int, Text, Int]) | ("native_vec_store", [Int, Bytes, Int]) => {
                let Imm(slot @ 0..=7) = words[0] else {
                    return Err("vector slot must be a literal from 0 to 7".into());
                };
                let mut args = v[1..].to_vec();
                let (op, helper) = if name == "native_vec_load" {
                    args.push(Value::int(Imm(16)));
                    (Op::VectorLoad(slot as u8), "checked_address")
                } else {
                    (Op::VectorStore(slot as u8), "checked_vector_output")
                };
                let address = self.inline(true, helper, args)?;
                self.ir.effect(op, &address.1);
                return Ok(Value::unit());
            }
            (op, [Int, Int]) if op.starts_with("native_vec_") => {
                let [Imm(dst @ 0..=7), Imm(src @ 0..=7)] = words[..] else {
                    return Err("vector slots must be literals from 0 to 7".into());
                };
                let opcode = match op {
                    "native_vec_copy" => 0x6f,
                    "native_vec_shuffle8" => 0x00,
                    "native_vec_and" => 0xdb,
                    "native_vec_or" => 0xeb,
                    "native_vec_mulhi_u16" => 0xe4,
                    "native_vec_mullo16" => 0xd5,
                    "native_vec_sub_sat_u8" => 0xd8,
                    "native_vec_gt_i8" => 0x64,
                    "native_vec_sub8" => 0xf8,
                    "native_vec_add8" => 0xfc,
                    _ => return Err("unknown native vector operation".into()),
                };
                self.ir.effect(Op::VectorBinary(opcode, dst as u8, src as u8), &[]);
                return Ok(Value::unit());
            }
            ("native_swap32", [Int]) => return Ok(Value::int(self.ir.emit(Op::Swap32, &words))),
            ("native_set32", [Bytes, Int, Int]) => return self.call(true, name, v),
            // Within a loop, the call frame for one checked word access
            // costs more than the access itself. Retain all bounds checks.
            ("native_get_word", [Bytes, Int]) | ("native_put_word", [Bytes, Int, Int])
                if !self.batch1_layout && self.outline && !f.loops.is_empty() =>
            {
                return self.inline(true, name, v)
            }
            ("native_u32le", [Text, Int]) => return self.call(true, name, v),
            ("native_shr", [Int, Int]) if matches!(words[1], Imm(0..=63)) => {
                return Ok(Value::int(self.ir.emit(Op::Binary(Bin::Shr), &words)))
            }
            ("print", [Text]) => return self.call(true, "print_text", v),
            ("print", [Int]) => return self.call(true, "print_int", v),
            ("print", [Bool]) => return self.call(true, "print_bool", v),
            ("len", [Text]) => return self.call(true, "scalar_count", v),
            ("read_stdin", [Int])
                if f.entry && f.depth == 1 && matches!(args[0], Expr::Int(1..=65536)) =>
            {
                return self.call(true, "input_text", v)
            }
            ("http_listen", [Text, Int]) if matches!(&args[0],Expr::String(host) if host=="127.0.0.1") =>
            {
                if matches!(words[2],Imm(port) if !(1..=65535).contains(&port)) {
                    return Err("invalid native port".into());
                }
                return Ok(Value(Server(vec![]), vec![words[2]]));
            }
            ("http_response", [Int, Text]) if matches!(words[0], Imm(200 | 404)) => {
                return Ok(Value(Response, words))
            }
            ("native_spawn", [Text]) | ("native_wait", [Int]) if !self.allow_process_exec => {
                return Err("native child processes require --allow-process-exec".into())
            }
            ("native_spawn", [Text]) | ("native_wait", [Int]) | ("native_pause", []) => {
                return self.call(true, name, v)
            }
            ("native_filter", [Text, Text, Text, Bytes]) if !self.allow_process_exec => {
                return Err("native process filters require --allow-process-exec".into())
            }
            ("native_filter", [Text, Text, Text, Bytes]) => return self.call(true, name, v),
            ("native_redirect", [Text]) if !self.allow_fs_write => {
                return Err("native output requires --allow-fs-write".into())
            }
            ("native_redirect", [Text]) => return self.call(true, name, v),
            ("native_input", [Int, Int])
            | ("native_open", [Int])
            | ("native_open_path", [Text])
            | ("native_lstat", [Text, Bytes])
            | ("native_stat", [Text, Bytes])
            | ("native_fstat", [Input, Bytes])
            | ("native_link", [Text])
            | ("native_follow_dir", [Text])
            | ("native_access", [Text, Int])
            | ("native_alive", [Int])
            | ("native_dir", [Text])
            | ("native_notifications", [])
            | ("native_watch", [Input, Text])
            | ("native_unwatch", [Input, Int])
            | ("native_wait_event", [Input, Int])
            | ("native_tell", [Input])
            | ("native_seek", [Input, Int])
            | ("native_kind", [Text])
            | ("native_fd_limit", [])
            | ("native_ancestor", [Input, Text])
                if !self.allow_fs_read =>
            {
                return Err("native file input requires --allow-fs-read".into())
            }
            ("native_input", [Int, Int])
            | ("native_open", [Int])
            | ("native_open_path", [Text])
            | ("native_lstat", [Text, Bytes])
            | ("native_stat", [Text, Bytes])
            | ("native_fstat", [Input, Bytes])
            | ("native_link", [Text])
            | ("native_follow_dir", [Text])
            | ("native_access", [Text, Int])
            | ("native_alive", [Int])
            | ("native_dir", [Text])
            | ("native_notifications", [])
            | ("native_watch", [Input, Text])
            | ("native_unwatch", [Input, Int])
            | ("native_wait_event", [Input, Int])
            | ("native_tell", [Input])
            | ("native_seek", [Input, Int])
            | ("native_kind", [Text])
            | ("native_fd_limit", [])
            | ("native_ancestor", [Input, Text])
            | ("native_output_closed", [])
            | ("native_pause_ms", [Int])
            | ("native_ctype", [])
            | ("native_posix_mode", [])
            | ("native_old_options", [])
            | ("native_style", [Text])
            | ("native_tail", [Reader])
            | ("native_rewind", [Input, Int])
            | ("native_close", [Input])
            | ("native_collect", [Input])
            | ("native_reader", [Input])
            | ("native_next", [Reader, Text])
            | ("native_next_block", [Reader, Text, Bool])
            | ("native_copy_size", [Input])
            | ("native_transfer", [Input])
            | ("native_prefer_mapping", [])
            | ("native_wide_bytes", [])
            | ("native_find_byte", [Text, Int, Int])
            | ("native_scan_until", [Text, Int, Text, Int, Bool])
            | ("native_map", [Input])
            | ("native_tally", [Text, Int])
            | ("native_search_until", [Text, Int, Text, Int])
            | ("native_search", [Text, Int, Text])
            | ("native_entries", [Input])
            | ("native_same_output", [Input])
            | ("native_try_write", [Text])
            | ("native_repeat_pipe", [Text])
            | ("native_numeric_locale", [])
            | ("native_get_word", [Bytes, Int])
            | ("native_put_word", [Bytes, Int, Int])
            | ("native_error", [Input])
            | ("native_length", [Input])
            | ("native_warn", [Text])
            | ("native_alloc", [Int])
            | ("native_bytes", [Int])
            | ("native_copy_into", [Bytes, Int, Text])
            | ("native_set", [Bytes, Int, Int])
            | ("native_view", [Bytes, Int])
            | ("native_utf8", [])
            | ("native_arg", [Int])
            | ("native_argc", [])
            | ("native_read", [Input])
            | ("native_append", [Input, Text])
            | ("native_write", [Text, Int])
            | ("native_is_directory", [Input])
            | ("native_io_error", [Int])
            | ("native_width", [Input])
            | ("native_byte", [Text, Int])
            | ("native_span", [Text, Int, Int])
            | ("native_find", [Text, Int, Text])
            | ("native_number", [Int, Int])
            | ("native_gt32", [Text, Int, Int])
            | ("native_mask32", [Text, Int, Int])
            | ("native_mask", [Text, Int, Int])
            | ("native_gt", [Text, Int, Int]) => return self.call(true, name, v),
            ("native_size", [Text]) => return Ok(Value::int(words[1])),
            ("native_exit", [Int]) => {
                self.ir.effect(Op::Exit, &words);
                return Ok(Value::unit());
            }
            ("native_half", [Int]) => {
                return Ok(Value::int(self.ir.emit(Op::Binary(Bin::Shr), &[words[0], Imm(1)])))
            }
            ("native_popcount", [Int]) => {
                return Ok(Value::int(self.ir.emit(Op::Popcount, &words)))
            }
            ("native_and", [Int, Int]) => {
                return Ok(Value::int(self.ir.emit(Op::Binary(Bin::And), &words)))
            }
            ("native_or", [Int, Int]) => {
                return Ok(Value::int(self.ir.emit(Op::Binary(Bin::Or), &words)))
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
                let Imm(n @ 1..=262144) = words[0] else {
                    return Err("invalid native buffer".into());
                };
                if self.ir.stack + n as usize > 524288 {
                    return Err("native stack buffer limit exceeded".into());
                }
                return Ok(Value::int(self.ir.buffer(n as usize)));
            }
            ("store8" | "store32" | "store64", [Int, Int]) => {
                let width = match name {
                    "store8" => 1,
                    "store32" => 4,
                    _ => 8,
                };
                self.ir.effect(Op::Store(width), &words);
                return Ok(Value::unit());
            }
            ("load8", [Int]) => Op::Load(1),
            ("make_reader", [Int, Int, Int, Int]) => return Ok(Value(Reader, words)),
            ("reader_fd", [Reader]) => return Ok(Value::int(words[0])),
            ("reader_state", [Reader]) => return Ok(Value::int(words[1])),
            ("reader_buffer", [Reader]) => return Ok(Value::int(words[2])),
            ("reader_pending", [Reader]) => return Ok(Value::int(words[3])),
            ("byte_buffer", [Int, Int]) => return Ok(Value(Bytes, words)),
            ("byte_address", [Bytes]) => return Ok(Value::int(words[0])),
            ("byte_capacity", [Bytes]) => return Ok(Value::int(words[1])),
            ("initial_stack", []) => Op::InitialStack,
            ("mask32", [Int, Int]) => Op::Mask32,
            ("greater32", [Int, Int]) => Op::Greater32,
            ("wide_bytes", []) => Op::WideBytes,
            ("skip_either32", [Int, Int, Int, Int, Bool]) => Op::SkipEither32,
            ("cpuid_b", [Int]) => Op::CpuIdB,
            ("tally128", [Int, Int, Int]) => Op::Tally128,
            ("mask64", [Int, Int]) => Op::Mask64,
            ("skip_either32", [Int, Int, Int, Int]) => Op::SkipEither32,
            ("skip32", [Int, Int, Int]) => Op::Skip32,
            ("mask16", [Int, Int]) => Op::Mask16,
            ("greater16", [Int, Int]) => Op::Greater16,
            ("first_bit", [Int]) => Op::FirstBit,
            ("make_input", [Int, Int]) => return Ok(Value(Input, words)),
            ("input_fd", [Input]) => return Ok(Value::int(words[0])),
            ("input_error", [Input]) => return Ok(Value::int(words[1])),
            ("copy_bytes", [Int, Int, Int]) => {
                self.ir.effect(Op::CopyBytes, &words);
                return Ok(Value::unit());
            }
            ("clear_bytes", [Int, Int]) => {
                self.ir.effect(Op::ClearBytes, &words);
                return Ok(Value::unit());
            }
            ("load64", [Int]) => Op::Load(8),
            ("load32", [Int]) => Op::Load(4),
            ("bits_and", [Int, Int]) => Op::Binary(Bin::And),
            ("bits_or", [Int, Int]) => Op::Binary(Bin::Or),
            ("shift_left", [Int, Int]) if matches!(words[1], Imm(0..=63)) => Op::Binary(Bin::Shl),
            ("shift_right", [Int, Int]) if matches!(words[1], Imm(0..=63)) => Op::Binary(Bin::Shr),
            ("unsigned_divide", [Int, Int]) if matches!(words[1], Imm(1..)) => Op::Binary(Bin::Div),
            ("unsigned_remainder", [Int, Int]) if matches!(words[1], Imm(1..)) => {
                Op::Binary(Bin::Rem)
            }
            ("unsigned_negate", [Int]) => {
                return Ok(Value::int(self.ir.emit(Op::Binary(Bin::WrapSub), &[Imm(0), words[0]])))
            }
            ("slice", [Int, Int]) => return Ok(Value(Text, words)),
            ("pointer", [Text]) | ("port_of", [Server(_)]) | ("status", [Response]) => {
                return Ok(Value::int(words[0]))
            }
            ("byte_count", [Text]) => return Ok(Value::int(words[1])),
            ("make_request", [Text, Text]) => return Ok(Value(Request, words)),
            ("route_method", [Route(_)]) => return Ok(Value(Text, words[..2].to_vec())),
            ("route_path", [Route(_)]) => return Ok(Value(Text, words[2..].to_vec())),
            ("body", [Response]) => return Ok(Value(Text, words[1..].to_vec())),
            ("invoke", [Route(callback), Request]) => {
                let value = self.call(false, callback, vec![v[1].clone()])?;
                if value.0 != Response {
                    return Err("native handler must return a response".into());
                }
                return Ok(value);
            }
            _ => return Err(format!("invalid native intrinsic {name}")),
        };
        Ok(Value::int(self.ir.emit(op, &words)))
    }
}
