# BFS runtime lab

See the [integrated VM measurements and next campaign](NEXT.md).

Run from the repository root with Python 3.10+, Pillow, FFmpeg, ffprobe,
Rust and an installed Arial, Inter or DejaVu Sans font. Python drives
cross-language verification, process measurements and video generation.
All timed searches run in the requested language. The harness requires a
Unix host. CPU pinning uses Linux taskset. On macOS omit --cpu and record
the lack of affinity in any comparison.

```sh
lab=./benchmarks/bfs/run.sh
$lab verify
$lab integrity --scale
$lab profile
$lab baseline --release "$(command -v kujo)"
$lab round --name indexed-access --control /absolute/path/to/preserved/main --samples 5
$lab compare --from 000 --to 001
$lab render --round 001
$lab dashboard
```

Verify the installed release independently before using --release.
The runner builds the current tree with `cargo build --release --locked --bin kujo`
and emits the Rust binary and assembly with
`rustc -C opt-level=3 --emit=asm,link --out-dir OUTPUT native/bfs.rs`.
Use --binary and --native for existing matching executables. Pass absolute
paths. The command changes directory to benchmarks/bfs. For an isolated,
trusted Rattle build of the same source, use --rattle PATH
--rattle-version VERSION. The runner labels this as -O3 unproved.
No compiler download or proof verification occurs. Unavailable competitors
have null results. The data runner is a reduced API surface and must be
verified separately.

Run `python3 -B test_bfs.py` from this directory to check metrics, shared
clock ordering and fixtures. For a small **diagnostic only** run use
`BFS_OUTPUT=/absolute/empty/directory ./run.sh baseline --warm 2 --count 10 --engines vm`.
Use distinct output roots for distinct machines, workloads and pilots.
The default is reports/bfs. Keep it outside version control.

## Evidence and interpretation

The fixture generator checks both pinned SHA-256 digests. A separate deque
implementation checks the path, parents and all dequeues. The source
assembler adds graph literals and a blank vector before timing. Kujo and
Rust both print a full trace before warm-up. The driver checks that output
after the process exits and before admitting its measurement. Fixed queues
use a tail index. Dynamic queues grow with push. Compare like tracks only.
The timer encloses initialization through route length consumption. The
outer process clock includes launch, parsing, warm-up and output.
The integrity command uses a separate rolling checksum variant and three
graphs. Scaling uses the ordinary fixed solver. Verification generates
1,000 seeded graphs in addition to the canonical graph. Profiling runs
separate operation probes and bounded measurement collectors.

A round writes raw streams, process receipts, metadata, comparisons, CSV,
a report, a history chart, a full-resolution PNG and a 14-second shared-clock
replay. A script-level JIT fallback warning can coexist with compiled function
entries. Neither is a measurement of the share of time in native code.
Open reports/bfs/index.html directly. The dashboard embeds local JSON.
Use the two selectors to compare rounds. Browser video controls include
scrubbing. The clock segments expand widely separated finishes and the
paths follow parent edges. Vertex timing is interpolated.

Repeat the same command after interruption. Completed receipts require
matching input, binary and raw output. A finished benchmark cannot be
replaced through the run command. Use render if video encoding failed.
The comparison flags runtime increases over 3 percent for investigation.
A faster median never grants acceptance. Review paired results, existing
gates and regressions before changing review status to accepted or rejected
in benchmark.json and regenerating the dashboard. Keep raw receipts intact.

## Investigating a change

Run these commands from benchmarks/bfs with preserved binaries. The first
command alternates nine process pairs and takes each process's median
across 31 repetitions of the short compound controls. The second runs
three seeded rounds of 500 solves after 100 warm-ups per configuration.
These diagnostics are deliberately separate from the full race.

```sh
python3 -B paired.py /path/to/control /path/to/candidate 31
python3 -B variants.py /path/to/control /path/to/candidate
./run.sh replay --from 000 --to 003
```

The comparison replay uses one clock for both VM medians and the newer
round's Rust median. The dashboard can link it through a relative
`replay_pair` field on the accepted round. Diagnostic RSS is whole-process
peak RSS from a separate instrumented run. The compile field measures
bytecode compilation alone. Neither includes a claim about allocator
retention or native build throughput.

### Track A revision

Round 000 through 003 used `kujo/dynamic-v1.kujo`. It checked queue length
while also maintaining a redundant tail counter and reassigning the first
element. Native Track A had neither redundant operation. Use those samples
only for within-Kujo comparisons with the same revision. The corrected
dynamic source uses only push and a moving head. Reports mark it as
`dynamic_revision: 2`. Comparisons skip dynamic entries across revisions.
The fixed-queue primary race is unchanged. Original generated sources are
preserved with the raw receipts. The short variant suite exercises both.

### Experimental JIT source comparison

Run `python3 -B variants.py --full-jit /path/to/kujo` from this directory.
Three fresh processes per source rotate the execution order. Each checks
the entire canonical traversal and route, performs 1,000 warm-ups and
times 250,000 solves. The fixed control uses nested adjacency lists.
Offsets index a contiguous edge list. Padded rows use four slots per
vertex, suitable only for graphs of degree at most four. All use the
same fixed queue. Results live under reports/bfs/variants/jit-* and
stay separate from the default VM race.

## Experimental LLVM workflow

This is a separate closed-program compiler prototype for trusted local
experiments. The regular VM, interpreter and Cranelift JIT remain unchanged.
The new executable parses ordinary Kujo with the repository lexer and parser
and lowers the admitted AST directly to LLVM IR. The native support file
implements storage, checked operations, the process-local monotonic clock,
string conversion and printing. Traversal, route construction and the entire
batch loop come from the submitted Kujo program. No solver is linked.

With a 64-bit LLVM 23 installation containing clang, llvm-dis, llvm-link,
opt and lli, run the following from the repository root. Use a new directory
for every compilation. The explicit clock grant is mandatory for this tool.

```sh
export LLVM_BIN=/usr/local/opt/llvm/bin
cargo build --release --locked --features experimental-llvm --bin kujo-llvm --bin kujo
cargo test --release --locked --features experimental-llvm --bin kujo-llvm
export KUJO_LLVM="$PWD/target/release/kujo-llvm"
scripts/kujo-llvm.sh --allow-clock 7 example.kujo /tmp/kujo-bitcode
"$LLVM_BIN/lli" /tmp/kujo-bitcode/program.bc
scripts/kujo-llvm.sh --allow-clock 8 example.kujo /tmp/kujo-standalone
/tmp/kujo-standalone/program
```

Only trusted source, build directories and toolchains belong in this
experiment. Unsupported programs stop at compilation with exit 2.
Use ordinary `kujo run` for full semantics. Automatic fallback after native
side effects would risk replaying them. There is no deployment integration.
The compiler is a separate Cargo binary. It supports integer expressions
with checked addition, subtraction and multiplication, Boolean conditions,
integer vectors and rows, indexed reads, integer vector writes, snapshots,
loops, monomorphic nonrecursive functions, and a limited set of builtins.
It has no import, filesystem, network, subprocess, async, cancellation,
exception handling or general dynamic dispatch support. Functions must
precede executable statements. Parameters are read-only. It rejects
unresolved signatures, captures, polymorphism, most shadowing and mixed
collections. Clock values are restricted to elapsed-time subtraction and
string conversion. Error messages and source spans do not have CLI parity.
The experimental type and ownership rules require further review before
any general availability or use with untrusted code.

### Reproduction

Use an empty output root. The VM control is named third to match the
preserved binary from VM round 003. The historical sweep used rustc 1.96.0.
Keep different toolchain versions in distinct output roots and update the
display labels to match the installed toolchains when reproducing.

```sh
export BFS_OUTPUT="$PWD/reports/new-llvm-study"
mkdir "$BFS_OUTPUT"
cp target/release/kujo "$BFS_OUTPUT/third"
rustc -C opt-level=3 benchmarks/bfs/native/bfs.rs -o "$BFS_OUTPUT/bfs"
cd benchmarks/bfs
for level in 0 1 2 3 4 5 6 7 8; do
  python3 -B native_verify.py "$level" || exit 1
done
python3 -B native_verify.py 8 --full
python3 -B native_integrity.py
for level in 1 2 3 4 5 6 7 8; do
  python3 -B native_sweep.py "$level" "$((level-1))" || exit 1
done
```

Do not run Python with assertions disabled. Each step recompiles both
levels, alternates the order of five pairs on each queue, measures Rust
separately, validates complete traces and checksums, renders MP4 and PNG,
and refreshes the local dashboard. Raw sample times and process wall
clocks are under llvm/round-*/raw. Each generated build directory includes
the submitted source identity, compiler hash, command, build duration,
unoptimized IR and verified optimized module. The JIT compiles the module
at launch in lli. This is distinct from Kujo's existing --jit mode.
Level 8 links the module with clang -O2. AOT and JIT may use different
optimization pipelines. Do not attribute the internal timing difference
to startup. The ordinary VM scoreboard stays independent.

For the optional final controls, build a second copy of the compiler in
a disposable worktree, changing only the iteration guard
`let view = if self.level >= 3 {` to `let view = if false {`. Run
`python3 -B native_controls.py /absolute/path/to/second/kujo-llvm` in
benchmarks/bfs. This measures four combinations with and without forced
index inlining and direct snapshot loads, then pairs the original AOT
binary with the preserved VM and Rust. Use
`./native_sanitize.sh /absolute/path/to/validation-8-DIRECTORY` to check
the alias fixture and first graph group outside timing.

### Ownership and allocation follow-up

Use the same LLVM environment and completed output root. Levels 9 and
10 are AOT builds. Both reuse the level 8 frontend. The driver selects
the runtime layout before linking. Each comparison rebuilds its control.
With the current compiler, use a fresh output root to reproduce all steps.

```sh
python3 -B native_verify.py 9
python3 -B native_verify.py 10 --full
./native_sanitize.sh /absolute/path/to/validation-10-DIRECTORY 10
python3 -B native_sweep.py 9 8
python3 -B native_sweep.py 10 9
python3 -B native_integrity.py 10
python3 -B native_final.py --confirm 10
```

The last command runs seven blocks with alternating order. It includes
the unchanged VM, step 8 AOT executable, step 10 AOT executable and Rust.
It checks the original executable hashes and Kujo source, then generates
a VM/AOT/Rust replay and updates the dashboard.
