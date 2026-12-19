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

#[cfg(test)]
mod tests {
    use super::*;
    use Term::*;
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
