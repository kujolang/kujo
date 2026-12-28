# Local Linux grep trials, 2026-12-28

**Kujo missed the 20% target on both queries.** Retain the current
runtime. These experiments add a [streaming probe](../../benches/grep_stream.rs)
and a worker-count option to the [comparison harness](../../scripts/grep_head_to_head.rs).
Rig stayed reserved.

## Complete searches

[Four-vCPU gate](evidence/grep-stream-gate.csv), mean ms over ten
measured rounds per query after five warmups. The existing gate checked
sorted numbered output including multiplicity before and after timing.
There were 1,015 TODO and 645 regex records. Only the extra separator
space in rawgrep output was normalized.

| Tool | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Published Kujo 1.11.0 | 29.30 | 200.40 |
| Current Kujo search, main slot | 25.30 | 26.10 |
| Kujo search with worker affinity | 25.59 | 27.15 |
| rawgrep 0.3.1 default cache policy | 8.85 | 9.49 |
| rawgrep --no-cache | 18.05 | 22.27 |
| Required at 80% of the faster rawgrep mean | 7.08 | 7.59 |

The main slot used perf/grep-warm 0575f5a5. The base and affinity
binaries were focused release builds with Rust 1.96.0, the checkout's
search and path_security modules, vendored dependency patches, signal
helpers and a minimal entry point to search::cli. Only published Kujo
used a full runtime binary. Guest disk space limited new builds to
the search components. A passing claim would need complete release
builds. No sample was discarded.

### Six-vCPU confirmation

When the Mac returned to a 100% CPU speed limit, the [30-round gate](evidence/grep-stream-six.csv)
used all six guest vCPUs. [Host readings](evidence/grep-stream-six-host.csv)
at 13:33:21 through 13:33:33 sampled 100% throughout the gate. This time
the unchanged search build was the candidate and the affinity experiment
occupied the main slot. Mean (median) ms follow.

| Tool | TODO | Regex |
| --- | ---: | ---: |
| Published Kujo | 27.39 (26.56) | 161.04 (161.35) |
| Current Kujo search | 23.48 (22.50) | 22.56 (21.22) |
| With affinity | 24.61 (23.70) | 21.63 (20.48) |
| rawgrep | 10.47 (10.01) | 10.12 (10.11) |
| rawgrep --no-cache | 20.24 (18.13) | 19.70 (19.08) |
| 20% target | 8.38 | 8.09 |

The unchanged build won 0/30 pairs per query against default rawgrep,
and 6/30 and 7/30 against --no-cache. Affinity reversed direction between
the two queries. Both four- and six-worker gates exited 1.

## A. Scaling on a local VM

Intel Mac, Ubuntu 24.04 guest, Linux 6.8.0-155, 2 GiB RAM and six vCPUs.
Each tool received the same taskset mask, with Kujo -j and rawgrep -t
set to the mask size. These are virtual CPUs. The host has six physical
cores. [Partial host samples](evidence/grep-stream-linux-host.csv) show changing
load and CPU speed limits. Compare tools within a series only.

All runs used warm OS pages on an isolated read-only ext4 loop image.
Linux 7.3 drivers/net contained 6,255 C and header files totaling
151,880,057 bytes. Only rawgrep used the loop device. Kujo used no
cache or watcher. Every timed invocation ran in a new process, including
startup, traversal, matching and output to /dev/null for complete searches.

[Screening means in ms](evidence/grep-stream-linux.csv), TODO / regex.
Each CPU budget had two warmups and eleven measured rounds. The harness
rotated eleven commands and alternated query order. It checked complete
output against single-worker published Kujo before and after each series.

| Workers | Current search | rawgrep | rawgrep --no-cache |
| --- | ---: | ---: | ---: |
| 2 | 49.68 / 47.07 | 11.37 / 11.41 | 29.11 / 34.92 |
| 4 | 38.34 / 36.57 | 15.36 / 11.31 | 28.12 / 29.86 |
| 6 | 35.67 / 40.91 | 16.77 / 16.29 | 29.61 / 41.89 |

## B through D. What changed inside the probe

Each probe enumerated paths via Kujo walk, then grouped up to eight
siblings and opened their parent for the group. Workers checked every
leaf with no-follow, nonblocking open and fstat before reading, and
continued through live EOF even after finding a candidate. Each run
verified file count, bytes and the number of files containing the
mandatory literal (398 for TODO and 198 for _SUSPEND). The latter
differs from rawgrep's [fragment candidate count](grep-rig-io.md).
These controls emit counts and exclude formatting and full matching.
Serial enumeration and staging add costs absent from Kujo's streaming
walk. They measure these designs, and cannot establish a universal floor.

Median ms for the four-vCPU screening series follow.

| Probe | TODO | Regex |
| --- | ---: | ---: |
| buffer, copy then search each file | 47.92 | 52.69 |
| stream, filter 64 KiB reads immediately | 50.42 | 44.91 |
| stripe, distribute groups round-robin | 46.46 | 46.84 |
| pin, one allowed vCPU per striped worker | 44.25 | 44.51 |
| steal, exhaust local stripe before borrowing | 49.51 | 43.98 |
| reg, registered buffers and ordinary opens | 43.86 | 50.58 |
| ring, direct descriptors and registered buffers | 50.77 | 44.49 |

**B.** Two temporary Rust modes shared the striped probe and used
io-uring 0.7.17, one 32-entry ring per worker and eight registered
64 KiB read buffers. Both issued positional ReadFixed requests until
every file reached EOF. The direct path linked OpenAt2 into a fixed
slot with FixedFdInstall, then validated the installed descriptor and
closed that duplicate before reading from the slot. Slot replacement
and ring teardown released direct files. The guest lacked
[OPENAT2_REGULAR](grep-file-open.md). Reading before validation would
change behavior. This experiment includes the installation cost and
does not answer how fast a kernel with open-time validation would be.
The direct path beat stripe only 4/11 and 7/11 times at four workers.
Neither temporary variant is part of the runtime.

**C.** A per-worker memmem finder searched each block, retaining up to
needle length minus one bytes across short reads. The streamed probe
beat buffering in 8/11 and 9/11 four-worker pairs. Kujo already probes
misses without copying whole files. These wins against a copying control
do not predict the same gain in production.

**D.** Stealing beat static stripes in 8/11 and 9/11 six-worker pairs,
but only 5/11 and 7/11 with four. The production walker already steals
work. A separate temporary search build pinned each worker on first
leaf delivery to a distinct allowed CPU for the process lifetime.
The [20-round follow-up](evidence/grep-stream-affinity.csv) rotated
four commands with two warmups. Pinned won 9/20 and 13/20 at two
workers, 9/20 and 10/20 at four, and 7/20 and 9/20 at six. No
consistent improvement survived the command-level test.

A [22-round repeat at six workers](evidence/grep-stream-repeat.csv)
used the same eleven commands and the base binary from the affinity
series. The second group of host samples starts at 13:33:40. Stream
beat buffer 20/22 times on each query, averaging 48.87 / 45.10 ms
against 56.92 / 51.62. Direct descriptors averaged 60.85 / 52.34 ms
and beat stripe only 2/22 and 1/22 times. Even the streamed probe
trailed the existing search command (31.54 / 29.51 ms). The production
walk overlaps enumeration with scanning. Avoid adding a separate
tree collection pass.

A separate unprivileged fixture included a mode-000 file, a symlink,
a FIFO and one readable file. Both search builds returned status 2
with the permission error and emitted only the readable match.
Stream, reg and ring all rejected the unreadable file without emitting
a timing result.

## Repeat on Linux

Set NET to the absolute static fixture path. The probe checks matches
across short reads with --check. Use the same CPU set for both tools.

```sh
cargo bench --bench grep_stream -- --check
for policy in buffer stream stripe pin steal; do
  taskset -c 0-3 cargo bench --bench grep_stream -- "$NET" TODO 4 "$policy"
  taskset -c 0-3 cargo bench --bench grep_stream -- "$NET" _SUSPEND 4 "$policy"
done
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
GREP_BENCH_JOBS=4 RUNS=10 REQUIRE_WIN=1 taskset -c 0-3 \
  ./gate ./release ./base ./candidate ./rawgrep "$NET" --uncached
```

The probe commands above verify counts. For timing the executable,
exclude Cargo and compilation. The experimental ring and affinity
builds were discarded. The gate accepts any two comparable Kujo builds.
