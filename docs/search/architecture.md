# Native search architecture

## Decision

Search lives in the Kujo repository and release lifecycle. Both executable
entry points call the same engine in `src/search/`. `kujo grep` dispatches
before Clap's parent parser and the Kujo runtime thread. The opt-in `rg`
binary invokes the same function with its original OS arguments. Neither
entry point needs a project or initializes the VM. The CLI writes through a
separate renderer, so the engine can return borrowed records to native callers.

`std.search` is an embedded Kujo module. It implements user-facing composition
of matching, collection, traversal and tasks in Kujo, and uses shared host
primitives to search strings, immutable bytes, streams and files. The normal
VM and interpreter share the native binding and the existing filesystem
capability check. Matching in memory has no filesystem effect. The CLI
launcher handles terminal and argument policy independently of VM execution.

The search implementation reuses Kujo's existing Rust ecosystem for hot byte
loops and platform access. The VM and interpreter currently expose immutable
byte values but lack the zero-copy, independently compiled, generic native
loop and reusable mutable byte-buffer facilities needed to move the CLI
scanner into Kujo without loading the VM. The CLI parser and presentation
are also Rust in this increment. No compiler syntax, bytecode instructions,
unsafe operations or FFI language surface were added. This implementation does
not establish Kujo-language throughput for the hot path.

## Components and ownership

| Component | Owner boundary | Evidence |
| --- | --- | --- |
| Matcher | Compiled literal automaton or bounded default regex. Optional PCRE2 supports backtracking-only syntax. | Matcher tests and differential fixtures |
| Scanner | Byte record framing, byte offsets, streaming via `BufRead`, match limits, binary detection and multiline grouping. | Chunked, empty, multiline, invalid UTF-8 and limit cases |
| File selection | Standalone `ignore` and `globset` libraries provide nested precedence, repository discovery, globs, symlink-loop handling and types. Kujo owns options, diagnostics and integration. | Walker tests and differential ignore trees |
| Workers | Rayon pool and bounded file batches. Keep up to 16 MiB of staged output per batch and up to 4 MiB per file before spilling to a temporary file. Drain completed files in batch order while other workers finish scanning. Unsorted single-root file-selection and count searches can run directly in the parallel walker with a bounded output queue. | Thread-count, spool rollover and output equivalence tests |
| Formatting | CLI context, counts, raw filenames, replacement, ANSI and JSON Lines. | Byte/text equivalence and JSON consumer checks |
| Native module | Kujo callback, structured records, scoped matcher reuse, limits and task cancellation. | VM/interpreter contract suite |

The selected standalone crates are components, not the upstream ripgrep CLI
or its matcher/searcher/printer adapters. Upstream algorithms and public
behavior informed the design. Upstream sources and release builds stay outside
the production workspace. [Pinned source and license](https://github.com/BurntSushi/ripgrep/tree/669cb4c755db20b26c3af3d923c042ae224c7496)

## Capability audit

Baseline Kujo commit `90ff01d7b8a3d992513dbec71b937b1f5cc0863f` had a clean
checkout, a Rust-hosted bytecode VM, an interpreter, a Cranelift JIT for selected
scalar workloads, checked path and file primitives, and native TCP/process/HTTP
and database effects. It had no shared repository text scanner or embedded
search module. The regression gate covers both runtime paths.

| Capability | Baseline and existing implementation | Required improvement | Performance and tests |
| --- | --- | --- | --- |
| Bytes, slices, buffer reuse | Kujo immutable bytes and native-owned layout helpers. Rust slices and `Vec` support borrowing and reuse. | Native scan borrows records. Reusable Kujo mutable byte slices remain performance-critical for self-hosting. | Chunked I/O, invalid UTF-8 and long-line benchmark. |
| Allocator, alignment, bounds, memory access | Rust allocation and bounds-checked slices. Kujo uses shared owned values and VM operations. | Reuse safe slices. Direct memory, alignment and SIMD intrinsics are optional compiler improvements. | No new unsafe access. Dense spans and long records still need profiling. |
| File descriptors, metadata and reads | Runtime filesystem effects and `path_security::open_regular_file` verify opened handles. | Reuse safe open and buffered reads, add independently reusable traversal. | Symlink cycle and explicit file tests. |
| Directory identity, hidden paths, path bytes | Rust `Path`/OS strings, same-file dependency, capability-scoped file operations. | Native walk retains OS paths. Language paths support Unix byte values. | Linux invalid filename coverage pending. |
| Terminal, stdin, stdout, and binary I/O | Terminal checks, native process I/O, Rust raw-byte streams. | Search-specific record separation and presentation. Platform terminal behavior requires qualification. | Redirected output, NUL and broken-pipe cases. |
| Memory mapping | No general Kujo search mapping contract. | Optional optimization with file-mutation safety review. | Compare buffered I/O to the oracle before implementing. |
| Concurrency, channels, waits, lock and atomics | VM task/spawn APIs and native concurrency helpers. Rayon and shared immutable Rust state already available. | File-batch pool in CLI, existing Kujo tasks in native API. Work stealing within a file and cancellation deadlines are performance/reliability work. | Task cancellation, sequential/parallel benchmark. |
| Unicode, classes and captures | Existing Rust regex builtins operate on strings. Encoding tools and bytes are already available. | Byte-oriented regex compilation, Unicode smart case, replacement and optional PCRE2. Native line scans can expose numbered and named captures. Multiline capture recovery remains open. | Regex, Unicode, invalid UTF-8, UTF-16 and legacy-encoding differential cases. |
| Native linking, packaging and startup | Cargo executable targets and existing pinned release matrix. Rust is the current host-language interop boundary. | Early CLI dispatch and optional Cargo target. More native compilation and a smaller standalone build dependency closure remain optional optimizations. | Startup and RSS evidence, target checks and no-project CLI integration tests. |

## Baseline and acceptance work packages

| Work package | Entry gate and ownership | Evidence required for completion |
| --- | --- | --- |
| 0 Discover and pin | Systems architect and planner | Immutable source revision, baseline test logs, oracle revision and release features, capability matrix |
| 1 Primitives | Runtime engineer with independent review | Safe byte scan and file selection tests, no change to runtime effect boundaries |
| 2 Match and stream | Matcher engineer and native API integrator | Literal, regex, multiline, native limits, VM and interpreter contracts |
| 3 Traverse and schedule | Filesystem and concurrency review | Ignore precedence, sorted output, symlink cycles, bounded workers and cancellation |
| 4 CLI and presentation | CLI engineering and QA | Arguments, exit codes, raw bytes, JSON events and upstream comparison |
| 5 Standalone | Build and distribution review | Same entry point, isolated PATH test, explicit installation |
| 6 Compatibility | QA and regex review | Full flag inventory, differential evidence, declared gaps |
| 7 Performance | Performance engineer | Equivalent results, reproducible raw timings, CPU and RSS, fair optimized comparison |
| 8 Integration | Independent reviewers | Consumer and platform evidence, capability safety, core regressions |
| 9 Release | Release engineer | Artifact checksums, ShipCheck, execution receipts and complete gate status |

The pinned upstream default automata engine uses `regex`, `regex-automata`,
`aho-corasick` and `memchr` for prefilters and match discovery. `ignore` and
`globset` select paths. `grep-matcher` defines the engine abstraction,
`grep-searcher` selects buffered, whole-input or mapped search and handles
encoding and binary policy, and `grep-printer` owns human and machine formats.
`grep-regex` and `grep-pcre2` adapt matching to this stack. Kujo takes no
production dependency on the `grep-*` crates. The benchmark composes processes
with comparable arguments and captures wall time, CPU and RSS after an
equivalence check. [Upstream component source](https://github.com/BurntSushi/ripgrep/tree/669cb4c755db20b26c3af3d923c042ae224c7496/crates)

Upstream 16.0.0 corresponds to commit
`669cb4c755db20b26c3af3d923c042ae224c7496`. The local oracle was built with
`cargo build --locked --release --features pcre2` on macOS x86-64 and reported
PCRE2 10.45 with JIT available, compiler SSE2/SSSE3 and runtime AVX2.
Upstream release automation uses its `release-lto` profile and publishes
Darwin, Linux, Windows and additional targets. The compatibility manifest
is generated directly from the pinned source and records the option
relationships and fixture associations. The oracle's build is for
comparative verification only. [Release artifacts and source](https://github.com/BurntSushi/ripgrep/releases/tag/16.0.0)

## Integration boundaries

Core shell and Python verification scripts may continue to use upstream
`rg` as a development dependency until native parity is verified. Filesystem
and literal/regex search can replace subprocesses or recursive walkers where
consumers need structured matches. Scout and Scent are traversal candidates.
RAG can use match records for optional lexical retrieval. ShipCheck,
PackWrite, Dispatch, Eval, Lens, Casefile, Watchdog, Workcell, Factory and
agent integrations can consume the native API through existing local
search or file-selection boundaries. Separate repositories and MCP contracts
remain unchanged until their own compatibility evidence and reviews exist.
