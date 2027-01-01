# Kujo Architecture

Current stable runtime: **1.12.0**, with native and npm artifacts for Linux
x64/arm64, macOS x64/arm64 and Windows x64. Wave C beta and Wave D alpha remain
experimental; participant SDKs remain unpublished.
See [1.12.0 release notes](RELEASE_NOTES_1_12_0.md) for runtime versus experimental ecosystem scope.


Last updated: 2026-12-31

**Kujo 1.12.0** uses checked Rust execution plans with bytecode fallback.
References to Cranelift, native JIT tiers and executable memory below record
earlier implementations. The [current execution flags](CLI_MACHINE_READABLE_CONTRACTS.md#execution-flags-in-kujo-1120)
retain compatibility without native compilation.
Current stable release: `v1.12.0`

This document describes the current Kujo architecture as implemented in this repository.
It is intentionally execution-path and release-readiness oriented.

## 1. System Overview

Kujo is a Rust-hosted language runtime with these primary layers:

1. Frontend pipeline: lexer + parser + AST + diagnostics.
2. Runtime execution engines:
   - VM (default `kujo run` path).
   - Tree-walking interpreter (explicit fallback path).
3. Native function surfaces (filesystem, process, network, HTTP, crypto, etc.) with capability policy controls.
4. Tooling commands (check/test/test-run/lsp/docgen/format/lint/package) with deterministic manifest/lockfile workflows.

## 2. Source-to-Execution Pipeline

```text
.kujo source
  -> lexer (src/lexer.rs)
  -> parser (src/parser.rs)
  -> AST (src/ast.rs)
  -> optional compile path (src/compiler.rs + src/bytecode.rs)
  -> VM execution (src/vm.rs)   [default for kujo run]
       or interpreter execution (src/interpreter/*) [run --interpreter]
```

Notes:

- `kujo check` and `kujo lsp-diagnostics` use parse/diagnostic flows and do not execute runtime side effects.
- Runtime-path command coverage is tracked in `docs/VM_INTERPRETER_PARITY_MATRIX.md` under `Command-Level Runtime Path Matrix`.
- Package bootstrap and lockfile verification are tracked as separate tooling contracts, but their nested import examples still resolve through the same package-root-aware module loader used by `kujo run`.

## 3. Runtime Path Model

### Bytecode optimization

The optimizer folds constants using the VM's numeric equality semantics.
It follows entry and catch paths using an explicit worklist to remove
unreachable instructions, and relocates jump targets and source locations
after rewriting bytecode. It discards unused constant loads only when
conversion is infallible. Optimization statistics report the total for the
current chunk and its nested functions.

### VM lexical captures

Function compilers inherit the bindings visible at their definition site.
Capture discovery happens during lexical resolution, with locals taking
precedence over inherited bindings. A nested reference can cause an intermediate
function to forward an otherwise unused capture. Only referenced bindings are
retained; names are not resolved by searching a completed function's slot list.

`BytecodeChunk.capture_sources` describes each snapshot source: a parent local
slot, a parent capture index, a scoped script binding, or a runtime-created named
binding (including bare assignment, destructuring and legacy receiver fields).
Function-local selected imports register named bindings. Import-all exports
are discovered at runtime, so descendant references lazily request named
captures through the intervening compiler boundaries; absent names keep global
fallback. This does not retain the whole import environment.
Ordinary global reads remain global lookups. `LoadCapture` and `StoreCapture` address frame-local
capture indices. Runtime-created bindings retain the v1 rule that a bare
assignment may target an existing global instead of creating a local.

Each closure creation copies values into its own heap cells, preserving v1
snapshot semantics. Calls and aliases share those cells. Frames lazily build an
indexed view of the same cells used by the interpreter callback bridge; ordinary
uncaptured locals remain plain slots. No open stack pointers need closing:
return, scope exit and unwind release frame references while escaped closures
own their snapshots. Nested named recursion uses a call-local self binding,
avoiding a self-reference inside the capture environment.

Captured functions bypass JIT function caches until the JIT supports this
representation. The main VM and JIT-to-VM fallback
handle indexed capture access. Phase-B generators retain these cells while the
task/spawn behavior is described below. Legacy manually constructed chunks without capture descriptors
retain their compatibility path; the older VM-wide `Upvalue` opcodes are not the
compiler-produced closure mechanism. Bytecode is not a persistent public format.

The experimental JIT lowering represents integer, Boolean, float and null
constants directly; owned literals such as strings and bytes remain unsupported
at eligibility and translation boundaries. Substituting integer zero is not a
valid representation or fallback. This does not establish general-value parity.
The function JIT ABI carries immediate payloads with companion argument kinds.
Ordinary VM and callback-bridge calls guard arity and supported kinds before
entering compiled caches. Owned-value arguments still use VM execution without
discarding the cached code. Fast argument fields, named parameter loads and
parameter SSA variables preserve kinds; direct single-argument calls and recursive
calls pass the kind through their context and capture it into each activation's
SSA state. A recursive callee changing its argument kind cannot reinterpret the
caller's existing parameter. Typed results, globals and arithmetic errors require
their own JIT verification.
Native function entries count against the same VM depth budget as bytecode frames,
including direct recursion and nested callbacks. Normal and error exits release
that native slot. Active native depth is separate from restorable bytecode state,
so a caught VM error cannot erase still-active native frames. Bytecode call-entry
failures also use the normal exception handler path.
Compiled callbacks carry runtime failures separately from integer return values.
Generated calls branch out on failure before consuming a result or executing
later instructions; VM entry points preserve the original message and unwind
through existing handlers. Integer add/subtract/multiply use native overflow
flags; division and remainder guard zero and signed overflow before executing a
native instruction, and negation guards the minimum integer. Only the failing
path calls Rust to construct the canonical error. Other JIT helper failures and
general-value type behavior remain separate verification requirements.
The callback bytecode path preserves assignment values for the following `Pop`,
matching main-VM stores, including when the callee has not been compiled yet.
Returning from that path decrements recursion depth alongside removing the frame,
so sequential callbacks do not consume the recursion budget.
Native scalar return metadata distinguishes integers, Booleans, null and IEEE
floating payloads without object handles or heap allocation.
Callback argument/result helpers carry that distinction, and local SSA payloads
have companion type variables for branch merges. Direct recursion preserves the
callee's return tag. Arithmetic, ordering and unary operations validate these
scalar tags before performing native work; float add/subtract/multiply/divide,
negation and comparisons execute as native F64 operations. Remainder uses a
small runtime helper after a zero-divisor guard. Equality retains epsilon/NaN/
infinity semantics, and both signs of floating zero are false. Error paths preserve
canonical diagnostics and unwind handlers. Equality separates Booleans/null from
numerics while retaining mixed integer/float comparisons, and
logical bytecodes normalize truthiness to Boolean values. This is not
general-value native parity: string/object values and collection-helper ownership
remain separate work. Named immediate loads carry their kinds; whole-function
named stores reconstruct those kinds before checked assignment. Explicit global
loads bypass named locals, and whole-function explicit global stores use checked
global assignment, including creation of missing mutable globals. Direct native
entrypoints receive cached variable-name metadata for global resolution. That
metadata uses stable shared storage so adding cache entries during callbacks
does not move the table referenced by active native code. Operand-stack joins
carry paired payload/type parameters
through conditional branches, unconditional jumps, fallthroughs and backedges;
all incoming edges must agree on logical stack depth. All four compiler
entrypoints restore these pairs, and scalar returns carry their tag even from
loop/script compilation. Scalar loop locals load and persist their kind; implicit
returns set null metadata rather than inheriting an earlier result. Integer-only
function-entry guards remain: owned-value arguments still use VM execution.
Short-circuit regressions require native compilation
and verify skipped effects, skipped traps, loop conditions and direct recursion.
Whole-function scalar JIT assignments resolve named bindings at runtime instead
of treating every assignment target as a zero-initialized local. Existing globals
use the environment's checked assignment; unresolved names remain function-local.
Declared locals retain their slot path. Direct native calls initialize parameter
SSA values and propagate recursive errors before further side effects. This does
not establish general-value global handling or loop-JIT binding parity.

See [the capture audit](CLOSURE_UPVALUE_AUDIT.md) for historical baseline evidence
and the concurrency completion record for interpreter corrections. This mechanism does not add a tracing collector for
arbitrary user-created cyclic value graphs.

### 3.1 `kujo run`

- Default: VM execution.
- Alternate: `kujo run --interpreter` for explicit interpreter fallback.

### 3.2 `kujo test`

- Supports `--runtime dual|vm|interpreter`.
- Default is `dual`: VM-primary with bounded interpreter fallback when VM output drifts from fixture snapshot expectations.

### 3.3 `kujo test-run`

- Uses the interpreter-hosted test framework path (`TestRunner`).

### 3.4 Security/diagnostics suites

- Several security and diagnostics integration suites intentionally exercise interpreter command paths to preserve deterministic boundary coverage.

### 3.5 Package workflow and lockfiles

- `kujo init` seeds a package manifest and source layout for new projects.
- `kujo package-add` edits dependency declarations in `kujo.toml`.
- `kujo package-install` regenerates `kujo.lock` deterministically from the manifest.
- `kujo package-install --frozen` verifies that `kujo.lock` is current without rewriting it.
- Nested source layouts under the project root resolve the same way on VM and interpreter paths, so ordinary package projects do not need `--interpreter` just to import `src/...` modules.
- When execution starts inside a Kennel project, the module loader reads the
  nearest `kennel.lock` and adds only its existing, canonical package install
  roots. This makes locked dependencies importable without environment setup
  while keeping unrelated or stale package directories out of resolution.
- `KUJO_MODULE_PATH` remains an explicit extension point and is resolved before
  lockfile-discovered package roots.

## 4. Core Components

### 4.1 Frontend and diagnostics

- `src/lexer.rs`: tokenization and lexical diagnostics.
- `src/parser.rs`: AST construction, parser diagnostics, and fixture test harness wiring for `kujo test`.
- `src/errors.rs`: shared diagnostic model.

### 4.2 Interpreter subsystem

- `src/interpreter/mod.rs`: interpreter runtime orchestration and native dispatch integration.
- `src/interpreter/value.rs`: runtime value model.
- `src/interpreter/environment.rs`: lexical scope environment model.
- `src/interpreter/native_functions/*`: native API implementations.

### 4.3 Compiler/VM subsystem

- `src/compiler.rs`: AST -> bytecode lowering.
- `src/bytecode.rs`: instruction definitions.
- `src/vm.rs`: bytecode execution runtime.

### 4.4 Tooling and service surfaces

- `src/main.rs`: Native command dispatch.
- `src/runtime_cli.rs`: Language CLI command parsing and dispatch.
- `src/lsp_*`: LSP command/service surfaces.
- `src/serve_http.rs`: static server path.
- `src/docgen/*`: universal doc generation pipeline.

### Native filesystem discovery

`src/find` compiles typed filters and consumes entry events from grep's shared
walker setup in `src/search/walk.rs`. Both commands use the vendored ignore
implementation for parent rules, filtering, symlink detection, and scheduling.
Find's streaming mode reads entries incrementally, processes ordinary files
in the worker, and uses bounded per-worker work queues with inline descent
when a queue fills. On Linux the walker uses native directory records and
reuses leaf path storage for plain CLI output. Eligible single-root searches
begin on the caller and start peers while the current directory is still
being read as soon as the work queue contains multiple directories. A
bounded prefix also starts peers on deeper searches with a narrow frontier.
Prepared ignore rules retain precedence across directories. Scopes compiled
entirely from basename rules match the borrowed filename bytes. Eligible serial
CLI searches
switch to the existing serial iterator at the streaming depth boundary,
carrying inherited ignore rules and full depth. This keeps deeper paths
discoverable. CLI workers write bounded chunks of complete records. Bounded
channels carry owned entries to Rust iterators and Kujo cursors, which close
the stream and disconnect producers on drop. Metadata is fetched when a
filter or the caller requires it.

Confined discovery uses a capability-based directory stream and shares the
same filters, result limits, ordering and diagnostics. It pins the caller's
anchor and opens one component at a time with no-follow semantics.
Descendant metadata and reads never use displayed paths as filesystem
authority. Held directory descriptors retain their object identity when the
filesystem renames those directories.

See [Native Find](find/README.md) for API contracts and confinement limits.

## 5. Capability and Security Boundaries

Kujo is not a sandbox.

- Trusted/default runtime paths can access host-effect APIs.
- Untrusted execution should use `--untrusted` plus explicit `--allow-*` flags.
- Canonical policy details live in `docs/NATIVE_API_SECURITY_POSTURE.md`.

## 6. Known Runtime Divergences

Runtime parity is tracked centrally in `docs/VM_INTERPRETER_PARITY_MATRIX.md`.

Current runtime behavior and explicit unsupported domains include:

- Generators resume the ordinary VM dispatcher using owned stack/frame/handler and lexical-scope state. Interpreter generators keep explicit statement continuations. Aliases share progress and terminal errors; loops consume lazily.
- Async functions and actual task callables use the existing Tokio blocking lane with 16 process-wide admission slots. Await owns an independent waiter on shared completion. Task globals are snapshots; explicit shared APIs coordinate tasks.
- `SpawnDetached` executes referenced transferable snapshots with binding kinds. Unsupported captures fail before scheduling. Worker and callback contexts carry capability restrictions; cancellation does not imply effect rollback.
- Struct generator methods use the ordinary owned generator continuation in both runtimes. Explicit `self` and legacy direct-field bindings snapshot the receiver at invocation; aliases share progress and cached terminal state. Async generators remain explicitly unsupported. See [concurrency contracts and validation](RUNTIME_CONCURRENCY_COMPLETION.md).

## 7. Release Posture

Kujo `v1.12.0` is the current stable release.

- `ROADMAP.md` tracks historical v1 work and post-1.0 planning.
- `docs/PRE_V1_MASTER_UNFINISHED_CHECKLIST.md` preserves historical pre-launch closure evidence.
- `docs/RELEASE_ARTIFACT_CHECKLIST_V1_0_0.md` records published artifact verification.

## 8. Related Docs

- [Rust source migration and native interface requirements](audits/ZERO_UNSAFE_MIGRATION.md)

- `README.md`
- `ROADMAP.md`
- `docs/VM_INTERPRETER_PARITY_MATRIX.md`
- `docs/LANGUAGE_SPEC.md`
- `docs/STANDARD_LIBRARY.md`
- `docs/NATIVE_API_SECURITY_POSTURE.md`
- `docs/RELEASE_PROCESS.md`

## 9. Production measurements and next architecture

`run --measurements PATH` opts the normal VM process into the existing profiler's
fixed-cardinality summary collector. It includes selected worker, promise,
generator, capture and JIT boundaries without adding scheduler policy. See
[RUNTIME_MEASUREMENTS.md](RUNTIME_MEASUREMENTS.md) for exact units, unsupported
measurements and concurrency limitations. This is source-only until released.

The [next-phase audit](NEXT_PHASE_ARCHITECTURE.md) separates runtime mechanisms
from Dispatch durable control, Workcell preservation, Eval producers, RunLedger
aggregation and experimental interoperability. Local Wave C beta assurance and
Wave D alpha correlation/participant SDK adoption are completed companion evidence,
not stable runtime APIs; remote trust and broader context/graph work remain deferred.

## Native Linux CLI startup

The ordinary GNU/Linux release embeds the language CLI as a shared image
inside the `kujo` executable. The normal Cargo release build creates both
components using the enabled Cargo features and the locked dependency
graph. There is one installable executable, and the Rust library remains
available to Cargo dependents.

The bootstrap handles version queries and routes native `find` and `grep`
before loading the image.
The native engine and its language API use the same repository sources.
Other commands enter the CLI in `src/runtime_cli.rs` across a versioned C ABI.
The bootstrap normally writes the embedded image to a sealed memory file
and drops copied executable pages from the process working set as it goes.
It loads the image through the open descriptor. Older kernels can use the
compatible memory-file flags. When memory files are unavailable it can
load a private temporary image. On a system without procfs, the fallback
requires a trusted `/tmp` path. An explicit permission error from the
memory-file syscall is reported by the loader. The embedding is enabled
for dynamic GNU/Linux release builds. Other targets and debug builds use
direct Rust dispatch.

The runtime retains the executable path and process arguments when it is
loaded. Loading and copying the shared image are part of the cost of
commands that enter the language CLI. The Find qualification records
those costs in separate VM and interpreter workloads.

## Historical automatic tiering trials

VM local fusion uses existing bytecode. Cranelift consumes bounded integer data-flow facts and guards a second entry for eligible loops. Closed integer recursion uses a private worker and the shared logical depth limit.
See the [engineering record](audits/native-runtime-performance-2026-12-18.md).

[Phase II](audits/native-runtime-phase-2.md) adds private integer call and
collection variants. The VM can also evaluate proven array reductions using
borrowed rows before selecting a JIT tier. Both paths retain generic retry.

[Phase III](audits/native-runtime-phase-3.md) adds checked typed reductions,
streaming scalar records and literal propagation across inlined arguments.
The VM can predict a large counted loop from its bound at call entry.
This hint changes compilation timing only.

[Phase IV](audits/native-runtime-phase-4.md) allows the automatic tier to
emit only a closed worker. It rechecks argument types, dependencies and
logical depth on entry. Only a successful scalar result becomes visible.
The VM retains the original arguments on a miss. Admission limits bound
new compilation work without invalidating code still referenced by callers.

[Phase VII](audits/native-runtime-phase-7.md) checks an automatic call
against a per-VM table of at most 64 recognized or rejected bytecode
identities. Eligible integer recurrences, private array updates and
additive trees may run a precompiled Rust worker without constructing
Cranelift. The VM consumes arguments only after success. Unsupported
or changing inputs use the existing dispatch path. No guest code,
executable memory or cached permission crosses VM lifetimes.

[Phase VI](audits/native-runtime-phase-6.md) dispatches synchronous run
commands on the 64 MiB CLI runner outside an async executor. This lets
the VM use that stack directly. The interpreter keeps its separate thread.
Compiler checks use the same parser and diagnostic path without creating
a Tokio pool. Automatic selection uses a bytecode hint for small single-loop
functions calling dynamic split or JSON decode. Explicit JIT ignores
the hint. Shadowed names go through ordinary VM resolution.

[Phase V](audits/native-runtime-phase-5.md) adds a private recursive
worker for verified integer expressions with one or two parameters.
The wrapper rechecks the original binding, supplies the remaining logical
depth and transfers only a scalar result on success. A failed speculative
attempt disables that entry and resumes the untouched VM call. Effectful
bodies, captures, instrumentation and cancellable execution remain outside
this path. The VM also specializes repeated grouped reductions independently
of the JIT.

### Phase XII execution paths

The [engineering report](audits/native-runtime-phase-12.md) separates
checked precompiled recursion, repeated scatter, VM reductions and
Cranelift-generated loops. The VM may retain one weakly keyed view of
three signed 32-bit input columns for eligible repeated split reductions
on 512–8192 rows. It retains no strings or fold results. A new source,
separator or field projection replaces the view. Checked arithmetic runs
again on every call. Unsupported or invalid inputs use ordinary evaluation.
The shipping runtime selection is unchanged.

### Private integer reductions

Script compilation collects free names for lexical self detection only on
nested named functions. Top-level scripts no longer allocate an unused set
of every referenced identifier.

The VM can lower a bounded, single-pass reduction after an ordinary
`parse_json` call has received its input. The file read, its capability
checks, output encoding and printing still run normally. The compiler in
`src/vm/integer_fold.rs` checks the complete remaining bytecode, including
loop control, binding identity, mutability and the final observable scalar.
It assigns numbered slots to integer bindings and uses precompiled Rust
loops for sums and sums of squares. Other supported expressions run as
checked operations over those slots. A private counter can use integer
keys for decimal strings because no arbitrary text keys, aliases or
iteration order can be observed. A bounded dense prefix and sparse
overflow table keep memory independent of the largest key.

Only a strict subset of JSON integer arrays uses the shared packed
decoder. Ordinary callers still receive normal Kujo arrays. Invalid syntax,
negative zero, mixed input, unchecked effects, overflow, shadowing,
observable arrays or maps, unsupported control flow and instrumentation
fall back to ordinary execution. No partial result is published. Profiling
with VM measurements deliberately observes the ordinary bytecode path.

### Modular array fills and sparse integer dictionaries

The checked VM can process up to 65,536 stores at a time for a private
packed array filled with `a[i] = (i * scale + bias) % modulus`. The scale
and bias can be omitted. The decoder in `src/vm/local_ops/fill.rs`
requires an exclusive upper bound, unit increment, identical source and
destination index, and loop-invariant local operands or integer constants.
It checks nonnegative arithmetic, the final product and addition, the
modulus and the full slice before writing. Every position receives its
original value. The VM rechecks the loop at the next index. A rejected
slice resumes normal execution before any store in that slice.

`src/interpreter/value/int_dict.rs` stores an integer in each sparse
integer dictionary bucket with optional boxed storage for a full value.
An ordinary indexed read copies the integer. A Rust operation requiring
a stable `&Value` materializes the box on first borrow. Once present the
box is authoritative, including after mutable access. A copy-on-write
clone can compact integer values again. Borrowing every value, for
example during serialization, can consume more memory than scalar
lookups. Other value types require a box on insertion. Dense integer
dictionaries and string dictionaries use their existing representations.

Checked local operations also handle sparse integer reads, arithmetic
writes and immediate removal rebinds. Removal checks builtin identity
and reuses a pair only when uniquely owned. The bounded loop path in
`src/vm/local_ops/sparse.rs` handles a single operation with a unit
counter and a direct or modular key. It checks up to 65,536 iterations
per span. Accumulation stops before the first missing, non-integer or
overflowing operation and resumes ordinary execution there. A removal
span requires private builtin resolution and publishes the final pair.

For a modular key, the number of consecutive distinct keys is at least
the modulus divided by its greatest common divisor with the multiplier,
up to the iteration count. When arithmetic is safe through the end,
the VM can reserve this lower bound on final size, capped at 1,048,576
entries. Existing entries count toward the bound. The cap limits the
reservation only and does not limit dictionary size.

### Typed floating-point loops

After an ordinary iteration, the checked VM can lower a numeric loop
into operations on integer and floating-point registers. The plan in
`src/vm/local_ops/typed.rs` requires initialized locals with stable
types, stack-neutral jumps and checked destinations. It preserves the
order of arithmetic, including integer division and conversions. The only
eligible calls are private, unshadowed sqrt and to_float builtins.

Indexed arrays must contain only floats. Each participating local gets
a private contiguous f64 buffer. Only written buffers are published at a
successful batch boundary, with copy-on-write for shared arrays. Types
and ordinary Kujo indexing behavior remain unchanged. A failed check
discards the batch before ordinary execution replays it from the header.
The plan rejects oversized loops and limits scratch space and executed
instructions. Debugging, measurement and cancellable tasks skip this path.

Imported functions also have a tree-walking path. In
`src/interpreter/float_fold.rs` a local sum of indexed floating products
can use borrowed inputs when the entire loop is proven safe. The helper
checks binding kinds, indices and element types before publishing the
accumulator and any counter. Unsupported loops keep normal evaluation.

### Byte execution

The VM checks local byte loops at taken back edges. It can batch positive
constant or local strides for a constant byte, strided modular fills, and
equality scans that count hits or sum their offsets. Each batch checks
bounds, mutability, invariant operands and integer range before publishing
changes. Shared buffers detach on write. Failed guards resume at the
original loop test. Traced or cancellable execution retains normal dispatch.

A reflected CRC loop needs a private, unshadowed `bit_xor`, a 32-bit
state and a complete 256-entry unsigned 32-bit table. Only an exact
Castagnoli table selects the CRC32C library, which dispatches to hardware
when supported and otherwise uses software. Other valid tables use the
original recurrence. The final lookup remains explicit so the VM also
publishes its index.

Standard Base64 uses runtime SIMD dispatch in the shared builtin layer.
Malformed input goes through the original decoder for stable diagnostics.

### Full CLI startup

Native macOS builds of `kujo` probe the linker for delayed initialization of
CoreFoundation, Security and SystemConfiguration. Unsupported toolchains,
cross builds and builds with `KUJO_EAGER_FRAMEWORKS` set use standard linking.
The deployment target and network features stay unchanged. On supported hosts,
compare `dyld_info -linked_dylibs` and `DYLD_PRINT_INITIALIZERS=1` on a plain
script and a network workload separately from timed measurements.

A plain single script consumes its OS path directly. Options and invalid paths
still use clap. The ordered builtin catalog is stored as one NUL-delimited
string, while membership dispatch still uses literal matching. The safe VM
allocates its bounded plan cache only for functions containing calls or loops.

PDF and database dispatch only enter their out-of-line handlers for the
corresponding native name prefixes, after the usual capability checks. Image
decoding has its own call frame. The HTML local-name table materializes its
ordered string references once on first use. These changes retain the
single executable and all default features. They defer work within the
process and do not unload statically linked libraries.

### Private script loops

The default CLI may use local slots for a closed script containing a
top-level loop over a call. The compiler accepts only known expressions,
lexical bindings and non-reentrant builtins. Scripts with visible captures,
imports, unsupported constructs or shadowed bindings take the ordinary
path. Root slots occupy a transient frame without a language-level call.
The persisted bytecode cache, explicit VM mode, JIT, debugging and embedded
compiler retain the existing top-level binding representation.

A directly iterated, unshadowed integer range with unit step and validated
length uses a signed cursor and exclusive end. Other range values keep their
array semantics. The VM checks operand types, aliasing and arithmetic before
committing fused updates. A failed guard resumes ordinary bytecode at the
current operation, including the usual error path. Branch fusion never
evaluates the skipped half of a logical expression.

## Node embedding

The opt-in [Node loader](../npm/IMPORTS.md) uses synchronous ESM hooks. Linking
calls the Rust parser to inspect declarations without evaluation. Generated ESM
contains quoted file and digest data and fixed aliases. During evaluation the
per-environment Node-API owner checks the digest and initializes through the
same module loader used by VM imports. The loader pins sources only for
embedded sessions. Calls enter the interpreter's captured function path.
Tagged data carries signed integers, floats and bytes across the addon boundary.
The separate cdylib has its own lockfile and does not affect CLI build tooling.
