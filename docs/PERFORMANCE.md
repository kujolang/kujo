# Kujo Performance Guide

[Top-five performance roadmap](LANGUAGE_INDEX_ROADMAP.md) · [Reproduce the index](LANGUAGE_INDEX_BENCHMARKS.md)

This guide describes Kujo's v1 performance posture. It avoids
public speed claims unless they are backed by committed benchmark artifacts or
repeatable commands in this repository.

## Experimental data runner

For trusted batch scripts that use the VM, local files, collections and JSON,
build the standalone runner from the repository root.

```sh
scripts/build_data.sh
target/release/kujo-data --version
target/release/kujo-data run benchmarks/cross-language/kujo-go-runtime/startup.kujo
# Pass script arguments after the separator.
target/release/kujo-data run my-script.kujo -- "input file.json"
```

The build script opts into a reduced native library. Each invocation reads,
parses and compiles the source and runs it in a fresh VM. The runner does
not cache scripts or results. Its only execution command is `run FILE [-- ARGS...]`.
Use the regular CLI for database, network, HTTP server, media, PDF, JIT,
archive, compression, platform, crypto, token, native search, web or XML functionality.

**Only run trusted code.** File access, imports and system operations remain
available. The runner rejects `--untrusted` and provides no sandbox. Treat
imported modules as executable code too.

Report timings as **kujo-data** and record the build revision. For comparisons,
use the same inputs and host, rotate fresh processes after warmup, verify every
output and report median elapsed time and peak memory separately. Include
startup and file I/O when comparing end-to-end CLI performance.

## Runtime Posture

[Phases XIII–XVII](audits/native-runtime-13-17/README.md) document the ARM64 array path, checked arithmetic blocks, five-host trial, standalone integer experiment and [dashboard](audits/native-runtime-13-17/comparison.html). Automatic execution remains opt-in.

[Phase XVIII](audits/native-runtime-phase-18/README.md) rechecks the integrated runtime. The [matrix](audits/native-runtime-phase-18/readiness.md) separates primary worker peaks, compiler pressure, retained bytes and optional endurance evidence.

[Phase XII](audits/native-runtime-phase-12.md) separates first and repeated log traversals, generated-code memory, and precompiled workers. Reproduce the [qualification checks](../benchmarks/cross-language/native-runtime/phase12/README.md) before making rollout claims. Profile-guided experiments use a separate build.

[Phases VIII–XI](audits/native-runtime-phase-8-11.md) compare the trial with
merged main. The [rollout matrix](audits/native-runtime-phase-8-11/rollout.md)
keeps automatic execution opt-in. Use the generated-code probe alongside
the ten primary workloads when checking peak memory.

[Phase VII](audits/native-runtime-phase-7.md) measures precompiled integer
workers against both the original sequential Clang program and a second
control with equivalent block composition. Use the [verification guide](../benchmarks/cross-language/native-runtime/phase7/README.md)
to reconstruct results. A VM reduction does not count as a JIT entry.

The [Phase VI report](audits/native-runtime-phase-6.md) includes the
[paired launch and memory procedure](../benchmarks/cross-language/native-runtime/phase6/README.md).
The gate compares process peaks including compilation, independently for
every host and workload. Retained heap and reserved stack are separate
diagnostics.

[Phase V](audits/native-runtime-phase-5.md) reports checked recursion,
fixed and data-dependent arrays, startup, retained memory and paired C
comparisons. The [reproduction guide](../benchmarks/cross-language/native-runtime/phase5/README.md)
separates local engineering builds from platform release-profile trials.

[Phase IV](audits/native-runtime-phase-4.md) compares matched trial builds
with explicit VM, JIT and Clang, including cumulative first-use cost,
peak RSS, per-workload regressions and platform status.

For development builds, see [Phase III](audits/native-runtime-phase-3.md)
for the automatic tiering trial, explicit VM control and paired comparisons.

Kujo is VM-first for normal execution:

```bash
kujo run script.kujo
```

The tree-walking interpreter remains available as an explicit compatibility and
debug path:

```bash
kujo run --interpreter script.kujo
```

The JIT is experimental and opt-in on JIT-compatible bytecode surfaces:

```bash
kujo run --jit script.kujo
```

### Low-latency trusted launcher

`kujo-run` is a smaller launcher for latency-sensitive trusted VM/JIT programs:

```bash
cargo build --release --locked --no-default-features --features runtime-jit --bin kujo-run
target/release/kujo-run --jit program.kujo
```

It uses the same lexer, parser, bytecode compiler, VM, builtins, module search,
cooperative scheduler, and regional JIT as `kujo run`, but avoids the general
CLI command router and can omit optional database, image, PDF, and archive
features. The reduced build above also omits network transports and the OS
credential-store adapter; network natives fail with an explicit feature-disabled
error, while local URL parsing helpers remain available. The launcher accepts
`kujo-run [--jit] [--] FILE`. Use `--` before a file named like an option.
The launcher reads UTF-8 source up to 1,048,576 bytes and displays up to eight
lexer or parser diagnostics with source locations and a count of any omitted
diagnostics. Use the full CLI for network or credential APIs, capability
flags, script arguments, runtime measurements, interpreter fallback,
process-lifetime controls, or scheduler deadlines.
error, while local URL parsing helpers remain available. It accepts only
`kujo-run [--jit | --safe-backend] FILE`; use the full CLI whenever a program needs network or
credential APIs, capability flags, script arguments, runtime measurements,
interpreter fallback, process-lifetime controls, or scheduler deadlines.

`--jit` is not the default runtime mode. When `--jit` is requested for a program
that contains an unsupported bytecode surface, Kujo emits deterministic fallback
messaging and executes the program on the VM without JIT. The CLI contract is
covered by `tests/jit_execution_contract.rs`.

The crate feature `runtime-jit` controls whether the JIT implementation is
compiled into the binary. It is enabled by the default feature set, and
`cargo check --no-default-features --features runtime-jit` is the reduced build
that checks JIT-only feature wiring. The default feature set includes
`runtime-network`; add that feature explicitly to a reduced build that needs
HTTP, DNS, sockets, TLS, external-link validation, or OS credential storage.

## Current Benchmark Evidence

Current launch-safe benchmark evidence is committed as generated artifacts and
audit notes. The benchmark publication boundary is defined in
`docs/BENCHMARK_PUBLICATION_POLICY.md`.

- `docs/PERF_HOT_PATH_AUDIT_2026-05-26.md`
- `docs/generated/VM_IMPORT_HEAVY_PERF_COMPARISON.md`
- `docs/generated/VM_IMPORT_HEAVY_CACHE_LOOKUP.md`

The committed import-heavy module-resolution evidence reports:

| Evidence | Result |
| --- | --- |
| Cold nested dotted startup comparison | baseline median `350.61 ms`; current median `40.763 ms`; median delta `-88.37%`; `PASS` against the documented 20% regression threshold |
| Warm cached lookup | warm median `251.22 us`; cold median `35.467 ms`; approximately `141x` warm-cache improvement |

These numbers are regression evidence for the named benchmark workloads, not a
general claim that all Kujo programs have the same speedup.

## Reproducing Benchmark Evidence

Run the committed perf contract tests:

```bash
cargo test --test vm_import_heavy_perf_comparison_contract
cargo test --test vm_import_heavy_cache_lookup_contract
```

Re-run the Criterion benchmark family when runtime or module-loading changes
materially affect these paths:

```bash
cargo bench --bench v1_perf_benchmarks -- import_heavy_nested_dotted_ --noplot --sample-size 10 --warm-up-time 0.5 --measurement-time 1
```

For AI-native pure helper regression checks, run the filtered helper group:

```bash
cargo bench --bench v1_perf_benchmarks -- ai_native_helpers --noplot --sample-size 10 --warm-up-time 0.5 --measurement-time 1
```

This group covers `ai_request_hash` with large message arrays,
`json_schema_validate` with nested objects, `vec_top_k` over embedding-like
arrays, and `ai_fit_context` with a large prompt corpus. Treat these as internal
regression signals until raw artifacts and environment details are preserved for
publication.

Refresh generated artifacts only after inspecting the new benchmark output and
confirming the method and environment are comparable.

## Profiling Tools

Kujo includes profiling commands for local investigation:

```bash
kujo profile script.kujo
kujo profile script.kujo --cpu
kujo profile script.kujo --memory
kujo profile script.kujo --jit
kujo profile script.kujo --flamegraph profile.txt
```

The profiler output can include CPU, memory, and JIT statistics sections. Treat
JIT statistics as instrumentation for experimental opt-in runs, not as evidence
that default `kujo run` used JIT.

## Benchmarking Commands

Kujo includes a benchmarking command for local scripts:

```bash
kujo bench examples/benchmarks/
kujo bench fibonacci.kujo
kujo bench fibonacci.kujo -i 20 -w 5
```

Benchmark output is useful for local comparison and regression diagnosis. Do not
publish broad cross-language or JIT speedup claims from ad hoc runs; use a
documented benchmark campaign with pinned hardware, commands, inputs, and
artifacts.

## Optimization Guidance

- Use default VM execution for production-like script runs.
- Use `--interpreter` when isolating interpreter/VM differences or debugging.
- Use `--jit` only for experiments or workloads that are known to stay within
  the currently supported JIT surface.
- Keep hot loops type-stable when testing JIT behavior.
- Prefer native helpers for filesystem, collection, crypto, archive, image, and
  database work when they match the task.
- Profile before optimizing; do not infer bottlenecks from source shape alone.

## Troubleshooting

### Program is slower than expected

Run:

```bash
kujo profile script.kujo
```

Check whether the workload is CPU-bound, I/O-bound, allocation-heavy, or using
the interpreter path.

### JIT was requested but did not run

Check for the fallback message:

```text
JIT opt-in requested, but this program is not JIT-compatible (...). Falling back to VM bytecode execution without JIT.
```

That message means the program completed on the VM path after an explicit JIT
request encountered an unsupported surface.

### Feature-reduced build behavior is unclear

Use the feature-matrix checks tracked by release readiness:

```bash
cargo check --no-default-features
cargo check --no-default-features --features runtime-jit
cargo check --no-default-features --features runtime-db,runtime-image,runtime-archive
```

## Related Docs

- `README.md` for runtime mode recommendations.
- `docs/VM_INTERPRETER_PARITY_MATRIX.md` for VM/interpreter parity and the
  current JIT boundary statement.
- `docs/RELEASE_PROCESS.md` for release-gate and optional benchmark smoke
  commands.
- `docs/BENCHMARK_PUBLICATION_POLICY.md` for launch-safe claims versus internal
  regression signals.
- `docs/HETZNER_BENCHMARK_SETUP_AND_PRICING.md` and
  `docs/SSG_BENCHMARK_NEXT_STEPS.md` for future publishable benchmark campaign
  planning.

## LSP Latency Guardrails

Kujo tracks conservative latency guardrails for key editor-loop operations using
representative source samples:

- completion (`textDocument/completion` equivalent helper path)
- diagnostics (`textDocument/publishDiagnostics` equivalent helper path)
- hover (`textDocument/hover` equivalent helper path)

Guardrail test:

```bash
cargo test --test lsp_latency_guardrails
```

Related reliability tests:

```bash
cargo test lsp_server::tests::cancelled_request_returns_cancelled_error
cargo test lsp_server::tests::timeout_returns_timeout_error_shape
cargo test lsp_server::tests::non_object_json_message_does_not_panic_or_emit_response
```

Last updated: 2026-06-20 for v1.0 benchmark publication posture.

## Experimental automatic tiering (unreleased)

The [paired runtime lab](../benchmarks/cross-language/native-runtime/README.md) separates process latency, first use, warm execution and output checks. Report per-workload timings and disclose missing tiers.
See the [engineering record](audits/native-runtime-performance-2026-12-18.md).

The [Phase II study](audits/native-runtime-phase-2.md) separates fixed local
aggregates from runtime-supplied records and JSON decoding. Check which
operations materialize output before comparing rates.
