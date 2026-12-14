# Batched Linux EOF reads

[CI run 49377741266](https://github.com/kujolang/kujo/actions/runs/49377741266)
compared optimized Kujo `cf519bce159260ff8ab2af30667d731b8b04fcf8` with `23278ff1e15874c2131cf6fbc675dcc7a3a5c7ca` on one Linux x64 runner (AMD EPYC 9V45 96-Core Processor).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Earlier live-seek trial | 21/26 | 26/26 | 11/17 |
| Kujo rg | 17/26 | 26/26 | 11/17 |
| kujo grep | 5/26 | 24/26 | 10/17 |

Blood remains ahead or tied on `large-literal`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-one-thread`, `repo-fn-output`, `repo-fn-file-list`, `tree-compressed-zstd`. The geometric mean
wall-time ratio to Blood was 0.879 for the earlier
live-seek trial and 0.899 for the ordinary reader.

## Batch experiment

The Linux-only interposer identifies a 64 KiB refill at the position
following a short read. It submits the actual read, at its original offset
and size, when the scanner reaches that refill. The caller keeps its buffer
and descriptor alive until completion. There is no metadata shortcut.
Positive completions include any appended bytes available to the read.

The experiment preserved both appended records. It increased default-thread
repository match wall time from 1.838 ms to 3.133 ms. In the separate
trace, 159 positioned EOF reads became 117 ring submissions, while
`futex` calls increased from 52 to 1,396. With all 159 requests ready
in advance, the kernel control was still slower than scalar reads.

The ordinary command and runtime sources are unchanged. The normal
qualification above compares the existing release reader with the earlier
live-seek trial. The separate experiment compares the same release binary
with the shim in scalar and batch modes.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Scalar Kujo rg | 17/26 | 26/26 | 11/17 |
| Batch-enabled Kujo rg | 11/26 | 22/26 | 10/17 |
| Scalar kujo grep | 5/26 | 22/26 | 10/17 |
| Batch-enabled kujo grep | 6/26 | 19/26 | 10/17 |

<details>
<summary>Experimental workload medians in milliseconds</summary>

| Workload | Scalar Kujo rg | Batch Kujo rg | Scalar kujo grep | Batch kujo grep | Blood |
| --- | ---: | ---: | ---: | ---: | ---: |
| startup | 0.515 | 0.595 | 0.967 | 0.998 | 0.499 |
| large-literal | 1.937 | 2.054 | 2.708 | 2.783 | 1.888 |
| large-no-match | 1.872 | 1.891 | 2.763 | 2.698 | 2.024 |
| large-literals | 2.566 | 2.576 | 3.490 | 3.621 | 2.515 |
| large-regex | 2.263 | 2.435 | 3.163 | 3.251 | 2.332 |
| common-count-lines | 4.105 | 4.218 | 4.848 | 4.879 | 5.633 |
| common-output | 68.521 | 68.801 | 68.109 | 69.051 | 69.882 |
| common-prefixed-output | 130.159 | 130.252 | 130.068 | 130.001 | 137.144 |
| standard-input | 2.147 | 2.023 | 2.756 | 2.845 | 2.140 |
| tree-one-thread | 1.215 | 1.186 | 1.749 | 1.733 | 1.177 |
| tree-four-threads | 1.076 | 1.099 | 1.607 | 1.596 | 1.098 |
| tree-sparse-one-thread | 3.139 | 15.501 | 4.143 | 16.207 | 3.447 |
| tree-sparse-four-threads | 2.151 | 12.729 | 2.909 | 13.363 | 2.192 |
| tree-sparse-line-count | 2.006 | 12.506 | 2.911 | 13.066 | 2.049 |
| tree-sparse-file-list | 1.158 | 1.142 | 1.667 | 1.732 | 1.186 |
| tree-dense-one-thread | 56.435 | 57.810 | 58.890 | 56.159 | 58.077 |
| tree-dense-four-threads | 58.859 | 58.507 | 58.833 | 59.056 | 58.449 |
| repo-fn-output | 2.064 | 3.452 | 2.801 | 4.140 | 1.983 |
| repo-fn-file-list | 1.373 | 1.414 | 1.981 | 2.098 | 1.355 |
| repo-fn-line-count | 1.545 | 2.986 | 2.206 | 3.604 | 1.637 |
| kujo-source-tree | 1.674 | 3.488 | 2.260 | 4.063 | 1.663 |
| tree-compressed-gzip | 1.470 | 1.527 | 2.054 | 2.281 | 1.981 |
| tree-compressed-zstd | 1.196 | 1.226 | 1.915 | 1.776 | 1.232 |
| fixed-pattern-file-1000 | 0.946 | 1.033 | 1.454 | 1.497 | 2.379 |
| fixed-pattern-file-10000 | 2.768 | 2.901 | 3.513 | 3.743 | 6.815 |
| source-tree-file-list | 1.403 | 3.050 | 2.039 | 3.734 | 1.499 |

</details>

[Raw experimental suite](evidence/batched-eof-reads-experimental-linux.json)

### Real repository match output

| Threads | Ring error | Groups | Largest group | Queued reads | EOF completions | Submissions | Scalar wall ms | Batch wall ms | Blood wall ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Default | 0 | 117 | 3 | 159 | 159 | 117 | 1.838 | 3.133 | 1.820 |
| 1 | 0 | 159 | 1 | 159 | 159 | 159 | 2.298 | 3.983 | 2.133 |
| 4 | 0 | 105 | 4 | 159 | 159 | 105 | 2.018 | 3.335 | 2.028 |

Wall times are medians of 31 untraced, paired attempts where dispatch ran.
Call counts come from a separate traced execution. Output hashes were
checked before measuring. A single worker cannot accumulate multiple
requests because it waits for its read before continuing the walk.

[Raw grouped execution evidence](evidence/batched-eof-reads-batch-profile.json)

### Kernel control with requests ready together

A native Linux VM read all 159 tracked source files into ordinary buffers
and completed that payload phase before timing the terminal checks. Each
trial checked byte checksums and actual EOF results. Requests were already
ready at timing start. Times include queue creation in the wall and CPU
columns, and the middle column isolates dispatch and completion.

| Batch size | Wall ms | Dispatch and completion ms | CPU ms | io_uring submissions |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 0.249 | 0.239 | 0.241 | 0 |
| 4 | 10.304 | 10.074 | 7.077 | 40 |
| 16 | 3.116 | 2.822 | 2.590 | 10 |

The deterministic append case wrote two new records after the preceding
read and confirmed both positive completions before a real zero-byte
result. It exercised three queued requests on the VM.

The VM ran Ubuntu 26.04 on Linux 7.0.0-48-generic. To reproduce its control
from the repository root on Linux with `liburing-dev` installed:

```sh
control=$(mktemp -d)
git archive cf519bce159260ff8ab2af30667d731b8b04fcf8 src | tar -x -C "$control"
cc -O2 -Wall -Wextra -Werror scripts/native_search_eof_kernel_control.c \
  -o "$control/kernel-control" -luring
python3 scripts/native_search_eof_kernel_pairs.py "$control/kernel-control" "$control"
```

[Raw Linux VM observations](evidence/batched-eof-reads-kernel-control.json)

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.489 | 0.505 | 1.064 | 0.531 | 1.162 | 0.340 |
| large-literal | 2.092 | 2.124 | 2.832 | 2.112 | 2.839 | 3.692 |
| large-no-match | 1.853 | 1.859 | 2.656 | 2.082 | 2.706 | 5.057 |
| large-literals | 2.222 | 2.252 | 3.116 | 2.438 | 3.555 | 5.002 |
| large-regex | 2.223 | 2.239 | 3.013 | 2.294 | 2.723 | 1.790 |
| common-count-lines | 3.926 | 3.961 | 4.853 | 5.470 | 11.003 | 6.429 |
| common-output | 63.286 | 67.538 | 69.198 | 69.801 | 77.842 | 74.014 |
| common-prefixed-output | 130.424 | 132.674 | 133.625 | 135.653 | 154.695 | 150.154 |
| standard-input | 2.004 | 2.033 | 2.886 | 2.186 | 3.033 | 3.815 |
| tree-one-thread | 1.207 | 1.284 | 1.823 | 1.189 | 2.236 | 1.026 |
| tree-four-threads | 1.223 | 1.212 | 1.923 | 1.254 | 2.822 | — |
| tree-sparse-one-thread | 2.800 | 2.846 | 3.536 | 2.709 | 3.553 | 2.421 |
| tree-sparse-four-threads | 1.884 | 2.014 | 2.669 | 1.903 | 4.431 | — |
| tree-sparse-line-count | 1.752 | 1.737 | 2.343 | 1.730 | 4.439 | — |
| tree-sparse-file-list | 1.144 | 1.107 | 1.692 | 1.170 | 2.726 | — |
| tree-dense-one-thread | 57.995 | 58.777 | 58.920 | 58.442 | 66.898 | 63.952 |
| tree-dense-four-threads | 57.108 | 58.400 | 60.274 | 59.378 | 61.290 | — |
| repo-fn-output | 2.122 | 2.132 | 3.056 | 2.102 | 6.988 | 8.797 |
| repo-fn-file-list | 1.325 | 1.391 | 2.136 | 1.387 | 6.174 | 1.239 |
| repo-fn-line-count | 1.586 | 1.587 | 2.308 | 1.676 | 6.618 | — |
| kujo-source-tree | 1.786 | 1.742 | 2.592 | 1.748 | 5.062 | — |
| tree-compressed-gzip | 1.585 | 1.701 | 2.435 | 2.125 | 9.333 | — |
| tree-compressed-zstd | 1.413 | 1.534 | 2.362 | 1.517 | 13.126 | — |
| fixed-pattern-file-1000 | 0.942 | 0.965 | 1.661 | 2.445 | 4.350 | 0.886 |
| fixed-pattern-file-10000 | 2.728 | 2.779 | 3.549 | 6.814 | 11.776 | 4.916 |
| source-tree-file-list | 1.369 | 1.416 | 2.177 | 1.518 | 1.950 | 1.426 |

## Real repository focus

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Ratio 2.5th percentile | Ratio 97.5th percentile |
| --- | ---: | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 1.325 | 1.391 | 1.387 | 0.992 | 1.134 |
| source-tree-file-list | 1.369 | 1.416 | 1.518 | 0.998 | 1.078 |
| repo-fn-output | 2.122 | 2.132 | 2.102 | 0.980 | 1.121 |

The ratio is candidate wall time divided by prior wall time. The interval
resamples the 11 paired timing rounds on this runner 10,000 times. It
describes repeatability within the run.

## Profiles of the nine previous losses

These follow-up controls replayed the nine original workloads against both
Kujo revisions and Blood, using the benchmark fixture builder and sanitized
environment. They checked identical output first. Times are medians over
11 untraced samples on the CI host. The attached syscall summaries come
from separate `strace -f -c` runs.

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Prior CPU ms | Candidate CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| large-literal | 2.303 | 2.338 | 2.314 | 2.078 | 2.122 | 2.169 |
| tree-one-thread | 1.101 | 1.086 | 1.074 | 0.929 | 0.920 | 0.890 |
| tree-four-threads | 0.993 | 1.002 | 1.055 | 1.490 | 1.530 | 1.503 |
| tree-sparse-one-thread | 2.808 | 2.786 | 2.649 | 2.593 | 2.608 | 2.488 |
| tree-sparse-file-list | 1.023 | 1.021 | 1.060 | 1.572 | 1.558 | 1.510 |
| repo-fn-output | 2.055 | 2.010 | 2.012 | 3.576 | 3.542 | 3.170 |
| repo-fn-file-list | 1.210 | 1.251 | 1.227 | 1.797 | 1.823 | 1.782 |
| tree-compressed-zstd | 1.080 | 1.067 | 1.137 | 1.624 | 1.622 | 0.963 |
| source-tree-file-list | 1.311 | 1.357 | 1.386 | 1.146 | 1.164 | 1.212 |

[Raw wall time, process CPU and syscall profiles](evidence/batched-eof-reads-loss-profiles.json)

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 1.906 | 1.906 | 1.908 |
| common-output | 10.346 | 10.322 | 12.653 |
| common-prefixed-output | 19.914 | 19.522 | 22.226 |
| repo-fn-output | 3.673 | 3.574 | 3.288 |
| tree-compressed-zstd | 2.085 | 2.222 | 1.305 |
| tree-one-thread | 0.973 | 0.981 | 0.939 |
| tree-sparse-one-thread | 2.598 | 2.671 | 2.518 |
| tree-sparse-four-threads | 4.536 | 4.828 | 4.464 |
| tree-sparse-line-count | 4.422 | 4.268 | 3.982 |
| tree-dense-one-thread | 9.297 | 9.295 | 10.307 |
| tree-dense-four-threads | 15.604 | 15.346 | 10.111 |
| repo-fn-file-list | 1.888 | 1.944 | 1.885 |
| kujo-source-tree | 1.599 | 1.593 | 1.582 |

## Peak resident memory medians in MiB

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-output | 5.12 | 5.12 | 6.00 |
| tree-dense-four-threads | 12.38 | 12.38 | 5.62 |
| repo-fn-file-list | 4.62 | 4.75 | 4.75 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/batched-eof-reads-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).
Enable `eof_experiment` when dispatching the workflow to rerun the batch trial.

## Common-output controls

| Build | Minimum wall ms | Maximum wall ms |
| --- | ---: | ---: |
| Earlier live-seek trial | 60.036 | 68.918 |
| Kujo rg | 60.460 | 69.355 |
| Blood | 62.288 | 71.469 |

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median changed from
130.424 ms to 132.674 ms.
Its CPU median changed from 19.914 ms to
19.522 ms. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 7.216 | 7.287 | 9.601 |
| regular | 122.880 | 123.026 | 127.202 |
| tmpfs | 13.803 | 13.955 | 16.498 |

[Raw stdout sink measurements](evidence/batched-eof-reads-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 1.288 | 1.177 | 1.163 |
| filenames-single | 1.235 | 1.228 | 1.131 |
| filenames-no-ignore | 0.970 | 1.015 | 1.091 |
| output | 1.749 | 1.640 | 1.654 |
| output-single | 2.399 | 1.970 | 1.841 |
| output-no-ignore | 1.580 | 1.368 | 1.484 |

The profile reran result-equivalent real repository cases after the main
benchmark. The raw syscall summaries record the descriptor validation cost
for matching-file listings. Timing under tracing is excluded from the medians.
| Syscall in the single-thread filename trace | Kujo rg | Blood |
| --- | ---: | ---: |
| openat | 182 | 204 |
| fstat | 159 | 0 |
| newfstatat | 18 | 8 |
| pread64 | 168 | 4 |
| read | 11 | 171 |
| getdents64 | 28 | 28 |

These counts describe observed kernel calls in this profile. The number of
directory reads is comparable. Kujo validates each opened input descriptor
before running the scanner, which accounts for its additional metadata calls.

[Paired controls and syscall counts](evidence/batched-eof-reads-repo-profile.json)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | 232 | 1 | success |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Command and native API contracts passed on all five platform jobs.
Shipcheck passed with 12/16 checks and 4 advisory warnings.

The earlier [late-NUL boundary mismatch](evidence/numbered-output-and-ancestor-cache-binary-boundary.json)
remains a separate compatibility issue. This round still opens each input
and validates the opened descriptor as a regular file before reading it.
The syscall profiles distinguish that work from directory enumeration and
matcher CPU time.

RunLedger receipt
`2026-12-14-gpt-6-qualify-batched-search-eof-probes-001`.
