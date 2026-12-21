//! Experimental whole-program lowering of closed, synchronous Kujo programs.
//! The emitted module owns every control-flow edge. No source identifiers or
//! literal text are interpolated into LLVM names, opcodes or assembler.
use kujo::ast::{ArrayElement, Expr, Pattern, Stmt};
use std::collections::HashMap;
type R<T> = Result<T, String>;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ty {
    Int,
    Bool,
    Text,
    Vector,
    Rows,
    Clock,
    Duration,
    Unit,
}
impl Ty {
    fn owned(self) -> bool {
        matches!(self, Self::Text | Self::Vector | Self::Rows)
    }
}
use Ty::*;
#[derive(Clone)]
struct Val(Ty, String);
#[derive(Clone)]
struct Slot {
    name: String,
    kind: Ty,
    ptr: String,
    mutable: bool,
}
#[derive(Default)]
struct Frame {
    slots: Vec<Slot>,
    entry: String,
    code: String,
    result: Option<Ty>,
    seq: usize,
}
impl Frame {
    fn id(&mut self) -> String {
        self.seq += 1;
        format!("v{}", self.seq)
    }
    fn line(&mut self, x: String) {
        self.code += &x;
        self.code.push('\n');
    }
    fn emit(&mut self, x: String) -> String {
        let id = format!("%{}", self.id());
        self.line(format!("{id} = {x}"));
        id
    }
    fn call(&mut self, name: &str, args: &[&str]) -> String {
        let list = args.iter().map(|v| format!("i64 {v}")).collect::<Vec<_>>().join(", ");
        self.emit(format!("call i64 @{name}({list})"))
    }
    fn lookup(&self, name: &str) -> R<Slot> {
        self.slots
            .iter()
            .rev()
            .find(|s| s.name == name)
            .cloned()
            .ok_or_else(|| format!("unbound or captured identifier {name}"))
    }
    fn load(&mut self, s: &Slot) -> String {
        self.emit(format!("load i64, ptr {}", s.ptr))
    }
    fn store(&mut self, s: &Slot, x: &str) {
        self.line(format!("store i64 {x}, ptr {}", s.ptr));
    }
    fn bind(&mut self, name: &str, v: Val, mutable: bool) -> R<Slot> {
        if v.0 == Unit || self.lookup(name).is_ok() {
            return Err(format!("unsupported binding {name}"));
        }
        let ptr = format!("%{}", self.id());
        self.entry += &format!("{ptr} = alloca i64\n");
        let slot = Slot { name: name.into(), kind: v.0, ptr, mutable };
        self.store(&slot, &v.1);
        self.slots.push(slot.clone());
        Ok(slot)
    }
    fn release(&mut self, v: &Val) {
        if v.0.owned() {
            self.call("ka_drop", &[&v.1]);
        }
    }
    fn cleanup(&mut self, start: usize) {
        for i in start..self.slots.len() {
            let s = &self.slots[i];
            if s.kind.owned() {
                let x = self.emit(format!("load i64, ptr {}", s.ptr));
                self.call("ka_drop", &[&x]);
            }
        }
    }
    fn cond(&mut self, v: Val, yes: &str, no: &str) -> R<()> {
        if v.0 != Bool {
            return Err("expected Boolean".into());
        }
        let c = self.emit(format!("icmp ne i64 {}, 0", v.1));
        self.line(format!("br i1 {c}, label %{yes}, label %{no}"));
        Ok(())
    }
}
struct Module<'a> {
    defs: HashMap<String, &'a Stmt>,
    functions: HashMap<String, (Vec<Ty>, Option<Ty>, String)>,
    ir: String,
    level: u8,
}
impl Module<'_> {
    // Typed operands stay in LLVM SSA. Share the failure path with the
    // runtime instead of assuming overflow is impossible.
    fn arithmetic(&self, f: &mut Frame, code: &str, x: &str, y: &str) -> String {
        if self.level < 4 {
            return f.call("ka_arith", &[code, x, y]);
        }
        let op = match code {
            "0" => "sadd",
            "1" => "ssub",
            _ => "smul",
        };
        let pair =
            f.emit(format!("call {{i64, i1}} @llvm.{op}.with.overflow.i64(i64 {x}, i64 {y})"));
        let bit = f.emit(format!("extractvalue {{i64, i1}} {pair}, 1"));
        let (error, ok) = (f.id(), f.id());
        f.line(format!("br i1 {bit}, label %{error}, label %{ok}\n{error}:"));
        f.call("ka_overflow", &[]);
        f.line(format!("unreachable\n{ok}:"));
        f.emit(format!("extractvalue {{i64, i1}} {pair}, 0"))
    }
    fn invoke(&mut self, f: &mut Frame, name: &str, values: &[Val]) -> R<Val> {
        let types = values.iter().map(|v| v.0).collect::<Vec<_>>();
        if types.contains(&Unit) {
            return Err("void argument".into());
        }
        if !self.functions.contains_key(name) {
            let Some(Stmt::FuncDef { params, body, .. }) = self.defs.get(name).copied() else {
                return Err(format!("unsupported call {name}"));
            };
            if params.len() != values.len() || self.functions.len() > 128 {
                return Err("invalid arity or too many functions".into());
            }
            let symbol = format!("kf{}", self.functions.len());
            self.functions.insert(name.into(), (types.clone(), None, symbol.clone()));
            let mut callee = Frame::default();
            let mut sig = Vec::new();
            for (i, (p, &t)) in params.iter().zip(&types).enumerate() {
                let arg = format!("%a{i}");
                sig.push(format!("i64 {arg}"));
                callee.bind(p, Val(t, arg), false)?;
            }
            if !self.block(&mut callee, body)? {
                if callee.result.is_some() {
                    return Err("partial return".into());
                }
                callee.cleanup(0);
                callee.line("ret i64 0".into());
            }
            let result = callee.result.unwrap_or(Unit);
            self.functions.get_mut(name).unwrap().1 = Some(result);
            // Only force bounded leaf inlining. Expanding a chain of repeated
            // calls can otherwise grow the module exponentially.
            let inline = if self.level >= 6
                && callee.seq <= 256
                && !callee.code.contains("call i64 @kf")
                && self.defs.len() <= 32
            {
                "alwaysinline"
            } else {
                ""
            };
            self.ir += &format!(
                "define internal i64 @{symbol}({}) {inline} {{\n{}{} }}\n",
                sig.join(", "),
                callee.entry,
                callee.code
            );
        }
        let (signature, ret, symbol) = &self.functions[name];
        if *signature != types {
            return Err("polymorphic function".into());
        }
        let t = ret.ok_or("recursion unsupported")?;
        Ok(Val(t, f.call(symbol, &values.iter().map(|v| v.1.as_str()).collect::<Vec<_>>())))
    }
    fn expr(&mut self, f: &mut Frame, e: &Expr) -> R<Val> {
        match e {
            Expr::Int(n) => Ok(Val(Int, n.to_string())),
            Expr::Bool(b) => Ok(Val(Bool, (*b as u8).to_string())),
            Expr::String(s) => {
                let mut a = f.call("ka_new", &["0", &s.len().to_string()]);
                for b in s.bytes() {
                    a = f.call("ka_push", &[&a, &b.to_string()]);
                }
                Ok(Val(Text, a))
            }
            Expr::Identifier(n) => {
                let s = f.lookup(n)?;
                let x = f.load(&s);
                if s.kind.owned() {
                    f.call("ka_keep", &[&x]);
                }
                Ok(Val(s.kind, x))
            }
            Expr::ArrayLiteral(items) => {
                let mut values = Vec::new();
                for item in items {
                    let ArrayElement::Single(v) = item else {
                        return Err("spread unsupported".into());
                    };
                    values.push(self.expr(f, v)?);
                }
                let kind = values.first().map_or(Int, |v| v.0);
                if !matches!(kind, Int | Vector) || values.iter().any(|v| v.0 != kind) {
                    return Err("only homogeneous integer arrays".into());
                }
                let mut x = f.call(
                    "ka_new",
                    &[if kind == Int { "0" } else { "1" }, &values.len().to_string()],
                );
                for v in values {
                    x = f.call("ka_push", &[&x, &v.1]);
                }
                Ok(Val(if kind == Int { Vector } else { Rows }, x))
            }
            Expr::IndexAccess { object, index } => {
                // No supported expression can mutate a caller slot. Calls cannot
                // capture it, and called functions receive their own owned values.
                let borrowed = self.level >= 5 && matches!(object.as_ref(), Expr::Identifier(_));
                let a = match object.as_ref() {
                    Expr::Identifier(name) if borrowed => {
                        let slot = f.lookup(name)?;
                        Val(slot.kind, f.load(&slot))
                    }
                    _ => self.expr(f, object)?,
                };
                let i = self.expr(f, index)?;
                if !matches!(a.0, Vector | Rows) || i.0 != Int {
                    return Err("unsupported index".into());
                }
                let getter =
                    if self.level >= 7 && a.0 == Vector { "ka_scalar_get" } else { "ka_get" };
                let x = f.call(getter, &[&a.1, &i.1]);
                if !borrowed {
                    f.release(&a);
                }
                Ok(Val(if a.0 == Vector { Int } else { Vector }, x))
            }
            Expr::UnaryOp { op, operand } if op == "-" => {
                let v = self.expr(f, operand)?;
                if v.0 != Int {
                    return Err("expected integer".into());
                }
                Ok(Val(Int, self.arithmetic(f, "1", "0", &v.1)))
            }
            Expr::BinaryOp { left, op, right } => {
                let a = self.expr(f, left)?;
                let b = self.expr(f, right)?;
                match (a.0, op.as_str(), b.0) {
                    (Text, "+", Text) => Ok(Val(Text, f.call("ka_concat", &[&a.1, &b.1]))),
                    (Clock, "-", Clock) => {
                        Ok(Val(Duration, f.call("ka_arith", &["1", &a.1, &b.1])))
                    }
                    (Int, "+" | "-" | "*", Int) => {
                        let code = match op.as_str() {
                            "+" => "0",
                            "-" => "1",
                            _ => "2",
                        };
                        Ok(Val(Int, self.arithmetic(f, code, &a.1, &b.1)))
                    }
                    (Int, _, Int) | (Bool, "==" | "!=", Bool) => {
                        let pred = match op.as_str() {
                            "<" => "slt",
                            "<=" => "sle",
                            ">" => "sgt",
                            ">=" => "sge",
                            "==" => "eq",
                            "!=" => "ne",
                            _ => return Err("unsupported comparison".into()),
                        };
                        let bit = f.emit(format!("icmp {pred} i64 {}, {}", a.1, b.1));
                        Ok(Val(Bool, f.emit(format!("zext i1 {bit} to i64"))))
                    }
                    _ => Err("unsupported binary types".into()),
                }
            }
            Expr::Call { function, args } => {
                let Expr::Identifier(n) = function.as_ref() else {
                    return Err("indirect call".into());
                };
                if f.lookup(n).is_ok() {
                    return Err("shadowed call".into());
                }
                let vs = args.iter().map(|e| self.expr(f, e)).collect::<R<Vec<_>>>()?;
                if self.defs.contains_key(n) {
                    return self.invoke(f, n, &vs);
                }
                match (n.as_str(), vs.as_slice()) {
                    ("time_ns", []) => Ok(Val(Clock, f.call("ka_time", &[]))),
                    ("str", [Val(Int | Duration, x)]) => Ok(Val(Text, f.call("ka_str", &[x]))),
                    ("push", [Val(Vector, x), Val(Int, y)]) => {
                        Ok(Val(Vector, f.call("ka_push", &[x, y])))
                    }
                    ("reverse", [Val(Vector, x)]) => Ok(Val(Vector, f.call("ka_reverse", &[x]))),
                    ("len", [a]) if matches!(a.0, Vector | Rows) => {
                        let x = f.call("ka_len", &[&a.1]);
                        f.release(a);
                        Ok(Val(Int, x))
                    }
                    ("print", [v]) => {
                        let code = match v.0 {
                            Int => "0",
                            Bool => "1",
                            Text => "2",
                            Vector => "3",
                            _ => return Err("unsupported print".into()),
                        };
                        let x = f.call("ka_print", &[&v.1, code]);
                        f.release(v);
                        Ok(Val(Unit, x))
                    }
                    _ => Err(format!("unsupported builtin or argument types: {n}")),
                }
            }
            _ => Err("unsupported expression".into()),
        }
    }
    fn try_transfer(&mut self, f: &mut Frame, s: &Slot, value: &Expr) -> R<bool> {
        let Expr::Call { function, args } = value else { return Ok(false) };
        let Expr::Identifier(name) = function.as_ref() else { return Ok(false) };
        if self.defs.contains_key(name) || f.lookup(name).is_ok() {
            return Ok(false);
        }
        if !matches!(args.first(),Some(Expr::Identifier(id)) if *id==s.name) {
            return Ok(false);
        }
        let old = f.load(s);
        let next = match (name.as_str(), args.as_slice()) {
            ("push", [_, arg]) => {
                let v = self.expr(f, arg)?;
                if v.0 != Int {
                    return Err("expected integer".into());
                }
                f.call("ka_push", &[&old, &v.1])
            }
            ("reverse", [_]) => f.call("ka_reverse", &[&old]),
            _ => return Ok(false),
        };
        f.store(s, &next);
        Ok(true)
    }
    fn block(&mut self, f: &mut Frame, body: &[Stmt]) -> R<bool> {
        let start = f.slots.len();
        let mut terminated = false;
        for stmt in body {
            if terminated {
                return Err("unreachable statement".into());
            }
            match stmt {
                Stmt::Let {
                    pattern: Pattern::Identifier(n),
                    mutable,
                    value,
                    type_annotation: None,
                } => {
                    let v = self.expr(f, value)?;
                    f.bind(n, v, *mutable)?;
                }
                Stmt::Assign { target, value } => {
                    let (name, idx) = match target {
                        Expr::Identifier(n) => (n, None),
                        Expr::IndexAccess { object, index } => {
                            let Expr::Identifier(n) = object.as_ref() else {
                                return Err("nested write".into());
                            };
                            (n, Some(index))
                        }
                        _ => return Err("unsupported assignment".into()),
                    };
                    let s = f.lookup(name)?;
                    if !s.mutable {
                        return Err("immutable binding".into());
                    }
                    // The old slot dies on successful assignment. Retain it through
                    // argument evaluation, then transfer its owner into the builtin.
                    // ka_push still detaches when a snapshot or alias is live.
                    if self.level >= 5
                        && idx.is_none()
                        && s.kind == Vector
                        && self.try_transfer(f, &s, value)?
                    {
                        continue;
                    }
                    let v = self.expr(f, value)?;
                    if let Some(i) = idx {
                        let index = self.expr(f, i)?;
                        if s.kind != Vector || v.0 != Int || index.0 != Int {
                            return Err("unsupported write".into());
                        }
                        let a = f.load(&s);
                        let x = f.call("ka_set", &[&a, &index.1, &v.1]);
                        f.store(&s, &x);
                    } else {
                        if v.0 != s.kind {
                            return Err("dynamic reassignment".into());
                        }
                        if s.kind.owned() {
                            let x = f.load(&s);
                            f.call("ka_drop", &[&x]);
                        }
                        f.store(&s, &v.1);
                    }
                }
                Stmt::ExprStmt(e) => {
                    let v = self.expr(f, e)?;
                    f.release(&v);
                }
                Stmt::Return(Some(e)) => {
                    let v = self.expr(f, e)?;
                    if v.0 == Unit || f.result.is_some_and(|k| k != v.0) {
                        return Err("inconsistent return".into());
                    }
                    f.result = Some(v.0);
                    f.cleanup(0);
                    f.line(format!("ret i64 {}", v.1));
                    terminated = true;
                }
                Stmt::If { condition, then_branch, else_branch } => {
                    let (yes, no, out) = (f.id(), f.id(), f.id());
                    let v = self.expr(f, condition)?;
                    f.cond(v, &yes, &no)?;
                    f.line(format!("{yes}:"));
                    let a = self.block(f, then_branch)?;
                    if !a {
                        f.line(format!("br label %{out}"));
                    }
                    f.line(format!("{no}:"));
                    let b = self.block(f, else_branch.as_deref().unwrap_or_default())?;
                    if !b {
                        f.line(format!("br label %{out}"));
                    }
                    terminated = a && b;
                    if !terminated {
                        f.line(format!("{out}:"));
                    }
                }
                Stmt::While { condition, body } => {
                    let (test, yes, out) = (f.id(), f.id(), f.id());
                    f.line(format!("br label %{test}\n{test}:"));
                    let v = self.expr(f, condition)?;
                    f.cond(v, &yes, &out)?;
                    f.line(format!("{yes}:"));
                    if !self.block(f, body)? {
                        f.line(format!("br label %{test}"));
                    }
                    f.line(format!("{out}:"));
                }
                Stmt::For { var, iterable, body } => {
                    let a = self.expr(f, iterable)?;
                    if a.0 != Vector {
                        return Err("expected integer sequence".into());
                    }
                    let (test, yes, out) = (f.id(), f.id(), f.id());
                    let base = f.slots.len();
                    f.bind(&format!(":{test}"), a.clone(), false)?;
                    let counter = f.bind(&format!(":{yes}"), Val(Int, "0".into()), true)?;
                    // The hidden owner keeps this view stable even for writes in the body.
                    let view = if self.level >= 3 {
                        let addr = f.call("ka_cells", &[&a.1]);
                        Some((
                            f.emit(format!("inttoptr i64 {addr} to ptr")),
                            f.call("ka_len", &[&a.1]),
                        ))
                    } else {
                        None
                    };
                    f.line(format!("br label %{test}\n{test}:"));
                    let i = f.load(&counter);
                    let len = view
                        .as_ref()
                        .map(|v| v.1.clone())
                        .unwrap_or_else(|| f.call("ka_len", &[&a.1]));
                    let bit = f.emit(format!("icmp ult i64 {i}, {len}"));
                    f.line(format!("br i1 {bit}, label %{yes}, label %{out}\n{yes}:"));
                    let v = if let Some((data, _)) = view {
                        // Dominated by the unsigned index < snapshot length branch.
                        let addr = f.emit(format!("getelementptr i64, ptr {data}, i64 {i}"));
                        f.emit(format!("load i64, ptr {addr}, align 8"))
                    } else {
                        f.call("ka_get", &[&a.1, &i])
                    };
                    f.bind(var, Val(Int, v), false)?;
                    if !self.block(f, body)? {
                        let next = f.emit(format!("add i64 {i}, 1"));
                        f.store(&counter, &next);
                        f.line(format!("br label %{test}"));
                    }
                    f.line(format!("{out}:"));
                    f.release(&a);
                    f.slots.truncate(base);
                }
                _ => return Err("unsupported statement".into()),
            }
        }
        if !terminated {
            f.cleanup(start);
        }
        f.slots.truncate(start);
        Ok(terminated)
    }
}
fn compile(src: &str, level: u8) -> R<String> {
    if src.len() > kujo::parser::DEFAULT_MAX_SOURCE_BYTES || level > 8 {
        return Err("invalid input size or level".into());
    }
    let tokens = kujo::lexer::tokenize(src).map_err(|e| format!("{e:?}"))?;
    let parsed = kujo::parser::Parser::new(tokens).parse_with_diagnostics();
    if !parsed.diagnostics.is_empty() {
        return Err(format!("{:?}", parsed.diagnostics));
    }
    let mut m =
        Module { defs: HashMap::new(), functions: HashMap::new(), ir: String::new(), level };
    let mut body = parsed.stmts.as_slice();
    while let Some(
        s @ Stmt::FuncDef {
            name,
            is_async: false,
            is_generator: false,
            param_types,
            return_type: None,
            ..
        },
    ) = body.first()
    {
        if param_types.iter().any(Option::is_some) || m.defs.insert(name.clone(), s).is_some() {
            return Err("typed or duplicate function".into());
        }
        body = &body[1..];
    }
    // Top-level rebinding could invalidate builtin resolution in a callee.
    for stmt in body {
        if let Stmt::Let { pattern: Pattern::Identifier(n), .. } = stmt {
            if m.defs.contains_key(n)
                || matches!(n.as_str(), "len" | "print" | "push" | "str" | "reverse" | "time_ns")
            {
                return Err("global rebinding".into());
            }
        }
    }
    let mut f = Frame::default();
    if m.block(&mut f, body)? || f.result.is_some() {
        return Err("return outside function".into());
    }
    if m.defs.len() != m.functions.len() {
        return Err("unresolved function signature".into());
    }
    for op in ["sadd", "ssub", "smul"] {
        m.ir += &format!("declare {{i64, i1}} @llvm.{op}.with.overflow.i64(i64, i64)\n");
    }
    for (n, argc) in [
        ("overflow", 0),
        ("new", 2),
        ("keep", 1),
        ("drop", 1),
        ("len", 1),
        ("cells", 1),
        ("push", 2),
        ("get", 2),
        ("scalar_get", 2),
        ("set", 3),
        ("reverse", 1),
        ("time", 0),
        ("arith", 3),
        ("str", 1),
        ("concat", 2),
        ("print", 2),
    ] {
        m.ir += &format!("declare i64 @ka_{n}({})\n", vec!["i64"; argc].join(", "));
    }
    Ok(format!("{}define i32 @main() {{\n{}{}ret i32 0\n}}\n", m.ir, f.entry, f.code))
}
pub fn main() {
    let args: Vec<_> = std::env::args().collect();
    let result = (|| -> R<String> {
        if args.len() != 4 || args[1] != "--allow-clock" {
            return Err("usage: kujo-llvm --allow-clock LEVEL SOURCE".into());
        }
        let text = kujo::parser::read_source_file(std::path::Path::new(&args[3]))
            .map_err(|e| format!("{e:?}"))?;
        compile(&text, args[2].parse().map_err(|_| "invalid level")?)
    })();
    match result {
        Ok(ir) => print!("{ir}"),
        Err(e) => {
            eprintln!("native subset declined: {e}");
            std::process::exit(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuse_unsupported_before_execution() {
        for s in [
            "let a := [1] a[0] = 4",
            "mut x := 1 x = true",
            "print([1, true])",
            "func bad(n){return bad(n)} print(bad(1))",
            "read_file(\"x\")",
            "func g(x){return x} g(1) g(true)",
            "func f(x){return x} let x := 1 print(f())",
            "mut a := [1] a[0] = a",
            "let len := 3 print(len([1]))",
            "func read(a){ return a[0] } print(read([1])) print(read([[1]]))",
            "mut a := [1] a = push(a, true)",
        ] {
            assert!(compile(s, 0).is_err(), "{s}");
        }
    }
    #[test]
    fn opaque_identifiers_and_literals() {
        let ir = compile("let payload := \"@attacker\" print(payload)", 0).unwrap();
        assert!(!ir.contains("attacker"));
    }
}
