//! Linux x86-64 instruction encoder. No assembler or object files.
use super::elf::{BASE, HEADER};
use super::ir::{Arg, Bin, Cond, Inst, Op, Program};
use super::limits;
use Arg::*;
const OUTPUT: usize = 4096;
const AX: u8 = 0;
const CX: u8 = 1;
const DX: u8 = 2;
const SP: u8 = 4;
const SI: u8 = 6;
const DI: u8 = 7;
const POOL: [u8; 12] = [3, 5, 12, 13, 14, 15, 8, 9, 10, SI, DI, 11];

fn cc(c: Cond) -> u8 {
    match c {
        Cond::Eq => 4,
        Cond::Ne => 5,
        Cond::Lt => 12,
        Cond::Ge => 13,
        Cond::Le => 14,
        Cond::Gt => 15,
    }
}

struct Fix {
    end: usize,
    target: usize,
    short: bool,
}
#[derive(Default)]
struct Code {
    bytes: Vec<u8>,
    labels: Vec<usize>,
    fixes: Vec<Fix>,
    data: Vec<(usize, usize)>,
    short: Vec<bool>,
    spill_bytes: usize,
    frame: usize,
    pending: Option<i32>,
    colors: Vec<usize>,
    overflow: usize,
}
impl Code {
    fn byte(&mut self, x: u8) {
        self.bytes.push(x);
    }
    fn word(&mut self, x: i32) {
        self.bytes.extend(x.to_le_bytes());
    }
    fn rex(&mut self, wide: bool, r: u8, b: u8) {
        let bits = 0x40 | ((wide as u8) << 3) | ((r >> 3) << 2) | (b >> 3);
        if bits != 0x40 {
            self.byte(bits);
        }
    }
    fn modrm(&mut self, mode: u8, r: u8, b: u8) {
        self.byte(mode << 6 | (r & 7) << 3 | (b & 7));
    }
    fn rr(&mut self, opcode: u8, d: u8, s: u8) {
        self.rex(true, s, d);
        self.byte(opcode);
        self.modrm(3, s, d);
    }
    fn mov(&mut self, d: u8, s: u8) {
        if d != s {
            self.rr(0x89, d, s);
        }
    }
    fn memory(&mut self, op: u8, wide: bool, r: u8, base: u8, off: i32) {
        let mode = if off == 0 && base & 7 != 5 {
            0
        } else if i8::try_from(off).is_ok() {
            1
        } else {
            2
        };
        if op == 0x88 && (4..8).contains(&r) && base < 8 {
            self.byte(0x40);
        } else {
            self.rex(wide, r, base);
        }
        if op == 0xb6 {
            self.byte(0x0f);
        }
        self.byte(op);
        self.modrm(mode, r, base);
        if base & 7 == 4 {
            self.byte(0x24);
        }
        if mode == 1 {
            self.byte(off as u8);
        } else if mode == 2 {
            self.word(off);
        }
    }
    fn reg(&self, a: Arg) -> Option<u8> {
        if let Reg(n) = a {
            POOL.get(self.colors[n]).copied()
        } else {
            None
        }
    }
    fn spill(&self, n: usize) -> i32 {
        ((self.colors[n] - POOL.len()) * 8) as i32
    }
    fn imm(&mut self, r: u8, n: i64) {
        if n == 0 {
            self.rex(false, r, r);
            self.byte(0x31);
            self.modrm(3, r, r);
        } else if i8::try_from(n).is_ok() {
            self.byte(0x6a);
            self.byte(n as u8);
            self.rex(false, 0, r);
            self.byte(0x58 + (r & 7));
        } else if u32::try_from(n).is_ok() {
            self.rex(false, 0, r);
            self.byte(0xb8 + (r & 7));
            self.word(n as i32);
        } else {
            self.rex(true, 0, r);
            self.byte(0xb8 + (r & 7));
            self.bytes.extend(n.to_le_bytes());
        }
    }
    fn load(&mut self, r: u8, a: Arg) {
        match a {
            Imm(n) => self.imm(r, n),
            Reg(n) => {
                if let Some(s) = self.reg(a) {
                    self.mov(r, s);
                } else {
                    self.memory(0x8b, true, r, SP, self.spill(n));
                }
            }
            Data(offset) => {
                self.rex(false, 0, r);
                self.byte(0xb8 + (r & 7));
                self.data.push((self.bytes.len(), offset));
                self.word(0);
            }
            Stack(off) => self.memory(0x8d, true, r, SP, (off + self.spill_bytes) as i32),
        }
    }
    fn read(&mut self, a: Arg, tmp: u8) -> u8 {
        if let Some(r) = self.reg(a) {
            r
        } else {
            self.load(tmp, a);
            tmp
        }
    }
    fn jump(&mut self, c: Option<u8>, target: usize) {
        let short = self.short.get(self.fixes.len()).copied().unwrap_or(false);
        match (c, short) {
            (None, true) => self.byte(0xeb),
            (None, false) => self.byte(0xe9),
            (Some(cc), true) => self.byte(0x70 + cc),
            (Some(cc), false) => {
                self.byte(0x0f);
                self.byte(0x80 + cc);
            }
        }
        if short {
            self.byte(0);
        } else {
            self.word(0);
        }
        self.fixes.push(Fix { end: self.bytes.len(), target, short });
    }
    fn alu(&mut self, op: u8, d: u8, b: Arg) {
        if let Imm(n) = b {
            if n == 1 && matches!(op, 1 | 0x29) {
                self.rex(true, 0, d);
                self.byte(0xff);
                self.modrm(3, u8::from(op == 0x29), d);
                return;
            }
            if i32::try_from(n).is_ok() {
                let small = i8::try_from(n).is_ok();
                self.rex(true, 0, d);
                self.byte(if small { 0x83 } else { 0x81 });
                self.modrm(3, op >> 3, d);
                if small {
                    self.byte(n as u8);
                } else {
                    self.word(n as i32);
                }
                return;
            }
        }
        let s = self.read(b, CX);
        self.rr(op, d, s);
    }
    fn compare(&mut self, a: Arg, b: Arg) {
        let r = self.read(a, AX);
        if b == Imm(0) {
            self.rr(0x85, r, r);
        } else {
            self.alu(0x39, r, b);
        }
    }
    fn compare_bytes(&mut self, a: &[Arg]) {
        self.load(SI, a[0]);
        self.load(DI, a[2]);
        self.load(CX, a[1]);
        if matches!(a[3],Imm(n) if i32::try_from(n).is_ok()) || self.reg(a[3]).is_some() {
            self.alu(0x39, CX, a[3]);
        } else {
            self.load(DX, a[3]);
            self.rr(0x39, CX, DX);
        }
        // With equal zero lengths, REPE preserves the comparison flags.
        self.bytes.extend([0x75, 2, 0xf3, 0xa6]);
    }
    fn boolean(&mut self, c: u8) {
        // SETcc AL followed by MOVZX EAX,AL.
        self.bytes.extend([0x0f, 0x90 + c, 0xc0, 0x0f, 0xb6, 0xc0]);
    }
    fn binary(&mut self, bin: Bin, d: u8, a: Arg, b: Arg) -> u8 {
        use Bin::*;
        if matches!(bin, Min | Max) {
            let out = if self.reg(b) == Some(d) { AX } else { d };
            self.load(out, a);
            let r = self.read(b, CX);
            self.rr(0x39, out, r);
            self.rex(true, out, r);
            self.bytes.extend([0x0f, if bin == Min { 0x4f } else { 0x4c }]); // cmovg/l
            self.modrm(3, out, r);
            return out;
        }
        if matches!(bin, SignedDiv | SignedRem) {
            self.load(AX, a);
            self.load(CX, b);
            self.rr(0x85, CX, CX);
            self.jump(Some(4), self.overflow);
            // IDIV also faults on MIN / -1, even for the remainder.
            self.alu(0x39, CX, Imm(-1));
            self.bytes.extend([0x75, 0]); // jne safe
            let end = self.bytes.len();
            self.mov(DX, AX);
            self.bytes.extend([0x48, 0xf7, 0xda]); // neg rdx
            self.jump(Some(0), self.overflow);
            self.bytes[end - 1] = (self.bytes.len() - end) as u8;
            self.bytes.extend([0x48, 0x99, 0x48, 0xf7, 0xf9]); // cqo; idiv rcx
            return if bin == SignedDiv { AX } else { DX };
        }
        if matches!(bin, Div | Rem) {
            self.load(AX, a);
            self.imm(DX, 0);
            let s = self.read(b, CX);
            self.rex(true, 0, s);
            self.byte(0xf7);
            self.modrm(3, 6, s);
            return if bin == Div { AX } else { DX };
        }
        if bin == WrapAdd {
            if let (Stack(off), Some(index)) = (a, self.reg(b)) {
                let disp = off + self.spill_bytes;
                let mode = if disp == 0 {
                    0
                } else if disp < 128 {
                    1
                } else {
                    2
                };
                self.byte(0x48 | ((d >> 3) << 2) | ((index >> 3) << 1));
                self.byte(0x8d);
                self.modrm(mode, d, SP);
                self.byte((index & 7) << 3 | SP);
                if mode == 1 {
                    self.byte(disp as u8);
                } else if mode == 2 {
                    self.word(disp as i32);
                }
                return d;
            }
        }
        let r = if self.reg(b) == Some(d) && a != b { AX } else { d };
        self.load(r, a);
        match bin {
            Mul => {
                let s = self.read(b, CX);
                self.rex(true, r, s);
                self.bytes.extend([0x0f, 0xaf]);
                self.modrm(3, r, s);
            }
            Shl | Shr => {
                let Imm(n) = b else { unreachable!() };
                self.rex(true, 0, r);
                self.byte(0xc1);
                self.modrm(3, if bin == Shl { 4 } else { 5 }, r);
                self.byte(n as u8);
            }
            _ => self.alu(
                match bin {
                    Add | WrapAdd => 1,
                    Sub | WrapSub => 0x29,
                    And => 0x21,
                    Or => 9,
                    _ => unreachable!(),
                },
                r,
                b,
            ),
        }
        if matches!(bin, Add | Sub | Mul) {
            self.jump(Some(0), self.overflow);
        }
        r
    }
    fn syscall(&mut self, args: &[Arg]) {
        for (&arg, r) in args[1..].iter().zip([DI, SI, DX]) {
            self.load(r, arg);
        }
        // Stage high arguments before overwriting their possible source registers.
        for (&a, tmp) in args.iter().skip(4).zip([AX, CX, 11]) {
            if matches!(a, Reg(_)) {
                self.load(tmp, a);
            }
        }
        for ((&a, tmp), r) in args.iter().skip(4).zip([AX, CX, 11]).zip([10, 8, 9]) {
            if matches!(a, Reg(_)) {
                self.mov(r, tmp);
            } else {
                self.load(r, a);
            }
        }
        self.load(AX, args[0]);
        self.bytes.extend([0x0f, 0x05]);
    }
    fn new_label(&mut self) -> usize {
        self.labels.push(0);
        self.labels.len() - 1
    }
    // Reserve the last word and page of the frame for the pending byte
    // count and data. The allocator excludes syscall scratch registers here.
    fn flush(&mut self) {
        let Some(off) = self.pending else { return };
        let again = self.new_label();
        let interrupted = self.new_label();
        let done = self.new_label();
        let error = self.new_label();
        self.memory(0x8b, true, DX, SP, off);
        self.rr(0x85, DX, DX);
        self.jump(Some(4), done);
        self.memory(0x8d, true, SI, SP, off + 8);
        // DX owns the byte count until the buffer drains. Reuse the
        // pending slot for the same retry budget as write_all.
        self.imm(AX, 8);
        self.memory(0x89, true, AX, SP, off);
        self.imm(DI, 1);
        self.labels[again] = self.bytes.len();
        self.imm(AX, 1);
        self.bytes.extend([0x0f, 0x05]);
        self.alu(0x39, AX, Imm(-4)); // EINTR
        self.jump(Some(4), interrupted);
        self.rr(0x85, AX, AX);
        self.jump(Some(14), error);
        self.rr(1, SI, AX);
        self.rr(0x29, DX, AX);
        self.jump(Some(5), again);
        self.memory(0x89, true, DX, SP, off);
        self.jump(None, done);
        self.labels[interrupted] = self.bytes.len();
        self.memory(0x8b, true, AX, SP, off);
        self.alu(0x29, AX, Imm(1));
        self.memory(0x89, true, AX, SP, off);
        self.jump(Some(13), again);
        self.labels[error] = self.bytes.len();
        self.syscall(&[Imm(60), Imm(4)]);
        self.labels[done] = self.bytes.len();
    }
    fn io(&mut self, args: &[Arg]) {
        // The private write_all loop accepts partial writes. If a slice
        // won't fit, drain pending data and write that slice directly.
        let (Some(off), [Imm(1), Imm(1), address, size]) = (self.pending, args) else {
            self.flush();
            return self.syscall(args);
        };
        let direct = self.new_label();
        let done = self.new_label();
        self.memory(0x8b, true, DX, SP, off);
        self.imm(AX, OUTPUT as i64);
        self.rr(0x29, AX, DX);
        self.load(CX, *size);
        self.rr(0x39, CX, AX);
        self.jump(Some(7), direct); // unsigned length > remaining
        self.memory(0x8d, true, DI, SP, off + 8);
        self.rr(1, DI, DX);
        self.rr(1, DX, CX);
        self.memory(0x89, true, DX, SP, off);
        self.load(SI, *address);
        self.mov(AX, CX);
        self.bytes.extend([0xf3, 0xa4]); // rep movsb
        self.jump(None, done);
        self.labels[direct] = self.bytes.len();
        self.flush();
        self.syscall(args);
        self.labels[done] = self.bytes.len();
    }
    fn instruction(&mut self, ins: &Inst, slow: Option<usize>) {
        let a = &ins.args;
        let dst = ins.dst.and_then(|n| self.reg(Reg(n))).unwrap_or(AX);
        let value = match ins.op {
            Op::Label(l) => {
                self.labels[l] = self.bytes.len();
                return;
            }
            Op::Jump(l) => {
                self.jump(None, l);
                return;
            }
            Op::Branch(c, l) => {
                if a.len() == 4 {
                    self.compare_bytes(a);
                } else {
                    self.compare(a[0], a[1]);
                }
                self.jump(Some(cc(c)), l);
                return;
            }
            Op::Exit => {
                self.flush();
                self.syscall(&[Imm(60), a[0]]);
                return;
            }
            Op::Copy => {
                self.load(dst, a[0]);
                dst
            }
            Op::Binary(bin) => self.binary(bin, dst, a[0], a[1]),
            Op::Compare(c) => {
                self.compare(a[0], a[1]);
                self.boolean(cc(c));
                AX
            }
            Op::ArgCount | Op::Argument => {
                // The entry stack holds argc, argv[0] (the executable), then
                // the user's arguments. The fixed frame includes all spills.
                self.memory(0x8b, true, CX, SP, self.frame as i32);
                self.alu(0x29, CX, Imm(1));
                self.jump(Some(12), self.overflow);
                if ins.op == Op::Argument {
                    self.load(AX, a[0]);
                    self.rr(0x39, AX, CX);
                    self.jump(Some(3), self.overflow); // unsigned >=, including negatives
                    self.bytes.extend([0x48, 0x8b, 0x84, 0xc4]); // mov rax,[rsp+rax*8+disp32]
                    self.word(self.frame as i32 + 16);
                    AX
                } else {
                    CX
                }
            }
            Op::EqualBytes => {
                self.compare_bytes(a);
                self.boolean(4);
                AX
            }
            Op::Syscall => {
                self.io(a);
                if ins.dst.is_none() {
                    return;
                }
                AX
            }
            Op::IndexedLoad(_) | Op::IndexedStore => {
                // Nonnegative, in-range indexes take the fast path. For
                // -len..-1, adding len wraps to the normalized offset and
                // sets carry. Neither positive overflow nor an index below
                // -len sets carry (lengths fit in signed words).
                let index = if let Some(target) = slow {
                    let r = self.read(a[1], AX);
                    self.alu(0x39, r, a[2]);
                    self.jump(Some(3), target);
                    r
                } else {
                    self.load(AX, a[1]);
                    // Require ADD even for length one, since INC preserves CF.
                    let len = self.read(a[2], CX);
                    self.rr(1, AX, len);
                    self.jump(Some(3), self.overflow);
                    AX
                };
                let base = self.read(a[0], CX);
                let byte = ins.op == Op::IndexedLoad(1);
                let store = ins.op == Op::IndexedStore;
                let r = if store { self.read(a[3], DX) } else { dst };
                // SIB addressing, scale 1 for bytes or 8 for signed words.
                // RBP and R13 as base require an explicit zero displacement.
                let disp = u8::from(base & 7 == 5);
                self.byte(0x48 | ((r >> 3) << 2) | ((index >> 3) << 1) | (base >> 3));
                if byte {
                    self.bytes.extend([0x0f, 0xb6]);
                } else {
                    self.byte(if store { 0x89 } else { 0x8b });
                }
                self.modrm(disp, r, SP);
                self.byte(if byte { 0 } else { 0xc0 } | ((index & 7) << 3) | (base & 7));
                if disp != 0 {
                    self.byte(0);
                }
                if store {
                    return;
                }
                dst
            }
            Op::Load(width) => {
                let p = self.read(a[0], AX);
                self.memory(if width == 1 { 0xb6 } else { 0x8b }, width == 8, dst, p, 0);
                dst
            }
            Op::Store(width) => {
                let p = self.read(a[0], AX);
                let r = self.read(a[1], CX);
                self.memory(if width == 1 { 0x88 } else { 0x89 }, width == 8, r, p, 0);
                return;
            }
        };
        if let Some(n) = ins.dst {
            if let Some(r) = self.reg(Reg(n)) {
                self.mov(r, value);
            } else {
                self.memory(0x89, true, value, SP, self.spill(n));
            }
        }
    }
}

pub fn emit(ir: &Program) -> Result<(Vec<u8>, usize), String> {
    ir.verify()?;
    let mut code = Code {
        colors: ir.allocate()?,
        overflow: ir.labels,
        labels: vec![0; ir.labels + 1],
        ..Code::default()
    };
    code.spill_bytes =
        code.colors.iter().max().map_or(0, |c| (c + 1).saturating_sub(POOL.len()) * 8);
    let mut frame = ir.stack + code.spill_bytes;
    if ir.buffered && ir.code.iter().any(|i| i.op == Op::Syscall && i.args.first() == Some(&Imm(1)))
    {
        code.pending = Some(frame as i32);
        frame += 8 + OUTPUT;
    }
    code.frame = frame;
    limits::check(frame, limits::FRAME, "frame")?;
    let mut passes = limits::PASSES;
    loop {
        limits::charge(&mut passes, 1, "branch relaxation")?;
        code.bytes.clear();
        code.fixes.clear();
        code.data.clear();
        if frame > 0 {
            code.alu(0x29, SP, Imm(frame as i64));
        }
        code.labels.truncate(ir.labels + 1);
        if let Some(off) = code.pending {
            code.imm(AX, 0);
            code.memory(0x89, true, AX, SP, off);
        }
        // Place negative-index handling outside the hot loop. Both paths
        // include the same load/store and spill code before rejoining.
        let mut slow_paths = Vec::new();
        for ins in &ir.code {
            if matches!(ins.op, Op::IndexedLoad(_) | Op::IndexedStore) {
                let target = code.new_label();
                code.instruction(ins, Some(target));
                let resume = code.new_label();
                code.labels[resume] = code.bytes.len();
                slow_paths.push((target, resume, ins));
            } else {
                code.instruction(ins, None);
            }
            limits::check(code.bytes.len(), limits::CODE, "code size")?;
        }
        for (target, resume, ins) in slow_paths {
            code.labels[target] = code.bytes.len();
            code.instruction(ins, None);
            code.jump(None, resume);
            limits::check(code.bytes.len(), limits::CODE, "code size")?;
        }
        code.labels[ir.labels] = code.bytes.len();
        if code.fixes.iter().any(|f| f.target == ir.labels) {
            code.flush();
            code.syscall(&[Imm(60), Imm(4)]);
        }
        limits::check(code.bytes.len(), limits::CODE, "code size")?;
        let mut changed = false;
        code.short.resize(code.fixes.len(), false);
        for (i, f) in code.fixes.iter().enumerate() {
            let delta = (code.labels[f.target] as i64) - (f.end as i64);
            if !ir.unoptimized && !f.short && i8::try_from(delta).is_ok() {
                code.short[i] = true;
                changed = true;
            }
            if f.short {
                code.bytes[f.end - 1] =
                    i8::try_from(delta).map_err(|_| "short branch overflow")? as u8;
            } else {
                code.bytes[f.end - 4..f.end].copy_from_slice(
                    &i32::try_from(delta).map_err(|_| "branch overflow")?.to_le_bytes(),
                );
            }
        }
        if !changed {
            break;
        }
    }
    for (at, offset) in code.data {
        let ptr = BASE + (HEADER + code.bytes.len() + offset) as u64;
        code.bytes[at..at + 4].copy_from_slice(
            &u32::try_from(ptr).map_err(|_| "data address overflow")?.to_le_bytes(),
        );
    }
    Ok((super::elf::image(&code.bytes, &ir.data), code.spill_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_live_values_require_distinct_spill_slots() {
        let mut p = Program::default();
        let values: Vec<_> = (0..16).map(|i| p.emit(Op::Copy, &[Imm(i)])).collect();
        let mut sum = values[0];
        for &arg in &values[1..] {
            sum = p.emit(Op::Binary(Bin::Add), &[sum, arg]);
        }
        p.effect(Op::Exit, &[sum]);
        p.verify().unwrap();
        let colors = p.allocate().unwrap();
        let occupied = colors[..16].iter().collect::<std::collections::BTreeSet<_>>();
        assert_eq!(occupied.len(), 16);
        assert!(colors.iter().any(|&c| c >= POOL.len()));
        emit(&p).unwrap();
    }

    #[test]
    fn batch_reuses_scratch_only_outside_clobber_sites() {
        for clobber in [false, true] {
            let mut p = Program::default();
            p.buffered = true;
            p.policy = super::super::Policy::TRUSTED;
            let values: Vec<_> = (0..12).map(|i| p.emit(Op::Copy, &[Imm(i)])).collect();
            if clobber {
                let ptr = p.literal("ok");
                p.effect(Op::Syscall, &[Imm(1), Imm(1), ptr, Imm(2)]);
            }
            let mut sum = values[0];
            for &arg in &values[1..] {
                sum = p.emit(Op::Binary(Bin::Add), &[sum, arg]);
            }
            p.effect(Op::Exit, &[sum]);
            p.verify().unwrap();
            let colors = p.allocate().unwrap();
            let scratch = colors[..12].iter().filter(|&&c| (9..12).contains(&c)).count();
            assert_eq!(scratch, if clobber { 0 } else { 3 });
            emit(&p).unwrap();
        }
    }

    // GNU binutils is a test oracle only. It never supplies instructions.
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn binutils_decodes_operand_widths_registers_and_branches() {
        let mut c = Code::default();
        c.imm(12, -129);
        c.imm(13, -128);
        c.imm(14, 127);
        c.imm(15, 128);
        c.imm(9, 1i64 << 32);
        c.memory(0x88, false, 5, SP, 127);
        c.memory(0x89, false, 12, 13, 128);
        c.memory(0x8b, true, 13, 12, -129);
        c.memory(0xb6, false, 8, 5, 0);
        c.short = vec![true, false];
        c.jump(None, 0);
        c.jump(Some(5), 0);
        c.syscall(&[Imm(1), Imm(1), Imm(4096), Imm(32)]);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("code");
        std::fs::write(&path, &c.bytes).unwrap();
        let decoded = std::process::Command::new("objdump")
            .args(["-D", "-b", "binary", "-m", "i386:x86-64", "-Mintel", "--no-show-raw-insn"])
            .arg(path)
            .env("LC_ALL", "C")
            .output()
            .unwrap();
        assert!(decoded.status.success());
        let text = String::from_utf8(decoded.stdout).unwrap();
        let rows: Vec<_> = text
            .lines()
            .filter_map(|line| {
                let (address, op) = line.split_once(':')?;
                Some((
                    usize::from_str_radix(address.trim(), 16).ok()?,
                    op.split_whitespace().collect::<String>(),
                ))
            })
            .collect();
        let expected = [
            "movabsr12,0xffffffffffffff7f",
            "push0xffffffffffffff80",
            "popr13",
            "push0x7f",
            "popr14",
            "movr15d,0x80",
            "movabsr9,0x100000000",
            "movBYTEPTR[rsp+0x7f],bpl",
            "movDWORDPTR[r13+0x80],r12d",
            "movr13,QWORDPTR[r12-0x81]",
            "movzxr8d,BYTEPTR[rbp+0x0]",
        ];
        for (i, op) in expected.iter().enumerate() {
            assert_eq!(&rows[i].1, op, "{text}");
        }
        for (i, mnemonic, width) in [(11, "jmp", 2), (12, "jne", 6)] {
            assert_eq!(rows[i + 1].0 - rows[i].0, width);
            assert_eq!(rows[i].1, format!("{mnemonic}0x{:x}", rows[i + 1].0));
        }
        assert_eq!(
            rows[13..].iter().map(|(_, op)| op.as_str()).collect::<Vec<_>>(),
            [
                "push0x1",
                "poprdi",
                "movesi,0x1000",
                "push0x20",
                "poprdx",
                "push0x1",
                "poprax",
                "syscall"
            ],
            "{text}"
        );
    }
}
