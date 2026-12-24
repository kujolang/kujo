# VM and JIT port verification

See the [follow-up measurements](ZERO_UNSAFE_SPEED.md) for the callback and startup changes after this port.

The tested branch at `ece8ba34` includes selected optimizations from
v1.11.0 (`82c79a67`). It still reports 1.10.0. The port includes bytecode
and optimizer changes, VM call and collection fast paths, guarded native
loops, scalar recursion, and opt-in automatic tiering. Use `kujo run --vm`
for explicit bytecode execution or `kujo run --auto-jit` to promote hot
code. The VM remains the default.

The port retains the branch's borrowed contexts and three explicit unsafe
blocks. The v1.11.0 platform launchers, vendored dependencies, media
bridges and AST record projection are outside this port. Unsupported
projections use ordinary execution. The [earlier comparison](ZERO_UNSAFE_V111_VERIFICATION.md)
documents the failures that prompted this work.

## Correctness

The [Linux regression job](https://github.com/kujolang/kujo/actions/runs/51486359006/job/159111079714)
passed 4,871 Rust tests with 30 ignored and zero failures.
All [seven previously failing runtime tests](evidence/zero-unsafe/port/regression.json)
passed, including both executions of the library tests in the CLI.

| Distinct failures | Repair |
| ---: | --- |
| 3 | Release path indices before branching on pop. Retain call operands through fallback and release them once on success. |
| 1 | Keep detached global maps separate from local storage when a VM is present for callbacks. |
| 3 | Poll the VM's cancellation token on native backedges even if no detached token exists. |

The first port run exposed two additional issues. The final run includes
the records fixture and serializes borrowed scalar results before reusing
the row buffer. The search fixture now uses the release's four-byte
`FIND` marker so the TODO inventory no longer treats sample input as work.

On Intel macOS, [32 integration targets](evidence/zero-unsafe/port/mac-tests.csv)
passed all 275 tests. The two image preservation tests also passed.
The [pop reproduction](evidence/zero-unsafe/pop_rebind.kujo) printed
`PASS` with and without `--jit`. On both hosts, VM and dual mode each
passed 150 fixtures and skipped 11. Native Windows execution remains
unverified.

## macOS release measurements

**Performance parity remains open.** Both runs used the same v1.11.0
binaries as the [first matched comparison](ZERO_UNSAFE_V111_VERIFICATION.md#macos-performance)
and a new build of the port under those settings. All 16 workloads
completed twice with 20 alternating pairs per run and two warmup pairs
discarded. Binary hashes matched between runs. Each percentage is the
median within-pair change in elapsed time. Negative means faster.
CLI timings include process startup. Other rows use in-script times.
JIT identifies the requested mode. The benchmark does not count native
instructions or distinguish fallback.

| Workload | First run | Repeat | Pairs slower out of 40 |
| --- | ---: | ---: | ---: |
| CLI version | +13.03% | +13.57% | 35 |
| CLI startup | +5.41% | +6.27% | 31 |
| 200,000 VM calls | −2.61% | −3.39% | 1 |
| VM fib(29) | −0.56% | −1.00% | 17 |
| JIT fib(29) | +0.69% | +0.22% | 24 |
| VM nested collection callback | +14.54% | +12.25% | 38 |
| JIT nested collection callback | +11.55% | +12.04% | 40 |
| VM integer keys | +4.05% | +3.94% | 35 |
| JIT integer keys | −0.36% | +0.15% | 19 |

The first run measured JIT recursion at 5.84 ms against 5.81 ms for
v1.11.0. Before the port it took 95.65 ms against 5.92 ms. The sustained
call slowdown also disappeared on this host. The callback fixture calls
a function, updates a nested array and reads its length. These results
do not isolate the cost of any one operation or the safety changes.
The host was shared, so small changes should be interpreted with the
load and dispersion recorded in the samples.

[First run](evidence/zero-unsafe/port/port.csv) ·
[First samples](evidence/zero-unsafe/port/port.json) ·
[Repeat](evidence/zero-unsafe/port/repeat.csv) ·
[Repeat samples](evidence/zero-unsafe/port/repeat.json)

The Mac had 12 logical CPUs. One-minute load samples ranged from 4.12
to 6.34 in the first run and 3.10 to 4.49 in the repeat. Alternating
the two builds reduces the influence of changes in load. It cannot remove
thermal or scheduling effects. The slower callback results persisted at
the lower load. A quiet-host comparison would help quantify that effect.

## Linux release measurements

The [final Linux job](https://github.com/kujolang/kujo/actions/runs/51486359006/job/159111079418)
built locked release binaries on the same hosted Linux x64 runner.
Both binaries completed the full corpus. The branch took less time in
23 of 24 workloads by median. CLI version startup was slower in every
pair. This test runs independently of the Mac. Each build used its own
release settings and startup path, so these process-inclusive results
cannot isolate VM speed from launch costs.

| Workload | v1.11.0 median | Port median | Change in median | Slower pairs |
| --- | ---: | ---: | ---: | ---: |
| Sustained calls | 100.765 ms | 85.695 ms | −14.96% | 0/11 |
| Sustained captures and generators | 115.804 ms | 98.400 ms | −15.03% | 0/11 |
| Sparse dictionary | 220.542 ms | 206.481 ms | −6.38% | 0/11 |
| CLI version | 0.556 ms | 2.128 ms | +282.71% | 21/21 |

[All 24 medians](evidence/zero-unsafe/port/linux.csv) ·
[Build and host details](evidence/zero-unsafe/port/environment.json) ·
[Runtime samples](evidence/zero-unsafe/port/runtime.json) ·
[Static analysis samples](evidence/zero-unsafe/port/static.json) ·
[Recomputed summary](evidence/zero-unsafe/port/summary.json)

The Linux suite does not exercise the same nested collection callback
as the Mac benchmark. Check that workload on a quiet host and profile
CLI version handling separately before claiming speed parity. The
native backend remains in place.
