# Explicit bytecode artifacts · v1

An experimental deployment format for a compatible Kujo VM. Build once and
copy the artifact and matching runner to a separate directory. The entry
source and a writable cache are unnecessary at launch.

```sh
cargo build --release --locked --bin kujo --bin kujo-bytecode
target/release/kujo build-bytecode examples/hello.kujo -o hello.kujobc
target/release/kujo run-bytecode --untrusted hello.kujobc
target/release/kujo-bytecode --untrusted hello.kujobc -- first "second argument"
```

Use the same build for both commands. The standalone runner skips the
general command router. Both launch paths create a new VM and use the
normal VM scheduler, runtime diagnostics, effect policy and working directory.
Use `--` to delimit arguments including empty strings and flags. Launch sets
`KUJO_ISOLATED_IMPORTS=1` and the JSON argument array, as for isolated
source execution. This environment is inherited by child processes.
`--jit`, `--auto-jit` and `--interpreter` are usage errors. To roll back, keep
the original sources and use `kujo run FILE` with an empty private cache
or with `KUJO_BYTECODE_CACHE` unset. Explicit loading never reads that cache
or falls back to a neighboring entry source.

## Trust and distribution

Treat artifacts as executable code. Authenticate the producer and delivery
channel separately. The checksum detects corruption. Anyone able to replace
the file can replace the checksum. Use the same precautions as for source.
Launch is trusted by default. Pass `--untrusted` and only the required
`--allow-*` flags for restricted runs. The artifact cannot grant capabilities.
There is no capability declaration in v1. Imported initializers use the
caller's authority. Kujo is not a sandbox.

Building reads the entry and its static dependencies without evaluating
initializers or running the program. A successful build writes a new file
with exclusive creation and Unix mode 0600 subject to umask. Existing files
are never overwritten. Discard any partial output after an I/O failure.
Publish only after a successful exit. Use another output name when rebuilding.

- Entries use the [Phase 1 wire subset](BYTECODE_CACHE.md). Unsupported
  opcodes or constants, exception handlers and excessive sizes fail the
  build. Use source for programs outside the subset.
- Imports use a sealed set of at most 64 regular sibling files. For
  `from helper import answer`, place `helper.kujo` next to the entry.
  The same directory supplies transitive imports. Names use ASCII letters,
  digits and underscores. Dotted packages, symlinks and ambient lookups
  through the project, Kennel and `KUJO_MODULE_PATH` are outside v1.
- **Module text ships in the manifest.** Kujo's module interpreter parses
  that captured text when imported. Review it for sensitive content.
  Changes to sibling files require rebuilding. The entry chunk runs without
  lexing, parsing or compiling. Programs without imports, including the
  index suite, need no runtime frontend work. Runtime file I/O still reads
  live data relative to the caller.
- Rebuild after changing the entry, dependencies, format, compiler or VM.
  Compatibility requires the recorded ABI and feature list to match.
  The ABI incorporates target, profile, Cargo features, flags, direct
  linkage selection, manifests, lockfile and the source inputs listed by
  `cache_abi` in `build.rs`. No cross-version or cross-target promise.
  Use the matching CLI for deferred runtime images if build flags differ.

## Binary layout

| Offset | Bytes | Value |
|---|---:|---|
| 0 | 8 | ASCII `KUJOBCA1` |
| 8 | 32 | SHA-256 of all bytes starting at offset 40 |
| 40 | 4 | Unsigned little-endian manifest length N |
| 44 | N | UTF-8 JSON manifest, at most 2 MiB |
| 44 + N | remaining | Verified little-endian chunk, at most 2 MiB |

The manifest records `abi`, sorted `features`, the UTF-8 entry basename
`entry`, `debug_maps` set to `inline`, and `modules` keyed by sorted module
name. It contains no build timestamp or build root. Source literals are
preserved. The chunk carries the compiler's available instruction-to-line
and column maps in instruction order. Runtime locations keep the existing
VM's limitations, including unknown locations. No source positions are
synthesized. The reader enforces bounded lengths, instruction and constant
types, stack and scope consistency, captures, branch destinations and full
payload consumption before entry execution.

See the [CLI contract](CLI_MACHINE_READABLE_CONTRACTS.md#explicit-bytecode)
and [Phase 2 measurements](LANGUAGE_INDEX_PHASE_2.md).

## Experimental Linux layout

Set `KUJO_BYTECODE_LAYOUT=1` at build time to cluster startup code and
pack relative relocations for the dynamically linked x86-64 GNU/Linux
release runner. Use a linker and deployment loader with RELR support.
Confirm the binary with `readelf -d target/release/kujo-bytecode | grep '(RELR)'`.
The compiler, artifact format, general CLI and default release layout are
unchanged by this switch. Leave it unset for compatibility with older hosts.
