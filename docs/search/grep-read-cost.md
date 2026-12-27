# Where uncached grep spends its time

**Data reads were the largest individual cost on both searches.**
The hot call is [rustix::io::pread](../../src/search/input.rs#L367).
[The walker](../../src/search/walk.rs#L512) opens and validates a leaf,
then [scan_input](../../src/search/input.rs#L167) fills the first buffer
before the required-literal filter can reject it. A file with no matches
still contributes all its bytes. Later refills use the same read function.

This measures d8ec7159 after [reverting the larger refill experiment](grep-refills.md).
The full binary is final4, SHA-256
`37221f9e339ddcd8b076eb6595dd16daa55411769a94407b6cf4b59b35cffbc8`.
Rig Launch still required authentication. These are warm OS page cache
measurements in an eight-vCPU, 4 GiB Ubuntu 24.04 guest on a
[throttled Intel Mac](evidence/grep-cost-host.csv). No Kujo cache or watcher.
Every run used a new process, with stdout to /dev/null during timing.
The ext4 loop fixture contains 6,255 Linux 7.3 drivers/net C and header
files totaling 151,880,057 bytes. Rawgrep 0.3.1 can read the fixture
device directly. The two searches returned 1,015 and 645 numbered records.

## What happens when the search stops earlier?

[39 rounds](evidence/grep-cost-stages.csv) after four warmups rotated 13 cases
and alternated which query ran first. Each row below is a separate process
including startup. Wall time is the median in ms. The parent measured
CLOCK_MONOTONIC around fork through wait4. User and system CPU in the CSV
are summed across threads. These rows are cumulative controls, so do not
add them. Only complete searches qualify for a head-to-head comparison.

| Work done | TODO | `[A-Z]+_SUSPEND` |
|---|---:|---:|
| Walk and select eligible leaves | 12.81 | 13.93 |
| Also open, validate, close | 19.79 | 20.89 |
| Read one byte per file | 24.53 | 24.66 |
| Read up to 4 KiB per file, 21.50 MB total | 25.96 | 27.61 |
| Read up to 16 KiB per file, 59.64 MB total | 29.16 | 29.45 |
| Read all 151.88 MB to known fixture lengths | 41.40 | 41.82 |
| Read through EOF | 42.16 | 43.84 |
| Normal reader and prefilter, drain candidates | 43.47 | 44.44 |
| Complete instrumented search | 46.60 | 47.12 |
| Uninstrumented search-only build | 46.16 | 46.49 |
| Full Kujo release build | 45.21 | 46.18 |
| rawgrep default | 24.55 | 24.83 |
| rawgrep --no-cache | 43.49 | 49.14 |

Controls used an optimized temporary Rust search driver with the same
walker, rules, verified file opens and positional reads. After validation
the read-only controls used one reusable 262,147-byte buffer per worker.
Each asserted its expected prefix or complete length. All visited 6,255
files. Only the fixed-fixture length control stopped before a live EOF
check on complete files. Production still checks EOF. Full driver output
matched the static binary byte-for-byte after sorting. The normal reader
processed 155,405,564 / 153,400,706 bytes including partial tails.

The full binary means were 45.29 / 47.77 ms versus 44.33 / 49.89 ms
uncached rawgrep and 25.07 / 27.01 ms default. The 20% target implies
20.06 / 21.61 ms here. Even the one-byte control exceeded those budgets.
This shows why optimizing the matcher alone cannot close this measured
gap with the current access pattern. It does not establish a lower bound
on another host or filesystem.

## Inside the complete search

A second pass used worker-local Instant timers in 25 rounds after four
warmups. [Raw spans](evidence/grep-cost-spans6.csv) are nanoseconds,
ranked per run by bytes. The denominator is eight times elapsed time
from driver initialization to the last leaf completing. These shares
include descheduling and timer overhead. They describe worker time, not
a predicted reduction in process latency. Nested candidate reads are
charged to reads once. The startup and traversal residual includes all
time before each worker's final leaf outside leaf callbacks. The tail
counts the interval from each worker's last leaf to the last peer's.

| Share of total worker time | TODO | Regex |
|---|---:|---:|
| Reads returning data | 29.1% | 30.2% |
| Startup, traversal and gaps between leaves | 20.5% | 20.1% |
| Open | 14.2% | 14.5% |
| Mandatory literal probe | 7.1% | 7.3% |
| Close | 6.2% | 6.3% |
| Candidate processing excluding nested reads | 6.2% | 4.9% |
| Descriptor validation | 5.1% | 5.0% |
| Worker tail | 4.5% | 4.2% |
| Reads returning EOF | 3.7% | 3.9% |
| Other leaf work | 3.5% | 3.6% |

The busiest and lightest workers averaged 24.25 / 15.57 MB on TODO and
23.15 / 15.70 MB on regex. Unequal byte totals did not translate into
equally large waits at the end. In a [24-round worker sweep](evidence/grep-cost-scale.csv)
with four warmups, 2, 4 and 8 workers took 78.75, 57.98 and 45.68 ms
on TODO and 85.26, 56.26 and 46.82 ms on regex. More threads consumed
more aggregate CPU but eight minimized median elapsed time among these choices.

A [24-round filesystem comparison](evidence/grep-cost-fs.csv) with four
warmups verified both copies by SHA-256 and normalized output. With eight
workers, moving the files from warm ext4 to tmpfs changed full Kujo medians
from 47.18 to 47.91 ms and 47.34 to 47.28 ms. Physical storage latency
does not explain the gap on this warm fixture. The measurements cannot
separate kernel copying from page lookup, contention and VM overhead.

## Focusing on files between 64 and 256 KiB

In [25 separate timed searches per query](evidence/grep-cost-buckets.csv)
after four warmups, each worker grouped its leaf timers by descriptor
size. Each row below uses mean worker milliseconds summed across threads.
The table measures reads returning data only. Bucket numbers in the CSV
start at zero. Upper endpoints are exclusive.

| File size | Files | Bytes in fixture | TODO | Regex |
|---|---:|---:|---:|---:|
| Below 4 KiB | 1,855 | 3,478,884 | 7.46 | 7.25 |
| 4 to 16 KiB | 2,170 | 19,626,126 | 16.95 | 17.97 |
| 16 to 64 KiB | 1,711 | 56,758,755 | 33.36 | 35.48 |
| 64 to 256 KiB | 479 | 50,899,083 | 47.07 | 41.37 |
| At least 256 KiB | 40 | 21,117,209 | 11.59 | 12.72 |

**P1.** The 479 files in the fourth group account for 40.4% and 36.0%
of read time. The streaming walker asked for a 256 KiB probe so it could
discard a miss before building the path. On possible matches,
[complete_windows](../../src/search/input.rs#L330) leaves an incomplete
future window for a fresh read in case the file changes. That preserves
append semantics but spends bandwidth on data the scanner may read twice.
The experiment lets the walker use the ordinary 64 KiB window plus three
BOM bytes. Larger inputs continue through the scanner with the same reader.
It leaves the separate bulk refill policy for very large files in place.

The focused trials varied only the Linux leaf probe limit. All variants
returned identical sorted records. The separate read profile counted
13,347 reads and 151,929,242 bytes for both 64 KiB searches. This trades
482 / 551 more syscalls for 3,476,322 / 1,471,464 fewer bytes compared
with the previous implementation. It also avoids allocating a 256 KiB
buffer for a worker solely because it encountered a medium file.

| Focused mean ms, TODO / regex | [48 rounds](evidence/grep-cost-midA.csv) | [72 rounds](evidence/grep-cost-midB.csv) |
|---|---:|---:|
| 256 KiB baseline | 65.21 / 63.60 | 54.67 / 54.69 |
| 128 KiB | 66.29 / 70.90 | 54.89 / 55.45 |
| 64 KiB | 62.58 / 62.17 | 51.88 / 52.65 |
| rawgrep default | 39.01 / 42.19 | 31.77 / 33.77 |
| rawgrep --no-cache | 65.58 / 68.39 | 53.43 / 57.30 |

Each used five warmups and rotated six commands including the previous
full build. A [64-round confirmation](evidence/grep-cost-confirm.csv)
included the same baseline executable twice as pilot and control. The
regex means for those identical commands differed by 3.54 ms. The
64 KiB variant averaged 59.31 / 58.26 ms, close to the faster baseline
of 60.20 / 58.98 ms. Small differences are subject to considerable noise.

## Full release decision

Retain the smaller probe (b8c43ce1). It reduced repeated bytes in both
searches and lowered all four median times versus the previous build.
The TODO mean fell in both series. The regex mean increased in one series
and fell in the other. No consistent regex speedup is established.
**Neither query cleared the 20% gate.** The Mac remained throttled after
a [five-minute cooldown](evidence/grep-cost-cool6.csv), with CPU speed
limits of [44–51%](evidence/grep-cost-temp6.csv) in the first comparison
and [44–46%](evidence/grep-cost-blockhost6.csv) in the second.

These are means (medians) in milliseconds. The CSV main slot holds the
previous full branch binary. Five warmups preceded each group per query,
with rotating order and exact normalized output verification each time.
The two series use separate samples.

| Full binary | [75 rounds](evidence/grep-cost-full6.csv) TODO | Regex | [5 × 15](evidence/grep-cost-blocks6.csv) TODO | Regex |
|---|---:|---:|---:|---:|
| Published v1.11.0 | 75.84 (71.12) | 348.57 (330.94) | 63.19 (59.28) | 290.64 (285.65) |
| Previous | 71.94 (69.83) | 75.56 (72.38) | 65.25 (61.51) | 65.63 (64.26) |
| Smaller probe | 69.36 (67.18) | 77.27 (71.98) | 60.93 (58.60) | 64.53 (60.98) |
| rawgrep | 40.05 (37.87) | 43.81 (41.52) | 33.37 (32.78) | 42.22 (37.03) |
| rawgrep --no-cache | 62.84 (60.54) | 72.24 (68.84) | 57.32 (53.50) | 66.19 (59.48) |

The [full binary trace](evidence/grep-cost-readfull6.csv) confirmed
13,347 fixture reads and 151,929,242 bytes on each query. The new binary
is statically linked Linux x86-64, Rust 1.96.0, default features, SHA-256
`97d0b28c1e6d016e8c1cba62229802caa5d12c379524f0e9692322f5c2442385`.
The instrumented search driver and partial-read controls were temporary.
The runtime keeps the existing selection rules, descriptor validation,
BOM handling, binary handling and EOF checks. No new dependencies,
persistent data, agent interfaces or public output changes.

The focused release test driver passed 105 search unit tests. The full
binary passed 24 CLI and six native contracts compiled with rustc --test
against release dependencies. The gate unit test, cargo fmt --check and
git diff --check passed. Verification targeted Linux default search only.
To repeat with the isolated fixture and same binaries, run the following.
The REQUIRE_WIN command returned 1 for the performance miss.

```sh
bash scripts/build_linux_release.sh
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
bash scripts/grep_read_profile.sh ./final6 corpus/drivers/net
REQUIRE_WIN=1 RUNS=75 ./gate ./release ./final4 ./final6 ./rawgrep corpus/drivers/net --uncached
```

See the [file open experiments](grep-file-open.md) for the follow-up on validation and batched closes.
