# Callback and startup performance against v1.11.0

See the [follow-up comparison](ZERO_UNSAFE_LAUNCH.md) for integer keys, checked arithmetic and startup.

This follow-up compares `dcff3cf2` on `refactor/zero-unsafe-rust` with
v1.11.0 (`82c79a67`). The branch still reports 1.10.0. The
[previous comparison](ZERO_UNSAFE_PORT.md) identified slower nested
callbacks and CLI startup.

The VM now consumes computed indices directly, borrows fixed keys and
updates small records without expanding them into hash maps. The JIT
borrows dictionary slots. Common builtins take a shorter dispatch path
after capability checks. Standalone version flags bypass runner setup,
and the script runner uses the VM's script globals.

## Regression checks

The [Linux job](https://github.com/kujolang/kujo/actions/runs/51498031039/job/159149571375)
passed 4,879 Rust tests with 30 ignored and no failures. All
[seven previous regressions](evidence/zero-unsafe/speed/regression.json)
passed. On Intel macOS, 277 tests in [32 integration targets](evidence/zero-unsafe/speed/mac-tests.csv)
and two image tests passed. The pop reproduction passed with and without
`--jit`. On both hosts, VM and dual mode each passed 150 fixtures and
skipped 11. The inventory check found the same three explicit unsafe
blocks and two unsafe function types. Windows was not benchmarked.

## Intel macOS

Both runs reused the [matched build settings](ZERO_UNSAFE_V111_VERIFICATION.md#macos-performance)
and v1.11.0 binaries from the previous comparison. Binary hashes matched
between runs. Each run covered 16 cases with 20 alternating pairs per case
after two warmups. Changes below are medians of paired elapsed-time
changes. Negative values mean faster. CLI measurements include process
startup. VM and JIT rows use in-script timers.

| Workload | First run | Repeat | Slower pairs |
| --- | ---: | ---: | ---: |
| VM nested callback | −25.79% | −26.49% | 0/40 |
| JIT nested callback | −20.68% | −20.51% | 1/40 |
| VM integer keys | −19.42% | −20.24% | 0/40 |
| JIT integer keys | +0.22% | +2.09% | 25/40 |
| CLI sustained calls | +0.68% | +0.88% | 23/40 |
| CLI version | −0.40% | +0.50% | 20/40 |
| CLI short script | +7.61% | +6.62% | 30/40 |

The one-minute load ranged from 5.45 to 9.44 in the first run and
4.33 to 6.46 in the repeat on 12 logical CPUs. The callback improvement
persisted at both loads. The short script prints 42 and still took longer
in both runs. Small changes within the reported dispersion are inconclusive.

[First run](evidence/zero-unsafe/speed/tuned.csv) ·
[Samples](evidence/zero-unsafe/speed/tuned.json) ·
[Repeat](evidence/zero-unsafe/speed/tuned-repeat.csv) ·
[Repeat samples](evidence/zero-unsafe/speed/tuned-repeat.json)

## Linux x64

The [Linux comparison](https://github.com/kujolang/kujo/actions/runs/51498031039/job/159149571889)
built each revision with its own locked release settings on one runner.
The source and binary hashes were checked and both summaries were
recomputed from artifact `17733808660`.

The branch had lower medians in 23 of 24 process-level workloads.
Sustained calls fell from 127.144 to 103.254 ms (−18.79%). The exception
was `--version`, up from 0.687 to 1.700 ms (+147.51%, slower in all 21
pairs). These percentages compare medians. The earlier 2.128 ms result
used a different runner and cannot quantify the effect of this change.

The same two binaries also ran ten matched scripts through `kujo run`.
All ten finished faster end to end in every pair. The table isolates
the timed code within each script and uses median paired changes.
JIT means `--jit` was requested. Execution can fall back to the VM.

| Timed code | VM | Slower pairs | JIT | Slower pairs |
| --- | ---: | ---: | ---: | ---: |
| Scalar recursion | −3.66% | 1/20 | +0.31% | 13/20 |
| Owned collections | −8.73% | 0/20 | −1.68% | 2/20 |
| Nested callback | −13.29% | 0/20 | −10.68% | 1/20 |
| Integer keys | −17.82% | 0/20 | +2.13% | 20/20 |
| Checked arithmetic | +2.10% | 15/20 | +3.49% | 19/20 |

[Release medians](evidence/zero-unsafe/speed/linux.csv) ·
[Environment](evidence/zero-unsafe/speed/environment.json) ·
[Runtime samples](evidence/zero-unsafe/speed/runtime.json) ·
[Static samples](evidence/zero-unsafe/speed/static.json) ·
[Release summary](evidence/zero-unsafe/speed/summary.json) ·
[Script timings](evidence/zero-unsafe/speed/kernels.csv) ·
[Paired samples](evidence/zero-unsafe/speed/kernels.json)

## Remaining gaps

Full parity remains unverified. Linux v1.11.0 defers loading its embedded
runtime via unsafe calls in `src/runtime_image.rs`. The branch keeps a
single linked executable and handles version flags at the start of
`main`. This leaves load-time costs before argument dispatch. The
measurements do not isolate how much of the gap occurs before `main`.
Profile loader time and Mac script setup separately. For the smaller
in-script gaps, prioritize the repeatable Linux integer-key result and
confirm arithmetic timings on a second runner before attributing them
to a particular implementation.
