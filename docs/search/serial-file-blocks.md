# Batching numbered records for regular-file output

[CI run 50236047875](https://github.com/kujolang/kujo/actions/runs/50236047875) compared
optimized `67b981f4bee649d11eabb6505af3a381643fca5c` with `798adcf992d22ebe280676e25a53d4eb6485f0c2` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| Candidate Kujo rg | 24/26 | 26/26 | 13/17 |
| Prior kujo grep | 8/26 | 24/26 | 10/17 |
| Candidate kujo grep | 8/26 | 26/26 | 10/17 |

Kujo rg gained none and lost `repo-fn-file-list`, `tree-compressed-zstd` against Blood
on this runner. Blood led or tied on `repo-fn-file-list`, `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 150.477 | 148.928 | 160.095 |
| tree-four-threads | 1.790 | 1.810 | 1.915 |
| tree-dense-one-thread | 67.811 | 67.439 | 71.562 |
| tree-dense-four-threads | 68.853 | 69.057 | 71.652 |
| startup | 0.838 | 0.865 | 0.927 |
| large-literal | 2.559 | 2.607 | 2.833 |
| large-no-match | 2.386 | 2.392 | 3.224 |
| large-regex | 2.885 | 2.870 | 3.681 |
| common-count-lines | 2.830 | 2.955 | 8.961 |
| repo-fn-output | 4.776 | 4.755 | 5.037 |
| repo-fn-file-list | 2.326 | 2.389 | 2.385 |
| tree-compressed-gzip | 2.220 | 2.284 | 3.395 |
| tree-compressed-zstd | 1.933 | 2.013 | 2.000 |
| tree-sparse-one-thread | 4.269 | 4.290 | 4.693 |

## Implementation and scope

The [previous build](subtree-rule-handoff.md) ran alongside each trial.
The scoring, input corpora, output destinations and sample counts were
unchanged. All comparisons with the previous build use the paired binaries
on the same runner. Do not compare raw durations across different runners.

The [background writer](https://github.com/kujolang/kujo/actions/runs/50195216837)
won 26, 25 and 26 against Blood. The previous build won all three suites.
A single in-flight block kept memory bounded, but left write counts unchanged
and added 395 futex calls for prefixed output and 171 for dense serial.
Dense serial slowed by 3.37%, 3.42% and 3.51%. This experiment was removed,
including its thread and delayed error reporting.

The [second trial](https://github.com/kujolang/kujo/actions/runs/50198673565)
filled 512 KiB blocks for redirected numbered and byte-offset output.
Prefixed writes fell from 127 to 64, and dense serial from 57 to 29.
Dense serial saved 2.32%, 1.83% and 8.51% against prior Kujo.
Prefixed elapsed time differed by less than 0.1% in each pass.
Dense parallel slowed by 2.07%, 3.84% and 2.64%, with eight writes
in both traced builds. This version scored 24, 25 and 23 against Blood.

Limiting the larger buffer to explicitly serial and sorted output won
[26, 26 and 25](https://github.com/kujolang/kujo/actions/runs/50203380736)
and [25, 25 and 25](https://github.com/kujolang/kujo/actions/runs/50207420440)
against Blood. However, dense serial took 2.55%, 2.26%, 2.58%, 0.08%,
0.84% and 0.56% longer than the interleaved prior Kujo. The larger
allocation was rejected despite the lower syscall count.

[Filling the original 256 KiB blocks](https://github.com/kujolang/kujo/actions/runs/50211287132)
scored 23, 25 and 24. It left write counts unchanged and regressed both
target workloads on that runner. Those boundary changes were removed.
The [first formatter build](https://github.com/kujolang/kujo/actions/runs/50215444724)
did not propagate the batching capability through the heading writer.
Independent review caught this. Its timings cannot establish a batching gain.

The [unrestricted groups](https://github.com/kujolang/kujo/actions/runs/50217368822)
and [independent repeat](https://github.com/kujolang/kujo/actions/runs/50221262642)
scored 22, 21, 23 and 24, 25, 25 against Blood. Both targeted workloads
used less CPU than prior Kujo on all six passes, but the new groups could
shift a write boundary. The next trial limited grouping to available space.

[Serial batching with preserved flush boundaries](https://github.com/kujolang/kujo/actions/runs/50225401208)
and its [repeat](https://github.com/kujolang/kujo/actions/runs/50228177984)
scored 26, 26, 25 and 24, 23, 23. Both target cases used less median CPU
than the baseline in all six passes. Dense serial wall time was worse in
all six. The [memory-only isolation trial](https://github.com/kujolang/kujo/actions/runs/50232139511)
restored scalar writes to serial stdout. It scored 22, 23, 25, still taking
39.84%, 83.64% and 83.56% longer for prefixed output on that runner despite
a CPU difference under 2%. The memory spool saved 1.75%, 2.14% and 3.81%
of dense parallel CPU. These trials do not isolate disk latency from
scheduling or other wait time. They show why elapsed time and CPU time
must be checked separately.

The final build retains the baseline 256 KiB regular-file buffer. When the
scanner has proven a run of identical selected records, the formatter can
reuse ten encoded rows. It starts at a multiple of ten with at least 40
copies left, changes only the decimal digits above the units position
and falls back to individual rows for width changes and tails. A row must
fit in 512 bytes, limiting the active template to 5 KiB. The outer buffer
still absorbs the groups. This reduces formatter calls, not necessarily
kernel writes. The buffer must have room for the entire group.
Parallel memory spools use their remaining budget as the limit. Pipes,
terminals, pending heading separators and disk spools take the scalar path. There is no additional thread, new dependency or file
preallocation. The regression fixture checks the flushed and pending
bytes independently against scalar output, including an initial separator.
Local macOS testing used Rust 1.96.0 with static PCRE2 and checkout search
modules in the offline kujo-round28-reference harness. The linked workflow
reproduces full builds and comparisons.

### Write system calls in separate Linux replays

| Workload | Prior Kujo rg | Candidate Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 127 | 127 | 67 |
| tree-dense-one-thread | 57 | 57 | 33 |
| tree-dense-four-threads | 8 | 8 | 33 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 63.392 | 13.559 |
| regular | kujo-rg | 62.769 | 12.904 |
| regular | bgrep | 66.965 | 17.229 |
| tmpfs | prior-kujo-rg | 7.963 | 7.892 |
| tmpfs | kujo-rg | 7.445 | 7.372 |
| tmpfs | bgrep | 11.510 | 11.400 |
| discard | prior-kujo-rg | 3.190 | 3.134 |
| discard | kujo-rg | 3.204 | 3.140 |
| discard | bgrep | 6.692 | 6.606 |

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Standalone Kujo rg won 24, 25 and 26 against Blood. The previous build
won 26, 25 and 26. Repository listing lost twice, Zstandard once.
All four output scenarios beat Blood in every pass. Only common line
counting and both large pattern-file cases saved at least 50% throughout.
Geometric mean time saved versus Blood was 21.52%, 21.71% and 21.60%.
Across the suite the candidate took 0.97%, 1.37% and 1.07% longer than
prior Kujo by geometric mean. This is a targeted CPU improvement with an
unresolved regular-file wait cost, not a suite-wide speedup.

The primary prefixed case took 148.928 ms with 29.064 ms of CPU.
Dense serial took 67.439 ms with 13.717 ms of CPU. The difference
includes scheduling and filesystem waits. These measurements do not
attribute it to any particular kernel mechanism. Dense serial saved
0.18–0.60% elapsed against prior Kujo. Prefixed ranged from 0.08%
slower to 1.03% faster. Dense parallel used less CPU but took 0.05–0.30%
longer. The 50% elapsed goal remains open. All three passes used one
Linux x64 runner. Other platforms verified compatibility only.

### CPU and elapsed time on the scored workloads

CPU is the median of user plus system time per sample. Elapsed time includes waiting. Times are milliseconds.

| Workload | Pass | CPU prior | CPU now | CPU saved | Elapsed prior | Elapsed now | Elapsed saved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| common-prefixed-output | 1 | 30.910 | 29.064 | 5.97% | 150.477 | 148.928 | 1.03% |
| common-prefixed-output | 2 | 30.542 | 29.691 | 2.79% | 149.675 | 149.798 | -0.08% |
| common-prefixed-output | 3 | 30.363 | 29.084 | 4.21% | 149.922 | 149.834 | 0.06% |
| tree-dense-one-thread | 1 | 14.162 | 13.717 | 3.14% | 67.811 | 67.439 | 0.55% |
| tree-dense-one-thread | 2 | 14.302 | 13.998 | 2.13% | 67.889 | 67.769 | 0.18% |
| tree-dense-one-thread | 3 | 13.812 | 13.410 | 2.91% | 67.626 | 67.222 | 0.60% |
| tree-dense-four-threads | 1 | 22.020 | 21.651 | 1.68% | 68.853 | 69.057 | -0.30% |
| tree-dense-four-threads | 2 | 22.260 | 21.993 | 1.20% | 69.416 | 69.450 | -0.05% |
| tree-dense-four-threads | 3 | 22.214 | 21.897 | 1.43% | 69.074 | 69.106 | -0.05% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.865 | 0.927 | 6.77% | 3.27% | 4.96% | 4.96% |
| large-literal | 2.607 | 2.833 | 8.00% | 10.63% | 8.23% | 8.23% |
| large-no-match | 2.392 | 3.224 | 25.80% | 27.18% | 26.21% | 26.21% |
| large-literals | 2.966 | 3.600 | 17.62% | 21.50% | 19.53% | 19.53% |
| large-regex | 2.870 | 3.681 | 22.04% | 22.21% | 22.79% | 22.21% |
| common-count-lines | 2.955 | 8.961 | 67.02% | 67.51% | 67.44% | 67.44% |
| common-output | 72.866 | 80.821 | 9.84% | 9.82% | 8.79% | 9.82% |
| common-prefixed-output | 148.928 | 160.095 | 6.98% | 6.47% | 7.11% | 6.98% |
| standard-input | 2.646 | 3.495 | 24.28% | 25.70% | 23.11% | 24.28% |
| tree-one-thread | 1.811 | 1.850 | 2.10% | 3.46% | 2.34% | 2.34% |
| tree-four-threads | 1.810 | 1.915 | 5.47% | 1.34% | 0.09% | 1.34% |
| tree-sparse-one-thread | 4.290 | 4.693 | 8.60% | 7.83% | 6.21% | 7.83% |
| tree-sparse-four-threads | 3.009 | 3.234 | 6.97% | 6.70% | 10.20% | 6.97% |
| tree-sparse-line-count | 3.024 | 3.347 | 9.64% | 8.15% | 8.99% | 8.99% |
| tree-sparse-file-list | 1.911 | 2.024 | 5.62% | 2.40% | 2.93% | 2.93% |
| tree-dense-one-thread | 67.439 | 71.562 | 5.76% | 6.06% | 6.04% | 6.04% |
| tree-dense-four-threads | 69.057 | 71.652 | 3.62% | 3.33% | 3.34% | 3.34% |
| repo-fn-output | 4.755 | 5.037 | 5.60% | 2.49% | 3.89% | 3.89% |
| repo-fn-file-list | 2.389 | 2.385 | -0.19% | -1.03% | 1.35% | -0.19% |
| repo-fn-line-count | 2.580 | 2.880 | 10.40% | 9.89% | 8.26% | 9.89% |
| kujo-source-tree | 2.778 | 2.916 | 4.74% | 6.21% | 8.39% | 6.21% |
| tree-compressed-gzip | 2.284 | 3.395 | 32.72% | 31.42% | 32.19% | 32.19% |
| tree-compressed-zstd | 2.013 | 2.000 | -0.67% | 3.06% | 5.91% | 3.06% |
| fixed-pattern-file-1000 | 1.267 | 3.933 | 67.78% | 69.42% | 67.59% | 67.78% |
| fixed-pattern-file-10000 | 2.589 | 11.793 | 78.04% | 78.51% | 77.88% | 78.04% |
| source-tree-file-list | 2.374 | 2.610 | 9.04% | 9.22% | 12.17% | 9.22% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 72 / 5 | 72 / 5 | 4 / 70 |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |
| tree-dense-one-thread | 124 / 7 | 124 / 7 | 4 / 50 |
| tree-dense-four-threads | 124 / 7 | 124 / 7 | 4 / 50 |
| large-literal | 72 / 5 | 72 / 5 | 4 / 70 |
| large-no-match | 72 / 5 | 72 / 5 | 4 / 70 |
| large-regex | 72 / 11 | 72 / 11 | 4 / 70 |
| repo-fn-output | 391 / 18 | 391 / 18 | 4 / 205 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-gzip | 84 / 13 | 84 / 13 | 4 / 122 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-sparse-one-thread | 4 / 2533 | 4 / 2533 | 4 / 2530 |

| Build | Repository payload | EOF | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 225 | 162 | 0 |
| bgrep | 194 | 4 | 0 |

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.



| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.865 | 0.927 | 6.77% | 1.07× | -3.19% | 0.998–1.174 |
| large-literal | 2.607 | 2.833 | 8.00% | 1.09× | -1.86% | 0.986–1.052 |
| large-no-match | 2.392 | 3.224 | 25.80% | 1.35× | -0.26% | 0.974–1.016 |
| large-literals | 2.966 | 3.600 | 17.62% | 1.21× | 0.21% | 0.975–1.029 |
| large-regex | 2.870 | 3.681 | 22.04% | 1.28× | 0.54% | 0.968–1.040 |
| common-count-lines | 2.955 | 8.961 | 67.02% | 3.03× | -4.43% | 0.991–1.073 |
| common-output | 72.866 | 80.821 | 9.84% | 1.11× | 0.27% | 0.991–1.007 |
| common-prefixed-output | 148.928 | 160.095 | 6.98% | 1.07× | 1.03% | 0.973–1.004 |
| standard-input | 2.646 | 3.495 | 24.28% | 1.32× | 0.70% | 0.968–1.023 |
| tree-one-thread | 1.811 | 1.850 | 2.10% | 1.02× | -1.58% | 0.991–1.077 |
| tree-four-threads | 1.810 | 1.915 | 5.47% | 1.06× | -1.11% | 0.983–1.029 |
| tree-sparse-one-thread | 4.290 | 4.693 | 8.60% | 1.09× | -0.49% | 0.993–1.029 |
| tree-sparse-four-threads | 3.009 | 3.234 | 6.97% | 1.07× | -0.25% | 0.962–1.043 |
| tree-sparse-line-count | 3.024 | 3.347 | 9.64% | 1.11× | -0.68% | 0.976–1.118 |
| tree-sparse-file-list | 1.911 | 2.024 | 5.62% | 1.06× | -2.09% | 1.004–1.052 |
| tree-dense-one-thread | 67.439 | 71.562 | 5.76% | 1.06× | 0.55% | 0.987–0.999 |
| tree-dense-four-threads | 69.057 | 71.652 | 3.62% | 1.04× | -0.30% | 0.987–1.007 |
| repo-fn-output | 4.755 | 5.037 | 5.60% | 1.06× | 0.45% | 0.952–1.056 |
| repo-fn-file-list | 2.389 | 2.385 | -0.19% | 1.00× | -2.70% | 0.988–1.064 |
| repo-fn-line-count | 2.580 | 2.880 | 10.40% | 1.12× | -0.26% | 0.974–1.025 |
| kujo-source-tree | 2.778 | 2.916 | 4.74% | 1.05× | -0.37% | 0.986–1.048 |
| tree-compressed-gzip | 2.284 | 3.395 | 32.72% | 1.49× | -2.87% | 0.946–1.088 |
| tree-compressed-zstd | 2.013 | 2.000 | -0.67% | 0.99× | -4.12% | 1.020–1.073 |
| fixed-pattern-file-1000 | 1.267 | 3.933 | 67.78% | 3.10× | -0.96% | 0.980–1.058 |
| fixed-pattern-file-10000 | 2.589 | 11.793 | 78.04% | 4.55× | -1.18% | 0.969–1.057 |
| source-tree-file-list | 2.374 | 2.610 | 9.04% | 1.10× | -0.65% | 0.985–1.029 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 2.234 | 2.258 | 2.307 | 0.971–1.033 |
| tree-four-threads | 1.825 | 1.777 | 1.870 | 0.944–0.999 |
| tree-one-thread | 1.848 | 1.769 | 1.851 | 0.897–1.004 |
| tree-sparse-one-thread | 4.828 | 4.148 | 4.601 | 0.808–0.898 |
| tree-sparse-four-threads | 3.201 | 2.924 | 3.168 | 0.874–0.931 |
| tree-sparse-line-count | 3.187 | 2.917 | 3.265 | 0.861–0.940 |
| kujo-source-tree | 2.794 | 2.749 | 2.935 | 0.948–0.995 |
| source-tree-file-list | 2.534 | 2.334 | 2.672 | 0.872–0.944 |
| tree-dense-four-threads | 68.971 | 69.192 | 71.656 | 1.001–1.005 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 140.953 | 28.711 |
| regular | kujo-rg | 139.484 | 27.433 |
| regular | bgrep | 150.891 | 37.533 |
| tmpfs | prior-kujo-rg | 18.258 | 18.082 |
| tmpfs | kujo-rg | 16.920 | 16.810 |
| tmpfs | bgrep | 26.806 | 26.673 |
| discard | prior-kujo-rg | 6.021 | 5.942 |
| discard | kujo-rg | 5.960 | 5.890 |
| discard | bgrep | 14.609 | 14.528 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.284 | 2.296 | 2.480 |
| large-no-match | 2.308 | 2.346 | 3.097 |
| large-regex | 2.800 | 2.676 | 3.498 |
| common-prefixed-output | 28.865 | 27.311 | 37.169 |
| tree-one-thread | 1.507 | 1.510 | 1.598 |
| tree-four-threads | 2.745 | 2.699 | 2.823 |
| tree-sparse-one-thread | 4.012 | 4.042 | 4.385 |
| tree-sparse-four-threads | 7.243 | 7.299 | 7.857 |
| tree-sparse-line-count | 7.366 | 7.345 | 8.128 |
| tree-dense-one-thread | 13.399 | 12.961 | 17.236 |
| tree-dense-four-threads | 21.544 | 21.011 | 17.420 |
| repo-fn-output | 5.971 | 6.034 | 6.060 |
| repo-fn-file-list | 3.584 | 3.600 | 3.460 |
| kujo-source-tree | 2.518 | 2.529 | 2.772 |
| tree-compressed-gzip | 4.280 | 4.396 | 3.144 |
| tree-compressed-zstd | 3.164 | 3.244 | 1.764 |
| source-tree-file-list | 2.158 | 2.186 | 2.362 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.838 | 0.865 | 1.609 | 1.588 | 0.927 | 1.810 | 0.610 |
| large-literal | 2.559 | 2.607 | 3.528 | 3.629 | 2.833 | 3.893 | 5.841 |
| large-no-match | 2.386 | 2.392 | 3.392 | 3.352 | 3.224 | 3.451 | 8.151 |
| large-literals | 2.972 | 2.966 | 3.939 | 3.906 | 3.600 | 5.078 | 8.542 |
| large-regex | 2.885 | 2.870 | 3.955 | 3.922 | 3.681 | 3.939 | 2.492 |
| common-count-lines | 2.830 | 2.955 | 3.851 | 3.894 | 8.961 | 16.035 | 9.694 |
| common-output | 73.065 | 72.866 | 74.546 | 73.929 | 80.821 | 92.907 | 86.718 |
| common-prefixed-output | 150.477 | 148.928 | 152.458 | 150.474 | 160.095 | 191.899 | 187.947 |
| standard-input | 2.665 | 2.646 | 3.717 | 3.691 | 3.495 | 4.414 | 5.851 |
| tree-one-thread | 1.783 | 1.811 | 2.695 | 2.688 | 1.850 | 3.502 | 1.576 |
| tree-four-threads | 1.790 | 1.810 | 2.790 | 2.688 | 1.915 | 4.509 | — |
| tree-sparse-one-thread | 4.269 | 4.290 | 5.396 | 5.456 | 4.693 | 6.201 | 4.292 |
| tree-sparse-four-threads | 3.001 | 3.009 | 4.020 | 4.019 | 3.234 | 6.593 | — |
| tree-sparse-line-count | 3.004 | 3.024 | 3.979 | 3.980 | 3.347 | 5.627 | — |
| tree-sparse-file-list | 1.871 | 1.911 | 2.895 | 2.830 | 2.024 | 3.799 | — |
| tree-dense-one-thread | 67.811 | 67.439 | 69.414 | 69.183 | 71.562 | 83.691 | 82.583 |
| tree-dense-four-threads | 68.853 | 69.057 | 70.407 | 70.289 | 71.652 | 73.851 | — |
| repo-fn-output | 4.776 | 4.755 | 6.053 | 5.918 | 5.037 | 12.173 | 16.324 |
| repo-fn-file-list | 2.326 | 2.389 | 3.425 | 3.443 | 2.385 | 9.426 | 2.183 |
| repo-fn-line-count | 2.574 | 2.580 | 3.679 | 3.630 | 2.880 | 9.552 | — |
| kujo-source-tree | 2.768 | 2.778 | 3.715 | 3.803 | 2.916 | 7.644 | — |
| tree-compressed-gzip | 2.220 | 2.284 | 3.219 | 3.342 | 3.395 | 14.537 | — |
| tree-compressed-zstd | 1.933 | 2.013 | 2.987 | 3.003 | 2.000 | 19.034 | — |
| fixed-pattern-file-1000 | 1.255 | 1.267 | 2.126 | 2.197 | 3.933 | 6.797 | 1.439 |
| fixed-pattern-file-10000 | 2.559 | 2.589 | 3.686 | 3.696 | 11.793 | 20.877 | 8.011 |
| source-tree-file-list | 2.359 | 2.374 | 3.289 | 3.238 | 2.610 | 3.247 | 2.629 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review flagged delayed write errors for open streams in the
discarded background writer. The final implementation is synchronous.
All 95 local macOS x64 search tests passed, including the real heading wrapper,
separator emission, decimal carries up to u64::MAX, partial groups,
short writes, errors, exact spool limits, disk spills and buffer selection. The general walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-18-gpt-6-overlap-regular-file-writes-with-search-and-verify-prefixed-and-dense-output-001`.

- [Raw standard CI benchmark](evidence/serial-file-blocks-linux.json)
- [Raw controls and traces](evidence/serial-file-blocks-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
