// macOS diagnostic: query mappings without invoking or dereferencing stale code.
// Link against a recorded accepted release library. This is not an RSS benchmark.
#![forbid(unsafe_code)]
#[cfg(not(target_os = "macos"))]
compile_error!("This mapping diagnostic currently supports macOS only");

use kujo::bytecode::{BytecodeChunk, Constant, OpCode};
use kujo::jit::JitCompiler;
use std::collections::BTreeSet;

fn mapped(address: usize, page_size: usize) -> bool {
    let page = address / page_size * page_size;
    match region::query(page as *const u8) {
        Ok(mapping) => mapping.as_ptr_range::<u8>().contains(&(page as *const u8)),
        Err(region::Error::UnmappedRegion) => false,
        Err(error) => panic!("region query failed: {error}"),
    }
}

fn main() {
    let count: usize = std::env::args().nth(1).expect("compiler count").parse().unwrap();
    assert!((1..=1024).contains(&count));
    let page_size = region::page::size();
    assert!(page_size.is_power_of_two());
    let control = region::alloc(page_size, region::Protection::READ_WRITE).unwrap();
    let address = control.as_ptr::<u8>() as usize;
    assert!(mapped(address, page_size));
    drop(control);
    assert!(!mapped(address, page_size));

    let mut pages = BTreeSet::new();
    let mut immediate_retained = 0;
    for iteration in 0..count {
        let mut chunk = BytecodeChunk::new();
        let constant = chunk.add_constant(Constant::Int(iteration as i64));
        chunk.emit(OpCode::LoadConst(constant));
        chunk.emit(OpCode::Return);
        let mut compiler = JitCompiler::new().unwrap();
        let compiled = compiler.compile(&chunk, 0).unwrap();
        let address = compiled as usize;
        assert!(mapped(address, page_size), "live compiled code must be mapped");
        drop(compiler);
        // No function call or dereference is made through the dropped owner.
        immediate_retained += usize::from(mapped(address, page_size));
        pages.insert(address / page_size * page_size);
    }
    let retained_pages = pages.iter().filter(|&&p| mapped(p, page_size)).count();
    println!(
        "{{\"compilers\":{count},\"page_size\":{page_size},\"control_mapped\":true,\"control_unmapped\":true,\"immediate_retained\":{immediate_retained},\"distinct_code_pages\":{},\"retained_code_pages\":{retained_pages},\"mapped_bytes_lower_bound\":{}}}",
        pages.len(), retained_pages * page_size
    );
}
