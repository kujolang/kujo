//! Use the object size requested by the probe, excluding allocator metadata.
#![forbid(unsafe_code)]
use std::alloc::System;
use tracking_allocator::{AllocationGroupId, AllocationRegistry, AllocationTracker, Allocator};

#[global_allocator]
static ALLOCATOR: Allocator<System> = Allocator::system();

struct Observer;
impl AllocationTracker for Observer {
    fn allocated(&self, _: usize, size: usize, _: usize, _: AllocationGroupId) {
        super::record(size);
    }

    fn deallocated(
        &self,
        _: usize,
        _: usize,
        _: usize,
        _: AllocationGroupId,
        _: AllocationGroupId,
    ) {
    }
}

pub fn install() {
    AllocationRegistry::set_global_tracker(Observer).expect("one observer per probe");
    AllocationRegistry::enable_tracking();
}
