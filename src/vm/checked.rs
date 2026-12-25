//! Checked bytecode entry points. All execution stays in the VM.
use super::{BytecodeChunk, Constant, DispatchEntry, OpCode, RuntimeCapabilityPolicy, Value, VM};

fn check_operands(chunk: &BytecodeChunk) -> Result<(), String> {
    use OpCode::*;
    if chunk.instructions.is_empty() {
        return Err("Empty bytecode".into());
    }
    for (pc, op) in chunk.instructions.iter().enumerate() {
        let invalid = match op {
            LoadConst(i) => *i >= chunk.constants.len(),
            LoadLocal(i)
            | StoreLocal(i)
            | DefineLocal(i)
            | FieldGetLocal(i, _)
            | IndexGetInPlace(i) => *i >= chunk.local_count,
            Jump(i) | JumpBack(i) | JumpIfFalse(i) | JumpIfTrue(i) => *i > chunk.instructions.len(),
            _ => false,
        };
        if invalid {
            return Err(format!("Invalid bytecode operand at instruction {pc}: {op:?}"));
        }
    }
    Ok(())
}

impl VM {
    /// Check common operands and populate the immutable frame and dispatch
    /// metadata used by subsequent bytecode calls. No native code is emitted.
    /// Closures, asynchronous functions and generators use the full VM bridge.
    pub fn prepare_bytecode_function(&mut self, function: &Value) -> Result<bool, String> {
        let Value::BytecodeFunction { chunk, .. } = function else {
            return Ok(false);
        };
        if Self::requires_closure_vm(chunk) || chunk.call_metadata().has_map_fusion {
            return Ok(false);
        }
        check_operands(chunk)?;
        for (slot, _) in chunk.parameter_bindings() {
            if slot.is_some_and(|index| index >= chunk.local_count) {
                return Err("Parameter outside local frame".into());
            }
        }
        chunk.local_ops();
        Ok(true)
    }
}

/// An immutable scalar program. The plan shares the original instruction
/// storage and remains valid if its source is dropped or subsequently edited.
#[derive(Clone, Debug)]
pub struct SlotPlan {
    chunk: BytecodeChunk,
    offset: usize,
}

impl SlotPlan {
    pub(crate) fn new(source: &BytecodeChunk, offset: usize) -> Result<Self, String> {
        use OpCode::*;
        if offset >= source.instructions.len() || VM::requires_closure_vm(source) {
            return Err("Invalid detached bytecode entry".into());
        }
        let mut chunk = source.clone();
        // Older externally assembled programs only supplied slot names.
        if chunk.local_count == 0 && !chunk.local_names.is_empty() {
            chunk.local_count = chunk.local_names.len();
        }
        check_operands(&chunk)?;
        for (pc, op) in chunk.instructions.iter().enumerate() {
            match op {
                LoadConst(i)
                    if matches!(
                        chunk.constants[*i],
                        Constant::Int(_) | Constant::Float(_) | Constant::None | Constant::Bool(_)
                    ) => {}
                LoadLocal(_) | StoreLocal(_) | DefineLocal(_) | Pop | Dup | Swap | Add | Sub
                | Mul | Div | Mod | Negate | Not | And | Or | LessThan | LessEqual
                | GreaterThan | GreaterEqual | Equal | NotEqual | Jump(_) | JumpBack(_)
                | JumpIfFalse(_) | JumpIfTrue(_) | Return | ReturnNone => {}
                _ => return Err(format!("Unsupported detached instruction {pc}: {op:?}")),
            }
        }
        Ok(Self { chunk, offset })
    }

    pub(crate) fn run(&self, slots: &mut [Value]) -> Result<Value, String> {
        let slots = slots.get_mut(..self.chunk.local_count).ok_or("Missing local slots")?;
        if slots.iter().any(|v| crate::native_scalar::encode(v).is_none()) {
            return Err("Detached bytecode requires scalar locals".into());
        }
        let mut vm = VM::new_for_script();
        vm.set_capability_policy(RuntimeCapabilityPolicy::restricted());
        let function = Value::BytecodeFunction {
            chunk: self.chunk.clone(),
            captured: Default::default(),
            captured_binding_kinds: Default::default(),
        };
        vm.call_bytecode_function(function, vec![], vec![])?;
        let frame = vm.call_frames.last_mut().ok_or("Missing detached call frame")?;
        frame.local_slots.clone_from_slice(slots);
        frame.local_slot_initialized.fill(true);
        vm.ip = self.offset;
        vm.skip_execute_reset_once = true;
        let result = stacker::maybe_grow(512 * 1024, 2 * 1024 * 1024, || {
            vm.execute_dispatch(self.chunk.clone(), DispatchEntry::DetachedSlots)
        });
        // A checked failure must publish earlier writes without replaying them.
        slots.clone_from_slice(&vm.call_frames[0].local_slots);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preparation_checks_operands_again_after_an_edit() {
        let mut vm = VM::new();
        assert!(!vm.prepare_bytecode_function(&Value::Null).unwrap());
        let mut chunk = BytecodeChunk::new();
        chunk.emit(OpCode::ReturnNone);
        let mut function = Value::BytecodeFunction {
            chunk,
            captured: Default::default(),
            captured_binding_kinds: Default::default(),
        };
        assert!(vm.prepare_bytecode_function(&function).unwrap());
        let Value::BytecodeFunction { chunk, .. } = &mut function else { unreachable!() };
        chunk.instructions[0] = OpCode::LoadConst(0);
        assert!(vm.prepare_bytecode_function(&function).is_err());
        assert_eq!(vm.jit_stats().compiled_functions, 0);
    }

    #[test]
    fn detached_entry_owns_code_and_rejects_effects() {
        let mut chunk = BytecodeChunk::new();
        chunk.emit(OpCode::Pop);
        chunk.constants.push(Constant::Int(42));
        chunk.emit(OpCode::LoadConst(0));
        chunk.emit(OpCode::Return);
        let plan = SlotPlan::new(&chunk, 1).unwrap();
        chunk.instructions[1] = OpCode::CallNative("print".into(), 1);
        assert!(SlotPlan::new(&chunk, 1).is_err());
        assert!(matches!(plan.run(&mut []), Ok(Value::Int(42))));
    }
}
