# Search flags, process lifecycle, and dense output

The previous native matrix completed against ripgrep 16.0.0, pinned to
`669cb4c755db20b26c3af3d923c042ae224c7496`. Each platform ran both Kujo
entry points on source `7ccaca1a`.

| Platform | Passed | Failed | Skipped |
| --- | ---: | ---: | ---: |
| Linux x86-64 | 163 | 0 | 0 |
| Linux ARM64 | 163 | 0 | 0 |
| macOS x86-64 | 161 | 0 | 1 |
| macOS ARM64 | 161 | 0 | 1 |
| Windows x86-64 | 158 | 0 | 3 |

The macOS test volumes rejected raw-byte filenames. Windows skipped the
POSIX filename case and two unavailable external decoders.
[Platform run](https://github.com/kujolang/kujo/actions/runs/48900008119)

## Compatibility

The 108 option families now have an accepted spelling. The
[manifest](compatibility.json) records 68 implemented and 40 partial.
Partial entries include the positive `--mmap` spelling, generated
completion details, diagnostic wording, and platform cases. Successful
generation emits Kujo man and shell completion text. OSC 8 formatting
uses termcolor and rejects terminal control characters in custom templates.
`--hostname-bin` runs only for an active link format that uses the host.

The differential inventory adds cases for regex and DFA limits, passthrough,
trimming, stopping at a non-match, ANSI styles, hyperlinks and CRLF.
The ancillary CLI contracts check generation and logging separately because
their content identifies the implementation. An isolated printer matrix
also matched all 96 pinned trim cases, covering LF, CRLF and NUL data.
The final shared CLI probe passed 197 exact differential cases with one
APFS skip. Both integrated entry points passed the new five-platform hosted matrix
against the pinned oracle.

| Platform | Passed | Failed | Skipped |
| --- | ---: | ---: | ---: |
| Linux x86-64 | 199 | 0 | 0 |
| Linux ARM64 | 199 | 0 | 0 |
| macOS x86-64 | 197 | 0 | 1 |
| macOS ARM64 | 197 | 0 | 1 |
| Windows x86-64 | 193 | 0 | 3 |

The APFS and Windows capability skips are the same as in the previous run.
Both local Intel Mac binaries also passed all 197 cases. The local search
contract harness passed 14 CLI and 6 native API tests. Kujo's dual-runtime
fixture runner passed all 150 runnable fixtures and reported 11 inventory
skips. [Current qualification](https://github.com/kujolang/kujo/actions/runs/48904824058)

## External helper lifecycle

Preprocessor and decompression stdout remains streaming. A diagnostic worker
retains the first 16 KiB of stderr while draining the remainder. The
search result has an explicit completion boundary that reports a helper's
diagnostic-bearing early failure without discarding matching output. A
broken output pipe takes precedence over a later helper error.

Unix helpers start in their own process group. On Linux and macOS the
supervisor observes the leader without reaping it before sending the final
group signal, avoiding reuse of the process ID. SIGINT and SIGTERM stop
active Unix helpers and produce exit codes 130 and 143. Windows reuses the
runtime's kill-on-close Job Object. A helper that closes stdout or stops
being read gets a one-second grace period before cleanup.

Regular transforms have no active-read deadline. A Unix descendant that
creates a new session remains outside the owned process group. Once the
leader is reaped, Unix pipe reads drain only the queued bytes, so a
detached descendant cannot hold the search open by keeping an inherited
pipe. Four independent Mac pipe checks completed in roughly 0.1 seconds
with a 1.7-second helper sleeper. Buffered parallel output can discover a
broken pipe only once the batch completes. Default searches start no
helper workers. See the [independent review](independent-review.md).

## Dense-output measurement

An isolated optimized A/B build changed only line accounting and plain
record forwarding. It used the actual regular-file opener, locked
component versions, Rust 1.96.0 and thin LTO. All ten workloads produced
equivalent results before timing. Both Kujo probes were isolated search
executables. These timings exclude the rest of the Kujo distribution.

| Common output, Intel macOS | Median wall ms |
| --- | ---: |
| Ripgrep 16.0.0 | 34.69 |
| Kujo before | 80.52 |
| Kujo after | 44.19 |

The change reduced median dense-output time by 45.1%. The optimized probe
took 1.27× the oracle time. The previous profile had 561 samples in three
redundant line-count sites. Those sites disappeared from the after profile.
The test used 15 warm-cache trials and two warmups. No cold-cache claim is
made. [Raw A/B data](evidence/dense-output-optimized-ab.json)


The current integrated optimized Linux standalone passed output
equivalence on all ten benchmark workloads. On that runner, the
dense-output medians were 20.72 ms for Kujo and 13.74 ms for ripgrep
(1.51×). The same run measured large literal search at 1.33× and large
regex at 1.42× upstream. These measurements leave throughput targets
open for those workloads.
[Raw release measurements](evidence/completion-pass-linux-benchmark.json)
· [Hosted benchmark](https://github.com/kujolang/kujo/actions/runs/48904824058/artifacts/16586366562)
