# Phase IV native execution trial

This is a development branch. The published 1.10.0 runtime and default
Cargo features are unchanged. Enable the trial with `--features native-default`.
Use `run --vm` for explicit rollback or `DISABLE_JIT=1` to suppress automatic
compilation. Explicit interpretation, eager JIT and automatic tiering remain
separate choices. The trusted unflagged trial starts in the VM. Restricted,
measurement and VM debug runs retain their existing policy.

## Findings and decisions

* **Warmup** (e7ee30cc). Phase III could compile a generic entry and a
  specialized copy together after the short nested loop had already run
  once. A closed integer loop can now use a single Cranelift worker.
  The VM borrows the existing argument window. The worker reads one to
  four guarded integers and commits a scalar result only at return. It
  cannot call the VM, retain objects or expose intermediate writes.
  The fixed suite emitted seven such workers, 216–416 bytes apiece on
  Intel macOS, with no separately compiled partial loops. These sizes
  exclude module metadata, page rounding and compiler residency.
* **Prediction** (e7ee30cc). A bounded zero-based counted loop with at
  least two call sites in the body is eligible for prediction at 4,096
  trips. Other eligible loops retain 16,384. The bound can overestimate
  executed work. Neither the bound nor a call count proves safety.
  Inlining checks exact leaf identities, scope shadowing and primitive
  operations. Local aggregates require private nonescaping storage.
  Guards exclude cancellation, active instrumentation, insufficient depth,
  changed bindings and noninteger arguments. Unknown effects reject
  lowering. Failed checked arithmetic and bounds checks restart in the VM
  with the original arguments. Dynamic signed division and remainder
  guard zero and MIN/-1 before the machine instruction. Tests compare
  normal diagnostics byte for byte and inspect traces separately.
* **Memory** (e7ee30cc). Automatic compilation tracks at most 512 hot
  callable identities and 256 partial-loop sites. The admission limits are
  128 attempts, 16,384 input bytecodes overall and 2,048 per attempt.
  Failed probes consume budget too. The 64 guarded-loop limit remains.
  These are limits on admission, not absolute memory caps. A generic
  request may emit multiple variants. Existing code remains callable until
  VM teardown. There is no eviction of live code or persistent cache.
* **Recursion** (a3a550de). In a straight-line branching recurrence after
  one terminal guard, siblings reuse the same depth check. Its position
  preserves errors in the first argument. Subtraction of a literal from
  the argument skips an overflow branch only if both endpoints of the
  fallthrough interval are safe. Logical frame counts and exhaustion
  handling remain. Recursive calls still pay for checked results, depth
  accounting, error propagation and the generic outer entry.
* **Grouped counters** (09c9d48f). Resolve supported additive updates
  and weighted reductions once, then use checked operations on private
  integer counters. Retain the general expression evaluator for other
  trees. Update before reading the new cell. Invalid keys or overflow
  discard private state. Packing the input for a single pass added
  conversion work in isolated probes and was rejected. A correction to
  the Phase III interpretation is important here. The held-out C probe
  also reads tagged Jansson indices. It packs the counters only. The
  separate inventory curve uses generated packed C inputs.
* **Text and JSON** (0e8f0702). Keep only the required split prefix,
  support a guarded immutable runtime separator and fuse prefix/suffix
  predicates only in boolean position. UTF-8 and empty delimiters retain
  their original behavior. Streaming decode reuses one eight-field record,
  borrows plain text and owns escaped values when necessary. Duplicate
  fields resolve from the end of the current row. A new owned record on
  every iteration was slower in isolated probes. Unsupported rows and
  observed unsupported scalar kinds fall back. This optimization does
  not change general JSON parsing or object ownership.

## Measurement protocol

Rebuild Phase III `4772bdc5` and the candidate from separate worktrees.
The main campaign uses matched optimized binaries with LTO disabled,
16 codegen units and symbols retained, both with the rollout feature.
Each fixed and held-out workload has seven rotated processes per mode,
one first observation and five subsequent observations per process.
Warmed times are medians of process medians. First observations include
promotion if it happens there. Curves use separate fresh processes,
no warmups and prefix sums within each process. They expose costs
displaced to a later invocation. Peak RSS includes shared runtime code,
input setup and the allocator. It does not measure retained heap.

```sh
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_STRIP=none
cargo build --release --locked --features native-default --bin kujo
# Run the same build in the Phase III checkout. Use its binary as base.
suite=benchmarks/cross-language/native-runtime
out=$(mktemp -d target/phase4.XXXXXX)
mkdir "$out/held" "$out/curves"
bin=target/release/kujo
before=$(git rev-parse 4772bdc5)
rev=$(git rev-parse HEAD)
export KUJO_BENCH_PROFILE='release native-default LTO off CGU16 strip none'
kujo run "$suite/run.kujo" --scheduler-no-timeout "$base" "$before" "$bin" "$rev" "$out" full 7 5 phase4
kujo run "$suite/compare.kujo" "$out/samples.json" "$out/summary.json"
kujo run "$suite/compare.kujo" "$out/samples.json" test
"$base" run "$suite/held-out/run.kujo" --scheduler-no-timeout "$base" "$before" "$bin" "$rev" "$out/held" 7 5 phase4
"$base" run --vm --scheduler-no-timeout "$suite/phase4/run.kujo" "$base" "$before" "$bin" "$rev" "$out/curves" 7
kujo run "$suite/features.kujo" --scheduler-no-timeout "$bin" "$out" phase3
kujo run "$suite/coverage.kujo" "$out/features.json"
kujo run "$suite/latency.kujo" --scheduler-no-timeout "$out/latency" "$base" "$bin" "$out/latency.json"
rustc --edition 2021 -O "$suite/replay.rs" -o "$out/replay"
"$out/replay" "$base" "$bin" > "$out/replay.json"
```

Use the [lab](../../benchmarks/cross-language/native-runtime/) for host
prerequisites and [curve definitions](../../benchmarks/cross-language/native-runtime/phase4/).
The feature matrix uses the Phase III mode names. Measurements route
through instrumented paths and cannot demonstrate closed worker selection.
Use `DEBUG_JIT=1` separately to see worker selection, generated bytes and
admission counts, or `DEBUG_JIT_IR=asm` for disassembly.

## Per-workload results

Times in milliseconds. Auto denotes the unflagged trial. Speedup is
III auto divided by IV auto. Default/C divides IV auto by Clang -O3.
Sub-millisecond changes can be noisy. The fixed string, log and JSON
cases allow scalar replacement of finite alternatives and length-only
outputs. The dynamic JSON reduction streams records while C materializes
a Jansson tree. Ratios describe these programs and representations only.
### Fixed kernels

| Workload | III auto | III VM | IV VM | III JIT | IV JIT | IV auto | C | Speedup | Default/C | III first | IV first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| arithmetic | 4.83 | 109.838 | 108.474 | 4.809 | 5.151 | 4.724 | 4.174 | 1.02 | 1.13 | 16.171 | 6.549 |
| arrays | 0.128 | 31.973 | 31.75 | 0.121 | 0.131 | 0.142 | 0.05 | 0.9 | 2.84 | 15.137 | 0.67 |
| calls | 0.231 | 25.397 | 25.099 | 0.203 | 0.219 | 0.199 | 0.164 | 1.16 | 1.21 | 9.002 | 0.639 |
| dictionaries | 0.19 | 37.439 | 38.489 | 0.168 | 0.185 | 0.201 | 0.474 | 0.95 | 0.42 | 16.216 | 0.74 |
| json | 0.287 | 58.252 | 58.823 | 0.263 | 0.289 | 0.31 | 6.406 | 0.93 | 0.05 | 9.788 | 0.664 |
| log_report | 0.181 | 79.187 | 76.266 | 0.16 | 0.172 | 0.191 | 0.689 | 0.95 | 0.28 | 20.487 | 0.759 |
| recursion | 0.584 | 159.338 | 160.454 | 0.546 | 0.529 | 0.576 | 0.192 | 1.01 | 3 | 10.981 | 11.906 |
| strings | 0.117 | 43.467 | 43.279 | 0.114 | 0.125 | 0.135 | 0.529 | 0.87 | 0.25 | 14.615 | 0.582 |

### Dynamic inputs, compact (1024 rows, 31 labels)

| Workload | III auto | III VM | IV VM | III JIT | IV JIT | IV auto | C | Speedup | Default/C | III first | IV first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.036 | 0.041 | 0.031 | 0.034 | 0.02 | 0.024 | 0.01 | 1.47 | 2.42 | 0.076 | 0.046 |
| dynamic_logs | 0.143 | 0.142 | 0.081 | 0.142 | 0.082 | 0.087 | 0.07 | 1.65 | 1.24 | 0.162 | 0.096 |
| json_decode | 0.271 | 0.272 | 0.24 | 0.269 | 0.253 | 0.267 | 3.692 | 1.01 | 0.07 | 0.307 | 0.288 |
| keyed_counts | 0.069 | 0.071 | 0.061 | 0.065 | 0.056 | 0.062 | 0.066 | 1.1 | 0.95 | 0.088 | 0.072 |
| nested_calls | 0.086 | 6.589 | 6.634 | 0.085 | 0.087 | 0.078 | 0.055 | 1.1 | 1.43 | 7.366 | 1.396 |
| utf8_scan | 0.037 | 0.043 | 0.045 | 0.036 | 0.037 | 0.04 | 0.036 | 0.93 | 1.1 | 0.063 | 0.058 |

### Dynamic inputs, sparse (4093 rows, 2017 labels)

| Workload | III auto | III VM | IV VM | III JIT | IV JIT | IV auto | C | Speedup | Default/C | III first | IV first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.107 | 0.118 | 0.082 | 0.116 | 0.059 | 0.065 | 0.045 | 1.63 | 1.47 | 0.154 | 0.093 |
| dynamic_logs | 0.54 | 0.498 | 0.266 | 0.535 | 0.285 | 0.302 | 0.282 | 1.79 | 1.07 | 0.56 | 0.314 |
| json_decode | 1.036 | 0.966 | 0.886 | 1.031 | 0.941 | 1.009 | 15.173 | 1.03 | 0.07 | 1.086 | 1.01 |
| keyed_counts | 0.336 | 0.336 | 0.293 | 0.351 | 0.289 | 0.305 | 0.921 | 1.1 | 0.33 | 0.392 | 0.374 |
| nested_calls | 0.296 | 24.445 | 25.172 | 0.303 | 0.291 | 0.265 | 0.212 | 1.12 | 1.25 | 14.962 | 1.594 |
| utf8_scan | 0.108 | 0.112 | 0.118 | 0.112 | 0.108 | 0.113 | 0.144 | 0.96 | 0.79 | 0.139 | 0.137 |

### Dynamic inputs, wide (8192 rows, 257 labels)

| Workload | III auto | III VM | IV VM | III JIT | IV JIT | IV auto | C | Speedup | Default/C | III first | IV first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.196 | 0.21 | 0.122 | 0.19 | 0.096 | 0.115 | 0.074 | 1.71 | 1.54 | 0.299 | 0.152 |
| dynamic_logs | 1.039 | 0.989 | 0.49 | 1.036 | 0.537 | 0.563 | 0.561 | 1.85 | 1 | 1.163 | 0.599 |
| json_decode | 2.024 | 1.856 | 1.604 | 2.046 | 1.833 | 1.899 | 31.099 | 1.07 | 0.06 | 2.123 | 1.928 |
| keyed_counts | 0.466 | 0.433 | 0.349 | 0.448 | 0.368 | 0.38 | 0.477 | 1.23 | 0.8 | 0.47 | 0.407 |
| nested_calls | 0.614 | 50.755 | 47.949 | 0.58 | 0.553 | 0.492 | 0.424 | 1.25 | 1.16 | 14.153 | 1.781 |
| utf8_scan | 0.217 | 0.216 | 0.21 | 0.201 | 0.208 | 0.225 | 0.285 | 0.96 | 0.79 | 0.251 | 0.255 |

## First-use cost and memory

The [main samples](native-runtime-phase-4/samples.json) and
[dynamic inputs](native-runtime-phase-4/held-out.json) use revision
`f399659f`. The last runtime change was `a3a550de`. The second comparison
uses the checked-in release profile (thin LTO, one codegen unit, stripped
symbols) with the same feature on both sides. Its recorded harness revision
`00ccae38` differs only in CI configuration. Use fresh target directories
and unset the three profile overrides before building that pair. These are
Intel Core i7-9750H, macOS x64 observations, not cross-platform estimates.

The following are cumulative medians in milliseconds and peak process RSS
in decimal MB, each over seven processes. See [development curves](native-runtime-phase-4/curves.json)
and [release-profile curves](native-runtime-phase-4/curves-thin-lto.json)
for explicit VM, Clang, checksums, raw calls, build provenance and tails.

| Scenario | Calls | III dev | IV dev | III release | IV release | III release MB | IV release MB | IV VM MB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| compact | 100 | 27.425 | 8.138 | 36.412 | 9.89 | 9.695 | 7.299 | 5.951 |
| compact_once | 1 | 7.509 | 1.612 | 8.473 | 1.483 | 5.87 | 7.266 | 5.796 |
| compact_twice | 2 | 21.103 | 1.506 | 25.153 | 1.603 | 9.699 | 7.266 | 5.796 |
| inventory | 10 | 1.796 | 0.524 | 5.238 | 1.095 | 7.168 | 7.184 | 7.188 |
| signed_long | 5 | 13.47 | 2.683 | 19.117 | 3.218 | 9.671 | 7.291 | 5.865 |
| signed_short | 10 | 15.887 | 5.126 | 22.153 | 6.372 | 9.765 | 7.311 | 5.87 |
| tiny | 10 | 0.995 | 0.987 | 1.094 | 1.086 | 5.874 | 5.833 | 5.767 |
| wide | 5 | 15.951 | 3.929 | 21.432 | 4.91 | 9.601 | 7.279 | 5.857 |

The compact release-profile trace crossed below VM cumulative time on
invocation one instead of three and stayed below through 100. Two calls
ran 15.69× faster than Phase III. Peak RSS fell by 25.1%
for two calls, but grew by 23.8% for one. The single call now pays for
compiler pages. The two-call trial still used 25.4% more RSS than explicit
VM. The inventory case benefits in both modes without depending on JIT.
The tiny curve does not establish a crossover. A single separate
development-profile run of all eight fixed kernels (three passes,
`/usr/bin/time -l`) reported 17,641,472 → 9,732,096 bytes for automatic
execution and 17,260,544 → 16,646,144 for eager JIT. Treat that single
observation as diagnostic only.

The fixed-suite classifier marked warmed calls as improved and the other
seven as mixed or noisy. In particular arrays, dictionaries, strings,
JSON length and log report have slower warm medians despite much faster
first calls. Recursion regressed on first use. The generic and direct
outer entries are still compiled alongside its scalar worker. Fixed
arrays retain signed remainder, bounds checks, overflow checks and
stack-slot traffic. A rejected experiment forwarded the last successful
private store to matching loads and masked positive power-of-two remainders
for proven nonnegative induction variables. In two alternating 13-process
runs at 500,000 iterations (11 warm observations), dictionary medians
improved from 2.970 to 2.379 ms and 2.917 to 2.370 ms. Array medians
regressed from 2.012 to 2.591 ms and 2.010 to 2.545 ms. The combined
change was discarded. These exploratory numbers are separate from the
committed suite. Do not generalize the faster fixed dictionary case to
arbitrary hashing, mutation or iteration.

## Startup and application checks

The [51 paired launches](native-runtime-phase-4/latency.json) after a warmup
round gave median startup 16.719 → 16.653 ms and CLI check 18.601 →
18.599 ms. These differences are too small for a speed claim. The check
command includes process startup and front-end work. It does not build
a native executable. The [offline replay](native-runtime-phase-4/replay.json)
verified output over 15 measured launches. Default process elapsed time
was 19.043 → 18.905 ms and explicit JIT 18.898 → 19.328 ms. No broad
application acceleration is established. There is no new AOT interface
or on-disk executable cache.

## Rollout decision

Keep automatic native execution opt-in. [The five-target workflow](https://github.com/kujolang/kujo/actions/runs/50492512728)
ran the native-default feature and rollback checks successfully on Linux
x64 and arm64, macOS x64 and arm64 and Windows x64. The standard parity
job also passed on those four Unix targets. The [Windows candidate](https://github.com/kujolang/kujo/actions/runs/50492512728/job/155798015666)
and [unchanged Phase III control](https://github.com/kujolang/kujo/actions/runs/50492512728/job/155798015613)
had the same eight failing library tests. They cover replacement with an
open docgen reader, concurrent cassette publication, two upload spool
contracts, TLS timeout observation, SQLite capacity, installer heredoc
parsing and serving-root cleanup. Non-Unix spooling currently rejects the
policy explicitly. Do not relax that restriction to satisfy a Unix test.
The Windows job remains red. The one-time control was retired after
comparison. The rollout tests run even when the library step fails.

These are execution checks on hosted runners. Only Intel macOS was
benchmarked. Require native performance and memory evidence on the other
targets, Windows library resolution, restricted-mode parity, and a release
decision before changing shipped defaults. The experiment adds no new
unsafe Rust. The strict inventory diff changes line references only.
It does not establish memory safety of generated code. No sanitizer or
Miri coverage is claimed.

## Local verification

Both ordinary debug tests and optimized tests with `native-default`
passed 4,703 tests each, with 30 ignored apiece. Each count excludes
the nested filtered subprocess result printed by one unit test. With
limited disk, each profile ran all 281 integration targets in batches
of 20, followed by `--lib --bins` and `--doc`, using locked dependencies.
The optimized test profile used the main campaign overrides. The thin
LTO build was exercised by the curves, not this full test suite.

`cargo fmt --check`, `cargo check --locked`, release check with
`native-default`, strict unsafe and TODO inventories, comparator
self-tests and ten structural coverage checks passed. Both VM and dual
fixture modes passed 150 runnable cases each with 11 skipped and zero
interpreter fallbacks. Independently recomputing every prefix and
peak RSS median from both curve files reproduced the stored summaries.
