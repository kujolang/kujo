//! Inline closed arithmetic helpers into a private integer loop variant.
//! Never change the original bytecode or its generic fallback.
use super::{CompiledFn, JitCompiler, VMContext};
use crate::bytecode::{BytecodeChunk, Constant, MutationBinding, OpCode};
use crate::interpreter::{Environment, Interpreter, Value};
use std::sync::Mutex;

// Keep the entry provenance and guard in one table. Replacing an entry
// cannot leave a stale "closed" bit in a second index.
pub(super) struct GuardedLoop {
    entry: CompiledFn,
    binding: Binding,
    pub(super) closed: bool,
}

pub(super) enum Binding {
    Leaves(Vec<(String, u64)>),
    Builtins(Vec<String>),
}

impl Binding {
    fn matches(&self, env: &Environment) -> bool {
        if env.has_live_capture() || env.scopes.is_empty() {
            return false;
        }
        // A top-level loop pushes a lexical scope around the call. Only a
        // binding of an actual dependency in that scope can invalidate it.
        let shadowed = |name: &str| env.scopes[1..].iter().any(|s| s.contains_key(name));
        match self {
            Self::Leaves(leaves) => leaves.iter().all(|(name, identity)| !shadowed(name) && matches!(
                env.scopes[0].get(name),
                Some(Value::BytecodeFunction { chunk, .. }) if chunk.code_identity() == *identity
            )),
            Self::Builtins(names) => names.iter().all(|name| !shadowed(name) && match env.scopes[0].get(name) {
                Some(Value::NativeFunction(actual)) => actual == name,
                None => Interpreter::is_builtin_name(name) && (!env.contains_binding(name) || env.module_native_is_unshadowed(name)),
                _ => false,
            }),
        }
    }
}

impl JitCompiler {
    pub(super) fn register_guarded_loop(
        &mut self,
        chunk: &BytecodeChunk,
        entry: CompiledFn,
        builtins: &[&str],
    ) {
        if self.guarded_loops.len() < 64
            && chunk.call_metadata().has_loop
            && !chunk.call_metadata().requires_closure_vm
            && (1..=4).contains(&chunk.params.len())
            && !builtins.iter().any(|name| chunk.local_names.iter().any(|local| local == *name))
        {
            let guard = Binding::Builtins(builtins.iter().map(|s| s.to_string()).collect());
            self.guarded_loops.insert(
                chunk.code_identity(),
                GuardedLoop { entry, binding: guard, closed: false },
            );
        }
    }

    pub(crate) fn try_inline_leaf_loop(
        &mut self,
        chunk: &BytecodeChunk,
        name: &str,
        globals: &Mutex<Environment>,
    ) {
        if self.cancellation_checks
            || self.guarded_loops.len() >= 64
            || self.guarded_loops.contains_key(&chunk.code_identity())
        {
            return;
        }
        let Some((body, binding, proof)) = expand(chunk, globals) else { return };
        match self.compile_function_metadata(&body, name, false, Some(proof), true) {
            Ok((entry, _)) => {
                if std::env::var_os("DEBUG_JIT").is_some() {
                    eprintln!("JIT: guarded integer leaf inlined into '{name}'");
                }
                self.guarded_loops
                    .insert(chunk.code_identity(), GuardedLoop { entry, binding, closed: false });
            }
            Err(error) if std::env::var_os("DEBUG_JIT").is_some() => {
                eprintln!("JIT: skipped leaf inlining for '{name}': {error}");
            }
            Err(_) => {}
        }
    }

    /// No generic entry or indirect VM callback can reach this worker. Only
    /// the automatic call dispatcher can use it, after rechecking its guard.
    pub(crate) fn compile_closed_loop(
        &mut self,
        chunk: &BytecodeChunk,
        globals: &Mutex<Environment>,
    ) -> bool {
        if self.cancellation_checks
            || self.guarded_loops.len() >= 64
            || self.guarded_loops.contains_key(&chunk.code_identity())
            || !chunk.call_metadata().has_loop
            || chunk.instructions.len() > 256
            || !(1..=4).contains(&chunk.params.len())
            || chunk.name.as_deref().is_some_and(|s| s.contains('.'))
        {
            return false;
        }
        if !self.admission.reserve(chunk.instructions.len()) {
            return false;
        }
        let started = std::env::var_os("DEBUG_JIT").map(|_| std::time::Instant::now());
        let (entry, binding) = if let Some((body, binding, _)) = expand(chunk, globals) {
            let Some((entry, builtins)) =
                super::local_collections::compile_worker(self, &body, true)
            else {
                return false;
            };
            if !builtins.is_empty() {
                return false;
            }
            (entry, binding)
        } else {
            let Some((entry, builtins)) =
                super::local_collections::compile_worker(self, chunk, true)
            else {
                return false;
            };
            (entry, Binding::Builtins(builtins.into_iter().map(String::from).collect()))
        };
        self.guarded_loops
            .insert(chunk.code_identity(), GuardedLoop { entry, binding, closed: true });
        if let Some(start) = started {
            eprintln!(
                "JIT: Successfully compiled function '{}' (closed worker, VM fallback, {} ns)",
                chunk.name.as_deref().unwrap_or("<anonymous>"),
                start.elapsed().as_nanos()
            );
        }
        true
    }

    pub(crate) fn run_closed_loop(
        &self,
        chunk: &BytecodeChunk,
        args: &[Value],
        globals: &Mutex<Environment>,
        remaining: usize,
    ) -> Option<i64> {
        let worker = self.guarded_loops.get(&chunk.code_identity())?;
        if !worker.closed || args.len() != chunk.params.len() {
            return None;
        }
        // The closed emitter only reads the four integer arguments and
        // writes a scalar result. Guest storage is never exposed.
        let mut stack = Vec::new();
        let mut locals = std::collections::HashMap::new();
        let mut global_values = std::collections::HashMap::new();
        let mut ctx = VMContext::new(Some(&mut stack), Some(&mut locals), Some(&mut global_values));
        let entry = worker.select(chunk, args, globals, remaining, &mut ctx)?;
        let stamp = self.diagnostics.mark("guard_passed", self.diagnostics.start());
        let status = super::invoke_compiled_fn(entry, &mut ctx);
        if status == 0
            && ctx.has_return_value
            && ctx.runtime_error.is_none()
            && ctx.return_value_kind == crate::native_scalar::INTEGER
        {
            self.diagnostics.mark("native_return", stamp);
            Some(ctx.return_value)
        } else {
            self.diagnostics.mark("native_decline", stamp);
            if std::env::var_os("DEBUG_JIT").is_some() {
                eprintln!("JIT: closed worker declined, retrying in VM");
            }
            None
        }
    }

    // An entry guard is sufficient only for closed regions that cannot call
    // guest code or change bindings. As with jit_load_operand, match the root
    // map, excluding caller-local shadowing at compile time. Release the lock
    // before entering native code, including all error and fallback paths.
    pub(super) fn guarded_target(
        &self,
        chunk: &BytecodeChunk,
        args: &[Value],
        globals: &Mutex<Environment>,
        remaining: usize,
        ctx: &mut VMContext,
    ) -> Option<CompiledFn> {
        if self.cancellation_checks {
            return None;
        }
        self.guarded_loops.get(&chunk.code_identity())?.select(chunk, args, globals, remaining, ctx)
    }
}

impl GuardedLoop {
    fn select(
        &self,
        chunk: &BytecodeChunk,
        args: &[Value],
        globals: &Mutex<Environment>,
        remaining: usize,
        ctx: &mut VMContext,
    ) -> Option<CompiledFn> {
        if remaining < 2
            || ctx.task_cancellation.is_some()
            || super::measurement::is_enabled()
            || !self.binding.matches(&*globals.lock().ok()?)
        {
            return None;
        }

        let mut values = [0; 4];
        for (slot, arg) in values.iter_mut().zip(args) {
            let Value::Int(n) = arg else { return None };
            *slot = *n;
        }
        [ctx.arg0, ctx.arg1, ctx.arg2, ctx.arg3] = values;
        ctx.arg_count = args.len() as i64;
        if std::env::var_os("DEBUG_JIT").is_some() {
            eprintln!("JIT: selected guarded entry for {:?}", chunk.name);
        }
        Some(self.entry)
    }
}

// The stack machine already evaluates arguments left to right. Materialize
// each exactly once in private SSA slots. Working backwards preserves the
// original PCs of earlier calls, including calls inside another argument.
fn expand(
    caller: &BytecodeChunk,
    globals: &Mutex<Environment>,
) -> Option<(BytecodeChunk, Binding, Vec<bool>)> {
    use OpCode::*;
    if !caller.call_metadata().has_loop
        || caller.call_metadata().requires_closure_vm
        || !(1..=4).contains(&caller.params.len())
        || caller.instructions.len() > 256
        || !caller.exception_handlers.is_empty()
        || caller.call_metadata().has_try
        || caller.local_names.len() > 64
    {
        return None;
    }
    let calls: Vec<_> = caller
        .instructions
        .iter()
        .enumerate()
        .filter_map(|(pc, op)| if let Call(n) = op { Some((pc, *n)) } else { None })
        .take(5)
        .collect();
    if !(1..=4).contains(&calls.len()) {
        return None;
    }
    let mut variant = caller.clone();
    let mut leaves = Vec::new();
    for (call, arity) in calls.into_iter().rev() {
        let (load, name) = callee(&variant, call, arity)?;
        let leaf = {
            let env = globals.lock().ok()?;
            let Value::BytecodeFunction { chunk, .. } = env.scopes[0].get(name)? else {
                return None;
            };
            chunk.clone()
        };
        if leaf.name.as_ref() != Some(name) || leaf.params.len() != arity {
            return None;
        }
        leaves.push((name.clone(), leaf.code_identity()));
        let literals = literal_arguments(&variant, load, arity);
        let expansion = inline_expression(&mut variant, &leaf, literals)?;
        let after = load + expansion.len();
        variant.instructions.splice(load..=call, expansion);
        if variant.instructions.len() > 256 {
            return None;
        }
        for op in &mut variant.instructions {
            match op {
                Jump(pc)
                | JumpBack(pc)
                | JumpIfTrue(pc)
                | JumpIfFalse(pc)
                | TryAppendAssign(_, pc)
                | TryStringAppendAssign(_, pc) => {
                    if *pc > call {
                        *pc = after.checked_add(*pc - call - 1)?;
                    } else if *pc > load {
                        return None;
                    }
                }
                // Leave earlier calls intact until their turn.
                LoadVar(_)
                | LoadGlobal(_)
                | ReleaseRebindLocal(_, _)
                | Call(_)
                | LoadConst(_)
                | LoadLocal(_)
                | DefineLocal(_)
                | StoreLocal(_)
                | Pop
                | ReleaseDeadLocal(_)
                | Add
                | Sub
                | Mul
                | Div
                | Mod
                | Negate
                | LessThan
                | LessEqual
                | GreaterThan
                | GreaterEqual
                | Equal
                | NotEqual
                | Return
                | ReturnNone => {}
                _ => return None,
            }
        }
    }
    let proof = super::integer_analysis::for_inlined_arguments(&variant)?;
    // Reject any path that might invoke a dynamic operator or read an owned
    // value. The only possible arithmetic failure can now cleanly retry.
    for (pc, op) in variant.instructions.iter().enumerate() {
        match op {
            LoadConst(i) if !matches!(variant.constants.get(*i), Some(Constant::Int(_))) => {
                return None
            }
            LoadLocal(_)
            | Add
            | Sub
            | Mul
            | Div
            | Mod
            | LessThan
            | LessEqual
            | GreaterThan
            | GreaterEqual
            | Equal
            | NotEqual
            | TryStringAppendAssign(_, _)
                if !proof[pc] =>
            {
                return None
            }
            LoadVar(_)
            | LoadGlobal(_)
            | ReleaseRebindLocal(_, _)
            | Call(_)
            | TryAppendAssign(_, _) => return None,
            _ => {}
        }
    }
    Some((variant, Binding::Leaves(leaves), proof))
}

pub(super) fn callee(
    caller: &BytecodeChunk,
    call: usize,
    arity: usize,
) -> Option<(usize, &String)> {
    use OpCode::*;
    if !(1..=4).contains(&arity) {
        return None;
    }
    let code = &caller.instructions;
    let mut load = call.checked_sub(1)?;
    if let ReleaseRebindLocal(slot, count) = code[load] {
        if count != arity || !matches!(code.get(call + 1), Some(StoreLocal(s)) if *s == slot) {
            return None;
        }
        load = load.checked_sub(1)?;
        if let TryAppendAssign(MutationBinding::Local(s), end) = code[load] {
            if s != slot
                || arity != 2
                || end != call + 3
                || !matches!(code.get(call + 2), Some(Pop))
            {
                return None;
            }
            load = load.checked_sub(1)?;
        }
    }
    let (LoadVar(name) | LoadGlobal(name)) = &code[load] else { return None };
    if caller.local_names.contains(name) || caller.params.contains(name) {
        return None;
    }
    Some((load, name))
}

// Only a suffix of single-push arguments within this basic block is known.
// In particular a branch targeting the callable load can supply an entirely
// different stack. Keep every original argument evaluation and parameter
// store, substituting only reads inside the private expression. This lets
// division lowering see a literal without assuming anything about other calls.
fn literal_arguments(chunk: &BytecodeChunk, load: usize, arity: usize) -> [Option<usize>; 4] {
    use OpCode::*;
    let start = chunk
        .instructions
        .iter()
        .filter_map(|op| match op {
            Jump(pc)
            | JumpBack(pc)
            | JumpIfTrue(pc)
            | JumpIfFalse(pc)
            | TryAppendAssign(_, pc)
            | TryStringAppendAssign(_, pc)
                if *pc <= load =>
            {
                Some(*pc)
            }
            _ => None,
        })
        .max()
        .unwrap_or(0);
    let mut literals = [None; 4];
    for (arg, op) in (0..arity).rev().zip(chunk.instructions[start..load].iter().rev()) {
        match op {
            LoadConst(k) if matches!(chunk.constants.get(*k), Some(Constant::Int(_))) => {
                literals[arg] = Some(*k);
            }
            LoadLocal(_) => {}
            _ => break,
        }
    }
    literals
}

fn inline_expression(
    variant: &mut BytecodeChunk,
    leaf: &BytecodeChunk,
    literals: [Option<usize>; 4],
) -> Option<Vec<OpCode>> {
    use crate::bytecode::BytecodeBindingKind::Mutable;
    use OpCode::*;
    let arity = leaf.params.len();
    let base = variant.local_names.len();
    if leaf.local_names != leaf.params
        || leaf.call_metadata().requires_closure_vm
        || !leaf.exception_handlers.is_empty()
        || leaf.instructions.len() > 32
        || base + arity > 64
    {
        return None;
    }
    let body = leaf.instructions.strip_suffix(&[ReturnNone]).unwrap_or(&leaf.instructions);
    let expr = body.strip_suffix(&[Return])?;
    let mut expansion = Vec::new();
    for i in 0..arity {
        variant.local_names.push(format!("$inline_{}", base + i));
    }
    variant.local_binding_kinds.resize(base + arity, Mutable);
    variant.local_count = base + arity;
    for i in (0..arity).rev() {
        expansion.extend([DefineLocal(base + i), Pop]);
    }
    let mut used = 0;
    let mut depth = 0;
    for op in expr {
        expansion.push(match op {
            LoadLocal(i) if *i < arity => {
                used |= 1 << i;
                depth += 1;
                literals[*i].map_or(LoadLocal(base + i), LoadConst)
            }
            LoadConst(i) => {
                let Constant::Int(n) = leaf.constants.get(*i)? else { return None };
                depth += 1;
                LoadConst(variant.add_constant(Constant::Int(*n)))
            }
            Add | Sub | Mul | Div | Mod if depth >= 2 => {
                depth -= 1;
                op.clone()
            }
            Negate if depth > 0 => Negate,
            _ => return None,
        });
    }
    (depth == 1 && used == (1 << arity) - 1).then_some(expansion)
}

#[cfg(test)]
mod tests {
    use super::*;
    use OpCode::*;

    fn sample() -> (BytecodeChunk, BytecodeChunk) {
        let mut leaf = BytecodeChunk::new();
        leaf.name = Some("double".into());
        leaf.params.push("x".into());
        leaf.local_names = leaf.params.clone();
        leaf.instructions = vec![LoadLocal(0), LoadLocal(0), Add, Return, ReturnNone];
        let mut caller = BytecodeChunk::new();
        caller.params.push("n".into());
        caller.local_names = caller.params.clone();
        caller.constants = vec![Constant::Int(100)];
        caller.instructions = vec![
            LoadLocal(0),
            LoadConst(0),
            LessThan,
            JumpIfFalse(11),
            Pop,
            LoadLocal(0),
            LoadVar("double".into()),
            Call(1),
            StoreLocal(0),
            Pop,
            JumpBack(0),
            Pop,
            LoadLocal(0),
            Return,
        ];
        (caller, leaf)
    }

    fn environment(leaf: BytecodeChunk) -> Mutex<Environment> {
        let mut env = Environment::new();
        env.define(
            "double".into(),
            Value::BytecodeFunction {
                chunk: leaf,
                captured: Default::default(),
                captured_binding_kinds: Default::default(),
            },
        );
        Mutex::new(env)
    }

    #[test]
    fn replacing_a_closed_entry_also_replaces_its_provenance() {
        let (caller, leaf) = sample();
        let mut jit = JitCompiler::new().unwrap();
        let id = caller.code_identity();
        let entry = jit.compile_function(&caller, "caller").unwrap();
        jit.guarded_loops.insert(
            id,
            GuardedLoop { entry, binding: Binding::Builtins(Vec::new()), closed: true },
        );
        jit.register_guarded_loop(&caller, entry, &[]);
        assert!(!jit.guarded_loops[&id].closed);
        assert_eq!(jit.run_closed_loop(&caller, &[Value::Int(1)], &environment(leaf), 4), None);
    }

    #[test]
    fn rebase_only_private_code_and_guard_the_exact_leaf() {
        let (caller, leaf) = sample();
        let env = environment(leaf.clone());
        let (body, guard, _) = expand(&caller, &env).expect("eligible pure expression");
        assert_eq!(caller.instructions[3], JumpIfFalse(11));
        assert_eq!(body.instructions[3], JumpIfFalse(14));
        assert!(!body.instructions.iter().any(|op| matches!(op, Call(_))));
        assert!(guard.matches(&env.lock().unwrap()));
        let mut replacement = leaf;
        replacement.instructions[2] = Sub;
        assert!(!guard.matches(&environment(replacement).lock().unwrap()));
    }

    #[test]
    fn literal_arguments_stop_at_merges_and_computed_values() {
        let (mut caller, _) = sample();
        caller.instructions = vec![JumpIfFalse(2), LoadConst(0), LoadLocal(0), LoadConst(0)];
        assert_eq!(literal_arguments(&caller, 4, 3), [None, None, Some(0), None]);
        caller.instructions[0] = Jump(4);
        assert_eq!(literal_arguments(&caller, 4, 3), [None; 4]);
        caller.instructions[0] = JumpBack(0);
        caller.instructions[2] = Negate;
        assert_eq!(literal_arguments(&caller, 4, 2), [None, Some(0), None, None]);
    }

    #[test]
    fn substitute_only_proven_constant_divisors_in_the_private_body() {
        let (mut caller, mut leaf) = sample();
        leaf.params.push("d".into());
        leaf.local_names = leaf.params.clone();
        leaf.instructions = vec![LoadLocal(0), LoadLocal(1), Mod, Return];
        caller.instructions[3] = JumpIfFalse(12);
        caller.instructions[7] = Call(2);
        caller.instructions.insert(6, LoadConst(0));
        let env = environment(leaf);
        let (body, _, _) = expand(&caller, &env).unwrap();
        assert!(body.instructions.windows(2).any(|w| w == [LoadConst(0), Mod]));
        caller.instructions[6] = LoadLocal(0);
        let (body, _, _) = expand(&caller, &env).unwrap();
        assert!(body.instructions.windows(2).any(|w| w == [LoadLocal(2), Mod]));
    }

    #[test]
    fn reject_shadowing_effects_and_nonlocal_control() {
        let (caller, leaf) = sample();
        let env = environment(leaf.clone());
        let mut shadow = caller.clone();
        shadow.local_names.push("double".into());
        assert!(expand(&shadow, &env).is_none());
        let mut inward = caller.clone();
        inward.instructions[3] = JumpIfFalse(7);
        assert!(expand(&inward, &env).is_none());
        let mut handler = caller.clone();
        handler.exception_handlers.push(crate::bytecode::ExceptionHandler {
            try_start: 0,
            try_end: 10,
            catch_start: 11,
            exception_var: "e".into(),
        });
        assert!(expand(&handler, &env).is_none());
        for change in [
            |c: &mut BytecodeChunk| c.is_async = true,
            |c: &mut BytecodeChunk| c.is_generator = true,
            |c: &mut BytecodeChunk| c.upvalues.push("capture".into()),
            |c: &mut BytecodeChunk| c.instructions[2] = StoreGlobal("mutated".into()),
        ] {
            let mut changed = leaf.clone();
            change(&mut changed);
            assert!(expand(&caller, &environment(changed)).is_none());
        }
    }
}
