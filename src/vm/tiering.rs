//! VM warmup policy. Counters control compilation only. The ordinary
//! chunk identity guards, loop blacklist and deoptimization rules still apply.

const SITES: usize = 64;
const WARMUP_INSTRUCTIONS: usize = 32 * 1024;

#[derive(Default, Clone, Copy)]
struct Site {
    code: u64,
    pc: usize,
    work: usize,
    wait_for_caller: bool,
    #[cfg(feature = "runtime-jit")]
    supported: Option<bool>,
}

pub(super) struct Warmup(
    [Site; SITES],
    #[cfg(feature = "runtime-jit")] pub(super) crate::jit::precompiled::Workers,
);

impl Default for Warmup {
    fn default() -> Self {
        Self(
            [Site::default(); SITES],
            #[cfg(feature = "runtime-jit")]
            Default::default(),
        )
    }
}

impl Warmup {
    // Direct-mapped and bounded. A collision can delay promotion, never
    // inherit heat or reuse machine code from another chunk.
    pub(super) fn hot_loop(
        &mut self,
        code: u64,
        pc: usize,
        start: usize,
        on_hot: impl FnOnce() -> bool,
    ) -> bool {
        let index = (code as usize ^ pc) % SITES;
        let site = &mut self.0[index];
        if (site.code, site.pc) != (code, pc) {
            *site = Site { code, pc, ..Site::default() };
        }
        let cold = site.work < WARMUP_INSTRUCTIONS;
        site.work = site.work.saturating_add(pc.saturating_sub(start).clamp(1, 128));
        if cold && site.work >= WARMUP_INSTRUCTIONS {
            site.wait_for_caller = on_hot();
        }
        // A loop with calls can be inlined on the next whole-function
        // entry. Give it a bounded chance to finish before compiling a
        // separate partial loop that still dispatches those calls.
        let threshold =
            if site.wait_for_caller { 16 * WARMUP_INSTRUCTIONS } else { WARMUP_INSTRUCTIONS };
        site.work >= threshold
    }

    #[cfg(feature = "runtime-jit")]
    pub(super) fn supports(&mut self, code: u64, pc: usize, check: impl FnOnce() -> bool) -> bool {
        let site = &mut self.0[(code as usize ^ pc) % SITES];
        debug_assert_eq!((site.code, site.pc), (code, pc));
        *site.supported.get_or_insert_with(check)
    }

    pub(super) fn promote(calls: usize, length: usize) -> bool {
        calls == Self::threshold(length)
    }

    pub(super) fn threshold(length: usize) -> usize {
        WARMUP_INSTRUCTIONS.div_ceil(length.clamp(8, 128))
    }
}

// Predict large first calls only for a canonical zero-based loop prefix.
// This is a profitability hint, never a type or bounds proof. Conditional
// exits or a modified bound can reduce actual work. All guards still apply.
pub(super) fn large_loop(chunk: &super::BytecodeChunk, args: &[super::Value]) -> bool {
    use super::{Constant, OpCode::*, Value};
    if !chunk.call_metadata().has_loop
        || chunk.instructions.len() > 256
        || !args.iter().all(|v| matches!(v, Value::Int(_)))
    {
        return false;
    }
    let code = &chunk.instructions;
    for (pc, op) in code.iter().enumerate() {
        match op {
            LoadLocal(counter)
                if matches!(
                    code.get(pc + 1..pc + 4),
                    Some([LoadLocal(_), LessThan, JumpIfFalse(_)])
                ) =>
            {
                let LoadLocal(bound) = code[pc + 1] else { return false };
                // Two or more calls per iteration pay extra dispatch
                // and frame costs. Only count calls inside this loop.
                let Some(back) = code[pc + 4..].iter().position(|op| *op == JumpBack(pc)) else {
                    return false;
                };
                let calls = code[pc + 4..pc + 4 + back]
                    .iter()
                    .filter(|op| matches!(op, Call(_)))
                    .take(2)
                    .count();
                let threshold = if calls >= 2 { 4096 } else { 16384 };
                if !args.iter().zip(chunk.parameter_bindings()).any(|(arg, binding)| {
                    *binding == (Some(bound), false)
                        && matches!(arg, Value::Int(n) if *n >= threshold)
                }) {
                    return false;
                }
                return code[..pc].windows(3).any(|ops| {
                    matches!(ops,
                    [LoadConst(k), DefineLocal(slot), Pop] if slot == counter &&
                    matches!(chunk.constants.get(*k), Some(Constant::Int(0))))
                });
            }
            LoadLocal(_) | LoadConst(_) | DefineLocal(_) | Pop | MakeArray(_) | MakeDict(_)
            | MakeDictWithKeys(_) | ReleaseDeadLocal(_) => {}
            _ => return false,
        }
    }
    false
}

#[cfg(test)]

mod tests {
    use super::*;
    #[test]
    fn collisions_and_cold_loops_do_not_inherit_heat() {
        let mut heat = Warmup::default();
        for _ in 0..2047 {
            assert!(!heat.hot_loop(1, 20, 4, || panic!("unexpected promotion")));
        }
        let mut promoted = false;
        assert!(heat.hot_loop(1, 20, 4, || {
            promoted = true;
            false
        }));
        assert!(promoted);
        assert!(heat.hot_loop(1, 20, 4, || panic!("unexpected promotion")));
        assert!(!heat.hot_loop(65, 20, 4, || panic!("unexpected promotion")));
        assert!(!heat.hot_loop(1, 20, 4, || panic!("unexpected promotion")));
    }
    #[test]
    fn deferral_is_bounded_and_collision_safe() {
        let mut heat = Warmup::default();
        for i in 1..=4096 {
            assert_eq!(heat.hot_loop(2, 129, 1, || true), i == 4096);
        }
        for i in 1..=256 {
            assert_eq!(heat.hot_loop(66, 129, 1, || false), i == 256);
        }
    }

    #[test]
    fn promote_once_and_ignore_outsize_estimates() {
        for length in [0, 8, 47, 128, usize::MAX] {
            assert_eq!((0..5000).filter(|&n| Warmup::promote(n, length)).count(), 1);
        }
    }
}
