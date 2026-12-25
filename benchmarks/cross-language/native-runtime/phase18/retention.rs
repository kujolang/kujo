//! Separate diagnostic process. Reuse the repository's System accounting
//! allocator. No counter, observer or output is linked into the CLI.
#[allow(dead_code)]
mod accounting {
    include!("../../../langarena/probes/vm_live_allocations.rs");
    pub fn live() -> usize {
        live_bytes()
    }
}
use accounting::live;
use kujo::{compiler::Compiler, lexer, parser::Parser, vm::VM};

fn cycle() -> [usize; 4] {
    // Distinct bytecode identities exercise all 64 checked-plan slots and
    // 32 further fallback calls. Reusing one global keeps symbol count fixed.
    let tokens = lexer::tokenize_with_file(
        "func branch(n) { if n < 2 { return n } return branch(n - 2) + branch(n - 1) } assert_equal(branch(10), 55)",
        None,
    ).unwrap();
    let source = Parser::new(tokens).parse_with_diagnostics();
    assert!(source.diagnostics.is_empty());
    let mut vm = VM::new_for_script();
    let before = live();
    let mut full = 0;
    for i in 1..=96 {
        let chunk = Compiler::new().compile(&source.stmts).unwrap();
        vm.execute(chunk).unwrap();
        assert_eq!(vm.safe_backend_calls(), i.min(64));
        if i == 64 {
            full = live();
        }
    }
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
