# Default VM performance handoff · 21 December 2026

## Where the work stands

The release build at `68aaf65b` integrates the BFS work through
`53abd025` with main at `b0f3ecc0`. The initial merge exposed a collision
between main's literal-index shortcut and the borrowed constant loader.
A missed shortcut now executes the ordinary constant load. The regression
test covers plain constants, a successful index and a caught bounds error.
The separate research compiler requires the `experimental-llvm` Cargo feature.
It does not participate in normal VM execution.

Five alternating fresh-process samples on the unpinned Intel Mac used the
fixed queue, 1,000 warm-ups and 250,000 measured solves. All traces, parents,
routes and checksums matched. [Individual results and binary hashes](integration.json)
are separate from the historical optimization rounds.

| Implementation | Median | Time relative to Rust |
|---|---:|---:|
| Round 012 default VM | 11,880.625 ms | 25.21× |
| Integrated default VM | 11,017.159 ms | 23.37× |
| Rust opt-level 3 | 471.344 ms | 1.00× |

The integrated VM won four pairs out of five. Host load varied, and
674 main commits separated the branches. This does not isolate a new
optimization. Rattle was unavailable. Twice the measured Rust median
would be 942.689 ms, requiring another 11.69× improvement.

The integration passed formatting, targeted Clippy, 1,713 library tests
(nine ignored), 169 integration tests, two opt-in LLVM tests and six
benchmark harness tests. VM and dual modes each passed 150 runnable
language fixtures. Both queue variants matched all 1,001 graph cases
per engine across the VM, interpreter and opt-in JIT. These checks cover
the local integration. The full platform and ecosystem matrix remains open.

## Original work and remaining gaps

| Area | Evidence available | Still needed |
|---|---|---|
| Benchmark integrity | Hashed fixtures, ordered traces, independent solver, both queues, generated cases, scaling and rolling route checks | Matched Linux Rattle runs and equivalent fresh release/current controls on pinned hardware |
| Default execution | Borrowed operands, checked integer operations, guarded local loops, copy-on-write changes, private builtin resolution and counted stores | Compact scalar and array storage across basic blocks with precise fallback |
| Compiler | Separate LLVM subset demonstrated 1.63× Rust on an earlier comparison | Transfer proven ownership and typed-operation techniques into ordinary execution. No default backend switch |
| Profiling | Sampling, layout and copy probes, diagnostic runtime counters, some allocation measurements | Attribute allocations, bytes copied, guard failures and per-function VM/helper/native time on the integrated build |
| JIT | Script closure fallback and separate function entries observed | Distinguish actual native loop coverage from helper calls and fallback time |
| Safety and performance | Local library, parity, generated graphs and paired controls | Complete microbenchmark inventory, ecosystem, startup, memory, cancellation and multi-platform release gates |
| History | Replays, charts and evidence for rounds 000–012, including reversions | Preserve local media separately from Git. Regenerate from raw receipts when moving hosts |

## Recommended next campaign

1. **Measure one build before changing it.** Keep the integrated release
   executable as a control. Instrument a separate diagnostic build to count
   dispatches, loads, array detachments, bytes copied, helper calls and
   guard exits by instruction site. Split initialization, collection
   traversal and reconstruction costs with independent microbenchmarks.
   Confirm scaling and keep telemetry outside measured processes.
2. **Keep integers compact across basic blocks.** Start with checked integer
   counters, comparisons and index operands. Track exactly where a value
   escapes or changes type. Reconstruct live values and the original PC
   before callbacks, capture, suspension, exceptions or cancellation.
3. **Use the same proofs for arrays.** Test dense integer buffers and
   borrowed iteration with copy-on-write snapshots. Include nested aliases,
   mutation during iteration and fallback to mixed arrays. Require a benefit
   on unrelated array and numeric workloads. Do not repeat the broad
   ownership window that slowed round 011.
4. **Choose the next backend step from measured residual cost.** If dispatch
   dominates after compact storage, test typed loop lowering behind the
   existing VM guards. Keep the supported fallback and measure startup,
   code size, compile time and resident memory alongside throughput.
5. **Qualify each step.** Use five alternating pairs per queue, fresh
   controls, 1,001 traces per track and a retest of any slowdown above 3%.
   Keep rejected rounds visible. Repeat on a quiet pinned host before
   making a portable comparison or release claim.

See [commands](README.md), [VM evidence](RESULTS.md), [compiler experiments](LLVM_RESULTS.md)
and the [separate native runtime qualification backlog](../../docs/audits/native-runtime-phase-12/next-agent.md).
