// Simpler benchmark: Pure arithmetic without loops
// This tests whether pure stack operations can be compiled

use kujo::bytecode::{BytecodeChunk, Constant, OpCode};
use kujo::jit::{JitCompiler, VMContext};
use kujo::vm::VM;
use std::time::Instant;

fn main() {
    println!("=== Simple Arithmetic Checked VM Test ===\n");

    // Test: 5 + 3 * 2 = 11
    let mut chunk = BytecodeChunk::new();
    let const_5 = chunk.add_constant(Constant::Int(5));
    let const_3 = chunk.add_constant(Constant::Int(3));
    let const_2 = chunk.add_constant(Constant::Int(2));

    chunk.emit(OpCode::LoadConst(const_5)); // 5
    chunk.emit(OpCode::LoadConst(const_3)); // 5, 3
    chunk.emit(OpCode::LoadConst(const_2)); // 5, 3, 2
    chunk.emit(OpCode::Mul); // 5, 6
    chunk.emit(OpCode::Add); // 11
    chunk.emit(OpCode::Return);

    println!("Expression: 5 + 3 * 2");
    println!("Expected: 11\n");

    // Test bytecode VM
    println!("Test 1: Bytecode VM");
    let mut vm = VM::new();
    vm.set_jit_enabled(false);
    let result1 = vm.execute(chunk.clone()).expect("VM execution failed");
    println!("  Result: {result1:?}");

    // Benchmark bytecode VM
    let start = Instant::now();
    for _ in 0..10000 {
        let mut vm = VM::new();
        vm.set_jit_enabled(false);
        let _ = vm.execute(chunk.clone());
    }
    let bytecode_time = start.elapsed();
    println!("  10000 runs: {bytecode_time:?}");

    // Test Checked plan preparation
    println!("\nTest 2: Checked plan preparation");
    let mut compiler = JitCompiler::new().expect("Failed to create bytecode compiler");

    match compiler.compile(&chunk, 0) {
        Ok(compiled_fn) => {
            println!("  ✓ Preparation successful");

            // Try to execute it
            println!("\nTest 3: Execute Checked Plan");
            let mut ctx = VMContext::new(None, None, None);
            let result = compiler.invoke_compiled_fn(&compiled_fn, &mut ctx);
            assert_eq!(result, 0, "{:?}", ctx.runtime_error);
            assert_eq!(ctx.return_value, 11);
            println!("  Return code: {result}");

            // Benchmark checked bytecode
            let start = Instant::now();
            for _ in 0..10000 {
                std::hint::black_box(compiler.invoke_compiled_fn(&compiled_fn, &mut ctx));
            }
            let checked_time = start.elapsed();
            println!("  10000 runs: {checked_time:?}");

            // Calculate speedup
            println!("\n=== Results ===");
            println!("  Bytecode VM: {bytecode_time:?}");
            println!("  Checked VM:         {checked_time:?}");
            let speedup = bytecode_time.as_nanos() as f64 / checked_time.as_nanos() as f64;
            println!("  Speedup:     {speedup:.2}x");
        }
        Err(e) => {
            panic!("Preparation failed: {e}");
        }
    }
}
