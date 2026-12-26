# Can batched Linux reads close the rawgrep gap?

See the [streaming directory follow-up](grep-streaming-directories.md) for the eight-vCPU run and directory lookup change.

**No tested batch cleared the target.** The fastest mean for reading
all 6,255 files was more than twice the goal in both series, even when
the probe started with the names and open parent directories and did
no matching or printing. This measures the cost of the tested approaches
on this VM. It does not establish a lower bound for other filesystems,
machines or algorithms.

## Full releases

The [previous setup](grep-release-io.md) used an Ubuntu 24.04 guest with
four virtual CPUs on an Intel Mac. All comparisons here use the same Linux
7.3 drivers/net C and header subset on a dedicated ext4 loop device.
Only rawgrep read the device directly. No Kujo cache or watcher ran.
The OS page cache was warm. The candidate is perf/grep-warm 2c791aa1,
the previous build (CSV main) is 19764b43, and the published release is
v1.11.0. These are the exact binaries from the earlier pilot.

[75 rotating rounds](evidence/grep-release-75.csv) after five warmups.
The harness compared sorted paths, line numbers, bytes and multiplicity
before timing. It verified 1,015 TODO and 645 regex rows. Means in ms
include process startup and output to /dev/null. Medians in parentheses.

| Full binary | TODO | `[A-Z]+_SUSPEND` |
|---|---:|---:|
| Published Kujo | 51.07 (48.32) | 255.86 (254.51) |
| Previous | 45.41 (44.00) | 53.50 (51.86) |
| Candidate | 47.02 (44.38) | 53.64 (51.97) |
| rawgrep 0.3.1 | 15.00 (14.42) | 16.73 (16.33) |
| rawgrep --no-cache | 34.03 (33.01) | 42.85 (41.69) |

The Mac reported 100% CPU speed at three 15-second checks before the
run. It dropped to 86% six seconds into the [thermal log](evidence/grep-release-thermal.csv)
and ended at 48%. This is a cooled start with throttling during timing.
The larger initial probe reduced syscall counts in the earlier trace
but did not produce a repeatable elapsed-time win.

## P1 — Test the cost of accessing the files

The [first sweep](evidence/grep-batch-sweep.csv) varied worker count
(2, 4, 8), batch width (1–32) and per-file buffers (64 or 256 KiB).
It used 3 warmups and 22 rotating measured rounds. Four workers and one
256 KiB buffer per worker had the fastest read mean at 46.06 ms.
Four concurrent 64 KiB ring reads averaged 47.11 ms. Going to 32
increased that to 63.56 ms and required 8 MiB of read buffers.

The [second sweep](evidence/grep-batch-io.csv) interleaved the full
commands with isolated I/O probes on the same guest. Mode suffix 0
denotes the TODO series and 1 the regex series. The probes do identical
work in both series. Changing host load contributed to the differences.
Each series rotates all 15 cases over three warmups and 30 measured rounds.
Means and medians in ms include every sample.

| Case | TODO series | Regex series |
|---|---:|---:|
| Full Kujo candidate | 64.02 (60.99) | 83.01 (76.14) |
| Full rawgrep | 20.77 (19.99) | 26.71 (25.16) |
| Full rawgrep --no-cache | 50.69 (41.84) | 62.27 (57.68) |
| 20% below faster rawgrep mean | 16.62 | 21.37 |
| Open, check and close only | 17.75 (17.50) | 23.45 (18.30) |
| Scalar pread, 64 KiB | 44.08 (41.46) | 52.65 (48.60) |
| Scalar pread, 256 KiB | 43.11 (41.77) | 52.22 (47.24) |
| Four opens then scalar reads, 64 KiB | 46.41 (43.05) | 54.25 (48.60) |
| Four ring reads, 64 KiB | 45.41 (44.50) | 64.04 (53.72) |
| Four ring opens then ring reads, 64 KiB | 45.20 (43.38) | 55.31 (50.82) |
| Four ring reads, 256 KiB | 46.32 (45.13) | 62.75 (58.06) |
| Map each file and touch one byte per page | 969.63 (945.10) | 998.92 (1007.96) |

The temporary Rust 1.96 probe used four scoped threads and an atomic
next-group index. Directory enumeration and parent handle setup preceded
timing. Each run allocated its worker buffers and any rings inside the
timer. Workers opened children relative to parents with NOFOLLOW,
NONBLOCK, CLOEXEC and NOCTTY and validated the resulting regular files.
Scalar reads used FileExt::read_at. Each ring worker used io-uring 0.7.17
with 64 slots, one request per active file, waiting for each wave before
issuing the next. Ring opens also completed before validation. Every
read mode continued to a zero-byte result and checked a total of
151,880,057 bytes. The mapping control on an unchanged fixture performed
a second length lookup and a private read-only map per nonempty file.
It only touched each 4 KiB page. It did not scan contents or check EOF.
None of the probes performed selection, decoding or matching. Do not
subtract these times from CLI times or treat them as search results.

The [historical EOF experiment](worker-owned-eof.md) measured a different
implementation. On this branch worker_eof.rs defers refills and calls
read_at for each handle. Enabling that feature would not test kernel
batching. The temporary ring and mapping probes stayed outside Kujo.
No new runtime dependency, unsafe code, device access or persistent state
was added to the repository.

## Verification and performance check

Compile the standalone Linux harness at 1a6b8fd3 or later. Set REQUIRE_WIN
to 1 for a failing exit status if either unrounded candidate mean exceeds
80% of either rawgrep mean or reaches 46 ms. Both queries run before the
decision. Without the variable the benchmark remains informational.

```sh
rustc --edition 2021 --test scripts/grep_head_to_head.rs -o gate-test
./gate-test
rustc --edition 2021 -O scripts/grep_head_to_head.rs -o gate
REQUIRE_WIN=1 RUNS=25 ./gate ./release ./before ./candidate ./rawgrep corpus/drivers/net --uncached
```

The boundary test passed. The [25-round verification](evidence/grep-batch-gate.csv)
verified both result sets and retained all 250 samples. It exited 1 as
expected because both queries missed. Do not pool the different series.

## P1 — Reusing the final partial buffer

A separate [45-round prototype](evidence/grep-tail.csv) retained a partial
last window and read only the bytes following it when the scanner reached
that window. Both drivers used the same optimized search sources, release
dependencies and CLI dispatch with rustc opt-level 3 and three codegen
units. The CSV release slot was the full 2c791aa1 binary. Compare main
(the focused baseline) with candidate (the focused prototype).
Both queries matched the reference output. TODO went from 57.64 to
58.01 ms and regex from 63.27 to 60.91 ms. Medians went from 57.27
to 56.97 and 51.97 to 50.83 ms respectively.

Separate traces showed unchanged positional call counts of 12,865 and
12,796. Bytes returned fell from 155,405,564 and 153,400,706 to
151,929,242 each. The optimization could also expose stale data if the
partial window was overwritten before consumption. Keep the live reread.

## Scope and remaining work

The shipped search code, public APIs, capabilities, output contracts,
worker limits and file selection are unchanged. Only the standalone
harness, documentation and evidence changed. The harness test, release
comparisons, rustfmt and diff checks cover this change. The full runtime
suite was not rerun because the runtime prototype was discarded. AI
registration, replay, CI, package contents and other platforms were out
of scope. No cross-repository dependency is required.

Before reconsidering these strategies, repeat on an idle Linux host with
the same isolated fixture and record the open/check/close control. The
default competitor skipped over 93% of files using its Fragment Cache.
Rawgrep with that cache disabled also has device access. Neither device
permissions nor a persistent index are part of ordinary Kujo grep.
