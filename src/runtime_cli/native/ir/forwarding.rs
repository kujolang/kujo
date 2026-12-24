//! Forward the previous iteration's store in straight-line counted loops.
//! Peel one iteration so a zero-trip loop never evaluates a speculative
//! access, and the first iteration still performs every original check.
use super::{Arg, Bin, Inst, Op, Program};
use Arg::{Imm, Reg};

fn writes(code: &[Inst], arg: Arg) -> usize {
    code.iter().filter(|i| i.dst.map(Reg) == Some(arg)).count()
}

fn steady(body: &[Inst], carry: usize, uses: &[usize]) -> Option<(usize, Inst, Vec<Inst>)> {
    // One header comparison, one vector write, then i = i + 1.
    let [guard, rest @ .., add, update] = body else { return None };
    if !matches!(guard.op, Op::Branch(..))
        || update.op != Op::Copy
        || add.op != Op::Binary(Bin::Add)
        || update.args != [Reg(add.dst?)]
    {
        return None;
    }
    let i = Reg(update.dst?);
    if add.args != [i, Imm(1)] || writes(body, i) != 1 {
        return None;
    }
    let store = rest.iter().position(|ins| ins.op == Op::IndexedStore)?;
    let [base, index, len, value] = rest[store].args[..] else { return None };
    if index != i || writes(body, base) != 0 || writes(body, len) != 0 {
        return None;
    }
    for (j, ins) in rest.iter().enumerate() {
        match ins.op {
            Op::IndexedStore if j == store => (),
            Op::Copy | Op::Binary(_) | Op::Compare(_) | Op::IndexedLoad(_) => (),
            _ => return None,
        }
    }
    // Match a direct vector read using the prior position.
    let pos = rest[..store].windows(2).position(|pair| {
        let [sub, load] = pair else { unreachable!() };
        sub.op == Op::Binary(Bin::Sub)
            && sub.args == [i, Imm(1)]
            && load.op == Op::IndexedLoad(8)
            && sub.dst.is_some_and(|r| load.args == [base, Reg(r), len])
    })?;
    let save = Inst { op: Op::Copy, dst: Some(carry), args: vec![value] };
    let mut code = vec![guard.clone()];
    let mut stable = Vec::new();
    for (j, ins) in rest.iter().enumerate() {
        if j == pos + 1 {
            // The backedge follows a successful checked store at i-1.
            code.push(Inst { op: Op::Copy, dst: ins.dst, args: vec![Reg(carry)] });
            continue;
        }
        // i follows a checked nonnegative index and a successful increment,
        // so i-1 cannot overflow. Keep the subtraction if any other use exists.
        if j == pos && uses[ins.dst?] == 1 {
            continue;
        }
        // Only immutable byte slices are eligible for invariant loads.
        if let Some(d) = ins.dst {
            if matches!(ins.op, Op::Binary(_) | Op::IndexedLoad(1) | Op::Copy)
                && writes(body, Reg(d)) == 1
                && ins.args.iter().all(|a| stable.contains(a) || writes(body, *a) == 0)
            {
                stable.push(Reg(d));
                continue;
            }
        }
        code.push(ins.clone());
        if j == store {
            code.push(save.clone());
        }
    }
    code.extend([add.clone(), update.clone()]);
    Some((store + 1, save, code))
}

impl Program {
    pub(super) fn forward_previous(&mut self) {
        let mut uses = vec![0; self.regs];
        for arg in self.code.iter().flat_map(|ins| &ins.args) {
            if let Reg(r) = arg {
                uses[*r] += 1;
            }
        }
        let mut out = Vec::new();
        let mut header = None;
        for ins in std::mem::take(&mut self.code) {
            if let Op::Label(label) = ins.op {
                header = Some((label, out.len() + 1));
            }
            if let (Op::Jump(to), Some((label, start))) = (ins.op, header) {
                if to == label && out.len() - start <= 64 {
                    if let Some((store, save, loop_body)) = steady(&out[start..], self.regs, &uses)
                    {
                        self.regs += 1;
                        out.insert(start + store + 1, save);
                        let next = self.label();
                        out.push(Inst { op: Op::Label(next), dst: None, args: vec![] });
                        out.extend(loop_body);
                        out.push(Inst { op: Op::Jump(next), dst: None, args: vec![] });
                        header = None;
                        continue;
                    }
                }
            }
            out.push(ins);
        }
        self.code = out;
    }
}
