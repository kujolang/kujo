# Native runtime engineering, 18 December 2026

This is a development record for the branch based on `0b048e78`. The stable
release remains 1.10.0. See the [lab](../../benchmarks/cross-language/native-runtime/README.md)
for the executable methodology and limits on publication.

## How the runtime spends time

The CLI loads UTF-8, lexes and parses to the AST, then compiles per-function
chunks. The optimizer rewrites bytecode and relocates control flow before VM
setup. A normal run executes bytecode. The interpreter remains separately
selectable. Cranelift can lower a function, a loop within a VM frame, or an
eligible script. Unsupported regions keep their VM state. The JIT owns the
entry points, helper addresses and literal lifetimes. Scalar tags, owned
roots, exception state and the remaining depth cross the VM boundary.
A compiler optimization can therefore affect all tiers. VM dispatch fusion
only changes how the same instruction sequence is consumed.

The historical installed-runtime timings motivated a fresh source comparison.
On the rebuilt baseline, Apple sample identified instruction clone/drop and
memory moves inside VM dispatch. Recursive calls also sampled the environment
lock beneath DEBUG_VM. The historical counts of native entries and boundary
crossings describe different operations. Direct native recursion already
existed. The cost inside that boundary includes logical frame management,
scalar kinds, ownership and error checks for every descendant.

## Findings and decisions

Rows are in dependency order. Measurements below cover integrated changes
unless an isolated comparison is explicitly identified. Structural evidence
does not establish a time saving by itself.

| ID | Source and evidence | Decision and compatibility gate | Confidence |
|---|---|---|---|
| VM1 | vm.rs Call and enter_bytecode_frame built a temporary argument vector for exact calls | Move a stack suffix into local slots after depth and eligibility checks. Preserve other arguments, async, generators, methods and slow binding. Check bytecode_call_profile, restoration and imported globals. | High |
| VM2 | execute_dispatch cloned instructions and moved tagged values between numeric pairs | try_local_numeric consumes a pure prefix with a scalar accumulator. Reuse checked operators, leave failing pairs at their original PC, fuse a true conditional pop and initialized mutable stores only. Cancellable tasks retain ordinary dispatch. Borrow indexed reads. Test mixed values, errors, aliases and shadowing. | High |
| M1 | Dense integer maps reserved 131072 elements unconditionally. String growth could reserve 1000 times a suffix. | Size dense backing to actual length. Use amortized growth on unique text buffers and copy on alias. Check JIT and VM string, collection and ownership suites. Large sequential growth can require more reallocations. | High |
| C1 | Compiler literal lookup was linear per insertion. Optimizer built relocation data for absent patterns. | Index pools from 64 entries for the lifetime of a compiler, retain first indices and float bits, borrow branch operands and preflight passes. Test identity, branches, signed zero and NaN. No persistent cache. | High |
| N1 | jit/integer_analysis.rs and BytecodeTranslator previously repeated kind and ownership work at arithmetic sites | Propagate integer facts through forward and backward edges, intersect at joins and reject inconsistent stacks. Bound to 64 slots, depth 64, 4096 instructions and 16 visits per instruction on average. Unknown calls, captures or effects abandon proof. Keep overflow and cancellation checks. | High |
| N2 | Unknown arguments erase loop facts even on integer-only calls | A separate guarded entry for 1–4 integer arguments, up to 256 instructions and 64 additional entries per compiler. Require extra arithmetic proofs and test all arguments on each dispatch. Generic code handles type changes. Check jit_integer_loops. | High |
| N3 | Ordinary recursive frames charge scalar-only descendants for generic bookkeeping | jit/scalar_recursion.rs recognizes closed single-argument integer expressions with early returns and direct self calls. Private Cranelift fast convention passes context, argument and remaining depth, returning value and status. Each child consumes depth. Overflow and exhaustion propagate without replay. Generic code owns the boundary and handles measured, cancellable, mixed and effectful calls. Check jit_scalar_recursion, identity and callback depth. | High for the tested subset |
| N4 | Constant signed div/rem can still become hardware division in Cranelift 0.113 | Retain existing Mersenne lowering. Use sign-corrected shifts or signed high multiplication for nonzero literal divisors. Keep the original trap guards, variable divisor and float paths. Check small ranges, seeded full-width inputs and generated functions with boundary dividends. | Host-specific timing |
| T1 | Immediate script compilation can charge one-shot programs. A loop-only experiment repeatedly paid VM bridge costs. | Opt in with kujo run --auto-jit. A direct-mapped 64-site table tracks backedges. At 32768 estimated instructions, permit loop promotion and raise the enclosing function's score for the next call. Function costs use 8–128 instructions per call. Collisions delay promotion. Threshold crossing never resets a failed function attempt. Check cold, hot, disabled and restricted cases. | Experimental |

The initial recognizers missed two normal compiler outputs. An early return
can be followed by an unreachable skip jump. An apparently numeric assignment
can carry a string append guard. The recognizer accepts the exact jump shape,
and analysis models the guard's two different stack effects. Only two proven
integers bypass the string helper. Output-only tests missed both coverage
losses. Tests now also inspect the compiler decisions.

## Boundaries and remaining work

- Native work uses existing module lifetimes and calling conventions at the
  Rust boundary. The private worker never holds a VM slot pointer, roots an
  object or calls back into user code. Its internal convention is chosen by
  Cranelift for the host. No new Rust unsafe block, executable cache, raw
  function-pointer persistence, capability policy or network dependency.
- No fast math, reassociation, unconditional bounds removal or physical
  tail-call elimination. Observable depth and cancellation have priority.
  Dynamic calls, heterogeneous collections and callbacks still need generic
  code. Replacing Value with tagged pointers or changing hash functions would
  broaden memory and portability risk without attribution from these samples.
- AOT would need relocatable symbols for helpers and literals, object emission,
  a versioned runtime ABI, initialization of policy and module state, target
  linkers, unwind metadata and tests for VM fallback. The bounded integer
  analysis and closed expression plan can be reused. Current JIT pointers and
  borrowed process addresses cannot be serialized safely. No build command,
  source bundle or bytecode bundle was added.
- Retain Cranelift. Frontend proofs, checked operations and runtime calls can
  change the generated code substantially on the same backend. The C reference
  changes language semantics and frontend too, so its timing cannot isolate
  an LLVM advantage. A second backend would require equivalent checked IR and
  a measured gain sufficient to justify packaging and compile-time costs.
- P1 before a default change: execute the platform matrix, evaluate cold costs
  and guard churn on applications, and check more region transitions. P2:
  attribute remaining collection and string helper costs. Hardware counters,
  retained heap graphs and general application parity need more evidence.
  No release, hosted service, provider, replay format or token policy changed.

## Reproducing the checks

The host used an Intel Core i7-9750H on macOS x86-64. For both revisions
use the following profile in a clean worktree. Preserve the two executables
under different names. The shipped profile uses thin LTO, one codegen unit
and stripped symbols. These engineering measurements use a matched profile
with symbols for sampling and faster iteration.

```sh
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_STRIP=none
export CARGO_INCREMENTAL=0
cargo build --locked --release --bin kujo
cargo test --locked --test bytecode_call_profile -- --ignored --nocapture
cargo test --locked --lib jit::constant_division
cargo test --locked --test automatic_tiering --test jit_integer_loops --test jit_scalar_recursion
```

Use the [lab commands](../../benchmarks/cross-language/native-runtime/README.md)
with the candidate's `auto` option. A check command includes process and
front-end costs. The bytecode compiler counter excludes native executable
linking. Native first use includes any compilation triggered by a call.
Neither the first nor the warm measurement is a cache-cleared machine boot.

For inspection, run a trusted fixture with `DEBUG_JIT=1` for decisions or
`DEBUG_JIT_IR=asm` for Cranelift IR and the backend's register-allocated
instruction listing plus emitted byte length. Listings can include literal
data. Keep them local and disable these flags during timings. The listing
comes from Cranelift compilation metadata, without reading executable pages.
This is distinct from disassembling a linked executable.

### Size and allocation evidence

On this build, Rust size/alignment in bytes was 136/8 for Value, 72/8 for
OpCode, 7864/8 for VM and 808/8 for VMContext. These are shallow sizes.
The original 131072-element minimum for Option<i64> could request 2097152
bytes at map creation. This capacity is distinct from resident memory.
The thread-local counting allocator around VM execution excludes parsing and
compilation. Three repeats agreed at every size.

| Exact calls | Previous allocations | Candidate allocations | Previous bytes requested | Candidate bytes requested |
|---:|---:|---:|---:|---:|
| 1 | 17 | 16 | 3635 | 3499 |
| 100 | 314 | 214 | 17594 | 3994 |
| 1000 | 3014 | 2014 | 144494 | 8494 |

The observed slope fell from three allocations to two per added call.
The 136-byte difference per call matches one argument Value. The regression
test checks the allocation slope without pinning ABI sizes.

### Commit map

| Work | Commit |
|---|---|
| Paired harness and supplemental application probes | 6196ced5, 93d37801 |
| VM1 and VM2 | 7f8b4786, 986bcb46 |
| M1 and C1 | 4e67be6f, a98d3b4d |
| N1 and N2 | 37b51c02, 9aa23ac2 |
| N3 and N4 | 4a5d00f2, 7b9bc0fc |
| T1, no-JIT bridge | 816fa0e8, 3b76623a |
| Differential coverage, allocation limits and CI | 88087009, b1898809 |

## Generated code and coverage

The rebuilt Fibonacci(25) fixture reproduced 242786 VM call opcodes. With
diagnostics enabled the JIT reported 242686 native entries but just 20
boundary crossings. Reducing boundary crossings alone cannot remove the
cost of descendant bookkeeping. The development worker uses a conditional
depth test and a status return instead. The conventional native entry
remains available for mixed calls, measurements and cancellable execution.

In the x86-64 listing from 56c6ca7e the no-argument arithmetic function
occupied 2120 bytes. The constant 1000003 produced `smulhi.i64`, then
`imulq`, `sarq $19`, sign correction and subtraction in the listing.
The runtime-supplied divisor produced `srem.i64` and `checked_srem_seq`.
Both computed 8082. The integer Fibonacci worker occupied 391 bytes.
The generic function and its direct wrapper still occupied 7104 and 5232
bytes respectively. These are emitted body sizes, excluding allocator
overhead and relocations. Retaining generic fallbacks costs code space.

Apple sample on arithmetic showed 73 opcode-clone samples before and 30
after, with checked arithmetic now prominent. These counts are from two
separate sampling windows of a busy host. They do not estimate a speedup.
The x64 listing still shows stack spills, overflow branches and tag handling.
The nested function kernel still performs a named lookup, stack argument
transfer and callback dispatch through jit_call_function. Inlining an arbitrary
global would require identity and effect guards across replacement and imports.

The 256-iteration feature matrix ran 17 fixtures under VM, interpreter,
explicit JIT and automatic tiering. Explicit JIT recorded native function
entries for integer, float branch, divisor, nested calls, recursion, array
update, dictionary, method, UTF-8, JSON, sort, callback and generator fixtures.
Closures, exceptions, async and import fixtures showed no native function
entries. These are whole-fixture observations. A generator fixture can call a
native helper while retaining VM suspension. The probe does not establish
that any individual opcode runs natively. Automatic warmup can keep these
short programs entirely in the VM.

## Final paired results

The candidate was built from a77a72bf. b9f94ad0 refreshed inventory line
references only. Baseline 0b048e78 and candidate ran with the same profile.
The lab used Apple Clang 17 -O3, rustc 1.96.0 -O and Go 1.27.4 on Darwin
25.6.0 x86-64. Run the lab with `full 5 3 auto` for five independent process
rounds, each with a first pass and three warm passes. Every output matched.
Host load varied, including concurrent builds outside this checkout. These
are internal observations on one host. The table gives medians of per-process
warm medians in milliseconds. Ratios use raw nanoseconds.

| Kernel | Base VM | VM | VM speedup | Base JIT | JIT | Auto | Clang | JIT / Clang |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Arithmetic, 1M | 1734.197 | 179.428 | 9.67× | 48.103 | 8.123 | 7.922 | 6.215392 | 1.31× |
| Fibonacci 25 | 564.372 | 360.116 | 1.57× | 14.180 | 1.063 | 1.029 | 0.292463 | 3.63× |
| Two-argument calls | 155.844 | 76.776 | 2.03× | 75.803 | 75.175 | 77.444 | 0.250244 | 300.41× |
| Array updates | 118.413 | 59.645 | 1.99× | 32.730 | 31.394 | 31.325 | 0.077979 | 402.60× |
| Dictionary updates | 129.174 | 67.696 | 1.91× | 74.661 | 73.029 | 72.512 | 0.757112 | 96.46× |
| ASCII scan | 200.204 | 137.576 | 1.46× | 195.760 | 201.338 | 200.368 | 0.835730 | 240.91× |
| JSON triples | 190.219 | 150.738 | 1.26× | 196.244 | 201.490 | 199.297 | 10.482839 | 19.22× |
| Access-log aggregation | 214.562 | 151.244 | 1.42× | 276.600 | 287.006 | 290.082 | 1.120640 | 256.11× |

The last six kernels each run 40000 operations. The comparator classified
all eight VM changes and JIT arithmetic and recursion as improvements.
The other six JIT comparisons were noisy or mixed, including slower medians
for strings, JSON and log processing. The C compiler can inline the helper,
scalarize a tiny fixed array and format a known JSON shape. Kujo retains
dynamic calls, generic serialization, string allocation, ownership and
collection updates. Avoid extrapolating these ratios to general workloads.

### Iteration history

The intermediate full campaign at 56c6ca7e measured 49.892 ms for JIT
arithmetic, 8.41× its own C reference. A debug trace showed zero proven sites.
Declaring the accumulator first caused a ReleaseDeadLocal after loading the
seed. That instruction had disqualified the entire proof. a77a72bf invalidates
only the source slot and retains the live operand. The new regression test
failed on the old executable and passed after the correction. The same trace
now shows 7 generic and 18 guarded integer sites. The ownership helper stays
in place. The compiler also marks arithmetic failures cold and proves that a
literal other than zero and minus one cannot trigger a signed divide trap.
The no-argument arithmetic body shrank from 2120 to 2000 bytes. The four warm
observations in a separate short comparison ranged from 37.6–76.5 ms before
to 6.2–8.7 ms after. These combined changes were evaluated together.

Explicit JIT first use cost 24.152 ms for arithmetic and 13.037 ms for
recursion. Auto first use cost 58.489 and 15.717 ms. Native function-entry
counts in the instrumented recursion run remained 242686 with 20 crossings.
The worker is disabled under instrumentation. Short scripts and applications
can pay for compilation without recouping it. Auto is experimental and
remains opt-in. Neither native executable generation nor universal C parity
is a supported claim.

### Compilation, memory and application checks

- The 12000-literal probe took 401.499 ms before and 9.697 ms after for
  bytecode generation, a 41.4× speedup over 11 alternating pairs. This
  stresses literal lookup. It is not native executable compilation.
- Five process rounds initially showed startup moving from 26.096 to 23.494 ms
  and a source-check regression from 26.234 to 30.356 ms. A dedicated repeat
  with 51 paired rounds after warmup measured startup at 24.693 versus
  24.710 ms and check at 27.251 versus 27.591 ms. Only 19 of 51 check pairs
  were over 5% slower. The initial regression was not consistent.
- The enterprise AI showcase ran in strict cassette replay and verified
  complete output. Across 15 post-warmup launches the VM moved from 28.747
  to 30.287 ms and JIT from 28.539 to 29.352 ms. Auto took 29.303 ms.
  A second run measured VM 28.594 to 29.344 ms and JIT 28.603 to 28.946 ms.
  These include startup, I/O and shutdown. There is no demonstrated end-to-end
  application speedup or C equivalent for this showcase.
- Diagnostic process peak RSS moved from 6750208 to 6660096 bytes for VM
  and 17453056 to 17281024 for JIT. These are single snapshots, insufficient
  to establish lower general memory use. Executable size moved from 57009264
  to 56985336 bytes. Allocation counts above come from the VM change and were
  checked again before the last native-only refinement.

### Verification receipt

Both `cargo test --locked --no-fail-fast` and its `--release` counterpart
passed 4652 tests with 30 ignored in each profile. The debug run used a
separate target directory, test debug info disabled and symbols stripped.
Its first run exposed stale generated inventory locations and three harnesses
expecting target/debug/kujo. Regenerating the inventories changed only source
line references and generation dates. Linking the debug executable at the
expected local build path restored those harnesses. The full rerun passed.
Formatting, cargo check, cargo check --tests, release check and strict unsafe
inventory passed. Both cargo run -- test --runtime vm and dual passed 150/150
runnable fixtures with 11 skipped and no dual fallback. The paired comparator
self-test, 68 feature checks and 10 native coverage gates passed.

Executed and measured on macOS Intel only. The remaining four supported
platforms await execution through the new workflow. The no-JIT frontend was
type-checked separately with rustc metadata. No Miri, sanitizer, hardware
counter or Instruments result is claimed. This host lacked the needed
nightly instrumentation and xctrace. Apple sample, allocation counters and
Cranelift listings supplied the local evidence. The raw sample archive is
kept outside source control in accordance with the lab policy.
