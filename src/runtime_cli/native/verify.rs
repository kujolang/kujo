//! Forward must-analysis on the flattened word IR. Only register definitions
//! common to every incoming edge survive a join. A loop may weaken its header.
use super::{
    ir::{Arg, Bin, Cond, Op, Program},
    limits,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Word,
    Writable,
    Address,
}
use Kind::*;
type State = BTreeMap<usize, Kind>;

fn merge(old: &mut State, incoming: &State) -> Result<bool, String> {
    let mut changed = false;
    let mut mixed = false;
    old.retain(|r, k| {
        let Some(other) = incoming.get(r) else {
            changed = true;
            return false;
        };
        if *k != *other {
            if *k == Word || *other == Word {
                mixed = true;
            }
            changed |= *k != Address;
            *k = Address;
        }
        true
    });
    if mixed {
        return Err("incompatible native register types at join".into());
    }
    Ok(changed)
}

impl Program {
    pub(super) fn verify(&self) -> Result<(), String> {
        use Arg::*;
        use Op::*;
        limits::check(self.stack, limits::BUFFERS, "stack buffer")?;
        for size in [self.regs, self.labels, self.code.len()] {
            limits::check(size, limits::TABLE, "IR table")?;
        }
        self.check_effects()?;
        let mut labels = BTreeMap::new();
        for (i, inst) in self.code.iter().enumerate() {
            let args = inst.args.as_slice();
            let writes = match inst.op {
                Label(l) => {
                    if l >= self.labels || labels.insert(l, i).is_some() {
                        return Err("invalid native label".into());
                    }
                    Some(false)
                }
                Jump(_) | Branch(..) | IndexedStore | Store(_) | Exit => Some(false),
                Syscall => None,
                _ => Some(true),
            };
            if writes.is_some_and(|w| w != inst.dst.is_some())
                || inst.dst.is_some_and(|d| d >= self.regs)
            {
                return Err("invalid native destination".into());
            }
            let shape = match inst.op {
                Label(_) | Jump(_) => args.is_empty(),
                Copy | Exit => args.len() == 1,
                ArgCount => args.is_empty(),
                Argument => args.len() == 1,
                IndexedLoad(width) => matches!(width, 1 | 8) && args.len() == 3,
                IndexedStore => args.len() == 4,
                Load(1 | 4 | 8) => args.len() == 1,
                Store(1 | 4 | 8) => args.len() == 2,
                Load(_) | Store(_) => false,
                Binary(Bin::Div | Bin::Rem) => matches!(args, [_, Imm(1..)]),
                Binary(Bin::Shl | Bin::Shr) => matches!(args, [_, Imm(0..=63)]),
                Binary(_) | Compare(_) => args.len() == 2,
                Branch(c, _) => {
                    args.len() == 2 || (args.len() == 4 && matches!(c, Cond::Eq | Cond::Ne))
                }
                Syscall | EqualBytes => args.len() == 4,
            };
            if !shape
                || args.iter().any(|a| match a {
                    Reg(r) => *r >= self.regs,
                    Stack(p) => *p > self.stack,
                    Data(p) => *p >= self.data.len(),
                    Imm(_) => false,
                })
            {
                return Err(format!("invalid native operand at {i}"));
            }
            if let Load(width) | Store(width) = inst.op {
                match args[0] {
                    Stack(p) if self.stack - p < width as usize => {
                        return Err("stack access out of bounds".into())
                    }
                    Data(p) if self.data.len() - p < width as usize => {
                        return Err("literal access out of bounds".into())
                    }
                    _ => (),
                }
            }
        }
        for inst in &self.code {
            if let Jump(l) | Branch(_, l) = inst.op {
                if !labels.contains_key(&l) {
                    return Err("unknown native branch target".into());
                }
            }
        }
        let mut budget = limits::WORK;
        let mut states = BTreeMap::from([(0, State::new())]);
        let mut todo = BTreeSet::from([0]);
        while let Some(start) = todo.pop_first() {
            let mut state = states[&start].clone();
            let mut i = start;
            loop {
                limits::charge(&mut budget, 1, "verification work")?;
                let ins = self.code.get(i).ok_or("native control flow falls off end")?;
                let mut kinds = [Word; 4];
                for (slot, a) in kinds.iter_mut().zip(&ins.args) {
                    *slot = match a {
                        Imm(_) => Word,
                        Data(_) => Address,
                        Stack(_) => Writable,
                        Reg(r) => *state
                            .get(r)
                            .ok_or_else(|| format!("uninitialized native register {r} at {i}"))?,
                    };
                }
                let [a, b, c, d] = kinds;
                let result = match ins.op {
                    Copy => a,
                    ArgCount => Word,
                    Argument if a == Word => Address,
                    Binary(Bin::WrapAdd | Bin::WrapSub) if a != Word && b == Word => a,
                    Binary(Bin::WrapSub) if a != Word && b != Word => Word,
                    Binary(_) if a == Word && b == Word => Word,
                    Compare(_) | Branch(_, _)
                        if ins.args.len() == 2 && (a == Word) == (b == Word) =>
                    {
                        Word
                    }
                    EqualBytes | Branch(_, _)
                        if ins.args.len() == 4
                            && a != Word
                            && b == Word
                            && c != Word
                            && d == Word =>
                    {
                        Word
                    }
                    IndexedLoad(_) if a != Word && b == Word && c == Word => Word,
                    IndexedStore if a == Writable && b == Word && c == Word && d == Word => Word,
                    Load(_) if a != Word => Word,
                    Store(_) if a == Writable && b == Word => Word,
                    Syscall
                        if d == Word
                            && (c == Writable || (ins.args[0] == Imm(1) && c == Address)) =>
                    {
                        Word
                    }
                    Exit if a == Word => break,
                    Jump(_) | Label(_) => Word,
                    _ => return Err(format!("invalid native operand type at {i}: {:?}", ins.op)),
                };
                if let Some(dst) = ins.dst {
                    state.insert(dst, result);
                }
                let mut edge = |to: usize| -> Result<(), String> {
                    limits::charge(&mut budget, state.len() + 1, "verification work")?;
                    if let Some(old) = states.get_mut(&to) {
                        if merge(old, &state)? {
                            todo.insert(to);
                        }
                    } else {
                        states.insert(to, state.clone());
                        todo.insert(to);
                    }
                    Ok(())
                };
                if let Jump(l) | Branch(_, l) = ins.op {
                    edge(labels[&l])?;
                    if matches!(ins.op, Jump(_)) {
                        break;
                    }
                }
                i += 1;
                if matches!(self.code.get(i).map(|n| n.op), Some(Label(_))) {
                    edge(i)?;
                    break;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Arg::*;
    use Op::*;

    #[test]
    fn encoder_checks_final_syscalls_against_the_selected_profile() {
        use super::super::{x64, Policy};
        for stdin in [false, true] {
            for stdout in [false, true] {
                for (number, fd, ok) in [
                    (0, 0, stdin),
                    (1, 1, stdout),
                    (0, 1, false),
                    (1, 0, false),
                    (1, 2, false),
                    (2, 0, false),
                    (41, 0, false),
                ] {
                    let mut p = Program::default();
                    let buf = p.buffer(1);
                    p.policy = Policy { stdin, stdout };
                    p.effect(Syscall, &[Imm(number), Imm(fd), buf, Imm(1)]);
                    p.effect(Exit, &[Imm(0)]);
                    assert_eq!(x64::emit(&p).is_ok(), ok, "{stdin} {stdout} {number} {fd}");
                }
            }
        }
    }

    #[test]
    fn reject_malformed_ir_before_encoding() {
        for (op, args, dst) in [
            (Copy, vec![Imm(0)], None),
            (Copy, vec![Reg(0)], Some(0)),
            (Copy, vec![Reg(1)], Some(0)),
            (Copy, vec![Imm(0)], Some(2)),
            (Load(2), vec![Stack(0)], Some(0)),
            (Load(4), vec![Stack(1)], Some(0)),
            (Load(1), vec![Imm(1)], Some(0)),
            (Store(1), vec![Data(0), Imm(0)], None),
            (EqualBytes, vec![Data(0), Imm(1), Imm(0), Imm(1)], Some(0)),
            (Binary(Bin::Div), vec![Imm(2), Imm(0)], Some(0)),
            (Binary(Bin::Shl), vec![Imm(1), Imm(64)], Some(0)),
            (Syscall, vec![Imm(0), Imm(0), Data(0), Imm(1)], Some(0)),
            (Syscall, vec![Imm(2), Imm(1), Stack(0), Imm(1)], None),
            (Jump(1), vec![], None),
            (Branch(Cond::Eq, 0), vec![Imm(1), Imm(2)], None),
            (Exit, vec![Data(10)], None),
        ] {
            let mut p = Program::default();
            p.buffer(4);
            p.policy = super::super::Policy::TRUSTED;
            p.literal("a");
            p.reg();
            p.label();
            p.code.push(super::super::ir::Inst { op, args, dst });
            p.effect(Exit, &[Imm(0)]);
            assert!(super::super::x64::emit(&p).is_err(), "{op:?}");
        }
        let mut p = Program::default();
        let l = p.label();
        p.effect(Label(l), &[]);
        assert!(p.verify().is_err());
        p.effect(Label(l), &[]);
        p.effect(Exit, &[Imm(0)]);
        assert!(p.verify().is_err());
    }

    #[test]
    fn all_incoming_edges_must_define_compatible_values() {
        for value in [None, Some(Stack(0)), Some(Imm(7))] {
            let mut p = Program::default();
            p.buffer(8);
            let r = p.reg();
            let other = p.label();
            let join = p.label();
            p.effect(Branch(Cond::Eq, other), &[Imm(0), Imm(1)]);
            p.copy(r, Imm(9));
            p.effect(Jump(join), &[]);
            p.effect(Label(other), &[]);
            if let Some(a) = value {
                p.copy(r, a);
            }
            p.effect(Label(join), &[]);
            p.effect(Exit, &[r]);
            assert_eq!(p.verify().is_ok(), value == Some(Imm(7)));
        }
    }
}
