# Native search verification

See the [completion pass](completion-pass.md) for the latest flag and
helper changes. See the [continuation report](continuation.md) for the expanded CLI profile,
native retention fix and platform qualification. The measurements below
describe the initial implementation.

## Readiness

**Experimental.** Kujo now provides three local entry points backed by the
same search implementation. The compatibility profile is incomplete, and
the performance, platform, reliability and Factory release gates remain
open. Continue using your established ripgrep build for workloads that
require complete 16.0.0 behavior.

## Implementation inventory

- `src/search/` owns argument and config parsing, matching, binary and
  decoded input, recursive selection, context, scheduling and CLI output.
- `src/main.rs` adds an early `grep` command. `src/bin/rg.rs` and
  `Cargo.toml` provide the optional standalone target and PCRE2 feature.
- `modules/search.kujo` implements language-facing composition and tasks.
  `src/module.rs`, type checking and native runtime dispatch expose it
  as the embedded `std.search` module with the existing FS-read policy.
- `tests/search_cli_contracts.rs`, `tests/search_native_contracts.rs`,
  `scripts/native_search_verify.py` and `fuzz/fuzz_targets/search_scan.rs`
  verify the executable and API boundaries. CI adds a Linux, Darwin and
  Windows build-and-test job. Actual platform coverage appears below.
- The [architecture decision](architecture.md) documents the capability
  audit, language and native boundaries, dependency choices and acceptance
  work packages. See [third-party notices](../../THIRD_PARTY_NOTICES.md).

The Kujo source is the public language module. Matching, directory walking,
buffer handling, CLI operation and runtime binding are handwritten Rust with
focused component libraries. No Rust/Kujo percentage includes unrelated
runtime code, generated inventory or tests. No compiler opcode or JIT
changes were required in this increment.

## Compatibility method

The oracle is ripgrep 16.0.0, commit
`669cb4c755db20b26c3af3d923c042ae224c7496`. Build it separately, then build
both Kujo entry points with the same optional feature choice.

```sh
git clone --branch 16.0.0 --depth 1 https://github.com/BurntSushi/ripgrep /tmp/ripgrep-16
cargo build --manifest-path /tmp/ripgrep-16/Cargo.toml --locked --release --features pcre2
cargo build --locked --release --features search-rg,search-pcre2 --bin kujo --bin rg
python3 scripts/generate_search_compatibility.py /tmp/ripgrep-16 --check
python3 scripts/native_search_verify.py differential \
  --upstream /tmp/ripgrep-16/target/release/rg --kujo target/release/kujo \
  --kujo-rg target/release/rg --report /tmp/kujo-search-differential.json
python3 scripts/native_search_verify.py benchmark \
  --upstream /tmp/ripgrep-16/target/release/rg --kujo target/release/kujo \
  --kujo-rg target/release/rg --candidate-profile release \
  --report /tmp/kujo-search-benchmark.json
```

The differential harness compares exit status, stderr and stdout. JSON
comparison parses one record per line, retains ordering of events and arrays,
and discards documented duration fields. It preserves raw stdout and stderr
as base64. The benchmark first validates equivalent results. Its unsorted
tree workloads compare the multiset of complete output lines. Timing is
warm-cache, includes startup, alternates tool order, and records per-trial
wall time, user and system CPU time, and peak resident memory. No cold-cache
results were collected.

The [compatibility inventory](compatibility.json) is generated from the
upstream flag definitions. Implementation and fixture association are
separate from a passing test. Remaining surface includes compression and
preprocessing, mmap, full style and hyperlink support, timestamp sorts,
advanced execution limits, upstream help and diagnostic formatting, shell completion, and additional flag interactions.

## Platform and real consumers

| Target | Status |
| --- | --- |
| macOS x86-64 | Native host used for local execution |
| macOS ARM64 | CI target pending observed result |
| Linux x86-64 | CI target pending observed result |
| Linux ARM64 | Release target, pending search execution |
| Windows x86-64 | CI target pending observed result |
| Windows ARM64 | Pending Kujo distribution and search verification |

| Consumer | Invocation | Evidence and limitation |
| --- | --- | --- |
| Kujo interpreter flag dependency map | `rg` on PATH | Isolated PATH run succeeded against standalone and oracle. Markdown matched after excluding only the generated date. |
| Kujo TODO triage | `rg` on PATH | Isolated PATH run succeeded against standalone and oracle. Markdown and CSV matched byte-for-byte. |
| jq | Standalone JSON Lines through isolated PATH | One matching record parsed and validated with its one-based line number. |
| Telescope | Configurable `vimgrep_arguments` | Source reviewed. The editor workflow was untested. |
| VS Code | App-controlled ripgrep subprocess | Source reviewed. The app workflow was untested and an isolated PATH trial alone cannot establish compatibility. |
| fzf | Configurable shell reload command | Documentation reviewed. Interactive reload and cancellation were untested. |
| Agent and indexing tools | Tool-specific executable or native bindings | Integration candidates only. |

[Telescope configuration](https://github.com/nvim-telescope/telescope.nvim/blob/master/lua/telescope/config.lua) · [VS Code text search engine](https://github.com/microsoft/vscode/blob/main/src/vs/workbench/services/search/node/ripgrepTextSearchEngine.ts) · [fzf advanced usage](https://github.com/junegunn/fzf/blob/master/ADVANCED.md)

## Factory and release gates

Software Factory 0.2.0 generated a feature team plan with Chain of Command
roles and required independent review, trusted tests and source-bound
release evidence. Its existing-repository repair executor is qualified for
a limited Node path. The local Workcell Docker security-profile check
blocked an isolated run on this Mac. Factory Floor, source-bound Dispatch
execution and replay were therefore unverified. Local owners divided CLI,
filesystem, runtime and verification work. The
[independent review](independent-review.md) records findings and limits.

RunLedger attempt `2026-12-11-gpt-6-kujo-native-search-ripgrep-compatibility-001`
started against `90ff01d7b8a3d992513dbec71b937b1f5cc0863f`. The clean baseline
working copy used the pre-change Kujo fixture runner, where 150/150
VM fixtures passed and 11 were skipped by the runner. Spec strict validation
passed. ShipCheck's repository gate passed 12 checks and returned four
warnings. That gate reports repository hygiene, while the search compatibility
and performance gates use executable comparisons.

## Test results

- Both repository executables passed all **114** executed differential cases,
  with zero failures and one skip because the macOS test volume rejected an
  invalid UTF-8 filename. This count describes fixtures, not complete flag
  coverage. Unsupported and partially supported options are listed in the
  manifest. Its inventory covers 108 logical options and 194 spellings. It
  marks 52 implemented, 35 partial and 21 unsupported. It links 53 options
  to at least one differential fixture.
- Search CLI contracts passed **5/5**, native API contracts passed **4/4**
  in both VM and interpreter, and independent native scope probes passed
  **10/10** across the two runtimes. The existing CLI contracts passed
  **34/34**. Each of the VM and dual fixture suites passed **150/150**, with
  11 inventory skips. Regex and standard-library reference contracts passed.
  Eval passed **3/3** assertions and the default build passed `cargo check`.
- Release acceptance still requires the full Cargo regression and fuzz
  runs, native platform testing, complete CLI behavior and release builds.

## Performance results

The local host was an Intel Core i7-9750H with 12 logical CPUs, AVX2,
16 GiB RAM and macOS 26.6.2 on APFS. All ten workloads produced equivalent
results before timing. Values are warm-cache medians of five trials after one
warmup. Each candidate uses its development profile, with the built-in CLI
compiled using `-C debuginfo=0` for available disk space. The upstream
oracle uses its optimized release profile. Ratios show observed development
performance and leave the optimized-release targets unverified.

| Scenario | Upstream ms | Kujo grep ms | Kujo rg ms | Kujo/upstream (grep / rg) | Peak RSS MiB (upstream / grep / rg) |
| --- | ---: | ---: | ---: | ---: | ---: |
| startup | 12.0 | 33.0 | 19.8 | 2.75× / 1.65× | 2.07 / 8.75 / 4.36 |
| large-literal | 19.6 | 267.4 | 259.0 | 13.64× / 13.21× | 2.16 / 8.79 / 4.36 |
| large-no-match | 17.0 | 216.5 | 205.3 | 12.72× / 12.06× | 2.12 / 8.73 / 4.33 |
| large-literals | 20.3 | 232.5 | 221.3 | 11.47× / 10.92× | 2.29 / 8.99 / 4.48 |
| large-regex | 18.0 | 725.7 | 720.9 | 40.30× / 40.03× | 2.50 / 9.69 / 5.31 |
| common-output | 59.0 | 1989.0 | 1902.9 | 33.73× / 32.27× | 2.16 / 8.92 / 4.41 |
| standard-input | 18.5 | 279.5 | 269.6 | 15.07× / 14.53× | 2.13 / 8.62 / 4.32 |
| tree-one-thread | 34.7 | 77.7 | 64.5 | 2.24× / 1.86× | 2.25 / 9.05 / 4.60 |
| tree-four-threads | 25.6 | 64.5 | 45.6 | 2.51× / 1.78× | 3.10 / 10.41 / 5.48 |
| kujo-source-tree | 36.3 | 237.4 | 222.6 | 6.53× / 6.12× | 3.76 / 11.31 / 6.80 |

The literal prefilter now checks the rest of a buffer after resolving a split
record. With the standalone development build profile held constant, median
large literal time decreased from 587.7 ms to 259.0 ms, and large no-match time
decreased from 624.2 ms to 205.3 ms. The ordinary regex workload changed
from 731.0 ms to 720.9 ms. The four-worker tree case was slower in the second
run, 45.6 ms versus 38.9 ms. Different built-in executable debug-link settings
prevent attributing its startup differences to the scanner change.

The native in-process fixture compiled its pattern before timing, searched
2,800,019 bytes, and asserted one matched line per trial. Its median was
207 ms after one warmup. Run it with
`kujo run benchmarks/native-search-api.kujo --allow-clock` after building Kujo.

[Final raw samples](evidence/benchmark-final.json) · [Before optimization](evidence/benchmark-pre-optimization.json) · [Native API samples](evidence/native-api-timing.json)

The raw sample JSON uses path placeholders for local directories. Wall, CPU
and RSS samples, output checks and dataset metadata retain their measured
values.

## Remaining release gates

| Gate | Status |
| --- | --- |
| Architecture | Shared engine and three entry points verified. Hot-path and CLI orchestration remain Rust-hosted. |
| Compatibility | Fixture profile passed. Unsupported flags and untested combinations remain. |
| Performance | Literal development throughput improved. Optimized end-to-end parity and memory targets remain unverified. |
| Reliability | Existing native memory budgets omit some retained match metadata. Before-context span retention was reproduced independently. Full fuzz and target-platform reliability gates remain open. |
| Distribution | Both macOS x86-64 development archives passed checksum, extraction and search smoke checks. Optimized release artifacts and platform signing remain pending. |
| Evidence | Pinned oracle, differential runs, benchmarks, local reviews, Spec, Eval and ShipCheck are available. Qualified Factory execution and replay remain open. |

A 1 MiB input of dense literal matches in an untrusted inverted scan yielded
zero selected records, yet setting before-context to 512 raised peak process
RSS from 16,863,232 bytes to 34,418,688 bytes. The native Context ring stores
rejected records' spans even though the native context event omits them.
That result is an open resource-limit finding.

[Integration inventory and migration requirements](ecosystem.md) · [Factory team plan](evidence/factory-team-plan.json)

The streaming walker passes already-open files to the scanner only on Linux. Other platforms use the path-based task, including when all search features are enabled.
