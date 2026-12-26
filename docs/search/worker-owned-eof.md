# Worker-owned deferred EOF reads

This report describes the historical build below. On perf/grep-warm at 1a6b8fd3,
the optional worker loop issues scalar positional refills. See the
[separate kernel batching measurements](grep-batched-io.md).

[CI run 49394973749](https://github.com/kujolang/kujo/actions/runs/49394973749) compared
release build `c6d6d0eb088fc6ba461dec3d5f6c0fc4586b8278` with ordinary-reader baseline
`b1e11bd5e267bd6de41ca0d6c5305a1058c07883` on one Linux x64 runner (AMD EPYC 7763 64-Core Processor).
All 26 workloads verified equivalent output before timing. The suite used two
warmups, 11 repetitions, pinned ripgrep 16.0.0 with PCRE2, Blood bgrep 0.1.7,
and 17 comparable GNU rgrep workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 19/26 | 26/26 | 11/17 |
| Worker-batched Kujo rg | 13/26 | 25/26 | 9/17 |
| Prior kujo grep | 3/26 | 23/26 | 10/17 |
| Worker-batched kujo grep | 3/26 | 23/26 | 10/17 |

## Repository match output

Worker batching slowed default-thread repository match output from 4.335 ms to 5.839 ms. Blood took 4.473 ms in the same profile.

The default-thread trace replaced 131 positioned read calls with 17
ring entries and four ring setups. Futex calls rose from 33 to 53. The
worker-owned version removed the per-file dispatch waits that dominated the
earlier shared-thread experiment, but the remaining work outweighed its
syscall savings on this runner. The ordinary reader remains the default.

| Threads | Scalar ms | Worker ms | Blood ms | Scalar pread64 | Worker pread64 | Worker io_uring_enter | Scalar futex | Worker futex |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Default | 4.335 | 5.839 | 4.473 | 385 | 254 | 17 | 33 | 53 |
| 2 | 4.336 | 5.344 | 4.479 | 385 | 252 | 17 | 5 | 17 |
| 4 | 4.252 | 5.598 | 4.338 | 385 | 251 | 19 | 37 | 50 |

The profile used the same candidate binary with the experiment toggled and
31 interleaved untraced samples per variant. Calls came from separate
traces. All variants produced identical sorted output records.

## Append and resource boundaries

Each worker owns its own ring and holds at most eight files. Once a
scanner requests a refill, the worker keeps its provisional output private
while it processes other files. It submits the requested reads as a group.
A genuine zero-byte result authorizes the provisional output. A positive
result discards it and replays the scan from the original prefix, the
completed read, and subsequent reads on the same descriptor. File
descriptors and refill buffers remain live through their completions.
The slots share the worker's existing output spool allowance.

The Rust regression appends after staging a file, extends a tentative
unterminated match so it disappears, and verifies that the true match
appears on line 2. It also verifies a partial final group drained on
worker exit. The CLI fixture appends during the first read on 19 files per
entry point and compares the results with pinned ripgrep. Separate
syscall traces verify actual kernel dispatch.

The experiment requires the Linux-only `search-worker-eof` Cargo feature
and the `KUJO_EXPERIMENT_WORKER_EOF=1` environment variable. The ordinary
distribution uses scalar reads. Set the workflow’s `worker_eof` input to
rerun experimental qualification. The optional io-uring 0.7.16 dependency is
MIT OR Apache-2.0. When ring setup is unavailable, the worker falls back to
positioned reads. Unexpected ring transport errors abort before in-flight
memory can be released. Recovery remains a production requirement.

## Full benchmark medians in milliseconds

| Workload | Prior Kujo rg | Worker Kujo rg | Prior kujo grep | Worker kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.353 | 1.352 | 2.612 | 2.613 | 1.428 | 2.509 | 0.962 |
| large-literal | 3.560 | 3.647 | 5.126 | 5.026 | 3.593 | 5.269 | 5.668 |
| large-no-match | 3.287 | 3.286 | 4.670 | 4.682 | 3.560 | 5.023 | 7.553 |
| large-literals | 3.963 | 3.930 | 5.279 | 5.544 | 3.980 | 6.258 | 9.227 |
| large-regex | 3.914 | 3.886 | 5.446 | 5.413 | 4.148 | 5.343 | 3.128 |
| common-count-lines | 7.025 | 6.883 | 8.634 | 8.548 | 8.190 | 21.413 | 11.240 |
| common-output | 29.624 | 29.275 | 31.180 | 30.822 | 30.713 | 51.084 | 44.261 |
| common-prefixed-output | 53.717 | 89.899 | 89.205 | 70.190 | 71.909 | 130.021 | 96.391 |
| standard-input | 3.616 | 3.587 | 5.000 | 5.110 | 3.993 | 5.218 | 5.602 |
| tree-one-thread | 3.197 | 3.247 | 4.624 | 4.616 | 3.039 | 6.337 | 2.687 |
| tree-four-threads | 2.626 | 2.625 | 3.992 | 4.085 | 2.689 | 6.959 | — |
| tree-sparse-one-thread | 11.725 | 11.714 | 13.309 | 13.214 | 10.573 | 13.757 | 10.580 |
| tree-sparse-four-threads | 5.643 | 5.681 | 7.154 | 7.133 | 5.448 | 9.462 | — |
| tree-sparse-line-count | 5.739 | 5.721 | 7.158 | 7.233 | 5.449 | 9.358 | — |
| tree-sparse-file-list | 2.543 | 2.532 | 3.848 | 3.863 | 2.640 | 4.618 | — |
| tree-dense-one-thread | 25.800 | 43.518 | 27.618 | 28.107 | 26.946 | 40.881 | 43.026 |
| tree-dense-four-threads | 36.975 | 40.277 | 26.283 | 34.480 | 26.777 | 41.321 | — |
| repo-fn-output | 4.395 | 5.912 | 6.009 | 7.399 | 4.601 | 12.268 | 13.634 |
| repo-fn-file-list | 2.994 | 3.074 | 4.383 | 4.536 | 2.994 | 11.185 | 3.005 |
| repo-fn-line-count | 3.310 | 3.309 | 4.786 | 4.850 | 3.602 | 11.547 | — |
| kujo-source-tree | 4.143 | 4.164 | 5.541 | 5.544 | 4.063 | 9.738 | — |
| tree-compressed-gzip | 3.506 | 3.327 | 4.760 | 4.828 | 3.939 | 19.750 | — |
| tree-compressed-zstd | 2.588 | 2.747 | 4.137 | 4.101 | 2.655 | 28.980 | — |
| fixed-pattern-file-1000 | 1.979 | 1.971 | 3.375 | 3.414 | 5.781 | 9.095 | 1.910 |
| fixed-pattern-file-10000 | 5.806 | 5.646 | 7.123 | 7.230 | 16.071 | 24.705 | 9.693 |
| source-tree-file-list | 3.598 | 3.609 | 4.905 | 4.929 | 3.520 | 4.496 | 3.474 |

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | — | — | cancelled |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

The macOS ARM64 job ended before GitHub assigned it a runner. This run
qualified the other four platforms.

Shipcheck passed 16/16 checks. The
independent review verified the ownership and append design and flagged
transport-error recovery for any future production integration.
RunLedger receipt `2026-12-14-gpt-6-qualify-worker-owned-search-eof-batches-001`.

- [Raw benchmark results, CPU and RSS, and host configuration](evidence/worker-owned-eof-linux.json)
- [Raw append checks, output hashes, timings, and syscall traces](evidence/worker-owned-eof-profile.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
