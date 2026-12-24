# Native edit-distance follow-up

[Checklist](LANGUAGE_INDEX_ROADMAP.md#edit-distance-follow-up) ·
[Comparison](LANGUAGE_INDEX_COMPARISON.md) ·
[Replay](../benchmarks/language-index/README.md#native-edit-distance-follow-up)

## Compiler changes

The shared driver and all 96 kernels retained the [Phase 5](LANGUAGE_INDEX_PHASE_5.md)
source digest. No task dispatch, algorithm replacement or input-specific
fast path was added. The changes apply to experimental batch compilation.

1. [4ab1b01b](https://github.com/kujolang/kujo/actions/runs/51633682031)
   combines bounds checking and scaled addressing, replaces pure conditional
   min/max assignments with signed conditional moves, and adds a boolean
   as zero or one for conditional increments. The first [three trials](../benchmarks/language-index/evidence/linux/edit-indexed/)
   reduced median edit wall from 4.710 to 2.163 ms on AMD EPYC 7763.
   Edit still took 2.06–2.14× C wall and 2.16–2.25× C CPU.
2. [55deb973](https://github.com/kujolang/kujo/actions/runs/51634354362)
   weights loop definitions and uses during allocation. Three extra
   registers are available outside syscall and string operations. The
   allocator excludes live inputs at clobber sites. Appends use the
   same checked addressing as indexed stores.
3. [5b891892](https://github.com/kujolang/kujo/actions/runs/51635191451)
   carries a previous vector store into the next iteration. Only a short
   straight-line loop with a single write, stable vector and length, unit
   stride and matching prior-element read qualifies. The first iteration
   retains every check. A zero-trip loop performs no speculative read.
   A successful prior store and increment prove the next neighbor exists.
   Immutable byte loads with unchanged operands can also reuse the first
   result. Every new vector write still checks bounds. Conditional moves
   can target the result register directly.

### Local diagnostics

For one ordered set of 40 upstream edit cases, the Phase 5 inner loop
repeated shifts, pointer additions, stack spills and conditional loads.
The final steady loop carries the last value in a register. An untimed
Unicorn 2.1.4 block trace weighted by Capstone 5.0.9 instruction counts
gave 7,311,547 instructions for Phase 5, 4,220,497 after step 1,
2,947,039 after step 2 and 2,220,485 after step 3. These estimates
include the driver and exclude kernel work. Use the Linux trials for timing.

The macOS cross-build matched 3,220 held-out answers. Another 60 inputs
compared the debug VM and both native builds, including empty, odd and
even lengths through 512, repeated bytes, alternating bytes and seeded
random text. This checked numerical output and success status. The timed
Linux panel separately requires exact stdout and empty stderr.

## Intermediate decisions

The [register allocation trials](../benchmarks/language-index/evidence/linux/edit-registers/)
on a second EPYC 7763 measured 4.047 ms for Phase 5, 1.010 ms for step 2
and 1.008 ms for C on edit distance. Partition became the slowest relative
to C. These runs compare each candidate with its own simultaneous Phase 5
control. Do not subtract timings across machines to estimate individual
optimization effects.

**Rejected build 5b891892.** The index fixtures passed but the [expanded
VM differential](https://github.com/kujolang/kujo/actions/runs/51635191451/job/159604021729)
caught a pre-existing native limitation when a loop starting at zero
read the previous element. The VM resolved index -1 to the final element.
The native profile exited with status 4. The [rejected receipts](../benchmarks/language-index/evidence/linux/edit-rejected/)
are excluded from qualification. The correction in f35dad0e resolves
negative vector reads and writes and negative byte reads relative to the
length. Too-negative and past-end accesses still trap. This keeps the
first read checked before the loop can reuse a previous store.
