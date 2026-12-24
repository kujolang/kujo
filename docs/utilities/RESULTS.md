# Linux utility measurements

**Experimental.** Each tool missed the performance target. All three used
more memory than their reference in the one-record subcommand runs. Use
the [compatibility table](README.md#compatibility-boundaries) before opting in.

## Environment and correctness

On 2026-12-24 UTC, revision `57a1dd90` passed formatting, 97 tests in the
[eight targeted release suites](README.md#reproduce-the-checks) and 94
comparisons with GNU du 9.7, GNU awk 5.3.2 and jq 1.8.1. Both entry points
passed the previously failing `du --exclude=.hidden -sb tree` case. A PATH
directory containing spaces held symlinks to the three release launchers.
Piping a one-byte file's apparent size through awk and jq returned 3 after
adding 2. These tests cover a subset of each reference's behavior.

The host ran Ubuntu 26.04 LTS on two x86_64 virtual CPUs (Intel Xeon
Cascade Lake) with 4 GB of memory. The build used Rust 1.100.1, a 2,500 MiB
container limit, 1.6 CPUs, OPENSSL_NO_VENDOR=1, CARGO_INCREMENTAL=0 and the
release overrides in the reproduction commands. Measurements ran directly
on the host under LC_ALL=C. The machine was shared and caches were warm.
There was no controlled cold-cache run.

## Subcommand measurements

These rows use /dev/null. Times are milliseconds from process launch through
exit. The first two columns show median reference / Kujo time. A single
record includes startup and some work. The 100,000-item rows below include
the median of paired reference/Kujo ratios and its order-statistic interval.
Above 1 favors Kujo. RSS is a separate peak reading in bytes.

| Workload | 1 item | 1,000 items |
|---|---:|---:|
| du summary | 0.792 / 5.014 | 1.899 / 6.890 |
| du full | 0.744 / 4.735 | 2.645 / 38.491 |
| awk filter | 1.512 / 10.186 | 1.826 / 10.245 |
| awk group | 1.598 / 11.161 | 1.799 / 10.603 |
| jq extract | 2.373 / 7.712 | 3.743 / 8.951 |
| jq construct | 2.306 / 7.296 | 4.977 / 9.435 |

| 100,000 items | Reference / Kujo | Kujo p95 | Ratio (interval) | Items/s | Reference / Kujo RSS |
|---|---:|---:|---:|---:|---:|
| du summary | 146.360 / 230.531 | 245.856 | 0.645 (0.631–0.662) | 433781 | 2314240 / 14557184 |
| du full | 199.393 / 2647.817 | 2815.045 | 0.075 (0.073–0.077) | 37766 | 2379776 / 14458880 |
| awk filter | 33.193 / 43.952 | 45.408 | 0.756 (0.743–0.761) | 2275221 | 4497408 / 16871424 |
| awk group | 42.176 / 89.845 | 95.090 | 0.470 (0.460–0.478) | 1113030 | 16547840 / 48525312 |
| jq extract | 143.448 / 166.301 | 172.809 | 0.864 (0.853–0.875) | 601318 | 3760128 / 16609280 |
| jq construct | 264.535 / 204.013 | 208.548 | 1.308 (1.284–1.320) | 490165 | 3719168 / 16613376 |

## Decision and follow-up

Across 24 cases per tool (two workloads, three nonempty sizes, two entry
points and two sinks), the geometric means of the rounded paired ratios
were 0.175 for du, 0.240 for awk and 0.514 for jq. Each case used 20 pairs.
Only construction of 100,000 JSON objects won, with ratios of 1.308 and
1.313 for subcommand and standalone output to /dev/null, dropping to 1.053
and 1.076 for regular file output. No tool met the 1.2 target.

A separate run with size argument `0` measured an empty directory or
empty input. Reference / Kujo medians in ms were 0.637 / 4.446 for du
summary, 1.540 / 10.200 for awk filter and 2.258 / 7.053 for jq extract.
Failures were checked for correctness only. Pipe throughput, failure timing,
Blood comparisons and full cross-platform qualification remain open.

- [x] Batch single-link leaf metadata in summary mode. The 100,000-item
  Kujo median fell from 722.713 ms at `66ce9678` to 230.531 ms.
- [ ] Profile per-entry rendering in du full output, grouped awk memory
  and VM startup before recommending short-lived invocations.
- [ ] Repeat [the full procedure](README.md#reproduce-the-checks) after
  changes, retaining pairs.csv and summary.csv for each revision.
