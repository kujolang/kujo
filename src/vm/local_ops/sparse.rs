//! Execute bounded runs of a single dictionary operation. No loop-local
//! escapes between iterations. A rejected iteration resumes at its test.
use super::{int, Builtins, BytecodeBindingKind, CallFrame, Globals, LocalOp, Value};
use std::sync::Arc;

// Keys repeat no sooner than modulus / gcd(multiplier, modulus)
// iterations apart. Equal signed remainders also imply equal residues.
// Reserve only a proven lower bound on final size, even for overwrites.
fn distinct_prefix(count: u64, transform: Option<(i64, i64)>) -> usize {
    let count = count.min(1 << 20);
    let Some((scale, modulus)) = transform else { return count as usize };
    let (mut a, mut b) = (modulus as u64, scale.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    count.min(modulus as u64 / a) as usize
}

pub(super) fn span(
    plan: &[LocalOp],
    pc: usize,
    f: &mut CallFrame,
    globals: &mut Globals,
    interpreter: &mut Option<Globals>,
) -> Option<()> {
    use LocalOp::*;
    let (i, limit, bound) = match *plan.get(pc)? {
        CompareConst(i, n, super::Compare::Less, _) => (i, n, None),
        Compare(i, b, super::Compare::Less, _) if i != b => (i, int(f, b)?, Some(b)),
        _ => return None,
    };
    let mutable = |slot: usize| {
        f.local_slot_initialized.get(slot) == Some(&true)
            && f.local_slot_binding_kinds.get(slot) == Some(&BytecodeBindingKind::Mutable)
    };
    let start = int(f, i)?;
    let end = limit.min(start.saturating_add(65536));
    if start >= end || !mutable(i) {
        return None;
    }
    let (key, body, transform) = match *plan.get(pc + 5)? {
        MulMod(source, m, d, k, true)
            if source == i
                && k != i
                && Some(k) != bound
                && int(f, k).is_some()
                && f.packed.get(k).is_none()
                && d > 0 =>
        {
            start.checked_mul(m)?;
            (end - 1).checked_mul(m)?;
            (k, pc + 12, Some((m, d)))
        }
        _ => (i, pc + 5, None),
    };
    let key_at = |n: i64| match transform {
        Some((m, d)) => (n * m) % d,
        None => n,
    };
    let tail = |pos: usize| {
        matches!(plan.get(pos),Some(Update(s,1,false)) if *s==i)
            && matches!(plan.get(pos.saturating_add(5)),Some(Jump(back)) if *back==pc)
    };
    let independent = |s| s != i && s != key && Some(s) != bound;
    let mut stop = end;
    match *plan.get(body)? {
        MapWrite { map, key: k, input, scale, bias, width }
            if k == key && input == i && mutable(map) && tail(body + usize::from(width)) =>
        {
            // Both the product and the sum are monotone, including negative scales.
            for n in [start, end - 1] {
                n.checked_mul(scale)?.checked_add(bias)?;
            }
            let Value::IntDict(dict) = f.local_slots.get_mut(map)? else { return None };
            let table = Arc::make_mut(dict);
            // Look ahead only when arithmetic remains valid to the end.
            let last = limit - 1;
            if table.len() < (1 << 20)
                && last.checked_mul(scale).and_then(|x| x.checked_add(bias)).is_some()
                && transform.is_none_or(|(m, _)| last.checked_mul(m).is_some())
            {
                let min_size = distinct_prefix(limit.abs_diff(start), transform);
                if min_size > table.len() {
                    table.reserve(min_size - table.len());
                }
            }
            for n in start..end {
                table.insert_int(key_at(n), n * scale + bias);
            }
        }
        Accumulate { dest, array, index, offset: 0, subtract, width }
            if index == key
                && independent(dest)
                && mutable(dest)
                && tail(body + usize::from(width)) =>
        {
            let mut sum = int(f, dest)?;
            let Value::IntDict(dict) = f.local_slots.get(array)? else { return None };
            for n in start..end {
                let next = dict.get_int(&key_at(n)).and_then(|v| {
                    if subtract {
                        sum.checked_sub(v)
                    } else {
                        sum.checked_add(v)
                    }
                });
                let Some(next) = next else {
                    stop = n;
                    break;
                };
                sum = next;
            }
            if stop == start {
                return None;
            }
            f.local_slots[dest] = Value::Int(sum);
        }
        Remove(map, k, pair, next)
            if k == key && independent(pair) && mutable(map) && tail(next) =>
        {
            // Repeated name resolution may only be skipped for private globals.
            let mut builtins = Builtins::default();
            if !builtins.resolve(f, globals, interpreter, "remove")
                || !builtins.remove
                || !matches!(f.local_slots.get(map), Some(Value::IntDict(_)))
                || f.packed.get(pair).is_some()
            {
                return None;
            }
            let initialized = f.local_slot_initialized.get_mut(pair)?;
            // The only reference to the fresh pair in this loop is the
            // immediate dictionary rebind. Publish the final pair at exit.
            *f.local_slots.get_mut(pair)? = Value::Null;
            let Value::IntDict(dict) = &mut f.local_slots[map] else { unreachable!() };
            let table = Arc::make_mut(dict);
            for n in start..end - 1 {
                table.discard(&key_at(n));
            }
            let last = table.remove(&key_at(end - 1)).unwrap_or(Value::Int(0));
            f.local_slots[pair] = Value::array(vec![Value::IntDict(dict.clone()), last]);
            *initialized = true;
        }
        _ => return None,
    }
    if key != i {
        f.local_slots[key] = Value::Int(key_at(stop - 1));
    }
    f.local_slots[i] = Value::Int(stop);
    Some(())
}

#[cfg(test)]
mod tests {
    use crate::{compiler::Compiler, interpreter::Value, lexer::tokenize, parser::Parser, vm::VM};

    #[test]
    fn reservations_are_bounded_by_distinct_keys() {
        use super::distinct_prefix;
        assert_eq!(distinct_prefix(1000, Some((0, 17))), 1);
        assert_eq!(distinct_prefix(1000, Some((-6, 16))), 8);
        assert_eq!(distinct_prefix(20, Some((11, 97))), 20);
        assert_eq!(distinct_prefix(u64::MAX, Some((i64::MIN, 128))), 1);
        assert_eq!(distinct_prefix(u64::MAX, None), 1 << 20);
    }

    #[test]
    fn counted_map_loops_preserve_shared_snapshots_and_partial_last_spans() {
        let code = r#"
            func exercise(n) {
                mut dict := {}
                dict[-1] = 99
                mut i := 0
                while i < n {
                    let k := (i * 3) % 100003
                    dict[k] = i * 2 + 1
                    i += 1
                }
                let saved := dict
                mut sum := 0
                i = 0
                while i < n {
                    let k := (i * 3) % 100003
                    sum += dict[k]
                    i += 1
                }
                i = 0
                while i < n {
                    let k := (i * 3) % 100003
                    let p := remove(dict, k)
                    dict = p[0]
                    i += 1
                }
                return [i, sum, len(dict), dict[-1], len(saved), saved[3]]
            }
            return exercise(70000)
        "#;
        let ast = Parser::new(tokenize(code).unwrap()).parse();
        let actual = VM::new_for_script().execute(Compiler::new().compile(&ast).unwrap()).unwrap();
        let expected = Value::array(
            [70000, 4900000000, 1, 99, 70001, 3].into_iter().map(Value::Int).collect(),
        );
        assert!(Value::equals(&actual, &expected));
    }
}
