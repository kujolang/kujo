# Phase 3 · lightweight startup

[Roadmap](LANGUAGE_INDEX_ROADMAP.md) · [Launcher](LIGHT_RUNTIME.md) ·
[Phase 2 baseline](LANGUAGE_INDEX_PHASE_2.md)

## Comparison and acceptance

All timed runs use edition 12's original suite, pinned at
`b17ba1b1cd7c8157bf80695a66cea4156b93a5c3`. The source digest remains
`47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a`
and the reference source score remains 55.68. There is no published ranking
change. Hosted Linux measurements use an available pinned logical CPU.
They do not establish exclusive physical CPU allocation or lack of throttling.

The [Phase 2 comparison](LANGUAGE_INDEX_PHASE_2.md) found 13.86% lower
startup and an 8.34% batch p95 increase against warm source. Rebuild all
four configurations together to avoid attributing machine differences to
runtime changes. The compact path changes both launch and dispatch. End-to-end
speedups include both. Controls use the same Rust dependency lock, release
profile, capabilities and VM artifact ABI. One read-only artifact supplies
both artifact arms. Cache hits use the same private directory in both source
arms. The measured light binary runs in a directory without companions.
An unexpected fallback therefore fails the run.

| Receipt key | Command | Role |
|---|---|---|
| `off` | `kujo-bytecode FILE -- ARGS` | Phase 2 reference |
| `warm` | `kujo-light run-bytecode FILE -- ARGS` | Phase 3 artifact |
| `source` | `kujo run FILE ARGS` | Phase 1 warm source |
| `cached` | `kujo-light run FILE -- ARGS` | Phase 3 warm source |

Compare medians of three paired ratios. Require at least two improving
pairs and both 50% startup and peak RSS reductions against Phase 2.
Absolute ceilings are 3 ms and 4,096 KiB. Also check 20% startup savings
and no batch p95 increase against Phase 1. Baseline wall and CPU spreads
must stay within 5%. No family may regress more than 5% repeatedly.
Nearest-rank p95 uses only measured launches. Each arm runs two sessions,
768 timed batches and 600 timed startup probes per pair, plus warmups,
independent RSS repeats and the 1,280-input panel. Answer checking uses
the pinned oracle, including stdout bytes, stderr and exit status.

## Reproduction

Use the [pinned checkout instructions](LANGUAGE_INDEX_BENCHMARKS.md) to
prepare `$LAB/index`. Start in the Kujo checkout with a fresh output path.

```sh
export KUJO_DIRECT_RUNTIME=1 CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --release --locked --no-default-features --features runtime-network \
  --bin kujo --bin kujo-bytecode --bin kujo-light --bin kujo-run
bin="$PWD/target/release"
panel="$PWD/benchmarks/language-index"
cd "$LAB/index"
cpu=$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')
PYTHONPATH=. python3 -B "$panel/paired.py" "$bin/kujo" "$LAB/phase3" --cpu "$cpu" \
  --artifact-runner "$bin/kujo-bytecode" --light "$bin/kujo-light"
PYTHONPATH=. python3 -B "$panel/replay.py" "$LAB/phase3" --require-gates
```

The [workflow](../.github/workflows/index-light.yml) runs a separate
source-free deployment check and a diagnostic job. The latter builds
`kujo-data` with `KUJO_DATA_PROFILE=1`, no defaults and only `data-runner`.
It measures stripped copies and keeps symbols for profiling. Do not use
instrumented runs in the paired reducer. The scripts use Python for direct
access to the upstream Python meter, fixtures and answer checks.

## Functional verification

- macOS x86-64 with `runtime-network` passed 1,512 library tests with two
  ignored, plus 181 targeted integration and documentation checks. Formatting
  passed. The example in the launcher documentation returned 42 from both
  source invocations and the artifact.
- The [light runtime tests](../tests/light_runtime.rs) exercise missing
  companions, exact output after late fallback, unsuccessful initialization,
  first and repeated use, concurrent processes, source rollback and module
  overrides. Unit tests verify concurrent sharing, alias identity and
  capability classification. Denied I/O leaves the file absent. A late
  fallback writes both approved appends exactly once.
