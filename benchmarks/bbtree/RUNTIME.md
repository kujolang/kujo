# BBTree runtime investigation, December 22–23, 2026

The original 213× was a ratio for integer insertion on this Intel i7-9750H Mac.
Kujo 1.11.0 took 90,505 ns and Rust bbtree 0.2.2 took 425.63 ns. Those figures
are from [the earlier run](README.md). This study keeps both the Kujo tree
and the Rust workload unchanged and varies the runtime. Blood was unavailable.

## What the profile showed

The stock VM compiled the driver. The loader returned interpreter functions
for the imported tree. The VM handed them to `call_interpreter_callable`.
A 16,384-key `kujo run --measurements` recorded 173,119 VM call opcodes,
15 VM return opcodes and zero JIT entries. The counts describe bytecode
dispatch and exclude calls made inside the interpreter.

In a separate six-second macOS sample of the symbolized baseline, 4,158
of 4,290 runtime-thread samples were below the interpreter bridge. That
includes the useful tree work. It does **not** measure bridge overhead
alone. The initial parameter alias check appeared in 930 samples (22%).
The check on `mut node := tree` in bb_get ran the compiler's lexical resolver
over the remaining statements to determine whether it could move the input.
That result depends only on the immutable body. Repeating it on every lookup
was avoidable. This particular cost does not explain insertion.

A four-second sample during integer insertion after the read changes
(55c2aaf3, 65,536 keys) showed 223 of 2,486 runtime-thread samples in
memmove, 151 in Value cloning and 123 in Value drop glue at the top of
the stack. Hashing, scope creation, name resolution and allocation also
appear throughout recursive updates. The Kujo tree preserves old versions,
copying arrays along the updated path. Rust updates its own native node layout.
No single profile percentage accounts for the entire cross-implementation gap.

## Runtime changes

* f189dd1b caches a bounded instruction sequence for eligible array readers.
  It borrows inputs and uses scalar slots for local expressions and branches.
* b8682c31 caches the initial alias analysis, including negative results.
  Each invocation still looks up and transfers its own binding.
* 55c2aaf3 checks the current module snapshot and helper bindings before
  admitting imported readers. It shares the work bound across helper calls.
* d6bbb3aa evaluates eligible array transformations with private locals and
  copy-on-write values. Only a completed array result can leave that frame.

These paths inspect ordinary language operations. They have no tree name,
key distribution or benchmark constants. They exclude arbitrary callbacks,
global writes and cancellable tasks. An unsupported operation, shadowed
native, active capture, excessive depth or exhausted work budget uses
ordinary interpretation. Arguments have already been evaluated. The
speculative work cannot publish effects, so fallback sees the original inputs.

## Reproduction

Use a separate checkout per revision. Both sides use the same lean kujo-run
launcher, release optimization, no default features, no LTO, 32 codegen units
and symbols retained for profiling. This avoids mixing a locally built
binary with the published CLI. The launcher takes only a file, so the run
substitutes the size literal in a temporary copy of the driver. No timed
code changes. Run from the checkout root.

```sh
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
export CARGO_PROFILE_RELEASE_STRIP=none
cargo build --release --locked --bin kujo-run --no-default-features -j 5
cargo test --release --locked --lib --no-default-features -j 5 -- --test-threads=3
cargo fmt --check
work=$(mktemp -d)
cp benchmarks/bbtree/{bbtree,check}.kujo "$work/"
target/release/kujo-run "$work/check.kujo"
for n in 4096 16384 1000000; do
  sed "s/to_int(args()\[0\])/$n/" benchmarks/bbtree/bench.kujo > "$work/$n.kujo"
  /usr/bin/time -p target/release/kujo-run "$work/$n.kujo"
done
cargo build --release --locked --manifest-path benchmarks/bbtree/rust/Cargo.toml
benchmarks/bbtree/rust/target/release/bbtree-baseline 1000000
```

The stock CLI measurements and sampling runs were separate from the timed
comparisons. Use `/usr/bin/sample PID 6 1 -file profile.txt` against a running
16,384-key baseline to inspect stacks. The sample window covers only a
portion of the workload. Phase mix and system load affect percentages.

## Linux measurement protocol

Build the Rust reference in its own Cargo workspace. On Rig, all three
binaries used the same LTO and codegen overrides above, one build job
and the default stripping policy of their respective workspaces. Both
Kujo builds disabled default features. After building, use a fresh output directory.

```sh
CPU=1 bash benchmarks/bbtree/compare-linux.sh /path/to/old/kujo-run \
  /path/to/new/kujo-run /path/to/bbtree-baseline results
```

The runner checks both trees, warms all three binaries, pins them to one
logical CPU and rotates order over three rounds. Each process generates its
own data, then times the same workload. No elapsed times are subtracted.
The process times include setup. The per-phase ns/op figures exclude it.
CPU steal is the fraction of ticks on the selected vCPU that Linux reports
as involuntarily unavailable. Low steal does not establish exclusive hardware
or rule out frequency scaling, shared caches, host load or burst limits.

The Mac reported CPU speed limits down to 31% while other work was active.
The last local run was stopped during the string phase. Exclude the Mac
timings from runtime comparisons.

## Rig results

The full workload fell from 569.37 to 209.61 seconds including setup
(2.72×). Rust took 4.03 seconds. These are medians of three processes per
build. New Kujo beat old Kujo in every phase in every round. For integer
inserts the same-server gap to Rust went from 286.8× to 139.9×. Comparing
the earlier Mac ratio directly with the Linux ratio would mix changes in
hardware, runtime build and host load.

Median ns/op for one million keys per type. Batch is per key in groups of
eight. Scan64 is per scan of up to 64 rows. Ratios divide column medians.

| Keys | Operation | Old Kujo | New Kujo | Rust | Kujo speedup | New / Rust |
|---|---|---:|---:|---:|---:|---:|
| integer | insert | 71608.80 | 34936.60 | 249.68 | 2.05× | 139.9× |
| integer | hit | 39521.44 | 5546.08 | 234.67 | 7.13× | 23.6× |
| integer | miss | 39856.74 | 5981.69 | 155.48 | 6.66× | 38.5× |
| integer | batch | 40128.99 | 7568.42 | 155.88 | 5.30× | 48.6× |
| integer | scan64 | 102542.73 | 80495.74 | 3314.54 | 1.27× | 24.3× |
| integer | delete | 71292.17 | 31909.66 | 278.83 | 2.23× | 114.4× |
| string | insert | 84310.07 | 45749.03 | 641.90 | 1.84× | 71.3× |
| string | hit | 44749.89 | 9155.58 | 414.67 | 4.89× | 22.1× |
| string | miss | 47586.51 | 11596.11 | 339.89 | 4.10× | 34.1× |
| string | batch | 45514.92 | 11173.94 | 357.54 | 4.07× | 31.3× |
| string | scan64 | 117327.85 | 95218.76 | 15361.11 | 1.23× | 6.2× |
| string | delete | 80338.70 | 38543.53 | 641.12 | 2.08× | 60.1× |

The [raw measurements](rig-timings.csv) and [process times](rig-noise.csv)
include all rounds. Optimized integer inserts ranged from 34,036 to 35,676
ns, versus 71,043–78,430 before and 244–260 for Rust. Steal peaked at
0.024% across processes. Three rounds establish a clear direction on this
VM but give limited precision. Both Kujo revisions passed check.kujo.
All nine timed processes passed the driver assertions with empty stderr.

On December 23, 2026 at 06:20 UTC, the runner (5e0c43d0) used CPU 1 on a
two-vCPU Rig VM reporting Intel Xeon Cascadelake, Ubuntu 26.04, Linux
7.0.0-48-generic x86_64. The builds used rustc 1.96.0 (ac68faa20) from
rust:1.96.0-bookworm with locked dependencies. Old Kujo was d328035b,
new Kujo was d6bbb3aa and the reference used bbtree 0.2.2. The Kujo
source for the workload and tree was identical across builds.

The remaining gap includes interpreted control flow, dynamic values and
copying path arrays to preserve earlier tree versions. To isolate copying,
measure allocations and bytes cloned per insert on the optimized runtime
before considering any change to array ownership. A faster mutable tree
would still need to pass the saved-version checks to replace this port.

## Second Rig comparison

At 07:42 UTC on December 23 the previous optimized build (d6bbb3aa)
ran again against b8285bae on the same Rig VM. This comparison uses its
own baseline. Median process time including setup fell from 204.568 to
173.599 seconds (15.1% less time). Rust took 4.212 seconds and the
unsynchronized Rust control took 3.889. Integer insertion still cost
120.4× the original Rust reference and 123.0× the unsynchronized one.

The tree and timed Kujo driver stayed identical. Changes in this pass:

* Private indexed edits copy retained elements directly into their new
  positions. Removed values no longer require a clone of the entire array
  followed by a shift. Reading nested subscripts can borrow intermediate arrays.
* Scalar readers operate on local slots and combine checked constant offsets
  with indexing. A helper is resolved once per frame under the module lock.
* Small array loops can accumulate results privately. Unsupported cases
  still fall back. Ordinary interpreted array loops now retain their existing
  snapshot and clone only elements they visit.

The results measure the changes together. For each key type and operation,
these are medians of three runs in ns/op. Time saved is relative to the
previous Kujo median. The last column uses the original Rust implementation.

| Keys | Operation | Previous Kujo | New Kujo | Time saved | Rust | Rust unsync | New / Rust |
|---|---|---:|---:|---:|---:|---:|---:|
| integer | insert | 34481.70 | 28953.02 | 16.0% | 240.48 | 235.34 | 120.4× |
| integer | hit | 5240.93 | 4297.23 | 18.0% | 209.78 | 223.83 | 20.5× |
| integer | miss | 5649.33 | 4622.16 | 18.2% | 152.38 | 146.76 | 30.3× |
| integer | batch | 7019.83 | 4506.49 | 35.8% | 154.60 | 143.53 | 29.1× |
| integer | scan64 | 77195.89 | 75107.80 | 2.7% | 3286.67 | 1173.81 | 22.9× |
| integer | delete | 32428.12 | 27304.79 | 15.8% | 269.86 | 245.36 | 101.2× |
| string | insert | 45189.08 | 38198.36 | 15.5% | 657.29 | 606.31 | 58.1× |
| string | hit | 9054.04 | 7932.76 | 12.4% | 445.80 | 440.75 | 17.8× |
| string | miss | 11656.04 | 10590.00 | 9.1% | 373.72 | 407.87 | 28.3× |
| string | batch | 11014.71 | 8191.22 | 25.6% | 380.08 | 351.63 | 21.6× |
| string | scan64 | 89882.18 | 88901.36 | 1.1% | 16570.55 | 11526.25 | 5.4× |
| string | delete | 38281.77 | 33502.45 | 12.5% | 697.39 | 624.78 | 48.0× |

All twelve medians decreased. Both scan differences are small enough to
treat as inconclusive. String scans took 0.5% longer in the first pair.
Integer inserts ranged from 28,744 to 29,259 ns on the candidate and
34,458 to 35,541 on the previous build. Peak reported steal was 0.015%.
[All timings](rig2-timings.csv) and [process statistics](rig2-noise.csv)
include all twelve processes with no exclusions.

The old Kujo and original Rust binaries came from the first Rig comparison,
verified by SHA-256. Use the same toolchain and profile settings as above
and the [additional Rust control](README.md#single-threaded-rust-control).
Run the driver from b8285bae as follows.

```sh
CPU=1 bash benchmarks/bbtree/compare-linux.sh /path/to/previous/kujo-run \
  /path/to/candidate/kujo-run /path/to/bbtree-baseline results2 /path/to/unsync
```

Both Kujo builds passed check.kujo and the separate mixed.kujo model check
(0cd2f44e), which verifies every batch position and full scans across 6,144
mixed writes and deletes, including earlier snapshots. The candidate's
release library tests without default features passed 1,393 with one ignored.
The initial read-only checkout prevented fixture writes in 21 tests. Running
the same test executable in a disposable writable copy resolved all 21.
This coverage excludes the full default-feature and integration suites.
