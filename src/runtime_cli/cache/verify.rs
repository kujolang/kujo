//! Check structural operands even in dead code, then propagate stack and scope
//! depths over reachable edges. Compiler changes outside this subset are misses.
use crate::bytecode::{BytecodeChunk, CaptureSource, Constant, MutationBinding, OpCode};

pub(super) fn valid(c: &BytecodeChunk, parent: Option<&BytecodeChunk>) -> bool {
    use OpCode::*;
    let code = &c.instructions;
    let captures = c.capture_sources.as_deref().unwrap_or_default();
    if code.is_empty()
        || c.local_count != c.local_binding_kinds.len()
        || c.params.len() > c.local_count
        || c.upvalues.len() != captures.len()
        || (parent.is_none() && (c.local_count != 0 || !captures.is_empty()))
    {
        return false;
    }
    for source in captures {
        match source {
            CaptureSource::Local(i) if parent.is_none_or(|p| *i >= p.local_count) => return false,
            CaptureSource::Upvalue(i) if parent.is_none_or(|p| *i >= p.upvalues.len()) => {
                return false
            }
            _ => {}
        }
    }
    for value in &c.constants {
        if let Constant::Function(child) = value {
            if !valid(child, Some(c)) {
                return false;
            }
        }
    }
    let binding_ok =
        |b: &MutationBinding| !matches!(b, MutationBinding::Local(i) if *i>=c.local_count);
    for (pc, op) in code.iter().enumerate() {
        let good = match op {
            LoadConst(i) => {
                matches!(c.constants.get(*i), Some(v) if !matches!(v,Constant::Function(_)))
            }
            MakeClosure(i) => matches!(c.constants.get(*i), Some(Constant::Function(_))),
            LoadCapture(i) | StoreCapture(i) => *i < captures.len(),
            LoadLocal(i) | DefineLocal(i) | StoreLocal(i) | AddInPlace(i) | ReleaseDeadLocal(i)
            | IndexGetInPlace(i) => *i < c.local_count,
            IndexSetInPlace(i) => *i < c.local_count && matches!(code.get(pc + 1), Some(Pop)),
            ReleaseRebindLocal(i, n) => {
                *i < c.local_count && matches!(code.get(pc+1),Some(Call(k)) if k==n)
            }
            Jump(i) | JumpBack(i) | JumpIfTrue(i) | JumpIfFalse(i) => *i < code.len(),
            TryAppendAssign(b, i) => binding_ok(b) && *i > pc && *i < code.len(),
            UpdateBindingPath(b, path) => binding_ok(b) && !path.is_empty(),
            Call(n) | MakeArray(n) => *n <= 65535,
            // Imports are resolved by the VM. No compiled module or resolution
            // decision is ever stored in an entry script.
            CallNative(n, k) => {
                matches!(
                    (n.as_str(), *k),
                    ("__vm_import_all", 1) | ("__vm_import_symbol" | "__vm_import_symbols", 2)
                )
            }
            _ => true,
        };
        if !good {
            return false;
        }
    }

    let mut seen = vec![None; code.len()];
    let mut pending = vec![(0usize, 0usize, 0usize)];
    while let Some((pc, depth, mut scopes)) = pending.pop() {
        if pc >= code.len() || depth > 65536 || scopes > 4096 {
            return false;
        }
        if let Some(previous) = seen[pc] {
            if previous != (depth, scopes) {
                return false;
            }
            continue;
        }
        seen[pc] = Some((depth, scopes));
        let (take, give) = match &code[pc] {
            LoadConst(_) | MakeClosure(_) | LoadVar(_) | LoadLocal(_) | LoadGlobal(_)
            | LoadCapture(_) => (0, 1),
            DefineLocal(_) | StoreLocal(_) | StoreVar(_) | StoreGlobal(_) | DefineGlobal(..)
            | StoreCapture(_) | AddInPlace(_) | IndexGetInPlace(_) | Negate | Not => (1, 1),
            Dup => (1, 2),
            Swap => (2, 2),
            Pop => (1, 0),
            Add | Sub | Mul | Div | Mod | Equal | NotEqual | LessThan | GreaterThan | LessEqual
            | GreaterEqual | And | Or | IndexGet | IndexSetInPlace(_) => (2, 1),
            IndexSet => (3, 1),
            Call(n) => (n + 1, 1),
            CallNative(_, n) | MakeArray(n) => (*n, 1),
            ReleaseRebindLocal(_, n) => (n + 1, n + 1),
            ReleaseDeadLocal(_) | Nop | EnsureMutableGlobalForMutation(_) => (0, 0),
            UpdateBindingPath(_, path) => (1 + path.iter().filter(|v| v.is_none()).count(), 1),
            TryAppendAssign(_, target) => {
                if depth < 3 {
                    return false;
                }
                pending.push((*target, depth - 3, scopes));
                (0, 0)
            }
            PushScope => {
                scopes += 1;
                (0, 0)
            }
            PopScope if scopes > 0 => {
                scopes -= 1;
                (0, 0)
            }
            Jump(i) | JumpBack(i) => {
                pending.push((*i, depth, scopes));
                continue;
            }
            JumpIfFalse(i) | JumpIfTrue(i) => {
                pending.push((*i, depth, scopes));
                (1, 1)
            }
            Return if depth == 1 => continue,
            ReturnNone if depth == 0 => continue,
            _ => return false,
        };
        if depth < take {
            return false;
        }
        pending.push((pc + 1, depth - take + give, scopes));
    }
    true
}
