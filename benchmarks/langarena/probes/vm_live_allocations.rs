// Diagnostic of outstanding Rust allocation sizes, NOT RSS or executable maps.
// Link unchanged source against separately frozen baseline/candidate libraries.
use kujo::bytecode::{BytecodeChunk, Constant, OpCode};
use kujo::interpreter::Value;
use kujo::vm::VM;
use std::alloc::System;
use std::collections::HashMap;

#[global_allocator]
static ALLOCATOR: alloc_count_global::AllocCounter = alloc_count_global::AllocCounter(System);

fn live_bytes() -> usize {
    let s = alloc_count_global::global_stats();
    s.bytes_allocated - s.bytes_deallocated
}

fn cycle(jit: bool, value: i64) -> usize {
    let mut chunk = BytecodeChunk::new();
    chunk.name = Some("live_allocation_probe".into());
    let constant = chunk.add_constant(Constant::Int(value));
    chunk.emit(OpCode::LoadConst(constant));
    chunk.emit(OpCode::Return);
    let function = Value::BytecodeFunction {
        chunk,
        captured: HashMap::new(),
        captured_binding_kinds: HashMap::new(),
    };
    let mut vm = VM::new();
    vm.set_jit_enabled(jit);
    assert_eq!(vm.jit_compile_bytecode_function(&function).unwrap(), jit);
    let result = vm.call_function_from_jit(function.clone(), vec![]).unwrap();
    assert!(matches!(result, Value::Int(actual) if actual == value));
    let live = live_bytes();
    drop(result);
    drop(vm);
    drop(function);
    live
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let count: usize = args.get(1).expect("count").parse().unwrap();
    assert!((1..=1024).contains(&count));
    let jit = match args.get(2).map(String::as_str) {
        Some("jit") => true,
        Some("vm") => false,
        _ => panic!("mode jit|vm"),
    };
    drop(args);
    // Exercise allocator accounting directly, including zeroing and both realloc
    // directions. No formatting or collection growth enters these observations.
    let before_control = live_bytes();
    {
        let mut storage = vec![0u128; 256];
        std::hint::black_box(&mut storage);
        assert_eq!(live_bytes(), before_control + 4096);
        storage.reserve_exact(256);
        std::hint::black_box(&mut storage);
        assert_eq!(live_bytes(), before_control + 8192);
        storage.truncate(128);
        storage.shrink_to_fit();
        std::hint::black_box(&mut storage);
        assert_eq!(live_bytes(), before_control + 2048);
    }
    assert_eq!(live_bytes(), before_control);
    // Warm static runtime/compiler initialization once; this is a lifecycle
    // diagnostic, not an official benchmark or compilation-time measurement.
    cycle(jit, -1);
    let mut rows = Vec::with_capacity(count);
    let baseline = live_bytes();
    for iteration in 0..count {
        let before = live_bytes();
        let live = cycle(jit, iteration as i64);
        let after = live_bytes();
        rows.push((iteration, before, live, after));
    }
    println!(
        "iteration,jit,baseline_live_bytes,before_live_bytes,vm_live_bytes,after_drop_live_bytes"
    );
    for (iteration, before, live, after) in rows {
        println!("{iteration},{jit},{baseline},{before},{live},{after}");
    }
}
