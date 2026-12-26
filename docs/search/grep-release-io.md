# Linux grep release I/O comparison

See the [batch experiments and 75-round release rerun](grep-batched-io.md) for subsequent measurements.

This follows the [uncached search experiment](uncached-linux.md).
The targets are mean times below 46 ms and below both rawgrep modes on
each query, without a Kujo cache, watcher or index.

## Filesystem evidence

The [rawgrep design](https://rakivo.github.io/rawgrep-website/#design)
describes direct filesystem access and a Fragment Cache. The
[0.3.1 distribution](https://github.com/rakivo/rawgrep/blob/e711285afb13f52cf64d6dfca6254f108ef03b1a/README.md)
provides binaries. The following observations come from tracing those
binaries. They do not establish the internal scheduling algorithm.

After three warmups, one separate strace run per cell counted pread64
calls and returned bytes on the corpus files for Kujo and on the ext4
loop device for rawgrep. These are userspace transfers, including repeated
reads and filesystem metadata on the device, not physical disk traffic.
Open counts include process startup. The OS page cache was warm.

| Full release | Query | Files searched | openat | pread64 | Bytes |
|---|---|---:|---:|---:|---:|
| Kujo 19764b43 | TODO | 6,255 | 6,265 | 13,347 | 151,929,242 |
| Kujo 2c791aa1 | TODO | 6,255 | 6,265 | 12,865 | 155,405,564 |
| rawgrep | TODO | 398 | 30 | 1,193 | 30,472,296 |
| rawgrep --no-cache | TODO | 6,255 | 29 | 7,463 | 154,651,577 |
| Kujo 19764b43 | regex | 6,255 | 6,270 | 13,347 | 151,929,242 |
| Kujo 2c791aa1 | regex | 6,255 | 6,270 | 12,796 | 153,400,706 |
| rawgrep | regex | 204 | 30 | 932 | 16,155,138 |
| rawgrep --no-cache | regex | 6,255 | 29 | 7,446 | 154,581,945 |

Rawgrep reported skipping 93.64% and 96.74% of files via its Fragment
Cache. Disabling it still allowed device reads, including 148 reads
larger than 65,539 bytes per query, without opening every file.
Only the isolated test volume was exposed to rawgrep. Ordinary Kujo
uses file descriptors and retains per-file permission and type checks.

Kujo made 6,255 zero-byte EOF reads per query in both versions. Removing
those calls based solely on a size hint would risk missing appended
records. The candidate instead probes up to 256 KiB in an existing worker
buffer for eligible numbered searches with a mandatory literal. A miss
can bypass newline counting and path formatting after confirming EOF.
Positive probes may reread a partial tail to preserve live input semantics.
This reduced positional calls by 3.6% and 4.1% but increased transferred
bytes by 2.3% and 1.0%. Opens and EOF checks still dominate the call count.
A regression test appends a match between the initial probe and EOF check.

## Setup

Ubuntu 24.04 x86-64, four virtual CPUs, 4 GiB RAM on an Intel Mac.
The Linux 7.3 drivers/net tree contained 6,255 C and header files
(151,880,057 bytes) on a dedicated ext4 loop volume. Both local builds
used Rust 1.96.0 and scripts/build_linux_release.sh with default features,
static linking and the full release profile. The other binaries were
published Kujo v1.11.0 and rawgrep 0.3.1 generic x86-64.
The CSV label main denotes the previous perf/grep-warm commit 19764b43.
See the [earlier comparison](rawgrep-comparison.md) for main vs v1.11.0.

```sh
rustc -O --edition=2021 scripts/grep_head_to_head.rs -o compare
RUNS=75 ./compare ./release ./before ./candidate ./rawgrep corpus/drivers/net --uncached
```

## Throttled diagnostic

The [15-round pilot](evidence/grep-release-pilot.csv) started while the
host reported a 44% CPU speed limit. Times are arithmetic means in ms
with medians in parentheses, including process launch. Five warmups per
tool and query preceded rotating measured rounds. All tools matched the
same sorted paths, line numbers, contents and multiplicities (1,015 and
645 records respectively).

| Build | TODO | `[A-Z]+_SUSPEND` |
|---|---:|---:|
| Published v1.11.0 | 95.25 (86.52) | 369.75 (362.80) |
| Previous | 84.08 (78.53) | 76.71 (73.22) |
| Candidate | 81.79 (79.54) | 74.65 (74.32) |
| rawgrep | 25.41 (25.58) | 23.41 (23.22) |
| rawgrep --no-cache | 57.11 (56.60) | 56.73 (55.35) |

The candidate reduced means by about 2.7% but both medians rose.
These results do not establish a speedup. The revised target of at
least 20% lower mean time than both rawgrep modes requires at most
20.33 and 18.73 ms in this pilot. Both targets remain open.

A separate four-worker probe on pre-enumerated paths averaged 12.26 ms
to open and close all files, 36.01 ms including reads through EOF and
42.06 ms including regular-file checks (15 repetitions per variant).
This probe omitted matching and formatting. Its timings are sensitive
to concurrent load and are neither additive nor a lower bound. Further
work should measure per-directory batched I/O against that probe before
investing in matcher changes. Retain type checks and live EOF semantics.
