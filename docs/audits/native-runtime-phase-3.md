# Phase III native execution trial

The comparison baseline is Phase II `a614b3c9`. The archived Intel macOS
binary measured at `36cc8ef0` has SHA-256
`0e825ac44dbf5025796af7d15f6c1a3c81153e5ac8b484d90ec7225664fed59e`.
The subsequent Phase II commit recorded evidence. This is development work.
No installer, published runtime or language syntax changed.

## Execution policy

Build with `--features native-default` for an unflagged trusted run to start
on the VM and automatically compile hot regions. `--vm` selects bytecode
without Cranelift. It retains the VM's Rust fast paths. `--jit` remains
eager and `--auto-jit` explicitly selects the adaptive policy. The interpreter
is separate. DISABLE_JIT suppresses automatic compilation. Ordinary builds
retain VM-first behavior pending platform and application validation.
Unflagged restricted, instrumented and DEBUG_VM runs retain the VM even in
the trial build. Explicit requests still use the existing capability policy.

A first-call hint looks for a zero-initialized counter compared with an
immutable integer parameter of at least 16,384 and a backedge to that test.
The scan covers at most 256 bytecodes and accepts integer arguments only.
It tolerates compiler-generated releases of dead arguments. A bound can
overestimate work, especially with early exits. This threshold is a trial
heuristic. It cannot authorize a transformation. After a predicted attempt
the ordinary call threshold cannot trigger a second attempt. Other calls
retain Phase II's call and backedge counters and normal fallback.

## Findings and invariants

* Phase II emitted two hardware divides in the nested-call trace. In
  `ffe8e17d`, a suffix of simple argument loads in one basic block supplies
  literal facts. Original evaluation, private parameter stores, identity
  guards and handling of zero and signed overflow remain. Branch targets
  stop propagation. The compiler reuses existing constant division lowering.
* In `3ab57f3d`, two tagged expression interpreters per grouped row become
  typed operations on at most four operands per expression. Only trees with
  the original association fit. Checked intermediates, key types, table
  capacity, duplicate labels and evaluation order are unchanged. The update
  sees the old cell and the reduction sees the new cell. The wider expression
  language still uses the Phase II evaluator.
* The same commit projects only through the last referenced split field,
  fuses conversions with field reads and directly tests simple substring
  predicates. Single-byte delimiters use character splitting. Empty and
  multibyte delimiters keep substring semantics. Bad conversions, short rows
  and overflows retain ordinary diagnostics.
* A streaming JSON visitor consumes at most eight scalar fields per object
  in a top-level array, searching in reverse for duplicate keys. It requires
  signed integers or borrowed strings, checks the shared input limit and
  validates the end of the document. Escapes, additional nesting and other
  unsupported inputs retry the existing parser. Rejection late in a document
  can cost a second parse. The fast path stores only one record at a time.
* All four private reductions run before JIT selection. They preserve the
  original arguments and only publish a final integer. Unsupported effects,
  shadowed dependencies, cancellation contexts and measurement runs retain
  ordinary dispatch. No raw pointers, persistent cache or ABI changes were
  introduced.
* Branching integer recursion can return a terminal argument or literal
  directly in the parent. The comparison uses the child's argument. A child
  with insufficient depth must enter the existing exhaustion path. Calls
  with effects, instrumentation or cancellation retain generic frames.

## Reproduction

Build both worktrees with the same Rust toolchain and these settings.
Use only the candidate feature on the Phase III line.

```sh
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_STRIP=none CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=6
cargo build --locked --release --bin kujo                    # Phase II
cargo build --locked --release --bin kujo --features native-default  # Phase III
```

From the Phase III root, set BASE to the absolute Phase II executable path.
The host needs Clang, Jansson with pkg-config, Go, Rust and Kujo.

```sh
suite=benchmarks/cross-language/native-runtime
out=$(mktemp -d target/phase3.XXXXXX)
mkdir "$out/held"
bin=target/release/kujo
before=$(git rev-parse a614b3c9)
rev=$(git rev-parse HEAD)
kujo run "$suite/run.kujo" --scheduler-no-timeout "$BASE" "$before" "$bin" "$rev" "$out" full 7 5 phase3
kujo run "$suite/compare.kujo" "$out/samples.json" "$out/summary.json"
kujo run "$suite/compare.kujo" "$out/samples.json" test
kujo run "$suite/features.kujo" --scheduler-no-timeout "$bin" "$out" phase3
kujo run "$suite/coverage.kujo" "$out/features.json"
"$BASE" run "$suite/held-out/run.kujo" --scheduler-no-timeout "$BASE" "$before" "$bin" "$rev" "$out/held" 7 5 phase3
kujo run "$suite/latency.kujo" --scheduler-no-timeout "$out/latency" "$BASE" "$bin" "$out/latency.json"
rustc --edition 2021 -O "$suite/replay.rs" -o "$out/replay"
"$out/replay" "$BASE" "$bin" > "$out/replay.json"
DEBUG_JIT=1 DEBUG_JIT_IR=asm "$bin" run "$suite/held-out/probe.kujo" "$out/held/wide.json" 2 2>"$out/code.log"
```

For each workload report the median of process medians after one first
invocation per process. First calls can include compilation and warmup.
The clocks inside the probes exclude process launch and printing. Neither
CLI check nor bytecode generation is native executable compilation. All
systems must match frozen outputs. The sparse input uses 4,093 rows and
2,017 labels to test a different locality regime. The compact and wide
cases informed tuning. Fixed literals allow propagation, and the fixed JSON
case requests only encoded length. Use dynamic decode for parsing claims.
The C reference uses Jansson. Its allocations and data layout differ from
Kujo's. See the [Phase II study](native-runtime-phase-2.md) for context.

## Final observations

Measured revision `02ee8e6333dd5f6c21223cf39ecf99bd7d5be171`, Intel
Core i7-9750H, Darwin 25.6 x86-64, Apple Clang 17 -O3, Rust 1.96.0.
See the [raw fixed samples](native-runtime-phase-3/samples.json),
[summary](native-runtime-phase-3/summary.json), [dynamic samples](native-runtime-phase-3/held-out.json)
and [feature matrix](native-runtime-phase-3/features.json). The baseline
and candidate hashes and command arrays are part of the samples.

Times are milliseconds. The first six numeric columns are warmed medians.
Speedup divides the Phase II VM time by the Phase III trial default.
Default/C divides the trial default by Clang. The last two columns compare
first calls with no runtime flags. The explicit JIT columns isolate changes
when comparing the same tier. They are especially important for calls, where
the large default gain includes switching tiers. A mode name does not prove
that a given operation ran in generated code.

### Fixed kernels

| Workload | II VM | III VM | II JIT | III JIT | III default | C | Speedup | Default/C | II first | III first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| arithmetic | 175.509 | 180.974 | 7.898 | 7.759 | 8.527 | 6.419 | 20.58 | 1.33 | 189.305 | 25.154 |
| arrays | 52.502 | 55.537 | 0.206 | 0.205 | 0.229 | 0.081 | 229.74 | 2.81 | 55.966 | 25.055 |
| calls | 40.995 | 43.074 | 0.361 | 0.36 | 0.355 | 0.26 | 115.43 | 1.36 | 44.042 | 13.599 |
| dictionaries | 59.613 | 64.748 | 0.288 | 0.288 | 0.304 | 0.781 | 195.82 | 0.39 | 63.755 | 26.864 |
| json | 95.67 | 104.817 | 0.685 | 0.452 | 0.494 | 10.789 | 193.49 | 0.05 | 102.549 | 15.482 |
| log_report | 128.388 | 138.383 | 0.276 | 0.275 | 0.29 | 1.161 | 443.33 | 0.25 | 135.896 | 34.12 |
| recursion | 258.796 | 282.737 | 1.017 | 0.929 | 0.972 | 0.304 | 266.31 | 3.2 | 280.141 | 17.293 |
| strings | 72.161 | 74.894 | 0.197 | 0.194 | 0.203 | 0.844 | 354.73 | 0.24 | 75.292 | 24.804 |

### Dynamic inputs, compact (1024 rows, 31 labels)

| Workload | II VM | III VM | II JIT | III JIT | III default | C | Speedup | Default/C | II first | III first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.115 | 0.08 | 0.108 | 0.059 | 0.06 | 0.016 | 1.92 | 3.77 | 0.183 | 0.122 |
| dynamic_logs | 0.312 | 0.228 | 0.311 | 0.217 | 0.219 | 0.105 | 1.42 | 2.08 | 0.335 | 0.222 |
| json_decode | 4.79 | 0.423 | 4.444 | 0.415 | 0.414 | 5.651 | 11.57 | 0.07 | 5.025 | 0.428 |
| keyed_counts | 0.157 | 0.123 | 0.151 | 0.106 | 0.129 | 0.099 | 1.22 | 1.3 | 0.191 | 0.133 |
| nested_calls | 10.852 | 10.572 | 0.288 | 0.128 | 0.141 | 0.081 | 76.9 | 1.75 | 10.971 | 10.664 |
| utf8_scan | 0.098 | 0.081 | 0.106 | 0.058 | 0.067 | 0.055 | 1.46 | 1.23 | 0.134 | 0.095 |

### Dynamic inputs, sparse (4093 rows, 2017 labels)

| Workload | II VM | III VM | II JIT | III JIT | III default | C | Speedup | Default/C | II first | III first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.349 | 0.203 | 0.353 | 0.183 | 0.189 | 0.084 | 1.85 | 2.27 | 0.416 | 0.26 |
| dynamic_logs | 1.21 | 0.832 | 1.247 | 0.831 | 0.803 | 0.442 | 1.51 | 1.81 | 1.197 | 0.889 |
| json_decode | 20.608 | 1.6 | 20.922 | 1.641 | 1.686 | 25.274 | 12.22 | 0.07 | 24.419 | 1.624 |
| keyed_counts | 0.86 | 0.62 | 0.782 | 0.547 | 0.569 | 1.44 | 1.51 | 0.4 | 0.918 | 0.656 |
| nested_calls | 41.112 | 42.962 | 1.105 | 0.477 | 0.469 | 0.337 | 87.63 | 1.39 | 41.875 | 24.286 |
| utf8_scan | 0.274 | 0.235 | 0.298 | 0.212 | 0.194 | 0.223 | 1.41 | 0.87 | 0.308 | 0.276 |

### Dynamic inputs, wide (8192 rows, 257 labels)

| Workload | II VM | III VM | II JIT | III JIT | III default | C | Speedup | Default/C | II first | III first |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| bucket_array | 0.657 | 0.417 | 0.713 | 0.396 | 0.4 | 0.126 | 1.64 | 3.18 | 0.71 | 0.427 |
| dynamic_logs | 2.355 | 1.726 | 2.297 | 1.608 | 1.64 | 0.855 | 1.44 | 1.92 | 2.51 | 1.668 |
| json_decode | 40.773 | 3.157 | 41.784 | 3.098 | 3.066 | 52.459 | 13.3 | 0.06 | 46.793 | 3.353 |
| keyed_counts | 1.163 | 0.753 | 1.06 | 0.746 | 0.76 | 0.738 | 1.53 | 1.03 | 1.149 | 0.814 |
| nested_calls | 80.76 | 81.674 | 2.132 | 0.829 | 0.816 | 0.645 | 99 | 1.26 | 82.413 | 23.472 |
| utf8_scan | 0.627 | 0.466 | 0.538 | 0.37 | 0.444 | 0.442 | 1.41 | 1 | 0.589 | 0.419 |

### Tradeoffs and repeat experiments

* In the initial run at `39a6ce75` the fixed JSON length JIT median regressed
  from 0.704 to 0.946 ms. `29aea392` uses an integer bit-length estimate
  with one decimal boundary correction. Tests cover every power of two and
  ten in range and adjacent signed values. Final JIT time fell from 0.685
  to 0.452 ms. This optimization does not generate JSON bytes.
* The first version missed dictionary setup. Recognizing MakeDictWithKeys
  cut the trial first dictionary call from 80.9 to 26.9 ms and log report
  from 162.1 to 34.1 ms across runs. Dead argument releases also needed to
  be accepted. These are observations from separate runs.
* A trace of compact calls showed repeated partial loop entries followed by
  helper compilation and then whole-function compilation. At `fa59fe60`
  the median first call took 42.138 ms. In `05ac159b` pending callers with
  short call-containing loop bodies can wait up to 16 times the usual
  backedge budget before partial compilation. Whole-function promotion
  still occurs on reentry. During warmup pure integer leaves may use the
  existing stack evaluator. Measurement runs preserve their original paths.
  First compact call time fell to 10.664 ms. **The second invocation pays
  for compilation** (22.869 ms median). The median sum of the first two
  calls is 33.150 ms versus 21.578 ms for Phase II VM. The warm column
  includes this sample in each process median. Short two-call programs can
  still lose. This is a reason to keep the rollout gated.
* The fixed workloads all had higher explicit VM medians in the final
  campaign (roughly 3–10%). The paired comparator classified them as mixed.
  In the preceding campaign the same medians were lower than Phase II.
  No general VM speedup is established. Explicit JIT improved most clearly
  on recursive calls and JSON length. Inspection of the wide nested-call
  listing showed two idiv instructions in Phase II and none in Phase III.
  The wide explicit JIT speedup was 2.57×.
* Checked sum fusion in `9ec5874c` retains operand order. The wide array
  still walks tagged inputs and performs checked key extraction, bounds
  checks and arithmetic for private counters. A compact typed input ABI
  would need lifetime and invalidation rules. The C probe works on packed
  indices. No universal 1.2× target was met. The streaming JSON path
  avoids the reference parser's full object materialization, so its lead
  cannot be extrapolated to general parsing or serialization.

### Startup, resources and verification

The [51 paired launches](native-runtime-phase-3/latency.json) after warmup
gave median startup 27.494 → 25.304 ms and CLI check 29.743 → 28.477 ms.
[Strict replay](native-runtime-phase-3/replay.json) matched output and took
31.457 → 29.276 ms over 15 measured launches. These are local process
measurements with no general startup or compiler guarantee. One macOS
`/usr/bin/time -l` sample per mode on the full kernels with three passes
showed default peak RSS 6,787,072 → 18,399,232 bytes and explicit JIT
17,944,576 → 17,854,464 bytes. Automatic compilation increases default
memory here. Binary size was 57,135,008 → 57,131,280 bytes. Phase III's
initial allocation probe still reported 1,008 allocations and 2,302 requested
bytes at 1,000 VM calls in three repetitions.

The initial full debug run passed 4,681 tests with 30 ignored. After the
width and prediction changes, focused debug tests passed 1,493 with nine
ignored. The final full release run with `--features native-default` passed
4,687 tests with 30 ignored. Five checks in the first release attempt
required a deleted debug executable. Three test harnesses now select
Cargo's active profile executable with the same assertions. The final VM
and dual runs each passed 150 fixtures with 11 skipped and no dual fallback.
Formatting, debug and release checks, both strict inventory generators,
85 feature probes, 10 structural gates and comparator checks passed.
The full debug suite preceded the final warmup change. The release run
includes the new deferral and repeated-call tests.

Only Intel macOS ran locally. The workflow includes Linux x64/arm64,
macOS x64/arm64 and Windows x64. No remote CI, sanitizer or Miri result
is claimed. The installed nightly lacked Miri. No new unsafe Rust was
needed. Cross-platform execution evidence, short-run economics and memory
budgets remain rollout gates. No native executable command or backend
replacement was introduced. Relocatable helper calls, runtime ABI versioning,
linking, module packaging and fallback remain prerequisites for AOT.
