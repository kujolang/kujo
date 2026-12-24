# Linux utility measurements

**The opt-in [Linux utility package](README.md#linux-utility-package) passed
all three performance gates.** The ordinary release still missed the du
gate. The commands remain experimental. Review the [supported
syntax](README.md#compatibility-boundaries) before using them in a pipeline.

## Results on 2026-12-24 UTC

Revision `af55349a` on x86_64 Ubuntu 26.04 LTS, two virtual CPUs (Intel
Xeon Cascade Lake), 4 GB RAM. The release build used Rust 1.100.1 in a
container capped at 1.6 CPUs and 2,500 MiB, OPENSSL_NO_VENDOR=1,
CARGO_INCREMENTAL=0, LTO off, 32 codegen units, runtime-network and
utility-tools. Each timing run used the host directly, warm caches and
LC_ALL=C. The 2-CPU host was shared. No cold-cache controls were available.

| Tool and reference | Previous | New ordinary release | Package run 1 | Run 1 interval | Paired wins |
|---|---:|---:|---:|---:|---:|
| du vs GNU du 9.7 | 0.175× | 1.179× | 1.645× | 1.413–1.769 | 24/24 |
| awk vs GNU awk 5.3.2 | 0.240× | 2.123× | 3.375× | 3.143–3.527 | 24/24 |
| jq vs jq 1.8.1 | 0.514× | 3.176× | 4.619× | 4.336–4.876 | 24/24 |

Each figure is a geometric mean of median paired reference / Kujo elapsed
time ratios across two workloads, three nonempty sizes, two entry points
and two output destinations. Higher is better. The [gate](../../scripts/utility_gate.kujo)
checks every group and reports a conservative simultaneous interval.
The previous figures come from the [original report at ef89bd5a](https://github.com/kujolang/kujo/blob/ef89bd5a/docs/utilities/RESULTS.md).
Each new run used 1,440 nonempty pairs plus 480 empty-input pairs.
The slowest first-run package ratios were 1.239× for du, 2.615× for awk and 3.239×
for jq. One noisy du summary case (1,000 entries, subcommand to file)
had a per-case interval spanning parity and separate medians of 1.833 ms
and 1.845 ms. The median of paired ratios was 1.239×.

## Repeatability

A second complete run of the same package passed all three gates. The
only individual loss was standalone du summary on 1,000 files to /dev/null.
Its ratio was 0.953 (interval 0.928–1.364), within the 10% regression limit.
In the first run this case scored 1.441. Both runs are reported independently.

| Tool | Run 2 | Run 2 interval | Run 2 wins | Combined | Combined wins |
|---|---:|---:|---:|---:|---:|
| du | 1.576× | 1.293–1.699 | 23/24 | 1.630× | 24/24 |
| awk | 3.200× | 2.935–3.366 | 24/24 | 3.273× | 24/24 |
| jq | 4.389× | 3.994–4.721 | 24/24 | 4.496× | 24/24 |

The combined column is descriptive. For each case take all 40 paired
ratios, sort them and average positions 20 and 21 (one-based). Then take
the geometric mean of those 24 medians per tool. The three slowest
combined ratios were 1.297 for du, 2.668 for awk and 3.274 for jq.
The gates above were evaluated separately on each run.

## Package subcommands to /dev/null, first run

Times include process startup and exit. Values below are milliseconds,
reference / Kujo. Empty du measures an empty directory.

| Workload | Empty | 1 item | 1,000 items | 100,000 items |
|---|---:|---:|---:|---:|
| du summary | 0.655 / 0.496 | 0.643 / 0.433 | 1.733 / 1.203 | 144.248 / 84.323 |
| du full | 0.639 / 0.477 | 0.643 / 0.440 | 2.202 / 1.278 | 195.062 / 113.563 |
| awk filter | 1.304 / 0.468 | 1.312 / 0.423 | 1.635 / 0.469 | 33.139 / 5.303 |
| awk group | 1.313 / 0.469 | 1.295 / 0.430 | 1.687 / 0.579 | 42.975 / 16.096 |
| jq extract | 2.186 / 0.477 | 2.459 / 0.485 | 3.643 / 0.853 | 148.574 / 44.135 |
| jq construct | 2.134 / 0.456 | 2.157 / 0.427 | 4.849 / 0.921 | 268.479 / 50.402 |

| 100,000 items | Kujo p95 ms | Paired ratio (interval) | Items/s | Peak RSS bytes, reference / Kujo |
|---|---:|---:|---:|---:|
| du summary | 103.477 | 1.705 (1.631–1.721) | 1185920 | 2379776 / 1712128 |
| du full | 140.115 | 1.786 (1.656–1.960) | 880565 | 2375680 / 1712128 |
| awk filter | 5.563 | 6.228 (6.157–6.279) | 18858681 | 4616192 / 2695168 |
| awk group | 17.579 | 2.720 (2.541–2.803) | 6212635 | 16609280 / 7245824 |
| jq extract | 48.170 | 3.306 (3.270–3.385) | 2265790 | 3719168 / 5836800 |
| jq construct | 52.672 | 5.332 (5.220–5.378) | 1984038 | 3825664 / 7675904 |

The jq file plans trade memory for speed. Both used more peak RSS on
100,000 objects. Memory figures are separate observations per command
and workload. The bounded file and output buffers do not bound all process
memory.

## Scope and verification

Formatting passed. The ordinary build and the package each passed 99 tests
in the [eight targeted suites](README.md#reproduce-the-checks), including
find and grep, plus 118 comparisons against the three reference programs.
The 109 MiB package also passed standalone and subcommand du → awk → jq
pipelines through symlinks after relocation to a path with spaces. The
benchmark script and inputs are unchanged from the original run.
Warm timings cover the static plans described in the
[quick start](README.md#static-plans). General scripts, large files over the
plan budget, event output and stdin can require VM startup. No speed claim
covers those paths, failure handling, Blood or other platforms.

See the separate [Kujo, Blood and original tools comparison](../../benchmarks/utility-comparison/README.md)
for the 36-case Linux x64 snapshot and interactive charts.
