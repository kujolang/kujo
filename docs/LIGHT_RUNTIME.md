# Experimental batch launcher

`kujo-light` lets a finite job start without loading the general CLI, module
interpreter, host integrations or scheduler. Install the matching `kujo`,
`kujo-bytecode` and `kujo-light` binaries together in a trusted directory.
This is an opt-in build from source. The standard CLI remains available for
interactive, streaming and general-purpose use.

```sh
cargo build --release --locked --no-default-features --features runtime-network \
  --bin kujo --bin kujo-bytecode --bin kujo-light
bin="$PWD/target/release"
lab=$(mktemp -d)
printf 'print(parse_int(args()[0]) * 2)\n' > "$lab/double.kujo"
"$bin/kujo" build-bytecode "$lab/double.kujo" -o "$lab/double.kujobc"
"$bin/kujo-light" run-bytecode "$lab/double.kujobc" -- 21 > "$lab/result"
cat "$lab/result"
```

The result is `42`. For the measured Linux static PIE, run
`sh benchmarks/language-index/build-light.sh` after the Cargo build and
before launching. Only the batch launcher links libc statically. Rebuild
it after libc updates. The default Cargo build remains dynamic on GNU/Linux.

On Unix the source entrypoint also accepts a warmed
[private bytecode cache](BYTECODE_CACHE.md). The initial miss runs the
general CLI to fill the cache. Each subsequent launch still reads source
and checks its identity. No cache is required for explicit artifacts.

```sh
mkdir -m 700 "$lab/cache"
KUJO_BYTECODE_CACHE="$lab/cache" "$bin/kujo-light" run "$lab/double.kujo" -- 21 > "$lab/first"
KUJO_BYTECODE_CACHE="$lab/cache" "$bin/kujo-light" run "$lab/double.kujo" -- 21 > "$lab/second"
cmp "$lab/first" "$lab/second"
```

## When the fast path applies

The fast path accepts a plain file followed by optional `--` and arguments.
It consumes the verified [artifact](BYTECODE_ARTIFACTS.md) or cache chunk
directly. There is no alternate input format or task registry. It borrows
immutable strings and function descriptors, shares array storage until
mutation, sizes local slots from the chunk, and starts each operand stack
at eight entries. It supports checked integer operations, branches, loops,
simple functions without captures, flat arrays, byte indexing, argument
handling, integer output and selected pure builtins. The JSON path accepts
small flat objects with integer values. A guard miss discards the entire
attempt and starts the normal runtime with the original arguments.

The fast path buffers integer lines privately until completion. Use this
launcher for bounded noninteractive batches where delayed stdout is
acceptable. Budget limits include 32 nested calls, 1,024 locals per frame,
100 million instructions, one million cumulative array slots, 65,536 items
for in-place append and approximately 1 MiB of buffered lines. These limits
trigger ordinary execution. They do not impose resource limits on the full
runtime. A late miss can add latency because the pure prefix executes twice.
No output is committed before success. No failed output write triggers a retry.

## Authorization and fallback

The launcher makes no native effect calls on the speculative path.
Imports, runtime options, host effects, unsupported operations, errors,
terminal output, debug settings and scheduler overrides go to the full
runtime. Native permission checks and error handling run there. Commands
are trusted by default. Pass `--untrusted` and the required grants before
the file for restricted execution. Kujo is not a sandbox.

The launcher resolves companions beside its executable. It never searches
PATH. The Unix launcher replaces its process. Other platforms wait for the
child and forward its exit code. An unavailable companion returns 5.
Artifact fallback uses `kujo-bytecode` and never silently recompiles source.
Avoid deploying an isolated launcher unless all required paths are verified
and failure on unsupported inputs is intentional.

For ordinary source and artifact imports, the first module now initializes
a process-wide immutable table of builtin identities. Every module retains
its own constants, bindings, captured values and capability policy.
Initialization does not open a network connection, database or provider
session. The existing discovery list and alias resolver supply this table.

Set `KUJO_EAGER_RUNTIME=1` to force companion execution and restore per-module
builtin registration. Unset the variable to enable lazy behavior. Run the
companion directly to exclude the cost of the forwarding process. See
[Phase 3 evidence](LANGUAGE_INDEX_PHASE_3.md) for the measured configurations.

## Register execution

Eligible one-argument integer and byte-slice functions can use a
process-local register plan. The limit is 512 instructions, 32 locals
and 16 stack operands for lowering. The cache holds the last function
identity and argument kind. Rebinding a function invalidates the entry.
Private integer vectors may reuse capacity between calls. The bytecode
file and logical instruction and array limits remain unchanged.
Unsupported shapes continue through the stack VM. See the
[Phase 4 comparison](LANGUAGE_INDEX_PHASE_4.md) for the controls.
