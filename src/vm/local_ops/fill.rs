//! Strength-reduce a private indexed fill without skipping any store.
//! The original loop test runs again after each bounded slice.
use super::{
    int, BytecodeBindingKind, BytecodeChunk, CallFrame, Compare, Constant, LocalOp, OpCode, Value,
};

pub(super) fn run(
    chunk: &BytecodeChunk,
    plan: &[LocalOp],
    pc: usize,
    f: &mut CallFrame,
) -> Option<()> {
    use OpCode::*;
    let (counter, limit) = match *plan.get(pc)? {
        LocalOp::CompareConst(i, n, Compare::Less, _) => (i, n),
        LocalOp::Compare(i, b, Compare::Less, _) if i != b => (i, int(f, b)?),
        _ => return None,
    };
    let [LoadLocal(source), rest @ ..] = chunk.instructions.get(pc + 5..)? else { return None };
    if *source != counter {
        return None;
    }
    // A local operand must be invariant throughout the slice.
    let operand = |op: &OpCode| match op {
        LoadConst(k) => match chunk.constants.get(*k)? {
            Constant::Int(n) => Some(*n),
            _ => None,
        },
        LoadLocal(s) if *s != counter => int(f, *s),
        _ => None,
    };
    let (scale, rest) = match rest {
        [m, Mul, tail @ ..] => (operand(m)?, tail),
        _ => (1, rest),
    };
    let (bias, rest) = match rest {
        [b, Add, tail @ ..] => (operand(b)?, tail),
        _ => (0, rest),
    };
    let [modulus, Mod, LoadLocal(index), IndexSetInPlace(array), Pop, LoadLocal(from), LoadConst(one), Add, StoreLocal(dest), Pop, JumpBack(back), ..] =
        rest
    else {
        return None;
    };
    if *index != counter
        || *from != counter
        || *dest != counter
        || *back != pc
        || f.local_slot_initialized.get(counter) != Some(&true)
        || f.local_slot_binding_kinds.get(counter) != Some(&BytecodeBindingKind::Mutable)
    {
        return None;
    }
    let modulus = operand(modulus)?;
    let start = int(f, counter)?;
    let Constant::Int(step) = chunk.constants.get(*one)? else { return None };
    if *step <= 0 || start < 0 || start >= limit {
        return None;
    }
    let count = ((limit - start - 1) / step + 1).min(65536);
    let end = start.checked_add(count.checked_mul(*step)?)?;
    // Nonnegative inputs make remainder agree with modular addition. Prove
    // both original arithmetic operations safe even at the last index.
    if scale < 0 || bias < 0 || !(1..=i64::from(u32::MAX) + 1).contains(&modulus) {
        return None;
    }
    let last = end - step;
    last.checked_mul(scale)?.checked_add(bias)?;
    if let Some(Value::Bytes(data)) = f.local_slots.get_mut(*array) {
        if modulus > 256
            || f.local_slot_binding_kinds.get(*array) != Some(&BytecodeBindingKind::Mutable)
            || f.local_slot_initialized.get(*array) != Some(&true)
            || super::measurement::is_enabled()
        {
            return None;
        }
        let last = usize::try_from(last).ok()?;
        let stride = usize::try_from(*step).ok()?;
        if last >= data.len() {
            return None;
        }
        let mut x = (start * scale + bias) % modulus;
        let delta = ((step % modulus) * (scale % modulus)) % modulus;
        for cell in std::sync::Arc::make_mut(data)[start as usize..=last].iter_mut().step_by(stride)
        {
            *cell = x as u8;
            x += delta;
            if x >= modulus {
                x -= modulus;
            }
        }
        f.local_slots[counter] = Value::Int(end);
        return Some(());
    }
    if *step != 1 {
        return None;
    }
    let cells =
        f.packed_mut(*array)?.get_mut(usize::try_from(start).ok()?..usize::try_from(end).ok()?)?;
    let mut x = (start * scale + bias) % modulus;
    let stride = scale % modulus;
    for cell in cells {
        *cell = x as u32;
        x += stride;
        if x >= modulus {
            x -= modulus;
        }
    }
    f.local_slots[counter] = Value::Int(end);
    Some(())
}

#[cfg(test)]
mod tests {
    use crate::{compiler::Compiler, interpreter::Value, lexer::tokenize, parser::Parser, vm::VM};
    #[test]
    fn byte_fill_preserves_gaps_snapshot_and_counter() {
        let source = r#"
            func fill() {
                mut data:=utf8_encode("abcdefghijkl")
                let alias:=data
                mut i:=1
                while i<12 {data[i]=(i*19+7)%64; i+=4}
                assert_equal(i,13)
                assert_equal(utf8_decode(alias),"abcdefghijkl")
                assert_equal([data[1],data[2],data[5],data[9]],[26,99,38,50])
            }
            fill()
        "#;
        let ast = Parser::new(tokenize(source).unwrap()).parse();
        VM::new_for_script().execute(Compiler::new().compile(&ast).unwrap()).unwrap();
    }

    fn run(expr: &str) -> Result<Value, String> {
        let src = format!(
            r#"
            func build(n, scale, bias, m) {{
                mut a := range(0, 70000)
                mut i := 9
                while i < n {{
                    a[i] = {expr}
                    i += 1
                }}
                return [a[8], a[9], a[65545], a[69999], i, sum(a)]
            }}
            return build(70000, 319, 712, 257)
        "#
        );
        let ast = Parser::new(tokenize(&src).unwrap()).parse();
        VM::new_for_script().execute(Compiler::new().compile(&ast).unwrap())
    }
    #[test]
    fn modular_fills_keep_boundaries_and_invariant_operands() {
        for expr in [
            "(i*scale+bias)%m",
            "(i*19+8)%256",
            "(i+bias)%m",
            "i%1",
            "(i*scale)%m",
            "(i*2+i)%m",
            "(i*2+bias)%i",
            "(i*3+1)%4294967296",
        ] {
            let actual = run(expr).unwrap();
            let scalar = run(&format!("({expr}) + 0")).unwrap();
            assert!(Value::equals(&actual, &scalar), "{expr}");
        }
    }
    #[test]
    fn modular_fills_preserve_diagnostics() {
        for expr in ["(i*92233720368547758+1)%7", "(i*2+9223372036854775700)%17", "i%0"] {
            assert_eq!(run(expr).unwrap_err(), run(&format!("({expr})+0")).unwrap_err());
        }
    }
}
