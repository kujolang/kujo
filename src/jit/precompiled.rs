//! Automatic tier for pure integer functions. The plans describe data only.
//! No guest reference or executable pointer survives the call.
use super::{affine, local_collections, scalar_recursion, BytecodeChunk, Value};
use crate::interpreter::Environment;
use std::collections::HashMap;
use std::sync::Mutex;

enum Plan {
    Affine(affine::Plan),
    Cyclic(local_collections::Plan),
    Recursive(scalar_recursion::Plan),
}

// Include failed recognitions in the bound. Bytecode identity changes on
// mutation. Plans never retain a closure, environment or capability.
#[derive(Default)]
pub(crate) struct Workers(HashMap<u64, Option<Box<Plan>>>);

impl Workers {
    fn recognize(chunk: &BytecodeChunk, globals: &Mutex<Environment>) -> Option<Box<Plan>> {
        if chunk.is_async
            || chunk.is_generator
            || chunk.lexical_self.is_some()
            || !chunk.upvalues.is_empty()
            || !chunk.exception_handlers.is_empty()
            || chunk.call_metadata().requires_closure_vm
            || chunk.name.as_deref()?.contains('.')
            || chunk.instructions.len() > 256
            || std::env::var_os("DEBUG_JIT_IR").is_some()
            || std::env::var_os("DEBUG_JIT_ASM").is_some()
            || std::env::var_os("DISABLE_FUNCTION_JIT").is_some()
        {
            return None;
        }
        let plan = if chunk.call_metadata().has_loop {
            if let Some(plan) = affine::plan(chunk, globals) {
                Plan::Affine(plan)
            } else {
                Plan::Cyclic(local_collections::plan(chunk)?)
            }
        } else {
            Plan::Recursive(scalar_recursion::plan(chunk)?)
        };
        Some(Box::new(plan))
    }

    pub(crate) fn execute(
        &mut self,
        chunk: &BytecodeChunk,
        args: &[Value],
        globals: &Mutex<Environment>,
        depth: usize,
    ) -> Option<i64> {
        if chunk.params.len() != args.len() || depth < 2 {
            return None;
        }
        let id = chunk.code_identity();
        let plan = if let Some(cached) = self.0.get(&id) {
            cached.as_deref()?
        } else {
            if self.0.len() >= 64 {
                return None;
            }
            let choice = Self::recognize(chunk, globals);
            if let Some(plan) = choice.as_deref() {
                if std::env::var_os("DEBUG_JIT").is_some() {
                    let kind = match plan {
                        Plan::Recursive(_) => "private recursion, precompiled",
                        Plan::Cyclic(_) => "precompiled array",
                        Plan::Affine(_) => "precompiled affine",
                    };
                    eprintln!(
                        "JIT: Selected function '{}' ({kind}, VM fallback)",
                        chunk.name.as_deref()?
                    );
                }
            }
            self.0.entry(id).or_insert(choice).as_deref()?
        };
        let result = match plan {
            Plan::Affine(p) => affine::run(p, args, depth, None, globals),
            Plan::Cyclic(p) => local_collections::run(p, args, depth, None),
            Plan::Recursive(p) => scalar_recursion::same_binding(chunk, globals)
                .then(|| scalar_recursion::run(p, args, depth, None))
                .flatten(),
        };
        if std::env::var_os("DEBUG_JIT").is_some() {
            let label = match plan {
                Plan::Recursive(_) => "private recursion",
                Plan::Cyclic(_) => "array",
                Plan::Affine(_) => "affine",
            };
            if result.is_some() {
                eprintln!("JIT: executed precompiled {label} for {:?}", chunk.name);
            } else {
                eprintln!("JIT: {label} declined for {:?}", chunk.name);
            }
        }
        result
    }
}
