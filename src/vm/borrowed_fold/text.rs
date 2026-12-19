//! Resolve split field conversions once. A plan holds no guest references.
//! Unknown terms keep the general expression evaluator.
use super::Term;

enum Op {
    Acc,
    Literal(i64),
    Chars(usize),
    Bytes(usize),
    Int(usize),
    Add,
    Sub,
    Mul,
    Rem,
}

pub(super) struct Plan(Vec<Op>);

impl Plan {
    // Scope::expression has already checked stack arity and maximum depth.
    // Each fused projection replaces a push followed by a unary operation.
    pub fn lower(mut terms: &[Term]) -> Option<Self> {
        let mut ops = Vec::with_capacity(terms.len());
        while let Some((op, tail)) = terms.split_first() {
            terms = tail;
            ops.push(match *op {
                Term::Part(k) => {
                    let (convert, tail) = terms.split_first()?;
                    terms = tail;
                    match convert {
                        Term::Len => Op::Chars(k),
                        Term::Bytes => Op::Bytes(k),
                        Term::Int => Op::Int(k),
                        _ => return None,
                    }
                }
                Term::Number(n) => Op::Literal(n),
                Term::Acc => Op::Acc,
                Term::Plus => Op::Add,
                Term::Minus => Op::Sub,
                Term::Times => Op::Mul,
                Term::Remainder => Op::Rem,
                _ => return None,
            });
        }
        Some(Self(ops))
    }

    pub fn run(&self, parts: &[&str], acc: i64) -> Option<i64> {
        let mut stack = [0i64; 16];
        let mut top = 0;
        for op in &self.0 {
            let n = match *op {
                Op::Acc => acc,
                Op::Literal(n) => n,
                Op::Chars(k) => parts.get(k)?.chars().count() as i64,
                Op::Bytes(k) => parts.get(k)?.len() as i64,
                Op::Int(k) => parts.get(k)?.trim().parse().ok()?,
                _ => {
                    top -= 2;
                    let (a, b) = (stack[top], stack[top + 1]);
                    match op {
                        Op::Add => a.checked_add(b),
                        Op::Sub => a.checked_sub(b),
                        Op::Mul => a.checked_mul(b),
                        Op::Rem => a.checked_rem(b),
                        _ => return None,
                    }?
                }
            };
            stack[top] = n;
            top += 1;
        }
        Some(stack[0])
    }
}
