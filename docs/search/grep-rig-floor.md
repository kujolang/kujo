# Rig search and read-only floor, 2026-12-28

**Kujo missed both targets with normal home reuse.** The performance
branch took 19.4% less time on TODO and 87.3% less on the regex than
main. Even the control that opened and validated files without reading
them exceeded both default rawgrep targets.

## Independent searches

[80 measured rounds per query](evidence/grep-rig-floor-gate.csv).
Mean (median) elapsed milliseconds, including process startup.

| Build or mode | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Published Kujo 1.11.0 | 46.63 (42.33) | 285.17 (280.86) |
| main 6081d4b5 | 48.18 (44.17) | 311.65 (302.09) |
| perf/grep-warm 98b69ec0 | 38.84 (36.29) | 39.68 (35.96) |
| rawgrep 0.3.1 default | 8.98 (8.18) | 8.63 (8.07) |
| rawgrep --no-cache | 26.85 (24.11) | 31.31 (28.33) |
| Required at 80% of the faster rawgrep mean | 7.18 | 6.91 |

The candidate beat main in 77/80 and 80/80 rounds, default rawgrep
in 0/80 on either query and --no-cache in 4/80 and 10/80. Both
candidate means were below 46 ms. The [gate](../../scripts/grep_head_to_head.rs)
returned 1 for the missed speed targets. All five harness tests passed.
The published binary has different build settings from the two branches.

## Isolating filesystem time

[80 interleaved rounds](evidence/grep-rig-floor-controls.csv) used the
[Linux controls](grep-linux-floor.md). The controls each ran twice per
round with no query. Columns identify where each measurement occurred.

| Mean ms | TODO slot | Regex slot |
| --- | ---: | ---: |
| Walk, open, validate and close | 12.46 | 12.38 |
| Same plus read to EOF | 28.85 | 28.69 |
| Complete Kujo search | 38.65 | 39.00 |
| rawgrep default | 8.57 | 8.13 |
| rawgrep --no-cache | 24.54 | 29.19 |

Per-file access alone cost more than default rawgrep's entire search.
Reading to EOF also exceeded 80% of both --no-cache means. This
estimates the cost of this traversal and read strategy. Overlap and
differences in buffering prevent attributing the remaining elapsed
time solely to matching.

## Packed files and joint queries

[32 rounds](evidence/grep-rig-floor-packed.csv) of the
[packed benchmark](grep-packed-files.md) gave 37.99 / 39.10 ms with
256 KiB batches versus 37.80 / 37.69 for independent Kujo commands.
The one-file control took 38.86 / 37.92. Packing did not help.

A joint request over one file at a time took 42.72 ms for both
result sets, versus 44.57 at 256 KiB and 45.57 at 1 MiB. Two rawgrep
commands took 16.35 ms by default and 53.11 with --no-cache.
The joint request does not count toward either independent target.

## First use with a new home for every command

Kujo won all 20 pairs per query in each of three follow-ups. These
measure first use, including any startup, discovery and state creation.
They are separate from normal repeated searches. All processes still
benefited from the OS page cache.

| rawgrep settings | Kujo TODO | rawgrep TODO | Kujo regex | rawgrep regex |
| --- | ---: | ---: | ---: | ---: |
| [Default](evidence/grep-rig-floor-once-default.csv) | 38.88 | 239.73 | 39.04 | 279.48 |
| [--no-cache](evidence/grep-rig-floor-once-off.csv) | 43.46 | 232.62 | 43.46 | 259.91 |
| [Three flags and explicit cache directory](evidence/grep-rig-floor-repeat.csv) | 41.70 | 236.09 | 42.45 | 261.70 |

Each invocation had a unique empty HOME and XDG_CACHE_HOME created
before timing. In the third series rawgrep received `--no-cache
--no-binary-cache --no-cache-write --cache-dir "$XDG_CACHE_HOME"`.
For both commands Bash EPOCHREALTIME measured elapsed time from
immediately before launch through exit, with stdout discarded. A
separate check compared sorted output before and after each series.
Three warmups preceded 20 timed rounds alternating query and tool order.
After each rawgrep invocation we stopped only the helper belonging to
the dedicated test executable and account, outside the timed interval.
The [initial 32-round diagnostic](evidence/grep-rig-floor-fresh.csv)
left helpers running across rounds. Those samples are excluded above.

All 50 rawgrep invocations per series, including warmups and checks,
left an 83,052-byte directory snapshot, a 50,084-byte device memo
and a holder lock. Only default mode also left a fragment cache.
Even the explicit no-write flags did not leave an empty directory
on this host. The [previous check](grep-rig-io.md) inspected only
the specified cache directory. Here we checked the entire temporary
home. The files alone do not establish which state was reused or how
much time each saved. All output checks passed. There was no evidence
of fabricated results or skipped matches on these queries.

## Conditions and verification

- Rig Launch, two vCPUs, 4 GB RAM, Linux 7.0.0-48-generic x86-64.
  A concurrent build caused memory pressure during compilation. We
  paused our compiler and waited for builds to finish before scoring.
  The visible CPU quotas were unlimited, the throttle counters were
  zero and CPU steal did not advance across the main, floor and packed
  series. The machine was shared.
- Both branches used the full runtime, Rust 1.96.0 and the Linux static
  [release script](../../scripts/build_linux_release.sh). Memory
  pressure required one Cargo job, CARGO_PROFILE_RELEASE_LTO=false
  and CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16. The published release
  and rawgrep were checksum verified.
- A dedicated unprivileged account ran both tools on the same read-only
  ext4 loop fixture. Only rawgrep read the device directly. All 6,255
  Linux 7.3 drivers/net C and header files were read for hashing before
  timing. Kujo cache and watcher variables were unset in every series.
  The controls counted 6,255 files and 151,880,057 bytes through EOF.
  Both rejected a mode-000 input. Both branches exited 2 on that tree,
  reported permission denied and emitted only the readable match,
  skipping the FIFO and symlink. The benchmark self-check passed.
- The primary gate used two workers per tool, five warmups and balanced
  order. Each invocation ran as a new process. Normal series reused
  a home. Checks compared 1,015 TODO and 645 regex numbered lines
  including duplicates before and after timing, normalizing only
  rawgrep's separator space. The two [comparison](../../scripts/grep_pack_compare.rs)
  series used three warmups, rotating cases and alternating query order.
  In their CSVs base means the performance branch, raw means default
  rawgrep, and off means --no-cache.

The main baseline was pinned at kickoff. During the build origin/main
advanced to 82f65c20 with no changes in src/search or the vendored
ignore walker. That later revision was not timed.
