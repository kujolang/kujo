# Repository search and single-star ignore globs

The search benchmark compares `eb888c5ea57db3588c0c62d7e2519dc37ddf8bb2` and
`53febcb1b081dfa7bcbddc518d0a510a22d564be` on `kujolang/kujo`, branch `codex/native-search`.
Both Kujo entry points use the same search engine.

## Profile and finding

On an Ubuntu runner, Kujo and Blood bgrep 0.1.7 returned the same 154
filenames and 5,100 match records in each control. The ignore-enabled
and `--no-ignore` runs also returned identical records on this corpus.
Two warmups and 11 interleaved warm trials recorded wall-clock medians
in milliseconds. Output went to a regular file.

| Baseline workload | Kujo rg (ms) | Blood bgrep (ms) |
| --- | ---: | ---: |
| Filenames with matches | 4.77 | 2.28 |
| Filenames with matches, --no-ignore | 2.22 | 2.11 |
| Filenames with matches, one thread | 4.99 | 2.66 |
| Match output | 6.01 | 3.05 |
| Match output, --no-ignore | 3.40 | 2.86 |
| Match output, one thread | 6.80 | 3.85 |

A second runner reproduced the separation. Kujo and Blood took
6.35 and 3.00 ms for filenames and 7.34 and 3.80 ms for
match output. On that same runner, the `--no-ignore` gaps were
0.17 and 0.73 ms.
Turning off ignore processing removed most of the observed gap. Routing
both tools through one thread left most of the gap in place. Separate
`strace -f -c` runs produced the syscall counts below. Counts describe
call frequency under tracing, and timing from those invocations was
excluded from the benchmarks.

| System call | Kujo rg filenames | Blood filenames | Kujo rg output | Blood output |
| --- | ---: | ---: | ---: | ---: |
| openat | 195 | 192 | 195 | 192 |
| getdents64 | 28 | 28 | 28 | 28 |
| read | 176 | 171 | 261 | 200 |
| pread64 | 176 | 4 | 176 | 4 |
| statx | 213 | 0 | 213 | 0 |
| newfstatat | 18 | 8 | 18 | 167 |
| futex | 55 | 19 | 108 | 24 |
| clone3 | 5 | 3 | 5 | 3 |
| write | 1 | 6 | 8 | 24 |

Kujo `rg` and Blood opened and enumerated a comparable number of paths.
Kujo issued more metadata and positional read calls. A symbolized Intel macOS profile located repeated regex compilation in
building parent ignore matchers, after expensive per-glob eager DFA
construction had already been removed. Inclusive sample counts add
across threads over separate three-second windows.

| Workload and frame | Prior samples | Current samples |
| --- | ---: | ---: |
| Filenames, gitignore builder | 583 | 337 |
| Output, gitignore builder | 498 | 269 |
| Filenames, single regex builder | 367 | 42 |
| Output, single regex builder | 316 | 29 |

[Baseline profiling run](https://github.com/kujolang/kujo/actions/runs/49068012436) · [Profile replication](https://github.com/kujolang/kujo/actions/runs/49068464354) · [Syscall summaries and raw timings](evidence/repository-glob-profile.json)

## Change and compatibility

| Priority | Finding | Action | Status |
| --- | --- | --- | --- |
| P1 | Subtree searches compile extension-gated expressions even when their parsed tokens are literals around one ordinary star. | Reuse the extension index and compare literal prefix and suffix bytes within the path or basename selected by the existing classifier. | Implemented and verified against the regex reference. |
| Needs more evidence | Kujo and Blood issue different numbers of read and metadata calls. | Retain descriptor-based file-type checks. The current profiles measure call counts with and without ignore rules. | The remaining cost is unassigned to a specific safe optimization. |

The matcher consumes both literal parts before checking whether the star
may span the bytes between them. A separator-sensitive star rejects a
slash in those bytes. The original compiled matcher handles case
folding, recursive patterns outside the existing basename classification,
other glob syntax, and patterns above 4,096 bytes. The size guard keeps
existing regex compilation diagnostics for oversized rules.

In the isolated macOS build, filename and match output medians moved
from 18.81 to 17.63 ms and 20.57 to 19.17 ms. The
`--no-ignore` control moved from 14.71 to 14.70 ms. Separately disabling
eager DFA compilation for the combined regex sets yielded mixed results.
The change applies to the vendored globset that both interfaces use.
The compatibility suites cover path selection and output without altering
public API, configuration, or permission boundaries.

The [search setup and output follow-up](search-setup-output.md) measures lazy ignore setup and direct parallel output.

## Same-runner benchmarks

The Linux qualification runner exposed 4 logical
CPUs on an AMD EPYC 9V74 80-Core Processor. It built both Kujo revisions with locked
Rust 1.96.0 release profiles and compared them with ripgrep 16.0.0,
Blood bgrep 0.1.7, and GNU grep 3.7 in recursive mode. The existing
qualification harness checked results before timing. It used two warmups
and 11 interleaved warm trials with regular-file stdout. Blood had
comparable results on 26 of 26 workloads. Table
entries are wall-clock medians in milliseconds.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 2.81 | 2.74 | 1.65 | 1.61 | 2.06 | 1.19 | 0.80 |
| large-literal | 5.38 | 5.31 | 3.76 | 3.91 | 4.33 | 2.95 | 4.88 |
| large-no-match | 5.04 | 5.07 | 3.54 | 3.61 | 4.02 | 2.93 | 6.54 |
| large-literals | 5.27 | 5.26 | 3.69 | 3.71 | 5.12 | 3.27 | 7.84 |
| large-regex | 5.60 | 5.59 | 3.96 | 4.00 | 4.41 | 3.50 | 2.75 |
| common-count-lines | 9.20 | 9.21 | 7.67 | 7.71 | 15.38 | 6.89 | 8.66 |
| common-output | 89.65 | 89.21 | 88.82 | 89.18 | 96.59 | 80.19 | 89.96 |
| common-prefixed-output | 176.11 | 175.73 | 172.05 | 175.85 | 201.79 | 165.74 | 189.76 |
| standard-input | 5.42 | 5.46 | 3.83 | 3.90 | 4.46 | 3.34 | 4.93 |
| tree-one-thread | 4.79 | 4.80 | 3.51 | 3.52 | 5.47 | 2.62 | 2.32 |
| tree-four-threads | 4.13 | 4.10 | 2.82 | 2.85 | 5.80 | 2.29 | — |
| tree-sparse-one-thread | 12.18 | 12.19 | 10.87 | 10.87 | 11.75 | 9.06 | 9.10 |
| tree-sparse-four-threads | 6.35 | 6.35 | 5.08 | 5.09 | 8.06 | 4.43 | — |
| tree-sparse-line-count | 6.68 | 6.75 | 5.45 | 5.50 | 8.02 | 4.44 | — |
| tree-sparse-file-list | 3.72 | 3.77 | 2.61 | 2.61 | 3.94 | 2.24 | — |
| tree-dense-one-thread | 79.51 | 78.54 | 87.31 | 78.78 | 86.38 | 76.27 | 84.42 |
| tree-dense-four-threads | 74.87 | 75.47 | 73.26 | 74.22 | 75.01 | 72.40 | — |
| repo-fn-output | 7.96 | 7.13 | 6.53 | 5.80 | 9.93 | 3.43 | 11.58 |
| repo-fn-file-list | 6.43 | 5.70 | 5.05 | 4.33 | 9.48 | 2.53 | 2.68 |
| repo-fn-line-count | 6.68 | 5.89 | 5.30 | 4.52 | 9.73 | 2.95 | — |
| kujo-source-tree | 7.06 | 6.47 | 5.65 | 5.09 | 8.18 | 3.42 | — |
| tree-compressed-gzip | 5.49 | 5.59 | 4.09 | 4.11 | 17.12 | 3.41 | — |
| tree-compressed-zstd | 4.96 | 4.97 | 3.48 | 3.53 | 24.08 | 2.30 | — |
| fixed-pattern-file-1000 | 4.15 | 4.05 | 2.78 | 2.81 | 7.50 | 4.83 | 1.69 |
| fixed-pattern-file-10000 | 12.82 | 12.83 | 11.40 | 11.51 | 19.78 | 12.48 | 8.19 |
| source-tree-file-list | 4.59 | 4.56 | 3.34 | 3.33 | 3.91 | 3.05 | 3.05 |

| Selected workload | Prior Kujo rg (ms) | Kujo rg (ms) | Change | Kujo rg / Blood time |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 5.05 | 4.33 | -14.1% | 1.71× |
| repo-fn-output | 6.53 | 5.80 | -11.2% | 1.69× |
| repo-fn-line-count | 5.30 | 4.52 | -14.7% | 1.53× |
| tree-dense-four-threads | 73.26 | 74.22 | +1.3% | 1.03× |

| Command | Lower median than ripgrep | Lower median than Blood bgrep | Lower median than GNU rgrep |
| --- | ---: | ---: | ---: |
| `kujo grep` | 17/26 | 1/26 | 6/17 |
| Kujo `rg` | 26/26 | 2/26 | 9/17 |

| Peak RSS (MiB) | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| common-count-lines | 10.25 | 10.25 | 5.12 | 5.12 | 22.62 | 4.75 |
| repo-fn-output | 12.00 | 11.88 | 6.75 | 6.50 | 8.00 | 6.00 |
| repo-fn-line-count | 11.88 | 11.62 | 6.62 | 6.25 | 7.88 | 5.75 |
| tree-sparse-line-count | 10.00 | 9.88 | 4.75 | 4.88 | 6.38 | 4.75 |
| tree-dense-four-threads | 20.62 | 20.67 | 15.63 | 15.28 | 14.25 | 5.50 |

## Verification and reproduction

- The hosted matrix passed 1,060 pinned-ripgrep differential checks
  in 5 jobs covering linux-arm64, linux-x64, macos-arm64, macos-x64, windows-x64, with 5 capability skips and zero failures.
  Each job also ran the CLI and native API contract suites.
- The isolated Intel macOS engine passed 212 differential cases with one
  filesystem capability skip. The vendored globset passed 352 unit tests
  and five doctests with its locked dependencies.
- An independent review compared 10,880 baseline and candidate query
  combinations across byte paths, path separators, escaped stars, Unicode,
  and all glob set query modes. It identified the oversized-pattern error
  boundary, which the size guard preserves.
- `cargo fmt --check`, `git diff --check`, and
  `python3 -m py_compile scripts/native_search_profile.py` passed.
  ShipCheck passed 12 checks with four warnings.

Reproduce the trace with `python3 scripts/native_search_profile.py`, a
release Kujo `rg` build, the pinned bgrep binary, and an existing output
directory. Run from the same checkout and use the Linux profile workflow
for the exact build and comparator checksum. Rebuild both Kujo revisions
and run the existing `scripts/native_search_verify.py benchmark` harness
with the feature and binary arguments in the raw benchmark evidence.

[Qualification run](https://github.com/kujolang/kujo/actions/runs/49068536389) · [Raw qualification benchmarks](evidence/repository-glob-linux.json) · [Previous round](worker-wake.md)

RunLedger `2026-12-13-gpt-6-profile-bgrep-and-reduce-repository-search-filesystem-overhead-001`.
