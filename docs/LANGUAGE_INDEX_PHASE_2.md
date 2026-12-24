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

## Standard runner · 3d9cb1cc

The [paired rerun](https://github.com/kujolang/kujo/actions/runs/51606286097/job/159507095326)
on Linux x86-64, Xeon 6975P-C, CPU 3 passed the spread and RSS gates.
Startup improved in every pair but missed the 20% threshold.
[Receipt and raw logs](../benchmarks/language-index/evidence/linux/artifact/)
include both executable digests, build samples, frontend counters and
answers as digests. The labels `off` and `warm` denote warm source and
artifact respectively, as recorded in the manifest. All tables show warm
source first. Timings are milliseconds, peak memory is KiB.

| Pair | Startup | Ratio | Batch wall | CPU | RSS | Ratio |
|---|---|---|---|---|---|---|
| 1 | 1.844 → 1.589 | 0.861 | 5.377 → 5.076 | 4.840 → 4.546 | 14,799 → 12,599 | 0.851 |
| 2 | 1.885 → 1.621 | 0.860 | 5.445 → 5.116 | 4.908 → 4.584 | 14,820 → 12,622 | 0.852 |
| 3 | 1.838 → 1.587 | 0.863 | 5.498 → 5.159 | 4.965 → 4.622 | 14,819 → 12,615 | 0.851 |

- Median paired startup decreased **13.86%** and RSS **14.87%**.
  Batch wall decreased 6.04%, CPU 6.60% and startup p95 13.35%.
  Large-batch throughput increased 2.40%. Baseline wall and CPU spread
  were 2.26% and 2.57%. The smallest family gains were Strings (0.67%
  wall, 0.77% CPU) and Filtering (14.47% RSS).
- Batch p95 rose **8.34%**. Across the 24 measured rows per task,
  Fibonacci and common had slower wall times despite the favorable
  family medians. Retest with clustered startup code and packed relative
  relocations. Retain the original thresholds.
- The 34,043-byte deployment cost 4.886 ms and 14,848 KiB median build
  peak across 11 identical outputs. Break-even was **20 launches**.
  The warm source profile recorded 412,583 ns for source and lookup,
  zero compilation. Both artifact frontend counters were zero.
- Replay verified all 737,280 timed batch answers across both arms,
  plus startup, warmups and volume. The collector checked the independent
  RSS repeats, relocated suite, and rollback through an empty cache.
  A [separate machine](https://github.com/kujolang/kujo/actions/runs/51606286097/job/159511518849)
  verified the same digest, startup and **3,220 held-out answers across
  96/96 programs** without the source tree.
- [Release contracts](https://github.com/kujolang/kujo/actions/runs/51606286097/job/159507095434)
  passed one wire unit test, 176 integration tests, empty/hello/import/JSON
  and denied-effect controls. Both VM and dual ran 150/150 with 11 skipped
  and zero fallback. Hosted runs pin one logical CPU. Physical reservation
  and throttle telemetry remain unverified.

Replay any archived trial from the pinned index checkout, substituting its
directory name for `artifact` as needed.

```sh
PYTHONPATH=. python3 -B "$panel/replay.py" "$panel/evidence/linux/artifact"
```

## Packed Linux layout · a561a85c

The [layout experiment](https://github.com/kujolang/kujo/actions/runs/51607296178/job/159510508319)
used the same build commands with `KUJO_BYTECODE_LAYOUT=1`. The linker
clustered startup code and packed relative relocations only for the runner.
The workflow checked the ELF RELR tag. The artifact SHA-256 matched the
standard run. The controls were remeasured on this host, also a Xeon
6975P-C pinned to logical CPU 3. [Replay data](../benchmarks/language-index/evidence/linux/artifact-layout/).

| Pair | Startup | Ratio | Batch wall | CPU | RSS | Ratio |
|---|---|---|---|---|---|---|
| 1 | 1.857 → 1.671 | 0.900 | 5.413 → 5.145 | 4.882 → 4.604 | 14,625 → 11,151 | 0.762 |
| 2 | 1.845 → 1.660 | 0.899 | 5.330 → 5.110 | 4.800 → 4.567 | 14,623 → 11,136 | 0.762 |
| 3 | 1.862 → 1.675 | 0.900 | 5.364 → 5.122 | 4.827 → 4.581 | 14,642 → 11,144 | 0.761 |

Startup decreased **10.05%**, RSS **23.84%**, batch wall 4.50% and CPU
5.09%. Startup p95 fell 10.02%, batch p95 rose 4.90% and throughput
increased 2.20%. Baseline wall and CPU spreads were 1.55% and 1.71%.
Smallest family gains were Ordering wall 0.33%, Graphs CPU 0.30% and
Checksums RSS 23.41%. Median build wall was 5.039 ms and peak was
14,896 KiB for 34,043 bytes. Break-even was 28 launches. All three
pairs replayed successfully. [Release contracts](https://github.com/kujolang/kujo/actions/runs/51607296178/job/159510508889)
passed again. The [clean-host check](https://github.com/kujolang/kujo/actions/runs/51607296178/job/159514937790)
verified startup and all 3,220 held-out answers on the packed runner.

**Decision** Keep the standard runner as the reference for further work.
Both layouts met memory targets and missed startup. Neither qualifies for
promotion. Isolate loader, decode, validation, VM setup and teardown costs
before changing the runner again. Investigate the batch p95 increase on
the slowest tasks. Recheck the original threshold on the same pinned panel.

Use the workflow's standard or packed choice to repeat either trial.
Append `--require-gates` to the replay command to make the numerical
checks fail the process on missed thresholds. Both corrected builds exit
1 for startup. The first trial also fails the spread checks.

## Local cross-check

On macOS x86-64, the runtime-network debug build passed the seven artifact
tests, cache bypass test, docs snippet parser and both README contracts.
The documented hello example compiled and printed the same greeting with
both artifact launchers under `--untrusted`. Formatting and diff checks
passed. These checks do not mix macOS timings into the Linux comparisons.
