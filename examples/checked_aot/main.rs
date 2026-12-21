//! Experimental, closed integer subset. No runtime source or VM in the output.
//! Only numeric literals, generated identifiers and allowlisted operations are
//! interpolated into the Rust unit. No guest strings become host source.
use kujo::{
    ast::{Expr as E, Pattern, Stmt as S},
    lexer, parser,
};
use std::{collections::HashMap, io::Read, path::Path, process::Command};
type Res<T> = Result<T, String>;
#[derive(Default, Clone)]
struct Scope {
    vars: HashMap<String, (usize, bool)>,
    funcs: HashMap<String, (usize, usize)>,
}
impl Scope {
    fn bind(&mut self, name: &str, mutable: bool) -> Res<String> {
        if self.vars.contains_key(name)
            || self.funcs.contains_key(name)
            || matches!(name, "print" | "args" | "to_int")
        {
            return Err("shadowing is outside the AOT subset".into());
        }
        let id = self.vars.len();
        self.vars.insert(name.into(), (id, mutable));
        Ok(format!("v{id}"))
    }
    fn expr(&self, x: &E) -> Res<String> {
        match x {
            E::Int(n) => Ok(format!("({n}i64)")),
            E::Identifier(name) => self
                .vars
                .get(name)
                .map(|(id, _)| format!("v{id}"))
                .ok_or_else(|| "unknown integer binding".into()),
            E::UnaryOp { op, operand } if op == "-" => {
                Ok(format!("({}).checked_neg().ok_or(\"integer overflow\")?", self.expr(operand)?))
            }
            E::BinaryOp { left, op, right } => {
                let method = match op.as_str() {
                    "+" => "checked_add",
                    "-" => "checked_sub",
                    "*" => "checked_mul",
                    "/" => "checked_div",
                    "%" => "checked_rem",
                    _ => return Err("unsupported integer operation".into()),
                };
                let a = self.expr(left)?;
                let b = self.expr(right)?;
                Ok(format!("({a}).{method}({b}).ok_or(\"integer overflow or zero divisor\")?"))
            }
            E::Call { function, args } => {
                let E::Identifier(name) = function.as_ref() else {
                    return Err("dynamic callee".into());
                };
                if name == "to_int" {
                    if let [E::IndexAccess { object, index }] = args.as_slice() {
                        if let (E::Call { function, args }, E::Int(k)) =
                            (object.as_ref(), index.as_ref())
                        {
                            if matches!(&**function,E::Identifier(n) if n=="args")
                                && args.is_empty()
                                && (0..=255).contains(k)
                            {
                                return Ok(format!("arg({k})?"));
                            }
                        }
                    }
                    return Err("expected to_int(args()[constant])".into());
                }
                let &(id, arity) =
                    self.funcs.get(name).ok_or("unknown, recursive or effectful function")?;
                if arity != args.len() {
                    return Err("wrong argument count".into());
                }
                let values = args.iter().map(|a| self.expr(a)).collect::<Res<Vec<_>>>()?;
                Ok(format!("f{id}({})?", values.join(",")))
            }
            _ => Err("expression outside checked integer subset".into()),
        }
    }
    fn condition(&self, x: &E) -> Res<String> {
        if let E::BinaryOp { left, op, right } = x {
            if matches!(op.as_str(), "<" | ">" | "<=" | ">=" | "==" | "!=") {
                return Ok(format!("{} {op} {}", self.expr(left)?, self.expr(right)?));
            }
        }
        Err("expected an integer comparison".into())
    }
    fn block(&mut self, stmts: &[S]) -> Res<String> {
        let mut code = String::new();
        for s in stmts {
            match s {
                S::Let {
                    pattern: Pattern::Identifier(name),
                    value,
                    mutable,
                    type_annotation: None,
                } => {
                    let rhs = self.expr(value)?;
                    let var = self.bind(name, *mutable)?;
                    let m = if *mutable { "mut " } else { "" };
                    code += &format!("let {m}{var}:i64={rhs};\n");
                }
                S::Assign { target: E::Identifier(name), value } => {
                    let Some((id, true)) = self.vars.get(name) else {
                        return Err("assignment needs a mutable local".into());
                    };
                    code += &format!("v{id}={};\n", self.expr(value)?);
                }
                S::While { condition, body } => {
                    code += &format!(
                        "while {} {{ {} }}\n",
                        self.condition(condition)?,
                        self.clone().block(body)?
                    );
                }
                S::If { condition, then_branch, else_branch } => {
                    code += &format!(
                        "if {} {{ {} }} else {{ {} }}\n",
                        self.condition(condition)?,
                        self.clone().block(then_branch)?,
                        self.clone().block(else_branch.as_deref().unwrap_or_default())?
                    );
                }
                S::ExprStmt(E::Call { function, args })
                    if matches!(&**function,E::Identifier(s) if s=="print") && args.len() == 1 =>
                {
                    code += &format!("println!(\"{{}}\",{});\n", self.expr(&args[0])?);
                }
                _ => return Err("statement outside checked integer subset".into()),
            }
        }
        Ok(code)
    }
}
fn lower(src: &str) -> Res<String> {
    parser::validate_source_size(src, parser::DEFAULT_MAX_SOURCE_BYTES)
        .map_err(|_| "source too large")?;
    let tokens = lexer::tokenize(src).map_err(|e| format!("{e:?}"))?;
    let parsed = parser::Parser::new(tokens).parse_with_diagnostics();
    if !parsed.diagnostics.is_empty() {
        return Err(format!("{:?}", parsed.diagnostics));
    }
    let mut scope = Scope::default();
    let mut code = String::from(include_str!("prelude.txt"));
    let mut rest = parsed.stmts.as_slice();
    while let [S::FuncDef {
        name,
        params,
        param_types,
        body,
        return_type: None,
        is_async: false,
        is_generator: false,
    }, tail @ ..] = rest
    {
        if params.len() > 16 || scope.funcs.len() >= 32 || param_types.iter().any(Option::is_some) {
            return Err("unsupported signature".into());
        }
        let [body @ .., S::Return(Some(result))] = body.as_slice() else {
            return Err("expected one final return".into());
        };
        let id = scope.funcs.len();
        let mut local = scope.clone();
        let mut sig = Vec::new();
        for p in params {
            sig.push(format!("{}:i64", local.bind(p, false)?))
        }
        let statements = local.block(body)?;
        code += &format!(
            "fn f{id}({})->R<i64>{{ {statements} Ok({}) }}\n",
            sig.join(","),
            local.expr(result)?
        );
        if matches!(name.as_str(), "print" | "args" | "to_int")
            || scope.funcs.insert(name.clone(), (id, params.len())).is_some()
        {
            return Err("duplicate or reserved function".into());
        }
        rest = tail;
    }
    code += &format!("fn run()->R<()>{{ {} Ok(()) }}\n", scope.block(rest)?);
    Ok(code)
}
fn build(src: &Path, out: &Path) -> Res<()> {
    let mut text = String::new();
    std::fs::File::open(src)
        .map_err(|e| e.to_string())?
        .take(parser::DEFAULT_MAX_SOURCE_BYTES as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    let code = lower(&text)?;
    let dir = out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let temp = tempfile::tempdir_in(dir).map_err(|e| e.to_string())?;
    let unit = temp.path().join("app.rs");
    let exe = temp.path().join(format!("app{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&unit, code).map_err(|e| e.to_string())?;
    let status = Command::new("rustc")
        .args(["--edition=2021", "-O", "-C", "strip=symbols", "--crate-name", "kujo_app"])
        .arg(unit.canonicalize().map_err(|e| e.to_string())?)
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("native compilation failed".into());
    }
    // Publish only a complete executable. A pre-existing path always wins.
    std::fs::hard_link(exe, out).map_err(|e| e.to_string())
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [src, out] = args.as_slice() else {
        eprintln!("usage: checked-aot source.kujo output");
        std::process::exit(2)
    };
    if let Err(e) = build(Path::new(src), Path::new(out)) {
        eprintln!("{e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsupported_or_effectful_sources_do_not_lower() {
        for source in [
            "print(read_file(\"x\"))",
            "let x := 1 x = 3",
            "print(1.0)",
            "print(missing)",
            "func bad(n) { return bad(n) } print(bad(1))",
            "func id(n) { return n } print(id(1,2))",
            "let print := 5 print(3)",
            "mut x := 1 if x == 1 { let x := 2 }",
            "print(to_int(args()[300]))",
            "print(",
        ] {
            assert!(lower(source).is_err(), "{source}");
        }
    }
    #[test]
    fn native_artifact_is_standalone_and_publication_is_create_only() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("guest.kujo");
        let out = d.path().join(format!("guest{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&src,"func dec(n) { return n-1 } mut i := to_int(args()[0]) mut sum := 0 while i > 0 { sum += i i = dec(i) } print(sum) print(8 / to_int(args()[1]))").unwrap();
        build(&src, &out).unwrap();
        assert!(build(&src, &out).is_err());
        std::fs::remove_file(&src).unwrap();
        let result = Command::new(&out).args(["5", "2"]).output().unwrap();
        assert!(result.status.success());
        assert_eq!(result.stdout, b"15\n4\n");
        for args in [["1", "0"], ["not-an-int", "5"], ["9223372036854775807", "1"]] {
            let failed = Command::new(&out).args(args).output().unwrap();
            assert_eq!(failed.status.code(), Some(4));
        }
    }
}
