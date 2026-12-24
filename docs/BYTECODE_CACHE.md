# Experimental entry bytecode cache

On Unix, the trusted CLI can reuse compiled entry code across fresh processes.
The default stays off. For a temporary private cache, run from the repository root.

```sh
cache=$(mktemp -d)
chmod 700 "$cache"
export KUJO_BYTECODE_CACHE="$cache"
kujo run examples/hello.kujo
kujo run --measurements "$cache/hit.json" examples/hello.kujo
unset KUJO_BYTECODE_CACHE
```

Use a dedicated absolute directory owned by your effective user. Keep its
parents and contents under your control. Treat it like executable code.
Source literals, including any embedded credentials, can appear there.
Never point this setting at a repository, shared directory or downloaded cache.
The checksum detects damage. It does not authenticate code against another
process running as you. To purge, stop writers, unset the variable and
remove the dedicated directory you created. No cache is required for recovery.

The source reader always enforces its usual size and UTF-8 checks. Hits
skip lexing, parsing and entry compilation. In a separate diagnostic run,
a zero bytecode_compile_wall_ns indicates bypassed compilation. The
source_parse_wall_ns counter includes reading and lookup. Runtime effects,
argv, globals, closures and imports are rebuilt in a fresh VM. Import calls
remain instructions. Module resolution, lockfiles and transitive code are
never embedded or trusted from the cache. Every import follows the ordinary
live loader and capability policy. A changed import can therefore change
the answer while the entry remains a valid hit.

The key includes source bytes, invoked and canonical paths, compiler and
wire format inputs, target, build profile, feature flags and Cargo lock.
64 direct-mapped slots each accept at most 2 MiB of payload plus 72 bytes
of header. Collisions replace a whole slot. A single nonblocking writer
uses a private temporary file and an atomic rename. Readers verify ownership,
permissions, format, full key, digest, collection limits, operands and
control flow. Invalid entries fall back before any script instruction runs.
Runtime errors never retry user effects.

Builds with debug assertions (which emit optimizer notes), restricted execution,
debug AST/VM output, interpreter, JIT, automatic
tiering and unsupported platforms bypass this path. The initial encoding
covers synchronous functions, captures, primitive literals, arithmetic,
branches, local mutations, arrays and imports. Unsupported opcodes, async
functions, generators and exception handlers run from source. There is no
public bytecode interchange format. See the [phase gates](LANGUAGE_INDEX_ROADMAP.md).

## Script-heavy GNU/Linux builds

The usual GNU/Linux release embeds a runtime image to keep native utility
startup light. The launcher copies that image before it can check the
bytecode cache. To use the linked CLI path for a script-heavy installation,
set `KUJO_DIRECT_RUNTIME=1` **at build time**. This is an experimental
packaging choice. It does not switch caching on or change the VM policy.

```sh
KUJO_DIRECT_RUNTIME=1 cargo build --release --locked --bin kujo
```

Unset the build variable and rebuild to restore the ordinary launcher.
Measure utility startup separately before deploying this profile for
mixed workloads. This switch is unnecessary on macOS and Windows.
