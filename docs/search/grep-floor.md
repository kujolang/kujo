# Uncached grep performance floor on macOS

On December 28, 2026, opening, checking and closing 6,255 files cost
more than scanning their contents from memory in both series. The
[previous Rig comparison](grep-rig-io.md) remains the last head-to-head.
Its 20% targets were 6.88 and 6.76 ms against warm default rawgrep.
There was no new rawgrep run. Rig was reserved and the Linux ext4
comparison could not run natively on this Intel Mac.

## Diagnostic controls

[Median elapsed milliseconds over 11 rounds](evidence/grep-floor-macos.csv)
after three warmups per query, with two workers and rotating stage order.
The TODO series ran first. Even the identical read control changed by
220 ms across series. [Host samples](evidence/grep-floor-host.csv) put
the CPU speed limit at 44–57% and the one-minute load at 66–176.
Compare within each series. These observations neither add up to the
command time nor bound what a different implementation can achieve.

| Stage | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Version command | 15.38 | 12.49 |
| List files | 74.13 | 55.33 |
| Known paths, open, validate, close | 354.90 | 282.32 |
| Same plus 64 KiB reads to EOF | 534.52 | 314.72 |
| Batch eight opens before reads | 460.89 | 303.50 |
| One opener and one reader | 1125.63 | 519.08 |
| Required substring only, RAM | 28.74 | 19.30 |
| Kujo scan, RAM | 41.35 | 32.62 |
| Substring then scan survivors, RAM | 38.76 | 23.03 |
| Numbered search to /dev/null | 850.44 | 445.25 |
| Numbered search to pipe | 890.64 | 547.60 |

### A. Batches and worker scheduling

Each worker received a contiguous slice of sorted paths. It opened each
parent group once, opened leaves relative to that descriptor with
NOFOLLOW, NONBLOCK, CLOEXEC and NOCTTY, and checked each descriptor
with fstat. Read controls checked each byte count and continued to a zero
read. Batching won just 5/11 and 8/11 rounds against scalar reads.
A bounded queue holding two batches of eight lost every round. Splitting
the two workers leaves only one opener and adds descriptor handoffs.
The [earlier Linux ring trials](grep-batched-io.md) also failed to
establish a consistent benefit. No ring ran on this Mac.

### C. Reducing memory passes

A memmem probe for TODO or the mandatory suffix `_SUSPEND` followed by
Kujo scan won 9/11 and 11/11 in-memory rounds. Both scans checked the
selected line count. Probe alone counts candidate files and cannot
produce numbered results. The CLI already uses
[whole-file exclusion](../../src/search/command.rs) with a
[live EOF check](../../src/search/input.rs) for eligible inputs.
Adding a second probe would duplicate work. The RAM control omits I/O
and formatting and uses a query-specific needle only for diagnosis.

### D. Kernel validation

Linux x86-64 already tries [openat2](https://man7.org/linux/man-pages/man2/openat2.2.html)
with [OPENAT2_REGULAR](grep-file-open.md) on eligible walks. The earlier
Rig kernel was 7.0, before that flag's 7.2 introduction.
[Registered buffers](https://man7.org/linux/man-pages/man3/io_uring_register_buffers.3.html)
can reduce memory mapping work for ring I/O. They cannot replace file
access checks. The [Darwin open flags](https://raw.githubusercontent.com/apple-oss-distributions/xnu/main/bsd/sys/fcntl.h)
provide no corresponding regular-file guarantee, so both Mac variants
validated the opened file. Neither used raw device access.

The [Mac screening run](evidence/grep-floor-open.csv) compared the
existing cap-std ambient open plus File::metadata to a temporary build
using the Linux helper open_regular_at(CWD, path, false) on macOS too.
This uses openat and fstat with the same final symlink policy as the
ambient reader. Both obtain a length hint and leave the EOF check intact.
Three warmups preceded 12 measured rounds. Binary order rotated and query
order alternated. Each process wrote numbered output to a pipe. After
timing, all sorted records including duplicates had to equal the baseline
single-worker output, with 1,015 and 645 lines respectively.

| Median ms | TODO | Regex |
| --- | ---: | ---: |
| Published Kujo 1.11.0, full binary | 419.44 | 788.55 |
| base, search only | 419.69 | 375.10 |
| direct, search only | 324.35 | 354.92 |

The direct variant won 10/12 and 7/12 rounds against base. The published
binary includes full runtime startup and has different build settings.
Only the two search builds isolate the open change.

In a [32-round confirmation](evidence/grep-floor-confirm.csv), the two
search builds alternated order after three warmups. Every captured
result matched again. Direct won 13/32 TODO and 18/32 regex pairs.
Its median paired time ratio was 1.040 and 0.981 respectively. The
initial TODO advantage reversed. Keep the existing open path.

| Mean (median) ms | TODO | Regex |
| --- | ---: | ---: |
| base | 300.13 (310.42) | 325.18 (329.02) |
| direct | 314.68 (314.40) | 318.64 (323.89) |

## Reproduction

Use a trusted static extraction of Linux 7.3 drivers/net containing only
the .c and .h files. The harness requires 6,255 distinct paths and
151,880,057 bytes. OS pages are warm. The CLI runs in a fresh process
with KUJO_GREP_CACHE and KUJO_GREP_WATCH unset. No preloaded paths,
bytes or descriptors are passed to the search commands. The in-process
controls deliberately retain a snapshot. Their times include thread
startup. The process controls include launch and termination.

For a full-release retest from the checkout, use an absolute fixture path.

```sh
cargo build --locked --release --bin kujo
cargo bench --locked --bench grep_floor -- "$PWD/target/release/kujo" "$NET" 2 11
```

These local measurements used Rust 1.96.0 on macOS 26.6.2 x86-64.
Limited disk space ruled out a fresh full runtime build. Base used
6ffc63d8 search and path_security modules, the process cancellation
helpers and a minimal entry point dispatching grep to search::cli.
The standalone Cargo release build used default release settings and
the repository's vendored patches. The floor executable linked the same
search modules. The follow-up comparisons timed synchronous child
processes from Node using a monotonic clock. Keep these diagnostics
separate from full-release comparisons. A valid win requires both full
commands to take at most 80% of rawgrep's elapsed time on the same host,
with matching output and the normal permission checks.
