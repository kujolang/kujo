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
# Omit this step to reproduce the dynamic control.
sh benchmarks/language-index/build-light.sh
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
  ignored, plus 222 integration tests and a documentation check. Formatting
  passed. The example in the launcher documentation returned 42 from both
  source invocations and the artifact.
- The [light runtime tests](../tests/light_runtime.rs) exercise missing
  companions, exact output after late fallback, unsuccessful initialization,
  first and repeated use, concurrent processes, source rollback and module
  overrides. Unit tests verify concurrent sharing, alias identity and
  capability classification. Denied I/O leaves the file absent. A late
  fallback writes both approved appends exactly once.

## First panel and loader investigation

The [initial panel](https://github.com/kujolang/kujo/actions/runs/51610202837/job/159520302766)
at `d35afd02` used an AMD EPYC 9V74, logical CPU 3. Three paired
[trials](../benchmarks/language-index/evidence/linux/light-first/) gave
42.42% lower startup, 74.06% lower RSS and 15.99% lower batch p95.
Startup missed the 50% target. The baseline spreads were 0.72% wall
and 0.31% CPU. A [fresh host](https://github.com/kujolang/kujo/actions/runs/51610202837/job/159527237141)
passed startup and all 3,220 extra inputs. This first trial predates the
shared import catalog and flat JSON path. It is retained separately.

| Pair | Phase 2 → light startup ms | Ratio | Peak KiB | Ratio | Batch p95 ms |
|---|---|---|---|---|---|
| 1 | 2.222 → 1.279 | 0.576 | 12,566 → 3,259 | 0.259 | 50.944 → 42.924 |
| 2 | 2.210 → 1.275 | 0.577 | 12,559 → 3,259 | 0.260 | 51.028 → 42.755 |
| 3 | 2.245 → 1.281 | 0.570 | 12,579 → 3,260 | 0.259 | 50.961 → 42.812 |

[Linux release checks](https://github.com/kujolang/kujo/actions/runs/51610930757/job/159522710526)
at `2791809a` passed 23 selected unit tests, 183 integration tests,
CLI controls, VM 150/150 and dual 150/150. The
[diagnostic run](https://github.com/kujolang/kujo/actions/runs/51610930757/job/159522710611)
used small isolated fixtures. The [profile archive](../benchmarks/language-index/evidence/linux/light-profile/)
contains the measurements and compressed Callgrind and Massif reports.
The initial statm samples caught only seven pages during exec, so discard
that field. The replacement probe reads smaps during blocked output.

| One integer print | Binary bytes | Wall median ms | Peak KiB | Heap peak bytes | Loader / total instructions |
|---|---:|---:|---:|---:|---:|
| Full source CLI | 30,925,320 | 1.683 | 11,602 | 6,664 | 1,202,722 / 1,499,015 |
| kujo-run | 22,911,312 | 1.647 | 10,130 | 7,208 | 1,047,534 / 1,230,216 |
| kujo-data | 9,081,648 | 1.094 | 7,256 | 7,320 | 516,801 / 810,982 |
| Phase 2 artifact | 23,418,264 | 1.615 | 11,062 | 7,408 | 1,055,962 / 1,359,776 |
| Dynamic light | 1,680,776 | 0.738 | 2,664 | 3,504 | 281,833 / 416,036 |

The control launchers are trusted-only. `kujo-run` compiles source on
each launch, starts a worker and accepts no script arguments. The restricted
data build omits broad native surfaces, including HTTP serving. Neither
launcher replaces a capability-aware execution path.

The one-line artifact spent 77.66% of Callgrind instructions under
`_dl_start`. The lean binary still spent 67.74% there. The light read path
accounted for 23,803 instructions including 22,281 in artifact decode.
On the data control, script VM construction used 13,146 instructions.
For 24 imports, module loading accounted for 1,142,726 instructions
including 391,209 under environment initialization. Across that run
malloc accounted for 524,311 instructions and heap peak was 227,824
bytes. These inclusive counts overlap. Heap samples include allocator
overhead and exclude stack pages. File I/O and wall time are separate
from instruction counts. These results motivated testing a static PIE
for the compact launcher alone.

| First use | Eager artifact p95 ms | Light p95 ms | Eager source p95 ms | Source p95 ms |
|---|---:|---:|---:|---:|
| Empty | 1.653 | 0.752 | 1.567 | 1.704 |
| Integer print | 1.701 | 0.780 | 1.645 | 1.780 |
| JSON projection | 1.707 | 0.774 | 1.807 | 1.843 |
| 24 imports | 5.568 | 2.932 | 6.951 | 3.680 |

For each fixture the external meter checked 120 fresh launches per arm
after two warmups. JSON and imports stayed within the 5% first-use limit
on both paths. The empty and integer source controls were 8.71% and 8.22%
slower at p95 even though neither initializes a module. The selector only
changes registration on import. Retain these controls and repeat before
attributing that difference to code.

## Dynamic runner with shared imports

[Three pairs](https://github.com/kujolang/kujo/actions/runs/51610930757/job/159522710661)
at `2791809a` on an Intel Xeon 6975P-C, CPU 3 passed the spread and
family rules. [Replay logs](../benchmarks/language-index/evidence/linux/light-dynamic/)
verify all four arms. The [clean host](https://github.com/kujolang/kujo/actions/runs/51610930757/job/159528651225)
passed all 96 tasks.

| Pair | Phase 2 → light startup ms | Ratio | Peak KiB | Ratio | Batch p95 ms |
|---|---|---|---|---|---|
| 1 | 1.683 → 0.929 | 0.552 | 12,407 → 3,293 | 0.265 | 38.697 → 35.982 |
| 2 | 1.633 → 0.932 | 0.571 | 12,399 → 3,292 | 0.265 | 38.386 → 35.942 |
| 3 | 1.631 → 0.938 | 0.575 | 12,397 → 3,291 | 0.265 | 38.139 → 35.784 |

Wall and CPU spreads were 2.90% and 3.10%. The smallest family gains
were Ordering wall 35.93%, Modular arithmetic CPU 33.87% and Recurrences
RSS 73.20%. Startup fell 42.90% and RSS 73.45%. Against Phase 1,
startup fell 50.94%, but batch p95 remained 1.27% higher on artifacts
and 12.62% higher on the compact source path. The dynamic build misses
the original gates.

The slowest five tasks included Fibonacci and longest increasing subsequence.
Their repeated local comparisons, scalar copies, indexed reads and checked
updates put the 95th percentile near the crossover between two tasks.
Test a general dispatch change for these instruction sequences. Preserve
branch destinations, mutation permissions, overflow and budget accounting.

## Static PIE before instruction changes

[Three pairs](https://github.com/kujolang/kujo/actions/runs/51612427462/job/159527751866)
at `9ea2257a` on AMD EPYC 9V74 passed all numeric gates. Wall and CPU
spreads were 3.33% and 3.59%. The [clean host](https://github.com/kujolang/kujo/actions/runs/51612427462/job/159534987872)
passed 3,220 held-out inputs across 96 tasks. This machine differs from
the dynamic panel. Compare each launcher only to its own controls.

| [Medians](../benchmarks/language-index/evidence/linux/light-static/) | Startup ms | Wall ms | CPU ms | Peak KiB | Batch p95 ms |
|---|---:|---:|---:|---:|---:|
| Warm source | 3.180 | 8.190 | 7.273 | 14,734 | 46.273 |
| Phase 2 artifact | 2.661 | 7.540 | 6.628 | 12,403 | 51.419 |
| Light artifact | 1.126 | 2.643 | 2.546 | 2,074 | 42.766 |
| Light warm source | 1.185 | 2.712 | 2.615 | 2,104 | 43.159 |

Startup fell 57.70%, RSS 83.28% and batch p95 16.72% against Phase 2.
Batch p95 fell 7.39% against warm source. The [first-use profile](../benchmarks/language-index/evidence/linux/light-profile-pie/)
showed JSON and import p95 changes of −68.81% and −51.76% for artifacts
and +3.24% and −46.87% for ordinary source.

## First-use controls after instruction changes

At `af46c5a7`, the [original alternating order](../benchmarks/language-index/evidence/linux/light-profile-final/)
produced a 6.76% source JSON p95 increase, above the 5% ceiling.
Empty source rose 3.02% and integer print rose 5.14%. The eager source
selector only affects imports. None of these three cases imports modules.
Reversing the sequence on alternate blocks put eager source first or last
every time. It also ran eager source twice in succession at block boundaries.
Retain this failed check and repeat with unchanged runtime code and a
balanced order. Each arm occupies every position and follows each other
arm equally often within blocks. The sample size and p95 ceiling stay fixed.

| Stripped control | File bytes | Mapped pages | Resident pages | One print peak KiB |
|---|---:|---:|---:|---:|
| Full CLI | 30,950,824 | 24,909 | 3,103 | 11,586 |
| kujo-run | 22,909,200 | 39,332 | 2,445 | 8,920 |
| kujo-data | 9,081,648 | 19,557 | 1,827 | 6,600 |
| Phase 2 artifact | 23,414,328 | 23,069 | 2,487 | 10,904 |
| Static light | 2,573,400 | 714 | 347 | 1,428 |

Each page measures 4,096 bytes. The independent smaps snapshot holds a
4,096-line print loop at a full pipe. Peak RSS uses separate single-print
launches. The static launcher required 204,584 Callgrind instructions
and had no dynamic loader. Massif could not observe the static allocator.
Its empty sample does not establish zero allocation.

## Balanced first-use repeat

The [balanced profile](https://github.com/kujolang/kujo/actions/runs/51614546429/job/159534860689)
at `3ebb2156` passed on a fresh Linux runner. The stripped launcher had
the same SHA-256 digest as at `af46c5a7`. The host also changed, so the
results do not isolate the effect of order alone. Use the
[recorded samples](../benchmarks/language-index/evidence/linux/light-profile-balanced/)
to check the thresholds.

| First use | Eager artifact p95 ms | Light p95 ms | Eager source p95 ms | Source p95 ms |
|---|---:|---:|---:|---:|
| Empty | 1.0769 | 0.3616 | 1.1395 | 1.1244 |
| Integer print | 1.1256 | 0.3856 | 1.1945 | 1.1818 |
| JSON projection | 1.1398 | 0.4004 | 1.2173 | 1.2058 |
| 24 imports | 3.9007 | 1.8551 | 4.4462 | 2.0926 |

Ordinary source imports improved 52.94% at p95. JSON on the same path
changed by −0.95%. Artifact JSON improved 64.87%. Imports on the light
launcher handed off to the full companion and improved 52.44% including
handoff. All four subsystem comparisons passed the 5% limit. Keep the
shared catalog enabled. The first-use panel is separate from the timed
suite, which uses no imports.

```sh
python3 -B benchmarks/language-index/launch_report.py \
  benchmarks/language-index/evidence/linux/light-profile-balanced/launch.json --require-gates
```

## Phase 3 qualification

[Linux release contracts](https://github.com/kujolang/kujo/actions/runs/51613287664/job/159530644997)
at `af46c5a7` passed 23 targeted unit tests, 184 integration tests, all
CLI controls and 150/150 in each of VM and dual modes. The debug job
passed 16 integration tests. The [isolated machine](https://github.com/kujolang/kujo/actions/runs/51613287664/job/159539169428)
passed startup and all 3,220 held-out inputs across 96/96 tasks with no
source or companion. Artifact SHA-256 was
`5f524027ac16af791d9a95c382c26962293a3a757022e244e69e1c8f7e761568`.

[Measurement job](https://github.com/kujolang/kujo/actions/runs/51613287664/job/159530645622)
on AMD EPYC 7763 CPU 3. All 1,474,560 timed batch answers passed.
[Replay files](../benchmarks/language-index/evidence/linux/light-final/)
include three pairs with independent startup, batch and volume panels.
Use the pinned index checkout and run the following from the Kujo tree.

```sh
panel="$PWD/benchmarks/language-index"
cd "$LAB/index"
PYTHONPATH=. python3 -B "$panel/replay.py" "$panel/evidence/linux/light-final" --require-gates
```

| Median of three | Startup ms | Startup p95 ms | Wall ms | CPU ms | Peak KiB | Batch p95 ms | Volume answers/s |
|---|---:|---:|---:|---:|---:|---:|---:|
| Phase 1 warm source | 3.450 | 3.739 | 10.427 | 9.091 | 14,252 | 57.199 | 23,887 |
| Phase 2 artifact | 2.922 | 3.121 | 9.544 | 8.277 | 12,514 | 59.863 | 24,745 |
| Light artifact | 1.260 | 1.369 | 2.783 | 2.660 | 2,074 | 32.295 | 112,403 |
| Light warm source | 1.326 | 1.427 | 2.839 | 2.725 | 2,103 | 32.358 | 111,476 |

| Light artifact / Phase 2 | Pair 1 | Pair 2 | Pair 3 | Median |
|---|---:|---:|---:|---:|
| Startup | 0.4340 | 0.4313 | 0.4307 | 0.4313 |
| Peak RSS | 0.1656 | 0.1657 | 0.1657 | 0.1657 |
| Batch p95 | 0.5369 | 0.5386 | 0.5395 | 0.5386 |

Paired startup fell 56.87%, peak RSS 83.43%, wall 70.84%, CPU 67.77%
and batch p95 46.14%. Volume throughput rose 4.55×. Baseline wall and CPU
spreads were 1.46% and 1.52%. The smallest family gains were 53.37% wall
and 49.00% CPU on Modular arithmetic and 83.28% RSS on Bit operations.
All numeric gates passed. Versus Phase 1, artifact startup fell 63.47%
and batch p95 fell 43.74%. Light warm source improved 61.57% and 43.39%
respectively. The 34,043-byte artifact took 11.205 ms and 15,168 KiB
to build at median. It amortized over six launches against warm source.

The family summaries hide one repeatable task slowdown. Josephus wall
time rose 34.33%, 34.36% and 34.80% against Phase 2. Replay now reports
individual task wall regressions over 5% alongside the family gate. The
earlier static panel also showed slower Josephus and Pairs. Only Josephus
crossed that threshold here. Preserve this case for VM profiling.

## Independent Xeon repeat

[Three more pairs](https://github.com/kujolang/kujo/actions/runs/51614546429/job/159534861543)
at `3ebb2156` on Intel Xeon 6975P-C CPU 3 passed the same thresholds.
The [clean host](https://github.com/kujolang/kujo/actions/runs/51614546429/job/159540452989)
again passed startup and 3,220 inputs on 96/96 tasks. Replay
[light-repeat](../benchmarks/language-index/evidence/linux/light-repeat/)
with the qualification command above, replacing `light-final`.

| Metric | Phase 2 | Light | Paired ratios | Median change |
|---|---:|---:|---|---:|
| Startup ms | 1.610 | 0.761 | 0.467, 0.474, 0.472 | −52.76% |
| Peak KiB | 12,661 | 2,074 | 0.1638, 0.1637, 0.1638 | −83.62% |
| Batch p95 ms | 38.041 | 22.146 | 0.582, 0.582, 0.588 | −41.78% |

Wall fell from 5.114 to 1.706 ms, CPU from 4.571 to 1.635 ms.
Volume rose from 45,418 to 182,565 answers/s. Wall and CPU spreads
were 3.61% and 4.06%. The smallest family gains were Modular arithmetic
wall 47.79% and CPU 44.75%, and Recurrences RSS 83.46%. Against Phase 1
warm source the artifact improved startup 59.35% and batch p95 37.18%.
Josephus remained the only individual task above the wall warning limit
with ratios of 1.413, 1.427 and 1.446.
