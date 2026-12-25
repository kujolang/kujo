# Pre-port verification against Kujo v1.11.0

For the subsequent fixes and new measurements, see [port verification](ZERO_UNSAFE_PORT.md).

**Hold the merge.** The migration introduced seven distinct runtime test
failures relative to its starting point. Sustained calls and version startup
also took longer than v1.11.0 on Linux. Passing the source inventory check
does not establish runtime correctness.

## What was compared

The tested migration runtime is `f2ecb247` on `refactor/zero-unsafe-rust`.
The CI commits `382b3b2a` and `f384f838` differ from it only by the verification
workflow. The branch starts at `8cf4158f`, reports 1.10.0 and does not
contain the v1.11.0 tag (`82c79a67`). The two histories diverged at
`2878c14a`. These tests compare the current branch with the release.
A future port onto v1.11.0 needs its own verification.

## Linux regression and parity

The [controlled run](https://github.com/kujolang/kujo/actions/runs/51475311805)
used the release gate’s pinned companion repositories. These fixed four
missing-fixture failures from the [initial run](https://github.com/kujolang/kujo/actions/runs/51473212962).
The seven runtime failures reproduced in both runs.

| Revision | Rust scope | Passed | Failed | Ignored |
| --- | --- | ---: | ---: | ---: |
| Migration | Full default suite | 4,624 | 13 | 30 |
| Before migration | Nine affected targets | 3,011 | 5 | 18 |
| v1.11.0 | Nine affected targets | 1,798 | 0 | 9 |

All three revisions passed 150 runnable Kujo fixtures in VM mode and
another 150 in dual mode, with 11 skipped in each run. Dual mode can fall
back to the interpreter. Direct JIT execution is covered separately.
The controls cover only the affected targets, so total pass counts are
not comparable across revisions.

| Failing behavior | Distinct tests | Evidence |
| --- | ---: | --- |
| Native collection updates | 3 | Both nested pop tests and the optimizer relocation test returned `StaleHandle`. |
| Retained array ownership | 1 | The discarded operand test observed three references where two were expected. |
| Cancellation and task admission | 3 | A parallel worker and callback bridge timed out. Another test exhausted the 16-task limit. |

All seven tests passed on both controls. Two unit tests run in both
the library and CLI, accounting for nine failed executions. The remaining
four failures also occurred before migration. Three concern unclassified
TODO strings in search test inputs and one concerns an expired VM mismatch
inventory. The pre-migration run also had an outdated unsafe inventory.

[Exact test names, counts and job IDs](evidence/zero-unsafe/verification/regression.json)
are retained with the comparison. To reproduce the small collection case,
run the following with the release launcher for each revision. Both modes
should print `PASS`.

```sh
kujo-run docs/audits/evidence/zero-unsafe/pop_rebind.kujo
kujo-run --jit docs/audits/evidence/zero-unsafe/pop_rebind.kujo
```

## Linux release profiles

The [performance job](https://github.com/kujolang/kujo/actions/runs/51473212962/job/159067363189)
built both locked revisions with their own release settings. The harness
verified output, discarded two warmups per mode and rotated invocation
order. All 24 workloads finished. The branch had a lower median in 22.
The two slowdowns persisted across every measured pair.

| Workload | v1.11.0 median | Migration median | Change in median | Slower pairs |
| --- | ---: | ---: | ---: | ---: |
| 200,000 VM calls | 100.462 ms | 150.379 ms | +49.7% | 11/11 |
| CLI `--version` | 0.558 ms | 2.196 ms | +293.5% | 21/21 |

These are process-inclusive results from one hosted Linux x64 runner.
The release includes a distinct startup path and uses different linker
and optimizer settings. The measurements cannot isolate the cost of the
migration from those differences. No ARM64 performance claim follows.

[All Linux medians](evidence/zero-unsafe/verification/linux.csv) ·
[Environment and binary hashes](evidence/zero-unsafe/verification/environment.json) ·
[Runtime samples](evidence/zero-unsafe/verification/runtime.json) ·
[Static analysis samples](evidence/zero-unsafe/verification/static.json) ·
[Verified summary](evidence/zero-unsafe/verification/summary.json)

## macOS regression and parity

On Intel macOS, 218 of 223 tests passed across
[16 integration targets](evidence/zero-unsafe/verification/mac-tests.csv).
Tests were linked individually against the release library with
`rustc --test` and run serially. The same five integration failures
occurred on Linux. The two failing Linux unit tests were outside this set.
The migration passed 150 VM and 150 dual fixtures with 11 skips per mode
and no dual fallbacks. Both builds passed both image preservation tests.

The [pop example](evidence/zero-unsafe/pop_rebind.kujo) passed in VM mode
on all three builds. Only the migration failed with `--jit`, exiting
with code 1 and `Native ownership error: StaleHandle`.

## macOS performance

The matched release builds used rustc 1.96.0, x86_64, an Intel i7-9750H,
default features and system OpenSSL. Both used locked dependencies,
LTO off, 16 codegen units, no debug information and no incremental builds.
For v1.11.0, set Cargo's release package opt-level to 3 for cranelift-codegen,
regalloc2, printpdf, azul-layout and allsorts-azul to match the migration.
Build `kujo` and `kujo-run` in release mode. Compile
[codec.rs](evidence/zero-unsafe/codec.rs) using `rustc -O --edition=2021`
against each build's image library. Put the three binaries in each input
directory.

```sh
cd docs/audits/evidence/zero-unsafe
node paired.cjs "$V111" "$BRANCH" paired.json 20
node summarize.cjs paired.json > mac.csv
node paired.cjs "$PRE_MIGRATION" "$BRANCH" pre.json 20 --launcher-only
node summarize.cjs pre.json > pre.csv
```

Each workload alternated launch order, discarded two warmup pairs and
used four Rayon threads. All 16 release comparisons completed 20 pairs
with valid outputs. CLI times include startup. Kernel times cover the
timed part of each script. JIT labels indicate a request to use the JIT.
The timing harness does not measure how much code ran natively.
The paired change is the median of individual percentage changes.
CSV dispersion is the median absolute deviation in percentage points.

| Workload | v1.11.0 median | Migration median | Paired change | Slower pairs |
| --- | ---: | ---: | ---: | ---: |
| CLI version | 25.16 ms | 29.51 ms | +18.4% | 19/20 |
| 200,000 VM calls | 367.95 ms | 731.71 ms | +100.2% | 20/20 |
| VM fib(29) kernel | 1,768.90 ms | 3,673.17 ms | +107.2% | 20/20 |
| JIT fib(29) kernel | 5.92 ms | 95.65 ms | +1,497.1% | 20/20 |
| JIT callback kernel | 285.03 ms | 329.13 ms | +13.8% | 20/20 |
| JIT integer keys kernel | 29.68 ms | 33.07 ms | +11.1% | 20/20 |
| JIT checked arithmetic kernel | 977.25 ms | 1,198.58 ms | +22.4% | 20/20 |

[All macOS measurements](evidence/zero-unsafe/verification/mac.csv) ·
[Raw samples, load and hashes](evidence/zero-unsafe/verification/paired.json)

## Separating the starting revision from the migration

A second macOS run compared the retained [pre-migration launcher](ZERO_UNSAFE_BASELINE.md)
at `8cf4158f` with the same candidate launcher as above. All 12 workloads
completed 20 pairs each. The older build used vendored OpenSSL and the
candidate used system OpenSSL. Host load varied between runs. Compare
within each run, especially for short processes.

| Workload | Before migration | Migration | Paired change | Slower pairs |
| --- | ---: | ---: | ---: | ---: |
| VM fib(29) kernel | 3,608.12 ms | 3,387.61 ms | −3.93% | 2/20 |
| JIT fib(29) kernel | 97.06 ms | 85.42 ms | −12.09% | 0/20 |
| VM startup | 22.20 ms | 25.28 ms | +13.88% | 17/20 |
| JIT startup | 22.78 ms | 25.81 ms | +11.05% | 13/20 |

The older launcher already had the large recursion gap to v1.11.0.
Across all ten timed kernels the largest paired increase from the
starting revision was 0.54%. Startup remains uncertain given the spread
and different linking. This launcher comparison does not cover the full
CLI. It cannot assign the sustained CLI or version regressions to a
specific change.

[Pre-migration comparison](evidence/zero-unsafe/verification/pre.csv) ·
[Raw samples, load and hashes](evidence/zero-unsafe/verification/pre.json)

## Decision

Keep the native backend in place. Resolve the collection, ownership and
task failures before shipping. Port the fixes onto the v1.11.0 lineage
and rerun correctness and paired performance tests there before claiming
release parity. Native Windows execution and wider [profiling](ZERO_UNSAFE_PERFORMANCE.md)
remain outside this comparison.
