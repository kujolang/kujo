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
