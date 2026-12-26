# File reads and worker scheduling in uncached grep

See the [worker time breakdown](grep-read-cost.md) for the retained build.

This follows the [leaf probe](grep-stream-probe.md) on perf/grep-warm.
The previous release binary is the one measured there (93ffdf14).
The same 6,255 Linux 7.3 drivers/net C and header files total 151,880,057
bytes. The fresh Ubuntu 24.04 guest has eight vCPUs and 4 GiB. Only
rawgrep 0.3.1 has direct read access to the isolated ext4 fixture device.
OS page cache is warm. Kujo uses fresh processes with KUJO_GREP_CACHE
and KUJO_GREP_WATCH unset. Rig Launch required authentication. All timings
here are local and subject to host throttling.

## What got read

Separate strace runs used -ff -qq -s 0 -yy -e trace=pread64. For Kujo
we counted fixture file descriptors only. Each thread's rank is by bytes
returned. Overlap counts bytes reread within the same file. The rawgrep
trace counts reads of the loop device including filesystem metadata. Device
bytes and regular file bytes are different measures, neither measures
physical disk traffic. The rawgrep trace includes the initial thread as
well as eight workers. The default trace followed five alternating searches
for each query. All traces were excluded from timing.

| Search | TODO calls | TODO bytes | Regex calls | Regex bytes |
|---|---:|---:|---:|---:|
| Kujo previous | 12,865 | 155,405,564 | 12,796 | 153,400,706 |
| Kujo revised | 12,718 | 155,356,028 | 12,649 | 153,351,377 |
| rawgrep default | 1,240 | 30,664,808 | 972 | 16,318,978 |
| rawgrep --no-cache | 7,474 | 154,696,633 | 7,507 | 154,831,801 |

[Kujo pilot traces](evidence/grep-refill-read5.csv) and
[rawgrep traces](evidence/grep-refill-raw5.csv). Even eliminating
all Kujo overlap would leave about 152 MB to inspect on each invocation.
Default rawgrep read far less from the device on repeat queries.

## Experiments

**P1, read size.** The previous reader dropped from 256 KiB to 64 KiB
just above the whole-file probe limit and switched back at 1 MiB.
36 files in that range contributed 15,045,442 bytes. Extending bulk
reads alone (bulk) saved 147 calls but reread about 704 KB more per
query. The revised reader (precise) also starts refills at the logical
offset and sizes them to avoid fetching an incomplete future window
twice. It retains live EOF checks, including when the size hint says zero.
The initial whole-file probe can still reread partial tails on candidate
files to preserve live appends and binary record boundaries. Buffer
capacity, open checks, output and error contracts remain unchanged.

**P1, worker scheduling.** In the previous full binary the busiest regex
worker read 31.02 MB and the lightest 14.27 MB in one trace. Tracing itself
affects scheduling. The steal prototype tried one directory at a time
before taking the common idle lock, falling back to the original batch
and parking protocol. The first series saw a slower TODO mean and
slightly faster regex. The second reversed that result. The scheduling
experiment was discarded. No vendor change or dependency is required.

Three groups of 21 timed rounds per query with five warmups per group
used optimized search-only binaries. Each group rotated commands and
checked sorted numbered records including multiplicity. Full_before
is the previous static binary. Both combines bulk with steal.
Times are means in milliseconds, TODO followed by regex.

| Pilot | [Series A](evidence/grep-refill-sweep5.csv) | [Series B](evidence/grep-refill-sweep6.csv) |
|---|---:|---:|
| Base | 42.74 / 46.48 | 69.38 / 69.44 |
| Bulk | 43.25 / 47.82 | 69.46 / 67.19 |
| Steal | 43.30 / 46.02 | 67.57 / 72.99 |
| Both | 42.99 / 46.49 | — |
| Precise | — | 69.11 / 70.05 |

The read reduction is repeatable on this fixture. Neither pilot established
a consistent elapsed-time advantage.

## Full static builds and decision

**Reverted the reader in 1f530041.** Candidate 518d89c0 reduced calls
and bytes but lost to the previous binary on all four means. The final
runtime is identical to 93ffdf14. The benchmark excludes traced runs.
The full candidate was built with Rust 1.96.0, locked dependencies and
default features using bash scripts/build_linux_release.sh. Its SHA-256
is `0c0268327483405ee9e22e9366b048536ebe87d6109681c986bbe698dcb0e30d`.
[Full read traces](evidence/grep-refill-readfull5.csv) confirm the counts
above for final4 (previous) and final5 (candidate).

The [cooldown](evidence/grep-refill-cool5.csv) lasted five minutes. The
Mac stayed throttled at [46–48%](evidence/grep-refill-temp5.csv) in the
first series and [46%](evidence/grep-refill-blockhost5.csv) in the repeat.
These results cannot establish unthrottled performance. Each series
includes five warmups per query and tool per group. Every group verified
1,015 TODO and 645 regex rows. CSV main is the previous branch build.
Times are mean (median) in milliseconds including startup.

| Binary | [75 rounds](evidence/grep-refill-full5.csv) TODO | Regex | [5 × 15](evidence/grep-refill-blocks5.csv) TODO | Regex |
|---|---:|---:|---:|---:|
| Published 1.11.0 | 62.71 (56.84) | 291.72 (290.36) | 58.58 (56.34) | 261.91 (254.08) |
| Previous | 58.14 (54.14) | 62.38 (62.01) | 54.38 (52.91) | 54.80 (51.78) |
| Candidate | 64.69 (58.48) | 63.61 (61.34) | 56.01 (54.71) | 57.99 (53.24) |
| rawgrep | 33.48 (31.84) | 38.71 (37.90) | 31.45 (29.97) | 34.69 (29.09) |
| rawgrep --no-cache | 57.56 (52.82) | 64.54 (62.25) | 49.92 (48.60) | 54.69 (51.74) |

The gate exited 1. Neither query met the requirement of under 46 ms and
20% less time than both rawgrep means. The candidate passed 106 focused
unit tests, 24 full CLI and 6 native contracts. The standalone gate test
passed. Verification targeted Linux grep only. No API, agent context,
output, device permission or cache policy changes ship.

## Reproduction on a dedicated Linux machine

Use an isolated, readable ext4 fixture as in the [previous test](grep-stream-probe.md).
Keep rawgrep away from unrelated volumes. Record CPU quotas, throttling
counters, load and steal time separately. No Rig server was authenticated.
The helper requires Linux strace with descriptor paths, a simple ASCII path
and this static fixture. It ranks threads separately per query. The last
two columns count requests of at least 256 KiB and 64 to below 256 KiB.
It reproduced both previous file, byte and call totals after the revert.

```sh
bash scripts/grep_read_profile.sh ./final4 corpus/drivers/net
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
REQUIRE_WIN=1 RUNS=75 ./gate ./release ./final4 ./final5 ./rawgrep corpus/drivers/net --uncached
```
