//! Strength reduction for literal integer divisors in Cranelift 0.113.
//! The caller keeps Kujo's zero and signed-overflow guards. Dynamic integers
//! and floating-point division still use the normal lowering.

use cranelift::codegen::ir::Value;
use cranelift::prelude::{FunctionBuilder, InstBuilder};

#[derive(Debug, Copy, Clone)]
enum Magnitude {
    Power(u32),
    Reciprocal { multiplier: i64, shift: u32 },
}

impl Magnitude {
    fn new(d: u64) -> Self {
        let shift = d.ilog2();
        if d.is_power_of_two() {
            return Self::Power(shift);
        }

        // Let p = 64 + floor(log2(d)) and m = ceil(2^p / d). For |x| <=
        // 2^63 the absolute reciprocal error is < 2^63 / 2^p < 1/d.
        // It cannot cross the next integer. For negative exact multiples
        // the approximation lies strictly below the exact result (d is not
        // a power of two), so adding the sign bit always truncates toward 0.
        let m = (1u128 << (64 + shift)).div_ceil(u128::from(d));
        debug_assert!(m >= 1 << 63 && m < 1 << 64);
        Self::Reciprocal { multiplier: m as i64, shift }
    }

    fn quotient(self, builder: &mut FunctionBuilder, x: Value) -> Value {
        match self {
            Self::Power(0) => x,
            Self::Power(shift) => {
                let sign = builder.ins().sshr_imm(x, 63);
                let bias = builder.ins().ushr_imm(sign, i64::from(64 - shift));
                let adjusted = builder.ins().iadd(x, bias);
                builder.ins().sshr_imm(adjusted, i64::from(shift))
            }
            Self::Reciprocal { multiplier, shift } => {
                // The signed high product uses m - 2^64. Add x to restore m.
                let m = builder.ins().iconst(cranelift::prelude::types::I64, multiplier);
                let high = builder.ins().smulhi(x, m);
                let corrected = builder.ins().iadd(high, x);
                let floor = builder.ins().sshr_imm(corrected, i64::from(shift));
                let sign = builder.ins().ushr_imm(x, 63);
                builder.ins().iadd(floor, sign)
            }
        }
    }
}

// For 0 <= x <= i64::MAX and d > 0, Magnitude's reciprocal already
// computes floor(x / d). An unsigned high product needs neither the
// signed high-product correction nor adjustment toward zero.
pub(super) fn nonnegative_remainder(builder: &mut FunctionBuilder, x: Value, d: i64) -> Value {
    debug_assert!(d > 0);
    match Magnitude::new(d as u64) {
        Magnitude::Power(_) => builder.ins().band_imm(x, d - 1),
        Magnitude::Reciprocal { multiplier, shift } => {
            let m = builder.ins().iconst(cranelift::prelude::types::I64, multiplier);
            let high = builder.ins().umulhi(x, m);
            let q = builder.ins().ushr_imm(high, i64::from(shift));
            let product = builder.ins().imul_imm(q, d);
            builder.ins().isub(x, product)
        }
    }
}

pub(super) fn lower(
    builder: &mut FunctionBuilder,
    x: Value,
    divisor: i64,
    remainder: bool,
) -> Value {
    let magnitude = divisor.unsigned_abs();
    let q = Magnitude::new(magnitude).quotient(builder, x);
    if remainder {
        let product = builder.ins().imul_imm(q, magnitude as i64);
        builder.ins().isub(x, product)
    } else if divisor < 0 {
        builder.ins().ineg(q)
    } else {
        q
    }
}

#[cfg(test)]
mod tests {
    use super::Magnitude;
    use crate::bytecode::{BytecodeChunk, Constant, OpCode};
    use crate::jit::{invoke_compiled_fn, JitCompiler, VMContext};

    fn check_reciprocal(x: i64, d: u64) {
        if let Magnitude::Reciprocal { multiplier, shift } = Magnitude::new(d) {
            let high = ((i128::from(x) * i128::from(multiplier)) >> 64) as i64;
            let q = ((high + x) >> shift) + i64::from(x < 0);
            assert_eq!(q, x / d as i64, "x={x}, d={d}");
            if x >= 0 {
                let upper = (x as u128 * u128::from(multiplier as u64)) >> 64;
                let quotient = (upper >> shift) as i64;
                assert_eq!(x - quotient * d as i64, x % d as i64, "unsigned x={x}, d={d}");
            }
        }
    }

    #[test]
    fn reciprocal_quotients_cover_small_and_full_width_values() {
        for d in 1..=256 {
            for x in -512..=512 {
                check_reciprocal(x, d);
            }
        }
        let mut seed = 0x12c9_e719_8bf4_456du64;
        let mut draw = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed as i64
        };
        for _ in 0..10_000 {
            let d = draw().unsigned_abs().max(1);
            for x in [draw(), i64::MIN, i64::MAX, d as i64, (d as i64).wrapping_neg()] {
                check_reciprocal(x, d);
            }
        }
    }

    #[test]
    fn compiled_constant_division_and_remainder_accept_runtime_dividends() {
        let mut compiler = JitCompiler::new().unwrap();
        for (index, d) in [i64::MIN, -1_000_003, -64, -3, -1, 1, 2, 3, 10, 1_000_003, i64::MAX]
            .into_iter()
            .enumerate()
        {
            for remainder in [true, false] {
                let mut chunk = BytecodeChunk::new();
                chunk.params.push("x".into());
                chunk.local_names.push("x".into());
                chunk.constants.push(Constant::Int(d));
                chunk.emit(OpCode::LoadLocal(0));
                chunk.emit(OpCode::LoadConst(0));
                chunk.emit(if remainder { OpCode::Mod } else { OpCode::Div });
                chunk.emit(OpCode::Return);
                let compiled = compiler
                    .compile_function(&chunk, &format!("divisor_{index}_{remainder}"))
                    .unwrap();
                for x in (-128..=128).chain([i64::MIN, i64::MAX, d, d.wrapping_neg()]) {
                    let mut ctx = VMContext::new(
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    );
                    ctx.arg_count = 1;
                    ctx.arg0 = x;
                    let status = invoke_compiled_fn(compiled, &mut ctx);
                    if x == i64::MIN && d == -1 {
                        assert!(ctx.runtime_error.is_some());
                        continue;
                    }
                    assert_eq!(status, 0, "{:?}", ctx.runtime_error);
                    assert!(ctx.has_return_value);
                    assert_eq!(
                        ctx.return_value,
                        if remainder { x % d } else { x / d },
                        "x={x}, d={d}"
                    );
                }
            }
        }
    }
}
