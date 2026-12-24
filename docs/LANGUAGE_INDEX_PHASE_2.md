# Phase 2 · explicit bytecode versus warm source

[Roadmap](LANGUAGE_INDEX_ROADMAP.md) · [Phase 1](LANGUAGE_INDEX_PHASE_0_1.md) ·
[Artifact contract](BYTECODE_ARTIFACTS.md)

## Comparison

Use the directly linked Linux VM profile that passed Phase 1. Its historical
warm medians were 2.583 ms startup, 7.484 ms batch wall, 6.585 ms CPU and
14,601 KiB peak RSS. Rebuild both paths together and remeasure warm source
on the same host as the artifact. Historical values provide context only.

- Before each trial series, compile into an empty private cache and confirm
  that a second source run skips compilation. Keep this directory across
  the timed `kujo run suite.kujo ARGS...` launches.
- Compile the same edition 12 entry eleven times to distinct new files.
  Check byte equality and deploy one read-only copy alongside its VM.
  Run `kujo-bytecode suite.kujobc -- ARGS...` with caching disabled.
  The comparison includes the runner and its simple argument path. It
  cannot attribute the entire difference to deserialization.
- The checked startup probe uses one argument case. Batch probes run 160
  cases each. Check the complete stdout and reject any stderr or nonzero
  exit. The Linux RSS measurement repeats each batch independently. Build
  RSS is the meter's child maximum from wait4, separate from batch RSS.
- Use the median of three paired artifact/control ratios. Require at least
  two improving pairs, ≥20% startup and ≥10% RSS reductions, baseline CPU
  and wall spreads ≤5%, and no repeatable family regression above 5%.
  Break-even uses the ceiling of median build wall divided by median paired
  one-input startup savings. There is no break-even for nonpositive savings.
- Suite SHA-256 stays
  `47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a`.
  Coverage and source points use the original 96 programs and 55.68 source
  score. Bytecode size does not count as source. These are engineering
  measurements only. No submission or leaderboard change is implied.

## Reproduce

Use the pinned upstream checkout and a new output directory as described
in the [runbook](LANGUAGE_INDEX_BENCHMARKS.md). From the Kujo root run
the following on Linux with an available CPU number.

```sh
export KUJO_REPO="$PWD"
export KUJO_DIRECT_RUNTIME=1 CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --locked --release --no-default-features --features runtime-network \
  --bin kujo --bin kujo-bytecode
bin="$KUJO_REPO/target/release"
panel="$KUJO_REPO/benchmarks/language-index"
sh "$panel/controls.sh" "$bin/kujo" "$bin/kujo-bytecode"
cd "$LAB/index"
cpu=$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')
PYTHONPATH=. python3 -B "$panel/paired.py" "$bin/kujo" "$LAB/phase2" \
  --cpu "$cpu" --artifact-runner "$bin/kujo-bytecode"
PYTHONPATH=. python3 -B "$panel/deployment.py" prepare "$LAB/phase2/deploy"
cp "$panel/deployment.py" "$LAB/phase2/deploy/"
```

Copy just the deploy directory to a fresh compatible host. Inside it run
`python3 -B deployment.py verify .` to check startup and the upstream
`--check` generator's held-out cases. This check has no Kujo checkout,
compiler command, source suite or cache. The
[workflow](../.github/workflows/index-bytecode.yml) performs this transfer
between hosted machines and runs debug, release and VM parity tests.

## Verification

The first [debug contract run](https://github.com/kujolang/kujo/actions/runs/51605667733/job/159505032060)
caught a post-initialization metadata lookup on a virtual module path.
The loader now uses immutable bundle state before and after initialization.
All seven [artifact tests](https://github.com/kujolang/kujo/actions/runs/51606286097/job/159507094891)
passed in debug, including deterministic output across clean directories,
no build-time effects, transitive imports after deletion, exact arguments,
capability denial, matching JSON errors, corruption and ABI rejection.
The normal debug cache bypass test also passed.

## Initial trial · rejected

The [initial run](https://github.com/kujolang/kujo/actions/runs/51605667733/job/159505031670)
on an Intel Xeon 6975P-C at `a48df722` is retained for diagnosis.
[Replaying its logs](../benchmarks/language-index/evidence/linux/artifact-initial/)
verified the outputs. Baseline wall and CPU spread reached 7.68% and
8.32%, over the 5% limit. The module defect above also disqualified this
build. Median startup fell 14.18%, below target, and RSS fell 10.97%.
Retest after the module fix and investigate launcher overhead if startup
still misses. These pairs are excluded from the decision.

| Pair | Warm → artifact startup ms | Ratio | Warm → artifact RSS KiB | Ratio |
|---|---|---|---|---|
| 1 | 1.903 → 1.638 | 0.861 | 14,149 → 12,596 | 0.890 |
| 2 | 1.960 → 1.681 | 0.858 | 14,161 → 12,615 | 0.891 |
| 3 | 1.940 → 1.665 | 0.858 | 14,167 → 12,613 | 0.890 |
