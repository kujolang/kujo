# Giving grep workers directories at startup

The [file-open build](grep-file-open.md) read the fixture's 151,880,057
bytes with zero overlap on each query. The next experiment looked at
time between files. With eight threads, the walker normally starts seven
peers when the caller has only two directories queued. Peers that find
no work must park until more directories arrive.

The filtered streaming walk in 36e7818b uses the existing root listing
buffer. When enough directories are present it moves them ahead of files
and starts peers with one directory per worker plus a spare, capped at 17.
Rules still decide which entries reach the queue. If directories are
ignored the walker can start with two queued entries after the staged
directories. No extra directory reads or metadata calls are required.
The optimization does not apply to single-worker walks, unbuffered
roots, ordered results or the separate find command.

## Which startup strategy helped?

The [pilot](evidence/grep-start-pilot.csv) used a temporary release-mode
search driver. A single binary selected the queue policy at startup.
Each round alternated query order and rotated cases, with four warmups
and 40 measured rounds. The parent timed fork through wait4, recording
voluntary context switches across threads. Sorted numbered results
matched the previous release for all six strategies.

| Case | Directories first | Launch queue | TODO mean ms | Regex mean ms | Mean voluntary switches TODO / regex |
|---|---|---:|---:|---:|---:|
| 0 | no | 2 | 37.56 | 38.40 | 53.70 / 53.00 |
| 1 | yes | 2 | 36.99 | 37.76 | 50.73 / 50.23 |
| 8 | no | 8 | 37.27 | 37.55 | 38.75 / 38.17 |
| 9 | yes | 9 | 35.48 | 37.20 | 34.58 / 39.63 |
| 17 | yes | 17 | 35.81 | 36.60 | 39.42 / 35.92 |
| 32 | yes | 32 | 37.08 | 37.95 | 37.75 / 35.63 |

The pilot and full control rows use the unmodified driver and static
binary. Fewer switches did not always yield a faster search. A separate
[50-round check](evidence/grep-start-check.csv) of the actual patch used
the previous static binary in the release slot and search-only drivers in
main and candidate. Both medians improved, but a 396.87 ms TODO run
raised the candidate mean to 46.95 ms from 40.23 ms. No runs were removed.

## Full release builds

The [75-round gate](evidence/grep-start-release.csv) and [five blocks of
15](evidence/grep-start-repeat.csv) checked 1,015 TODO and 645 regex
records including paths, line numbers and multiplicity. Mean process
times in milliseconds follow. The main slot is the preceding branch
binary, not upstream main.

| Build | TODO | `[A-Z]+_SUSPEND` | Repeat TODO | Repeat regex |
|---|---:|---:|---:|---:|
| Kujo v1.11.0 | 75.60 | 368.19 | 62.26 | 283.52 |
| Kujo 1f889b9d | 69.31 | 81.22 | 58.66 | 61.43 |
| Kujo 36e7818b | 67.22 | 73.82 | 57.95 | 59.94 |
| rawgrep 0.3.1 | 39.55 | 49.09 | 36.21 | 40.48 |
| rawgrep --no-cache | 68.76 | 81.37 | 57.03 | 66.79 |

**Both targets missed.** Primary budgets were 31.64 and 39.27 ms.
The primary Kujo medians regressed from 63.39 / 65.36 to 64.70 / 68.07,
while the repeat improved from 57.02 / 59.77 to 54.73 / 57.20.
A consistent advantage over rawgrep is unproven. Even after cooldown the
[primary](evidence/grep-start-host.csv) and [repeat](evidence/grep-start-repeat-host.csv)
sampled CPU limits of 46–53% on the Intel Mac. Rig required authentication.

The test used the same isolated Linux 7.3.0-9 guest configuration and
ext4 fixture as the file-open report. OS pages were warm, rawgrep had
device access and Kujo ran fresh with cache and watcher unset. The new
static Linux x64 binary SHA-256 is
`693aa301ba96bcf74ca13dc2850555353205368ee87a310c66758c97c0a6f7db`.
Each query still made 6,255 openat2 calls and 13,414 positional reads.

```sh
bash scripts/build_linux_release.sh
cp target/release/kujo final8
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
REQUIRE_WIN=1 RUNS=75 ./gate ./release ./final7 ./final8 ./rawgrep corpus/drivers/net --uncached
```

## Did the release binary park less often?

An [80-round follow-up](evidence/grep-start-switches.csv) used the pilot's
fork/wait4 measurement with the four static competitors, alternating
query order and rotating tools after four warmups. Voluntary switches
fell from 52.90 to 39.39 per TODO process and 47.54 to 40.61 for regex.
These include waits outside the worker queue. Mean times were 60.20 →
58.40 and 58.36 → 60.84 ms respectively. Rawgrep default took 39.52 /
38.67 and --no-cache took 61.16 / 64.37 ms. Fewer waits replicated,
while the regex time change reversed. The existing data-read cost and
the [difference in bytes read](grep-refills.md) remain relevant.

Verification covered 231 ignore library tests, 114 focused tests, 24 CLI
and six native contracts against the static binary, and the gate unit
test. A separate pilot comparison covered 145 mixed files and 145 sibling
directories with six ignore configurations and five thread counts.
All 30 sorted outputs agreed with the previous implementation.

The [shared directory follow-up](grep-shared-listings.md) tests worker balance after startup.
