# Phase 4 · VM execution and allocation

[Roadmap](LANGUAGE_INDEX_ROADMAP.md) · [Phase 3](LANGUAGE_INDEX_PHASE_3.md) ·
[Launcher](LIGHT_RUNTIME.md) · [Workflow](../.github/workflows/index-vm.yml)

## What changed

The Phase 3 batch launcher uses a stack of tagged values. Even the
arithmetic in a short loop normally pushes and pops these values. A
function call splits its arguments into a fresh vector and allocates a
second operand stack. A growing integer array uses reference-counted
storage for arbitrary values, with a copy when shared.

The new [register path](../src/runtime_cli/light/registers.rs) lowers
verified functions with one integer or byte-slice argument. It maps local
loads and expression operands to register numbers, preloads small integer
constant pools and sends single-use arithmetic results straight to a
local. It links jumps across operations that no longer need runtime work.
Each edge still consumes the original instruction budget. This includes
taken and untaken branches, scopes and checked increments. The mechanism
applies to general bytecode. It uses no task names, input literals or
precomputed answers.

One function may own one private vector of integers. A separately
verified helper may populate it. The next invocation clears the vector
and reuses capacity. Every append consumes the same logical array budget
even if the allocator has no work to do. Escaping aliases, captured
variables, unsupported calls and incompatible control-flow joins use
the existing stack execution. A guard failure during execution drops
speculative state and lets the companion handle the original invocation
before any buffered output is visible.

The checks follow the compiler's argument-before-callee order and
`TryAppendAssign` contract, the VM's checked arithmetic and indexed local
loads, and the collection helpers' copy-on-write semantics. The new path
does not modify the serialized format, the full VM or the interpreter.

## Experimental design

Compare three paired trials of the same read-only artifact on the same
pinned Linux CPU. All arms share the Phase 3 build options, feature set,
suite, input schedules and external oracle. Reverse the four-arm order
for the middle trial. The workflow builds the launchers separately and
copies the frozen Phase 3 execution module from commit
`4d78ed47e261950183b3bbba32f761f0fc7b8fe3`. No companion is available
beside the light binaries during timing.

| Receipt | Meaning |
|---|---|
| `phase2` | Full artifact runner, used to check the earlier Josephus regression |
| `off` | Frozen Phase 3 launcher |
| `scalar` | Register path with private vector plans disabled |
| `warm` | Register path with private vector reuse |

Compute wall, CPU and RSS from upstream session medians, geometric means
within families and the median over families. Median paired ratios can
differ from ratios of medians. Per arm and trial there are 768 measured
160-answer batches, independent RSS launches and 600 startup probes.
Throughput uses the upstream fixed sample of one task per family at
1,280 answers per launch. Warmups are checked and excluded. Require
at least 2× throughput, 30% lower wall and CPU and 30% lower allocation
in each of the three largest baseline allocation families. Reject baseline
wall or CPU spread over 5% and repeated family cost regressions over 5%.
Require a lower Josephus task median versus both earlier runners.

### Diagnostic counters

[Instrumentation](../benchmarks/language-index/instrument.py) runs only
on disposable source copies. The [counting allocator](../benchmarks/language-index/count-alloc.rs)
forwards to Rust System. It counts requested bytes from process startup
through output, charging the full replacement size on reallocation.
It excludes allocator metadata and allocations made directly by libc.
A separate instrumented binary for each revision runs the first measured
batch of session one for every task. Divide summed requests and bytes by
all verified answers in the family to rank baseline allocation. No
instrumented launch contributes a timing.

The VM counters cover original bytecodes charged, dispatches through
the stack VM's Call handler, argument slots copied into split frames and
printed lines. Calls lowered into register instructions avoid the stack
handler. Copies refer to argument slots only. Total physical bytes copied
and hardware instruction counts are unavailable. CPU observations come
from the external process meter. The rank by lost points uses edition
12's published time and memory scores. Hold source fixed and divide
the remaining time and memory points by 3 × 24. This is an upper bound
on opportunity, independent of the local measurements.

## Reproduction

Use the [pinned upstream checkout](LANGUAGE_INDEX_BENCHMARKS.md) at
`b17ba1b1cd7c8157bf80695a66cea4156b93a5c3`. The workflow contains the
exact build matrix and diagnostic steps. For another run, use a fresh
output directory. To replay, start at the Kujo repository root and
point `LAB/index` at the upstream checkout.

```sh
panel="$PWD/benchmarks/language-index"
cd "$LAB/index"
PYTHONPATH=. python3 -B "$panel/replay.py" "$panel/evidence/linux/vm-final" --require-gates
```

The replay verifies every scheduled answer digest against the pinned
upstream oracle, recomputes the recorded trial summaries, checks
instruction accounting across the diagnostic builds and enforces the
numeric gates. The upstream Python API supplies the fixtures, meter,
scorer and reducers. The runtime and diagnostic allocator use Rust.

## Verification record

Local debug runs passed all 207 selected integration tests, including
nine launcher tests. Two register unit tests verify instruction charging,
capacity reuse, reset, rebinding and exhausted fuel. The capability test
also passed. Fresh launches matched the full artifact, ordinary source VM
and interpreter on integer loops, byte bounds, empty arrays, nested
closures, aliasing, integer overflow and division by zero. The isolated
binary passed all 96 initial batches and 3,220 additional inputs.
The initial [JIT suite](https://github.com/kujolang/kujo/actions/runs/51620968510/job/159556420091)
passed 174 tests across 47 targets.

The first diagnostic build tried to increment a counter inside a mutable
method call and Rust rejected the overlapping borrows. Move the counter
before the call. The network-only fixture run passed 138/150. The twelve
remaining tests explicitly require database, archive or image APIs.
The workflow now builds a separate CLI with those features for the
VM and dual fixtures. Timed binaries retain the network-only profile.

The published opportunity ranking begins with Ordering (2.6154 points),
Histograms (2.6153), Graphs (2.6147), Combinatorics (2.6146) and Dynamic
programming (2.6132). These are theoretical ceilings. The submitted source
hash remains `47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a`
and the source score remains 55.68. No upstream result or rank changed.

The [corrected Linux test job](https://github.com/kujolang/kujo/actions/runs/51621882285/job/159559498675)
at `5ff00def` passed formatting, 1,526 library tests (two ignored),
one separate documentation check and 207 integration tests. The extended
feature build passed VM and dual 150/150 each, with 11 skips apiece and
zero interpreter fallback. The [final JIT job](https://github.com/kujolang/kujo/actions/runs/51621584842/job/159558493489)
repeated all 174 checks successfully at `01c9acba`. The only change from
this revision to the corrected fixture job was workflow configuration.
Both allocator builds used rustc 1.100.1 (20ddd0171) and Ubuntu glibc
2.39-0ubuntu8.12.

## Linux results

The [measurement run](https://github.com/kujolang/kujo/actions/runs/51621584842/job/159567894289)
at `01c9acba` used an Intel Xeon 6975P-C, CPU 3. The
[three trial logs](../benchmarks/language-index/evidence/linux/vm-final/)
verified all 1,474,560 timed batch answers plus warmups, startup and
volume samples. Baseline wall and CPU spreads were 2.05% and 2.04%.
CPU affinity does not prove exclusive physical hardware or an idle sibling.

| Median | Phase 2 | Phase 3 | Registers only | Phase 4 |
|---|---:|---:|---:|---:|
| Batch wall ms | 5.5205 | 1.8209 | 1.1799 | 1.1276 |
| Batch CPU ms | 4.9721 | 1.7456 | 1.1048 | 1.0520 |
| Batch p95 ms | 38.7748 | 22.4287 | 10.9133 | 5.5958 |
| Volume answers/s | 44,289 | 177,090 | 450,209 | 455,129 |
| Startup ms | 1.8643 | 0.8397 | 0.8353 | 0.8056 |
| Peak RSS KiB | 12,562 | 2,094 | 2,086 | 2,098 |
| Josephus wall ms | 17.0111 | 24.7597 | 4.3743 | 4.2768 |

| Phase 4 / Phase 3 | Pair 1 | Pair 2 | Pair 3 | Median effect |
|---|---:|---:|---:|---:|
| Wall | 0.6192 | 0.6211 | 0.6167 | −38.08% |
| CPU | 0.6027 | 0.6044 | 0.6008 | −39.73% |
| Throughput | 2.572 | 2.564 | 2.606 | 2.57× |
| Josephus wall | 0.1727 | 0.1710 | 0.1733 | −82.73% |
| Josephus vs Phase 2 | 0.2514 | 0.2485 | 0.2526 | −74.86% |

Batch p95 fell 75.05%, startup fell 3.03% and RSS rose 0.17%. Search
had the smallest wall and CPU gains (18.01% and 18.85%) and the largest
RSS increase (0.27%). No task wall warning fired. Josephus improved in
every pair against both older runners. The register-only control already
removes the regression. It cuts wall by 36.10% and CPU by 37.56% across
families. Adding the private vector path cuts another 3.50% wall and
3.79% CPU relative to that control, and roughly halves its batch p95.

### CPU and allocation profile

| Family | Phase 3 CPU ms | Registers ms | Phase 4 CPU ms |
|---|---:|---:|---:|
| Ordering | 7.591 | 4.952 | 2.083 |
| Dynamic programming | 6.819 | 5.260 | 2.574 |
| Strings | 5.877 | 2.294 | 2.237 |
| Combinatorics | 4.047 | 3.732 | 2.004 |

Ordering, dynamic programming and strings started as the three most
CPU-intensive families. Dynamic programming now leads, followed by
strings and ordering. The diagnostic builds charged equal original
instruction counts and printed one line per answer for all 96 tasks.

| Highest baseline allocation | Bytes/answer before → after | Reduction | Requests/answer | Stack calls/answer | Argument copies/answer | Bytecodes/answer |
|---|---:|---:|---:|---:|---:|---:|
| Graphs | 30,176 → 5,160 | 82.90% | 28.55 → 13.67 | 58.19 → 4.03 | 2 → 0 | 5,949.83 |
| Histograms | 30,168 → 5,148 | 82.94% | 28.55 → 13.67 | 30.77 → 4.03 | 2 → 0 | 4,846.41 |
| Ordering | 21,887 → 5,130 | 76.56% | 24.55 → 13.64 | 217.23 → 4.03 | 1.67 → 0 | 9,728.40 |

Requested bytes measure cumulative allocation traffic. A process can
allocate much less over its lifetime and still touch roughly the same
number of pages at peak.

### Supplemental macOS diagnostic

The [macOS x86-64 panel](../benchmarks/language-index/evidence/macos/vm-local/)
is excluded from qualification. It used dynamically linked binaries,
a shared temporary library build containing the controls and the same
meter without CPU pinning. The Mac's wall and CPU baseline spreads were
29.85% and 28.35%, both over the 5% ceiling. Observed wall and CPU changes
were −6.62% and −7.93%, with 1.52× throughput. Median startup was 13.12 ms
against 13.76 ms batch wall for Phase 4. Josephus declined from 56.06 to
23.11 ms. These observations do not establish a Mac performance guarantee.
Replay with `evidence/macos/vm-local` in place of `evidence/linux/vm-final`.
Expect a failed timing gate.

The [separate fresh host](https://github.com/kujolang/kujo/actions/runs/51621584842/job/159570970625)
passed startup and all 3,220 additional inputs across 96 tasks using
only the isolated launcher, read-only artifact and verification fixtures.
See [Kujo versus the original field](LANGUAGE_INDEX_COMPARISON.md)
for measured results against five other languages.
