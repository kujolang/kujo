# Linux kernel filtering experiment

Local Phase E follow-up to the [worker and descriptor trials](grep-stream-linux.md),
2026-12-28. Rig was reserved.

## What ran

A disposable Ubuntu 24.04 Lima VM on an Intel Mac ran Linux 6.8.0-155
with six virtual CPUs and 2 GiB of RAM. The dedicated read-only ext4
loop fixture contained the 6,255 Linux 7.3 drivers/net C and header
files (151,880,057 bytes). Only rawgrep read the loop device. The OS
page cache was warm. Kujo ran in a fresh process with KUJO_GREP_CACHE
and KUJO_GREP_WATCH unset.

The experiment used a temporary Linux character device in the guest.
Its only input was data supplied by the calling process. It accepted
no path, input descriptor number or device identifier. Worker threads
still walked the tree, applied ignore rules and opened and validated
files using Kujo's ordinary permissions and no-follow handling.

1. An eligible single mandatory literal from the existing matcher
   configured the sink once per worker. Other patterns stayed on
   Kujo's existing path. No benchmark query was embedded in the filter.
2. Each worker used [sendfile](https://man7.org/linux/man-pages/man2/sendfile.2.html)
   with an explicit offset from the validated descriptor to its own
   sink through a zero return. Linux 6.8 [checks read mode and verifies
   the input range](https://raw.githubusercontent.com/torvalds/linux/v6.8/fs/read_write.c)
   before [splicing pages](https://raw.githubusercontent.com/torvalds/linux/v6.8/fs/splice.c).
   A short transfer alone never established EOF.
3. The sink inspected page fragments inside the guest kernel. It used
   an eight-byte first-character check and exact byte comparisons, and
   carried up to needle length minus one bytes across fragments. Reading
   the one-byte verdict cleared the per-file state. The sink held no
   index, file list or cross-query data.
4. Only confirmed misses skipped the normal scanner. Hits, ambiguous
   encoding prefixes, small inputs and unsupported operations went
   through the existing reader on the same descriptor at offset zero.
   An I/O failure discarded the sink state. Possible hits therefore
   incurred a second pass. This is a filter, not a replacement regex
   engine.

The module was built and loaded only in the disposable guest, which
reported the expected unsigned out-of-tree module taint. Installing a
kernel extension requires administrator privileges. Benchmarks ran
as an ordinary user. No module or device dependency was added to Kujo.

## Transfer controls

The [Linux benchmark](../../benches/grep_stream.rs) accepts two additional
modes that use the same enumeration, group assignment, file checks
and 64 KiB request size. One reads into a reusable worker buffer. The
other sends to /dev/null and skips content inspection. Each requires
the full file and byte counts and prints a dash for the missing match
count. Neither mode produces search results. The serial enumeration
step differs from the overlapping production walk, so these controls
cannot bound the performance of other implementations.

```sh
cargo bench --bench grep_stream -- --check
taskset -c 0-5 cargo bench --bench grep_stream -- "$NET" - 6 read
taskset -c 0-5 cargo bench --bench grep_stream -- "$NET" - 6 sendfile
```

Use the absolute fixture directory for NET. Measure the built executable
directly to exclude Cargo. The self-check covers empty input, a partial
final block and preservation of the source descriptor offset.

## Verification and timing

The two Rust builds used identical focused release settings and Rust
1.96.0 in the guest. The baseline used the search and path_security
modules from 6f8fc8be, signal handling helpers, the vendored dependency
patches and an entry point to search::cli. The temporary candidate
added the sink to the existing Linux streaming leaf visitor, after
opening and validating each regular file. The VM had insufficient
disk for two fresh full runtime builds. Only published Kujo 1.11.0
ran as a full runtime binary. Rawgrep 0.3.1 was the same x86-64
binary as in the [previous comparison](grep-rig-io.md).

An untimed six-worker run counted actual offloads and checked all
numbered lines against the unchanged search command. The counter
build treated a sink error as a failed check.

| Pattern | Files probed | Bytes sent | Confirmed misses | Forwarded to Kujo | Matching lines |
| --- | ---: | ---: | ---: | ---: | ---: |
| TODO | 6,255 | 151,880,057 | 5,857 | 398 | 1,015 |
| `[A-Z]+_SUSPEND` | 6,255 | 151,880,057 | 6,057 | 198 | 645 |

The device tests exercised needles of length 2 through 64 at all
positions spanning a 64 KiB boundary, both exact hits and one-byte
misses (4,284 checks). Additional command checks covered BOMs,
NULs, empty and short files, page and transfer boundaries. An
unprivileged user saw one readable match, a permission error for a
mode-000 file and exit status 2 with both builds. A symlink and FIFO
in the same directory produced no extra output or blocking.

The [existing harness](../../scripts/grep_head_to_head.rs) compared
sorted numbered lines including multiplicity before and after each
series. Timings include fresh processes and output to /dev/null.
Each series used five warmups, balanced command order and equal
CPU sets and worker counts. The acceptance test requires at most
80% of each rawgrep mean and less than 46 ms on both queries.

## Results

[Transfer-only measurements](evidence/grep-kernel-transfer.csv) used
three warmups and 30 alternating pairs per CPU budget. Sendfile to
/dev/null won 21 pairs at each budget. Mean (median) ms follow.

| Workers | Read | Sendfile without inspection |
| --- | ---: | ---: |
| 2 | 201.02 (139.04) | 173.94 (119.71) |
| 6 | 86.44 (81.10) | 80.09 (76.00) |

The initial filter ran [two workers](evidence/grep-kernel-gate2.csv)
and [six workers](evidence/grep-kernel-gate6.csv), 20 measured
rounds each. [Host samples](evidence/grep-kernel-first-host.csv)
show CPU speed limits of 44–55%. Compare only within each series.
The baseline occupies the main slot. The candidate uses the filter.
Cells show mean ms for TODO / regex.

| Workers | Baseline | Kernel filter | rawgrep default | rawgrep --no-cache |
| --- | ---: | ---: | ---: | ---: |
| 2 | 139.60 / 112.47 | 238.72 / 354.02 | 32.95 / 24.70 | 78.33 / 77.17 |
| 6 | 43.19 / 40.69 | 74.78 / 116.50 | 22.43 / 20.85 | 41.41 / 34.92 |

Transferring unexamined pages to a sink saved some time in the
diagnostic. The real filter still had to inspect every byte of misses,
handle page boundaries, return a verdict per file and rescan candidates.
It won just two of 80 pairs against the existing search.

The second sink checked the first and last bytes of eight possible
positions together, then compared the full literal only at possible
hits. It passed the same boundary tests. Removing the device between
experiments also verified that the candidate could fall back for both
queries. The [six-vCPU repeat](evidence/grep-kernel-pair.csv) used 30
rounds. [Host readings](evidence/grep-kernel-pair-host.csv) show heavy
load. These timings cannot establish the relative speed of the two
filters across runs.

| Mean (median) ms | TODO | Regex |
| --- | ---: | ---: |
| Published Kujo 1.11.0 | 140.87 (137.61) | 567.22 (517.11) |
| Unchanged search | 122.81 (103.12) | 100.98 (89.17) |
| Two-byte filter | 175.95 (188.07) | 152.58 (117.62) |
| rawgrep default | 56.95 (31.20) | 44.95 (32.21) |
| rawgrep --no-cache | 133.16 (113.44) | 92.25 (74.68) |
| Required mean | 45.56 | 35.96 |

The two-byte filter beat the unchanged build in only 8/30 pairs on
each query. All three gates failed the speed target. The kernel code
and the temporary runtime changes were discarded. The transfer
controls remain available without a custom kernel or administrator
privileges.

### Independent coverage check

Some diagnostic runs lost worker totals printed during process teardown,
even when all output lines matched. We discarded those totals. In
three independent sendfile traces per query with output directed to
/dev/null, each search issued 12,514 calls including 6,255 zero-length
returns and transferred 151,880,057 bytes. A separate
[per-thread trace](evidence/grep-kernel-verdicts.csv) with
`strace -ff -qq -yy -s 1 -e trace=read,sendfile` counted the one-byte
reads from the second device. It confirmed all 6,255 verdicts per
query, including 398 and 198 possible hits. All traces were outside
timing. Diagnostics used a pipe or /dev/null because regular-file
stdout can select a different walker.

### Focused tests

With the second device loaded, the temporary candidate passed 114/115
Linux tests. The [streaming walker test](../../src/search/walk.rs)
expects a 65,540-byte nonmatching file just beyond the ordinary probe
window to reach the reader callback. The kernel filter inspected the
entire file and rejected it earlier. The test file containing a late
match still reached the reader. We kept the assertion unchanged.
Unloading the module restored all 115 passing tests on the candidate's
fallback. The retained search sources separately passed 115/115 in
the focused guest project with optimizations disabled for the test
crate. The five comparison harness tests, transfer self-check and
repository formatting check also passed.
