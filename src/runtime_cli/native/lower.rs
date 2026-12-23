//! Specialize reachable functions by argument type. Every expression gets
//! a temporary so C argument evaluation order cannot reorder Kujo effects.
use crate::{
    ast::{Expr, Pattern, Stmt},
    lexer, parser,
};
use std::{collections::BTreeMap, fmt::Write};

type R<T> = Result<T, String>;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Ty {
    Int,
    Bool,
    Text,
    Request,
    Response,
    Server,
    Unit,
}
use Ty::*;
impl Ty {
    fn c(self) -> &'static str {
        match self {
            Int => "Int",
            Bool => "Bool",
            Text => "Text",
            Request => "Request",
            Response => "Response",
            Server => "Server",
            Unit => "void",
        }
    }
}
#[derive(Clone)]
struct Value(Ty, String);

#[derive(Default)]
struct Frame {
    locals: Vec<(String, Value, bool)>,
    code: String,
    seq: usize,
    result: Option<Ty>,
    loops: usize,
    depth: usize,
    library: bool,
    entry: bool,
    input_bytes: i64,
}
impl Frame {
    fn lookup(&self, name: &str) -> R<&(String, Value, bool)> {
        self.locals
            .iter()
            .rev()
            .find(|(n, _, _)| n == name)
            .ok_or_else(|| format!("unbound native name: {name}"))
    }
    fn temp(&mut self, ty: Ty, expr: String) -> Value {
        if ty == Unit {
            writeln!(self.code, "{expr};").unwrap();
            return Value(Unit, String::new());
        }
        self.seq += 1;
        let id = format!("v{}", self.seq);
        writeln!(self.code, "{} {id} = {expr};", ty.c()).unwrap();
        Value(ty, id)
    }
}
struct Backend<'a> {
    functions: BTreeMap<&'a str, &'a Stmt>,
    library: &'a Stmt,
    instances: BTreeMap<(bool, String, Vec<Ty>), Option<Value>>,
    definitions: String,
}

pub(super) fn translate(program: &[Stmt]) -> R<String> {
    let tokens = lexer::tokenize_with_file(include_str!("http.kujo"), Some("http.kujo"))
        .map_err(|_| "invalid native library")?;
    let parsed = parser::Parser::new(tokens).parse_without_ast_spans();
    if !parsed.diagnostics.is_empty() || parsed.stmts.len() != 1 {
        return Err("invalid native library".into());
    }
    let mut backend = Backend {
        functions: BTreeMap::new(),
        library: &parsed.stmts[0],
        instances: BTreeMap::new(),
        definitions: include_str!("linux.c").into(),
    };
    for stmt in program {
        if let Stmt::FuncDef { name, .. } = stmt {
            if backend.functions.insert(name, stmt).is_some() {
                return Err(format!("duplicate function {name}"));
            }
        }
    }
    let mut main = Frame { entry: true, ..Frame::default() };
    backend.block(&mut main, program)?;
    writeln!(
        backend.definitions,
        "__attribute__((force_align_arg_pointer,noreturn)) void _start(void) {{\n{}finish(0);\n}}",
        main.code
    )
    .unwrap();
    Ok(backend.definitions)
}
impl Backend<'_> {
    fn function(&mut self, name: &str, types: &[Ty], library: bool) -> R<Value> {
        let key = (library, name.to_owned(), types.to_vec());
        if let Some(found) = self.instances.get(&key) {
            return found.clone().ok_or_else(|| format!("recursive native call: {name}"));
        }
        if self.instances.len() >= 256
            || self.instances.values().filter(|x| x.is_none()).count() >= 32
        {
            return Err("native function specialization limit reached".into());
        }
        let stmt = if library {
            self.library
        } else {
            *self.functions.get(name).ok_or_else(|| format!("unknown native function {name}"))?
        };
        let Stmt::FuncDef {
            params,
            param_types,
            return_type: None,
            is_async: false,
            is_generator: false,
            body,
            ..
        } = stmt
        else {
            return Err(format!("unsupported function {name}"));
        };
        if params.len() != types.len() || param_types.iter().any(Option::is_some) {
            return Err(format!("invalid signature for {name}"));
        }
        let id = format!("fn{}", self.instances.len());
        self.instances.insert(key.clone(), None);
        let mut f = Frame { library, ..Frame::default() };
        let mut args = Vec::new();
        for (i, (param, ty)) in params.iter().zip(types).enumerate() {
            if f.lookup(param).is_ok() {
                return Err("duplicate parameter".into());
            }
            args.push(format!("{} p{i}", ty.c()));
            f.locals.push((param.clone(), Value(*ty, format!("p{i}")), false));
        }
        let returns = self.block(&mut f, body)?;
        let result = f.result.unwrap_or(Unit);
        if !returns && result != Unit {
            return Err(format!("{name} may fall through without a value"));
        }
        let qualifier = if library || types.contains(&Server) || result == Server {
            "INLINE"
        } else {
            "static"
        };
        writeln!(
            self.definitions,
            "{qualifier} {} {id}({}) {{\n{}}}",
            result.c(),
            args.join(","),
            f.code
        )
        .unwrap();
        let v = Value(result, id);
        self.instances.insert(key, Some(v.clone()));
        Ok(v)
    }

    fn block(&mut self, f: &mut Frame, body: &[Stmt]) -> R<bool> {
        let base = f.locals.len();
        f.depth += 1;
        let mut returns = false;
        for stmt in body {
            match stmt {
                Stmt::FuncDef { .. } if f.entry && f.depth == 1 => (),
                Stmt::Let {
                    pattern: Pattern::Identifier(name),
                    value,
                    mutable: _,
                    type_annotation: None,
                }
                | Stmt::Const { name, value, type_annotation: None } => {
                    if f.locals[base..].iter().any(|(n, _, _)| n == name)
                        || self.functions.contains_key(name.as_str())
                    {
                        return Err(format!("duplicate native binding {name}"));
                    }
                    let v = self.value(f, value)?;
                    let slot = f.temp(v.0, v.1);
                    f.locals.push((
                        name.clone(),
                        slot,
                        matches!(stmt, Stmt::Let { mutable: true, .. }),
                    ));
                }
                Stmt::Assign { target: Expr::Identifier(name), value } => {
                    let v = self.value(f, value)?;
                    let (_, slot, mutable) = f.lookup(name)?.clone();
                    if !mutable || slot.0 != v.0 {
                        return Err(format!("invalid assignment to {name}"));
                    }
                    writeln!(f.code, "{} = {};", slot.1, v.1).unwrap();
                }
                Stmt::ExprStmt(e) => {
                    self.expr(f, e)?;
                }
                Stmt::Return(value) if !f.entry => {
                    let v = match value {
                        Some(e) => self.value(f, e)?,
                        None => Value(Unit, String::new()),
                    };
                    if f.result.replace(v.0).is_some_and(|t| t != v.0) {
                        return Err("inconsistent return types".into());
                    }
                    writeln!(f.code, "return {};", v.1).unwrap();
                    returns = true;
                }
                Stmt::If { condition, then_branch, else_branch } => {
                    let cond = self.value(f, condition)?;
                    if cond.0 != Bool {
                        return Err("native if expects a boolean".into());
                    }
                    writeln!(f.code, "if ({}) {{", cond.1).unwrap();
                    let yes = self.block(f, then_branch)?;
                    f.code.push_str("} else {\n");
                    let no = self.block(f, else_branch.as_deref().unwrap_or_default())?;
                    f.code.push_str("}\n");
                    returns |= yes && no;
                }
                Stmt::While { condition, body } => {
                    f.code.push_str("for (;;) {\n");
                    let cond = self.value(f, condition)?;
                    if cond.0 != Bool {
                        return Err("native while expects a boolean".into());
                    }
                    writeln!(f.code, "if (!{}) break;", cond.1).unwrap();
                    f.loops += 1;
                    self.block(f, body)?;
                    f.loops -= 1;
                    f.code.push_str("}\n");
                }
                Stmt::Break if f.loops > 0 => f.code.push_str("break;\n"),
                Stmt::Continue if f.loops > 0 => f.code.push_str("continue;\n"),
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
        let (ty, code) = match e {
            Expr::Int(i) => (Int, format!("(Int){}UL", *i as u64)),
            Expr::Bool(b) => (Bool, usize::from(*b).to_string()),
            Expr::String(s) => {
                let mut literal = String::new();
                for byte in s.bytes() {
                    write!(literal, "\\{byte:03o}").unwrap();
                }
                (Text, format!("LIT(\"{literal}\")"))
            }
            Expr::Identifier(name) => return Ok(f.lookup(name)?.1.clone()),
            Expr::UnaryOp { op, operand } => {
                let v = self.value(f, operand)?;
                match (op.as_str(), v.0) {
                    ("!", Bool) => (Bool, format!("!{}", v.1)),
                    ("-", Int) => (Int, format!("sub(0,{})", v.1)),
                    _ => return Err("unsupported unary operation".into()),
                }
            }
            Expr::BinaryOp { op, left, right } => {
                let Value(ta, a) = self.value(f, left)?;
                let Value(tb, b) = self.value(f, right)?;
                match (ta, op.as_str(), tb) {
                    (Int, "+", Int) => (Int, format!("add({a},{b})")),
                    (Int, "-", Int) => (Int, format!("sub({a},{b})")),
                    (Int, "*", Int) => (Int, format!("mul({a},{b})")),
                    (Int, "==" | "!=" | "<" | "<=" | ">" | ">=", Int)
                    | (Bool, "==" | "!=", Bool) => (Bool, format!("{a} {op} {b}")),
                    (Text, "==", Text) => (Bool, format!("equal({a},{b})")),
                    (Text, "!=", Text) => (Bool, format!("!equal({a},{b})")),
                    _ => return Err(format!("unsupported {ta:?} {op} {tb:?}")),
                }
            }
            Expr::IndexAccess { object, index } => {
                let req = self.value(f, object)?;
                let Expr::String(key) = index.as_ref() else {
                    return Err("expected a request field".into());
                };
                if req.0 != Request || !matches!(key.as_str(), "method" | "path") {
                    return Err("unknown native field".into());
                }
                (Text, format!("{}.{key}", req.1))
            }
            Expr::MethodCall { object, method, args } => {
                let server = self.value(f, object)?;
                if server.0 != Server {
                    return Err("expected a server".into());
                }
                match (method.as_str(), args.as_slice()) {
                    ("listen", []) => {
                        let func = self.function("serve", &[Server], true)?;
                        (Unit, format!("{}({})", func.1, server.1))
                    }
                    ("route", [verb, path, Expr::Identifier(name)]) => {
                        if f.lookup(name).is_ok() {
                            return Err("expected a named handler".into());
                        }
                        let v = self.value(f, verb)?;
                        let p = self.value(f, path)?;
                        let handler = self.function(name, &[Request], false)?;
                        if (v.0, p.0, handler.0) != (Text, Text, Response) {
                            return Err("invalid native route".into());
                        }
                        (Server, format!("add_route({},{},{},{})", server.1, v.1, p.1, handler.1))
                    }
                    _ => return Err("unsupported native method".into()),
                }
            }
            Expr::Call { function, args } => {
                let Expr::Identifier(name) = function.as_ref() else {
                    return Err("expected a named function".into());
                };
                if f.lookup(name).is_ok() {
                    return Err(format!("{name} is not callable"));
                }
                let values = args.iter().map(|e| self.value(f, e)).collect::<R<Vec<_>>>()?;
                let types = values.iter().map(|v| v.0).collect::<Vec<_>>();
                let args_c = values.iter().map(|v| v.1.as_str()).collect::<Vec<_>>().join(",");
                let call = |ty, name: &str| (ty, format!("{name}({args_c})"));
                if !f.library && self.functions.contains_key(name.as_str()) {
                    let func = self.function(name, &types, false)?;
                    call(func.0, &func.1)
                } else {
                    match (name.as_str(), types.as_slice()) {
                        ("print", [Int]) => call(Unit, "print_int"),
                        ("print", [Text]) => call(Unit, "print_text"),
                        ("print", [Bool]) => call(Unit, "print_bool"),
                        ("len", [Text]) => call(Int, "length"),
                        ("read_stdin", [Int]) if f.entry && f.depth == 1 => {
                            let Expr::Int(n @ 1..=65536) = args[0] else {
                                return Err("expected a literal stdin limit 1..65536".into());
                            };
                            f.input_bytes += n + 1;
                            if f.input_bytes > 131072 {
                                return Err("native stdin storage limit exceeded".into());
                            }
                            writeln!(f.code, "char buf{}[{}];", f.seq, n + 1).unwrap();
                            (Text, format!("read_input(buf{},{n})", f.seq))
                        }
                        ("http_listen", [Text, Int]) if matches!(&args[0],Expr::String(host) if host=="127.0.0.1") =>
                        {
                            if matches!(args[1],Expr::Int(n) if !(1..=65535).contains(&n)) {
                                return Err("invalid native port".into());
                            }
                            (Server, format!("make_server({})", values[1].1))
                        }
                        ("http_response", [Int, Text])
                            if matches!(args[0], Expr::Int(200 | 404)) =>
                        {
                            (Response, format!("(Response){{{args_c}}}"))
                        }
                        ("open_listener", [Server]) if f.library => call(Int, "open_listener"),
                        ("receive", [Int]) if f.library => {
                            f.code.push_str("char headers[8192];\n");
                            (Request, format!("receive({args_c},headers)"))
                        }
                        ("route_count", [Server]) if f.library => call(Int, "route_count"),
                        ("matches_route", [Server, Int, Request]) if f.library => {
                            call(Bool, "matches_route")
                        }
                        ("invoke_route", [Server, Int, Request]) if f.library => {
                            call(Response, "invoke_route")
                        }
                        ("respond", [Request, Response]) if f.library => call(Unit, "respond"),
                        _ => return Err(format!("unsupported native call: {name}({types:?})")),
                    }
                }
            }
            _ => return Err("unsupported native expression".into()),
        };
        Ok(f.temp(ty, code))
    }
}
