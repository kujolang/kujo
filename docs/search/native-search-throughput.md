# Native search throughput hardening

The next benchmark measures direct search from parallel traversal workers.
[Parallel sparse-tree search](sparse-tree-benchmark.md)

The compressed search and parallel record follow-up measures both Kujo
commands against Blood bgrep, ripgrep and GNU rgrep on one Linux runner.
[Head-to-head benchmarks](bgrep-head-to-head.md)

## Hot paths

- The prior worker path passed output through a 16 KiB buffer before copying it to the memory spool. Workers now append directly to the spool until its spill limit. The disk path keeps buffered writes. A spill is verified byte-for-byte against serial output.
- Plain filename and numeric prefixes now reuse a per-file buffer. Filename bytes are copied once and inline integers use the already locked itoa dependency. Color and hyperlink formatting retain their previous behavior.
- Count-only searches can use the scanner's existing selected-line totals directly. Ordinary searches with no context window or match limit bypass queue bookkeeping.
The packed multi-literal experiment failed the performance check. Its Linux trial
put the standalone at 5.75 ms versus its 4.84 ms baseline on the large
multi-literal count. The built-in went from 6.42 to 7.26 ms. A separate 11-trial Intel macOS probe measured 25.91 ms for the previous
matcher, 30.38 ms for the packed experiment, and 25.52 ms after restoring
the previous matcher. [Rejected experiment CI](https://github.com/kujolang/kujo/actions/runs/49004067274)

The Intel macOS probes provided separate diagnostic evidence. A process sample
showed memory copying in the previous worker path. On a sparse tree of 1,280
short files in 64 directories with 32 matching files, the experimental build
took 85.04 ms at four threads versus 86.53 ms for baseline Kujo and 50.78 ms for
pinned ripgrep, after verifying equivalent output. That probe measures traversal
and file opening together.

## Same-runner measurements

On an Intel Xeon Platinum 8573C Linux x86-64 runner, CI compared two locked release builds of each Kujo command. The baseline is `e1e751ec1301c0b725950c1d7ca7f2cf826a0e6f` and the candidate is `400aba0eb7e7a1864c87d4dfb9a686cf5ab8da79`. Both use Rust 1.96.0 and `runtime-network,search-rg,search-pcre2` with separate Cargo target directories. The other tools are pinned ripgrep 16.0.0 with PCRE2 and GNU grep 3.7 in recursive mode.

All 15 workloads passed output, stderr and exit-status comparisons before timing. Each median uses 11 interleaved warm-cache trials after two warmups. The benchmark writes stdout to a regular file and measures peak RSS in separate GNU time trials. GNU grep has no equivalent for the parallel and ignore-aware cases marked with a dash.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | ripgrep | rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 2.29 | 2.32 | 1.35 | 1.35 | 1.85 | 0.66 |
| large-literal | 5.80 | 5.81 | 4.64 | 4.62 | 4.08 | 5.97 |
| large-no-match | 5.37 | 5.38 | 4.21 | 4.25 | 3.71 | 8.49 |
| large-literals | 5.53 | 5.52 | 4.37 | 4.44 | 5.31 | 8.80 |
| large-regex | 6.11 | 6.14 | 4.83 | 4.88 | 4.23 | 2.68 |
| common-count-lines | 12.42 | 10.82 | 11.29 | 9.39 | 17.78 | 10.24 |
| common-output | 88.92 | 87.83 | 87.20 | 86.75 | 94.72 | 87.23 |
| common-prefixed-output | 185.93 | 170.97 | 181.87 | 171.90 | 191.16 | 189.80 |
| standard-input | 5.77 | 5.92 | 4.59 | 4.60 | 4.59 | 6.00 |
| tree-one-thread | 4.17 | 4.06 | 3.03 | 3.05 | 3.74 | 1.70 |
| tree-four-threads | 5.62 | 5.54 | 4.40 | 4.29 | 5.40 | — |
| tree-dense-one-thread | 82.29 | 77.49 | 80.61 | 76.92 | 83.43 | 83.15 |
| tree-dense-four-threads | 76.16 | 74.29 | 74.35 | 73.03 | 74.68 | — |
| kujo-source-tree | 8.94 | 8.95 | 7.77 | 7.78 | 7.94 | — |
| source-tree-file-list | 4.31 | 4.41 | 3.23 | 3.26 | 3.30 | 2.60 |

The standalone line count fell from 11.29 ms to 9.39 ms. It used 47.2%
less time than ripgrep and 8.3% less than GNU rgrep. The built-in took
10.82 ms, down 12.9% from its previous build. Plain prefixed output
fell by 8.0% for the built-in and 5.5% for the standalone. Both used
about 10% less time than ripgrep on this workload.

In the dense four-thread tree, the optimized entry points recorded
74.29 ms and 73.03 ms versus 74.68 ms for ripgrep. Sample ranges
overlapped, so the difference is small enough to treat as near parity on
this runner. The standalone used 15.40 MiB peak RSS versus 16.25 MiB
before this change and 14.25 MiB for ripgrep. The built-in used 23.05 MiB.
GNU rgrep led the tested regex count and one-thread sparse tree.

## Verification

The final source passed CLI and native API contracts on the five-platform
matrix, plus 995 differential cases against pinned ripgrep with five
capability skips and zero failures. The isolated Intel macOS engine also
passed 40 search unit tests and 199 differential cases. ShipCheck passed
12 checks with four warnings.

## Reproduction

Build the candidate and baseline with the locked release flags in the workflow.
Run the differential check before timing. The full command line and each
recorded trial are preserved in the raw JSON. [Qualification workflow](../../.github/workflows/native-search-qualification.yml) · [Raw Linux samples](evidence/native-search-throughput-linux.json)

```sh
python3 scripts/native_search_verify.py benchmark \
  --upstream /path/to/ripgrep/rg \
  --kujo /path/to/candidate/kujo --kujo-rg /path/to/candidate/rg \
  --before-kujo /path/to/baseline/kujo --before-rg /path/to/baseline/rg \
  --rgrep /usr/bin/grep --repeat 11 --warmup 2 \
  --report /tmp/native-search-throughput.json
```

[Final qualification run](https://github.com/kujolang/kujo/actions/runs/49006219469) · [Hosted benchmark artifact](https://github.com/kujolang/kujo/actions/runs/49006219469/artifacts/16631406666)
