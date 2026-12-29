# Linux search integration benchmark on Rig

2026-12-29 UTC. The [120 rounds per query](evidence/grep-rig-integration.csv)
compare main at ea65ac35 with perf/grep-warm at ac01802c after syncing
main. Kujo reduced mean time by 20.52% on TODO and 88.06% on the regex.
It beat main in 108 and 120 paired rounds respectively. Both searches
averaged under 46 ms. Neither beat either rawgrep mean.

| Mean (median) ms including startup | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Published Kujo 1.11.0 | 46.51 (41.08) | 314.25 (289.15) |
| Main | 50.00 (43.29) | 350.44 (317.30) |
| Candidate | 39.74 (34.27) | 41.84 (35.30) |
| rawgrep 0.3.1 | 10.65 (8.56) | 9.57 (8.45) |
| rawgrep --no-cache | 37.59 (24.03) | 32.27 (29.07) |
| 80% of faster rawgrep mean | 8.52 | 7.65 |

The candidate beat default rawgrep in zero rounds and --no-cache in
28 and 10 rounds. The shared host showed substantial variation,
particularly for --no-cache on TODO. All samples are included. The
[comparison harness](../../scripts/grep_head_to_head.rs) reported the
missed targets in informational mode. Its five tests passed.

## Setup and checks

- Rig, two x86-64 vCPUs and 4 GB RAM. The five-second idle check averaged
  93.4% before timing. CPU steal advanced by four ticks during the run.
  Builds and tests were separate from timing.
- Both branches used full static Linux binaries built with Rust 1.96.0
  using `CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 bash scripts/build_linux_release.sh`
  to fit memory. The published binary uses different build settings.
- Same [read-only ext4 fixture](grep-rig-floor.md), 6,255 Linux 7.3
  drivers/net C and header files totaling 151,880,057 bytes. Warm OS
  pages, reused home, fresh processes, two workers each. Kujo used
  ordinary file access with no cache or watcher. rawgrep had read access
  to the isolated loop device. Its --no-cache disables the Fragment Cache.
- Run `GREP_BENCH_JOBS=2 RUNS=120 ./gate ./kujo ./before ./after ./rawgrep "$ROOT" --uncached`.
  Five warmups preceded the balanced rounds for each pattern. Sorted
  path, line number, text and multiplicity agreed before and after
  timing. Only rawgrep's separator space was normalized. The two
  searches returned 1,015 and 645 lines.
- On a separate non-root fixture both Kujo builds exited 2 for a
  mode-000 file, diagnosed permission denial, skipped the FIFO and
  symlink and printed the single readable match.

## SHA-256 of the timed binaries

| Binary | Digest |
| --- | --- |
| Published | `13ffe52404c73c9fd5ca6e679e25c65f18eb431b51715914172a4d0fad2fc255` |
| Main | `7b24a7548aad9d2be048d58a736119f8e827bee79387373d6b8dbc4d30a4e408` |
| Candidate | `dc4bb519239af00f9d8d24d3925c7566f2d0f4f307638db1374e5530dd7aaa21` |
| rawgrep | `be60d1f23e68e057935d390cda545af67ad74a7659892811f63c3ca7aa1a9606` |
