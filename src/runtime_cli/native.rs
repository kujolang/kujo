//! Closed, compile-time subset. Never run user code or fall back to the VM.
use super::CliExitCode;
use crate::ast::{Expr, Pattern, Stmt};
use std::{fmt::Write, fs, path::Path, process::Command};

type Failure = (String, CliExitCode);

fn io(error: std::io::Error) -> Failure {
    (error.to_string(), CliExitCode::IoError)
}

pub(super) fn compile(program: &[Stmt], output: &Path) -> Result<(), Failure> {
    let assembly = lower(program).map_err(|e| (e.to_owned(), CliExitCode::RuntimeError))?;
    let dir = tempfile::tempdir().map_err(io)?;
    fs::write(dir.path().join("program.s"), assembly).map_err(io)?;
    for (tool, args) in [
        (
            "llvm-mc",
            &["-triple=x86_64-linux-gnu", "-filetype=obj", "program.s", "-o", "program.o"][..],
        ),
        ("llvm-objcopy", &["-O", "binary", "-j", ".text", "program.o", "program"][..]),
    ] {
        let result = Command::new(tool)
            .args(args)
            .current_dir(dir.path())
            .output()
            .map_err(|e| (format!("Cannot run {tool}: {e}"), CliExitCode::InternalError))?;
        if !result.status.success() {
            return Err((
                format!("{tool}: {}", String::from_utf8_lossy(&result.stderr)),
                CliExitCode::InternalError,
            ));
        }
    }
    let bytes = fs::read(dir.path().join("program")).map_err(io)?;
    let parent = output.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let staged = tempfile::NamedTempFile::new_in(parent).map_err(io)?;
    std::io::Write::write_all(&mut staged.as_file(), &bytes).map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staged.as_file().set_permissions(fs::Permissions::from_mode(0o755)).map_err(io)?;
    }
    staged.persist_noclobber(output).map_err(|e| io(e.error))?;
    Ok(())
}

// Only emit numeric bytes for source literals. Assembly syntax is compiler-owned.
fn data(asm: &mut String, bytes: &[u8]) {
    for chunk in bytes.chunks(32) {
        write!(asm, ".byte {}", chunk[0]).unwrap();
        for byte in &chunk[1..] {
            write!(asm, ",{byte}").unwrap();
        }
        asm.push('\n');
    }
}

fn lower(program: &[Stmt]) -> Result<String, &'static str> {
    let mut asm = include_str!("elf.s").to_owned();
    if let [Stmt::ExprStmt(Expr::Call { function, args })] = program {
        if let (Expr::Identifier(name), [Expr::String(text)]) = (&**function, args.as_slice()) {
            if name == "print" {
                writeln!(asm, "mov ${}, %edx", text.len() + 1).unwrap();
                asm.push_str(include_str!("print.s"));
                data(&mut asm, text.as_bytes());
                asm.push_str(".byte 10\nend:\n");
                return Ok(asm);
            }
        }
    }
    let [Stmt::FuncDef {
        name,
        params,
        param_types,
        body,
        return_type: None,
        is_async: false,
        is_generator: false,
    }, Stmt::Let {
        pattern: Pattern::Identifier(server),
        mutable: true,
        type_annotation: None,
        value: Expr::Call { function, args },
    }, Stmt::Assign {
        target: Expr::Identifier(target),
        value: Expr::MethodCall { object, method, args: route },
    }, Stmt::ExprStmt(Expr::MethodCall { object: listener, method: listen, args: listen_args })] =
        program
    else {
        return Err("native supports print(string literal) or one static HTTP route (see benchmarks/http-pong)");
    };
    let [Stmt::Return(Some(Expr::Call { function: response, args: values }))] = body.as_slice()
    else {
        return Err("native handler must return a literal HTTP response");
    };
    let (
        Expr::Identifier(bind),
        [Expr::String(host), Expr::Int(port)],
        Expr::Identifier(reply),
        [Expr::Int(200), Expr::String(text)],
        [Expr::String(verb), Expr::String(path), Expr::Identifier(callback)],
    ) = (&**function, args.as_slice(), &**response, values.as_slice(), route.as_slice())
    else {
        return Err("expected literal listen address, GET route and http_response(200, string)");
    };
    if bind != "http_listen" || host != "127.0.0.1" || !(1..=65535).contains(port) {
        return Err("native requires http_listen on 127.0.0.1 with port 1..65535");
    }
    if method != "route"
        || verb != "GET"
        || !path.starts_with('/')
        || path.len() > 4096
        || !path.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'?' | b'#'))
        || listen != "listen"
        || !listen_args.is_empty()
        || target != server
        || !matches!(object.as_ref(), Expr::Identifier(id) if id == server)
        || !matches!(listener.as_ref(), Expr::Identifier(id) if id == server)
    {
        return Err("expected one GET path and listen() on the same server");
    }
    if reply != "http_response"
        || callback != name
        || params.len() != 1
        || param_types.iter().any(Option::is_some)
        || name == server
        || [name, server, &params[0]].iter().any(|id| *id == bind || *id == reply)
    {
        return Err("expected an untyped single-argument callback with unshadowed HTTP builtins");
    }
    let prefix = format!("GET {path} ");
    let response = format!("HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n{text}", text.len());
    writeln!(asm, ".set prefix_len, {}\n.set reply_len, {}", prefix.len(), response.len()).unwrap();
    asm.push_str(include_str!("http.s"));
    data(&mut asm, &(*port as u16).to_be_bytes());
    data(&mut asm, &[127, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    asm.push_str("prefix:\n");
    data(&mut asm, prefix.as_bytes());
    asm.push_str("reply:\n");
    data(&mut asm, response.as_bytes());
    asm.push_str("end:\n");
    Ok(asm)
}
