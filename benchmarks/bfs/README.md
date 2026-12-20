# BFS runtime lab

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
