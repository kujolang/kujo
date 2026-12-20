# Intel Mac BFS campaign · 19–20 December 2026

## Default VM follow-up · 20 December

The same ordinary `kujo run` solver took **15.996 s** in a separate
confirmation against **47.919 s** for the preserved round 004 binary.
All five alternating pairs improved (2.81–3.06×, median 2.993×).
Rust measured 511.807 ms, leaving a 31.25× time ratio. The local
1–2× goal remains open. The experimental backend contributed no code
execution or timing to these results. Rattle was unavailable.

| Round | Fixed before → after | Dynamic before → after | Paired fixed / dynamic | Fixed Rust |
|---|---:|---:|---:|---:|
| 005 | 51.942 → 20.370 s | 65.717 → 55.767 s | 2.550× / 1.177× | 496.167 ms |
| 006 | 18.386 → 14.781 s | 51.880 → 19.065 s | 1.259× / 2.772× | 458.281 ms |

Each row used five fresh controls per queue on the same unpinned Mac.
The second row remeasured the first candidate. The confirmation compares
004 directly to 006. Use within-run ratios given the variation in load.
Individual nanoseconds and digests are in [campaign.json](campaign.json).

The first change caches a decoded operation at each bytecode offset for
small chunks containing array or iteration instructions. Taken back edges
can run up to 1,024 operations directly on frame slots. Each guard miss
resumes at the original instruction, preserving prior writes, catch paths
and source diagnostics. Debug tracing, cancellation tokens and opt-in JIT
execution retain ordinary dispatch. Writes still check mutability, types
and bounds and use Arc copy-on-write. Editing a chunk invalidates its plan.
The cache holds indices and constants, never application values.

The dynamic queue and reconstruction loops still left the plan at builtin
calls. Round 006 adds guarded local integer push rebinding and length tests,
plus constant loop bounds and constant-index writes. Names are resolved
again at every use. Side-effecting argument evaluation stays on the old path.
No source, fixture, benchmark threshold or engine selection changed.

Round 005 is superseded. Short controls flagged slower array operations.
In 006, nine alternating pairs against 004 with eleven calls per array
probe gave 7.25–7.81× on owned writes across sizes 8 through 100,000.
The lowest median ratio on shared, read and argument probes was 0.974×.
The shorter slowdowns did not repeat above 3%. These are local checks.
The ecosystem and full release qualification remain untested.

Both builds matched 1,001 complete traces and paths per track in VM,
interpreter and JIT modes, and passed 150 runnable fixtures each in VM and
dual modes. The final release library passed 1,582 tests with nine ignored.
All 146 targeted integration tests passed across import capability policy,
tasks, loop returns and VM/interpreter parity. Formatting and targeted
release Clippy passed. Rolling route checks on varied inputs passed. Fixed scaling at 25k, 125k
and 250k measured 1.738, 8.254 and 18.520 s. The final binary grew 8,208
bytes over 004. A separate 101-solve process reported 5,660,672 bytes peak
RSS and 866,740 ns bytecode compilation. Final allocation counts are unknown.

The stripped binary's six-second macOS sample recorded 476 of 4,256 worker
samples in platform memmove and 256 in pthread mutex lock/unlock. The
joining main thread was idle. Stripped addresses prevent attributing all
copies to a particular operation. The VM still dispatches tagged operations,
rechecks global bindings and clones large Value arrays on first shared
mutation. A next experiment should instrument those costs separately and
test compact integer storage with materialization on escape. Eliminating
the sampled copies alone could not close a 31× gap.

Reproduce with the README paired command using builds of 5ce05af7,
bc2a44db and 390dc923 in order. The primary binary is the release
`kujo` executable with no engine flags. Raw receipts, regression logs,
profiles and video are under `reports/bfs/{default-vm,round-005-local-loops,round-006-array-builtins}`.

## Earlier VM campaign through round 004

The unmodified fixed-queue solver took **47.429 s** for 250,000 solves
on the optimized default VM. Main took **89.007 s** in the same run.
The median of the five paired speedups was **1.820×** (1.764–1.909×).
Rust took **522.108 ms**, a remaining time ratio of **90.84×**.
This host could not run the Linux Rattle build. No historical Linux
measurements enter these results.

## How to interpret the measurements

Intel i7-9750H, 16 GiB, Darwin 25.6.0 x86-64, unpinned, system allocator,
Rust 1.96.0, Cargo release builds and rustc opt-level 3. Contention varied
substantially. Each cell below is a median of fresh processes, with 1,000
warm-ups and 250,000 timed solves each. Baseline had three samples per
cell. Later rounds had five alternating pairs plus five Rust samples.
The reference uses an independent deque. All admitted processes matched
97 dequeue/parent pairs, the 31-vertex route and both route-length totals.

| Round | Fixed VM s | VM MAD s | Control s | Median paired gain | Decision |
|---|---:|---:|---:|---:|---|
| 000 | 99.333 | 24.112 | — | — | Main at 69445c16 |
| 001 | 70.819 | 8.603 | 111.907 | 1.454× | Rejected, counter regression |
| 002 | 78.029 | 4.064 | 126.827 | 1.699× | Accepted vs main |
| 003 | 50.107 | 0.508 | 61.187 | 1.232× | Accepted vs 002 |
| 004 | 47.429 | 1.302 | 89.007 | 1.820× | Repeat of 003 vs main |

Round 004 and 003 used the identical Kujo executable. The 2.094× ratio
against round 000 includes changes in host conditions. Prefer the paired
result. The first two local halving targets were 49.666 and 24.833 s.
Only the first was reached in the default VM audit. The corrected dynamic
queue measured 64.939 s vs 94.646 s on main, a median paired gain of
1.489×. Comparing queue strategies within the audit, the fixed queue
used 27% less VM time. Both strategies still reconstruct and reverse
each path. See README for the older dynamic source discrepancy.

| Fixed queue, seconds | VM | Interpreter | Opt-in JIT |
|---|---:|---:|---:|
| Official v1.10.0, 5d1eeca4 | 247.175 | 208.967 | 105.524 |
| Main before changes, round 000 | 99.333 | 234.178 | 102.866 |
| Optimized, round 004 | 47.429 | 212.369 | 103.169 |

The reduced-surface data runner took 60.936 s. The interpreter beat the
released VM. Main already reversed that ordering before this work.
Earlier VM work included integer updates, indexed locals and length
dispatch. These comparisons do not isolate any single upstream change.

## Evidence behind the VM changes

* The lexer and parser produce the AST, which lowers into bytecode once
  before the batch. The default VM still executes tagged operations in
  the nested loops. The bytecode includes a global iterable conversion,
  call, ForNext, local store and pop for iteration, in-place indexing
  and append assignment. No source, AST, bytecode format, compiler,
  allocator, JIT or default engine change contributed to the paired VM gain.
* A macOS sample of the round 002 diagnostic process showed dispatch
  (1,205 samples), memmove (401), opcode cloning (224), value cloning
  (190) and value destruction (104). These stack counts can overlap.
  See reports/bfs/sample2.txt. They motivated borrowing simple operands.
* b02b56d9 combined integer local loads with checked local indexing.
  Counter controls lost all nine pairs (about 9% slower). 9bfd5871
  withdrew the patch. f1bfd21b checks existing counter updates first and
  handles an integer comparison only when its chosen edge discards the
  result. Indexed writes require a mutable array, valid index and discarded
  result. Negative indices, other values and errors follow existing paths.
* 4f2d7969 borrows simple instructions before the general opcode clone.
  Discarded local stores can move the result after validation. Combined
  execution is disabled when task cancellation is active. The follow-up
  7f8a7f1d fixed the test predicate. Paired controls improved on counters,
  arithmetic, iteration and branches. No sustained array argument regression
  appeared in the longer repeat. These tests cannot rule out all regressions.

## Storage and remaining costs

The two blank assignments share Arc-backed storage. An indexed write uses
Arc::make_mut. It copies the backing vector when still shared, preserving
the other bindings. Reading an element clones the selected value. A nested
array clone shares its own backing storage. Across 8 to 100,000 elements,
2,000 unique writes took 0.809 and 0.759 ms respectively in the final VM
probe. Retaining a new alias on every write raised cost from 1.29 µs to
6.97 ms per write. A single retained alias at 100,000 elements cost
16.04 ms for all 2,000 writes. See profiles/1797746666754140000/vm.txt.
These are diagnostic endpoints, not direct detachment counts.

The round 002 counting allocator difference between 101 and one solve
was 47 allocation or reallocation requests and 40,556 requested bytes per
fixed solve. The older dynamic queue used 150 and 61,888 respectively.
Requested bytes are cumulative. There is no paired allocator saving claim.
Diagnostic peak RSS was 6,078,464 bytes on main and 5,685,248 on the
final VM. Bytecode compile samples were 1.213 and 1.026 ms respectively.
Single observations cannot establish a memory or compile-time improvement.
The release binaries were 46,901,396 and 46,897,316 bytes.

The script encounters MakeClosure(0) and stays on the VM. Two functions
compiled separately, with 100 additional native entries for 100 additional
solves. Helper calls and fallback remain possible. These counters do not
measure native time or prove complete loop lowering. Next investigate
iteration conversion and helper costs using per-function instrumentation
before adding any backend. Flat storage needs separate JIT evaluation.

## Qualification and limits

VM scaling at 25k, 125k and 250k was 4.907, 25.362 and 47.139 s. Rust
measured 48.712, 239.568 and 503.797 ms. Optimized assembly retains solver
calls. Separate rolling checks consume the complete route on varying inputs.
The standard harness checks elapsed time against the process wall clock.

Release library tests passed (1,576 passed, nine ignored). Nineteen integration
suites passed (367 tests). VM, interpreter and dual each passed 150 runnable
language fixtures with 11 skips and zero dual fallback. Formatting and
targeted Clippy passed. The revised queues matched 1,001 graph cases per
track, including the data runner. The full ecosystem, release gates,
all microbenchmark categories and all build configurations remain outside
this evidence. No claim of complete release qualification is made.

The local reports/bfs tree holds the journal, profiles, raw receipts,
benchmark.json, paired.json, decoded frames, MP4 files and index.html.
See the README for commands. The summary beside this file preserves
individual timing samples and binary digests without machine-local paths.

## Separate source experiment

Three additional rotating batches per source on the opt-in JIT yielded
116.501 s for nested adjacency, 39.197 s for contiguous edges with offsets
and 39.881 s for padded rows. All nine processes matched the full trace,
route and checksums. The 2.97× ratio for offsets is relative to the nested
JIT control in this experiment. The graph representation and iteration
both changed. This is not a default-runtime gain. The short VM study
favored the original nested lists over either flat layout. The small
difference between the two flat JIT medians does not establish a winner.
