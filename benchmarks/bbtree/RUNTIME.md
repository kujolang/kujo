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

Build the Rust reference in its own Cargo workspace with the upstream
release profile (unset the Kujo profile overrides for that build). On Linux
use the same compiler, feature set and optimization flags for each Kujo
revision. In an otherwise idle directory, run the following after building.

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
