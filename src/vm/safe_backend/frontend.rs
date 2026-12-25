//! Shared bytecode proof for pure integer recursion.
use super::{BytecodeChunk, Constant, OpCode, Value};
type Globals = std::sync::Mutex<crate::interpreter::Environment>;
#[cfg(feature = "runtime-jit")]
pub(crate) use cranelift::prelude::IntCC;
#[cfg(not(feature = "runtime-jit"))]
#[derive(Clone, Copy)]
pub(crate) enum IntCC {
    SignedLessThan,
    SignedLessThanOrEqual,
    SignedGreaterThan,
    SignedGreaterThanOrEqual,
    Equal,
    NotEqual,
}

#[derive(Clone, Copy)]
pub(crate) enum Step {
    Argument,
    Second,
    Constant(i64),
    Add,
    Sub,
    Mul,
    Recur,
    Branch(IntCC),
    Return,
}

// Recognize a sequence of early returns followed by a terminal expression.
// Accept only single-entry arms and empty stacks at joins. In particular,
// a name load is legal only as the immediate callee of an existing direct
// self call. No values can escape, alias, change kind or observe a frame.
pub(crate) fn analyze(chunk: &BytecodeChunk, name: &str) -> Option<Vec<Step>> {
    use OpCode::*;
    if !(1..=2).contains(&chunk.params.len())
        || chunk.params.iter().any(|param| param == name)
        || !chunk.local_names.starts_with(&chunk.params)
        || chunk.name.as_deref() != Some(name)
        || chunk.lexical_self.is_some()
        || chunk.is_generator
        || chunk.is_async
        || !chunk.upvalues.is_empty()
        || chunk.instructions.len() > 128
    {
        return None;
    }
    let code = chunk.instructions.strip_suffix(&[ReturnNone]).unwrap_or(&chunk.instructions);
    let mut steps = Vec::new();
    let mut pc = 0;
    let mut depth = 0usize;
    let mut otherwise = None;
    let mut calls = 0;
    while let Some(op) = code.get(pc) {
        let step = match op {
            LoadLocal(0) => {
                depth += 1;
                Step::Argument
            }
            LoadLocal(1) if chunk.params.len() == 2 => {
                depth += 1;
                Step::Second
            }
            LoadConst(index) => {
                let Constant::Int(value) = chunk.constants.get(*index)? else { return None };
                depth += 1;
                Step::Constant(*value)
            }
            Add | Sub | Mul if depth >= 2 => {
                depth -= 1;
                match op {
                    Add => Step::Add,
                    Sub => Step::Sub,
                    _ => Step::Mul,
                }
            }
            LoadVar(target)
                if target == name
                    && depth >= chunk.params.len()
                    && matches!(code.get(pc + 1), Some(Call(n)) if *n == chunk.params.len()) =>
            {
                pc += 1;
                calls += 1;
                depth -= chunk.params.len() - 1;
                Step::Recur
            }
            LessThan | LessEqual | GreaterThan | GreaterEqual | Equal | NotEqual
                if depth == 2 && otherwise.is_none() =>
            {
                let JumpIfFalse(dest) = code.get(pc + 1)? else { return None };
                if *dest <= pc + 3
                    || !matches!(code.get(*dest), Some(Pop))
                    || !matches!(code.get(pc + 2), Some(Pop))
                {
                    return None;
                }
                otherwise = Some(*dest);
                pc += 2;
                depth = 0;
                Step::Branch(match op {
                    LessThan => IntCC::SignedLessThan,
                    LessEqual => IntCC::SignedLessThanOrEqual,
                    GreaterThan => IntCC::SignedGreaterThan,
                    GreaterEqual => IntCC::SignedGreaterThanOrEqual,
                    Equal => IntCC::Equal,
                    _ => IntCC::NotEqual,
                })
            }
            Return if depth == 1 => {
                depth = 0;
                if let Some(dest) = otherwise.take() {
                    // An if without else still emits an unreachable jump after
                    // its returning arm. Accept only the canonical skip target.
                    if dest == pc + 2
                        && matches!(code.get(pc + 1), Some(Jump(end)) if *end == dest + 1)
                    {
                        pc += 1;
                    }
                    if dest != pc + 1 {
                        return None;
                    }
                    pc += 1;
                } else if pc + 1 != code.len() {
                    return None;
                }
                Step::Return
            }
            _ => return None,
        };
        steps.push(step);
        pc += 1;
    }
    (calls > 0 && otherwise.is_none() && matches!(steps.last(), Some(Step::Return)))
        .then_some(steps)
}

pub(crate) fn same_binding(chunk: &BytecodeChunk, globals: &Globals) -> bool {
    let Some(name) = chunk.name.as_ref() else { return false };
    let Ok(env) = globals.lock() else { return false };
    !env.has_live_capture()
        && !env.pending_visible(name)
        && matches!(env.scopes.first().and_then(|scope|scope.get(name)),
        Some(Value::BytecodeFunction{chunk: current, captured,..}) if captured.is_empty() && current.code_identity()==chunk.code_identity())
        && !env.scopes.iter().skip(1).any(|scope| scope.contains_key(name))
}

// Both the Rust worker and generated worker require a pure, closed body.
// A separate live binding check is mandatory on every dispatch.
pub(crate) fn private_steps(chunk: &BytecodeChunk, name: &str) -> Option<Vec<Step>> {
    if chunk.call_metadata().has_loop
        || name.contains('.')
        || chunk.call_metadata().requires_closure_vm
        || !chunk.exception_handlers.is_empty()
        || chunk.parameter_bindings().len() != chunk.params.len()
        || chunk.parameter_bindings().iter().enumerate().any(|(i, b)| *b != (Some(i), false))
    {
        return None;
    }
    analyze(chunk, name)
}
