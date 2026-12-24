//! Private, non-escaping local arrays. A packed slot has one authoritative
//! buffer in the frame. Its ordinary slot is Null so speculative operations
//! requiring an array miss. No packed value crosses a language boundary.
use super::{BytecodeChunk, CallFrame, OpCode, Value, VM};

#[derive(Clone, Default, Debug)]
pub(super) struct Packed(Vec<Option<Vec<u32>>>);

impl Packed {
    #[inline]
    pub(super) fn get(&self, slot: usize) -> Option<&[u32]> {
        self.0.get(slot)?.as_deref()
    }

    pub(super) fn three(&mut self, slots: [usize; 3]) -> Option<(&[u32], &mut [u32], &mut [u32])> {
        let [Some(a), Some(b), Some(c)] = self.0.get_disjoint_mut(slots).ok()? else { return None };
        Some((a, b, c))
    }
}

// Only permit bytecode where all observations of the slot are accounted
// for. In particular, reject closures, path updates, reassignment, implicit
// binding access and any future opcodes until reviewed.
fn eligible(chunk: &BytecodeChunk, slot: usize) -> bool {
    use OpCode::*;
    if chunk.is_generator || chunk.is_async || chunk.instructions.len() > 16384 {
        return false;
    }
    let mut indexed = false;
    let code = &chunk.instructions;
    for (pc, op) in code.iter().enumerate() {
        match op {
            DefineLocal(s) if *s == slot => {
                if pc == 0 || !matches!(code[pc - 1], Call(_) | MakeArray(_)) {
                    return false;
                }
            }
            StoreLocal(s) if *s == slot => return false,
            LoadLocal(s) if *s == slot => {
                let pair = matches!(code[pc..], [LoadLocal(_), LoadLocal(_), Equal | NotEqual, ..])
                    || (pc > 0
                        && matches!(
                            code[pc - 1..],
                            [LoadLocal(_), LoadLocal(_), Equal | NotEqual, ..]
                        ));
                if !pair && !matches!(code.get(pc + 1), Some(Return)) {
                    return false;
                }
            }
            IndexGetInPlace(s) | IndexSetInPlace(s) => indexed |= *s == slot,
            LoadConst(_) | LoadLocal(_) | LoadVar(_) | LoadGlobal(_) | DefineLocal(_)
            | StoreLocal(_) | Pop | Add | Sub | Mul | Div | Mod | Negate | Equal | NotEqual
            | LessThan | LessEqual | GreaterThan | GreaterEqual | Not | Jump(_)
            | JumpIfFalse(_) | JumpIfTrue(_) | JumpBack(_) | Call(_) | MakeArray(_) | Return
            | ReturnNone | BeginTry(_) | EndTry | BeginCatch(_) | EndCatch | Throw => {}
            _ => return false,
        }
    }
    indexed
}

impl CallFrame {
    pub(super) fn packed_mut(&mut self, slot: usize) -> Option<&mut [u32]> {
        if self.local_slot_binding_kinds.get(slot) != Some(&super::BytecodeBindingKind::Mutable) {
            return None;
        }
        self.packed.0.get_mut(slot)?.as_deref_mut()
    }

    pub(super) fn pack_local(&mut self, chunk: &BytecodeChunk, slot: usize) {
        if let Some(old) = self.packed.0.get_mut(slot) {
            *old = None;
        }
        let Value::Array(values) = &self.local_slots[slot] else { return };
        if values.len() < 256 || !eligible(chunk, slot) {
            return;
        }
        let mut data = Vec::new();
        if data.try_reserve_exact(values.len()).is_err() {
            return;
        }
        for value in values.iter() {
            let Value::Int(x) = value else { return };
            let Ok(x) = u32::try_from(*x) else { return };
            data.push(x);
        }
        if self.packed.0.is_empty() {
            self.packed.0.resize_with(self.local_slots.len(), || None);
        }
        self.packed.0[slot] = Some(data);
        self.local_slots[slot] = Value::Null;
    }

    pub(super) fn materialize(&mut self, slot: usize) {
        if let Some(data) = self.packed.0.get_mut(slot).and_then(Option::take) {
            self.local_slots[slot] =
                Value::array(data.into_iter().map(|n| Value::Int(n.into())).collect());
        }
    }

    #[inline]
    pub(super) fn read_index(&mut self, slot: usize, index: &Value) -> Result<Value, String> {
        if let Some(items) = self.packed.get(slot) {
            if let Value::Int(i) = index {
                let pos = if *i < 0 { items.len() as i64 + *i } else { *i };
                if let Some(x) = items.get(pos as usize) {
                    return Ok(Value::Int((*x).into()));
                }
            }
            self.materialize(slot);
        }
        VM::get_indexed_value(
            self.local_slots.get(slot).ok_or_else(|| format!("Invalid local slot: {}", slot))?,
            index,
        )
    }

    #[inline]
    pub(super) fn write_index(
        &mut self,
        slot: usize,
        index: Value,
        value: Value,
    ) -> Result<(), String> {
        if let Some(Some(items)) = self.packed.0.get_mut(slot) {
            if let (Value::Int(i), Value::Int(n)) = (&index, &value) {
                let pos = if *i < 0 { items.len() as i64 + *i } else { *i };
                if let (Some(cell), Ok(x)) = (items.get_mut(pos as usize), u32::try_from(*n)) {
                    *cell = x;
                    return Ok(());
                }
            }
            self.materialize(slot);
        }
        VM::set_indexed_value(
            self.local_slots
                .get_mut(slot)
                .ok_or_else(|| format!("Invalid local slot: {}", slot))?,
            index,
            value,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::BytecodeBindingKind;

    #[test]
    fn private_buffers_materialize_before_incompatible_writes() {
        use OpCode::*;
        let mut chunk = BytecodeChunk::new();
        chunk.instructions =
            vec![Call(2), DefineLocal(0), Pop, LoadConst(0), IndexGetInPlace(0), Return];
        let values = Value::array((0..512).map(Value::Int).collect());
        let mut frame = CallFrame {
            return_ip: 0,
            stack_offset: 0,
            locals: Default::default(),
            locals_binding_kinds: Default::default(),
            local_slots: vec![values.clone()],
            local_slot_binding_kinds: vec![BytecodeBindingKind::Mutable],
            local_slot_initialized: vec![true],
            packed: Default::default(),
            captured: Default::default(),
            captured_binding_kinds: Default::default(),
            captured_slots: vec![],
            prev_chunk: None,
        };
        frame.pack_local(&chunk, 0);
        assert_eq!(frame.packed.get(0).unwrap().len(), 512);
        frame.write_index(0, Value::Int(-1), Value::Int(4000000000)).unwrap();
        assert!(matches!(frame.read_index(0, &Value::Int(511)), Ok(Value::Int(4000000000))));
        assert!(matches!(VM::get_indexed_value(&values, &Value::Int(-1)), Ok(Value::Int(511))));
        frame.write_index(0, Value::Int(4), Value::Bool(true)).unwrap();
        assert!(frame.packed.get(0).is_none());
        assert!(matches!(frame.read_index(0, &Value::Int(-1)), Ok(Value::Int(4000000000))));
        assert!(matches!(frame.read_index(0, &Value::Int(4)), Ok(Value::Bool(true))));
        frame.pack_local(&chunk, 0);
        assert!(frame.packed.get(0).is_none());
        frame.local_slots[0] = values;
        chunk.instructions.push(MakeClosure(1));
        frame.pack_local(&chunk, 0);
        assert!(frame.packed.get(0).is_none());
    }
}
