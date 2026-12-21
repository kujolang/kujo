//! Separate diagnostic process. Reuse the repository's System accounting
//! allocator. No counter, observer or output is linked into the CLI.
#[allow(dead_code)]
mod accounting {
    include!("../../../langarena/probes/vm_live_allocations.rs");
    pub fn live() -> usize {
        LIVE.load(Relaxed)
    }
}
use accounting::live;
use kujo::bytecode::{BytecodeChunk, Constant, OpCode};
use kujo::interpreter::Value;
use kujo::vm::VM;

fn cycle() -> [usize; 4] {
    let mut vm = VM::new();
    vm.enable_auto_jit();
    let before = live();
    let mut full = 0;
    // JitStats counts backend caches. Whole functions are cached by the VM.
    let mut admitted = 0;
    for i in 0..160 {
        let mut chunk = BytecodeChunk::new();
        chunk.name = Some(format!("sample_{i}"));
        let index = chunk.add_constant(Constant::Int(i));
        chunk.emit(OpCode::LoadConst(index));
        chunk.emit(OpCode::Return);
        let function = Value::BytecodeFunction {
            chunk,
            captured: Default::default(),
            captured_binding_kinds: Default::default(),
        };
        let compiled = vm.jit_compile_bytecode_function(&function);
        if i < 128 {
            assert_eq!(compiled, Ok(true));
            admitted += 1;
            let result = vm.call_function_from_jit(function, vec![]).unwrap();
            assert!(matches!(result,Value::Int(n) if n == i));
        } else {
            assert!(compiled.unwrap_err().contains("compilation budget exhausted"));
        }
        if i == 127 {
            full = live()
        }
    }
    assert_eq!(admitted, 128);
    let saturated = live();
    drop(vm);
    [before, full, saturated, live()]
}
fn main() {
    // Exclude lazy process initialization from the retained-byte comparison.
    cycle();
    let mut rows = [[0; 4]; 12];
    for row in &mut rows {
        *row = cycle();
    }
    println!("{rows:?}");
}
