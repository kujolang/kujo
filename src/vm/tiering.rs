//! Opt-in VM warmup policy. Counters control compilation only. The ordinary
//! chunk identity guards, loop blacklist and deoptimization rules still apply.

const SITES: usize = 64;
const WARMUP_INSTRUCTIONS: usize = 32 * 1024;

#[derive(Default, Clone, Copy)]
struct Site {
    code: u64,
    pc: usize,
    work: usize,
}

pub(super) struct Warmup([Site; SITES]);

impl Default for Warmup {
    fn default() -> Self {
        Self([Site::default(); SITES])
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
        on_hot: impl FnOnce(),
    ) -> bool {
        let index = (code as usize ^ pc) % SITES;
        let site = &mut self.0[index];
        if (site.code, site.pc) != (code, pc) {
            *site = Site { code, pc, work: 0 };
        }
        let cold = site.work < WARMUP_INSTRUCTIONS;
        site.work = site.work.saturating_add(pc.saturating_sub(start).clamp(1, 128));
        if cold && site.work >= WARMUP_INSTRUCTIONS {
            on_hot();
        }
        site.work >= WARMUP_INSTRUCTIONS
    }

    pub(super) fn promote(calls: usize, length: usize) -> bool {
        calls == Self::threshold(length)
    }

    pub(super) fn threshold(length: usize) -> usize {
        WARMUP_INSTRUCTIONS.div_ceil(length.clamp(8, 128))
    }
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
        assert!(heat.hot_loop(1, 20, 4, || promoted = true));
        assert!(promoted);
        assert!(heat.hot_loop(1, 20, 4, || panic!("unexpected promotion")));
        assert!(!heat.hot_loop(65, 20, 4, || panic!("unexpected promotion")));
        assert!(!heat.hot_loop(1, 20, 4, || panic!("unexpected promotion")));
    }
    #[test]
    fn promote_once_and_ignore_outsize_estimates() {
        for length in [0, 8, 47, 128, usize::MAX] {
            assert_eq!((0..5000).filter(|&n| Warmup::promote(n, length)).count(), 1);
        }
    }
}
