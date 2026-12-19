//! Forward must-analysis for whole-function native lowering. A bit is set only
//! for an integer on every incoming edge. Dynamic parameters, uninitialized
//! slots and values from mixed arithmetic start unknown. No runtime profiling
//! or assumption about the first invocation participates in the proof.

use crate::bytecode::{BytecodeChunk, Constant, OpCode};
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct State {
    locals: u64,
    // Low bit is the top operand. Depth also catches malformed joins.
    stack: u64,
    depth: u8,
}

impl State {
    fn push(&mut self, integer: bool) -> Option<()> {
        if self.depth == 64 {
            return None;
        }
        self.stack = (self.stack << 1) | u64::from(integer);
        self.depth += 1;
        Some(())
    }

    fn pop(&mut self) -> Option<bool> {
        self.depth = self.depth.checked_sub(1)?;
        let top = self.stack & 1 != 0;
        self.stack >>= 1;
        Some(top)
    }
}

/// Return a bit per PC. For a load this proves the local, for a store it
/// proves both the old and new local, for a binary operation both operands.
/// The translator indexes by PC only for original bytecodes in this subset.
pub(super) fn analyze(chunk: &BytecodeChunk) -> Option<Vec<bool>> {
    analyze_with(chunk, 0)
}

/// A second entry is valid only while all actual arguments are integers.
/// Refuse non-canonical parameter layout, rebindings by name and oversized
/// bodies. Compile a second copy only if the proof improves an operation.
pub(super) fn for_integer_arguments(chunk: &BytecodeChunk) -> Option<Vec<bool>> {
    let specialized = for_inlined_arguments(chunk)?;
    let generic = analyze(chunk)?;
    let useful = chunk.instructions.iter().enumerate().any(|(pc, op)| {
        specialized[pc]
            && !generic[pc]
            && matches!(op, OpCode::Add | OpCode::Sub | OpCode::Mul | OpCode::Div | OpCode::Mod)
    });
    useful.then_some(specialized)
}

/// Inlining removes a call even when every arithmetic input was already
/// known. Keep the eligibility checks and omit only the profitability test.
pub(super) fn for_inlined_arguments(chunk: &BytecodeChunk) -> Option<Vec<bool>> {
    if !(1..=4).contains(&chunk.params.len())
        || !chunk.local_names.starts_with(&chunk.params)
        || chunk.instructions.len() > 256
        || !chunk.call_metadata().has_loop
        || chunk.call_metadata().requires_closure_vm
    {
        return None;
    }
    analyze_with(chunk, (1 << chunk.params.len()) - 1)
}

fn analyze_with(chunk: &BytecodeChunk, locals_at_entry: u64) -> Option<Vec<bool>> {
    use OpCode::*;
    let code = &chunk.instructions;
    let locals = &chunk.local_names;
    // Keep compile cost bounded and reject name aliasing in the SSA slot map.
    if code.is_empty()
        || code.len() > 4096
        || locals.len() > 64
        || locals.iter().collect::<HashSet<_>>().len() != locals.len()
    {
        return None;
    }
    let mut incoming = vec![None; code.len()];
    incoming[0] = Some(State { locals: locals_at_entry, ..State::default() });
    let mut queue = VecDeque::from([0]);
    let mut proven = vec![false; code.len()];
    let mut budget = 16 * code.len();
    while let Some(pc) = queue.pop_front() {
        budget = budget.checked_sub(1)?;
        let mut state = incoming[pc]?;
        let mut fallthrough = true;
        let mut branch = None;
        let mut append_success = None;
        proven[pc] = match code[pc] {
            LoadConst(index) => {
                state.push(matches!(chunk.constants.get(index)?, Constant::Int(_)))?;
                false
            }
            LoadLocal(slot) => {
                locals.get(slot)?;
                let known = state.locals & (1 << slot) != 0;
                state.push(known)?;
                known
            }
            ReleaseDeadLocal(slot) => {
                // The loaded operand remains live on the stack. Only the
                // source slot is cleared by the existing ownership helper.
                locals.get(slot)?;
                state.locals &= !(1 << slot);
                false
            }
            StoreLocal(slot) | DefineLocal(slot) => {
                locals.get(slot)?;
                let bit = 1 << slot;
                let old = state.locals & bit != 0;
                let new = state.pop()?;
                state.push(new)?;
                state.locals = (state.locals & !bit) | if new { bit } else { 0 };
                old && new
            }
            TryStringAppendAssign(crate::bytecode::MutationBinding::Local(slot), end) => {
                locals.get(slot)?;
                let mut success = state;
                let both = success.pop()? & success.pop()?;
                if !both {
                    // A successful append consumes two operands and replaces
                    // the destination with a string. The fallback keeps both.
                    success.locals &= !(1 << slot);
                    append_success = Some((end, success));
                }
                both
            }
            Pop => state.pop()?,
            Add | Sub | Mul | Div | Mod | LessThan | GreaterThan | LessEqual | GreaterEqual
            | Equal | NotEqual => {
                let both = state.pop()? & state.pop()?;
                state.push(both && matches!(code[pc], Add | Sub | Mul | Div | Mod))?;
                both
            }
            Negate => {
                let integer = state.pop()?;
                state.push(integer)?;
                false
            }
            JumpIfTrue(target) | JumpIfFalse(target) => {
                if state.depth == 0 {
                    return None;
                }
                branch = Some(target);
                false
            }
            Jump(target) | JumpBack(target) => {
                branch = Some(target);
                fallthrough = false;
                false
            }
            Return | ReturnNone => continue,
            // In particular no calls, named assignments, captures or indexed
            // mutations that could change a slot behind this analysis.
            _ => return None,
        };
        for (next, state) in branch
            .into_iter()
            .chain(fallthrough.then_some(pc + 1))
            .map(|next| (next, state))
            .chain(append_success)
        {
            let entry = incoming.get_mut(next)?;
            if let Some(prev) = entry {
                if prev.depth != state.depth {
                    return None;
                }
                let merged = State {
                    locals: prev.locals & state.locals,
                    stack: prev.stack & state.stack,
                    depth: state.depth,
                };
                if *prev == merged {
                    continue;
                }
                *prev = merged;
            } else {
                *entry = Some(state);
            }
            queue.push_back(next);
        }
    }
    Some(proven)
}

#[cfg(test)]
mod tests {
    use super::*;
    use OpCode::*;

    fn counter(step: Constant) -> BytecodeChunk {
        let mut chunk = BytecodeChunk::new();
        chunk.local_names.push("i".into());
        chunk.constants = vec![Constant::Int(0), step, Constant::Int(10)];
        chunk.instructions = vec![
            LoadConst(0),
            DefineLocal(0),
            Pop,
            LoadLocal(0),
            LoadConst(2),
            LessThan,
            JumpIfFalse(14),
            Pop,
            LoadLocal(0),
            LoadConst(1),
            Add,
            StoreLocal(0),
            Pop,
            JumpBack(3),
            Pop,
            LoadLocal(0),
            Return,
        ];
        chunk
    }

    #[test]
    fn loop_header_intersects_entry_and_backedge_facts() {
        let facts = analyze(&counter(Constant::Int(1))).unwrap();
        for pc in [3, 5, 8, 10, 11, 15] {
            assert!(facts[pc], "expected integer proof at {pc}");
        }
        let mixed = analyze(&counter(Constant::Float(0.5))).unwrap();
        for pc in [3, 5, 8, 10, 11, 15] {
            assert!(!mixed[pc], "backedge invalidates PC {pc}");
        }
    }

    #[test]
    fn release_invalidates_only_the_source_slot() {
        let mut chunk = BytecodeChunk::new();
        chunk.local_names = vec!["input".into(), "copy".into()];
        chunk.instructions = vec![
            LoadLocal(0),
            ReleaseDeadLocal(0),
            DefineLocal(1),
            Pop,
            LoadLocal(0),
            Pop,
            LoadLocal(1),
            Return,
        ];
        let facts = analyze_with(&chunk, 1).unwrap();
        assert!(facts[0]);
        assert!(!facts[4]);
        assert!(facts[6]);
        chunk.instructions[1] = ReleaseDeadLocal(63);
        assert!(analyze_with(&chunk, 1).is_none());
    }

    #[test]
    fn reject_unmodeled_effects_aliases_and_bad_control_flow() {
        for op in [Call(1), StoreVar("i".into()), JumpBack(1), Jump(999), LoadLocal(64)] {
            let mut chunk = counter(Constant::Int(1));
            chunk.instructions[8] = op;
            assert!(analyze(&chunk).is_none());
        }
        let mut chunk = counter(Constant::Int(1));
        chunk.local_names.push("i".into());
        assert!(analyze(&chunk).is_none());
    }
}
