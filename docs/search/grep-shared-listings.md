# Sharing a directory when grep workers run out of work

After the [startup change](grep-worker-start.md), one worker still had
to read every file in a directory it claimed. On the Linux drivers/net
fixture, 32 directories without children held 32–127 files each, totaling
1,657 files and 49,489,537 bytes. The largest had 105 files and 9,951,110
bytes. A worker could finish its queue while another still had dozens
of files left in one directory.

In d7e7143e a Linux worker with an empty local queue can offer its complete
listing to three peers. Workers claim four entries at a time. If nobody
helps, the original worker finishes the listing. The shared state holds
one open directory descriptor, the names, entry metadata and an atomic
cursor. Each claim runs through the ordinary ignore and leaf checks.
No worker reopens the directory. No information persists between searches.

This applies to unordered, filtered streaming walks only. The existing
bounded ignore-discovery buffer must contain the complete listing, with
at least 32 entries, all regular files. A partial listing, mixed file
types, a directory with children or a serial walk keeps the old path.
This does not change the selection of the file-level walker on flat roots.

## Pilot

Temporary optimized search drivers ran 48 rounds after four warmups with
rotating order, alternating which query went first. Case 0 disabled
sharing, 16/32/64 set the minimum entry count, 1016 required an idle
peer at 16 and 2032 required an idle peer at 32 with at most two workers.
The pilot and full controls were the unmodified driver and prior static
binary. Each strategy returned identical sorted numbered records.

| Mean ms, TODO / regex | [Full fixture](evidence/grep-share-screen.csv) | [Uneven fixture](evidence/grep-share-skew-pilot.csv) |
|---|---:|---:|
| Disabled | 49.43 / 51.06 | 19.78 / 20.54 |
| 16 | 48.41 / 52.08 | 14.05 / 15.37 |
| 32 | 48.29 / 50.44 | 14.18 / 14.89 |
| 64 | 54.04 / 49.49 | 14.14 / 14.62 |
| 1016 | 51.82 / 48.68 | 16.22 / 19.16 |
| 2032 | 49.53 / 48.94 | 18.03 / 19.43 |

The separate uneven fixture copies wireless/realtek/rtw89 and adds 32
sibling directories with one file containing `TODO H_SUSPEND` and a
newline in each. It isolates the scheduling problem. Only the full
fixture counts toward the rawgrep target.

The [50-round focused check](evidence/grep-share-check.csv) compared
the implementation against a matching search-only build. Means went
from 53.68 / 49.30 to 51.01 / 47.63 ms. Kujo beat its predecessor in
29 rounds per query and rawgrep --no-cache in 38 / 47. The release
slot in this check contained the prior full binary.

## Static Linux x64 results

**The new code reduced mean and median time on both queries in all three
release comparisons. The 20% target against both rawgrep modes was missed.**
The [main run](evidence/grep-share-release.csv) used 80 rounds after five
warmups. The [repeat](evidence/grep-share-repeat.csv) used four blocks of
20 with five warmups per block. The [third run](evidence/grep-share-orders.csv)
alternated queries, with four warmups and all 24 orders of four tools
repeated five times. The main slot is the prior branch binary, final8
(36e7818b), and the candidate is final10 (d7e7143e).

Mean elapsed milliseconds for TODO / `[A-Z]+_SUSPEND`

| Tool | 80 rounds | 4 × 20 | 120 rounds | All 280 |
|---|---:|---:|---:|---:|
| Kujo v1.11.0 | 58.72 / 272.19 | 56.18 / 251.71 | omitted | — |
| Previous Kujo | 53.50 / 54.56 | 51.34 / 51.22 | 45.80 / 47.11 | 49.58 / 50.41 |
| New Kujo | 47.87 / 53.70 | 46.95 / 47.33 | 45.26 / 44.86 | 46.49 / 48.09 |
| rawgrep 0.3.1 | 28.52 / 34.79 | 29.05 / 31.08 | 25.74 / 26.10 | 27.48 / 30.01 |
| rawgrep --no-cache | 48.40 / 63.23 | 51.15 / 59.49 | 49.55 / 51.43 | 49.68 / 57.10 |

For each query, compare the two processes in the same round. The new
binary beat the old one 191 and 183 times. Wins over rawgrep --no-cache
rose from 122 to 169 on TODO and 207 to 223 on regex. Default rawgrep
lost only four rounds per query. The 95th percentiles for Kujo fell
from 61.09 / 66.27 ms to 58.39 / 63.77 ms (nearest rank).
The [read trace](evidence/grep-share-reads.csv) showed 151,880,057 bytes
per query with zero overlap. This change distributes work, without
reducing how much input Kujo reads.

The [uneven fixture](evidence/grep-share-uneven.csv) took 19.67 / 18.32 ms
before and 13.44 / 13.34 ms after, winning 90 / 92 of 100 alternating
paired rounds after four warmups. In three separate traces per binary,
rtw89 went from one to four workers with 336 positional reads each run.
These small-tree results are excluded from the main comparison.

## Verification and limits

Fresh processes, Kujo cache and watcher unset, warm OS pages, numbered
output to /dev/null during timing. The ext4 loop fixture contained 6,255
Linux 7.3 drivers/net C and header files. Rawgrep had direct device read
access. Rig required authentication. The Ubuntu VM used Linux 7.3.0-9,
eight vCPUs and 4 GiB RAM. The Intel Mac remained throttled after cooldown
with CPU limits of 46–53% across the [primary](evidence/grep-share-host.csv),
[repeat](evidence/grep-share-repeat-host.csv) and
[third](evidence/grep-share-orders-host.csv) series. Treat these as local
paired observations.

The new test holds the first visitor until a peer processes another file
in the same directory. It passed 25 consecutive trials. The focused
driver passed 115 tests, the ignore library 231, the benchmark harness
three and the static binary 24 CLI and six native contracts. Sixty
comparisons to prior serial output with a 64-descriptor limit covered
1, 2, 4, 8 and 12 workers, nesting, ignore rules, a pipe, a symlink and
listing sizes around the 128-entry boundary. The full fixture verified
1,015 and 645 numbered records with multiplicity.

New SHA-256 `5b038a10214b8512a529d52a1ecf8be9e3af1cc5d9261ba57daba9a16a899b32`.
Use the [comparison setup](rawgrep-comparison.md) and the static build
below. The final command exits 1 when the performance target is missed.

```sh
bash scripts/build_linux_release.sh
cp target/release/kujo final10
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
REQUIRE_WIN=1 RUNS=80 ./gate ./release ./final8 ./final10 ./rawgrep corpus/drivers/net --uncached
```
