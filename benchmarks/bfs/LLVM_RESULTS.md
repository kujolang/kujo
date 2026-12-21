# Eight native compiler experiments · December 20, 2026

## Confirmed result after two follow-ups

Seven fresh processes per implementation on the same unpinned Intel Mac,
with alternating order, 1,000 warm-ups and 250,000 timed solves each.

| Implementation | Median | Time relative to Rust |
|---|---:|---:|
| Rust 1.96.0 opt-level 3 | 552.332 ms | 1.00× |
| Experimental Kujo LLVM AOT 10 | 902.238 ms | 1.63× |
| Experimental Kujo LLVM AOT 8 | 1,325.648 ms | 2.40× |
| Default Kujo VM | 63,638.304 ms | 115.22× |

All seven AOT 10/Rust pairs were between 1.498× and 1.676×. The ratio
of medians was 1.634×. AOT 10 reduced median time by 31.94% compared with
AOT 8 in these blocks. The paired median gain was 1.522×. The default
engine is unchanged. Host variation is substantial across sessions. Compare
the contemporaneous controls. Rattle remains unavailable.

A five-second macOS sample of a separate 2.5-million-solve build showed
1,267 top-of-stack samples in the compiled batch, 429 in unique, and
substantial allocator traffic. Final assembly called unique on indexed
writes even when only the check was needed. Its entry saved six registers
before testing the owner count. See reports/bfs/llvm/shift/long.txt and
before.asm. These are diagnostic observations outside the official timings.

* **9, 287018af.** Split rare detachment from the inline owner check.
  The median fixed time fell from 1.536 to 1.442 s and the median paired
  gain was 1.244×. Dynamic fell from 2.114 to 1.876 s (1.225× paired).
* **10, c62e8997.** Use a single checked allocation for the header and
  elements, initializing only live cells. Growth first obtains unique
  ownership. All shared values and iterator snapshots retain their old
  buffers. Fixed fell from 1.488 to 1.142 s (1.305× paired). Dynamic fell
  from 1.849 to 1.663 s (1.103× paired). The contemporaneous Rust median
  was 697.337 ms fixed. Each of the two changes won every pair on both
  tracks. The combined result is the seven-block confirmation above.
  The step 10 executable was 30,336 bytes. One compile and link took
  5.888 seconds. Compilation is excluded from execution comparisons.

The final layout passed 1,001 complete graph traces per queue strategy,
alias and integer checks, ASan and UBSan on aliases and 25 graphs per track,
and three complete-route checksum workloads. A separate scaling run took
0.121, 0.599 and 1.238 s at 25k, 125k and 250k. The 88 follow-up receipts
matched their output hashes and wall-clock bounds. The two new race videos
and final confirmation were decoded for inspection. See llvm-followup.json.
The compiler cleanup change after the first sweep reproduced all 32 prior
LLVM source modules byte for byte. Release build, compiler tests, repository
formatting, targeted Clippy, Ruff and harness tests passed. The limitations
below still apply. These are experimental results, not release qualification.

## Initial eight-step review

On the Intel Mac, five fresh processes per implementation measured **1.166129 s**
for experimental standalone Kujo, **49.096318 s** for the unchanged VM
and **0.507571 s** for optimized Rust. The median of VM/AOT pairs was
42.102×. Standalone Kujo took 2.297× Rust's median time and needs about
56.5% less execution time to match it on this workload. Rattle is unavailable
on this host. These results cover this program and this machine only.

Each process runs the same fixed-queue source or the matching Rust track,
prints the full trace, warms up 1,000 times, then measures 250,000 solves.
Every measurement matched the reference traversal, reconstructed route
and route-length totals. No source rewriting for BFS, foreign search
implementation or workload-specific optimization exists in the compiler.
The LLVM modules contain the search instructions. The small C runtime
implements generic operations and has no knowledge of the graph.

### Cumulative comparisons

Medians in seconds. Each line uses its own freshly compiled control.
The paired column is the median of five control/candidate ratios.
Absolute times vary between rounds. The experimental levels are cumulative,
including inconclusive steps, so later comparisons isolate incremental effects.
They are not a sequence of production approvals.

| Step | Fixed before | Fixed after | Paired | Wins | Dynamic before | Dynamic after | Dynamic paired |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 Checked index inlining | 6.536 | 6.583 | 0.974× | 2 | 19.341 | 19.730 | 0.988× |
| 2 Packed integer storage | 6.873 | 6.667 | 1.032× | 4 | 21.472 | 20.958 | 1.001× |
| 3 Direct snapshot iteration | 6.589 | 6.455 | 0.990× | 2 | 23.002 | 29.707 | 0.961× |
| 4 Checked integer SSA | 8.761 | 8.114 | 1.080× | 4 | 27.994 | 28.516 | 1.006× |
| 5 Borrow and transfer owners | 7.659 | 2.125 | 3.569× | 5 | 24.914 | 2.419 | 9.667× |
| 6 Native leaf inlining | 1.666 | 1.571 | 1.044× | 5 | 2.076 | 2.067 | 1.042× |
| 7 Typed scalar reads | 1.673 | 1.543 | 1.092× | 5 | 2.099 | 2.032 | 1.039× |
| 8 Standalone AOT | 1.552 | 1.237 | 1.302× | 5 | 2.565 | 1.656 | 1.465× |

Level zero is already a new backend with unboxed locals, direct typed
function calls, a closed type set and LLVM optimization. The large jump
from the VM to that control cannot be assigned to Priority 1. Levels 0–7
use lli, independent of Kujo's existing Cranelift JIT. Level 8 links a
standalone executable from verified LLVM bitcode. The additional clang
optimization and code generation can change steady-state speed even though
startup is excluded. Level 7 fixed compilation took 1.752 s and level 8
took 5.063 s including linking in that round. These are single observations.
The standalone executable was 71,296 bytes and uses system libraries.

The largest gain came from removing redundant ownership transfers.
Taking a temporary owner when evaluating a reassignment made push detach
and copy the array even when the old binding was about to die. Level 5
evaluates the argument before transferring that binding. It also borrows
local receivers for reads. Those two effects were measured together.
Snapshotted and aliased arrays still detach. Allocation counts for this
backend were not directly measured. The VM's earlier counts do not apply.

### Negative and mixed results

* An earlier heavily contended step 1 run was inconclusive and retained
  under llvm/contended. The repeat above used the Cargo-built frontend.
  The repeat provides no evidence for forced inlining by itself.
* Step 2 halved the size of each vector element, from 16 to 8 bytes.
  Its timing effect was small. Steps 4, 6 and 7 improved the fixed
  workload, with weaker effects on the dynamic track.
* Step 3 lost every dynamic pair and was rejected as an isolated change.
  Four additional configurations on the final AOT backend tested whether
  that held after ownership changes. Removing direct iteration changed
  fixed time from 1.159 to 1.153 s and dynamic time from 1.450 to 1.541 s.
  Removing forced index inlining alone gave 1.143 and 1.442 s. Removing
  both gave 1.142 and 1.550 s. Retain direct iteration for further AOT
  evaluation. Do not claim an independent gain for forced inlining.
* All levels remain experimental. No default engine, language contract,
  CLI capability policy, release threshold or existing test changed.

## Safety and verification

The compiler accepts a narrow closed subset and rejects unsupported
constructs before execution. The C storage ABI assumes 64-bit pointers
and compiler-generated type-correct calls. Its manual reference management,
generated pointer accesses and failure paths require dedicated review
before production use. There is no automatic transition into this backend
from the existing CLI. Compiler rejection tests, address sanitizer and
undefined behavior sanitizer checks are useful evidence, not a proof.
The native path lacks full diagnostic, effect, resource, async and exception
parity. See README for restrictions and build commands.

Release compiler tests passed. All nine levels passed alias, nested
storage, mutation during iteration, empty vector, negative index, bounds,
overflow and underflow checks plus 12 graph cases on each track. The AOT
build matched the independent reference for 1,001 graphs per track
(seed 49531), including all dequeued vertex/parent pairs and route elements.
The first untimed parity harness included an unused batch function with no
inferable parameter types. The harness now supplies the solver alone for
those tests. Timed input was unchanged. ASan and UBSan runs matched the
alias fixture and first 25 graph cases per track. The full ecosystem,
other architectures, general release gates, memory profiling and speed
on unrelated programs have not been qualified in this sweep.

Final optimized IR retained the batch calls, route append and reversal.
Separate rolling checks consumed every route element on three graphs or
endpoint arrangements. An initial 25k process was unusually slow. Repeating
all three sizes five times in alternating order gave medians of 0.126502,
0.629991 and 1.197977 s for 25k, 125k and 250k solves. The proportional
scaling and matching full-output checks support genuine repeated execution.

## Reproduction and evidence

Kujo branch perf/general-runtime-bfs-optimization started this sweep at
8571851a. The compiler and driver were built at ebb647a4. The measured
sweep used 0de68de7 and the controls and sanitizer workflow are recorded
at 8039605e. Intel i7-9750H, Darwin x86-64, LLVM 23.1.0, rustc 1.96.0,
unpinned CPU. No new Cargo dependency. The relevant audit covers compiler
and runtime performance, safety, test coverage, CLI boundaries and artifacts.
AI orchestration, hosted services, unrelated applications and release
automation are outside this change.

See llvm-campaign.json for individual samples, binary digests and paired
ratios. reports/bfs/llvm contains the builds, raw receipts, IR, trace outputs,
videos and history charts. The final comparison uses the preserved round 8
binary. The 295 main sweep and follow-up receipts were rechecked against
output hashes and independent wall clocks. All eight race videos and the
confirmation were decoded for frame inspection. Open reports/bfs/index.html
for the local dashboard. Rebuild the final replay with
`python3 -B native_final.py /absolute/path/to/controls-DIRECTORY`
from benchmarks/bfs.

The next useful investigation is a matched profile of allocations, array
detachment and bounds guards in the standalone executable versus Rust.
Keep guard and lifetime proofs explicit. Broader language adoption needs
versioned ABI tests, diagnostics and capability parity, a guarded fallback
design and wider application qualification before considering any default.
