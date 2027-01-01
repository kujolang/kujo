# Native utility streaming and sorting | 2027-01-01

## Repository and baseline

Kujo (`kujolang/kujo`) on `codex/runtime-foundations-tiny`.
Starting SHA `af8b847659abb712b3629e4d36a77f5643779032`.
Ending code SHA `8ecc69a4ba3379812c2f6921cd651551f38f5e76`.

This pass follows the [previous throughput audit](native-utility-throughput.md).
It targets the installed Rust implementations of sort, uniq, head, tail,
base64 and hexdump. The review traced CLI option parsing, buffered streams,
capability gates, spill files, tests and CI. Language syntax, the separate
Tiny Builds compiler, provider integrations and other repositories were
outside scope. Existing memchr, tempfile and base64 dependencies suffice.

The starting tree was clean. Formatting and the isolated release unit
test passed before edits. The same utility sources had passed the full
matrix before the prior report commit. Baseline probes found high cost
in comparisons, temporary file writes and per-record allocation. An
exploratory large uniq output run was stopped for excessive duration.
Both revisions then used identical smaller file-output fixtures with
4096 output records each. No failed output assertions were discarded.

## Findings and changes

All findings are high confidence from code inspection, paired timings
and exact output checks. Paths below are relative to `src/tiny/`.
Regression cases are in `tests/tiny_cli.rs`.

| ID | Priority | Area | Finding | Evidence | Action | Status |
|---|---|---|---|---|---|---|
| 1 | P1 | Sort keys | Each comparison rescanned flags and walked long fields byte by byte | 65536 shuffled records with 128-byte prefixes | Parse global and key modes once in order.rs. Use memchr for explicit delimiters. Test multiple keys and missing fields | Fixed |
| 2 | P1 | External sort | Every merge allocated new rows and the final pass parsed already sorted records | Forced 512 KiB runs | Reuse two record buffers and copy the final run directly when deduplication is off. Test stable ordering and unique reverse keys across NUL-delimited spills | Fixed |
| 3 | P1 | File output | Both commands wrote each payload and separator directly to a temporary file | 4096 short output records required thousands of small writes | Buffer staged output and propagate flush errors before opening the destination. Test in-place sort and uniq and preservation after a missing input | Fixed |
| 4 | P1 | Head and tail | Retaining five lines still allocated a vector per input line | Million-line stream | In lines.rs reuse one scratch row and store a byte deque plus lengths. Test wraparound, NUL, incomplete final lines and the record limit | Fixed |
| 5 | P1 | Base64 | Repeated option checks and per-block output allocation | 8 MiB decoded payload | In inspect.rs hoist decoder settings, bulk-copy contiguous input and reuse output capacity. Test wrapped and filtered input over several blocks | Fixed |
| 6 | P1 | Hexdump | Building a new vector for every 16 bytes made even suppressed duplicate rows expensive | 524288 identical blocks | In inspect.rs use fixed current and previous blocks. Test cross-file reads, duplicate suppression, skip, limit and a short final block | Fixed |

## Performance and efficiency

The [benchmark](../../benchmarks/utility-comparison/throughput.mjs)
now covers 16 workloads. Every run checks stdout, stderr and status.
The two file-output cases also compare the entire new file after removing
the previous fixture output. Each revision passed the complete set.
For the eight new cases a local wrapper alternated the order of the two
executables on each repetition to reduce host-load bias. It discarded one
warmup per executable and measured five runs each.

Local macOS release drivers used the same utility parser and dispatch
with buffered stdout. They exclude top-level workflow discovery.
Times below include launch and output capture. They are medians in
milliseconds with the observed range. The host was under variable load.
For example, the first unpaired decode comparison was inconclusive
(209.8 versus 227.5 ms). The paired comparison below used identical
inputs for both executables within each repetition.

| Workload | Before | After | Speedup | Verified bytes |
|---|---:|---:|---:|---:|
| sort -t: -k2,2 | 1354.1 (1140.1–1525.4) | 800.5 (683.9–878.2) | 1.69× | 8847360 |
| sort -S512K | 2914.2 (2698.0–3579.2) | 1992.2 (1726.4–2870.9) | 1.46× | 8847360 |
| sort -o | 253.7 (228.9–393.3) | 51.8 (46.8–53.4) | 4.90× | 552960 |
| uniq file output | 201.9 (199.1–301.0) | 19.5 (18.1–20.4) | 10.35× | 8192 |
| tail -n5 | 415.5 (382.4–445.0) | 114.5 (110.8–165.9) | 3.63× | 10 |
| head -n-5 | 487.5 (387.5–615.1) | 156.1 (146.9–187.2) | 3.12× | 1999990 |
| base64 -d | 213.5 (212.1–250.0) | 106.6 (70.1–116.7) | 2.00× | 8388608 |
| hexdump -C repeated blocks | 716.2 (612.7–860.7) | 41.8 (38.7–42.8) | 17.13× | 90 |

The driver grew from 2589248 to 2590368 bytes. Merge I/O now uses
64 KiB per reader and writer. Line windows keep a shared byte queue
and the same 32-byte budget charge per retained record. A reusable
scratch buffer can retain the capacity of the largest encountered row.
Peak RSS, build time and whole-CLI latency were not measured.

## Safety, compatibility and operating guidance

- File permission checks and private temporary files remain in place.
  Input and staged writes finish before destination creation. Explicit
  output still overwrites by design. A failure during the final copy
  can leave partial output. This operation has no atomic replacement
  guarantee.
- Ordering precedence, tie handling, record delimiters, filtering,
  exit codes, binary output and error propagation remain part of the
  contract. Interrupted hexdump reads retry. Existing 8 MiB record,
  64 MiB window and -S limits remain. No shared mutable state, workers,
  subprocesses or persistent caches were added to the runtime.
- No changes to public APIs, schemas, formats, configuration, environment
  variables, dependencies, machine messages or release scope. No migration
  is required. The previous benchmark cases remain available.
- Agent-facing help points to the [utility reference](../utilities/RUNTIME_TOOLS.md).
  Benchmark output is one compact JSON line per case. Fixture bytes stay
  local. No new registrations, prompt copies, model calls, replay data or
  retry behavior apply. Token usage was not measured.
- The existing matrix exercises the new CLI tests. Keep timing opt-in.
  Update workload definitions and expected bytes together when inputs
  intentionally change, and retain the previous report for comparison.

## Cross-repository follow-ups and remaining work

No sibling changes required. No open confirmed P0–P3 issues in these
fixes. Platform-wide timing claims and nonrepeating hexdump workloads
need separate measurements. No clock-based CI threshold is justified.

## Verification receipt

The following local checks passed. The ignored release driver was built
with `cargo build --offline --release -q`. The starting binary was reused
from the previous audit, whose ending code differs from this starting
commit only by the report. Temporary scripts and binaries stayed local.

```sh
cargo fmt --check
git diff --check af8b8476..HEAD
bash target/hardening/run.sh order2
bash target/hardening/run.sh stream2
(cd target/hardening && cargo test --release --offline -q)
node target/hardening/stream.mjs target/hardening/perf1
node target/hardening/stream.mjs target/hardening/stream2
(cd target/hardening && node ordercheck.cjs)
(cd target/hardening && node streamcheck.cjs)
(cd target/hardening && node pair.mjs ./perf1 ./stream2)
```

The benchmark script used above is checked in as
`benchmarks/utility-comparison/throughput.mjs`. Pass each built Kujo
executable to that script for full CLI measurements. The local differential
checks matched 12 combinations of sort modes in memory and with 1 KiB
spills, plus 11 streaming and binary combinations.

The [baseline](https://github.com/kujolang/kujo/actions/runs/53100996046)
and [ending code](https://github.com/kujolang/kujo/actions/runs/53102068763)
workflows passed all six jobs. The [artifact guard](https://github.com/kujolang/kujo/actions/runs/53102068653)
passed. Linux x64 and arm64, macOS Intel and arm64, and Windows x64
passed this targeted suite.

```sh
cargo test --locked --test runtime_foundations --test stdlib_reference_contract --test serious_scripting --test tiny_cli
```

Linux x64 passed the following additional checks with the workflow's
pinned fixtures. Both runtime modes passed 150 runnable fixtures and
skipped 11. The full suite reported 3625 passes excluding the earlier
targeted invocation.

```sh
cargo fmt --check
cargo check --locked
cargo run --locked -- test --runtime vm
cargo run --locked -- test --runtime dual
cargo test --locked --no-fail-fast
```

The separate Tiny Builds job passed both commands.

```sh
bash benchmarks/tiny-builds/check-builds.sh
node benchmarks/tiny-builds/verify-results.mjs
```

The follow-up commit contains only this audit.
