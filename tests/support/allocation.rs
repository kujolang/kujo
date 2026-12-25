//! Thread-local requested storage, including the full new size of each realloc.
//! Only linked into allocation diagnostics. Snapshot before and after the
//! operation so setup, validation and concurrent tests cannot affect the delta.
#![forbid(unsafe_code)]

use alloc_count::{AllocCounter, AllocStats};
use std::alloc::System;

#[global_allocator]
static ALLOCATOR: AllocCounter = AllocCounter(System);

pub struct Snapshot(AllocStats);

impl Snapshot {
    pub fn start() -> Self {
        Self(alloc_count::stats())
    }

    pub fn finish(self) -> (usize, usize) {
        requested(alloc_count::stats().saturating_sub(self.0))
    }
}

fn requested(delta: AllocStats) -> (usize, usize) {
    (
        delta.alloc_calls.saturating_add(delta.realloc_calls),
        delta.bytes_allocated.saturating_add(delta.bytes_reallocated),
    )
}

#[test]
fn allocation_accounting_saturates_without_unwinding() {
    let delta = AllocStats {
        alloc_calls: usize::MAX,
        bytes_allocated: usize::MAX - 1,
        realloc_calls: 1,
        bytes_reallocated: 2,
        ..AllocStats::new()
    };
    assert_eq!(requested(delta), (usize::MAX, usize::MAX));
}

#[test]
fn counts_zeroed_allocations_and_full_resize_requests() {
    let start = Snapshot::start();
    let mut bytes = vec![0u8; 16];
    std::hint::black_box(&mut bytes);
    bytes.reserve_exact(16);
    std::hint::black_box(&mut bytes);
    assert_eq!(start.finish(), (2, 48));
}
