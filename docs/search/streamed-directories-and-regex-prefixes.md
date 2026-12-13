# Streamed directories and sparse regex counts

[Qualification run 49166218526](https://github.com/kujolang/kujo/actions/runs/49166218526)
compared `c3abd8eea401f38b3c27ccb18e1e404be285bea2` with `a7c4c84ff22720df1bbb3c2ac27919a25ddfe4f7` on one Linux x86-64
runner with 4 logical cores on
AMD EPYC 7763 64-Core Processor. The unchanged workload suite verifies the
compared output, diagnostics, and exit status. It then runs 11 interleaved
timed repetitions after two warmups and records separate peak RSS trials.
[Raw samples](evidence/streamed-directories-and-regex-prefixes-linux.json)

| Entry point | Blood bgrep 0.1.7 | ripgrep 16.0.0 | GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 10/26 | 26/26 | 10/17 |
| Kujo rg | 10/26 | 25/26 | 10/17 |
| kujo grep | 3/26 | 22/26 | 10/17 |

Wins use unrounded wall-time medians. GNU rgrep runs on 17 equivalent
workloads. Kujo rg gained `tree-dense-four-threads` and lost
`common-prefixed-output` against Blood relative to the prior build on this
runner. The goal to exceed 18 wins remains open. The previous qualification
reported 14 wins on an Intel Xeon 8573C runner. This run's baseline and
candidate both won 10 on the EPYC 7763, so the tests give a same-runner tie
and a different historical score.

The prefixed-output median rose from 59.066 to 91.801 ms. Its median CPU
time fell from 54.973 to 54.729 ms, so elapsed time outside CPU work
accounts for the difference. Four-thread dense output moved from 39.322
to 24.932 ms, with CPU time changing from 39.498 to 38.164 ms. The reported
wins use the CLI wall-clock measurements for both workloads.

## Changes

- Parallel workers publish children as the directory iterator reads them
  when the walk has no per-directory rules. Rule-aware walks prepare file
  paths once and borrow the basenames for rule discovery. They resolve local
  rules before publishing any children and retain diagnostics for unreadable
  entries. Queued leaves carry no ignore matcher reference after filtering.
  The CLI also runs one of the configured workers on the caller's thread,
  leaving the configured concurrency and the scoped cancellation contract intact.
- One-literal regex prefilters use a prepared byte substring finder. A
  record-local count can skip a large complete-record span without that
  required prefix after an earlier verified match in the file. Matches
  still pass through the regex engine. Differential
  cases cover long sparse input with a false prefix hit, multiple matches in
  one record, and a buffer with no hit.

A short-read cutoff based on the descriptor's reported size was evaluated
and discarded during independent review. Recursive ripgrep inputs and
compressed streams keep reading through EOF. Ending at the earlier size
could lose bytes or another archive frame appended during the read. The
retained file and compression readers keep checking for EOF.

The search hardening pass was scoped to filesystem traversal, worker
scheduling, and matcher overhead. Paths, file types, and ignore rules
retain the established filtering and error order for stable inputs.
Existing API, CLI, output formats, configuration, and dependencies apply.
Compiler, release packaging, networking, AI, and ecosystem components were
outside the change scope.

## Wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.330 | 1.325 | 2.588 | 1.417 | 2.465 | 0.939 |
| large-literal | 3.566 | 3.700 | 5.039 | 3.284 | 5.119 | 5.417 |
| large-no-match | 3.490 | 3.470 | 4.904 | 3.511 | 4.938 | 7.472 |
| large-literals | 3.537 | 3.531 | 5.099 | 3.762 | 5.927 | 9.046 |
| large-regex | 4.009 | 3.999 | 5.485 | 3.916 | 5.111 | 2.959 |
| common-count-lines | 6.907 | 6.850 | 8.281 | 7.983 | 21.509 | 11.062 |
| common-output | 37.678 | 33.408 | 31.727 | 31.303 | 52.022 | 42.585 |
| common-prefixed-output | 59.066 | 91.801 | 63.287 | 69.292 | 126.879 | 99.637 |
| standard-input | 3.672 | 3.755 | 5.127 | 3.778 | 5.074 | 5.425 |
| tree-one-thread | 3.693 | 3.680 | 5.100 | 3.011 | 6.364 | 2.678 |
| tree-four-threads | 3.087 | 3.077 | 4.439 | 2.674 | 6.477 | — |
| tree-sparse-one-thread | 11.819 | 11.773 | 13.150 | 10.260 | 13.462 | 10.450 |
| tree-sparse-four-threads | 5.561 | 5.532 | 6.868 | 5.249 | 9.207 | — |
| tree-sparse-line-count | 5.645 | 5.650 | 6.915 | 5.288 | 8.452 | — |
| tree-sparse-file-list | 2.551 | 2.503 | 3.816 | 2.646 | 4.527 | — |
| tree-dense-one-thread | 26.456 | 42.520 | 27.431 | 25.537 | 39.622 | 41.893 |
| tree-dense-four-threads | 39.322 | 24.932 | 33.122 | 27.389 | 41.384 | — |
| repo-fn-output | 4.888 | 4.892 | 6.385 | 4.304 | 12.005 | 13.277 |
| repo-fn-file-list | 3.449 | 3.461 | 4.829 | 2.942 | 11.162 | 2.976 |
| repo-fn-line-count | 3.774 | 3.731 | 5.186 | 3.586 | 11.559 | — |
| kujo-source-tree | 4.446 | 4.520 | 5.886 | 3.969 | 9.623 | — |
| tree-compressed-gzip | 3.752 | 3.698 | 5.033 | 3.901 | 19.432 | — |
| tree-compressed-zstd | 3.195 | 3.105 | 4.571 | 2.637 | 28.907 | — |
| fixed-pattern-file-1000 | 1.912 | 1.883 | 3.222 | 5.697 | 8.816 | 1.886 |
| fixed-pattern-file-10000 | 5.667 | 5.628 | 6.999 | 15.598 | 24.544 | 9.404 |
| source-tree-file-list | 3.503 | 3.501 | 4.880 | 3.415 | 4.384 | 3.377 |

## Repository controls in milliseconds

These extra diagnostics run separately after the timed suite.
[Raw controls and syscall counts](evidence/streamed-directories-and-regex-prefixes-profile.json)

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 3.295 | 3.256 | 2.777 |
| filenames-single | 3.711 | 3.762 | 3.013 |
| filenames-no-ignore | 2.439 | 2.370 | 2.540 |
| output | 4.368 | 4.270 | 3.721 |
| output-single | 5.719 | 5.572 | 4.508 |
| output-no-ignore | 3.438 | 3.448 | 3.605 |
| startup | 1.314 | 1.315 | 1.384 |
| standard-input | 3.556 | 3.667 | 3.634 |

Matching filenames created 4 worker threads before and 3
after in the trace. The local Intel macOS scanner control compared two
versions in the same process on 17.6 MB of text, validated equal scan
results, and took 31 interleaved samples per workload after four warmups.
[Raw scanner control](evidence/streamed-directories-and-regex-prefixes-scanner-local.json)

In the main suite, matching filenames and match output kept roughly the
same wall time. Their total median CPU costs fell from 5.792 to 5.599 ms
and from 9.896 to 9.601 ms. Blood still leads both workloads. The
diagnostic version with ignore processing disabled gives Kujo the lead
on both, which leaves rule processing and its interaction with traversal
as a remaining bottleneck.

## Verification

| Runner | Differential passes | Capability skips | Job |
| --- | ---: | ---: | --- |
| linux-arm64 | 233 | 0 | success |
| linux-x64 | 233 | 0 | success |
| macos-arm64 | 231 | 1 | success |
| macos-x64 | 231 | 1 | success |
| windows-x64 | 227 | 3 | success |

The 219 local vendored ignore tests and eight isolated scanner tests exercise
the walker and large block count paths. Independent review covered ignore
ordering, worker cancellation and panic, stdout synchronization, and
the single-prefix scan. Shipcheck passed 16/16.
The [benchmark harness](../../scripts/native_search_verify.py) and the
qualification workflow reproduce the comparison. RunLedger receipt
`2026-12-13-gpt-6-verify-parallel-traversal-and-sparse-regex-counting-against-blood-001`.
