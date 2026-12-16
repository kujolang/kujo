# Bounded memory for short literal counts

[CI run 49892978577](https://github.com/kujolang/kujo/actions/runs/49892978577) compared
optimized `9557d1a9f73e9a7f589674011637a43bc1e70279` with `3aa236421dbac77bb7958f9beec0d69724f1b7b0` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 24/26 | 26/26 | 14/17 |
| New Kujo rg | 23/26 | 26/26 | 13/17 |
| Prior kujo grep | 7/26 | 23/26 | 10/17 |
| New kujo grep | 6/26 | 23/26 | 10/17 |

Kujo rg gained none and lost `common-prefixed-output` against Blood
on this runner. Blood led or tied on `common-output`, `common-prefixed-output`, `tree-dense-four-threads`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.344 | 3.334 | 3.362 |
| tree-compressed-zstd | 2.547 | 2.577 | 2.581 |
| tree-one-thread | 2.845 | 2.829 | 2.867 |
| common-prefixed-output | 50.617 | 88.802 | 72.806 |
| repo-fn-output | 4.244 | 4.280 | 4.409 |
| repo-fn-file-list | 2.940 | 2.983 | 2.986 |
| source-tree-file-list | 3.279 | 3.267 | 3.438 |
| tree-sparse-one-thread | 9.826 | 9.894 | 10.052 |
| tree-sparse-four-threads | 4.995 | 4.990 | 5.158 |
| tree-dense-four-threads | 43.353 | 41.142 | 26.430 |
| kujo-source-tree | 3.711 | 3.784 | 3.912 |

## Changes under test

The [prior implementation](positioned-reads.md) accumulated unfinished
records until a newline or EOF, even after excluding all possible hits.
A single unanchored literal up to 64 bytes now retains at most 63 bytes
between chunks. A confirmed hit counts immediately and suppresses further
hits until a newline. The existing ordered NUL and first-byte probe can
exclude an entire chunk when no prefix or earlier hit needs attention.
The skip-binary path retains its previous behavior, since a later NUL
can invalidate the unfinished record. The existing reader still handles
NUL conversion, offset accounting and EOF. Regex, multi-pattern, context
and match output paths are unchanged. No timing or fixture changes.

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.

Standalone Kujo won 23/26 against Blood, compared with 24/26 for the
previous build on this runner. The geometric mean of the 26 Kujo/Blood
ratios was 0.8643, equivalent to 13.57% lower time. Three cases met
the 50% savings target. Large literal saved 0.82% against Blood and
0.30% against prior Kujo. Its paired interval includes parity. The
separate walker control reversed that win. This is a memory improvement
for long records, with no established general speedup.

All three losses involved writing output. None invokes the new count
loop. The main prefixed case measured 88.802 ms versus 50.617 ms for
prior Kujo, with individual Kujo samples spanning 47 to 104 ms. On the
separate regular-file replay the two Kujo versions took 84.805 and
84.752 ms, respectively, versus 87.619 ms for Blood. The wide spread
precludes attributing the difference to the patch. The Kujo source
tree count was 1.96% slower than prior Kujo, with a nominal ratio
interval of 1.003–1.036. That possible regression remains open.

Dense parallel output took 41.142 ms versus Blood's 26.430 ms. The
separate regular-file replay reversed the result at 24.857 versus
31.482 ms. Kujo still used 31.359 ms of CPU versus 24.568 ms for Blood.
The discard replay measured 5.104 versus 8.177 ms wall time. The
trace recorded eight writes and 31 futex calls. Trace timings include
instrumentation and concurrent waits. They cannot be added to untraced
wall time. No replay replaces a main-suite result.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.331 | 1.371 | 2.90% | 1.03× | 0.54% | 0.977–1.008 |
| large-literal | 3.334 | 3.362 | 0.82% | 1.01× | 0.30% | 0.979–1.055 |
| large-no-match | 3.176 | 3.418 | 7.09% | 1.08× | -0.17% | 0.945–1.005 |
| large-literals | 3.462 | 3.776 | 8.32% | 1.09× | 2.14% | 0.960–1.014 |
| large-regex | 3.700 | 3.910 | 5.37% | 1.06× | 0.06% | 0.977–1.011 |
| common-count-lines | 3.531 | 7.929 | 55.46% | 2.25× | -1.38% | 0.983–1.026 |
| common-output | 35.126 | 30.808 | -14.02% | 0.88× | 7.91% | 0.606–1.268 |
| common-prefixed-output | 88.802 | 72.806 | -21.97% | 0.82× | -75.44% | 0.726–1.873 |
| standard-input | 3.290 | 3.738 | 12.01% | 1.14× | -0.60% | 0.978–1.013 |
| tree-one-thread | 2.829 | 2.867 | 1.30% | 1.01× | 0.54% | 0.985–1.019 |
| tree-four-threads | 2.584 | 2.610 | 1.00% | 1.01× | -0.48% | 0.987–1.152 |
| tree-sparse-one-thread | 9.894 | 10.052 | 1.57% | 1.02× | -0.70% | 0.996–1.024 |
| tree-sparse-four-threads | 4.990 | 5.158 | 3.26% | 1.03× | 0.12% | 0.988–1.012 |
| tree-sparse-line-count | 5.034 | 5.204 | 3.28% | 1.03× | 0.02% | 0.993–1.013 |
| tree-sparse-file-list | 2.500 | 2.596 | 3.71% | 1.04× | 1.66% | 0.965–1.016 |
| tree-dense-one-thread | 23.702 | 27.099 | 12.54% | 1.14× | -2.51% | 0.824–1.123 |
| tree-dense-four-threads | 41.142 | 26.430 | -55.67% | 0.64× | 5.10% | 0.501–1.245 |
| repo-fn-output | 4.280 | 4.409 | 2.94% | 1.03× | -0.83% | 0.989–1.024 |
| repo-fn-file-list | 2.983 | 2.986 | 0.10% | 1.00× | -1.46% | 0.987–1.031 |
| repo-fn-line-count | 3.277 | 3.657 | 10.38% | 1.12× | -0.64% | 0.995–1.026 |
| kujo-source-tree | 3.784 | 3.912 | 3.26% | 1.03× | -1.96% | 1.003–1.036 |
| tree-compressed-gzip | 3.271 | 3.819 | 14.34% | 1.17× | -2.77% | 0.997–1.055 |
| tree-compressed-zstd | 2.577 | 2.581 | 0.15% | 1.00× | -1.16% | 0.968–1.043 |
| fixed-pattern-file-1000 | 1.703 | 5.514 | 69.11% | 3.24× | 1.06% | 0.974–1.020 |
| fixed-pattern-file-10000 | 3.325 | 15.544 | 78.61% | 4.68× | -0.23% | 0.984–1.029 |
| source-tree-file-list | 3.267 | 3.438 | 4.96% | 1.05× | 0.36% | 0.981–1.008 |

## Isolated long-line experiment

On Intel macOS a small Rust 1.96 optimized harness compared the actual new
counter with a model of the old pending-line algorithm. Both used the same
memchr2 prefilter, an 8 MiB in-memory unterminated line and 64 KiB slices.
It alternated order for 21 timed pairs after three warmups. These are
component measurements, excluding file I/O and startup. Retained bytes
measure the largest pending payload between chunks, not RSS. The old
algorithm retained 8,388,608 bytes in every case. These results are
outside the 26-workload comparison and do not measure Blood.

| Literal placement | Prior model ms | New counter ms | New peak retained bytes |
| --- | ---: | ---: | ---: |
| Absent | 12.497 | 1.387 | 0 |
| Early | 11.994 | 1.172 | 0 |
| Partial prefix on every boundary | 15.044 | 1.915 | 5 |
| Split across a boundary | 11.342 | 1.388 | 2 |

The controls JSON includes the harness source and CSV rows in the order
case, round, implementation (0 prior model, 1 new), hits, peak retained
bytes, nanoseconds. Build with rustc 1.96, edition 2021, -O and memchr
2.8.3 with std and alloc. Compile with --test for the randomized checks.

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.117 | 2.889 | 2.944 | 0.910–0.936 |
| tree-sparse-one-thread | 10.842 | 9.529 | 9.755 | 0.871–0.892 |
| tree-sparse-four-threads | 5.344 | 4.881 | 5.095 | 0.910–0.930 |
| tree-sparse-line-count | 5.443 | 4.982 | 5.192 | 0.906–0.927 |
| kujo-source-tree | 4.012 | 3.778 | 3.928 | 0.928–0.951 |
| source-tree-file-list | 3.563 | 3.337 | 3.541 | 0.932–0.968 |
| tree-dense-four-threads | 24.036 | 44.043 | 27.153 | 1.003–1.960 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 84.752 | 47.393 |
| regular | kujo-rg | 84.805 | 46.990 |
| regular | bgrep | 87.619 | 53.965 |
| tmpfs | prior-kujo-rg | 29.292 | 29.067 |
| tmpfs | kujo-rg | 29.331 | 29.133 |
| tmpfs | bgrep | 36.276 | 36.118 |
| discard | prior-kujo-rg | 10.357 | 10.234 |
| discard | kujo-rg | 10.390 | 10.278 |
| discard | bgrep | 17.737 | 17.590 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.164 | 3.139 | 3.203 |
| common-prefixed-output | 46.860 | 47.750 | 55.147 |
| tree-one-thread | 2.727 | 2.742 | 2.754 |
| tree-sparse-one-thread | 9.648 | 9.706 | 9.847 |
| tree-sparse-four-threads | 14.220 | 14.223 | 14.446 |
| tree-sparse-line-count | 14.609 | 14.586 | 14.735 |
| tree-dense-one-thread | 21.094 | 21.145 | 24.162 |
| tree-dense-four-threads | 30.936 | 31.141 | 24.649 |
| repo-fn-output | 8.500 | 8.415 | 7.997 |
| repo-fn-file-list | 5.053 | 5.070 | 4.675 |
| kujo-source-tree | 3.573 | 3.598 | 3.744 |
| source-tree-file-list | 3.093 | 3.135 | 3.310 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.338 | 1.331 | 2.551 | 2.557 | 1.371 | 2.424 | 0.942 |
| large-literal | 3.344 | 3.334 | 4.908 | 4.791 | 3.362 | 5.091 | 5.458 |
| large-no-match | 3.171 | 3.176 | 4.671 | 4.704 | 3.418 | 4.843 | 7.422 |
| large-literals | 3.538 | 3.462 | 5.052 | 5.166 | 3.776 | 5.901 | 8.975 |
| large-regex | 3.702 | 3.700 | 5.260 | 5.256 | 3.910 | 5.204 | 2.971 |
| common-count-lines | 3.483 | 3.531 | 4.965 | 5.014 | 7.929 | 22.701 | 11.032 |
| common-output | 38.141 | 35.126 | 28.362 | 26.447 | 30.808 | 55.627 | 42.210 |
| common-prefixed-output | 50.617 | 88.802 | 71.272 | 69.200 | 72.806 | 136.463 | 91.354 |
| standard-input | 3.270 | 3.290 | 4.727 | 4.757 | 3.738 | 4.988 | 5.428 |
| tree-one-thread | 2.845 | 2.829 | 4.066 | 4.149 | 2.867 | 6.120 | 2.550 |
| tree-four-threads | 2.572 | 2.584 | 3.898 | 3.896 | 2.610 | 6.319 | — |
| tree-sparse-one-thread | 9.826 | 9.894 | 11.041 | 11.068 | 10.052 | 13.097 | 10.175 |
| tree-sparse-four-threads | 4.995 | 4.990 | 6.244 | 6.242 | 5.158 | 9.021 | — |
| tree-sparse-line-count | 5.035 | 5.034 | 6.297 | 6.311 | 5.204 | 8.819 | — |
| tree-sparse-file-list | 2.542 | 2.500 | 3.736 | 3.736 | 2.596 | 4.464 | — |
| tree-dense-one-thread | 23.121 | 23.702 | 25.462 | 31.600 | 27.099 | 47.696 | 42.396 |
| tree-dense-four-threads | 43.353 | 41.142 | 26.022 | 25.880 | 26.430 | 48.190 | — |
| repo-fn-output | 4.244 | 4.280 | 5.684 | 5.697 | 4.409 | 12.139 | 13.486 |
| repo-fn-file-list | 2.940 | 2.983 | 4.340 | 4.330 | 2.986 | 11.068 | 2.959 |
| repo-fn-line-count | 3.257 | 3.277 | 4.633 | 4.656 | 3.657 | 11.503 | — |
| kujo-source-tree | 3.711 | 3.784 | 5.126 | 5.028 | 3.912 | 9.553 | — |
| tree-compressed-gzip | 3.183 | 3.271 | 4.510 | 4.589 | 3.819 | 19.658 | — |
| tree-compressed-zstd | 2.547 | 2.577 | 3.970 | 3.945 | 2.581 | 28.608 | — |
| fixed-pattern-file-1000 | 1.721 | 1.703 | 2.985 | 2.925 | 5.514 | 8.797 | 1.859 |
| fixed-pattern-file-10000 | 3.317 | 3.325 | 4.619 | 4.679 | 15.544 | 24.673 | 9.315 |
| source-tree-file-list | 3.279 | 3.267 | 4.495 | 4.511 | 3.438 | 4.407 | 3.390 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review checked the split-match state, NUL handling and byte
accounting. The isolated Rust tests passed 30,000 deterministic randomized
comparisons and the boundary matrix. CI includes 1,024 of these randomized
cases plus the boundary matrix. The general walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-streaming-literal-counts-across-unbroken-records-001`.

- [Raw standard CI benchmark](evidence/literal-carry-linux.json)
- [Raw controls and traces](evidence/literal-carry-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
