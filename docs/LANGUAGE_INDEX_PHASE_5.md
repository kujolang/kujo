# Phase 5 native batch compilation

[Roadmap](LANGUAGE_INDEX_ROADMAP.md#5-ahead-of-time-native-compilation) ·
[Comparison](LANGUAGE_INDEX_COMPARISON.md) ·
[Replay](../benchmarks/language-index/README.md#phase-5)

## Coverage and limits

[Compiler change](https://github.com/kujolang/kujo/commit/6d0416d6)
extends the experimental Linux x86-64 emitter. The default VM, launcher
and stdin compiler profile retain their existing behavior. The compiler
takes a Kujo source file. It has no knowledge of task IDs, names, answers
or the benchmark protocol.

| Unmodified edition 12 source | Native implementation |
|---|---|
| Shared driver and 96 unary functions | Read process arguments, validate UTF-8, select a named function from a literal table, test membership in an integer list and print signed decimal lines. Tables have at most 256 entries. |
| Integer input, IDs 0–11, 44, 51–53, 76, 78–82 | Parse signed decimal after trimming Unicode whitespace. Check arithmetic, division by zero and signed overflow. |
| Other 74 kernels | Borrow UTF-8 bytes, check indexes, use byte counts, short-circuit boolean tests and branch through loops. |
| Scratch storage in 42, 44, 47, 54, 56, 66–68, 80 and 93–95 | Inline the shared zeros helper. Each of the 12 sites fills 257 integers. Each private vector has room for 1,024 signed words. Return ownership, reject aliases and check indexed reads and writes. |

The compiler checks each possible target at each typed call site and
inlines compatible bodies. Selecting an incompatible signature at runtime
exits with status 4. Every definition must lower at a real call site.
This subset excludes general closures, recursion, imports and arbitrary
array operations. The [batch tests](../tests/native_batch.rs) exercise
unsupported effects and aliasing, deterministic builds and runtime failures.

Only the compiler needs source and output file access. The executable
reads arguments, can read bounded stdin and writes to stdout. Private
helpers perform memory access and Linux I/O. Files, networking, process
creation and direct user syscalls are outside the profile. There is no
general VM permission system in the ELF. Use trusted inputs and external
isolation when needed. See the [experimental limits](EXPERIMENTAL_AOT.md)
and [remaining native qualification](NATIVE_COMPILATION_CHECKLIST.md#phase-3--qualify-the-language-subset).

## Checks

On macOS, 80 targeted contract tests passed. A Linux x86-64 emulator
checked the first measured block of every task against the upstream oracle.
The 24, 48, 72 and 96 task checkpoints all passed in one executable
(15,360 answers). These checks carry no timing weight.

[Linux tests](https://github.com/kujolang/kujo/actions/runs/51628445516/job/159581495637)
passed formatting and 1,750 tests across the library and nine integration
suites (two ignored, nested subprocess result excluded). This includes VM
differentials for dispatch, UTF-8, integer limits, signed division, error
status, partial output before failure and checked indexing. Both VM and
dual runs passed 150/150 runnable fixtures each, with 11 skips each.
These were targeted feature builds. General release qualification remains open.

## First panel

[One write per integer](https://github.com/kujolang/kujo/actions/runs/51628445516)
passed all 96 tasks and the [three paired trials](../benchmarks/language-index/evidence/linux/native-lines/).
The index scores were 69.57, 69.62 and 69.57 against 43.10, 43.12 and
43.11 for Phase 4 on a Xeon 6975P-C. This tied the historical fifth-place
score at the median and missed the 71.57 gate. Native wall time was
0.399 ms against C at 0.440 ms. No task reached 0.55× C wall, despite
all 96 reaching the RSS target. The 160 separate writes per batch make
output a candidate for buffering. Retain this valid panel separately
and rerun all controls after changing output behavior.

## Buffered batch output

[ecbb8a2b](https://github.com/kujolang/kujo/commit/ecbb8a2b) reserves
4,096 bytes plus a length word on the native stack. Small writes share
the buffer. A write that won't fit drains pending data and goes directly
to stdout. Generated exits, traps and stdin reads drain pending output.
This changes when consumers see output. Keep the default profile for
interactive use. The compiler and benchmark source remain separate.

On macOS the new cross-build passed all 15,360 smoke answers again.
In an additional untimed differential the VM and emulated ELF produced
identical stdout and successful exits on 3,220 fresh inputs across 96
programs. Emulation injected EINTR on the first flush and limited writes
to 91 bytes thereafter. The debug VM printed compiler statistics on
stderr, so this diagnostic compares stdout and status only. The scored
Linux launches reject any stderr.

## Final Linux results

[Measurement job](https://github.com/kujolang/kujo/actions/runs/51629974070/job/159586617105) ·
[Raw trials](../benchmarks/language-index/evidence/linux/native-final/) ·
[Five-language comparison](LANGUAGE_INDEX_COMPARISON.md#phase-5-on-one-linux-host)

**73.45 median index**, up 30.13 points from the paired Phase 4 control.
Keep the buffered version experimental. The 71.57 aggregate gate passed
all three times. A supported release, eligibility review, current cutoff
check and public ranking remain separate decisions. Use the unchanged
Phase 4 launcher or source VM for rollback. No prior release was replaced.

| Trial | Phase 4 | Native | Wall ≤0.55× C | CPU ≤0.55× C | RSS ≤0.05× C | Worst wall / CPU / RSS relative to C |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 43.33 | 73.48 | 75 | 81 | 96 | 4.117 / 4.437 / 0.0337 |
| 2 | 43.32 | 73.45 | 75 | 79 | 96 | 3.569 / 3.830 / 0.0326 |
| 3 | 43.31 | 73.43 | 75 | 81 | 96 | 3.523 / 3.775 / 0.0353 |

All worst ratios were on edit distance. The [follow-up](LANGUAGE_INDEX_EDIT.md)
profiles the loop and reruns the full panel with the optimized compiler. Native beat
Phase 4 on wall, CPU and peak RSS on every task in every trial.
Baseline wall and CPU spreads were 0.96% and 0.70%. No final pair was
rejected. The two output implementations ran on separate hosts, each
with fresh controls, so their difference cannot isolate buffering alone.

| Metric | Phase 4 median | Native median | Native / Phase 4 by pair | Median ratio |
|---|---:|---:|---|---:|
| Family wall ms | 1.05794 | 0.19503 | .18276 / .18473 / .18348 | .18348 |
| Family CPU ms | .98973 | .14147 | .14264 / .14311 / .14275 | .14275 |
| Family peak KiB | 2097.67 | 53.66 | .02546 / .02558 / .02559 | .02558 |
| Startup p50 ms | .75889 | .13704 | .18061 / .18136 / .18058 | .18061 |
| Startup p95 ms | .79637 | .16327 | .20039 / .20703 / .20502 | .20502 |
| Batch p50 ms | 1.02100 | .20005 | .19429 / .19594 / .19641 | .19594 |
| Batch p95 ms | 5.44059 | 1.14003 | .20744 / .21314 / .20954 | .20954 |
| 1,280 inputs, answers/s | 476,500 | 2,419,355 | 5.077 / 5.080 / 5.170 | 5.080 |

### Verification and reproduction

The [workflow](../.github/workflows/index-native.yml) used Ubuntu 24.04,
Xeon 6975P-C logical CPU 3 and rustc 1.100.1. Physical exclusivity and
throttling were unverified. The [manifest](../benchmarks/language-index/evidence/linux/native-final/manifest.json)
records build tools, binary hashes and the unchanged source digest.
The [Phase 4 binaries](https://github.com/kujolang/kujo/actions/runs/51621584842)
match the VM panel by digest. Eleven compiler launches with empty PATH
produced the same SHA-256 as the macOS cross-build
`16c1b49e717640f03bae40745a843fa58ea426cd840b789d8fef83e5589d16a0`.
Median build wall was 18.70 ms, maximum 19.46 ms, median CPU 18.27 ms
and maximum compiler peak 17,632 KiB. This excludes building Kujo itself.

The [ELF](../benchmarks/language-index/evidence/linux/native-final/elf.txt)
contains 176 header bytes and 28,400 machine code bytes, zero literal
data and no interpreter or dynamic dependencies. The load segment is
read/execute and the stack is non-executable. The [clean host](https://github.com/kujolang/kujo/actions/runs/51629974070/job/159592783039)
received only the binary, verifier and cases. It verified startup and all
3,220 held-out answers. [Final tests](https://github.com/kujolang/kujo/actions/runs/51629974070/job/159586616440)
passed formatting and 1,751 Rust tests with two ignored, plus VM and dual
150/150 each. The added test crosses multiple output pages, writes a large
string and checks pending output before a runtime failure.

The upstream schedule keeps the five control languages in order and
alternates the Kujo modes at the Kujo slot. Each trial uses two sessions
with four measured launches and one warmup per task and mode. Across
three trials, seven modes and 96 tasks this verified 2,580,480 timed
answers plus separate peak-memory runs. The 600 startup and 96 volume
samples per Kujo mode per pair are separate. All launches use fresh
processes. OS caches were left intact after warmup. No cold-cache
claim is made. Percentiles use nearest rank, excluding warmups.

### Family results

Median family scores and ratios from the three final trials. A ratio
below one indicates lower cost than Phase 4. The replay also prints
each family's time, memory and source points.

| Family | Phase 4 index | Native index | Wall ratio | CPU ratio | RSS ratio |
|---|---:|---:|---:|---:|---:|
| Number theory | 44.25 | 74.56 | 0.197 | 0.152 | 0.026 |
| Recurrences | 43.39 | 71.16 | 0.257 | 0.218 | 0.025 |
| Text | 44.14 | 74.68 | 0.189 | 0.147 | 0.027 |
| Validation | 44.28 | 74.63 | 0.194 | 0.151 | 0.026 |
| Signals | 43.74 | 74.56 | 0.182 | 0.141 | 0.026 |
| Subarrays | 41.79 | 72.20 | 0.161 | 0.132 | 0.026 |
| Strings | 41.13 | 71.51 | 0.153 | 0.131 | 0.026 |
| Dynamic programming | 40.06 | 68.66 | 0.170 | 0.143 | 0.027 |
| Checksums | 44.51 | 74.64 | 0.202 | 0.158 | 0.025 |
| Bit operations | 44.46 | 74.35 | 0.208 | 0.163 | 0.025 |
| Ordering | 39.92 | 70.55 | 0.153 | 0.129 | 0.027 |
| Search | 45.08 | 75.35 | 0.198 | 0.150 | 0.025 |
| Geometry | 43.35 | 74.27 | 0.174 | 0.137 | 0.025 |
| Finance | 44.51 | 74.89 | 0.195 | 0.151 | 0.025 |
| Graphs | 40.85 | 71.92 | 0.161 | 0.131 | 0.028 |
| Scheduling | 44.68 | 75.20 | 0.192 | 0.147 | 0.025 |
| Statistics | 44.93 | 75.38 | 0.194 | 0.147 | 0.026 |
| Encoding | 44.46 | 74.95 | 0.193 | 0.148 | 0.025 |
| Combinatorics | 41.35 | 70.18 | 0.176 | 0.146 | 0.027 |
| Modular arithmetic | 43.10 | 70.71 | 0.255 | 0.225 | 0.025 |
| Letters | 44.17 | 74.82 | 0.186 | 0.144 | 0.025 |
| State machines | 45.40 | 75.61 | 0.197 | 0.152 | 0.025 |
| Filtering | 44.57 | 75.18 | 0.189 | 0.146 | 0.025 |
| Histograms | 41.60 | 72.59 | 0.168 | 0.134 | 0.028 |
