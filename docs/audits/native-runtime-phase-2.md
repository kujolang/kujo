# Phase II runtime engineering

This branch is based on Phase I commit `45e123954e4e0098b7f4a8637456f27260a8b88b`.
It keeps the VM as the default. Both Cranelift modes remain experimental. No
language, command-line, capability or release-status change is intended.

## What changed and how to verify it

Phase I's diagnostic trace reported zero proven integer sites in the fixed
array, dictionary, text, encoding and log loops. The integer pass stopped
at the first aggregate operation or call. The two-argument helper also
returned through the VM on every iteration. The new paths cover distinct
cases. A run with `--jit` can still spend most of its time in Rust or the VM.

| Area | Implementation and evidence | Limit or fallback |
|---|---|---|
| VM calls | `vm/integer_leaf.rs` evaluates short local-only integer expressions against the caller's argument window. No argument is consumed on a miss. | Supports a taken leading comparison guard and at most four parameters, 32 bytecodes, 16 live operands. Errors retry normal frame entry. |
| VM data movement | `vm.rs` borrows eligible arguments and literal-index reads, combines statement stores and moves array suffixes in order. The direct standard library table still follows capability validation. | Dynamic names, receivers, invalid operands and unsupported overloads keep normal lookup and diagnostics. |
| Nested calls | `jit/leaf_loop.rs` substitutes up to four pure calls into a private chunk. It evaluates each argument once, rebases branches and runs the existing integer proof again. | Every entry checks actual integer arguments, remaining depth and callable identities. An arithmetic miss leaves the frame before generic retry so the callee appears in diagnostics. |
| Local collections | `jit/local_collections.rs` emits a separate Cranelift entry for closed loops. Fixed-size integer arrays and unique-key maps use private stack storage. | At most 32 entries per aggregate and 128 words total. Unsigned bounds guards or positions in the known key list dominate every dynamic address. No aggregate can escape. |
| Text | A checked selector represents one of a bounded set of literal strings. Pure UTF-8 length, substring tests and constant split projections propagate through that set. | String lengths count Unicode scalar values. Unknown keys, incomplete projections and unsupported consumers decline specialization. This is constant propagation on literal inputs. |
| Encoding | For a private flat array of signed integers used only for compact JSON length, compute brackets, commas, signs and decimal widths directly. | This does not measure writing JSON bytes. Pretty output, escaping, noninteger inputs and observable strings keep the serializer. |
| Dynamic data | `vm/borrowed_fold.rs` recognizes a checked integer reduction over an input array, optionally with a predicate, split fields or a parsed JSON source. Grouped reductions can use a private integer vector or randomized string map. | Runs before tier selection. No JIT compilation is needed. Up to 16 expression slots and 16 split fields, with at most 65,536 initialized counters. JSON goes through the regular parser, including byte and depth limits. |

The sole successful output of a speculative reduction is an integer. Partial
results stay private. A bad row, arithmetic failure, missing key, unknown
binding or unsupported effect takes ordinary execution with the input still
intact. No callback, external write or capability-bearing operation is
permitted inside these plans. The borrow of the globals map in a VM reduction
ends before fallback. Tasks with cancellation state and instrumented runs use
ordinary paths for whole reductions and speculative JIT workers. The 64-entry
guarded code table is local to its compiler and uses bytecode identities.
It stores no pointers into guest collections. Changing a callable invalidates
selection even at a warm call site.

The additional compiler passes reuse the existing backend, depth budget and
generic executable entry. No persistent executable cache is used. A native
executable build command would also need relocatable helper imports, a
versioned runtime ABI, link and packaging support and startup-time binding
checks. This change does not provide AOT compilation.

## Reproduction

Build Phase I and the candidate in separate worktrees with the same toolchain.
For each worktree run

```sh
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_STRIP=none CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=6
cargo build --release --locked --bin kujo
```

Set BASE to the Phase I binary. From the candidate root run

```sh
suite=benchmarks/cross-language/native-runtime
out=$(mktemp -d target/phase2.XXXXXX)
mkdir "$out/held"
bin=target/release/kujo
before=$(git rev-parse 45e12395)
after=$(git rev-parse HEAD)
kujo run "$suite/run.kujo" --scheduler-no-timeout "$BASE" "$before" "$bin" "$after" "$out" full 5 3 auto
kujo run "$suite/compare.kujo" "$out/samples.json" "$out/summary.json"
kujo run "$suite/compare.kujo" "$out/samples.json" test
kujo run "$suite/features.kujo" --scheduler-no-timeout "$bin" "$out" auto
kujo run "$suite/coverage.kujo" "$out/features.json"
"$BASE" run "$suite/held-out/run.kujo" --scheduler-no-timeout "$BASE" "$before" "$bin" "$after" "$out/held" 5 3
kujo run "$suite/latency.kujo" --scheduler-no-timeout "$out/latency" "$BASE" "$bin" "$out/latency.json"
rustc --edition 2021 -O "$suite/replay.rs" -o "$out/replay"
"$out/replay" "$BASE" "$bin" > "$out/replay.json"
```

The [fixed suite](../../benchmarks/cross-language/native-runtime/README.md)
uses live counts and seeds. The [second suite](../../benchmarks/cross-language/native-runtime/held-out/README.md)
uses shared generated data and Clang with Jansson. These second fixtures
informed optimization, so they are generalization checks within this study.
The references differ in representation and allocation strategy. In
particular, the fixed C JSON loop uses snprintf and the dynamic C JSON loop
materializes Jansson objects. No language-wide speed ratio follows from them.

For code inspection set `DEBUG_JIT=1 DEBUG_JIT_IR=asm` on a separate invocation.
Use `cargo test --test native_collections --test jit_inline_leaf` to check
selection and behavior. The native parity workflow runs both tests on the
supported OS and CPU matrix. Its gates check structure and results, with no
shared-runner timing threshold.

## Results on Intel macOS

Measured code revision `36cc8ef06e31db40fbe9998b0e5584ea8c18cbf9`, Intel
i7-9750H, Darwin 25.6.0 x86_64, Apple Clang 17.0.0 with -O3, Jansson 2.15.1,
Rust 1.96.0. The SHA-256 of the preserved Phase I executable was
`66f2a22882f95285421a652a9df7bcce7d881da77752b711b0df2602469d932f`.
The Phase II executable was
`0e825ac44dbf5025796af7d15f6c1a3c81153e5ac8b484d90ec7225664fed59e`.
The local evidence archive `Kujo-Phase-II-36cc8ef0.zip` beside the worktree
has SHA-256 `0e4f53d81d59e7dd03005dbcc7d5031d72e16c980957f7ebb78c2b4115bfbb64`.
It contains the original paired campaign and the final rerun, sample metadata,
feature matrix, listings from diagnostic runs and verification logs.

All elapsed times below are milliseconds. Each cell is the median of five
process medians with three timed samples after one warmup in each process.
The last column divides Phase II explicit JIT mode by C using unrounded
times. Ratios below one mean Kujo took less time on that workload.

### Fixed programs

| Workload | VM I | VM II | JIT I | JIT II | Auto II | C | II/C |
|---|---:|---:|---:|---:|---:|---:|---:|
| Arithmetic, 1M | 187.117 | 188.415 | 8.354 | 7.855 | 8.313 | 6.465727 | 1.215 |
| Fibonacci, 25 | 376.997 | 269.998 | 1.034 | 1.019 | 1.070 | 0.304854 | 3.344 |
| Calls | 77.623 | 43.148 | 77.953 | 0.343 | 0.353 | 0.264631 | 1.294 |
| Array | 60.936 | 55.843 | 32.462 | 0.204 | 0.230 | 0.081187 | 2.518 |
| Dictionary | 68.633 | 64.249 | 73.022 | 0.289 | 0.324 | 0.787239 | 0.367 |
| Strings | 139.274 | 75.908 | 205.469 | 0.197 | 0.211 | 0.873078 | 0.226 |
| Compact JSON length | 150.798 | 101.532 | 201.164 | 0.698 | 0.719 | 10.821728 | 0.064 |
| Log report | 154.453 | 132.870 | 300.323 | 0.279 | 0.287 | 1.176565 | 0.237 |

The comparator classified all six targeted JIT changes as improvements.
It classified VM array timings, arithmetic in both modes and JIT recursion
as mixed or noisy. The other VM changes were improvements. The fixed text
and dictionary rows benefit from known literal alternatives and the JSON
row elides serialization. They cannot establish general string, dictionary,
log processing or encoding parity.

First-use times include JIT work. For example calls took 91.430 → 13.547 ms
in explicit JIT mode, versus 115.078 ms on the first automatic invocation.
Arrays took 55.847 → 22.456 ms and automatic took 35.075 ms. Auto warms up
before whole-function promotion. The first and warm columns should never be
combined to predict short-script latency.

### Runtime-supplied data

| Rows / labels | Workload | VM I | VM II | JIT I | JIT II | Auto II | C | II/C |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1024 / 31 | Nested calls | 20.148 | 9.474 | 23.255 | 0.260 | 0.283 | 0.074242 | 3.500 |
| 1024 / 31 | Array buckets | 2.128 | 0.109 | 2.416 | 0.092 | 0.104 | 0.013686 | 6.726 |
| 1024 / 31 | Dictionary counts | 2.358 | 0.138 | 3.716 | 0.130 | 0.132 | 0.090489 | 1.438 |
| 1024 / 31 | UTF-8 scan | 2.752 | 0.091 | 3.579 | 0.073 | 0.084 | 0.049214 | 1.474 |
| 1024 / 31 | JSON decode and reduce | 8.550 | 3.911 | 8.491 | 2.926 | 3.501 | 5.292726 | 0.553 |
| 1024 / 31 | Logs | 8.430 | 0.275 | 11.492 | 0.271 | 0.274 | 0.093491 | 2.894 |
| 8192 / 257 | Nested calls | 173.260 | 76.889 | 196.443 | 2.015 | 2.084 | 0.621573 | 3.241 |
| 8192 / 257 | Array buckets | 17.895 | 0.641 | 22.186 | 0.627 | 0.596 | 0.138564 | 4.526 |
| 8192 / 257 | Dictionary counts | 20.883 | 0.988 | 34.375 | 1.013 | 1.094 | 0.694713 | 1.458 |
| 8192 / 257 | UTF-8 scan | 23.803 | 0.540 | 31.086 | 0.538 | 0.493 | 0.422062 | 1.276 |
| 8192 / 257 | JSON decode and reduce | 67.045 | 38.810 | 72.074 | 39.295 | 40.502 | 48.362212 | 0.813 |
| 8192 / 257 | Logs | 72.540 | 2.226 | 95.383 | 2.269 | 2.210 | 0.811994 | 2.794 |

The dynamic nested-call kernel entered guarded native code. The other five
used the common VM reduction plan under both runtime flags. That plan still
interprets checked expression terms per row, loads tagged keys and checks
indices. This is particularly expensive relative to C's simple direct
counter increment. Logs still split UTF-8 and parse fields. The nested
integer helper keeps overflow guards and intermediate bindings. No timing
here isolates the cost of a single check. Future typed lowering should
compare compile cost and execution across row counts before changing
the collection ABI.

### Tradeoffs and decisions

- `e685e95a` added the dynamic suite. `c1c63e84` and `667ec2b3` added
  VM operand movement and private reductions. `b0993945` and `fc67a6fb`
  added native call and aggregate variants. The tables measure the integrated
  change. They do not attribute the full improvement to each individual patch.
- An initial guard rejected every additional lexical scope. Diagnostics showed
  successful compilation with generic execution inside the harness loop.
  The retained guard checks actual dependency shadowing. Tests require
  repeated selection inside a surrounding loop.
- The first paired run at `3556ee00` exposed a VM Fibonacci regression from
  357.814 to 404.275 ms. The scalar evaluator was inspecting a branch and
  declining every invocation. `36cc8ef0` accepts a taken pure integer return
  after a leading comparison. Other arms use normal frames. The final rerun
  reversed the regression while preserving depth limits and error behavior.
- Two separate 51-pair runs measured startup at 22.004 → 23.368 and
  22.877 → 21.233 ms. CLI check took 25.342 → 24.851 and 23.748 → 25.217 ms.
  Neither direction repeated. Check includes process launch and frontend
  validation. These numbers cannot establish a compiler speedup.
- Strict AI replay over 15 post-warmup launches took 25.334 → 25.116 ms
  in VM mode and 25.762 → 24.504 ms in JIT mode. Automatic took 24.453 ms.
  Output matched. This startup-heavy application has no C equivalent here.
- The existing allocation probe at 1,000 calls moved from 2,014 allocations
  and 8,494 requested bytes in the Phase I record to 1,008 and 2,302 in
  each of three Phase II repetitions. The incremental budget is now one
  allocation per call. The binary grew from 56,985,336 to 57,135,008 bytes.
  Single process peak RSS samples in bytes were 6,762,496 → 6,770,688 for
  VM and 18,903,040 → 17,276,928 for JIT. They do not establish a general
  reduction in memory use.

### Verification

On Intel macOS, `cargo fmt --check`, `cargo check --locked`, release check
and both `cargo test --locked --no-fail-fast` profiles passed. Each profile
passed 4,671 tests with 30 ignored, including the CLI, diagnostics, ownership,
capability, cancellation and parity suites. The two allocation diagnostics
also passed separately. VM and dual each passed 150 runnable fixtures with
11 skipped and zero dual fallbacks. The comparator self-test, 68 feature
checks, 10 structural gates and both strict inventory generators passed.
Generated CSV content matched after excluding source line numbers.
No new unsafe Rust was needed. Other platforms are covered by workflow
configuration only. No sanitizer, Miri or remote CI execution is claimed.
