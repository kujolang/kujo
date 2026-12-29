# Linux segmented search on Rig, 2026-12-29 UTC

Kujo used 2.68% less mean time on TODO and 2.56% less on the regex
than the previous performance branch. It missed both rawgrep targets.

| Mean (median) elapsed ms including startup | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Published Kujo 1.11.0 | 47.72 (44.03) | 288.17 (281.80) |
| Kujo 4b9b8307 | 40.85 (38.07) | 41.34 (38.39) |
| Kujo 1b65b95e | 39.76 (36.81) | 40.28 (36.64) |
| rawgrep 0.3.1 default | 8.82 (8.20) | 8.77 (8.13) |
| rawgrep 0.3.1 --no-cache | 25.18 (23.36) | 30.73 (28.23) |
| 80% of faster rawgrep mean | 7.06 | 7.02 |

In the [first series](evidence/grep-segments-full.csv), the CSV column
`tool` uses `main` for 4b9b8307 and `candidate` for 1b65b95e.
In the [repeat](evidence/grep-segments-reverse.csv) these two labels
are reversed. Pair on series, pattern and run. The new build won
102 and 95 TODO rounds, then 101 and 94 regex rounds against the
previous build. It won 0/240 on either query against default rawgrep
and 1/240 and 15/240 against --no-cache. Both speed gates exited 1.
The previous build here is the parent on perf/grep-warm. See the
[earlier main comparison and I/O controls](grep-rig-floor.md).

## What changed

For eligible numbered directory searches, Linux workers can reject
a file after reading it through live EOF if every overlapping 64 KiB
window lacks a mandatory literal. The new range is 65,540 bytes to
1 MiB. Each worker can retain about 1 MiB for reuse during the search.
Possible hits return to the ordinary scanner. A size hint never proves
EOF. Permission checks, descriptor validation and decoding still apply.

Of 515 files in range, 385 lacked TODO and 457 lacked _SUSPEND.
This saves scanner work on misses while retaining file reads. The prior
walk, open, validate and close control alone averaged 12.46 and 12.38 ms,
already above the targets. Those controls measure one implementation,
not a universal lower bound.

## Reproduction and checks

- Rig x86_64 Linux 7.0.0-48-generic, two vCPUs, 4 GB RAM. Same read-only
  ext4 Linux 7.3 drivers/net C and header corpus as the prior run,
  6,255 files and 151,880,057 bytes. Warm OS pages and reused home.
  Kujo ran with no cache or watcher using ordinary file descriptors.
  rawgrep had loop device access. Its --no-cache disables the fragment
  cache. It does not guarantee ordinary per-file I/O.
- Full static builds used Rust 1.96.0 with
  `CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 bash scripts/build_linux_release.sh`
  to fit memory. Published 1.11.0 uses different settings.
- Run the [gate](../../scripts/grep_head_to_head.rs) with
  `GREP_BENCH_JOBS=2 REQUIRE_WIN=1 RUNS=120 ./gate ./kujo ./before ./after ./rawgrep "$ROOT" --uncached`
  and repeat with before and after swapped. Five warmups, balanced
  order, independent processes. Sorted path, line number, content and
  multiplicity agreed before and after each series with only rawgrep's
  separator space normalized. Counts were 1,015 and 645 matching lines.
- Passed 116 focused unit tests in the search harness and 24 CLI and
  six native contracts against the full build. Additional checks covered
  split literals, late matches, stale lengths, BOM, binary data, symlinks,
  FIFO and an unreadable file under a non-root user.
