# Native edit-distance follow-up

[Checklist](LANGUAGE_INDEX_ROADMAP.md#edit-distance-follow-up) ·
[Comparison](LANGUAGE_INDEX_COMPARISON.md) ·
[Replay](../benchmarks/language-index/README.md#native-edit-distance-follow-up)

## Final Linux results

[Run 51637891272](https://github.com/kujolang/kujo/actions/runs/51637891272) ·
[Raw data](../benchmarks/language-index/evidence/linux/edit-final/) ·
[Every task and language](../benchmarks/language-index/evidence/linux/edit-final/tasks.csv)

**Edit distance used 73.44% less wall time and 75.35% less CPU** by
median paired ratio. It beat C on both measures in all three trials.
The 0.55× C stretch goals remain open. The original Phase 5 ELF
matched the archived digest from 984cbcd5. Candidate 619f46c0 and all
five controls ran on the same logical CPU 3 on an AMD EPYC 7763 under
Ubuntu 24.04. The hosted runner does not guarantee physical exclusivity.

| Pair | Phase 5 edit ms | New edit ms | C edit ms | Phase 5 index | New index | Wall / CPU / RSS targets passed out of 96 |
|---|---:|---:|---:|---:|---:|---|
| 1 | 4.653 | 0.909 | 1.009 | 72.78 | 73.37 | 79 / 84 / 96 |
| 2 | 3.412 | 0.906 | 1.007 | 72.73 | 73.36 | 80 / 83 / 96 |
| 3 | 3.413 | 0.910 | 1.004 | 72.77 | 73.39 | 79 / 84 / 96 |

Each metric below shows the median of three trials. Ratios are calculated
within each trial before taking their median. The individual Phase 5
edit times varied considerably, while aggregate baseline wall and CPU
spreads stayed at 1.82% and 1.27%. All three final pairs qualified.

| Suite metric | Phase 5 | Optimized | Three paired ratios | Median ratio |
|---|---:|---:|---|---:|
| Wall ms | 0.37115 | 0.35184 | .94307 / .95997 / .95020 | .95020 |
| CPU ms | 0.28050 | 0.26055 | .92566 / .93699 / .93775 | .93699 |
| Peak KiB | 53.829 | 53.826 | .99710 / 1.00465 / 1.00303 | 1.00303 |
| Startup p50 ms | .27181 | .26555 | .97459 / .97570 / .97696 | .97570 |
| Startup p95 ms | .32227 | .31523 | .97814 / .97136 / .97987 | .97814 |
| Batch p50 ms | .37441 | .35738 | .95933 / .95260 / .94929 | .95260 |
| Batch p95 ms | 1.37949 | .92232 | .66649 / .66859 / .67506 | .66859 |
| Large batch answers/s | 1,375,349 | 1,502,232 | 1.09253 / 1.09206 / 1.09226 | 1.09226 |

Every task improved in wall and CPU by median paired ratio. Partition
wall improved 13.64% and bigrams CPU improved 8.70%. Partition was
slowest relative to C at worst 1.0173× wall and 1.0170× CPU. Three tasks
exceeded 5% in paired peak RSS increases, namely coins, max_degree and
run_bytes. The largest rose from 52 to 56 KiB. All tasks met the 0.05× C
memory target. No family regressed more than 5% in any metric.

The unchanged [protocol](LANGUAGE_INDEX_PHASE_5.md#verification-and-reproduction)
verified 2,580,480 timed answers, excluding warmups, separate RSS probes
and startup and volume checks. The [clean host](https://github.com/kujolang/kujo/actions/runs/51637891272/job/159618485691)
verified another 3,220 held-out answers. [Linux tests](https://github.com/kujolang/kujo/actions/runs/51637891272/job/159613021281)
passed formatting, 1,752 targeted Rust tests (two ignored), and all
150 runnable fixtures each for VM and dual. The 27,485-byte ELF compiled
in 20.76 ms median over 11 builds with a maximum compiler peak of
16,356 KiB. The Linux and macOS builds produced identical SHA-256
`64cfe91a55bd86340ae4e857a5eaf1348a2025b3749f142b6b17c37f5eef4027`.

Keep the optimized experimental compiler. Source execution is unchanged.
The archived Phase 5 compiler remains the rollback point.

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
The optimized steady loop carries the last value in a register. An untimed
Unicorn 2.1.4 block trace weighted by Capstone 5.0.9 instruction counts
gave 7,311,547 instructions for Phase 5, 4,220,497 after step 1,
2,947,039 after step 2 and 2,393,426 with inline negative-index handling.
The final build counted 2,220,485. These estimates
include the driver and exclude kernel work. Use the Linux trials for timing.

The corrected macOS cross-build matched 3,220 held-out answers. Another 60 inputs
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

[Linux tests for f35dad0e](https://github.com/kujolang/kujo/actions/runs/51635990876/job/159606687171)
passed formatting and 1,752 targeted Rust tests with two ignored, excluding
a nested subprocess result. VM and dual each passed all 150 runnable cases.
The native differentials cover initial and carried reads, negative indexes,
a skipped loop, later out-of-bounds access, non-unit stride, extra writes,
arithmetic overflow and calls with side effects.

The [inline correction](../benchmarks/language-index/evidence/linux/edit-inline/)
beat C on edit in every pair. It also put a taken branch into every
positive array access. Against Phase 5, partition wall rose 11.44% and
CPU rose 12.66%. Bigrams CPU rose 6.88%. The aggregate improvement hid
those regressions. Build 619f46c0 moves negative-index normalization into
separate code reached only when the unsigned bounds check fails. Both
paths rejoin after the same memory and spill operations. This keeps the
common case in the loop and preserves the corrected semantics.

## Final family scores

Each cost ratio divides the optimized cost by Phase 5 on the same host.
The replay prints all four score components per family.

| Family | Phase 5 index | Optimized index | Wall ratio | CPU ratio | RSS ratio |
|---|---:|---:|---:|---:|---:|
| Number theory | 73.54 | 73.83 | 0.963 | 0.953 | 1.003 |
| Recurrences | 71.56 | 71.84 | 0.969 | 0.955 | 1.000 |
| Text | 73.60 | 74.02 | 0.951 | 0.938 | 0.988 |
| Validation | 73.65 | 74.01 | 0.964 | 0.942 | 0.996 |
| Signals | 73.44 | 73.91 | 0.951 | 0.933 | 0.991 |
| Subarrays | 72.18 | 73.15 | 0.886 | 0.869 | 0.994 |
| Strings | 71.01 | 71.96 | 0.900 | 0.889 | 0.994 |
| Dynamic programming | 67.87 | 71.23 | 0.644 | 0.624 | 1.005 |
| Checksums | 73.50 | 73.88 | 0.962 | 0.952 | 1.006 |
| Bit operations | 73.35 | 73.73 | 0.956 | 0.944 | 1.006 |
| Ordering | 71.09 | 72.23 | 0.879 | 0.852 | 1.000 |
| Search | 74.12 | 74.51 | 0.958 | 0.947 | 0.981 |
| Geometry | 73.55 | 74.01 | 0.942 | 0.931 | 0.988 |
| Finance | 73.96 | 74.35 | 0.953 | 0.933 | 0.994 |
| Graphs | 71.66 | 72.25 | 0.933 | 0.913 | 1.047 |
| Scheduling | 74.06 | 74.54 | 0.950 | 0.925 | 0.994 |
| Statistics | 74.23 | 74.54 | 0.962 | 0.943 | 1.013 |
| Encoding | 73.52 | 73.95 | 0.952 | 0.946 | 1.019 |
| Combinatorics | 70.35 | 71.00 | 0.929 | 0.914 | 0.988 |
| Modular arithmetic | 71.93 | 72.21 | 0.962 | 0.960 | 1.000 |
| Letters | 73.68 | 74.13 | 0.946 | 0.941 | 1.006 |
| State machines | 74.21 | 74.65 | 0.954 | 0.942 | 1.000 |
| Filtering | 73.87 | 74.30 | 0.952 | 0.929 | 0.994 |
| Histograms | 72.17 | 72.66 | 0.942 | 0.930 | 1.023 |
