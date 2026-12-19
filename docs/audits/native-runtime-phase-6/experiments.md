# Phase VI experiment ledger

## Scope and controls

The production matrix is the release-profile evidence. Local experiments
used an Intel i7-9750H Mac, Rust 1.96, Apple Clang 17, Jansson 2.15.1 and
Cranelift 0.113.1. With about 1 GiB free after checkout, full Cargo builds
ran on hosted workers. For the local engineering comparison I compiled
both CLI crates directly with rustc, the same cached development-profile
dependencies, default features plus native-default, optimization level 3,
16 codegen units and symbol stripping. Build identities are in
[heap.json](engineering/heap.json). Debug dependency costs can affect
compiler time and stack size. Keep these trials separate from production.

## P1 · Launch and VM lifetime · 9557d51f and f3ed16e9

The original production Intel result was 13.249 to 14.870 ms for launch
and 14.281 to 15.790 ms for check. A [local IV/V recheck](engineering/iv-v-launch.json)
with the prior engineering binaries reversed the ordering. The V version
command improved too, so these samples cannot isolate a runtime change.

The check path used to construct a multithreaded Tokio runtime before
Clap parsed the command. It now parses on the CLI thread and runs
synchronous checks without the pool. Help and version exit during parsing.
Run starts outside the executor so the existing large stack can also host
the VM. The panic boundary still maps a panic to internal failure. The
interpreter stays isolated. The frontend drops the compiler, syntax tree
and input text before VM setup and moves the chunk into execution.
The original chunk clone only cloned an Arc. The larger savings come
from releasing the frontend and removing a thread.

After two fib(25) calls, the Phase V probe was held at a final input()
handshake. macOS heap -s and vmmap -summary inspected each live child
before EOF. These are single snapshots. Live allocation counts do not
include previously freed allocations or directly mapped executable pages.

| Mode | Live nodes V → VI | Live bytes V → VI | Stack resident KiB V → VI | Physical footprint KiB V → VI |
|---|---:|---:|---:|---:|
| VM | 2,081 → 1,360 | 366,192 → 265,312 | 144 → 104 | 4,036 → 4,104 |
| Automatic | 2,111 → 1,390 | 375,696 → 274,816 | 736 → 700 | 4,764 → 4,928 |

Virtual stack reservation fell from 136 to 72 MiB. Automatic live heap
fell 26.9%. The automatic-minus-VM live heap delta stayed 9,504 bytes.
Physical footprint rose in these samples. The stack pages touched by
compilation and resident compiler code remain material. In a separate
optimized Phase V probe, vmmap showed about 1.3 MiB more resident text,
40 KiB more stack and 220 KiB more physical footprint. File-backed text,
heap, footprint and process peak measure different things. These samples
cannot assign every peak byte to a compiler phase.

## P1 · Residency and growth · 3a68524d

The [large diagnostic](engineering/large.json) ran the same VI executable
in both slots, with 1,000 declared sites per child. Both automatic traces
stopped at 128 attempts, 3,200 charged bytecodes, 64 closed entries and
256 loop sites. Both retained exactly their 1,000-site RSS reading after
1,000 more calls. The two readings were 36,679,680 and 34,455,552 bytes.
The difference between children illustrates process variability.
This does not prove leak freedom. Keep the bounded admission policy.
Cranelift rounds executable allocations to pages. Shrinking a worker
within a page cannot reclaim a full page. The VM owns code until teardown,
so evicting entries without proving pointer lifetimes would be unsafe.

An [isolated backend comparison](engineering/levels.json) used the same
strided emitter as the [array study](arrays.md), 11 fresh processes per
setting, 45 measured traversals of 500,000 elements after one warmup
per process, and identical checksums. Each child used one opt level.
Times are engineering diagnostics, including development dependencies.

| Cranelift | Compile µs median | Worker bytes | Median traversal ms | Median peak bytes |
|---|---:|---:|---:|---:|
| speed | 10,873 | 456 | 2.903 | 4,784,128 |
| none | 8,001 | 488 | 3.443 | 4,091,904 |
| speed_and_size | 10,862 | 456 | 2.988 | 4,788,224 |

Disabling optimization saved 692,224 peak bytes in this isolated process
but cost 18.6% more execution time. Speed-and-size emitted identical bytes
to speed. Retain speed. This evidence does not justify a backend replacement,
an executable cache, or a general reduction in native compilation limits.

## P1 · Calls and loops · 4d099a52, 30c1dba6 and c70e6b92

The native guard and closed-entry provenance now share one map entry.
Replacement clears both atomically under the existing mutable compiler
borrow. The actual callee identity, shadowing, depth and cancellation
checks still run. Short calls in the production probe include a timed VM
boundary and a 512-iteration loop with a previously inlined leaf.
Do not describe those times as a single native ABI call.

Adjacent recursive terminal keys now use one unsigned offset comparison.
Wrapping is confined to compiler-internal selection. Only matched offsets
can select results. Reversed literal order, equal results, holes, negative
inputs and logical depth exhaustion retain their original semantics.
The generic pair remains for nonadjacent keys. No memoization or new
recursion policy was introduced. See [array proofs and rejected variants](arrays.md)
for the strided worker. Fixed and packed paths retain their existing limits.

## P1 · Record processing · 5cebea39, ec3604b2 and ed5ddaec

A root JSON object cannot share its allocation with a proper descendant
or a later object in the same document. Skip the 256-slot weak record
table for that root. Nested records still participate. Splitting with no
separator now returns one shared string in an exact-sized array. Empty
patterns and matching delimiters retain standard UTF-8 split behavior.

Phase V debug traces showed repeated small decoder and splitter loops
compiling to generic calls after the first pass. In a same-binary control
the two slots took about 65–66 ms on the first JSON pass and 98–102 ms
warm. A split miss rose from 32–33 ms to 75–77 ms. Automatic mode now
recognizes short single-backedge code with a local operand immediately
before a named split or parse_json call. The bound is 64 instructions
per backedge. This is a profitability hint only. A user-defined function
of the same name can miss promotion but still executes with normal binding
semantics. Multiple loops, explicit JIT and unrelated code retain existing
selection. Revisit this heuristic if a direct owned-result ABI becomes
available.

## P0 · Correctness and offline configurations

276a17fc, 971e3bc6 and 7ccfbdd1 preserve enabled HTTP contract tests and
verify disabled dispatch, route handling and offline docgen behavior.
The first featureless run compiled but failed three tests that expected
HTTP. The corrected suite also runs with network enabled. 913ea867 injects
a one-shot compiler-construction error only in tests. A cold execution
leaves it pending, the hot backedge consumes it, the loop finishes once
and subsequent compilation stays disabled. This simulates a returned
initialization failure. It does not simulate all OS executable-page denials.

The changes introduce no production unsafe blocks or external dependencies.
No live provider was needed. No syntax, packaging, persistence, AI routing,
credentials, external service or generated API schema changes were in scope.

## Intel launch and application controls

The [original local pair](engineering/local-launched.json) gave 35.85
versus 41.24 ms for unflagged startup and 37.43 versus 42.71 ms for check.
[Byte-identical copies](engineering/copies.json) gave 40.18 versus 42.16
and 45.56 versus 41.42 ms. [Reversing the slots](engineering/reversed.json)
gave 43.73 versus 37.87 and 44.11 versus 41.40 ms in V → VI order.
Each figure uses the midpoint of 40 launches. Even version and explicit
VM ordering changed. The local binary text sizes were 70,389,760 and
70,402,048 bytes. Loader statistics were unavailable. The pool and
thread removals are structural savings. These runs do not establish
a unique cause of the original hosted slowdown.

[Application samples](engineering/held-out.json) use 11 rotated processes,
one warmup and three measured passes per process on each corpus. Numbers
are automatic wall time inside the workload divided by Clang time.
Jansson supplies the C JSON parser. The C reference and Kujo representation
differ. These figures are specific to the fixtures and engineering builds.
Some rounds overlapped local validation. No hardware timing gate uses them.

| Workload | Compact VI/C | Wide VI/C | Sparse VI/C | V/VI speedup range |
|---|---:|---:|---:|---:|
| Nested calls | 1.33 | 1.12 | 1.12 | 0.96–1.01 |
| Bucket array | 2.96 | 0.38 | 0.55 | 0.81–1.09 |
| Keyed counts | 0.96 | 0.82 | 0.32 | 0.97–1.09 |
| UTF-8 scan | 1.47 | 0.92 | 0.84 | 0.88–1.07 |
| Log processing | 1.18 | 1.00 | 0.94 | 1.11–1.15 |
| JSON decode | 0.33 | 0.30 | 0.30 | 0.99–1.00 |

The compact array lost ground in this campaign. A separate
[32-pair recheck](engineering/controls.json) with 31 warm observations
per process gave 44.38 versus 44.63 µs. A repeatable compact improvement
has not been established. UTF-8 results remain mixed. The dictionary
and array results depend on locality and input size.

[Strict offline AI replay](engineering/replay.json) checked 112 complete
outputs, including the first round. Excluding warmup, median automatic
end-to-end time was 34.65 → 36.76 ms. Candidate VM was 36.09 ms and
explicit automatic 35.57 ms. The automatic regression deserves another
controlled run before rollout. All comparisons include startup, file IO
and output capture. No provider requests or secrets were required.

A [six-run recheck](engineering/replay-recheck.json) reversed both argument
slots and included identical-binary controls. All 672 outputs matched.
The four mixed batches gave unflagged V → VI medians of 36.89 → 29.00,
34.47 → 29.42, 38.03 → 28.19 and 34.45 → 28.72 ms. Same-binary medians
were 31.02 vs 32.47 ms for V and 27.71 vs 27.20 ms for VI. The original
slowdown did not recur. Each batch drops one warmup, retains 15 rounds
and uses KUJO_REPLAY_BENCH_VM=1. This local result does not certify
production application latency on the five release targets.

## Frontend diagnostics

[31 alternating VM pairs](engineering/frontend.json) ran the portable
probe with the collector enabled. Local median source read and parse
took 745 → 723 µs, bytecode generation 596 → 622 µs and VM setup
246 → 253 µs. All 62 checksums matched. No JIT compilation was recorded.
These small, mixed changes do not support a compilation speedup claim.
They exclude process launch and do not measure executable compilation.

## First native entry on Intel

The [staged probe](../../../benchmarks/cross-language/native-runtime/phase6/stages.kujo)
stops at input before work, after a first call and after a repeat.
Use the engineering candidate with `run --scheduler-no-timeout` under
`--vm` and `--auto-jit`. At each stop capture `vmmap -wide -resident PID`
and `heap -s PID` before sending a newline.
Both calls produced 134209536 in both processes. A separate DEBUG_JIT=1
run showed one compilation attempt, one closed worker and two selections.

| Mode | Main executable resident text KiB | Stack KiB | Live heap bytes | Physical footprint KiB |
|---|---|---|---|---|
| VM | 2360 → 2456 → 2456 | 104 → 104 → 104 | 123200 → 125872 → 126016 | 3672 → 3692 → 3700 |
| Automatic | 2372 → 5544 → 5548 | 104 → 244 → 244 | 125248 → 133504 → 133648 | 3664 → 3944 → 3944 |

The [snapshots](engineering/stages.json) isolate a first-call increase
of 3,172 KiB in executable text against only 8,256 live heap bytes.
These text pages belong to the loaded binary. They are distinct from
the generated worker's executable mapping. The next useful experiment
is to measure which compiler routines cause first-use page faults in
release binaries, then test code placement or a smaller lowering path.
Reclaiming all retained worker data alone cannot undo those faults.
This single engineering pair does not quantify production RSS on ARM.
