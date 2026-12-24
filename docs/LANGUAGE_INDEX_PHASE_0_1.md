# Phase 0 and 1 evidence · 2026-12-24

[Roadmap](LANGUAGE_INDEX_ROADMAP.md) · [Cache contract](BYTECODE_CACHE.md) ·
[Harness and controls](../benchmarks/language-index/README.md)

## Direct Linux result

**The optional directly linked VM passed the Phase 1 engineering thresholds.**
The default GNU/Linux packaging missed both speed thresholds. Caching
remains disabled by default. There is no published rank change.

[Trial 51600020521](https://github.com/kujolang/kujo/actions/runs/51600020521)
used commit 59991049, AMD EPYC 9V74 and logical CPU 3 on a hosted Linux
x86-64 runner. [Summary](../benchmarks/language-index/evidence/linux/direct.json)
and [raw trials](../benchmarks/language-index/evidence/linux/direct) include
the binary hash and all three pairs. Each arm ran the same executable and
source. The only runtime difference was the dedicated cache directory.
The trial predates the debug-only diagnostic bypass. Neither measurements
nor debug assertions were enabled during timed launches.

| Pair | Startup off → warm ms | Batch wall off → warm ms | CPU off → warm ms | RSS off → warm KiB | Fill p95 / disabled p95 ms |
|---|---|---|---|---|---|
| 1 | 5.317 → 2.644 | 10.312 → 7.599 | 9.414 → 6.695 | 16,562 → 14,601 | 5.833 / 5.478 |
| 2 | 5.212 → 2.580 | 10.114 → 7.458 | 9.239 → 6.584 | 16,537 → 14,609 | 5.609 / 5.285 |
| 3 | 5.228 → 2.583 | 10.139 → 7.484 | 9.245 → 6.585 | 16,577 → 14,582 | 5.624 / 5.308 |

| Gate | Required | Median paired result |
|---|---:|---:|
| One-input startup reduction | ≥30% | 50.50% |
| 160-input wall reduction | ≥15% | 26.26% |
| Peak RSS change | ≤0% | −11.84% |
| First-fill p95 relative to disabled | ≤110% | 106.12% |
| Disabled wall / CPU spread | ≤5% each | 1.95% / 1.90% |

All three pairs passed the speed, memory and first-fill budgets. CPU fell
28.77%, batch p95 fell 7.42% and the 1,280-input panel's median paired
throughput rose 7.08%. No family regressed. Ordering had the smallest
wall improvement at 12.88%. Replaying the archived trials verified the
scheduled answer digests for 737,280 measured batch answers across both
arms plus warmups, startup, initial fills and volume probes. The independent
RSS launches checked the same answers during collection.

Reproduce the direct build from the repository root. Use an absolute path
to the executable and the pinned checkout from the [runbook](LANGUAGE_INDEX_BENCHMARKS.md).
The direct build uses the existing linked CLI instead of copying an
embedded image at launch. The scanner and other native utility costs need
separate qualification before changing release packaging.

```sh
KUJO_DIRECT_RUNTIME=1 CARGO_PROFILE_RELEASE_LTO=false \
CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
cargo build --release --locked --no-default-features --features runtime-network --bin kujo
export KUJO_REPO="$PWD" KUJO_BIN="$PWD/target/release/kujo"
cd "$LAB/index"
PYTHONPATH=. python3 -B "$KUJO_REPO/benchmarks/language-index/paired.py" "$KUJO_BIN" "$LAB/direct" --cpu 3
PYTHONPATH=. python3 -B "$KUJO_REPO/benchmarks/language-index/replay.py" "$LAB/direct"
```

Use an available CPU. The collector creates isolated caches and changes the
setting between arms. For normal use and rollback see [the cache guide](BYTECODE_CACHE.md).

## Initial trial scope

Kujo 1.11.0. Main control aa321eda5fd49ba48d353c68827afd0d673ad3d3,
candidate source b09eb89d, edition 12 generator b17ba1b1cd7c8157bf80695a66cea4156b93a5c3.
The documentation merge did not change the control's runtime. Build both
from the respective checkouts using the same VM profile.

```sh
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_OPT_LEVEL=2 \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
cargo build --locked --release --no-default-features --features runtime-network --bin kujo
```

This profile isolates the VM and keeps the normal CLI. It excludes optional
features including JIT. The public release is a separate control. No score
or rank is inferred from these runs. Only compare cache off and on within
one candidate trial.

## macOS x86-64 development evidence

Rust 1.96.0, macOS 26.6.2, unpinned, one shuffled 160-input block of each
program, ten startup probes per mode. See [raw rows, summary and binary
hashes](../benchmarks/language-index/evidence/macos). The separate baseline
run overlapped a build and is retained only as a control check. Smoke trials
are insufficient to promote the cache.

| Fresh process | Batch wall ms | Batch CPU ms | Peak KiB | Startup ms | Startup p95 ms |
|---|---:|---:|---:|---:|---:|
| Main control, first arm | 52.920 | 43.652 | 7,880 | 38.022 | 42.076 |
| Main control, second arm | 53.007 | 43.290 | 7,914 | 37.888 | 41.062 |
| Candidate disabled | 39.857 | 31.856 | 7,790 | 29.267 | 30.503 |
| Candidate warm | 33.533 | 24.986 | 5,468 | 23.941 | 25.339 |

Warm batch wall fell 15.9%, CPU 21.6% and peak RSS 29.8%. Startup fell
18.2%, below the proposed 30% improvement. First-fill startup p95 was
34.576 ms, 113.4% of disabled versus a 110% ceiling. Each mode returned
15,360 correct batch answers. Never use these smoke results for Linux
qualification.

### Diagnostic samples

On the same candidate, the one-input probe returned 28 in each mode.
In src/runtime_cli.rs the source reader precedes lookup. A hit bypasses
parse_source and Compiler::compile, then constructs VM::new_for_script
and executes normally. The 26,989-byte source produced a 33,912-byte
entry including the header. Equal compiler chunks round-tripped with
fresh process identities. No module bytecode, import results or
resolution decisions are stored. This narrows the original dependency
key design to the inputs the entry compiler actually consumes.

Separate `/usr/bin/time -l` launches reported 2,551 vs 1,873 page reclaims,
zero major faults in both, and 72,805,175 vs 47,699,064 retired instructions
(disabled vs confirmed hit). A changed invocation path correctly missed
and produced 83,083,443 retired instructions. Separate
`/usr/bin/leaks --quiet --atExit --` probes saw 887 live malloc nodes
(83 KB) at exit and zero reported leaks in each mode. This is a snapshot,
not total allocations. `otool -L` showed Security, SystemConfiguration,
CoreFoundation, libiconv and libSystem. These samples describe separate
processes. Wall time includes loader and CLI work outside VM counters.

### Independent profile and throughput panel

Each mode passed 96 profiles (15,360 answers) plus 3,220 held-out answers.
The candidate had zero compile time on **96/96** warm launches and positive
compile time on **96/96** disabled launches. No result is cached. Each
1,280-input invocation includes launch. The upstream panel samples one
task per family. Builds overlapped these diagnostics, so retain them for
coverage only. The larger batch slowed in this sample.

| Mode | Read/lookup/parse ms | Compile ms | Setup ms | VM ms | Answers/s at 160 | Answers/s at 1,280 |
|---|---:|---:|---:|---:|---:|---:|
| Main | 4.466 | 5.963 | 0.286 | 17.029 | 2,656 | 7,546 |
| Candidate disabled | 3.646 | 4.959 | 0.223 | 13.846 | 3,198 | 9,034 |
| Candidate warm | 2.200 | 0 | 0.216 | 15.609 | 3,404 | 8,359 |

The [process tests](../tests/bytecode_cache.rs) verify read-only and unsafe
directory bypass, corrupt entry recovery, no disabled writes, bounded slots,
simultaneous publishers, fresh argv and closure state, unchanged runtime
errors and live file and dependency edits. The verifier unit test exercises
truncation, trailing bytes, invalid slots, capture indices, constant kinds,
branch destinations and inconsistent stack depths.

## Linux controls

The [1.11.0 release run](https://github.com/kujolang/kujo/actions/runs/51595109784)
used the same binary SHA-256 as upstream. Both arms were uncached.
On the AMD EPYC 7763 runner, Linux x86-64 logical CPU 3, the first arm
measured 46.257, 46.324 and 45.842 ms batch wall. Wall spread was 1.05%
and CPU spread 1.10%. The median second/first wall ratio was 1.0003.
[Replayable rows](../benchmarks/language-index/evidence/linux/release)
cover 4,608 measured batches and 737,280 checked answers, excluding warmups,
RSS repeats, startup and volume probes. A one-input sample recorded
1.390 ms read/parse and 1.988 ms compilation. The median first-arm startup
was 39.722 ms. This suggests a substantial cost outside the frontend.
One probe cannot establish the exact fraction of total time attributable
to the loader.

The three Linux workflows use separate hosted VMs. CPU affinity constrains
the benchmark processes but cannot prove an exclusive physical core, an idle
SMT sibling or an absence of host throttling. Use these trials as engineering
evidence only. Compare paired arms on the same runner.

The [pinned main build](https://github.com/kujolang/kujo/actions/runs/51596805394)
ran on an AMD EPYC 9V74, CPU 3. First-arm wall times were 27.478, 27.473
and 27.384 ms. Wall and CPU spread were 0.34% and 0.36%. The median
second/first wall ratio was 1.0005. [Main rows and results](../benchmarks/language-index/evidence/linux/main)
also replayed exactly against the oracle. Both control builds meet the
5% spread requirement. Main and the release differ in hardware and features.

## First Linux cache trial

[Run 51596333688](https://github.com/kujolang/kujo/actions/runs/51596333688)
used an Intel Xeon Platinum 8370C on CPU 3 with the regular GNU/Linux
launcher and the VM build above. [Archived rows](../benchmarks/language-index/evidence/linux/candidate)
replayed successfully. All pairs used the same candidate on both sides.

| Pair | Startup off → warm ms | Batch wall off → warm ms | CPU off → warm ms | RSS off → warm KiB | Fill p95 / disabled p95 ms |
|---|---|---|---|---|---|
| 1 | 19.235 → 16.566 | 24.374 → 21.649 | 23.489 → 20.786 | 16,476 → 14,509 | 21.055 / 19.965 |
| 2 | 19.274 → 16.609 | 24.490 → 21.811 | 23.597 → 20.933 | 16,464 → 14,502 | 20.921 / 20.083 |
| 3 | 19.435 → 16.743 | 24.553 → 21.773 | 23.661 → 20.902 | 16,448 → 14,502 | 20.664 / 20.122 |

Median paired reductions were 13.85% startup, 11.18% wall, 11.51% CPU
and 11.92% RSS. First-fill p95 cost 104.17% of disabled. Batch p95 rose
2.22%. Larger-panel throughput increased 5.74%. Both baseline spreads
were below 0.74%. All family median wall, CPU and RSS ratios improved.
The narrowest wall improvement was 6.8% in Ordering.

**Keep the cache opt-in and retry.** The ordinary launcher missed the
30% startup and 15% batch targets. Its disabled probe recorded 1.206 ms
for read/parse and 1.806 ms for compilation. The warm probe spent 0.641 ms
reading and validating and skipped compilation. In src/runtime_image.rs,
the launcher copies the runtime before src/runtime_cli.rs can consult
the cache. Test a separately labeled, directly linked profile, keeping both
arms identical within that trial. Also validate compiler output directly at
first fill instead of building a duplicate in-memory tree. The new profile
cannot establish the cost of either change in isolation across machines.

## Excluded macOS timing series

[Three additional pairs](../benchmarks/language-index/evidence/macos/rejected)
for the first implementation passed replay but exceeded the 5% spread
ceiling (6.54% wall and 6.52% CPU). Discard the series for promotion.
The separate rerun of the two-size diagnostic panel again passed 96/96
profiles and 3,220 fresh answers per mode. All warm profiles skipped
compilation. Local timing variance is a reason to use the Linux paired
results for engineering decisions.

## Reproduction details

Use the [maintenance scripts](../benchmarks/language-index/README.md).
The indexed Python harness owns the input generator, expected outputs,
C timer, RSS collector and aggregation rules. The scripts call that API
directly. The Linux summaries identify the runner CPU, binary hash, job,
and one-input diagnostic counters. Each raw archive also stores expected
answer digests without program arguments. Recompute the tables with
replay.py in the pinned checkout. Substitute `main`, `candidate` or `direct` for
`release` in the example to inspect the other builds.

## Verification and decision

[Linux verification at 3d5e3f45](https://github.com/kujolang/kujo/actions/runs/51601000540)
passed formatting, 170 selected release Rust tests, the debug regression
test and the frozen CLI controls. VM and dual each passed 150/150 runnable
fixtures with 11 policy skips. The lean timing profile initially failed
12 feature-dependent fixtures locally. The separate correctness build
enabled database, image and archive support alongside networking. A debug
run also exposed optimizer notes that hits could suppress. Debug builds
now always compile and the regression test compares exact output.

Keep both switches off by default. Use the directly linked VM as a named
experimental control for Phase 2 and continue to track the ordinary
launcher. Before release qualification, rerun under reserved hardware
with throttle telemetry and compare native utility startup across both
linkage options on the same machine. No benchmark result here establishes
an upstream score change or default-release performance guarantee.
