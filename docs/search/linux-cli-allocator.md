# Linux CLI allocator and native search

The 42.66% increase in built-in search time at dcd9b67c came from
the GNU/Linux CLI allocator change in 489e29a5. The executable used
mimalloc for every invocation, including short grep runs. The standalone
binary did not use that global allocator. The production fix is the
system allocator, independently restored in 8048e975 on main by
[PR 31](https://github.com/kujolang/kujo/pull/31). After reconciling
the two changes, the production sources and dependency graph at eaa24628
match adc351a7. The remaining changes add regression measurements and
evidence. No search flags, matching logic or timing rules changed.

## Isolating the cost

- Runs 145 and 146 used a post-timing control that rebuilt the same
  dcd9b67c source without its global allocator declaration. Startup
  dropped from 2.061 to 1.544 ms and 3.563 to 2.757 ms. Matching file
  listing dropped from 3.771 to 2.630 ms and 6.144 to 4.411 ms.
  A separate 20,000-record allocation batch took 56.029 vs 55.024 ms
  and 77.056 vs 74.847 ms. The system allocator can cost time on longer
  batches. These controls are outside the 26 scored workloads.
- The prior build requested MADV_HUGEPAGE on a 1 GiB virtual region.
  This is address space, not resident memory. Disabling huge pages via
  MIMALLOC_ALLOW_THP=0 on the same binary helped but did not recover
  the entire loss. The traces do not split the remaining cost between
  allocator startup, worker allocations and teardown.
- In runs 150 and 151, switching the CLI to the system allocator with
  the same dependency graph saved 31.03% across 156 paired measurements
  against dcd9b67c. Recovering a 42.66% slowdown takes 29.90% savings.
  Run 152 measured 0.02% savings against the pre-regression 0976621e.
  The standalone rg SHA-256 was identical before and after in both
  runs 150 and 151. Measured standalone time increased 1.60% even with
  byte-identical binaries, illustrating run-to-run variation.
- The integrated build includes other CLI changes from PR 31. Its
  additional gains cannot be assigned solely to the allocator.

## Integrated build

Both runs used eaa246287b69ea16a21514d7c4cc45cc43cde66e. Each ran
three rotating passes with two warmups and eleven samples per tool.
The legacy control is kept separate. Totals use the geometric mean
of all paired time ratios. Workload rows show median milliseconds
and the median of paired percentages, so displayed times may yield
slightly different percentages. Positive savings favor the candidate.

| Run | Baseline | Built-in wins | Built-in saved | Standalone saved | Standalone vs Blood | Standalone vs ripgrep |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 153 | dcd9b67c merged search | 78/78 | 33.20% | 5.10% | 74/78 | 78/78 |
| 154 | 0976621e pre-regression | 78/78 | 6.83% | 2.49% | 78/78 | 78/78 |

### Run 153

| Workload | Prior grep ms | New grep ms | Grep saved | New rg ms | rg saved | rg saved vs Blood |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 2.443 | 1.336 | +45.33% | 0.703 | +15.55% | +11.03% |
| large-literal | 4.603 | 3.741 | +22.84% | 2.627 | +3.36% | +10.73% |
| large-no-match | 4.581 | 3.302 | +30.33% | 2.458 | -2.17% | +24.57% |
| large-literals | 5.066 | 3.243 | +36.00% | 2.720 | +0.26% | +10.83% |
| large-regex | 5.187 | 3.881 | +21.34% | 2.958 | +10.55% | +9.95% |
| common-count-lines | 5.077 | 3.630 | +34.96% | 2.558 | +9.41% | +58.69% |
| common-output | 9.618 | 7.949 | +18.75% | 7.000 | +2.05% | +39.03% |
| common-prefixed-output | 16.290 | 13.171 | +20.18% | 12.135 | +1.46% | +36.30% |
| standard-input | 4.817 | 3.719 | +22.79% | 2.737 | -4.71% | +6.22% |
| tree-one-thread | 3.013 | 2.305 | +24.00% | 1.336 | +8.08% | +16.86% |
| tree-four-threads | 3.632 | 2.176 | +40.17% | 1.218 | +17.46% | +19.31% |
| tree-sparse-one-thread | 5.199 | 3.876 | +25.44% | 2.972 | -1.58% | +5.70% |
| tree-sparse-four-threads | 5.062 | 2.638 | +48.43% | 1.894 | +6.45% | +16.51% |
| tree-sparse-line-count | 4.985 | 2.741 | +46.03% | 2.136 | -8.20% | +9.09% |
| tree-sparse-file-list | 3.391 | 2.019 | +40.17% | 1.245 | +1.99% | +11.16% |
| tree-dense-one-thread | 8.460 | 6.535 | +22.76% | 5.778 | -0.52% | +32.74% |
| tree-dense-four-threads | 8.838 | 7.218 | +18.51% | 6.397 | +1.21% | +26.59% |
| repo-fn-output | 5.495 | 2.943 | +43.32% | 2.157 | -12.18% | -6.44% |
| repo-fn-file-list | 4.259 | 2.620 | +38.48% | 1.614 | +16.92% | +21.29% |
| repo-fn-line-count | 4.707 | 2.744 | +44.76% | 1.882 | +8.61% | +17.21% |
| kujo-source-tree | 4.083 | 2.997 | +28.77% | 2.095 | +1.42% | +4.68% |
| tree-compressed-gzip | 4.026 | 2.151 | +46.56% | 1.535 | +4.21% | +29.84% |
| tree-compressed-zstd | 3.468 | 2.115 | +39.01% | 1.260 | +8.10% | +18.66% |
| fixed-pattern-file-1000 | 2.484 | 1.490 | +40.13% | 0.774 | +15.30% | +74.88% |
| fixed-pattern-file-10000 | 3.359 | 2.433 | +27.14% | 1.674 | +4.30% | +77.90% |
| source-tree-file-list | 3.286 | 2.457 | +23.87% | 1.769 | +10.81% | +14.36% |

### Run 154

| Workload | Prior grep ms | New grep ms | Grep saved | New rg ms | rg saved | rg saved vs Blood |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.780 | 1.560 | +12.40% | 0.842 | +5.67% | +8.34% |
| large-literal | 3.492 | 3.251 | +6.88% | 2.337 | +1.85% | +14.24% |
| large-no-match | 3.637 | 3.355 | +7.74% | 2.483 | +1.34% | +28.22% |
| large-literals | 3.870 | 3.641 | +5.91% | 2.674 | +2.18% | +23.23% |
| large-regex | 3.859 | 3.570 | +7.62% | 2.622 | +3.09% | +24.67% |
| common-count-lines | 3.957 | 3.730 | +7.29% | 2.692 | +1.76% | +69.46% |
| common-output | 12.871 | 12.574 | +2.00% | 11.475 | -0.32% | +38.86% |
| common-prefixed-output | 21.807 | 21.754 | +0.24% | 20.441 | +0.39% | +33.82% |
| standard-input | 3.414 | 3.202 | +6.22% | 2.337 | +3.62% | +27.50% |
| tree-one-thread | 2.580 | 2.337 | +9.27% | 1.527 | +4.63% | +9.87% |
| tree-four-threads | 2.631 | 2.387 | +9.40% | 1.596 | +3.59% | +8.91% |
| tree-sparse-one-thread | 5.112 | 4.851 | +5.10% | 4.041 | +1.10% | +7.81% |
| tree-sparse-four-threads | 3.780 | 3.584 | +5.86% | 2.717 | +2.87% | +10.37% |
| tree-sparse-line-count | 3.820 | 3.656 | +4.49% | 2.765 | +2.49% | +11.60% |
| tree-sparse-file-list | 2.629 | 2.410 | +7.30% | 1.646 | +2.27% | +8.10% |
| tree-dense-one-thread | 10.742 | 10.361 | +2.55% | 9.388 | -0.07% | +31.72% |
| tree-dense-four-threads | 11.530 | 11.327 | +1.59% | 10.155 | +0.71% | +24.29% |
| repo-fn-output | 4.025 | 3.744 | +5.74% | 2.801 | +1.77% | +7.87% |
| repo-fn-file-list | 3.188 | 2.927 | +8.85% | 2.020 | +3.08% | +4.12% |
| repo-fn-line-count | 3.566 | 3.285 | +6.82% | 2.373 | +1.50% | +13.05% |
| kujo-source-tree | 3.630 | 3.421 | +5.93% | 2.510 | +1.40% | +6.03% |
| tree-compressed-gzip | 3.053 | 2.784 | +9.05% | 1.966 | +3.27% | +37.10% |
| tree-compressed-zstd | 2.899 | 2.521 | +10.03% | 1.711 | +1.13% | +10.11% |
| fixed-pattern-file-1000 | 2.027 | 1.859 | +11.13% | 1.071 | +3.18% | +71.86% |
| fixed-pattern-file-10000 | 3.414 | 3.257 | +6.49% | 2.371 | +2.17% | +79.88% |
| source-tree-file-list | 3.243 | 2.977 | +8.18% | 2.143 | +2.40% | +12.07% |

## Reproduce

Dispatch [native search qualification](../../.github/workflows/native-search-qualification.yml)
at eaa24628 with both EOF experiments off. Run once with the default
baseline and once with pre_merge_baseline enabled. The CI summary now
checks the built-in and standalone medians against raw samples and shows
both changes. Linux x64 runs the performance comparison. Each final
matrix passed 1,232 differential cases with zero failures and five skips
on Linux and macOS x64/ARM64 and Windows x64. The skipped cases cover
non-UTF-8 filenames on macOS and Windows and two unavailable Windows
compression helpers.

The post-timing allocator control rotates builds, checks output equality
(including the multiset of NUL-delimited paths) and captures advice and
process policy calls separately from timing. The bundles include control
samples, traces, differential counts and all four benchmark reports.

| Run | Workflow | Commit | Evidence |
| --- | --- | --- | --- |
| 145 | [CI 50445151194](https://github.com/kujolang/kujo/actions/runs/50445151194) | eb32c3c3 | [Raw results](evidence/allocator-145.json.gz) |
| 146 | [CI 50445175495](https://github.com/kujolang/kujo/actions/runs/50445175495) | eb32c3c3 | [Raw results](evidence/allocator-146.json.gz) |
| 150 | [CI 50454320611](https://github.com/kujolang/kujo/actions/runs/50454320611) | 414f3c5d | [Raw results](evidence/allocator-150.json.gz) |
| 151 | [CI 50454343341](https://github.com/kujolang/kujo/actions/runs/50454343341) | 414f3c5d | [Raw results](evidence/allocator-151.json.gz) |
| 152 | [CI 50457109996](https://github.com/kujolang/kujo/actions/runs/50457109996) | 414f3c5d | [Raw results](evidence/allocator-152.json.gz) |
| 153 | [CI 50459828213](https://github.com/kujolang/kujo/actions/runs/50459828213) | eaa24628 | [Raw results](evidence/allocator-153.json.gz) |
| 154 | [CI 50459849301](https://github.com/kujolang/kujo/actions/runs/50459849301) | eaa24628 | [Raw results](evidence/allocator-154.json.gz) |
