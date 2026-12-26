//! Integer register IR. Text and records are flattened into machine words.
//! Branch targets are symbolic until the final instruction sizing pass.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arg {
    Imm(i64),
    Reg(usize),
    Stack(usize),
    Data(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bin {
    Add,
    Sub,
    WrapAdd,
    WrapSub,
    Mul,
    And,
    Or,
    Shl,
    Shr,
    Div,
    Rem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    Eq,
    Ne,
    Lt,
    Ge,
    Le,
    Gt,
}
impl Cond {
    pub fn inverse(self) -> Self {
        use Cond::*;
        match self {
            Eq => Ne,
            Ne => Eq,
            Lt => Ge,
            Ge => Lt,
            Le => Gt,
            Gt => Le,
        }
    }
    pub fn test(self, a: i64, b: i64) -> bool {
        use Cond::*;
        match self {
            Eq => a == b,
            Ne => a != b,
            Lt => a < b,
            Ge => a >= b,
            Le => a <= b,
            Gt => a > b,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Copy,
    Binary(Bin),
    Compare(Cond),
    EqualBytes,
    InitialStack,
    Call(usize),
    Enter,
    Param(usize),
    Return(usize),
    Mask16,
    Mask64,
    Mask32,
    Greater32,
    CpuIdB,
    WideBytes,
    Tally128,
    Skip32,
    SkipEither32,
    Greater16,
    Popcount,
    Swap32,
    VectorLoad(u8),
    VectorStore(u8),
    VectorBinary(u8, u8, u8),
    FirstBit,
    Load(u8),
    Store(u8),
    CopyBytes,
    ClearBytes,
    Syscall,
    Label(usize),
    Jump(usize),
    Branch(Cond, usize),
    Exit,
}
#[derive(Debug)]
pub struct Inst {
    pub dst: Option<usize>,
    pub op: Op,
    pub args: Vec<Arg>,
}

#[derive(Default)]
pub struct Program {
    pub code: Vec<Inst>,
    pub data: Vec<u8>,
    pub stack: usize,
    pub labels: usize,
    pub regs: usize,
    constants: BTreeMap<Vec<u8>, usize>,
}
impl Program {
    pub fn compact(&mut self) {
        let mut exits = BTreeMap::new();
        let mut out = Vec::new();
        for mut ins in std::mem::take(&mut self.code) {
            if let (Op::Exit, [Arg::Imm(status)]) = (ins.op, ins.args.as_slice()) {
                if let Some(&label) = exits.get(status) {
                    ins.op = Op::Jump(label);
                    ins.args.clear();
                } else {
                    let l = self.label();
                    exits.insert(*status, l);
                    out.push(Inst { dst: None, op: Op::Label(l), args: vec![] });
                }
            }
            out.push(ins);
        }
        self.code = out;
        self.simplify();
        // Assign literal offsets only to data still referenced after folding.
        let mut locations = BTreeMap::new();
        for a in self.code.iter().flat_map(|i| &i.args) {
            if let Arg::Data(i) = a {
                locations.insert(*i, 0);
            }
        }
        self.data.clear();
        for (s, i) in &self.constants {
            if let Some(offset) = locations.get_mut(i) {
                *offset = self.data.len();
                self.data.extend(s);
            }
        }
        for a in self.code.iter_mut().flat_map(|i| &mut i.args) {
            if let Arg::Data(i) = a {
                *i = locations[i];
            }
        }
    }
    // Propagate copies only inside basic blocks. A write to either side
    // invalidates the alias. No inference crosses a branch target.
    pub fn simplify(&mut self) {
        let mut aliases = BTreeMap::<usize, Arg>::new();
        for ins in &mut self.code {
            if matches!(ins.op, Op::Label(_)) {
                aliases.clear();
            }
            for arg in &mut ins.args {
                if let Arg::Reg(r) = *arg {
                    if let Some(&src) = aliases.get(&r) {
                        *arg = src;
                    }
                }
            }
            if let Some(d) = ins.dst {
                aliases.retain(|&k, a| k != d && *a != Arg::Reg(d));
                if ins.op == Op::Copy && aliases.len() < 128 {
                    aliases.insert(d, ins.args[0]);
                }
            }
        }
        // Invert a conditional skip over a single jump, then remove
        // unreferenced blocks, jumps to fallthrough, and unused pure values.
        for i in 0..self.code.len().saturating_sub(2) {
            if let (Op::Branch(c, l), Op::Jump(j), Op::Label(t)) =
                (self.code[i].op, self.code[i + 1].op, self.code[i + 2].op)
            {
                if l == t {
                    self.code[i].op = Op::Branch(c.inverse(), j);
                    self.code[i + 1].op = Op::Jump(t);
                }
            }
        }
        for _ in 0..12 {
            let mut labels = vec![0; self.labels];
            let mut next = vec![0; self.code.len()];
            let mut dest = self.code.len();
            for (i, ins) in self.code.iter().enumerate().rev() {
                next[i] = dest;
                if let Op::Label(l) = ins.op {
                    labels[l] = dest;
                } else {
                    dest = i;
                }
            }
            let mut reached = vec![false; self.code.len()];
            let mut used = vec![false; self.regs];
            let mut pending = vec![dest];
            while let Some(i) = pending.pop() {
                if i == self.code.len() || reached[i] {
                    continue;
                }
                reached[i] = true;
                let ins = &self.code[i];
                for a in &ins.args {
                    if let Arg::Reg(r) = a {
                        used[*r] = true;
                    }
                }
                if let Op::Jump(l) | Op::Branch(_, l) | Op::Call(l) = ins.op {
                    pending.push(labels[l]);
                }
                if !matches!(ins.op, Op::Jump(_) | Op::Exit | Op::Return(_)) {
                    pending.push(next[i]);
                }
            }
            let len = self.code.len();
            let mut indices = 0..;
            self.code.retain_mut(|ins| {
                let i = indices.next().unwrap();
                if matches!(ins.op, Op::Label(_)) {
                    return true;
                }
                if !reached[i] || matches!(ins.op,Op::Jump(l) if labels[l]==next[i]) {
                    return false;
                }
                if ins.dst.is_some_and(|d| !used[d]) {
                    match ins.op {
                        Op::Syscall | Op::Call(_) => ins.dst = None,
                        Op::Binary(Bin::Add | Bin::Sub | Bin::Mul) => (),
                        _ => return false,
                    }
                }
                true
            });
            if len == self.code.len() {
                break;
            }
        }
        // Remove redundant labels before a second round of propagation.
        let targets: BTreeSet<_> = self
            .code
            .iter()
            .filter_map(|ins| match ins.op {
                Op::Jump(l) | Op::Branch(_, l) | Op::Call(l) => Some(l),
                _ => None,
            })
            .collect();
        self.code.retain(|ins| !matches!(ins.op,Op::Label(l) if !targets.contains(&l)));
    }
    pub fn literal(&mut self, s: &str) -> Arg {
        self.bytes_literal(s.as_bytes())
    }
    pub fn bytes_literal(&mut self, key: &[u8]) -> Arg {
        if key.is_empty() {
            return Arg::Imm(0);
        }
        let offset = *self.constants.entry(key.to_vec()).or_insert_with(|| {
            let i = self.data.len();
            self.data.extend_from_slice(key);
            i
        });
        Arg::Data(offset)
    }
    pub fn buffer(&mut self, size: usize) -> Arg {
        let offset = self.stack;
        self.stack += size;
        Arg::Stack(offset)
    }
    pub fn label(&mut self) -> usize {
        let n = self.labels;
        self.labels += 1;
        n
    }
    pub fn reg(&mut self) -> Arg {
        let n = self.regs;
        self.regs += 1;
        Arg::Reg(n)
    }
    pub fn effect(&mut self, op: Op, args: &[Arg]) {
        self.code.push(Inst { dst: None, op, args: args.to_vec() });
    }
    pub fn copy(&mut self, to: Arg, from: Arg) {
        let Arg::Reg(n) = to else { unreachable!() };
        if to != from {
            self.code.push(Inst { dst: Some(n), op: Op::Copy, args: vec![from] });
        }
    }
    pub fn emit(&mut self, op: Op, args: &[Arg]) -> Arg {
        use Arg::Imm;
        if let (Op::Binary(Bin::WrapAdd), [Arg::Stack(off), Imm(n)]) = (op, args) {
            if let Some(end) = off.checked_add_signed(*n as isize).filter(|p| *p <= self.stack) {
                return Arg::Stack(end);
            }
        }
        if let [Imm(a), Imm(b)] = args {
            match op {
                Op::Compare(c) => return Imm(c.test(*a, *b) as i64),
                Op::Binary(bin) => {
                    let v = match bin {
                        Bin::WrapAdd => Some(a.wrapping_add(*b)),
                        Bin::WrapSub => Some(a.wrapping_sub(*b)),
                        Bin::Add => a.checked_add(*b),
                        Bin::Sub => a.checked_sub(*b),
                        Bin::Mul => a.checked_mul(*b),
                        Bin::And => Some(a & b),
                        Bin::Or => Some(a | b),
                        Bin::Shr => Some(((*a as u64) >> b) as i64),
                        Bin::Shl => Some(a << b),
                        Bin::Div => Some(((*a as u64) / (*b as u64)) as i64),
                        Bin::Rem => Some(((*a as u64) % (*b as u64)) as i64),
                    };
                    if let Some(v) = v {
                        return Imm(v);
                    }
                }
                _ => (),
            }
        }
        let dst = self.regs;
        self.regs += 1;
        self.code.push(Inst { dst: Some(dst), op, args: args.to_vec() });
        Arg::Reg(dst)
    }
    pub fn unless(&mut self, cond: Arg, label: usize, start: usize) {
        if let Arg::Imm(n) = cond {
            if n == 0 {
                self.effect(Op::Jump(label), &[]);
            }
            return;
        }
        // A comparison produced by this condition can feed FLAGS directly.
        if self.code.len() > start {
            let last = self.code.last_mut().unwrap();
            if last.op == Op::EqualBytes && last.dst.map(Arg::Reg) == Some(cond) {
                last.op = Op::Branch(Cond::Ne, label);
                last.dst = None;
                return;
            }
            if let Op::Compare(cc) = last.op {
                if last.dst.map(Arg::Reg) == Some(cond) {
                    last.op = Op::Branch(cc.inverse(), label);
                    last.dst = None;
                    return;
                }
            }
        }
        self.effect(Op::Branch(Cond::Eq, label), &[cond, Arg::Imm(0)]);
    }

    // Backward dataflow over jumps and fallthrough, including loop backedges.
    // Build interference only between a definition and values live after it.
    pub fn allocate(&self) -> Result<Vec<usize>, String> {
        let mut labels = vec![0; self.labels];
        for (i, inst) in self.code.iter().enumerate() {
            if let Op::Label(l) = inst.op {
                labels[l] = i;
            }
        }
        let mut live = vec![BTreeSet::<usize>::new(); self.code.len() + 1];
        let mut edges = vec![BTreeSet::new(); self.regs];
        let mut weights = vec![0usize; self.regs];
        let mut across = vec![false; self.regs];
        let mut pref = vec![None; self.regs];
        // Revisit only instructions whose successor live-in sets changed.
        let mut incoming = vec![Vec::new(); self.code.len()];
        let mut dirty: BTreeSet<_> = (0..self.code.len()).collect();
        for (i, ins) in self.code.iter().enumerate() {
            if let Op::Jump(l) | Op::Branch(_, l) = ins.op {
                incoming[labels[l]].push(i);
            }
            if i > 0 && !matches!(self.code[i - 1].op, Op::Jump(_) | Op::Exit | Op::Return(_)) {
                incoming[i].push(i - 1);
            }
            for a in &ins.args {
                if let Arg::Reg(r) = a {
                    weights[*r] += 1;
                }
            }
        }
        // Allow larger inlined stream programs while bounding total set work.
        let mut budget = 12_000_000usize;
        while let Some(i) = dirty.pop_last() {
            let ins = &self.code[i];
            let mut next = match ins.op {
                Op::Exit | Op::Return(_) | Op::Jump(_) => BTreeSet::new(),
                _ => live[i + 1].clone(),
            };
            if let Op::Jump(l) | Op::Branch(_, l) = ins.op {
                next.extend(live[labels[l]].iter().copied());
            }
            budget = budget.checked_sub(next.len() + 1).ok_or("native dataflow limit exceeded")?;
            if let Some(d) = ins.dst {
                next.remove(&d);
            }
            for a in &ins.args {
                if let Arg::Reg(r) = a {
                    next.insert(*r);
                }
            }
            if next != live[i] {
                live[i] = next;
                for &pred in &incoming[i] {
                    dirty.insert(pred);
                }
            }
        }
        // Definitions and syscalls fall through. Build interference just once
        // from the final live-out sets, after all backedges have converged.
        for (i, ins) in self.code.iter().enumerate() {
            let next = &live[i + 1];
            if let Some(d) = ins.dst {
                for &r in next {
                    if r != d {
                        edges[d].insert(r);
                        edges[r].insert(d);
                    }
                }
                if matches!(ins.op, Op::Copy | Op::Binary(_)) {
                    if let Arg::Reg(src) = ins.args[0] {
                        pref[d] = Some(src);
                    }
                }
            }
            if ins.op == Op::Syscall && ins.args.len() > 4 {
                for &r in next {
                    if Some(r) != ins.dst {
                        across[r] = true;
                    }
                }
            }
        }
        let mut order: Vec<_> = (0..self.regs).collect();
        order.sort_by_key(|&r| std::cmp::Reverse((across[r], weights[r])));
        let mut colors = vec![usize::MAX; self.regs];
        for r in order {
            let used: BTreeSet<_> = edges[r].iter().map(|&s| colors[s]).collect();
            // Colors 6..9 are caller-clobbered by six-argument Linux syscalls.
            let allowed = |c: &usize| !used.contains(c) && !(across[r] && (6..9).contains(c));
            colors[r] = pref[r]
                .map(|s| colors[s])
                .filter(|c| *c != usize::MAX)
                .filter(allowed)
                .unwrap_or_else(|| (0..).find(allowed).unwrap());
        }
        Ok(colors)
    }
}
