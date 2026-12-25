//! Exact-arity, non-capturing scalar expressions need no local frame. The
//! caller retains the argument window until every instruction has succeeded.
//! A type miss, exceptional arithmetic or any effect restarts ordinary entry.
use super::*;

pub(super) fn evaluate(chunk: &BytecodeChunk, args: &[Value]) -> Option<i64> {
    use OpCode::*;
    if chunk.instructions.len() > 32 || args.len() > 4 || chunk.params.len() != args.len() {
        return None;
    }
    let code = chunk.instructions.strip_suffix(&[ReturnNone]).unwrap_or(&chunk.instructions);
    // A taken guard may return a pure expression even if later arms call
    // other functions. On a miss the caller still owns the complete frame.
    // Only inspect the first arm. Never jump over unexamined instructions.
    let expr = if let [LoadLocal(slot), LoadConst(index), cmp, JumpIfFalse(_), Pop, arm @ ..] = code
    {
        let Value::Int(x) = args.get(*slot)? else { return None };
        let Constant::Int(y) = chunk.constants.get(*index)? else { return None };
        let taken = match cmp {
            LessThan => x < y,
            LessEqual => x <= y,
            GreaterThan => x > y,
            GreaterEqual => x >= y,
            _ => return None,
        };
        if !taken {
            return None;
        }
        &arm[..arm.iter().position(|op| matches!(op, Return))?]
    } else {
        code.strip_suffix(&[Return])?
    };
    // A guard miss already declined this call. Only pay for the binding
    // proof if a candidate expression survived, before using any result.
    if chunk.call_metadata().requires_closure_vm
        || !chunk.exception_handlers.is_empty()
        || chunk.local_names != chunk.params
        || !chunk.parameter_bindings().iter().enumerate().all(|(i, b)| *b == (Some(i), false))
    {
        return None;
    }
    if let [LoadLocal(slot)] = expr {
        let Value::Int(n) = args.get(*slot)? else { return None };
        return Some(*n);
    }
    if let [LoadLocal(slot), LoadConst(index), op] = expr {
        let Value::Int(x) = args.get(*slot)? else { return None };
        let Constant::Int(y) = chunk.constants.get(*index)? else { return None };
        return match op {
            Add => x.checked_add(*y),
            Sub => x.checked_sub(*y),
            Mul => x.checked_mul(*y),
            Div => x.checked_div(*y),
            Mod => x.checked_rem(*y),
            _ => None,
        };
    }
    let mut stack = [0i64; 16];
    let mut depth = 0;
    for op in expr {
        let n = match op {
            LoadLocal(slot) => {
                let Value::Int(n) = args.get(*slot)? else { return None };
                *n
            }
            LoadConst(i) => {
                let Constant::Int(n) = chunk.constants.get(*i)? else { return None };
                *n
            }
            Negate if depth >= 1 => {
                depth -= 1;
                stack[depth].checked_neg()?
            }
            Add | Sub | Mul | Div | Mod if depth >= 2 => {
                depth -= 2;
                let (x, y) = (stack[depth], stack[depth + 1]);
                match op {
                    Add => x.checked_add(y),
                    Sub => x.checked_sub(y),
                    Mul => x.checked_mul(y),
                    Div => x.checked_div(y),
                    _ => x.checked_rem(y),
                }?
            }
            _ => return None,
        };
        *stack.get_mut(depth)? = n;
        depth += 1;
    }
    (depth == 1).then_some(stack[0])
}
