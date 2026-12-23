# BBTree in Kujo

See [the runtime investigation and Rig comparison](RUNTIME.md) for the matched Linux runs.

This is a single-threaded Kujo port of the ordered-map operations from
[BBTree](https://github.com/XiangpengHao/bbtree). It implements a B+ tree in
Kujo source. It omits upstream concurrency, SIMD inline keys, custom allocators
and set APIs. The Blood implementation and benchmark harness were unavailable.

Run from this directory with Kujo 1.10.0.

```sh
kujo run check.kujo
kujo run mixed.kujo
kujo run --interpreter check.kujo
kujo run bench.kujo 1024
kujo run --scheduler-no-timeout bench.kujo 1000000
```

Use one key type per tree, either integers or strings. Rebind the result of
`bb_put(tree, key, value)` and `bb_delete(tree, key)`. Each update copies the
search path and shares untouched subtrees. Leaves hold up to 127 sorted keys
and parallel values. Branches store each child's maximum and split on overflow.
Deletion prunes empty nodes and collapses unary roots. Partially full siblings
are left in place, so heavy deletion can leave a sparse tree.

`bb_new()` creates an empty tree. `bb_get(tree, key)` returns null for a miss,
so reserve null if misses must be distinguishable. `bb_batch(tree, queries)`
runs scalar lookups in input order. `bb_scan(tree, start, limit)` returns up to
limit ordered [key, value] pairs starting at the first key >= start.

## Timing protocol

Supply a multiple of 64 between 64 and 1,000,000. A single VM process runs
integers then strings. Each case precomputes a permutation using
`k = (i * 48271) % n`. Hits use 2k, misses use 2k+1, and strings prepend
`key-` to the decimal representation. Integers fit in the nonnegative range of
Kujo's signed integer type. They do not exercise full-width u64.
Values are insertion indices.

The monotonic performance_now clock measures each phase once. The result
includes VM loop overhead, array slicing for batches, result construction and
in-loop checks. Startup, key generation and printing are excluded. Inserts,
hits, misses and deletes each visit n keys in generation order. Batches of
eight hits report time per key. Scans start at every 64th generated hit before
deletion and report time per call, including short tails. The harness checks
every hit and miss, both ends of each batch, scan start and upper length bound,
and final emptiness. The separate checks cover splits, pruning, snapshots,
overwrites, mixed batches, key order and cross-leaf ranges.

## Reproduce the comparison

Build the upstream Rust reference in its own Cargo workspace. It uses the
published bbtree 0.2.2 BBTreeMap on one thread, get_many_copied and
range_cloned. Rust copies owned string keys on insertion and materializes
scans in a vector. Kujo shares immutable values and builds arrays of pairs.
The workloads match at the API level. The implementations differ in memory
management, batching, synchronization and the cost of validation.

```sh
cargo build --release --locked --manifest-path rust/Cargo.toml
rust/target/release/bbtree-baseline 1000000
```

For the first Kujo implementation, run the same driver beside its original
module in a temporary directory. Use the same Kujo binary for both runs.

```sh
original=$(mktemp -d)
git show 02d15eae:benchmarks/bbtree/bbtree.kujo > "$original/bbtree.kujo"
cp bench.kujo "$original/"
(cd "$original" && kujo run --scheduler-no-timeout bench.kujo 1000000)
kujo run --scheduler-no-timeout bench.kujo 1000000
```

The tuned version uses wider nodes to reduce tree depth. A split produces
two 64-entry nodes. Internal searches use fixed probes for 32–127 keys,
a two-key special case and binary search for other small nodes. Leaf lookups
and deletes use the VM's index_of. Scans slice and zip contiguous runs.
Updates avoid copying unchanged separator arrays.

## Local results, 2026-12-22

Intel Core i7-9750H, macOS 26.6.2 x86_64, single thread, one million keys
per type. All entries are ns/op. Rust is the per-operation median of three
release runs with rustc 1.96.0. Kujo uses one full default VM run per column.
The Blood column transcribes the supplied screenshot for context only.
The original Blood source, machine and input distribution were unavailable.
No Blood code ran here.

| Key | Operation | Rust | Kujo 1.10 initial | Kujo 1.10 tuned | Kujo 1.11 tuned | Blood screenshot |
|---|---|---:|---:|---:|---:|---:|
| Integer | insert | 425.63 | 210204 | 178323 | 90505 | 143.22 |
| Integer | hit | 332.32 | 137894 | 89431 | 56016 | 59.00 |
| Integer | miss | 270.53 | 150765 | 86363 | 52785 | 43.84 |
| Integer | batch | 203.59 | 120484 | 95563 | 49815 | 34.30 |
| Integer | scan64 | 3711.84 | 684456 | 223852 | 135543 | 248.01 |
| Integer | delete | 464.13 | 214450 | 132497 | 87877 | 117.68 |
| String | insert | 828.93 | 236419 | 178113 | 109642 | 416.49 |
| String | hit | 492.15 | 252238 | 94451 | 79579 | 232.29 |
| String | miss | 450.06 | 179802 | 83651 | 93349 | 136.33 |
| String | batch | 419.65 | 172299 | 90773 | 90409 | 131.96 |
| String | scan64 | 29994.56 | 926213 | 435029 | 167759 | 566.60 |
| String | delete | 921.68 | 288121 | 156489 | 97926 | 362.69 |

On 1.10 the timed phases fell from 1,987.84 s to 1,195.95 s (40% less
time). The first run overlapped some build and tuning work. Treat the exact
speedup as approximate. In a separate 1.11 check at 16,384 keys, three
alternating original/tuned pairs improved all 12 phase medians by factors
of 1.12–3.38. The million-key 1.11 run also changes the runtime version.

For the 1.11 million-key run, multiplying each timing by its operation count
and summing gives 812.64 s. External `/usr/bin/time -p` recorded 817.58 s
including setup. At a million operations the numerical value in ns/op
divided by 1,000 gives seconds for that phase. The integer insert phase
alone took 90.51 s versus 0.43 s for the Rust median.

Run `kujo run --scheduler-no-timeout overhead.kujo` for a driver control.
The indexed comparison loop took 851 ns/iteration on 1.10 and 237 on 1.11.
With one local identity call those figures were 2,124 and 395 ns.
These costs explain only a fraction of the gap. The benchmark measures
the whole implementation, including VM execution and copy-on-write updates.
It cannot isolate each cost or establish a language-wide speed ratio.

[Raw phase timings](timings.csv) include each measured run used above.

### Single-threaded Rust control

The original Rust driver runs the concurrent map on one thread. For an
additional control, build the same driver with
`cargo build --release --locked --manifest-path rust/Cargo.toml --features unsync`.
Save the default binary separately first. Pass the unsync binary as the
optional fifth argument to compare-linux.sh. Each round then measures both Rust
variants together, reversing their order in round two. Both Rust builds still
clone string keys on insertion, batch eight keys and materialize owned scan rows.

[Richard Artoul's published Rust reference](https://github.com/richardartoul/bbtree-go/blob/262b0b294d30c16d1b0fe00a02d9dd0312bc9000/bench/reference.rs)
uses the unsynchronized map for single-thread mode, different keys, batches
of 64 and borrowed scans. It accompanies a Go port. We found no BBTree port in
[Anomaly's Blood checkout](https://github.com/anomalyco/blood/tree/1a3457c62683cbca691a85193c8aa70c725d9a29).
Neither repository establishes the exact workload behind the screenshot.
