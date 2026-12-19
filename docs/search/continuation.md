# Native search continuation

This pass bounds retained native search context and result metadata, adds
compressed input and explicitly requested preprocessors, and expands CLI
output and sorting compatibility. The default regex engine can skip whole
records whose required prefixes are absent from a read buffer. Matching
still evaluates the complete candidate record, including its original
line boundaries.

## Native retention

Pending before-context events no longer copy rejected match spans. Native
before-context maintains an 8 MiB limit covering queued bytes and record
overhead. Collected results separately charge record, span, capture group
and capture-name retention against an 8 MiB budget and return
`truncated` when the next record cannot fit. CLI JSON retains context
submatches and the existing grep context classification.

An optimized, same-binary scanner/context comparison retained 1,000
rejected lines containing 4,096 spans each and then emitted one selected
line. Both policies produced 1,001 records with the same checksum.
Across three runs, the median peak RSS decreased from approximately
76.6 MiB to 14.0 MiB. This was a targeted retention comparison, with
streamed records consumed immediately.

## Workcell

A rootless Docker 29.9.3 daemon in the existing Colima guest passed the
Factory preflight over a temporary socket forward. The qualified Rust
standard-library fixture built and ran under network-none, read-only
containment. Its compile receipt is
`wc-7e1f3472b7d0472987ce2ed33097a19a` and its run receipt is
`wc-e332a118bdf040289eaeae7ac65bbf75`. Both manifests and cleanup
checks passed. The temporary forward was removed. See the
[Workcell fixture receipt](evidence/workcell-rust-fixture.json).

The bounded Rust executor uses direct rustc, admits at most 200 entries
and 9 MB, and has no offline crate cache in the qualified image. Its
successful fixture qualifies that executor. The full Kujo Cargo repository
exceeds its admission profile, and Factory's existing-repository executor
currently targets Node.

## Platform qualification

The branch workflow builds both entry points and checks them against
ripgrep 16.0.0 on Linux x86-64 and ARM64, macOS x86-64 and ARM64, and
Windows x86-64. Linux x86-64 also builds and benchmarks the optimized
standalone using its lightweight feature set. The workflow publishes
verification data as run artifacts and lacks release publishing steps.

[Hosted qualification run](https://github.com/kujolang/kujo/actions/runs/48895676090)

## Compatibility and local verification

The pinned baseline is ripgrep 16.0.0 at
`669cb4c755db20b26c3af3d923c042ae224c7496`. The current generated
inventory covers 108 logical options and 194 spellings. It marks 61
implemented, 36 partial and 11 unsupported. Differential fixtures cover
65 option families, including interactions. Compression uses only explicitly
requested tools. Binary JSON preserves the original NUL bytes and byte accounting for
eligible automatically mapped files and regexes that can match across
records. Kujo uses safe buffered I/O. `--no-mmap` selects stream record
boundaries for line-oriented queries. Forced mapping remains unavailable.
BOMs take precedence over explicitly named encodings unless decoding is
disabled with `--encoding=none`. `--max-bytes` bounds files, stdin and
helper output before decoding. All 161 cases passed against the Mac oracle
in a build of the shared CLI source at `7ccaca1a`, with an APFS filename
skip. This used a minimal file opener in the probe. The
[hosted build](https://github.com/kujolang/kujo/actions/runs/48900008119)
qualifies the two integrated executables. Its native Linux ARM64 job passed
all 163 cases. On Windows x86-64, source `dc0d940f` passed all 12 CLI and
native API contracts and all 150 differential cases. The raw byte filename
test requires POSIX, and two optional decoder executables were missing.
[Windows evidence](https://github.com/kujolang/kujo/actions/runs/48897949007/artifacts/16582786657)

The first hosted Linux runs each executed 148 cases and found the same
binary JSON mismatch. Both native Mac architectures passed that first run with 146 checks each
and one APFS filename capability skip. The follow-up corrected the Linux
regression. Both Linux architectures passed all 149 checks at `2d581a60`.
The local Intel Mac standalone passed all 153 checks at `68f4b821`, with
one APFS filename capability skip. Both Linux architectures passed 155
checks once BOM precedence and multiline binary JSON were included.
The Windows build initially hit a vendored OpenSSL Perl dependency error.
The subsequent native PowerShell build passed that step. Full Windows
qualification exposed a separate implicit-stdin issue in the older
build: a null device was treated as readable input. Kujo now inspects
the Windows handle type and distinguishes null devices from files and
pipes. The new contract also covers Unix sockets.

Independent compatibility review reproduced the BOM precedence and multiline
NUL problems before the fixes. A direct test build then ran all 29
search-module unit tests using the repository source.

A seeded scanner run completed 20,000 libFuzzer iterations using coverage
instrumentation, without a sanitizer. The scanner also has an in-tree
regression comparing records and final accounting with and without the
regex prefilter enabled. Search API integration tests exercise both the
interpreter and VM.

[Binary JSON qualification](https://github.com/kujolang/kujo/actions/runs/48897119564) · [Encoding and multiline qualification](https://github.com/kujolang/kujo/actions/runs/48897692272) · [Stdin detection qualification](https://github.com/kujolang/kujo/actions/runs/48897949007)

## Local benchmark

All ten scenarios produced equivalent output, stderr and exit status under
the benchmark comparator. Each value is a warm-cache median of five trials
after one warmup. The host was a native Intel Mac. The upstream oracle was
optimized and both Kujo candidates used development builds. No absolute
improvement or release parity can be inferred across separate runs with
different host load. See the raw samples for per-run CPU time, RSS,
variance and corpus counts.

| Scenario | Upstream ms | Kujo grep ms | Kujo rg ms | Peak RSS MiB (upstream / grep / rg) |
| --- | ---: | ---: | ---: | ---: |
| startup | 8.2 | 20.5 | 12.9 | 2.12 / 8.80 / 4.45 |
| large-literal | 10.9 | 162.8 | 155.7 | 2.15 / 8.84 / 4.48 |
| large-no-match | 11.6 | 155.5 | 139.6 | 2.14 / 8.81 / 4.41 |
| large-literals | 21.6 | 175.5 | 181.8 | 2.44 / 9.16 / 4.74 |
| large-regex | 19.9 | 195.0 | 190.1 | 2.61 / 10.05 / 5.61 |
| common-output | 62.2 | 3761.7 | 3286.1 | 2.26 / 9.13 / 4.67 |
| standard-input | 15.6 | 265.6 | 273.6 | 2.14 / 8.76 / 4.54 |
| tree-one-thread | 56.0 | 79.2 | 70.5 | 2.55 / 9.44 / 4.98 |
| tree-four-threads | 23.4 | 49.6 | 35.6 | 3.05 / 10.47 / 5.60 |
| kujo-source-tree | 34.8 | 235.3 | 222.9 | 3.91 / 11.53 / 7.06 |

The development standalone regex median was 190 ms versus 721 ms in
the previous sampled run. Common-output time increased to 3,286 ms from
1,903 ms across those runs. A controlled optimized comparison and profiling
are needed to attribute that change. The performance targets remain open.

[Raw development benchmark samples](evidence/benchmark-continuation.json)

## Optimized standalone on Linux x86-64

The hosted runner measured locked Rust 1.96.0 release builds at
`dcdc93bf` and the pinned upstream revision. All ten workloads passed
the equivalence check. The built-in CLI was outside this optimized timing
run. Values are warm-cache medians of five trials after one warmup. Linux
peak RSS was measured in five separate GNU-time trials for each tool and
workload.

| Scenario | Upstream ms | Kujo rg ms | Kujo/upstream | Peak RSS MiB (upstream / Kujo rg) |
| --- | ---: | ---: | ---: | ---: |
| startup | 2.47 | 2.20 | 0.89× | 6.25 / 4.62 |
| large-literal | 5.10 | 6.09 | 1.19× | 22.62 / 4.75 |
| large-no-match | 5.33 | 5.66 | 1.06× | 22.75 / 4.50 |
| large-literals | 5.79 | 6.04 | 1.04× | 22.62 / 4.62 |
| large-regex | 5.85 | 6.96 | 1.19× | 22.62 / 4.75 |
| common-output | 28.90 | 60.31 | 2.09× | 22.75 / 4.88 |
| standard-input | 5.94 | 6.74 | 1.13× | 6.12 / 4.62 |
| tree-one-thread | 6.67 | 5.01 | 0.75× | 6.25 / 4.75 |
| tree-four-threads | 6.41 | 5.50 | 0.86× | 6.75 / 5.38 |
| kujo-source-tree | 10.03 | 10.63 | 1.06× | 7.38 / 5.75 |

Large literal search exceeded the 15% target, and dense output took 2.09×
upstream time. Earlier optimized runs measured that dense-output gap at
1.93× and 2.23× with equivalent results. This host's standalone peak RSS
was within the 1.5× target on all ten workloads. These measurements cover
one architecture and the standalone build.

The earlier Linux RSS samples included inherited driver memory and cannot
validate the memory gate. A bounded fixture measured a minimal child at
8,900 KiB via GNU time versus 94,852 KiB via the directly Python-spawned
wait, and measured 33,348 KiB after allocating 24 MiB.

[Current optimized samples](evidence/benchmark-linux-opt-rss.json) · [Hosted benchmark](https://github.com/kujolang/kujo/actions/runs/48898887820/artifacts/16584290162) · [Earlier timing samples](evidence/benchmark-linux-optimized.json) · [Second timing artifact](https://github.com/kujolang/kujo/actions/runs/48897692272/artifacts/16582117405)

## Release status

Experimental. Full CLI parity, forced memory mapping, full style and
hyperlink formatting, optimized built-in performance, a complete native
platform matrix, consumer workflows and release qualification remain open.
The [independent review](independent-review.md#continuation-review-of-external-input)
records early-close exit handling and resource limits for optional input
transforms. RunLedger attempt
`2026-12-11-codex-continue-native-search-release-blockers-001` identifies
this pass. ShipCheck passed 12 checks with four warnings and zero errors.
