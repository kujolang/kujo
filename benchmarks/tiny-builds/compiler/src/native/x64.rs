//! Linux x86-64 instruction encoder. No assembler or object files.
use super::ir::{Arg, Bin, Cond, Inst, Op, Program};
use Arg::*;
const BASE: u64 = 0x400000;
const HEADER: usize = 64 + 56;
const AX: u8 = 0;
const CX: u8 = 1;
const DX: u8 = 2;
const SP: u8 = 4;
const SI: u8 = 6;
const DI: u8 = 7;
const POOL: [u8; 9] = [3, 5, 12, 13, 14, 15, 8, 9, 10];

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
    call: bool,
}
#[derive(Default)]
struct Code {
    bytes: Vec<u8>,
    labels: Vec<usize>,
    fixes: Vec<Fix>,
    data: Vec<(usize, usize)>,
    short: Vec<bool>,
    broadcasts: Vec<i64>,
    frame: usize,
    pushed: usize,
    spill_bytes: usize,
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
        ((self.colors[n] - POOL.len()) * 8 + self.pushed) as i32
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
            Stack(off) => {
                self.memory(0x8d, true, r, SP, (off + self.spill_bytes + self.pushed) as i32)
            }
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
        self.fixes.push(Fix { end: self.bytes.len(), target, short, call: false });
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
    // Linux syscalls preserve XMM registers.
    fn broadcast(&mut self, value: Arg, vector: u8) {
        if let Imm(n) = value {
            self.imm(CX, n * 0x01010101);
        } else {
            self.load(CX, value);
            self.bytes.extend([0x69, 0xc9, 1, 1, 1, 1]); // imul ecx,ecx,0x01010101
        }
        self.bytes.extend([0x66, 0x0f, 0x6e, 0xc1 | vector << 3]); // movd
        self.bytes.extend([0x66, 0x0f, 0x70, 0xc0 | vector << 3 | vector, 0]); // pshufd
    }
    fn instruction(&mut self, ins: &Inst) {
        let a = &ins.args;
        let dst = ins.dst.and_then(|n| self.reg(Reg(n))).unwrap_or(AX);
        let value = match ins.op {
            Op::Call(target) => {
                // Arguments go right to left. Include previously pushed words
                // when loading spills and stack-relative buffer addresses.
                for &arg in a.iter().rev() {
                    let r = self.read(arg, AX);
                    self.rex(false, 0, r);
                    self.byte(0x50 + (r & 7));
                    self.pushed += 8;
                }
                self.pushed = 0;
                self.byte(0xe8);
                self.word(0);
                self.fixes.push(Fix { end: self.bytes.len(), target, short: false, call: true });
                AX
            }
            Op::Enter => {
                for r in POOL {
                    self.rex(false, 0, r);
                    self.byte(0x50 + (r & 7));
                }
                if self.spill_bytes > 0 {
                    self.alu(0x29, SP, Imm(self.spill_bytes as i64));
                }
                return;
            }
            Op::Param(index) => {
                // Skip the private spill frame, saved registers and return PC.
                let offset = self.spill_bytes + (POOL.len() + 1 + index) * 8;
                self.memory(0x8b, true, dst, SP, offset as i32);
                dst
            }
            Op::Return(words) => {
                if let Some(&result) = a.first() {
                    self.load(AX, result);
                }
                if self.spill_bytes > 0 {
                    self.alu(0x01, SP, Imm(self.spill_bytes as i64));
                }
                for r in POOL.into_iter().rev() {
                    self.rex(false, 0, r);
                    self.byte(0x58 + (r & 7));
                }
                self.byte(0xc2);
                self.bytes.extend(((words * 8) as u16).to_le_bytes());
                return;
            }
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
            Op::EqualBytes => {
                self.compare_bytes(a);
                self.boolean(4);
                AX
            }
            Op::Syscall => {
                self.syscall(a);
                if ins.dst.is_none() {
                    return;
                }
                AX
            }
            Op::InitialStack => {
                self.memory(0x8d, true, dst, SP, self.frame as i32);
                dst
            }
            Op::Skip32 | Op::SkipEither32 => {
                // Skip complete 32-byte blocks that lack the requested byte.
                // DI = base, DX = available bytes, CX = byte, AX = offset.
                self.load(DI, a[0]);
                self.load(DX, a[1]);
                self.load(CX, a[2]);
                self.bytes.extend([0x66, 0x0f, 0x6e, 0xc1]); // movd xmm0,ecx
                self.bytes.extend([0xc4, 0xe2, 0x7d, 0x78, 0xc0]); // vpbroadcastb
                if a.len() >= 4 {
                    self.load(CX, a[3]);
                    self.bytes.extend([0x66, 0x0f, 0x6e, 0xc9]); // movd xmm1,ecx
                    self.bytes.extend([0xc4, 0xe2, 0x7d, 0x78, 0xc9]); // vpbroadcastb
                }
                self.bytes.extend([0x31, 0xc0]); // xor eax,eax
                if a.len() == 5 {
                    self.load(CX, a[4]);
                    self.bytes.extend([0x48, 0x85, 0xc9, 0x74, 0]); // test rcx,rcx; jz avx2
                    let narrow = self.bytes.len();
                    // Broadcast the same two keys into all 64 lanes.
                    self.bytes.extend([0x62, 0xf2, 0x7d, 0x48, 0x78, 0xc0]);
                    self.bytes.extend([0x62, 0xf2, 0x7d, 0x48, 0x78, 0xc9]);
                    let scan = self.bytes.len();
                    self.bytes.extend([0x48, 0x83, 0xfa, 64, 0x72, 0]); // jb tail
                    let tail = self.bytes.len();
                    // vmovdqu64 zmm2,[rdi+rax]; vpcmpeqb k1/k2,zmm0/1,zmm2
                    self.bytes.extend([0x62, 0xf1, 0xfe, 0x48, 0x6f, 0x14, 0x07]);
                    self.bytes.extend([0x62, 0xf1, 0x7d, 0x48, 0x74, 0xca]);
                    self.bytes.extend([0x62, 0xf1, 0x75, 0x48, 0x74, 0xd2]);
                    self.bytes.extend([0xc4, 0xe1, 0xf8, 0x98, 0xca, 0x75, 0]); // kortestq
                    let hit = self.bytes.len();
                    self.bytes.extend([0x48, 0x83, 0xc0, 64, 0x48, 0x83, 0xea, 64, 0xeb, 0]);
                    let done = self.bytes.len();
                    self.bytes[done - 1] = (scan as isize - done as isize) as u8;
                    for pos in [narrow, tail, hit] {
                        self.bytes[pos - 1] = (done - pos) as u8;
                    }
                }
                if ins.op == Op::SkipEither32 {
                    // Check four independent vectors per branch. On a hit,
                    // the 32-byte loop below finds the first matching block.
                    let block = self.bytes.len();
                    self.bytes.extend([0x48, 0x81, 0xfa, 128, 0, 0, 0, 0x72, 0]);
                    let tail = self.bytes.len();
                    for lane in 0..4u8 {
                        // ymm6 = load(base + offset + displacement)
                        self.bytes.extend([0xc5, 0xfe, 0x6f, 0x74, 0x07, lane * 32]);
                        // Compare both keys, then union into ymm2..ymm5.
                        let dst = lane + 2;
                        self.bytes.extend([0xc5, 0xfd, 0x74, 0xc6 | (dst << 3)]);
                        self.bytes.extend([0xc5, 0xf5, 0x74, 0xfe]);
                        self.bytes.extend([0xc5, 0xfd ^ (dst << 3), 0xeb, 0xc7 | (dst << 3)]);
                    }
                    self.bytes.extend([0xc5, 0xed, 0xeb, 0xd3]); // vpor ymm2,ymm2,ymm3
                    self.bytes.extend([0xc5, 0xdd, 0xeb, 0xe5]); // vpor ymm4,ymm4,ymm5
                    self.bytes.extend([0xc5, 0xed, 0xeb, 0xd4]); // vpor ymm2,ymm2,ymm4
                    self.bytes.extend([0xc5, 0xfd, 0xd7, 0xca, 0x85, 0xc9, 0x75, 0]);
                    let hit = self.bytes.len();
                    self.bytes.extend([0x48, 0x83, 0xe8, 0x80]); // sub rax,-128
                    self.bytes.extend([0x48, 0x83, 0xc2, 0x80]); // add rdx,-128
                    self.bytes.extend([0xeb, 0]);
                    let end = self.bytes.len();
                    assert!(end - block <= 128);
                    self.bytes[end - 1] = (block as isize - end as isize) as u8;
                    self.bytes[tail - 1] = (end - tail) as u8;
                    self.bytes[hit - 1] = (end - hit) as u8;
                }
                let top = self.bytes.len();
                self.bytes.extend([0x48, 0x83, 0xea, 32]); // sub rdx,32
                self.bytes.extend([0x72, 0]); // jb done
                let tail = self.bytes.len();
                if a.len() >= 4 {
                    self.bytes.extend([0xc5, 0x7e, 0x6f, 0x14, 0x07]); // vmovdqu ymm10,[rdi+rax]
                    self.bytes.extend([0xc4, 0x41, 0x7d, 0x74, 0xc2]); // vpcmpeqb ymm8,ymm0,ymm10
                    self.bytes.extend([0xc4, 0x41, 0x75, 0x74, 0xca]); // vpcmpeqb ymm9,ymm1,ymm10
                    self.bytes.extend([0xc4, 0x41, 0x3d, 0xeb, 0xc1]); // vpor ymm8,ymm8,ymm9
                    self.bytes.extend([0xc4, 0xc1, 0x7d, 0xd7, 0xc8]); // vpmovmskb ecx,ymm8
                } else {
                    self.bytes.extend([0xc5, 0xfd, 0x74, 0x0c, 0x07]); // vpcmpeqb ymm1,ymm0,[rdi+rax]
                    self.bytes.extend([0xc5, 0xfd, 0xd7, 0xc9]); // vpmovmskb ecx,ymm1
                }
                self.bytes.extend([0x85, 0xc9, 0x75, 0]); // test ecx,ecx / jnz done
                let hit = self.bytes.len();
                self.bytes.extend([0x48, 0x83, 0xc0, 32]); // add rax,32
                self.bytes.extend([0xeb, 0]);
                let done = self.bytes.len();
                self.bytes[done - 1] = (top as isize - done as isize) as u8;
                self.bytes[tail - 1] = (done - tail) as u8;
                self.bytes[hit - 1] = (done - hit) as u8;
                self.bytes.extend([0xc5, 0xf8, 0x77]); // vzeroupper
                AX
            }
            Op::Mask32 | Op::Greater32 => {
                self.load(DI, a[0]);
                self.load(CX, a[1]);
                self.bytes.extend([0xc5, 0xf9, 0x6e, 0xc1]); // vmovd xmm0,ecx
                self.bytes.extend([0xc4, 0xe2, 0x7d, 0x78, 0xc0]); // vpbroadcastb
                self.bytes.extend([0xc5, 0xfe, 0x6f, 0x0f]); // vmovdqu ymm1,[rdi]
                let op = if ins.op == Op::Greater32 { 0x64 } else { 0x74 };
                self.bytes.extend([0xc5, 0xf5, op, 0xc0]); // compare signed bytes
                self.bytes.extend([0xc5, 0xfd, 0xd7, 0xc0]); // vpmovmskb eax,ymm0
                self.bytes.extend([0xc5, 0xf8, 0x77]);
                AX
            }
            Op::WideBytes => {
                // AVX2 is the baseline. Check OSXSAVE before XGETBV and
                // require SSE/YMM, opmask and both ZMM state components.
                self.bytes.extend([0x53, 0xb8, 1, 0, 0, 0, 0x0f, 0xa2]);
                self.bytes.extend([0x31, 0xc0, 0x0f, 0xba, 0xe1, 27, 0x73, 0]);
                let no_os = self.bytes.len();
                self.bytes.extend([0x31, 0xc9, 0x0f, 0x01, 0xd0, 0x24, 0xe6, 0x3c, 0xe6]);
                self.bytes.extend([0xb8, 0, 0, 0, 0, 0x75, 0]);
                let no_state = self.bytes.len();
                self.bytes.extend([0xb0, 7, 0x0f, 0xa2]); // leaf 7, subleaf 0
                self.bytes.extend([0x81, 0xe3, 0, 0, 1, 0x40]); // AVX512F and AVX512BW
                self.bytes.extend([0x31, 0xc0, 0x81, 0xfb, 0, 0, 1, 0x40, 0x0f, 0x94, 0xc0]);
                let done = self.bytes.len();
                self.bytes[no_os - 1] = (done - no_os) as u8;
                self.bytes[no_state - 1] = (done - no_state) as u8;
                self.byte(0x5b);
                AX
            }
            Op::CpuIdB => {
                self.load(AX, a[0]);
                // RBX may hold a live value. ECX selects subleaf zero.
                self.bytes.extend([0x53, 0x31, 0xc9, 0x0f, 0xa2, 0x89, 0xd8, 0x5b]);
                AX
            }
            Op::Tally128 => {
                // Count a byte in complete 128-byte groups, keeping the
                // invariant broadcast live and reducing four masks per trip.
                self.load(DI, a[0]);
                self.load(DX, a[1]);
                self.load(CX, a[2]);
                self.bytes.extend([0xc5, 0xf9, 0x6e, 0xc1]);
                self.bytes.extend([0xc4, 0xe2, 0x7d, 0x78, 0xc0]);
                self.bytes.extend([0x31, 0xc0]); // xor eax,eax
                self.bytes.extend([0x48, 0xc1, 0xea, 7]); // shr rdx,7
                self.bytes.extend([0x74, 0]);
                let top = self.bytes.len();
                for off in [0, 32, 64, 96] {
                    self.bytes.extend([0xc5, 0xfd, 0x74, 0x4f, off]); // vpcmpeqb
                    self.bytes.extend([0xc5, 0xfd, 0xd7, 0xc9]); // vpmovmskb
                    self.bytes.extend([0xf3, 0x0f, 0xb8, 0xc9]); // popcnt ecx,ecx
                    self.bytes.extend([0x48, 0x01, 0xc8]); // add rax,rcx
                }
                self.bytes.extend([0x48, 0x83, 0xef, 0x80]); // sub rdi,-128
                self.bytes.extend([0x48, 0xff, 0xca, 0x75, 0]); // dec rdx / jnz
                let end = self.bytes.len();
                self.bytes[top - 1] = (end - top) as u8;
                self.bytes[end - 1] = (top as isize - end as isize) as u8;
                self.bytes.extend([0xc5, 0xf8, 0x77]);
                AX
            }
            Op::Mask64 => {
                // AVX2. Compare two 32-byte lanes. Scratch xmm0/1 leave
                // the constant broadcasts held in xmm2..7 intact.
                self.load(DI, a[0]);
                self.load(CX, a[1]);
                self.bytes.extend([0x66, 0x0f, 0x6e, 0xc1]); // movd xmm0,ecx
                self.bytes.extend([0xc4, 0xe2, 0x7d, 0x78, 0xc0]); // vpbroadcastb
                self.bytes.extend([0xc5, 0xfd, 0x74, 0x0f]); // vpcmpeqb ymm1,ymm0,[rdi]
                self.bytes.extend([0xc5, 0xfd, 0x74, 0x47, 32]); // second lane
                self.bytes.extend([0xc5, 0xfd, 0xd7, 0xc1]); // vpmovmskb eax,ymm1
                self.bytes.extend([0xc5, 0xfd, 0xd7, 0xc8]); // vpmovmskb ecx,ymm0
                self.bytes.extend([0x48, 0xc1, 0xe1, 32, 0x48, 0x09, 0xc8]);
                self.bytes.extend([0xc5, 0xf8, 0x77]); // vzeroupper
                AX
            }
            Op::Mask16 | Op::Greater16 => {
                self.load(AX, a[0]);
                let vector =
                    if let Some(index) = self.broadcasts.iter().position(|&n| a[1] == Imm(n)) {
                        index as u8 + 2
                    } else {
                        self.broadcast(a[1], 1);
                        1
                    };
                self.bytes.extend([0xf3, 0x0f, 0x6f, 0x00]); // movdqu
                let compare = if ins.op == Op::Mask16 { 0x74 } else { 0x64 }; // pcmpeqb / pcmpgtb
                self.bytes.extend([0x66, 0x0f, compare, 0xc0 | vector]);
                self.bytes.extend([0x66, 0x0f, 0xd7, 0xc0]); // pmovmskb
                AX
            }
            Op::VectorLoad(slot) | Op::VectorStore(slot) => {
                self.load(AX, a[0]);
                let opcode = if matches!(ins.op, Op::VectorLoad(_)) { 0x6f } else { 0x7f };
                // MOVDQU xmm8..15, [rax] or the reverse direction.
                self.bytes.extend([0xf3, 0x44, 0x0f, opcode, slot << 3]);
                return;
            }
            Op::VectorBinary(opcode, to, from) => {
                self.bytes.extend([0x66, 0x45, 0x0f]);
                if opcode == 0 {
                    self.byte(0x38);
                } // PSHUFB
                self.bytes.extend([opcode, 0xc0 | (to << 3) | from]);
                return;
            }
            Op::Swap32 => {
                self.load(AX, a[0]);
                self.bytes.extend([0x0f, 0xc8]); // bswap eax, zero extends
                AX
            }
            Op::Popcount | Op::FirstBit => {
                self.load(AX, a[0]);
                if ins.op == Op::Popcount {
                    self.bytes.extend([0xf3, 0x48, 0x0f, 0xb8, 0xc0]); // popcnt
                } else {
                    self.bytes.extend([0x48, 0x0f, 0xbc, 0xc0]); // bsf, nonzero operand
                }
                AX
            }
            Op::Load(width) => {
                let p = self.read(a[0], AX);
                self.memory(if width == 1 { 0xb6 } else { 0x8b }, width == 8, dst, p, 0);
                dst
            }
            Op::CopyBytes => {
                self.load(DI, a[0]);
                self.load(SI, a[1]);
                self.load(CX, a[2]);
                self.bytes.extend([0xf3, 0xa4]); // rep movsb
                return;
            }
            Op::ClearBytes => {
                self.load(DI, a[0]);
                self.load(CX, a[1]);
                self.bytes.extend([0x31, 0xc0, 0xf3, 0xaa]); // xor eax,eax / rep stosb
                return;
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

pub fn emit(ir: &Program) -> Result<Vec<u8>, String> {
    let mut code = Code {
        colors: ir.allocate()?,
        overflow: ir.labels,
        labels: vec![0; ir.labels + 1],
        ..Code::default()
    };
    code.spill_bytes =
        code.colors.iter().max().map_or(0, |c| (c + 1).saturating_sub(POOL.len()) * 8);
    let frame = ir.stack + code.spill_bytes;
    code.frame = frame;
    // The two-key vector scan uses ymm2..7 as scratch, including their
    // lower halves. Do not keep constants in them across scans or calls.
    let cache_masks = !ir.code.iter().any(|ins| ins.op == Op::SkipEither32);
    for ins in &ir.code {
        if cache_masks && matches!(ins.op, Op::Mask16 | Op::Greater16) {
            if let Imm(value @ 0..=255) = ins.args[1] {
                if code.broadcasts.len() < 6 && !code.broadcasts.contains(&value) {
                    code.broadcasts.push(value);
                }
            }
        }
    }
    loop {
        code.bytes.clear();
        code.fixes.clear();
        code.data.clear();
        if frame > 0 {
            code.alu(0x29, SP, Imm(frame as i64));
        }
        for index in 0..code.broadcasts.len() {
            code.broadcast(Imm(code.broadcasts[index]), index as u8 + 2);
        }
        for ins in &ir.code {
            code.instruction(ins);
        }
        code.labels[ir.labels] = code.bytes.len();
        if code.fixes.iter().any(|f| f.target == ir.labels) {
            code.syscall(&[Imm(60), Imm(4)]);
        }
        let mut changed = false;
        code.short.resize(code.fixes.len(), false);
        for (i, f) in code.fixes.iter().enumerate() {
            let delta = (code.labels[f.target] as i64) - (f.end as i64);
            if !f.call && !f.short && i8::try_from(delta).is_ok() {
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
    let size = (HEADER + code.bytes.len() + ir.data.len()) as u64;
    let mut out = Vec::with_capacity(size as usize);
    out.extend(b"\x7fELF\x02\x01\x01");
    out.resize(16, 0);
    out.extend(2u16.to_le_bytes()); // ET_EXEC
    out.extend(62u16.to_le_bytes()); // EM_X86_64
    out.extend(1u32.to_le_bytes());
    for x in [BASE + HEADER as u64, 64, 0] {
        out.extend(x.to_le_bytes());
    }
    out.extend(0u32.to_le_bytes());
    for x in [64u16, 56, 1, 0, 0, 0] {
        out.extend(x.to_le_bytes());
    }
    out.extend(1u32.to_le_bytes()); // PT_LOAD
    out.extend(5u32.to_le_bytes()); // PF_R | PF_X
    for x in [0, BASE, BASE, size, size, 4096] {
        out.extend(x.to_le_bytes());
    }
    debug_assert_eq!(out.len(), HEADER);
    out.extend(code.bytes);
    out.extend(&ir.data);
    Ok(out)
}
