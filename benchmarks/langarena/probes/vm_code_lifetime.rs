// macOS diagnostic: query mappings without invoking or dereferencing stale code.
// Link against a recorded accepted release library. This is not an RSS benchmark.
#[cfg(not(target_os = "macos"))]
compile_error!("This mapping diagnostic currently supports macOS only");

use kujo::bytecode::{BytecodeChunk, Constant, OpCode};
use kujo::interpreter::Value;
use kujo::vm::VM;
use std::collections::HashMap;

fn mapped(address: usize, page_size: usize) -> bool {
    let page = address / page_size * page_size;
    match region::query(page as *const u8) {
        Ok(mapping) => mapping.as_ptr_range::<u8>().contains(&(page as *const u8)),
        Err(region::Error::UnmappedRegion) => false,
        Err(error) => panic!("region query failed: {error}"),
    }
}

// Walk executable virtual mappings without reading their contents.
fn executable_bytes() -> u64 {
    let end = usize::MAX & !(region::page::size() - 1);
    region::query_range(std::ptr::null::<u8>(), end)
        .expect("query address space")
        .map(|result| result.expect("query region"))
        .filter(|mapping| mapping.is_executable())
        .map(|mapping| mapping.len() as u64)
        .sum()
}

fn main() {
    let count: usize = std::env::args().nth(1).expect("VM count").parse().unwrap();
    let jit = match std::env::args().nth(2).as_deref() {
        Some("jit") => true,
        Some("vm") => false,
        _ => panic!("mode jit|vm"),
    };
    assert!((1..=1024).contains(&count));
    let page_size = region::page::size();
    assert!(page_size.is_power_of_two());
    let control = region::alloc(page_size, region::Protection::READ_WRITE).unwrap();
    let address = control.as_ptr::<u8>() as usize;
    assert!(mapped(address, page_size));
    drop(control);
    assert!(!mapped(address, page_size));

    let baseline = executable_bytes();
    let mut observations = Vec::new();
    for iteration in 0..count {
        let mut chunk = BytecodeChunk::new();
        chunk.name = Some("lifetime_probe".to_owned());
        let constant = chunk.add_constant(Constant::Int(iteration as i64));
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
        let live = executable_bytes();
        drop(vm);
        let after = executable_bytes();
        observations.push(format!("{{\"iteration\":{iteration},\"live_executable_bytes\":{live},\"after_drop_executable_bytes\":{after}}}"));
    }
    println!("{{\"vms\":{count},\"jit\":{jit},\"control_mapped\":true,\"control_unmapped\":true,\"baseline_executable_bytes\":{baseline},\"observations\":[{}]}}", observations.join(","));
}
