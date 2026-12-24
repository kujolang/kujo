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
