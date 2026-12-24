//! Lower small postfix trees once, outside the row loop. Operators retain
//! their original order and check every intermediate result.
use super::{Term, Value};

#[derive(Clone, Copy)]
enum Input {
    Acc,
    Cell,
    Index,
    Key,
    Literal(i64),
}

impl Input {
    fn lower(t: Term<'_>) -> Option<Self> {
        Some(match t {
            Term::Acc => Self::Acc,
            Term::Cell => Self::Cell,
            Term::Index => Self::Index,
            Term::Row => Self::Key,
            Term::Number(n) => Self::Literal(n),
            _ => return None,
        })
    }

    fn read(self, r: &Row<'_>) -> Option<i64> {
        Some(match self {
            Self::Acc => r.acc,
            Self::Cell => r.cell,
            Self::Index => r.index,
            Self::Key => {
                let Value::Int(n) = r.key else { return None };
                *n
            }
            Self::Literal(n) => n,
        })
    }
}

#[derive(Clone, Copy)]
enum Binary {
    Add,
    Sub,
    Mul,
    Rem,
}

impl Binary {
    fn lower(t: Term<'_>) -> Option<Self> {
        Some(match t {
            Term::Plus => Self::Add,
            Term::Minus => Self::Sub,
            Term::Times => Self::Mul,
            Term::Remainder => Self::Rem,
            _ => return None,
        })
    }

    fn apply(self, a: i64, b: i64) -> Option<i64> {
        match self {
            Self::Add => a.checked_add(b),
            Self::Sub => a.checked_sub(b),
            Self::Mul => a.checked_mul(b),
            Self::Rem => a.checked_rem(b),
        }
    }
}

pub(super) struct Row<'a> {
    pub key: &'a Value,
    pub index: i64,
    pub acc: i64,
    pub cell: i64,
}

// Right-nested arithmetic with up to four operands includes running
// weighted sums. A left-nested tree must never be reassociated to fit.
pub(super) struct Plan {
    first: Input,
    rest: [(Binary, Input); 3],
    len: usize,
}

impl Plan {
    pub fn lower(code: &[Term<'_>]) -> Option<Self> {
        let mut plan =
            Self { first: Input::Literal(0), rest: [(Binary::Add, Input::Literal(0)); 3], len: 0 };
        let mut inner = code;
        while let [lhs, tail @ .., op] = inner {
            *plan.rest.get_mut(plan.len)? = (Binary::lower(*op)?, Input::lower(*lhs)?);
            plan.len += 1;
            inner = tail;
        }
        plan.first = Input::lower(*inner.first()?)?;
        Some(plan)
    }

    #[inline]
    pub fn run(&self, row: &Row<'_>) -> Option<i64> {
        // Short sums and weighted sums avoid the operator loop. Keep
        // the precise operand order, including each overflow boundary.
        match &self.rest[..self.len] {
            [(Binary::Add, left)] => return left.read(row)?.checked_add(self.first.read(row)?),
            [(Binary::Add, a), (Binary::Mul, b), (Binary::Add, c)] => {
                let offset = c.read(row)?.checked_add(self.first.read(row)?)?;
                return a.read(row)?.checked_add(b.read(row)?.checked_mul(offset)?);
            }
            _ => {}
        }
        let mut n = self.first.read(row)?;
        for &(op, lhs) in self.rest[..self.len].iter().rev() {
            n = op.apply(lhs.read(row)?, n)?;
        }
        Some(n)
    }
}

// Resolve additive counter updates and weighted reductions once. Do not
// reassociate expressions or turn a failed subtraction into a wrapping add.
#[derive(Clone, Copy)]
pub(super) enum Weight {
    Constant(i64),
    Key(i64),
    Position(i64),
}

pub(super) struct Counter {
    pub weight: Weight,
    delta: i64,
    subtract: bool,
}

impl Counter {
    pub fn lower(write: &Plan, read: &Plan) -> Option<Self> {
        use Binary::*;
        use Input::*;
        let delta = match (&write.rest[..write.len], write.first) {
            ([(Add, Cell)], Literal(n)) => n,
            ([(Add, Literal(n))], Cell) => *n,
            ([(Sub, Cell)], Literal(n)) => n.checked_neg()?,
            _ => return None,
        };
        let (&(action, Acc), factor) = read.rest[..read.len].split_first()? else {
            return None;
        };
        let subtract = match action {
            Add => false,
            Sub => true,
            _ => return None,
        };
        let weight = match (factor, read.first) {
            ([], Cell) => Weight::Constant(1),
            ([(Mul, Cell)], Literal(n)) => Weight::Constant(n),
            ([(Mul, Cell)], Index) => Weight::Position(0),
            ([(Mul, Cell)], Key) => Weight::Key(0),
            ([(Mul, Cell), (op, source)], Literal(n)) => {
                let offset = match op {
                    Add => n,
                    Sub => n.checked_neg()?,
                    _ => return None,
                };
                match source {
                    Index => Weight::Position(offset),
                    Key => Weight::Key(offset),
                    _ => return None,
                }
            }
            _ => return None,
        };
        Some(Self { weight, delta, subtract })
    }

    #[inline]
    pub fn step(&self, cell: &mut i64, acc: i64, weight: i64) -> Option<i64> {
        *cell = cell.checked_add(self.delta)?;
        let term = cell.checked_mul(weight)?;
        if self.subtract {
            acc.checked_sub(term)
        } else {
            acc.checked_add(term)
        }
    }

    // Each cell receives at most n updates. Bound every intermediate by
    // absolute magnitude, including the accumulator after any prefix. Reject
    // MIN, unrepresentable bounds and tables expensive to scan. This proof
    // is independent of which keys pass the per-access bounds check.
    fn bounded(&self, values: &[i64], n: usize, acc: i64) -> Option<()> {
        if values.len() > n / 2 || n == 0 {
            return None;
        }
        let n = u64::try_from(n).ok()?;
        let start = values.iter().map(|v| v.unsigned_abs()).max()?;
        let cell = self.delta.unsigned_abs().checked_mul(n)?.checked_add(start)?;
        let weight = match self.weight {
            Weight::Constant(w) => w.unsigned_abs(),
            Weight::Key(w) => w.unsigned_abs().checked_add(u64::from(u16::MAX))?,
            Weight::Position(w) => w.unsigned_abs().checked_add(n - 1)?,
        };
        let total = cell.checked_mul(weight)?.checked_mul(n)?.checked_add(acc.unsigned_abs())?;
        (cell.max(weight).max(total).max(n) <= i64::MAX as u64).then_some(())
    }

    // Only a scalar sum escapes this private table. For invariant weights
    // every occurrence of a key adds the next term of an arithmetic series.
    // The same absolute proof as packed covers *all* original prefixes,
    // even for signed deltas. Check the regrouped intermediates separately.
    // No writes before success, so the ordered fallback can always retry.
    pub(super) fn grouped(
        &self,
        values: &[i64],
        counts: &[u16],
        n: usize,
        mut acc: i64,
    ) -> Option<i64> {
        if matches!(self.weight, Weight::Position(_)) || counts.len() > values.len() {
            return None;
        }
        self.bounded(values, n, acc)?;
        for (key, (&count, &initial)) in counts.iter().zip(values).enumerate() {
            if count == 0 {
                continue;
            }
            let weight = match self.weight {
                Weight::Key(w) => (key as i64).checked_add(w)?,
                Weight::Constant(w) => w,
                Weight::Position(_) => return None,
            };
            let m = i64::from(count);
            let steps = m * (m + 1) / 2;
            let series = initial.checked_mul(m)?.checked_add(self.delta.checked_mul(steps)?)?;
            let term = series.checked_mul(weight)?;
            acc = if self.subtract { acc.checked_sub(term)? } else { acc.checked_add(term)? };
        }
        Some(acc)
    }

    // The view proves the key type and representation only.
    // Recheck each
    // index against this call's table length, which may differ on every call.
    pub fn packed(&self, values: &mut [i64], keys: &[u16], mut acc: i64) -> Option<i64> {
        if self.bounded(values, keys.len(), acc).is_some() {
            let delta = self.delta;
            // The absolute bound above covers every subset of terms. Split
            // the sum, never the writes: adjacent keys may name the same cell.
            fn sum(
                values: &mut [i64],
                keys: &[u16],
                delta: i64,
                factor: impl Fn(i64, i64) -> i64,
            ) -> Option<i64> {
                let mut parts = [0i64; 2];
                let mut pairs = keys.chunks_exact(2);
                for (i, pair) in pairs.by_ref().enumerate() {
                    for lane in 0..2 {
                        let key = pair[lane];
                        let cell = values.get_mut(usize::from(key))?;
                        *cell += delta;
                        parts[lane] += *cell * factor((2 * i + lane) as i64, i64::from(key));
                    }
                }
                if let &[key] = pairs.remainder() {
                    let cell = values.get_mut(usize::from(key))?;
                    *cell += delta;
                    parts[0] += *cell * factor((keys.len() - 1) as i64, i64::from(key));
                }
                Some(parts[0] + parts[1])
            }
            let total = match self.weight {
                Weight::Constant(w) => sum(values, keys, delta, |_, _| w),
                Weight::Key(w) => sum(values, keys, delta, |_, k| k + w),
                Weight::Position(w) => sum(values, keys, delta, |i, _| i + w),
            }?;
            return Some(if self.subtract { acc - total } else { acc + total });
        }
        for (index, &key) in keys.iter().enumerate() {
            let cell = values.get_mut(usize::from(key))?;
            let factor = match self.weight {
                Weight::Constant(w) => w,
                Weight::Key(w) => i64::from(key).checked_add(w)?,
                Weight::Position(w) => (index as i64).checked_add(w)?,
            };
            acc = self.step(cell, acc, factor)?;
        }
        Some(acc)
    }

    pub fn dense(
        &self,
        values: &mut [i64],
        rows: &[Value],
        mut acc: i64,
        weight: impl Fn(i64, i64) -> Option<i64>,
    ) -> Option<i64> {
        for (index, row) in rows.iter().enumerate() {
            let Value::Int(key) = row else { return None };
            let cell = values.get_mut(usize::try_from(*key).ok()?)?;
            acc = self.step(cell, acc, weight(index as i64, *key)?)?;
        }
        Some(acc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Term::*;
    #[test]
    fn grouped_matches_ordered_updates_and_rejects_invalid_proofs() {
        let mut state = 17u32;
        for width in [1, 3, 13, 127, 256] {
            let mut counts = vec![0u16; width];
            let mut keys = Vec::new();
            for _ in 0..4096 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                let k = state as usize % width;
                keys.push(k as u16);
                counts[k] += 1;
            }
            let values = (0..width).map(|i| i as i64 - 25).collect::<Vec<_>>();
            for weight in [Weight::Constant(-7), Weight::Key(-9), Weight::Key(3)] {
                for delta in [-5, 0, 4] {
                    for subtract in [false, true] {
                        let op = Counter { weight, delta, subtract };
                        let result = op.grouped(&values, &counts, keys.len(), 7);
                        assert!(result.is_some());
                        assert_eq!(result, op.packed(&mut values.clone(), &keys, 7));
                        assert_eq!(op.grouped(&values[..width - 1], &counts, keys.len(), 7), None);
                    }
                }
            }
        }
        let mut op = Counter { weight: Weight::Position(0), delta: 1, subtract: false };
        assert_eq!(op.grouped(&[0], &[8], 8, 0), None);
        op.weight = Weight::Constant(1);
        assert_eq!(op.grouped(&[i64::MAX], &[8], 8, 0), None);
        assert_eq!(op.grouped(&[0], &[8], 8, i64::MAX), None);
    }

    #[test]
    fn paired_updates_observe_aliases_and_validate_the_tail() {
        let counter = Counter { weight: Weight::Position(1), delta: 2, subtract: true };
        let mut cells = [3];
        assert_eq!(counter.packed(&mut cells, &[0, 0, 0], 5), Some(5 - 5 - 14 - 27));
        assert_eq!(cells, [9]);
        assert_eq!(counter.packed(&mut cells, &[0, 0, 1], 0), None);
        assert_eq!(cells, [13]);
    }
    #[test]
    fn packed_proof_covers_all_weights_and_preserves_checked_fallback() {
        let keys = [2u16, 0, 1, 0, 2, 2, 1, 2, 0, 1];
        for weight in [Weight::Constant(-2), Weight::Position(-4), Weight::Key(7)] {
            for subtract in [false, true] {
                let counter = Counter { weight, delta: -3, subtract };
                let mut values = [4, -7, 0];
                let mut expected = values;
                let mut acc = 41;
                assert!(counter.bounded(&values, keys.len(), acc).is_some());
                for (i, &k) in keys.iter().enumerate() {
                    let factor = match counter.weight {
                        Weight::Constant(v) => v,
                        Weight::Position(v) => i as i64 + v,
                        Weight::Key(v) => i64::from(k) + v,
                    };
                    acc = counter.step(&mut expected[k as usize], acc, factor).unwrap();
                }
                assert_eq!(counter.packed(&mut values, &keys, 41), Some(acc));
                assert_eq!(values, expected);
                assert_eq!(counter.packed(&mut values[..2], &keys, 41), None);
                assert!(counter.bounded(&[i64::MIN], 10, 0).is_none());
                assert!(counter.bounded(&values, 10, i64::MAX).is_none());
                assert_eq!(counter.packed(&mut [i64::MIN], &[0; 10], 0), None);
            }
        }
    }

    #[test]
    fn fused_counters_match_checked_evaluation_at_each_boundary() {
        let edges = [i64::MIN, -17, -1, 0, 1, 42, i64::MAX];
        let key = Value::Int(2);
        for delta in edges {
            let write = Plan::lower(&[Cell, Number(delta), Plus]).unwrap();
            for action in [Plus, Minus] {
                for offset in edges {
                    let read =
                        Plan::lower(&[Acc, Cell, Term::Row, Number(offset), Plus, Times, action])
                            .unwrap();
                    let op = Counter::lower(&write, &read).unwrap();
                    for cell in edges {
                        for acc in edges {
                            let mut row = super::Row { key: &key, index: 0, acc, cell };
                            let expected = write.run(&row).and_then(|value| {
                                row.cell = value;
                                read.run(&row)
                            });
                            let mut values = [0, 0, cell];
                            let Weight::Key(shift) = op.weight else { panic!("expected key") };
                            let result =
                                op.dense(&mut values, std::slice::from_ref(&key), acc, |_, key| {
                                    key.checked_add(shift)
                                });
                            assert_eq!(result, expected);
                            let mut compact = [0, 0, cell];
                            let packed = op.packed(&mut compact, &[2], acc);
                            assert_eq!(packed, expected);
                            assert_eq!(compact, values);
                            assert_eq!(op.packed(&mut compact[..2], &[2], acc), None);
                            if result.is_some() {
                                assert_eq!(values[2], row.cell);
                            }
                        }
                    }
                }
            }
        }
        let difference = Plan::lower(&[Cell, Number(i64::MIN), Minus]).unwrap();
        let sum = Plan::lower(&[Acc, Cell, Plus]).unwrap();
        assert!(Counter::lower(&difference, &sum).is_none());
        assert!(Counter::lower(&sum, &difference).is_none());
    }

    #[test]
    fn compare_all_operators_and_overflow_with_stack_evaluator() {
        let mut seed = 58u64;
        for i in 0..2048 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = Value::Int(seed as i64);
            let row = super::Row { key: &key, index: i, acc: !i, cell: seed as i64 };
            for rhs in [i64::MAX, i64::MIN, 0, 7, -2] {
                let weighted = [Acc, Cell, Index, Number(rhs), Plus, Times, Plus];
                assert_eq!(
                    Plan::lower(&weighted).unwrap().run(&row),
                    super::super::eval(&weighted, &key, &[], row.acc, i, row.cell)
                );
            }
            for op in [Plus, Minus, Times, Remainder] {
                for rhs in [0, -1, 1, i64::MIN, i64::MAX, seed as i64] {
                    let terms = [Acc, Cell, Term::Row, Number(rhs), op, Minus, Plus];
                    assert_eq!(
                        Plan::lower(&terms).unwrap().run(&row),
                        super::super::eval(&terms, &key, &[], row.acc, i, row.cell)
                    );
                }
            }
        }
        assert!(Plan::lower(&[Acc, Cell, Plus, Index, Times]).is_none());
        assert!(Plan::lower(&[Text("x"), Len]).is_none());
    }
}
