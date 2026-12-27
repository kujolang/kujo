# Uncached Kujo grep on Rig, 2026-12-27

Kujo finished both searches under 46 ms on average. It missed the goal of
taking at least 20% less time than both rawgrep modes in every series.
For these workloads the latest directory sharing change also gave no
repeatable improvement over the previous build on two vCPUs.

## Results

Each cell gives mean (median) elapsed milliseconds over 240 timed
processes per query. [All 2,400 timings](evidence/grep-rig.csv) include
the additional Kujo comparison builds described below.

| Tool | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Kujo v1.11.0 published | 45.30 (41.58) | 281.86 (278.60) |
| Kujo d7e7143e, cache and watcher off | 38.46 (35.15) | 37.91 (34.83) |
| rawgrep 0.3.1 default | 8.82 (8.05) | 8.61 (7.92) |
| rawgrep 0.3.1 --no-cache | 24.12 (22.33) | 28.15 (26.16) |

Kujo cut mean time from v1.11.0 by 15.1% and 86.6%. The published
release differs in build settings. Kujo won 0 and 14 of 240 paired
rounds against rawgrep --no-cache and none against default rawgrep.
The pooled 20% targets against the faster mode were 7.06 and 6.89 ms.

| Series | Additional build | Additional mean TODO / regex | Candidate mean TODO / regex |
| --- | --- | ---: | ---: |
| 1 | 36e7818b | 39.09 / 38.61 | 39.54 / 38.76 |
| 2 | 36e7818b | 37.97 / 36.48 | 38.84 / 36.74 |
| 3 | 19764b43 | 38.76 / 37.51 | 37.01 / 38.24 |

The harness labels the additional build `main`. The CSV uses its actual
commit because both are earlier performance branch builds. The
[earlier main comparison](rawgrep-comparison.md) used a different host.

## Conditions and checks

Rig Launch, KVM, two Intel Xeon Cascade Lake vCPUs, 4 GB RAM, Linux
7.0.0-48-generic x86-64. The machine was shared. Rig reported around 9%
CPU before testing. The visible cgroups had no CPU quota and reported
zero throttling before and after all series. CPU steal advanced by at
most one tick per series. This cannot exclude hypervisor contention.

Each series used an isolated read-only ext4 loop mount containing the
same 6,255 Linux drivers/net files. The unprivileged benchmark account
could read the fixture loop device. File hashes were checked before
timing, so the OS page cache was warm. Each series started with a new
home directory. Default rawgrep could reuse its cache within the series.
All tools matched 1,015 and 645 numbered lines including duplicates.

Follow the [release build and harness instructions](grep-shared-listings.md)
at 3bae9b90. Use `19764b43` in place of final8 for the third series.
The harness removes Kujo cache and watcher variables, passes `-n`,
discards timed stdout, warms up five times and balances process order
over 80 rounds per series. All three performance gates exited 1.

## Where to look next

Separate traces after timing showed two failed openat2 probes per query
and the regular file validation fallback on this kernel. Kujo issued
6,259 fstat calls and 6,364–6,369 openat calls. Across four separate
rawgrep traces covering both modes and patterns, openat counts ranged
from 38 to 41 with direct access to the fixture device. This difference
matters when comparing a filesystem walker with a raw filesystem reader.
Tracing perturbs execution and cannot assign wall time to individual calls.

The [worker profile](evidence/grep-rig-reads.csv) shows 13,347 pread64
calls per Kujo search including 6,255 EOF checks. The two workers read
about 76 MB each on TODO and 80 / 72 MB on regex. Repeated bytes totaled
only 49,185 per query. Measure the cost of EOF checks on the fallback
path before changing scheduling again. Preserve live growth detection,
regular file validation and symlink handling.
