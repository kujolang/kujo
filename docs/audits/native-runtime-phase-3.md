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
