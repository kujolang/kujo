//! Default typed execution. A rejected plan never mutates the VM's argument window.
#![forbid(unsafe_code)]
use super::{BytecodeChunk, Constant, Environment, Mutex, OpCode, Value};
use std::collections::HashMap;

mod fold;
pub(super) use fold::try_indexed_sum;
mod frontend;
pub(crate) use frontend::{private_steps, same_binding, IntCC, Step};
pub(crate) mod recursion;

use super::local_ops::transition::Transition;

enum Plan {
    Transition(Transition),
    Recursion(recursion::Plan),
    Reduction(fold::Fold),
}

impl Plan {
    fn lower(chunk: &BytecodeChunk) -> Option<Self> {
        if chunk.call_metadata().has_loop {
            fold::Fold::lower(chunk)
                .map(Self::Reduction)
                .or_else(|| Transition::lower(chunk).map(Self::Transition))
        } else {
            recursion::plan(chunk).map(Self::Recursion)
        }
    }
}

#[derive(Default)]
pub(super) struct Backend {
    plans: Option<Box<HashMap<u64, Option<Plan>>>>,
    pub(super) calls: u64,
}

impl Backend {
    pub(super) fn execute(
        &mut self,
        chunk: &BytecodeChunk,
        args: &[Value],
        globals: &Mutex<Environment>,
        depth: usize,
    ) -> Option<i64> {
        // Recursion requires a call and reductions require a back edge.
        // Keep ordinary leaves out of the bounded plan cache entirely.
        let metadata = chunk.call_metadata();
        if !metadata.has_call && !metadata.has_loop {
            return None;
        }
        let id = chunk.code_identity();
        // Bound both positive and negative entries. Mutation issues a fresh identity.
        let plans = self.plans.get_or_insert_with(Box::default);
        if plans.len() >= 64 && !plans.contains_key(&id) {
            return None;
        }
        let plan = plans.entry(id).or_insert_with(|| Plan::lower(chunk)).as_ref()?;
        let result = match plan {
            Plan::Recursion(p) if same_binding(chunk, globals) => {
                recursion::run(p, args, depth, None)?
            }
            Plan::Reduction(p) if depth > 1 => p.run(args)?,
            Plan::Transition(p) if depth > 1 => p.run(args)?,
            _ => return None,
        };
        self.calls = self.calls.saturating_add(1);
        Some(result)
    }
}
