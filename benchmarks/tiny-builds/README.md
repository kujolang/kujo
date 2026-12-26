# Kujo Tiny Builds

[All 17 tools and charts](https://tiny.kujolang.ai/dashboard/) · [Pong](../http-pong/) · [Batch 1](compat/) · [Batch 2](batch2/) · [Batch 3](batch3/) · [Dashboard source](https://github.com/kujolang/tiny.kujolang.ai)

The kujo-tiny benchmark driver shares the repository’s lexer, parser and AST. Its backend is separate from the installed Kujo CLI and needs no feature switch. Run the build commands below from the repository root, then follow each batch guide in a disposable Linux x86-64 guest. These tools cover selected workloads. Keep system utilities installed. See the [compatibility audit](../../docs/audits/tiny-builds-hardening.md) for outstanding differences.

Run `bash benchmarks/tiny-builds/check-builds.sh` with Cargo, rustfmt and Node.js from the repository root. This checks published executable hashes and compiler tests. On Linux x86-64 it also runs the loopback HTTP and utility checks using curl, Python 3 and GNU utilities. The checked-in branch measurements are historical snapshots.

## Batch 1 prototypes

The files here are the first streaming prototypes. Their smaller scope disqualifies
their sizes and timings from drop-in comparisons. The next candidates and strict
tests live in [compat](compat). Passing selected examples never certifies full parity.

## Rebuild the original experiments

From the repository root on a Rust build host with the Kujo build prerequisites,
start with a fresh output directory. The first command builds the compiler.
The script then emits each ELF twice, including once with an empty tool search
path, and checks byte identity. Existing files are never overwritten.

```sh
cargo build --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
benchmarks/tiny-builds/build.sh target/tiny
cargo test --locked --target-dir target --manifest-path benchmarks/tiny-builds/compiler/Cargo.toml
```

The [compiler](compiler/src/native) parses ordinary Kujo statements,
inlines typed calls and emits x86-64 instructions and ELF headers in process.
The [stream library](compiler/src/native/stream.kujo) is Kujo source.
Only it and the other bundled libraries can access raw addresses and syscalls.
The generated files have one read/execute load segment, no interpreter or dynamic
segment, no companion files, no compression and no postprocessing. No C, LLVM,
assembler, linker or Kujo installation is used at deployment. The compiler itself
is a Rust program. These native-only APIs do not run on the VM.

On Linux x86-64 with POPCNT for the counters, GNU coreutils and grep in /usr/bin,
and Python 3.12, run the following. Python is an independent test driver for
process pipes, wait4 and byte comparisons. None of the tools call it.
Use normal assertions (no -O). The long run needs over 1 GB free on /dev/shm
and spare memory for the guest. It deletes its temporary corpus on normal exit.

```sh
python3 benchmarks/tiny-builds/check.py target/tiny
python3 benchmarks/tiny-builds/bench.py target/tiny > target/observations.jsonl
```

## Prototype behavior

- 01 · `cat [file]` copies arbitrary bytes. No option parsing.
- 03 · `wc [-l|-w|-c] [file]` counts newlines, C-locale words and bytes.
  `wc-l [file]` is a separate line-only experiment.
- 06 · `grep pattern [file]` takes one literal with no newline, like GNU
  `grep -aF -- pattern [file]`. It supplies a final LF on matching unterminated
  lines. A record can contain at most 262,143 bytes before LF. A full buffer
  without LF returns 2. No regex, binary detection or GNU option parser.
- Missing file operand or a single dash selects stdin. A successful copy/count
  exits 0, I/O failure exits 1. Search exits 0 for hits, 1 for none, 2 on error.
  Error wording differs. The initial checks compare stdout and status plus
  stderr presence only. They deliberately translate grep arguments.
- Compile-time `--allow-fs-read` allows opening files with the invoking user's
  permissions. These programs are trusted, with no sandbox. Use regular files
  and distinct outputs. Read and number spans borrow storage reused at the
  same call site. Consume them before calling again. Byte masks use SSE2,
  signed byte comparison for `native_gt`, and POPCNT for bit counts.

See [prototype records](observations/) for raw measurements. The original
pong branch remains at 8d7a8604. No stable runtime changes are implied.
