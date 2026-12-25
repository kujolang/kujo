// Diagnostic binaries only. alloc_count includes the full new allocation
// size in bytes_allocated on realloc, matching the original diagnostic.
#[global_allocator]
static METER: alloc_count_global::AllocCounter = alloc_count_global::AllocCounter(std::alloc::System);

fn report() {
    let s = alloc_count_global::global_stats();
    eprintln!("alloc {} {}", s.alloc_calls + s.realloc_calls, s.bytes_allocated);
}
