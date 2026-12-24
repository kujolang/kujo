# Standalone Linux executables (experimental)

This development feature compiles a small subset of Kujo to Linux x86-64
executables. The default build omits the compiler and its subcommand. The
feature does not select a different runtime for scripts, install a compiler
on the target machine or enable automatic JIT selection.

## Experimental batch profile

Use `kujo native --batch suite.kujo -o suite` for bounded argument-driven
programs. Pass arguments directly to the ELF. This profile adds argument
access, byte operations, local integer scratch vectors (1024 entries per
owner), negative indexing for byte reads and vector reads and writes,
integer division and remainder, short-circuit conditions and
selection from fixed unary function tables. Batch stdout uses 4 KiB of
buffering. It flushes before stdin reads, at normal exit and on generated
runtime traps. Use the default profile when immediate writes matter. Out-of-bounds access, malformed
input and unsupported dispatch fail closed. There is no VM fallback.
Batch builds apply the same stdin and stdout grants as the default profile.
The emitter only includes a flush path for a verified output operation.
Each flush retries at most eight interrupted writes.
Use trusted inputs within those limits. These executables run with the
caller's OS privileges. The stdin profile below remains the default.

## Try a bounded stdin filter

Run from a source checkout on Linux x86-64. Cargo builds the compiler. The
second command creates a new file using only the installed compiler.

```sh
cargo build --locked --features experimental-aot --bin kujo
target/debug/kujo native tests/fixtures/native/input.kujo --target linux-x86_64 -o target/filter
printf 'abc' | target/filter
```

Expect 10. The [example](../tests/fixtures/native/input.kujo) adds squares
from 1 through the number of Unicode scalars in the input, skipping 2.
It handles the word `skip` separately. Output paths must be new on every
compilation. The only target, also the default, is `linux-x86_64`. Only an
opt-in build reserves the `native` workflow pack name. Arguments after a
script still belong to the script.

## Phase 0 scope and audit for the default stdin profile

The compiler maintainers own this development target. No stable platform
is designated. The test environment is Ubuntu 24.04 on x86-64, with the
Linux syscall ABI, ordinary process stack and fixed-address ELF support.
There is no AVX or POPCNT requirement. Other operating systems and
architectures have no execution guarantee.

| Family | Accepted example | Rejected example |
| --- | --- | --- |
| Single-value output | `print(42)` | `print([42])` |
| Signed 64-bit integers | `print(7 * 6 - 1)` | `print(7 / 2)` |
| Booleans and comparisons | `print(!(2 < 1))` | `print(1 + true)` |
| UTF-8 text | `print(len("café"))` | `print("a" + "b")` |
| Bindings | `mut x := 1` followed by `x = 2` | assignment to a let or const binding |
| Control flow | if/else, while, break and continue in the fixture tests | non-boolean conditions |
| Functions | named, inferred, nonrecursive calls with consistent results | recursion, captures, unused functions, async |
| Input | top-level `read_stdin(256)` | dynamic limits, limits outside 1–65,536, calls inside functions |
| Effects | stdin and stdout | files, sockets, HTTP, processes, imports and user syscalls |

The source cap is 1,048,576 bytes. The native lowering budget is 50,000
statement and expression visits including inlined helpers. The maximum
call chain is 32, including library calls. Stack buffers total at most
262,144 bytes before spill slots. Liveness analysis has a budget of
4,000,000 work units. Failed arithmetic, invalid UTF-8 and excess stdin
bytes terminate the generated program with code 4. Do not rely on full VM
diagnostic or capability behavior. The kernel executes these files
directly. Treat them as native code from a trusted source.

The [pinned prototype](https://github.com/kujolang/kujo/tree/2c744b8b080007c05d5110090cd67505f7b97e37/src/runtime_cli/native)
used a separate lexical stack and skipped unreachable function bodies.
It also allowed a private HTTP module with up to eight loopback routes,
8 KiB headers and no VM capability enforcement. Its parser omitted source
spans and it published without a staged readback. None of its HTTP or
later Tiny Builds file operations are part of this development feature.
The [baseline workflow](../.github/workflows/aot-baseline.yml) builds
that exact revision separately and checks its 783-byte server twice,
the ELF headers, input behavior and both HTTP fixtures.

## Phase 1 implementation

1. The CLI reuses source limits, lexer, parser and statement locations.
   The typed [lowerer](../src/runtime_cli/native/lower.rs) resolves the
   supported subset and inlines calls. The ordinary compiler also checks
   lexical rules. Its bytecode is discarded without execution. A native
   rejection reports the outer statement or inlining call site.
2. The [register IR](../src/runtime_cli/native/ir.rs) checks syscall
   numbers and descriptors before encoding. Only the bundled
   [Kujo I/O source](../src/runtime_cli/native/io.kujo) can access memory
   operations, direct calls to the kernel and termination. Inference,
   shadowing, integer checks and text handling remain separate native
   implementations to compare against the VM in Phase 3.
3. The [x86-64 encoder](../src/runtime_cli/native/x64.rs) resolves branches
   and data addresses. The [ELF writer](../src/runtime_cli/native/elf.rs)
   emits one read/execute segment. No C, LLVM, assembler, external linker,
   VM payload, program-specific template or runtime library is used to
   translate the script or run the result.
4. The compiler stages beside the destination, checks all bytes and the
   ELF layout, sets owner-only executable permissions on Unix, syncs and
   publishes without replacement. A failed write cannot expose a partial
   executable at the requested path. See the [CLI contract](CLI_MACHINE_READABLE_CONTRACTS.md)
   and [integration tests](../tests/experimental_aot.rs).

The [implementation checklist](NATIVE_COMPILATION_CHECKLIST.md) tracks
further emitter, parity, effect and release work. A successful example
does not certify other Kujo programs or provide process isolation.

## Evidence

[Phase 0 run 51504972448](https://github.com/kujolang/kujo/actions/runs/51504972448)
checked out 2c744b8b on a clean Ubuntu 24.04 x86-64 runner with Linux
7.0.0-1018-aws and rustc 1.100.1. Both empty-path builds matched
`6580c2877db01005444987bd50d659ba9e7a4cd4895dcf6ce7565f2800ccdc48`.
Readelf reported ELF64 with a single 783-byte read/execute segment.
Both scripts and both archived tests passed. This measures the historical
compiler. The new feature intentionally rejects the network example.

Run the [Phase 1 gates](../.github/workflows/experimental-aot.yml)
on the development branch to compare default and enabled builds.

[Phase 1 run 51507025833](https://github.com/kujolang/kujo/actions/runs/51507025833)
tested ef4a781f on Ubuntu 24.04 x86-64. The default build passed Cargo
check, the full default Cargo test suite with pinned ecosystem fixtures,
and 150/150 cases under each of VM and dual mode with zero dual fallbacks.
The enabled build passed formatting, library, CLI, JSON, diagnostic,
standalone and VM/interpreter parity tests. Its input fixture compiled
to an 894-byte read/execute ELF and returned 10 for `abc`. The selected
build has no effect on default CLI routing. These results cover development builds only.

## Phase 2 backend contract

The declared verification host and target are Linux x86-64. Each value
uses 64-bit words. Integers are signed and booleans use 0 and 1. Text
borrows a byte address and a byte length. Literals live in the image.
Each inlined buffer has its own slot in the process entry frame, valid
until exit. No heap allocation or ownership transfer occurs. The compiler
checks signed arithmetic for overflow and preserves traps even for unused
results. Internal address calculations use wrapping word arithmetic.

The [verifier](../src/runtime_cli/native/verify.rs) checks instruction
shapes and branch targets before optimization and again before encoding.
At each reachable join only registers initialized on every incoming path
survive. Word and pointer kinds must agree. Joining read-only and writable
addresses loses write permission. Loops are rechecked when a back edge
weakens the state. Computed address ranges remain the responsibility of
the private I/O helpers. Linux reads and writes use RAX for number and
result, RDI, RSI and RDX for arguments. RCX and R11 are clobbered.
The allocator keeps live values out of these registers and spills to
eight-byte slots after the buffers.

[Inclusive ceilings](../src/runtime_cli/native/limits.rs) also cap registers,
labels and instructions at 200,000 each, the frame at 524,288 bytes,
verification and liveness at 4,000,000 units each, machine code at
1,048,576 bytes and branch relaxation at 64 passes. Exceeding a ceiling
fails compilation. The executable has one RX load segment at 0x400000,
entry at 0x4000b0 and an explicit RW, non-executable GNU stack header.
This adds 56 bytes relative to the previous header layout.

The enabled tests compare optimized and unoptimized output and exit
status, including overflow, bad input and a file limit forcing a partial
write. GNU objdump decodes instruction probes. After building the debug
CLI with the feature, run `bash scripts/check_aot_corpus.sh` to compare
separate builds with different paths, clocks, locales, file order and
environment against [locked input and output hashes](../tests/fixtures/native/SHA256SUMS).
GNU readelf checks the mappings and dependencies. The workflow transfers
only the three executables to a fresh Ubuntu runner for output checks.
These tools are test dependencies only.

## Phase 3 subset qualification

On Linux x86-64 with GNU coreutils and binutils installed, run

```sh
cargo test --locked --features experimental-aot --test native_subset --test experimental_aot -- --show-output
```

The [differential tests](../tests/native_subset.rs) run the same source
through `kujo run --vm` and `kujo native` from one build. Each execution
gets identical stdin bytes in a separate directory and an eight-second
deadline. The tests compare stdout byte for byte, exit status, input
position and directory contents, and check independent expected output.
Success requires empty stderr. On failure the common category is runtime
error (exit 4). The VM must identify the expected cause in KUJOVM001.
The ELF stays silent on stderr and cannot distinguish causes through its
exit code. A signal, timeout or compiler rejection fails an execution case.
The [interpreter parity suite](VM_INTERPRETER_PARITY_MATRIX.md) runs
separately. Its exceptions never excuse a difference from the VM.

| Execution group | Cases | Evidence |
| --- | ---: | --- |
| Text and input | 19 | NUL, combining marks, four-byte scalars, empty text, CRLF, invalid UTF-8, EOF and byte limits through 65,536 |
| Checked words and order | 8 | Signed endpoints, four runtime overflow operations, trap before stdin, argument effects and booleans |
| Scopes and calls | 6 | Shadowing, mutable snapshots, type-stable joins, nested loops, early returns and independent call types |
| Existing examples and fixtures | 9 | Five examples, two filter inputs, register pressure and immediate boundaries |
| Generated programs | 48 | Seed `0x4b554a4f`, six arithmetic or branch steps per case, runtime input and independent integer model |

The 90 executions are distinct from [compile-time exclusions](../tests/experimental_aot.rs).
Of 20 selected short examples, five execute and 15 must be rejected.
None may be skipped in the Linux qualification job. Rejections include
implicit initial assignments, multi-argument printing and unsupported
builtins. Use explicit bindings for the preview. For a mismatch, keep the
source and input, remove unrelated statements while reproducing the same
difference, then commit the reduced pair as a regression before fixing it.
Keep the original seed and the [language rules](LANGUAGE_SPEC.md) intact.

### Admission decisions

Only a standalone source is admitted. Directories, `kujo.toml`, `kujo.lock`,
module exports and every import form, including dotted or locked package
imports, are rejected. No module search, dependency resolution or package
network access occurs. An adjacent manifest or lock is ignored. Revisit
cycles and frozen resolution before allowing any module graph.

| Family | Decision and required evidence before expansion |
| --- | --- |
| Strings | Borrowed UTF-8 only. Scalar length, equality, printing and bounded input are tested. Concatenation needs ownership and size limits. |
| Arrays | Excluded pending storage layout, alias rules and element limits. |
| Dictionaries | Excluded pending key semantics, ordering and memory bounds. |
| Allocation | User allocation is excluded. Only the private, bounded stack buffers are available. |
| Closures | Excluded pending captured-environment layout and lifetime bounds. |
| Recursion | Excluded pending a calling convention and stack checks. |
| Floats | Excluded pending representation, comparison and formatting rules. |
| Exceptions | Excluded pending error values and bounded unwinding. |
| Async | Excluded pending task ownership, scheduling and cancellation limits. |
| Generators | Excluded pending resumable state and lifetime limits. |

Each expansion requires a value model, a resource policy and VM comparison
fixtures before its rejection tests can change. The default runtime has a separate capability model.

## Phase 4 executable capabilities

Use `--untrusted` to start with no stream access. Adding **either** stream
flag selects a restricted build, even without `--untrusted`. Omitting all
three flags retains the trusted preview behavior. The generated program
cannot request extra capabilities at launch.

| Build flags | Permitted stream effects |
| --- | --- |
| None | Both streams |
| `--untrusted` | Neither |
| `--allow-stdin` | Bounded `read_stdin` on descriptor 0 |
| `--allow-stdout` | Single-value `print` on descriptor 1 |
| `--allow-stdin --allow-stdout` | Both streams |

All profiles admit `len(text)`, computation and process exit. The compiler
still reads the named source and stages a new executable in the destination
directory. These build operations never grant the generated code filesystem
access. Unsupported grants such as `--allow-net-server` fail at CLI parsing.
A denied call fails at compile time with status 4, the source location and
the required grant. It creates no executable, even in a constant-false branch.

With an enabled CLI and fresh output paths, compare the two builds below.

```sh
# Expected denial at print, exit 4
target/debug/kujo native tests/fixtures/native/input.kujo --allow-stdin -o target/denied
# Allowed bounded filter
target/debug/kujo native tests/fixtures/native/input.kujo --untrusted --allow-stdin --allow-stdout -o target/allowed
printf abc | target/allowed
```

The second program prints 10. It can block on a stream. Each input call
reads up to its literal byte limit plus one byte for overflow detection.
The bundled helpers advance on short transfers and retry up to eight
interrupted calls per helper invocation. EOF completes the read. Invalid
UTF-8, excess bytes, exhausted retry budget and returned I/O errors exit
4. Already written bytes remain visible. Linux signals such as SIGPIPE
can terminate the process before a syscall returns.

**This is not a sandbox.** A descriptor can point at a file, socket or
terminal supplied by the launcher. Set up the streams, close unrelated
descriptors and impose external resource limits before execution.
Read the [effect review](NATIVE_API_SECURITY_POSTURE.md#standalone-executable-review)
before using the preview.

## Phase 5 preview measurements

See the [measurement report](AOT_PREVIEW_RESULTS.md) and
[example kit](../benchmarks/aot-preview/README.md). A successful
`kujo native filter.kujo --allow-stdin --allow-stdout --stats -o filter`
prints header, code, literal and total file bytes. Only the first three
add up to the total. Spill storage is stack space at execution time.
Without `--stats`, successful compilation remains silent.

To reproduce from source on a fresh Ubuntu 24.04 x86-64 checkout with
Rust 1.96.0, install build-essential, pkg-config, libssl-dev, perl, time
and the utilities listed in the kit. Run `bash scripts/package_aot_preview.sh`
from the clean repository root. Use a separate checkout for each run.
The script builds the host, checks each executable and writes archives,
hashes, machine details and measurements under `target/aot-preview`.
Compare your output with the pinned data, including the hashes of the
generated programs. The script does not tag or publish anything.
