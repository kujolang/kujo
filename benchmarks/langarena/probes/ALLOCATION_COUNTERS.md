# Running the allocation probes

The new counters are development dependencies. They are absent from the
production allocator. Use the same counter version and driver source for both
sides of a comparison. Preserve the old driver with `git show 8cf4158f:<path>`
when reproducing archived measurements, including the December audit drivers.

For a single-thread request counter, build the library from the repository root
and add the resulting flag to the existing rustc command for the probe.

```sh
cargo build --locked --release -p alloc_count@0.3.0
cp target/release/liballoc_count.rlib target/release/liballoc_count_thread.rlib
# --extern alloc_count=target/release/liballoc_count_thread.rlib
```

Version 0.3 reports new allocation and reallocation sizes separately.
`tests/support/allocation.rs` adds them once. Its snapshots exclude unrelated
threads. These counters are suitable for request counts and requested bytes.
They cannot report live storage across a resize.

For the root hash, VM lifetime, string cache and indexed read allocation
probes use the process-wide counter instead.

```sh
cargo build --locked --release -p alloc_count@0.4.0
cp target/release/liballoc_count.rlib target/release/liballoc_count_global.rlib
# --extern alloc_count_global=target/release/liballoc_count_global.rlib
```

Version 0.4 includes the new size in allocated bytes and the old size in
deallocated bytes. Adding reallocated bytes again would double count.
Run these diagnostics in their own process. An allocation control in the VM
probe checks zeroed allocation, growth, shrink and release. Use a separate
uninstrumented build for performance comparisons.
