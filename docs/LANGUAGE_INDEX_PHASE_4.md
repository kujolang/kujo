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
