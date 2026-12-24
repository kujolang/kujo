//! The executable supplies only argv and a capability policy to embedded Kujo.
use crate::{
    compiler::Compiler,
    interpreter::{Environment, RuntimeCapabilityPolicy, Value},
    lexer,
    parser::Parser,
    vm::VM,
};
use std::{
    process::ExitCode,
    sync::{Arc, Mutex},
};

pub fn cli(
    tool: &'static str,
    args: impl Iterator<Item = std::ffi::OsString>,
    standalone: bool,
) -> ExitCode {
    ExitCode::from(status(tool, args, standalone))
}

pub(crate) fn status(
    tool: &'static str,
    args: impl Iterator<Item = std::ffi::OsString>,
    standalone: bool,
) -> u8 {
    let mut argv = Vec::new();
    let mut policy = RuntimeCapabilityPolicy::trusted();
    let mut events = false;
    let mut prefix = !standalone;
    for arg in args {
        if prefix {
            if arg == "--kujo-untrusted" {
                policy = RuntimeCapabilityPolicy::restricted();
                continue;
            }
            if arg == "--kujo-allow-fs-read" {
                policy = RuntimeCapabilityPolicy::restricted();
                policy.filesystem_read = true;
                continue;
            }
            if arg == "--kujo-events" {
                events = true;
                continue;
            }
            if arg == "--kujo-capabilities" {
                println!(
                    "{}",
                    serde_json::json!({"version":1,"tool":tool,"experimental":true,"events":true,"max_record_bytes":8388608,"permissions":["filesystem-read"]})
                );
                return 0;
            }
            prefix = false;
        }
        match arg.into_string() {
            Ok(s) => argv.push(Value::str(s)),
            #[cfg(unix)]
            Err(s) => {
                use std::os::unix::ffi::OsStringExt;
                argv.push(Value::bytes(s.into_vec()))
            }
            #[cfg(not(unix))]
            Err(_) => {
                eprintln!("invalid Unicode argument");
                return 2;
            }
        }
    }
    let source = match tool {
        "du" => include_str!("../modules/du.kujo"),
        "awk" => include_str!("../modules/awk.kujo"),
        "jq" => include_str!("../modules/jq.kujo"),
        _ => return 2,
    };
    let result = stacker::grow(32 * 1024 * 1024, || -> Result<Value, String> {
        let code = format!("{source}\nreturn utility_main(utility_argv, utility_events)");
        let tokens = lexer::tokenize(&code).map_err(|d| format!("{d:?}"))?;
        let parsed = Parser::new(tokens).parse_with_diagnostics();
        if !parsed.diagnostics.is_empty() {
            return Err(format!("{:?}", parsed.diagnostics));
        }
        let chunk = Compiler::new()
            .compile_with_optimization(&parsed.stmts, !cfg!(debug_assertions))
            .map_err(|e| format!("{e:?}"))?;
        let mut env = Environment::new();
        env.define("utility_argv".into(), Value::Array(Arc::new(argv)));
        env.define("utility_events".into(), Value::Bool(events));
        env.define("null".into(), Value::Null);
        let mut vm = VM::new_for_script();
        vm.set_globals(Arc::new(Mutex::new(env)));
        vm.set_capability_policy(policy);
        vm.execute(chunk)
    });
    match result {
        Ok(Value::Int(status)) => status as u8,
        Ok(_) => {
            eprintln!("{tool}: utility returned an invalid status");
            6
        }
        Err(e) => {
            eprintln!("{tool}: {e}");
            4
        }
    }
}
