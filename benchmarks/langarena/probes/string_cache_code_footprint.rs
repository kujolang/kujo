// Diagnostic only: exact allocator requests and retained bytes for empty code owners.
use std::alloc::System;
use kujo::bytecode::BytecodeChunk;

#[global_allocator]
static ALLOCATOR: alloc_count_global::AllocCounter = alloc_count_global::AllocCounter(System);

fn main() {
    for count in [0, 1, 128, 2048] {
        // Capacity is outside accounting; every tracked owner dies before tracking stops.
        let mut owners = Vec::with_capacity(count);
        let start = alloc_count_global::global_stats();
        for _ in 0..count { owners.push(std::hint::black_box(BytecodeChunk::new())); }
        std::hint::black_box(&owners);
        let retained = alloc_count_global::global_stats().net_bytes() - start.net_bytes();
        owners.clear();
        let end = alloc_count_global::global_stats();
        let remaining = end.net_bytes() - start.net_bytes();
        let delta = end.saturating_sub(start);
        assert_eq!(remaining, 0, "code owners must release tracked storage");
        println!("CODE count={count} requests={} bytes={} retained={retained} after_drop={remaining}",
            delta.alloc_calls + delta.realloc_calls, delta.bytes_allocated);
    }
}
