# Linux grep directory and worker measurements

See the [follow-up on skipping paths for misses](grep-stream-probe.md).

This follow-up to [batched reads](grep-batched-io.md) starts at e26ffc79
and tests e7a186f6 on perf/grep-warm. The goal is at least 20% lower
mean elapsed time than each rawgrep mode on each query, also under 46 ms.
The host is a shared Intel Mac. This Ubuntu 24.04 guest has **eight** vCPUs
and 4 GiB RAM. Earlier four-vCPU results belong to a separate experiment.
The Mac throttled during these tests. Compare within each series.

The Linux 7.3 drivers/net fixture on a dedicated ext4 loop volume contains
6,255 C and header files (151,880,057 bytes). The OS page cache was warm.
Kujo ran in fresh processes with KUJO_GREP_CACHE and KUJO_GREP_WATCH
unset. Rawgrep 0.3.1 generic x86-64 had read access to the fixture device.
The harness verifies paths, line numbers, content and multiplicity before
timing and rotates command order. TODO returned 1,015 records and
`[A-Z]+_SUSPEND` returned 645. Timings below are in milliseconds.

## What takes time

[30 rounds after three warmups](evidence/grep-stream-stages.csv) used a
temporary instrumented search driver. Each stage is a separate command.
The probes verified the same 6,255 streaming leaf visits per invocation.
Only complete searches produce comparable output. For the read control
each worker reused a 256 KiB plus three byte buffer, read through EOF and
checked total bytes. The filter control drained the normal reader on
candidate files. Select skipped rendering selected records. Print ran the
full instrumented search. These medians include startup and are not
additive. The uninstrumented base and early drivers and the full jN and
rawgrep binaries were separate cases in the same rotation.

| Work included | TODO | Regex |
|---|---:|---:|
| Walk and select paths | 18.56 | 17.67 |
| Also open, validate and close | 29.64 | 28.25 |
| Walk, open, validate, read and close | 59.73 | 59.04 |
| Normal reader and candidate filter | 62.77 | 63.33 |
| Select records | 74.89 | 66.34 |
| Print to /dev/null | 71.87 | 72.04 |
| Full previous release build, 4 workers | 84.24 | 80.81 |
| 6 workers | 70.34 | 68.46 |
| 8 workers | 67.77 | 60.44 |
| 10 workers | 73.47 | 70.17 |
| 12 workers | 81.31 | 69.79 |
| rawgrep | 39.13 | 39.26 |
| rawgrep --no-cache | 63.49 | 69.86 |

**P1, worker scheduling.** A separate [per-thread trace](evidence/grep-stream-balance.csv)
counted positional reads of corpus files. With eight workers the heaviest
read 25.53 MB and the lightest 12.74 MB. At twelve workers the heaviest
still read 23.00 MB. Increasing the pool beyond the available CPUs
did not lower either median. Keep automatic worker selection.

**P1, early rejection.** Moving the mandatory literal probe ahead of
scanner setup and passing a positioned reader into the generic search
added a second dispatch on hits. In [35 rounds](evidence/grep-stream-early.csv)
the TODO mean moved from 60.47 to 59.63 and regex from 57.30 to 61.82.
The prototype was discarded. In this and the next focused series the
release slot held the full prior branch binary. Main and candidate
were optimized search-only drivers using the same sources and dependencies
except for the change being measured.

**P1, redundant metadata.** The Linux streaming walker already knows the
entry is a directory. Asking for a standard file type via selected_entry
triggered a new path lookup for every raw directory. TreeVisitor now
borrows the classified directory, forwards ignore errors, checks cancellation
and lets the walker reuse its path allocation. Regular-file opens, descriptor
validation, link policy, EOF checks, selection and output remain unchanged.
The focused TODO trace dropped from 449 to 20 statx calls. Both builds
made 6,262 fstat and 12,867 pread64 calls including startup.

In the [45-round focused comparison](evidence/grep-stream-dirs.csv)
the TODO mean changed from 48.87 to 49.34 and regex from 56.55 to 52.03.
These runs and the early probe used five warmups per query and tool.
Use the full builds for conclusions. The trace supports a syscall
reduction independently of noisy elapsed times.

## Full release verification

Both static Linux builds used Rust 1.96.0, the locked dependencies and
default features through scripts/build_linux_release.sh. The previous
binary is the one measured in the [earlier release experiment](grep-release-io.md).
Search source hashes matched the checkouts. Only src/search/walk.rs
changed. Full release SHA-256 values follow.

| Binary | SHA-256 |
|---|---|
| Before | `bda3003e73720c745930969d15650086449ce1f48a71ead8d25dbd5261930833` |
| After | `d2163e78245ebf7239fc44a74e07d7871a57a5a58abf981c711d5bd207b53a10` |

Full release traces with strace -f -qq -c confirmed 429 fewer statx
calls per query (449 to 20 for TODO, 454 to 25 for regex). Both binaries
made 6,259 fstat calls and 12,865 / 12,796 pread64 calls respectively.
Traced calls were excluded from timings.

The focused search test driver passed 104 unit tests including a nested
ignore fixture with invalid UTF-8, a retained rule and a matching child.
The focused CLI passed 23 contracts. The full binary passed all 23 CLI
and 6 native contracts with the test programs built using rustc --test
against the release dependencies. cargo fmt --check and git diff --check
passed. This Linux-only traversal change does not alter the runtime API,
output contracts, dependencies, device permissions, agent context or
persistent state. Other platforms, optional features and unrelated
runtime suites were outside this experiment.

```sh
bash scripts/build_linux_release.sh
rustc -O --edition=2021 scripts/grep_head_to_head.rs -o gate
REQUIRE_WIN=1 RUNS=75 ./gate ./release ./candidate ./updated ./rawgrep corpus/drivers/net --uncached
```

[75 rounds per query](evidence/grep-stream-release.csv) after five
warmups. Times are mean (median) in ms. The CSV main slot is the
previous branch build and candidate is e7a186f6.

| Binary | TODO | Regex |
|---|---:|---:|
| Published Kujo 1.11.0 | 37.94 (34.38) | 405.30 (371.33) |
| Before | 34.68 (33.27) | 127.04 (81.80) |
| After | 33.77 (31.80) | 118.87 (96.79) |
| rawgrep | 21.64 (17.14) | 75.74 (46.80) |
| rawgrep --no-cache | 30.29 (28.70) | 134.99 (80.57) |

The gate exited 1. The updated build finished ahead of the previous
one in 45/75 literal and 38/75 regex rounds. The regex median got
worse even as its mean improved. The [host log](evidence/grep-stream-host.csv)
shows CPU speed limits falling from 88% to 44% and one-minute load
rising from 10.42 to 62.84. This run is too noisy to establish a
repeatable wall-clock improvement.

## Shorter alternating groups

To reduce the difference in host conditions between queries, we repeated
the full comparison in [five groups of 15 rounds](evidence/grep-stream-blocks.csv).
Each group verified results and performed five warmups before timing
each query, with TODO followed by regex. The [host remained busy](evidence/grep-stream-block-host.csv).
All 75 samples per cell are included. Do not pool the two series.

| Binary | TODO mean (median) | Regex mean (median) |
|---|---:|---:|
| Published Kujo 1.11.0 | 100.69 (76.64) | 300.26 (270.43) |
| Before | 89.06 (71.21) | 74.23 (63.87) |
| After | 90.77 (72.74) | 74.93 (64.08) |
| rawgrep | 48.61 (39.56) | 40.91 (38.28) |
| rawgrep --no-cache | 86.67 (67.29) | 69.31 (60.56) |

Neither target was met. Both means and medians rose slightly compared
with the previous Kujo build. The directory change eliminates repeated
lookups and preserves file selection. There is no demonstrated speedup
on this fixture. Before further scheduling work, measure on an idle
Linux machine. The walk and read control alone took longer than default
rawgrep in the instrumented comparison, so optimizing rendering alone
is unlikely to close this gap.
