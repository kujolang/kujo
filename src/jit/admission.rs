//! Admission only. Never evict an address from a live compiler. A module's
//! direct calls and VM inline caches may refer to it until VM teardown.
use super::JitCompiler;

const MAX_REGIONS: usize = 128;
const MAX_WORK: usize = 16 * 1024;
const MAX_REGION: usize = 2048;
const MAX_LOOP_SITES: usize = 256;

#[derive(Default)]
pub(super) struct Admission {
    enabled: bool,
    attempts: usize,
    work: usize,
    declined: usize,
}

impl Admission {
    pub(super) fn site_available(&self, sites: usize) -> bool {
        !self.enabled || sites < MAX_LOOP_SITES
    }

    // Charge failed compilations too. Work units are bytecodes, not a byte
    // limit on executable pages or a prediction of resident memory.
    pub(super) fn reserve(&mut self, length: usize) -> bool {
        if !self.enabled {
            return true;
        }
        if length > MAX_REGION || self.attempts >= MAX_REGIONS || length > MAX_WORK - self.work {
            self.declined = self.declined.saturating_add(1);
            return false;
        }
        self.attempts += 1;
        self.work += length;
        true
    }
}

impl JitCompiler {
    pub(crate) fn set_admission_limits(&mut self, enabled: bool) {
        self.admission.enabled = enabled;
    }

    pub(super) fn report_admission(&self) {
        if self.admission.enabled && std::env::var_os("DEBUG_JIT").is_some() {
            eprintln!("JIT: automatic attempts={} bytecodes={} denied={} closed={} partial_loops={} loop_sites={}",
                self.admission.attempts,self.admission.work,self.admission.declined,
                self.guarded_loops.values().filter(|worker| worker.closed).count(), self.compiled_loop_cache.len(), self.loop_execution_counts.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_work_and_region_limits_are_independent() {
        let mut a = Admission::default();
        assert!(a.reserve(usize::MAX));
        a.enabled = true;
        assert!(!a.reserve(usize::MAX));
        for _ in 0..MAX_WORK / MAX_REGION {
            assert!(a.reserve(MAX_REGION));
        }
        assert!(!a.reserve(1));
        assert!(!a.site_available(MAX_LOOP_SITES));
        let mut small = Admission { enabled: true, ..Admission::default() };
        for _ in 0..MAX_REGIONS {
            assert!(small.reserve(1));
        }
        assert!(!small.reserve(1));
    }
}
