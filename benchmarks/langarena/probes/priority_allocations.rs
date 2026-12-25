// Structural allocation probe, not a wall-time benchmark. Link against a built
// Kujo rlib (see ROOT_POOL_2026_10_24.md) and run from the repository root.
#[path = "../../../tests/support/allocation.rs"]
mod allocation;

// Repository-maintenance diagnostic: unchanged port and test configuration.
// Counts this thread's allocation/reallocation requests during VM execution,
// including setup/warmup/checksum, never retained heap or clean-host timing.
use kujo::{compiler::Compiler, lexer, parser::Parser, vm::VM};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert!(args.len() == 4, "MODE CASE count|sample");
    let jit = args[1] == "jit";
    assert!(jit || args[1] == "vm");
    let count = args[3] == "count";
    assert!(count || args[3] == "sample");
    let port = std::fs::read_to_string("benchmarks/langarena/port.kujo").unwrap();
    let injected = format!(
        "let arguments := [\"benchmarks/langarena/test.json\", \"{}\", \"--profile\"]",
        args[2]
    );
    assert_eq!(port.matches("let arguments := args()").count(), 1);
    let source = port.replacen("let arguments := args()", &injected, 1);
    let mut parser = Parser::new(lexer::tokenize(&source).unwrap());
    let chunk = Compiler::new().compile(&parser.parse()).unwrap();
    let mut vm = VM::new();
    vm.set_jit_enabled(jit);
    // Match CLI constant globals; VM::new alone does not install `null`.
    let globals = std::sync::Arc::new(std::sync::Mutex::new(kujo::interpreter::Environment::new()));
    {
        let mut env = globals.lock().unwrap();
        for (name, value) in kujo::builtins::get_builtins() {
            env.set(name, value);
        }
        env.set("null".into(), kujo::interpreter::Value::Null);
    }
    vm.set_globals(globals);
    let snapshot = count.then(allocation::Snapshot::start);
    let result = vm.execute(chunk);
    let (allocations, bytes) = snapshot.map(allocation::Snapshot::finish).unwrap_or_default();
    result.unwrap();
    eprintln!(
        "ALLOCATION_AUDIT mode={} case={} enabled={} requests={} requested_bytes={}",
        args[1],
        args[2],
        count,
        allocations,
        bytes
    );
}
