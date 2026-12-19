//! Opt-in aggregate timings. No request or connection identifiers are retained.
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

#[derive(Default)]
pub(super) struct Stage {
    active: AtomicUsize,
    peak: AtomicUsize,
    total_us: AtomicUsize,
    max_us: AtomicUsize,
    buckets: [AtomicUsize; 4],
}

pub(super) struct Sample<'a>(&'a Stage, Instant);

fn add(counter: &AtomicUsize, n: usize) {
    let mut old = counter.load(Relaxed);
    loop {
        match counter.compare_exchange_weak(old, old.saturating_add(n), Relaxed, Relaxed) {
            Ok(_) => return,
            Err(actual) => old = actual,
        }
    }
}

impl Stage {
    pub(super) fn start(&self) -> Sample<'_> {
        let n = self.active.fetch_add(1, Relaxed) + 1;
        self.peak.fetch_max(n, Relaxed);
        Sample(self, Instant::now())
    }

    fn snapshot(&self, name: &str, out: &mut HashMap<String, usize>) {
        for (key, counter) in [
            ("active", &self.active),
            ("peak", &self.peak),
            ("total_us", &self.total_us),
            ("max_us", &self.max_us),
            ("lt_1ms", &self.buckets[0]),
            ("1_10ms", &self.buckets[1]),
            ("10_100ms", &self.buckets[2]),
            ("ge_100ms", &self.buckets[3]),
        ] {
            out.insert(format!("{name}_{key}"), counter.load(Relaxed));
        }
    }
}

impl Drop for Sample<'_> {
    fn drop(&mut self) {
        let us = usize::try_from(self.1.elapsed().as_micros()).unwrap_or(usize::MAX);
        let bucket = match us {
            0..=999 => 0,
            1000..=9999 => 1,
            10000..=99999 => 2,
            _ => 3,
        };
        add(&self.0.total_us, us);
        self.0.max_us.fetch_max(us, Relaxed);
        add(&self.0.buckets[bucket], 1);
        self.0.active.fetch_sub(1, Relaxed);
    }
}

#[derive(Default)]
pub(super) struct Timings {
    pub checkout: Stage,
    pub queue: Stage,
    pub connect: Stage,
    pub probe: Stage,
    pub detach: Stage,
    pub reset: Stage,
    pub rollback: Stage,
    pub discard: Stage,
    pub restore: Stage,
}

impl Timings {
    pub(super) fn snapshot(&self, out: &mut HashMap<String, usize>) {
        for (key, stage) in [
            ("checkout", &self.checkout),
            ("queue", &self.queue),
            ("connect", &self.connect),
            ("probe", &self.probe),
            ("detach", &self.detach),
            ("reset", &self.reset),
            ("rollback", &self.rollback),
            ("discard", &self.discard),
            ("restore", &self.restore),
        ] {
            stage.snapshot(key, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_totals_saturate_under_contention() {
        let counter = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..1000 {
                        add(&counter, 1);
                    }
                });
            }
        });
        assert_eq!(counter.load(Relaxed), 4000);
        add(&counter, usize::MAX);
        add(&counter, 1);
        assert_eq!(counter.load(Relaxed), usize::MAX);
    }
}
