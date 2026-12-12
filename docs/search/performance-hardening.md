# Native search performance hardening

The follow-up benchmark measures both optimized Kujo entry points on the
same runner. [Dense parallel output benchmark](parallel-output-benchmark.md)

## Repository and baseline

This pass covers the shared Kujo text search engine and CLI on
`codex/native-search`. The baseline is
`a6f46b947c56d4758f264356bfb777e18c743f2a`. The audited code is
`3a6570709d24fe1335b67e70bc9ab1743af729af`. Its main dependencies are
memchr, aho-corasick, regex-automata, ignore and optional PCRE2. Both CLI
entry points share this engine. The embedded search API uses the full
scanner and keeps its public behavior.

The previous revision passed all five hosted platform jobs. Its existing
Intel Mac development binaries passed 197/197 pinned differential fixtures
with one APFS byte-filename skip before changes. The reference binary is
official ripgrep 16.0.0 at `669cb4c755db20b26c3af3d923c042ae224c7496`.
Its Intel Mac archive was verified against the release SHA-256.
[Previous platform matrix](https://github.com/kujolang/kujo/actions/runs/48904824058)

## Findings and changes

| ID | Priority | Area | Finding and evidence | Action and status |
| --- | --- | --- | --- | --- |
| SEARCH-PERF-1 | P1 | Match selection | Plain output and line counts only need a yes/no selection, but the scanner was computing every match range. | Added an internal selection path. JSON, stats, columns, replacements, color, and match counts still use spans. PCRE2 retains full iteration to preserve matching errors. |
| SEARCH-PERF-2 | P1 | Sparse and literal input | A single literal used an Aho–Corasick dictionary. The prefix prefilter gave up on the rest of a read chunk after its first candidate. | Use memmem for one literal and reuse the prefix prefilter after eight consecutive missed records. Offsets and line counts remain based on the skipped bytes. Multiple literals still use the dictionary. |
| SEARCH-PERF-3 | P1 | Dense parallel output | Once a worker spool moved to disk, small writes went straight to a file. | Coalesce fragments in a 16 KiB buffer per active worker. Flush failures still fail the file. Added a serial-versus-parallel output contract that forces rollover. |
| SEARCH-PERF-4 | P2 | Path and traversal setup | Default path rendering allocated per prefixed record. Searches without type or glob flags built unused selection tables and repeated a root stat. | Borrow the original path bytes when possible and retain the walk library's empty defaults when no filters are requested. |
| SEARCH-PERF-5 | P2 | Measurement | Redirecting to the null device can let grep avoid output work. Common output alone missed path rendering and spool costs. | Validate bytes before timing and write to a regular file on each trial. Added prefixed, dense recursive, and count workloads, plus optional before builds and GNU rgrep. |

The changes affect `src/search/{scan,command,walk}.rs`,
`tests/search_cli_contracts.rs` and the existing verification harness.
There are no new runtime dependencies. File formats, public APIs, JSON
schemas, configuration and environment variables are unchanged.

## Scope coverage

| Hardening phases | Coverage |
| --- | --- |
| 0–1 Repository and baseline | Inspected the search commands, scanner, walker, printer, context, verification scripts and release workflow. Recorded the clean starting revision and baseline differential verification. |
| 2–4 Complexity, runtime and memory | Reviewed line and span work, path allocations and worker spool writes. Left multiline buffering and regex engine selection intact. The optional output writer adds 16 KiB per active worker. |
| 5–6 Agent context and output | JSON Lines keeps full match spans, and unstructured output stays compatible. The benchmark saves raw evidence and emits a concise receipt. No prompts, MCP schemas or model contexts are loaded on this path. |
| 7–9 Failures, security and concurrency | Reviewed scanner error propagation, file open boundaries and spool cleanup. A failed buffer flush is a search error. File order and result grouping stay with the existing batching model. Process supervision, authority checks and network behavior were outside this performance change. |
| 10–11 Contracts and dependencies | Retained CLI and native API contracts, reused the existing memchr and ignore dependencies, and preserved explicit type/glob behavior. |
| 12–14 Tests, CI and docs | Added focused coordinate and spool regressions. The pinned differential gate remains mandatory. Benchmark timings are recorded as evidence without a noisy wall-clock pass threshold. |
| 15–16 Developer experience and dead weight | Reproduction uses one benchmark command and self-describing JSON. No components were removed. Broader language-runtime, persistence and ecosystem audits are outside this search performance pass. |

## Verification and comparison method

GNU `grep -r` is the `rgrep` comparator. GNU grep has no four-worker mode
or Git-ignore engine, so the harness uses matching exclusions for the
single-threaded synthetic tree and leaves GNU grep out of incomparable
rows. Output validation compares exact bytes, stderr and exit status.
Recursive output ordering is compared as a multiset of complete records.
Timed trials verify exit status and output size. They write to a regular
file without an fsync and alternate the tool order in a seeded sequence.
All measurements are warm-cache.

On a system with the three executables available:

```sh
python3 scripts/native_search_verify.py benchmark \
  --upstream /path/to/ripgrep-16.0.0/rg \
  --kujo-rg /path/to/kujo/target/release/rg \
  --rgrep /path/to/gnu/grep \
  --before-rg /path/to/unchanged/kujo-rg \
  --repeat 13 --warmup 3 \
  --report /tmp/native-search-hardening.json
```

Supply `--kujo /path/to/kujo` and `--before-kujo` to include the full
built-in executable. Development build and runtime initialization costs
are distinct from standalone release performance. The current native
matrix measures the optimized standalone on Linux x86-64.
[Current qualification run](https://github.com/kujolang/kujo/actions/runs/48991039354)

## Security and remaining work

This pass changes neither path authorization nor helper process ownership.
The space used by large multi-file output can still grow on disk. Multiline
buffering and helper backpressure retain their documented limits. These
are separate from this implementation. No cross-repository change is
required.

## Measured results

### Installed-command comparison on Linux x86-64

These are medians in milliseconds on the AMD EPYC 9V74 GitHub runner,
using the optimized Kujo standalone, the pinned release build of ripgrep,
and GNU grep 3.7 in recursive mode. All 15 scenarios passed the output
check. The run used five measured repetitions after one warmup.

| Workload | Kujo rg | ripgrep | rgrep |
| --- | ---: | ---: | ---: |
| startup | 1.60 | 2.05 | 0.81 |
| large-literal | 4.68 | 4.40 | 5.30 |
| large-no-match | 4.18 | 4.22 | 7.03 |
| large-literals | 4.50 | 5.14 | 7.89 |
| large-regex | 4.45 | 4.42 | 2.81 |
| common-count-lines | 12.15 | 15.73 | 9.01 |
| common-output | 87.59 | 96.27 | 83.08 |
| common-prefixed-output | 179.16 | 209.11 | 188.64 |
| standard-input | 4.44 | 4.66 | 5.24 |
| tree-one-thread | 3.82 | 5.37 | 2.34 |
| tree-four-threads | 4.25 | 5.66 | — |
| tree-dense-one-thread | 75.41 | 80.53 | 77.38 |
| tree-dense-four-threads | 76.66 | 67.74 | — |
| kujo-source-tree | 8.10 | 8.30 | — |
| source-tree-file-list | 3.80 | 3.89 | 3.02 |

Kujo led ripgrep on startup, plain dense output and the serial recursive
workloads in this run. GNU rgrep led on startup, the tested regex count,
and the sparse recursive tree. Ripgrep led the four-thread dense tree,
where Kujo's parallel spool still costs time before ordered output.
Median peak RSS for plain dense output was 4.88 MiB for Kujo, 22.75 MiB
for ripgrep and 1.88 MiB for rgrep. Kujo's four-thread dense tree used
5.75 MiB versus ripgrep's 14.25 MiB.
The built-in `kujo grep` command was verified for behavior in CI.
A complete optimized local build hit ENOSPC, so there is no built-in
speed row in this pass.
[Raw Linux samples](evidence/performance-hardening-linux.json) · [Hosted artifact](https://github.com/kujolang/kujo/actions/runs/48991039354/artifacts/16623319225)

### Controlled engine before and after on Intel macOS

The two local search executables were built from the baseline and audited
search sources with identical pinned dependencies, Rust 1.96.0, release
optimization, and thin LTO. They include the real regular-file opener and
exclude the rest of the Kujo runtime. Thirteen warm-cache trials followed
three warmups. Its GNU comparator was grep 3.12, built under a temporary
prefix from the checksum-verified GNU release archive. The shared
workstation had substantial background load.
Use these samples for controlled before-and-after evidence.

| Workload | Before ms | After ms | Change in median time |
| --- | ---: | ---: | ---: |
| startup | 18.19 | 15.00 | -17.5% |
| large-literal | 31.43 | 28.43 | -9.5% |
| large-no-match | 32.70 | 29.81 | -8.9% |
| large-literals | 32.06 | 28.10 | -12.4% |
| large-regex | 33.10 | 29.78 | -10.1% |
| common-count-lines | 89.52 | 49.32 | -44.9% |
| common-output | 502.97 | 447.75 | -11.0% |
| common-prefixed-output | 1046.87 | 1059.26 | +1.2% |
| standard-input | 14.35 | 12.08 | -15.8% |
| tree-one-thread | 18.68 | 17.68 | -5.3% |
| tree-four-threads | 17.03 | 16.41 | -3.6% |
| tree-dense-one-thread | 194.03 | 108.80 | -43.9% |
| tree-dense-four-threads | 3526.95 | 281.72 | -92.0% |
| kujo-source-tree | 38.49 | 38.11 | -1.0% |
| source-tree-file-list | 22.57 | 23.97 | +6.2% |

The largest improvements were the dense parallel spool and dense line
counts. The small changes in prefixed output and source-tree file listing
are inconclusive on this host because the sample distributions overlap.
Raw samples include CPU and RSS measurements, with local directory paths
replaced by placeholders. The Linux and Mac timing tables use different
hosts and tool builds.
[Raw macOS samples](evidence/performance-hardening-macos-ab.json)

## Verification receipt

- Before changes, the Mac development pair passed 197 pinned cases with
  one APFS namespace skip. After changes the isolated CLI probe passed the
  same 197. Scoped unit tests passed 38/38.
- Independent review matched stdout, stderr and exit status across 40
  baseline/candidate cases covering chunk boundaries, regex errors,
  explicit limits, stats, and output modes.
- Hosted build, Rust CLI and native API contracts, and strict
  `scripts/native_search_verify.py differential` passed on all five
  platforms, including the spool rollover regression. Linux passed 199
  cases per architecture, macOS passed 197 per architecture with one
  APFS skip each, and Windows passed 193 with three capability skips.
  Combined, 985 differential cases passed and none failed.
- `python3 -m py_compile scripts/native_search_verify.py` and
  `git diff --check` passed. ShipCheck passed 12 checks with four warnings. No cold-cache, allocation-count, or model-context
  savings are claimed.
