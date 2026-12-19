# Fused parallel output spool writes

[CI run 49573696201](https://github.com/kujolang/kujo/actions/runs/49573696201) timed
optimized `91f528a09fab0e66e684006518f767ec2e5015f6` and `e6089e4051787b092f8d0b310607227e4c30eb8c` on the same Linux x64
runner (AMD EPYC 7763 64-Core Processor). The matching corpus and
all 26 benchmark commands are unchanged. Two warmups and 11 timed
samples followed equivalent status, stderr, and stdout checks. References
were Blood bgrep 0.1.7, ripgrep 16.0.0 at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2,
and GNU rgrep on the 17 equivalent workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 18/26 | 26/26 | 10/17 |
| New Kujo rg | 16/26 | 26/26 | 10/17 |
| Prior kujo grep | 4/26 | 23/26 | 10/17 |
| New kujo grep | 5/26 | 23/26 | 10/17 |

Blood still led or tied on `large-literal`, `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `repo-fn-output`, `repo-fn-file-list`, `kujo-source-tree`, `source-tree-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| tree-dense-four-threads | 43.199 | 26.396 | 29.560 |
| tree-dense-one-thread | 26.534 | 25.501 | 26.435 |
| common-prefixed-output | 58.534 | 86.738 | 64.980 |
| repo-fn-output | 4.307 | 4.343 | 4.332 |
| repo-fn-file-list | 3.058 | 3.060 | 3.003 |

## CPU profile and change

A scoped release build with debug symbols retained was sampled using
Linux `perf record -e cpu-clock:u -F 999` over 80 dense parallel
searches redirected to `/dev/null`. The prior binary spent 5.24% of
samples in the vector record appender plus 29.26% in the 0x197bc0–0x197c73 short-copy block in the guest's
glibc. The fused candidate reduced the sample share in that block to
0.17%. Disassembly shows those addresses are the head and tail vector
loads and stores. `LinePrefix::render` represented
9.07%, and the AVX2 byte search represented 9.64%. The samples and
fixture are recorded alongside the report.

For in-memory file spools, Kujo now reserves the complete record once,
copies the slices into the reserved region, and publishes the new length
after initialization. Fixed-width copies inline common short parts.
Allocation-heavy spools can reserve their existing per-worker limit in
one step after they grow past 128 KiB. File-level publication, spill
handling, and the direct serial stdout writer retain their existing
contracts. Independent review verified initialization and spill invariants.
The Linux unit test covers empty slices, copy width transitions, the
exact in-memory limit, and spill ordering.

The dense parallel benchmark flipped to a win against Blood, from
43.199 ms before to 26.396 ms after at a Blood median of 29.560 ms.
That wall-clock margin did not hold on every sink. The regular-file
control went from 29.479 to 40.901 ms, while process CPU fell from
34.662 to 33.496 ms. On discard, CPU fell from 17.354 to 16.267 ms
and wall time fell from 6.121 to 5.841 ms. Blood used 8.186 ms CPU
in that discard control. The remaining CPU difference is material.

Paired bootstrap intervals for CPU use 10,000 resamples of the 11
interleaved rounds. The fused-to-prior ratio was 0.939–0.988 for a
regular file, 0.944–0.979 on tmpfs, and 0.920–0.944 on discard.
The corresponding dense benchmark wall-time interval against the prior
build was 0.454–1.263. Minor faults were nearly flat, and allocation
traces showed four remaps instead of 16. The local scoped discard trial
measured a larger CPU reduction, from 28.292 to 23.236 ms.

The aggregate Blood score fell from 18/26 to 16/26 on this runner.
Both dense tree cases gained. Large literal, common prefixed output,
real-repository match output, and Kujo source tree lost. The code change
targets parallel spools, while the common prefixed workload takes the
serial stdout path. Its before/after wall ratio interval was 0.566–1.633.
In a separate controlled replay, the common prefixed discard wall medians
were 14.612 and 14.567 ms and the CPU ratio interval was 0.986–1.011.
The source-tree match-output and filename margins also remained narrow.

## CI output sink controls

Wall and CPU values are milliseconds. Faults are median minor faults per
process. Syscalls come from separate traces.

| Sink | Tool | Wall ms | CPU ms | Minor faults |
| --- | --- | ---: | ---: | ---: |
| regular | prior-kujo-rg | 29.479 | 34.662 | 2212 |
| regular | kujo-rg | 40.901 | 33.496 | 2214 |
| regular | bgrep | 28.211 | 24.686 | 422 |
| tmpfs | prior-kujo-rg | 14.558 | 26.374 | 2212 |
| tmpfs | kujo-rg | 14.226 | 25.141 | 2214 |
| tmpfs | bgrep | 16.804 | 16.668 | 423 |
| discard | prior-kujo-rg | 6.121 | 17.354 | 2216 |
| discard | kujo-rg | 5.841 | 16.267 | 2217 |
| discard | bgrep | 8.287 | 8.186 | 423 |

| Dense parallel syscall | Prior Kujo rg | New Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| mremap | 16 | 4 | 0 |
| mmap | 27 | 27 | 15 |
| munmap | 13 | 13 | 3 |
| futex | 34 | 37 | 0 |
| clone | 0 | 0 | 0 |
| clone3 | 3 | 3 | 0 |
| write | 8 | 8 | 33 |
| read | 8 | 8 | 50 |
| pread64 | 124 | 124 | 4 |

| Workload replay | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| common-output | 27.696 | 27.765 | 30.310 |
| common-prefixed-output | 51.392 | 51.810 | 54.553 |
| tree-sparse-one-thread | 11.018 | 11.059 | 9.955 |
| tree-sparse-line-count | 16.435 | 16.505 | 15.070 |
| tree-dense-one-thread | 23.231 | 22.806 | 24.509 |
| tree-dense-four-threads | 35.187 | 33.936 | 24.934 |
| repo-fn-output | 8.587 | 8.584 | 8.109 |
| repo-fn-file-list | 5.119 | 5.123 | 4.862 |
| kujo-source-tree | 3.753 | 3.793 | 3.722 |
| source-tree-file-list | 3.332 | 3.346 | 3.292 |

Separate GNU time trials recorded median peak RSS for the dense parallel
workload.

| Build | Median peak RSS MiB |
| --- | ---: |
| Prior Kujo rg | 12.38 |
| New Kujo rg | 12.50 |
| Blood | 5.50 |

## Scoped Linux development measurements

A separate Linux x64 VM used scoped release builds of the same search
modules. It ran a two-vCPU guest, an exact output multiset check, four
warmups, and 29 interleaved timings per tool and sink. The reserve-only,
safe initialized-buffer, and fused candidates were compared before CI.
These measurements isolate the optimization from the full CI comparison.

| Trial group | Sink | Build | Wall ms | CPU ms |
| --- | --- | --- | ---: | ---: |
| control | discard | baseline | 31.011 | 28.427 |
| control | discard | reserve | 29.641 | 26.972 |
| control | discard | memory | 31.021 | 28.218 |
| control | discard | blood | 23.521 | 20.714 |
| control | tmpfs | baseline | 51.969 | 39.536 |
| control | tmpfs | reserve | 48.001 | 38.046 |
| control | tmpfs | memory | 51.022 | 40.307 |
| control | tmpfs | blood | 63.963 | 30.661 |
| fused | discard | baseline | 26.418 | 28.292 |
| fused | discard | reserve | 25.868 | 27.765 |
| fused | discard | fused | 21.654 | 23.236 |
| fused | discard | blood | 21.321 | 20.629 |
| fused | tmpfs | baseline | 33.196 | 38.870 |
| fused | tmpfs | reserve | 33.678 | 39.984 |
| fused | tmpfs | fused | 30.570 | 34.235 |
| fused | tmpfs | blood | 31.907 | 30.645 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.357 | 1.380 | 2.647 | 2.623 | 1.420 | 2.510 | 0.950 |
| large-literal | 3.421 | 3.545 | 4.949 | 4.956 | 3.446 | 5.313 | 5.541 |
| large-no-match | 3.431 | 3.343 | 4.880 | 4.855 | 3.751 | 5.117 | 7.659 |
| large-literals | 3.733 | 3.683 | 5.265 | 5.223 | 3.947 | 6.058 | 9.102 |
| large-regex | 3.918 | 3.898 | 5.553 | 5.515 | 4.113 | 5.477 | 3.135 |
| common-count-lines | 6.247 | 6.247 | 7.588 | 7.722 | 8.143 | 21.619 | 11.243 |
| common-output | 28.816 | 28.480 | 32.705 | 30.387 | 31.583 | 51.503 | 45.160 |
| common-prefixed-output | 58.534 | 86.738 | 70.254 | 93.922 | 64.980 | 129.351 | 101.901 |
| standard-input | 3.641 | 3.702 | 5.076 | 5.144 | 4.015 | 5.281 | 5.734 |
| tree-one-thread | 3.264 | 3.276 | 4.668 | 4.687 | 3.034 | 6.531 | 2.636 |
| tree-four-threads | 2.614 | 2.631 | 3.955 | 3.980 | 2.653 | 6.286 | — |
| tree-sparse-one-thread | 11.347 | 11.378 | 12.784 | 12.945 | 10.268 | 13.420 | 10.349 |
| tree-sparse-four-threads | 5.462 | 5.490 | 6.858 | 6.840 | 5.294 | 9.207 | — |
| tree-sparse-line-count | 5.604 | 5.583 | 6.925 | 6.918 | 5.328 | 9.147 | — |
| tree-sparse-file-list | 2.515 | 2.494 | 3.738 | 3.786 | 2.622 | 4.548 | — |
| tree-dense-one-thread | 26.534 | 25.501 | 31.416 | 28.163 | 26.435 | 40.561 | 40.432 |
| tree-dense-four-threads | 43.199 | 26.396 | 27.358 | 26.826 | 29.560 | 47.282 | — |
| repo-fn-output | 4.307 | 4.343 | 5.779 | 5.863 | 4.332 | 12.131 | 13.445 |
| repo-fn-file-list | 3.058 | 3.060 | 4.485 | 4.428 | 3.003 | 11.237 | 3.027 |
| repo-fn-line-count | 3.323 | 3.344 | 4.891 | 4.777 | 3.672 | 11.759 | — |
| kujo-source-tree | 4.030 | 4.110 | 5.469 | 5.492 | 4.035 | 9.692 | — |
| tree-compressed-gzip | 3.316 | 3.403 | 5.028 | 5.056 | 3.984 | 20.347 | — |
| tree-compressed-zstd | 2.588 | 2.595 | 4.145 | 4.095 | 2.649 | 28.623 | — |
| fixed-pattern-file-1000 | 1.947 | 1.924 | 3.307 | 3.310 | 5.634 | 8.899 | 1.897 |
| fixed-pattern-file-10000 | 5.663 | 5.698 | 7.165 | 7.158 | 16.491 | 24.694 | 9.629 |
| source-tree-file-list | 3.604 | 3.613 | 5.038 | 4.982 | 3.556 | 4.605 | 3.512 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 236 | 0 | 0 | success |
| linux-x64 | 236 | 0 | 0 | success |
| macos-arm64 | 234 | 0 | 1 | success |
| macos-x64 | 234 | 0 | 1 | success |
| windows-x64 | 230 | 0 | 3 | success |

The first macOS ARM64 attempt was cancelled before a runner acquired the job. The retry passed on the same revision.

Shipcheck passed its gate with 12/16 checks
and 4 advisory warnings from the Rust repository scan.
RunLedger receipt `2026-12-15-gpt-6-profile-dense-parallel-search-cpu-and-qualify-the-same-26-benchmarks-001`.

- [Raw standard CI benchmark](evidence/fused-dense-output-spool-linux.json)
- [Raw output sink trials, profiles, and local controls](evidence/fused-dense-output-spool-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
