//! Precompiled additive recursion over a strictly decreasing integer.
//! Every guest child is evaluated. Prove depth and overflow bounds before
//! entering, so a refusal never has to replay part of a large call tree.
use super::{private_steps, BytecodeChunk, IntCC, Step, Value};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy)]
pub(in crate::jit) struct Plan {
    // Nonterminal arguments are at least this large.
    start: i64,
    left: i64,
    right: i64,
    leaf: Leaf,
}

#[derive(Clone, Copy)]
enum Leaf {
    Argument,
    Literal(i64),
    // Values at start - 2 and start - 1 respectively.
    Pair(i64, i64),
    // Return the second argument, updated independently on each edge.
    Accumulator(i64, i64),
}

pub(in crate::jit) fn plan(chunk: &BytecodeChunk) -> Option<Plan> {
    let steps = private_steps(chunk, chunk.name.as_deref()?)?;
    recognize(&steps, chunk.params.len())
}

fn recognize(steps: &[Step], arity: usize) -> Option<Plan> {
    use Step::*;
    let (start, terminal, tail) = match steps {
        [Argument, Constant(a), Branch(IntCC::Equal), Constant(x), Return, Argument, Constant(b), Branch(IntCC::Equal), Constant(y), Return, tail @ ..]
            if a.abs_diff(*b) == 1 && arity == 1 =>
        {
            let pair = if a < b { Leaf::Pair(*x, *y) } else { Leaf::Pair(*y, *x) };
            ((*a).max(*b).checked_add(1)?, pair, tail)
        }
        [Argument, Constant(bound), Branch(cc), result, Return, tail @ ..] => {
            let start = match cc {
                IntCC::SignedLessThan => *bound,
                IntCC::SignedLessThanOrEqual => bound.checked_add(1)?,
                _ => return None,
            };
            let terminal = match result {
                Argument if arity == 1 => Leaf::Argument,
                Constant(x) if arity == 1 => Leaf::Literal(*x),
                Second if arity == 2 => Leaf::Accumulator(0, 0),
                _ => return None,
            };
            (start, terminal, tail)
        }
        _ => return None,
    };
    let (left, right, leaf) = match tail {
        [Argument, Constant(a), Sub, Recur, Argument, Constant(b), Sub, Recur, Add, Return]
            if arity == 1 =>
        {
            (*a, *b, terminal)
        }
        [Argument, Constant(a), Sub, Second, Constant(x), op_x, Recur, Argument, Constant(b), Sub, Second, Constant(y), op_y, Recur, Add, Return]
            if arity == 2 && a == b =>
        {
            let delta = |v: i64, op: &Step| match op {
                Add => Some(v),
                Sub => v.checked_neg(),
                _ => None,
            };
            (*a, *b, Leaf::Accumulator(delta(*x, op_x)?, delta(*y, op_y)?))
        }
        _ => return None,
    };
    if left <= 0 || right <= 0 || (matches!(leaf, Leaf::Pair(..)) && left.max(right) > 2) {
        return None;
    }
    // No decrement can underflow, even on the final edge.
    start.checked_sub(left.max(right))?;
    Some(Plan { start, left, right, leaf })
}

pub(in crate::jit) fn run(
    plan: &Plan,
    args: &[Value],
    remaining: usize,
    cancel: Option<&AtomicBool>,
) -> Option<i64> {
    // Task calls retain their pollable execution path.
    if cancel.is_some() || remaining == 0 {
        return None;
    }
    let (n, seed) = match (plan.leaf, args) {
        (Leaf::Accumulator(..), [Value::Int(n), Value::Int(seed)]) => (*n, *seed),
        (Leaf::Accumulator(..), _) => return None,
        (_, [Value::Int(n)]) => (*n, 0),
        _ => return None,
    };
    plan.evaluate(n, seed, remaining)
}

impl Plan {
    fn evaluate(self, n: i64, seed: i64, remaining: usize) -> Option<i64> {
        let Self { start, left, right, leaf } = self;
        if n < start {
            return match leaf {
                Leaf::Argument => Some(n),
                Leaf::Literal(x) => Some(x),
                Leaf::Pair(_, y) if n == start - 1 => Some(y),
                Leaf::Pair(x, _) if n == start - 2 => Some(x),
                Leaf::Pair(..) => None,
                Leaf::Accumulator(..) => Some(seed),
            };
        }
        // The longest path always takes the smaller positive decrement.
        // Count the root and terminal child against the same VM budget.
        let edges = (n.abs_diff(start) / left.min(right) as u64).checked_add(1)?;
        if edges >= remaining as u64 || edges >= 63 {
            return None;
        }
        // Each partial sum covers at most 2^edges leaves. Bound their
        // absolute values so every addition in the worker is representable.
        let limit = (i64::MAX >> edges) as u64;
        match leaf {
            Leaf::Argument => {
                if (start - left.max(right)).unsigned_abs().max((start - 1).unsigned_abs()) > limit
                {
                    return None;
                }
                Some(reduce(n, start, left, right, |v| v))
            }
            Leaf::Literal(x) if x.unsigned_abs() <= limit => {
                Some(reduce(n, start, left, right, |_| x))
            }
            Leaf::Pair(x, y) if x.unsigned_abs().max(y.unsigned_abs()) <= limit => {
                // Fold the first nonterminal only after proving the original
                // logical depth and every original sum. With a unit edge and
                // steps <= 2, a parent above start can reach only start or
                // start-1 at the new boundary. Preserve the order of both
                // children. No table or additional call state is retained.
                if left == 1 || right == 1 {
                    let terminal = |d| if d == 1 { y } else { x };
                    let first = terminal(left) + terminal(right);
                    if n == start {
                        return Some(first);
                    }
                    // n > start proves start + 1 is representable.
                    return Some(reduce(n, start + 1, left, right, |v| {
                        if v == start {
                            first
                        } else {
                            y
                        }
                    }));
                }
                // Adjacent terminals and steps of at most two guarantee
                // that no child can cross below the lower terminal.
                Some(reduce(n, start, left, right, |v| if v == start - 1 { y } else { x }))
            }
            Leaf::Accumulator(x, y) => {
                let change = x.unsigned_abs().max(y.unsigned_abs()).checked_mul(edges)?;
                if seed.unsigned_abs().checked_add(change)? > limit {
                    return None;
                }
                // Equal decrements make the remaining height independent
                // of the selected child. Preserve both seed updates.
                Some(accumulate(edges, seed, x, y))
            }
            _ => None,
        }
    }
}

// Expand a bounded suffix of balanced trees. Equal decrements guarantee
// that both children always reach the same terminal height. The caller
// proved the full logical depth and every seed and sum before entry.
macro_rules! branch {
    ($name:ident, $next:ident) => {
        #[inline(always)]
        fn $name(seed: i64, left: i64, right: i64) -> i64 {
            $next(seed + left, left, right) + $next(seed + right, left, right)
        }
    };
}
#[inline(always)]
fn terminal(seed: i64, _: i64, _: i64) -> i64 {
    seed
}
branch!(one, terminal);
branch!(two, one);
branch!(three, two);
branch!(four, three);
branch!(five, four);

fn accumulate(edges: u64, seed: i64, left: i64, right: i64) -> i64 {
    match edges {
        0 => seed,
        1 => one(seed, left, right),
        2 => two(seed, left, right),
        3 => three(seed, left, right),
        4 => four(seed, left, right),
        _ => upper(edges, seed, left, right),
    }
}

fn upper(edges: u64, seed: i64, left: i64, right: i64) -> i64 {
    if edges == 5 {
        return five(seed, left, right);
    }
    upper(edges - 1, seed + left, left, right) + upper(edges - 1, seed + right, left, right)
}

// Unequal decrements still require a terminal test on each child.
macro_rules! level {
    ($sum:ident, $next_sum:ident, $(#[$attr:meta])*) => {
        $(#[$attr])*
        fn $sum(n: i64, start: i64, left: i64, right: i64, leaf: impl Fn(i64) -> i64 + Copy) -> i64 {
            if n < start {
                return leaf(n);
            }
            $next_sum(n - left, start, left, right, leaf)
                + $next_sum(n - right, start, left, right, leaf)
        }
    };
}
level!(reduce, sum1,);
level!(sum1, sum2, #[inline(always)]);
level!(sum2, sum3, #[inline(always)]);
level!(sum3, reduce, #[inline(always)]);

#[cfg(test)]
mod tests {
    #[test]
    fn balanced_suffix_respects_original_depth_and_signed_updates() {
        fn serial(n: u64, seed: i64, x: i64, y: i64) -> i64 {
            if n == 0 {
                return seed;
            }
            serial(n - 1, seed + x, x, y) + serial(n - 1, seed + y, x, y)
        }
        for (x, y) in [(-7, 2), (3, 3), (0, -1), (4, -4)] {
            let p = Plan { start: -2, left: 3, right: 3, leaf: Leaf::Accumulator(x, y) };
            for n in 1..=12 {
                let arg = -3 + 3 * n;
                assert_eq!(p.evaluate(arg, -8, n as usize + 1), Some(serial(n as u64, -8, x, y)));
                assert_eq!(p.evaluate(arg, -8, n as usize), None);
                assert_eq!(p.evaluate(arg, i64::MAX, 100), None);
            }
        }
    }

    use super::*;

    #[test]
    fn terminal_fold_preserves_both_orders_depth_and_checked_bounds() {
        for (left, right) in [(1, 1), (1, 2), (2, 1), (2, 2)] {
            for (x, y) in [(-37, 13), (11, -29), (0, 0), (1, 1)] {
                let p = Plan { start: -3, left, right, leaf: Leaf::Pair(x, y) };
                let mut serial = vec![x, y];
                for k in 2..18 {
                    let next = serial[k - left as usize] + serial[k - right as usize];
                    serial.push(next);
                    let n = p.start + (k - 2) as i64;
                    let depth = (k - 2) / left.min(right) as usize + 2;
                    assert_eq!(p.evaluate(n, 0, depth), Some(next));
                    assert_eq!(p.evaluate(n, 0, depth - 1), None);
                }
            }
        }
        let p = Plan { start: i64::MAX, left: 1, right: 2, leaf: Leaf::Pair(8, -3) };
        assert_eq!(p.evaluate(i64::MAX, 0, 2), Some(5));
        let large = Plan { leaf: Leaf::Pair(i64::MAX, 1), ..p };
        assert_eq!(large.evaluate(i64::MAX, 0, 2), None);
    }

    #[test]
    fn guard_counts_terminal_children_and_declines_non_integer_or_cancellable_calls() {
        let p = Plan { start: 4, left: 3, right: 2, leaf: Leaf::Argument };
        let args = [Value::Int(6)];
        // Branches are (3) and (1 + 2). Exactly three frames.
        assert_eq!(run(&p, &args, 3, None), Some(6));
        assert_eq!(run(&p, &args, 2, None), None);
        assert_eq!(run(&p, &args, 3, Some(&AtomicBool::new(false))), None);
        assert_eq!(run(&p, &[Value::Float(6.0)], 3, None), None);
        assert_eq!(run(&p, &[], 3, None), None);
        assert_eq!(run(&p, &[Value::Int(3)], 0, None), None);
    }

    #[test]
    fn decline_unsafe_edges_holes_and_unsupported_expressions() {
        use Step::*;
        let shape = |a, b, op| {
            recognize(
                &[
                    Argument,
                    Constant(a),
                    Branch(IntCC::Equal),
                    Constant(2),
                    Return,
                    Argument,
                    Constant(b),
                    Branch(IntCC::Equal),
                    Constant(1),
                    Return,
                    Argument,
                    Constant(2),
                    Sub,
                    Recur,
                    Argument,
                    Constant(1),
                    Sub,
                    Recur,
                    op,
                    Return,
                ],
                1,
            )
        };
        assert!(shape(1, 3, Add).is_none());
        assert!(shape(1, 2, Sub).is_none());
        assert!(shape(i64::MAX, i64::MAX - 1, Add).is_none());
        let p = shape(4, 3, Add).unwrap();
        assert_eq!(p.evaluate(2, 0, 256), None);
        assert_eq!(p.evaluate(3, 0, 256), Some(1));
        assert_eq!(p.evaluate(4, 0, 256), Some(2));
        assert_eq!(p.evaluate(5, 0, 256), Some(3));
        assert_eq!(p.evaluate(i64::MAX, 0, 256), None);
        let p = Plan { start: 3, left: 2, right: 2, leaf: Leaf::Accumulator(-1, 2) };
        assert_eq!(p.evaluate(7, i64::MIN, 4), None);
        assert_eq!(p.evaluate(7, i64::MAX - 1, 4), None);
        assert_eq!(p.evaluate(7, 1, 4), Some(20));
    }
}
