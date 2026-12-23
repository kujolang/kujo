// Micro-benchmark: Direct comparison of bytecode vs JIT
// This measures the raw execution speed difference

use kujo::bytecode::{BytecodeChunk, Constant, OpCode};
use kujo::interpreter::Value;
use kujo::jit::{invoke_compiled_fn, JitCompiler, VMContext};
use kujo::vm::VM;
use std::time::Instant;

fn main() {
    println!("=== JIT Micro-Benchmark ===\n");

    // Create a simple hot loop bytecode
    // Pseudo-code: for i in 0..1000 { i = i + 1 }
    let mut chunk = BytecodeChunk::new();

    let const_0 = chunk.add_constant(Constant::Int(0));
    let const_1 = chunk.add_constant(Constant::Int(1));
    let const_1000 = chunk.add_constant(Constant::Int(1000));

    chunk.emit(OpCode::LoadConst(const_0));
    let loop_start = chunk.instructions.len();
    chunk.emit(OpCode::LoadConst(const_1));
    chunk.emit(OpCode::Add);
    chunk.emit(OpCode::Dup);
    chunk.emit(OpCode::LoadConst(const_1000));
    chunk.emit(OpCode::LessThan);

    // Conditional jumps peek. Pop the condition on both edges, leaving
    // a single counter at the loop header and at the return.
    let done = chunk.emit(OpCode::JumpIfFalse(0));
    chunk.emit(OpCode::Pop);
    chunk.emit(OpCode::JumpBack(loop_start));
    chunk.set_jump_target(done, chunk.instructions.len());
    chunk.emit(OpCode::Pop);
    chunk.emit(OpCode::Return);

    println!("Bytecode chunk: {} instructions", chunk.instructions.len());
    println!("Expected iterations: 1000\n");

    // Benchmark 1: Pure bytecode execution
    println!("Benchmark 1: Bytecode VM (100 runs)");
    let mut total_bytecode = std::time::Duration::ZERO;
    for _ in 0..100 {
        let mut vm = VM::new();
        vm.set_jit_enabled(false);
        let start = Instant::now();
        let result = vm.execute(chunk.clone()).unwrap();
        total_bytecode += start.elapsed();
        assert!(matches!(result, Value::Int(1000)));
    }
    let avg_bytecode = total_bytecode / 100;
    println!("  Average time: {avg_bytecode:?}");

    // Benchmark 2: Compile to native code
    println!("\nBenchmark 2: JIT Compilation");
    let mut compiler = JitCompiler::new().expect("Failed to create JIT compiler");

    let compile_start = Instant::now();
    let compiled_fn = compiler.compile(&chunk, 0).expect("JIT compilation failed");
    let compile_time = compile_start.elapsed();
    println!("  Compilation time: {compile_time:?}");

    // Benchmark 3: Execute compiled code
    println!("\nBenchmark 3: Execute Compiled Native Code (100 runs)");
    let mut ctx = VMContext::new(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
    assert_eq!(invoke_compiled_fn(compiled_fn, &mut ctx), 0, "{:?}", ctx.runtime_error);
    assert_eq!(ctx.return_value, 1000);
    let mut total_jit = std::time::Duration::ZERO;
    for _ in 0..100 {
        let start = Instant::now();
        std::hint::black_box(invoke_compiled_fn(compiled_fn, &mut ctx));
        total_jit += start.elapsed();
    }
    let avg_jit = total_jit / 100;
    println!("  Average time: {avg_jit:?}");

    // Results
    println!("\n=== Results ===");
    println!("  Bytecode VM:     {avg_bytecode:?}");
    println!("  Compiled code:   {avg_jit:?}");

    let speedup = avg_bytecode.as_nanos() as f64 / avg_jit.as_nanos() as f64;
    println!("  Speedup:         {speedup:.2}x");

    if speedup > 1.0 {
        println!("\n  ✓ JIT is {speedup:.2}x faster than bytecode!");
    } else {
        println!("\n  Note: Compilation overhead: {compile_time:?}");
        println!("  JIT worth it after {} runs", compile_time.as_nanos() / avg_jit.as_nanos());
    }
}
