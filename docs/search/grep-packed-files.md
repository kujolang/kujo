# Packed file search and shared traversal

This Linux experiment follows the [kernel filter trials](grep-kernel-filter.md).
It tests two different questions.

- Can a single search finish faster if one vectorized substring search
  can reject many files in a worker's buffer?
- If two queries arrive together, can Kujo answer both while opening
  and reading each file once?

Only the first question counts toward the independent rawgrep target.
The second measures elapsed time for two complete result sets. No
per-query time is inferred from a joint request.

## Design

The [benchmark](../../benches/grep_pack.rs) uses the repository's
parallel ignore walker. Workers open each eligible leaf relative to
its parent directory with NOFOLLOW, NONBLOCK, CLOEXEC and NOCTTY.
They validate the opened descriptor with fstat and read into reusable
storage in 64 KiB requests until an actual zero return. File lengths
and directory entries never stand in for EOF. A failed open, validation
or read invalidates the benchmark. No file or query data survives the
process.

Instead of scanning and formatting each file immediately, a worker
records file and path endpoints. It scans the accumulated bytes once
per query for a required literal or literal suffix derived from the
regex. A hit identifies the file using its byte range. A hit spanning
two files is discarded and detection resumes at the next file's first
byte so a real overlapping match remains visible. A pattern with no
such literal goes to every file. The Kujo matcher and record scanner
process each candidate separately, keeping line numbers, anchors and
regex matches local to the file.

PACK_KIB sets the target size in KiB. A worker finishes a complete
file before flushing and always flushes at 64 files. Zero selects
one file per batch. Even in that mode joint queries share each read.
Joint output starts each numbered record with a zero-based query
index and a tab. A line selected by both queries belongs to both
sets. Single-query output has no extra prefix.

This fixture benchmark accepts an explicit directory, case-sensitive
default patterns and BOM-free text without NUL. Files over 16 MiB
are rejected. Output must be a pipe, terminal or /dev/null so the
walker can deliver directory-relative entries. It does not implement
the full CLI or change runtime behavior.

## Reproduction

Use the [same fixture](grep-stream-linux.md) on Linux with six available
vCPUs. Build the benchmark and copy the executable reported by Cargo
to ./pack. Supply the baseline as ./base and rawgrep 0.3.1 as ./rawgrep.
Set GREP_PACK_ROOT to the absolute drivers/net directory. The comparison
driver expects these fixture paths to contain no colons.

```sh
cargo bench --locked --bench grep_pack --no-run
rustc --edition=2021 -O scripts/grep_pack_compare.rs -o compare
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
./pack --check
PACK_AUDIT=1 ./pack grep -j 6 -n TODO '[A-Z]+_SUSPEND' "$GREP_PACK_ROOT" | wc -l
taskset -c 0-5 ./compare 6 16
PACK_KIB=256 GREP_BENCH_JOBS=6 RUNS=20 REQUIRE_WIN=1 taskset -c 0-5 \
  ./gate ./kujo ./base ./pack ./rawgrep "$GREP_PACK_ROOT" --uncached
```

The [comparison driver](../../scripts/grep_pack_compare.rs) rotates
eight cases after three warmups and alternates the order of the
independent queries. Each independent total sums two new processes,
while each joint total times one new process. Before and after the
series the driver verifies sorted tagged records including duplicate
lines against single-worker Kujo. It removes only rawgrep's extra
separator space. The separate gate uses five warmups and checks
single-query means against 80% of both rawgrep means and the 46 ms
absolute limit.

## Local results on 2026-12-28

Keep the existing search implementation. Packing after reading leaves
all 6,255 opens, descriptor checks and EOF reads in place. It adds
bookkeeping and a second search over candidate files. The one-file
control also uses this extra search, so comparing it with the packed
case isolates batch size, not the cost of the prefilter itself.

The local Intel Mac hosted a six-vCPU Ubuntu VM running Linux
6.8.0-155-generic. The corpus was on a read-only ext4 loop volume.
Only rawgrep used raw device access. Kujo used neither a cache nor
a watcher. Warmups leave normal OS caches in play. The host was
heavily loaded and throttled. Compare within each series only.
These times cannot establish performance on an idle host.

Disk space limited new builds to focused Cargo release builds with
Rust 1.96.0, the search and path security sources at 115972e5,
cancellation helpers, vendored patches and a minimal search CLI or
the benchmark entry point. The published 1.11.0 binary was the only
full Kujo runtime. The CSV main slot denotes the unchanged branch
search build. The candidate slot denotes the 256 KiB experiment.

All cases agreed on 1,015 TODO and 645 regex records. An audit counted
151,880,057 bytes and 6,255 files at all three batch sizes. In one
joint audit the workers flushed 6,255, 471 and 146 times respectively.
Batch counts depend on scheduling. The unprivileged worker rejected
a mode-000 file with PermissionDenied. The self-check exercised
symlinks, a FIFO, a directory, a missing file, text restrictions,
multi-block reads, empty files and cross-file matches.

### Independent searches

Mean ms over 20 rounds per query, including process startup.

| Workers | Tool | TODO | `[A-Z]+_SUSPEND` |
| ---: | --- | ---: | ---: |
| 6 | Published 1.11.0 | 114.23 | 423.55 |
| 6 | Current search | 78.89 | 77.71 |
| 6 | Packed | 163.55 | 137.28 |
| 6 | rawgrep default | 33.52 | 33.45 |
| 6 | rawgrep --no-cache | 56.60 | 79.17 |
| 6 | Required | 26.82 | 26.76 |
| 2 | Published 1.11.0 | 125.53 | 1218.04 |
| 2 | Current search | 105.14 | 268.12 |
| 2 | Packed | 126.70 | 282.34 |
| 2 | rawgrep default | 23.63 | 41.24 |
| 2 | rawgrep --no-cache | 59.48 | 179.39 |
| 2 | Required | 18.90 | 32.99 |

Packed won 0 of 80 paired rounds against default rawgrep and 9 of 80
against rawgrep --no-cache. Neither query met its target.
The [six-worker gate](evidence/grep-pack-six-gate.csv) ran after
the [six-worker comparison](evidence/grep-pack-six.csv) with
[CPU limits](evidence/grep-pack-six-host.csv) of 42–55%.
The [two-worker gate](evidence/grep-pack-two-gate.csv) followed the
[two-worker comparison](evidence/grep-pack-two.csv) with
[CPU limits](evidence/grep-pack-two-host.csv) of 53–55%.
Use CPUs 0-1 and two workers in both commands for that series.

### Shared traversal

Mean total ms for both result sets over 16 rounds, separate from the
independent gate above.

| Case | Six workers | Two workers |
| --- | ---: | ---: |
| Current search, two processes | 231.78 | 272.82 |
| One file at a time, two processes | 382.57 | 257.33 |
| 256 KiB, two processes | 324.19 | 283.31 |
| One file at a time, joint | 174.92 | 142.68 |
| 256 KiB, joint | 216.21 | 142.46 |
| 1 MiB, joint | 214.23 | 150.63 |
| rawgrep default, two processes | 73.69 | 52.76 |
| rawgrep --no-cache, two processes | 167.32 | 160.28 |

Sharing a traversal helped the prototype at both worker counts.
The two-worker joint 256 KiB case took 11.1% less time than two
uncached rawgrep calls, but even that advantage disappeared at six
workers. Packing itself had no consistent advantage.

For independent queries, the next useful control is a Linux walk that
discards every byte after a checked read to EOF. Run it interleaved
with the full scanner and rawgrep on an idle host. If the read-only
control already exceeds the target, further matcher work alone cannot
close the gap with that I/O path.
