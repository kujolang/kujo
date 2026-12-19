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

    // The view proves the key type and representation only. Recheck each
    // index against this call's table length, which may differ on every call.
    pub fn packed(
        &self,
        values: &mut [i64],
        keys: &[u16],
        mut acc: i64,
        weight: impl Fn(i64, i64) -> Option<i64>,
    ) -> Option<i64> {
        for (index, &key) in keys.iter().enumerate() {
            let cell = values.get_mut(usize::from(key))?;
            acc = self.step(cell, acc, weight(index as i64, i64::from(key))?)?;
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
                            let packed =
                                op.packed(&mut compact, &[2], acc, |_, key| key.checked_add(shift));
                            assert_eq!(packed, expected);
                            assert_eq!(compact, values);
                            assert_eq!(
                                op.packed(&mut compact[..2], &[2], acc, |_, _| Some(1)),
                                None
                            );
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
