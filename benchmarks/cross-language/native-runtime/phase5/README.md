# Phase V matched runtime campaigns

Run this corpus alongside the [original kernels](../README.md) and
[Phase IV curves](../phase4/README.md). Keep their inputs and results
separate. The original suite also contains the Rust and Go references.
This extension pairs new Kujo workloads with signed 64-bit C compiled by
the installed Clang. It uses the Phase IV binary as a fixed VM driver.
The Rust adapter supplies process timing, native memory counters and
pipe synchronization that the Kujo driver cannot access directly.

## Reproduce

Run from the candidate repository root. Use Git, Rust, Clang and the
platform linker. Linux needs GNU `/usr/bin/time` and procfs. macOS uses
BSD time, ps and sysctl. Windows needs PowerShell, the Windows SDK and
an MSVC-compatible Clang installation. The examples use Bash including
Git Bash on Windows. Set `ext=.exe` on Windows and leave it empty elsewhere.

Build two clean binaries from separate checkouts using the same toolchain
and Cargo profile. The production example assumes `$phase4` points to a
clean checkout at `707c1d14d2ad07ca667ebb44e56426ad22d19f5b`. Use a fresh
output directory per campaign. Unset JIT overrides and debug tracing.
Keep unrelated builds and tests idle during measurements.

```sh
set -eu
suite=benchmarks/cross-language/native-runtime/phase5
ext=''
if [[ "${OS:-}" == Windows_NT ]]; then ext=.exe; fi
base="$phase4/target/release/kujo$ext"
candidate="target/release/kujo$ext"
base_rev=$(git -C "$phase4" rev-parse HEAD)
candidate_rev=$(git rev-parse HEAD)
export KUJO_BENCH_PROFILE='cargo build --release --locked --features native-default --bin kujo, thin LTO, 1 CGU, strip symbols'
(cd "$phase4" && cargo build --release --locked --features native-default --bin kujo)
cargo build --release --locked --features native-default --bin kujo
rustc --edition=2021 -O "$suite/run.rs" -o target/p5-lab.exe
out=target/p5-production
target/p5-lab.exe full "$base" "$base_rev" "$candidate" "$candidate_rev" "$out"
"$base" run --vm --scheduler-no-timeout "$suite/compare.kujo" "$out/samples.json" test
"$base" run --vm --scheduler-no-timeout "$suite/differential.kujo" "$candidate" "$out" > "$out/differential.json"
"$base" run --vm --scheduler-no-timeout "$suite/growth.kujo" target/p5-lab.exe "$base" "$candidate" "$out" 7
```

For engineering runs set `CARGO_PROFILE_RELEASE_LTO=off`,
`CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` and `CARGO_PROFILE_RELEASE_STRIP=none`
in the environment for **both** builds. Change the declared profile and
output path. Archive production binaries before rebuilding. The declaration
records operator-supplied build settings. Optional `KUJO_BENCH_BASE_PROFILE`
and `KUJO_BENCH_CANDIDATE_PROFILE` must match it when set. Binary hashes and
the automatic mode probe cannot prove which Cargo flags produced a binary.
Record host load and other caveats in `KUJO_BENCH_CONDITIONS`. Host memory
comes from the OS and may reflect physical capacity instead of a CI job's
limit. Cranelift comes from the harness checkout's Cargo.lock.

## Cases and runtime selection

| Profile | Processes per mode and case | Calls per process |
| --- | ---: | --- |
| smoke | 1 | 2, or 10 for short |
| full | 7 | 6, 100 for dynamic, 1,000 for short |
| extended | 11 | Same as full |

Each process starts cold with zero discarded invocations. The driver
rotates the order and reverses alternating rounds. For both revisions
it passes `--vm`, no runtime flag, or `--jit`. Smoke adds the candidate
interpreter. An untimed trace must show automatic compilation of the
eight-element kernel on both trusted defaults. Other functions can still
fall back. Use separate traces to attribute compilation or fallback.
Smoke validates the harness and outputs. Its ratios cannot support
performance claims.

- Fibonacci, reversed-order Lucas and a binary tree with two parameters
  exercise different recursion shapes. A separate generated differential
  program covers more recurrences, captures, exceptions, numeric type
  changes, aliasing, seeded index sequences and bounds failures at fifteen
  array sizes. It checks interpreter output against VM, JIT, explicit
  automatic, unflagged and restricted runs.
- Fixed arrays use eight sequentially indexed slots or seven strided
  slots with a second mirrored read. Dynamic scatter traverses the same
  immutable key input each invocation and creates a fresh histogram.
  Allocation, initialization and weighted updates are timed. C uses
  packed integers and Kujo loads tagged values from JSON.
- Arithmetic, nested calls and a short call loop separate modular
  computation and call costs. Invoice processing sums quantity times
  unit price over deterministic SKU rows. C scans delimiters and Kujo
  splits fields. This is a constrained line format without quoted CSV.
- C generates keys and rows before timing. Kujo parses matching files
  before timing. The kernel clock excludes printing and input setup,
  includes call and clock overhead, and can include native compilation.
  Wall time includes process startup, setup, output, teardown and the
  Unix time wrapper. Different fixture loaders affect wall and memory
  results. Neither case measures general JSON throughput.

## Evidence and checks

`corpus.kujo` specifies ordered scenarios as name, operation, size,
seed or width, invocation count and frozen checksum. Timers use monotonic
nanoseconds. Runtime arguments and C volatile reads prevent constant
inputs from replacing the workloads. The driver checks each indexed
result against the frozen checksum and positive duration, then checks
file and executable hashes again before publishing raw observations.

- `samples.json` (`kujo-phase5/v1`) contains configuration, metadata,
  samples grouped by case, and startup and CLI check rows. A sample
  records round, mode, ordered invocation durations, verified checksum,
  wall nanoseconds and peak bytes. Startup runs the original ready script.
  `check --quiet` measures whole-process source checking. Compiling the
  C reference is a separate wall measurement.
- `results.json` (`kujo-phase5-summary/v1`) contains first and second
  invocation distributions, per-process warm medians after invocation
  one, wall time, peak bytes and cumulative prefixes through 1,000 where
  available. A warm call may still compile. Break-even is the first
  prefix at which default cumulative median time stays at or below the
  same binary's explicit VM through the final observed prefix. Null means
  it never settled within the trace.
- `compare.kujo` accepts a raw path and a fresh summary path, or `test`
  to exercise malformed input rejection and statistics. It compares
  within one campaign. Keep the original raw artifact alongside each
  summary. The checker validates the schema contract and checksums,
  without authenticating an externally edited artifact.

Summaries use independent processes as observations and report minimum,
median, nearest-rank p90, maximum, population variance and median absolute
deviation. IV/V and V/C divide medians of elapsed times in that order.
Above one indicates a faster candidate for IV/V and a slower candidate
for V/C. The paired interval describes a different estimator, the median
of round-by-round ratios. Under independent continuous pairs the two-sided
sign interval spans the minimum and maximum of seven ratios (98.4375%)
or the second and tenth of eleven (98.828125%). Host drift may violate
those assumptions. The improvement or regression label requires a shift
above 5% in both the medians and at least 80% of paired rounds. The
comparison treats the second operand as the new measurement, so the
V/C label describes moving to C. Use `warm_over_clang` for the direct gap.
Labels are descriptive only. Shared CI should gate checksums and structure.

## Memory diagnostics

Peak RSS comes from BSD time in bytes or GNU time in KiB converted to
bytes. A zero Linux C high-water mark yields null for that peak and the
affected aggregate. Missing Kujo peaks fail the run. Windows uses
[GetProcessMemoryInfo](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo)
with an owned process handle to read the peak working set. Compare only
matched systems on the same OS.

`growth.json` (`kujo-phase5-growth/v1`) stores raw current resident bytes
and medians. Each fresh child loads the same 160 declarations and pauses
for a pipe acknowledgement at 0, 1, 2, 10, 64, 100, 128 and 160 distinct
function calls, then repeats the first function another 1,000 times.
The adapter validates each checksum before reading ps, VmRSS or the
current Windows working set. An independent trace records automatic
admissions and emitted code bytes for baseline then candidate. RSS
includes shared pages, compiler state and allocator retention. These
snapshots cannot identify retained heap, live executable pages, allocation
counts or memory released on teardown.
