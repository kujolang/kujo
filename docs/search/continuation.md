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
qualifies the two integrated executables.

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
`2d581a60` and the pinned upstream revision. All ten workloads passed
the equivalence check. The built-in CLI was outside this optimized timing
run. Values are warm-cache medians of five trials after one warmup.

| Scenario | Upstream ms | Kujo rg ms | Kujo/upstream |
| --- | ---: | ---: | ---: |
| startup | 2.00 | 1.83 | 0.91× |
| large-literal | 4.01 | 4.83 | 1.20× |
| large-no-match | 3.83 | 4.16 | 1.09× |
| large-literals | 4.68 | 4.56 | 0.97× |
| large-regex | 4.30 | 5.67 | 1.32× |
| common-output | 23.22 | 44.82 | 1.93× |
| standard-input | 4.49 | 5.23 | 1.16× |
| tree-one-thread | 5.17 | 3.83 | 0.74× |
| tree-four-threads | 6.03 | 4.08 | 0.68× |
| kujo-source-tree | 7.80 | 8.04 | 1.03× |

The large literal case exceeded the 15% target. The regex and dense-output
cases exceeded the 25% target. A second optimized Linux run reproduced
the dense-output gap at 61.72 ms versus upstream's 27.63 ms with equivalent
results. [Second benchmark artifact](https://github.com/kujolang/kujo/actions/runs/48897692272/artifacts/16582117405) The hosted RSS samples reflect the benchmark
driver's prior allocations, so they cannot validate the peak-memory gate.
In particular, both tools and all scenarios after dense output reported
82.35 MiB. Use the timing and equivalence fields from this run.
The revised harness separates Linux RSS from the timing trials using GNU
time. A bounded Linux fixture measured a minimal child at 8,900 KiB via GNU
time versus 94,852 KiB via the contaminated direct wait, and measured
33,348 KiB after allocating 24 MiB. The revised release benchmark is
[tracked in hosted CI](https://github.com/kujolang/kujo/actions/runs/48898887820).

[Raw optimized Linux samples](evidence/benchmark-linux-optimized.json) · [Hosted Linux run](https://github.com/kujolang/kujo/actions/runs/48897119564/artifacts/16581222094)

## Release status

Experimental. Full CLI parity, forced memory mapping, full style and
hyperlink formatting, optimized built-in performance, a complete native
platform matrix, consumer workflows and release qualification remain open.
The [independent review](independent-review.md#continuation-review-of-external-input)
records early-close exit handling and resource limits for optional input
transforms. RunLedger attempt
`2026-12-11-codex-continue-native-search-release-blockers-001` identifies
this pass. ShipCheck passed 12 checks with four warnings and zero errors.
