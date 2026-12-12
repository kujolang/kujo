# Kujo runtime and CLI hardening, December 12, 2026

## Repository and baseline

Kujo is a Rust scripting runtime with a VM, interpreter, editor tooling, and
local package and Agent Project workflows. The requested checkout started on
`codex/native-search` at `a6f46b947c56d4758f264356bfb777e18c743f2a`, with native
search benchmark changes already in progress. The hardening branch
`codex/runtime-hardening-20261212` used an independent worktree based on the
published search branch at `3a6570709d24fe1335b67e70bc9ab1743af729af`. Implementation
ends at `bafa129b93769afb157202c067c72225f3a07f41` before this report. Native
search work belongs to its own branch.

The baseline format check passed. The full locked baseline suite was stopped
during compilation when shared disk space ran low. No test failures can be
inferred from that interrupted run. Existing development binaries reproduced
the input-limit gaps and Workcell races. The formatter measurement used the
exact formatter from the starting commit.

## Findings

| ID | Priority | Area | Evidence and action | Status |
| --- | --- | --- | --- | --- |
| D12-01 | P0 | Formatter integrity | The formatter worked on individual lines and did not understand block comments or quoted strings inside interpolation. It could turn a comment delimiter into operators and change a literal's text. Mask lexer-derived spans before formatting and restore their exact bytes. Sort imports by the original spellings. | Fixed |
| D12-02 | P0 | Lean launcher | The launcher ran a 1,048,577-byte source file that the general CLI rejected. Share the bounded source reader, including the one-byte check for unknown sizes, and preserve each launcher's exit-code convention. | Fixed |
| D12-03 | P1 | Core packages | Package install, publish preview and frozen checks read metadata without a size cap. Package add read without a cap through its existing locked handle. Limit input and generated output to 8 MiB and preserve the original files when a limit is exceeded. | Fixed |
| D12-04 | P1 | Agent Project files | Inspect accepted project, provider, and package metadata even when padded beyond 8 MiB. The run path and optional inspection paths also read files without a cap. Reuse the regular-file reader and cap each file at 8 MiB. | Fixed |
| D12-05 | P0 | Agent prompts | Local runs accepted a user prompt that could exceed the effective 6,000-character budget and passed a shortened prompt downstream. Reject longer prompts before integration dispatch and keep the existing integration context budget. | Fixed |
| D12-06 | P0 | Workcell run integrity | Two synchronized mock Workcell children received the second run's command from the same definition path. Keep every run definition in a separate private file for its receipt. | Fixed |
| D12-07 | P0 | Shared Workcell state | With one mock Workcell child active, the next run made the shared SDK image directory temporarily incomplete. Keep a same-checkout lock across staging and child completion. Failed staging is cleaned by the temporary-directory guard. | Fixed |

## Implementation and compatibility

- `src/lexer.rs` and `src/formatter.rs` share lexical boundaries for block and line comments, strings, and interpolations. Regression tests cover comments spanning lines, interpolation with inner quoted text, carriage returns, original quoted import order, and idempotence. Formatting normalizes line endings outside the preserved spans.
- `src/source_input.rs` is compiled by both executable entry points. Both check regular-file length before allocating, cap streams before UTF-8 decoding, and keep the existing parser diagnostic code. The lean launcher reports exit 1 and the full parser CLI reports exit 3 for oversized source.
- Core package commands preserve TOML and the existing lockfile schema. Oversized files, generated metadata that would exceed the cap, and unreadable or non-regular input return I/O exit 5. Tests check exact-limit acceptance, over-limit rejection, output growth, and retained bytes after failures.
- Agent Project metadata and file prompts use the existing size cap and UTF-8 reader. Optional inspection data can be omitted when a read fails. Local prompts over 6,000 Unicode scalar values now return usage exit 2. The exact-limit test sends 6,000 multibyte characters to a fixture entrypoint.
- In one checkout, Workcell preparation and execution share an exclusive lock. Configuration evidence now lives in `.kujo-agent/workcell-run-*.json`, using per-run owner-only temporary-file creation and persistent paths for receipts. Concurrent invocations in independent checkouts remain independent. The mock Workcell contract checks retained definition contents, Unix permissions, and lock ownership through child completion.
- Public Rust signatures, CLI JSON schemas, dependency versions, and environment-variable contracts are unchanged. No changes in adjacent repositories are required. Existing Workcell receipts keep their recorded paths.

## Performance and efficiency

The paired formatter harness linked the same regex library and compiled both
formatter variants with `rustc -O` on Intel macOS and Rust 1.96.0. It measured six
calls per sample, discarded a warm-up pair, and alternated order across seven
pairs. Each workload produced byte-identical output across variants.

| Workload | Bytes | Base median ms (range) | Candidate median ms (range) |
| --- | ---: | ---: | ---: |
| `examples/arrays.kujo` | 430 | 4.83 (4.55–5.20) | 4.95 (4.69–5.10) |
| 4,000 generated declarations with string and line comment | 189,780 | 143.83 (138.75–174.82) | 158.12 (152.70–173.00) |

The second workload's median rose about 10% and its sample ranges overlapped.
The candidate scans with the lexer before formatting to establish the correct
lexical boundaries. The resource changes set byte ceilings. Peak memory,
release build size, end-to-end Workcell throughput, and model token usage were
unmeasured.

## Audit coverage

| Phases | Evidence reviewed |
| --- | --- |
| 0–1 | Repository guide, prior hardening reports, Cargo features and lockfile, CI and release gates, CLI contracts, baseline format and direct command reproduction. |
| 2–4 | Formatter fragment masking, source and metadata read paths, whole-file bounds, staging ownership, and subprocess lifetime. |
| 5–6 | Agent Project integration context and effective prompt size, streamed and replayed AI requests, cassette limits, tool-call parsing, and structured CLI output. No tool registration or replay schema edits were needed for these findings. |
| 7–10 | Lexer and CLI failure categories, malformed input, atomic package writes, read and lock handles, prompt checks before integration effects, Workcell staging and receipt identity. |
| 11–13 | Locked advisory scan, existing supply-chain and release CI, and targeted regression cases added to existing targets. |
| 14–16 | Performance guide, language and CLI contracts, Agent Project report, and the existing search and optional runtime feature boundaries. No experiments, fixtures, or release artifacts were removed. |
| 17–18 | Implemented the seven findings above and ran the verification below. |

## Remaining scope

The live Workcell backend and non-macOS execution were outside local
verification. Workcell uses a mock CLI in the new regression test. No open
implementation findings from this pass require a cross-repository change.

## Verification

The candidate used the default Cargo features. The Agent Project tests used
existing sibling ecosystem checkouts through `KUJO_AGENT_FIXTURE_ECOSYSTEM_ROOT`.

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast -j 2 \
  --lib --test cli_contracts --test cli_json_contracts \
  --test agent_project_contracts --test package_module_workflow_integration \
  --test docs_examples --test readme_contracts --test diagnostics_golden \
  --test lsp_reliability_track --test ai_replay_hermeticity_contract \
  --test ai_tool_history_contracts
```

- The selected Rust matrix passed 1,555 tests with nine ignored. The first
  candidate invocation caught a draft mock-script quoting error before testing.
  The corrected matrix was rebuilt and rerun in full.
- `kujo test --runtime vm` and `kujo test --runtime dual` each passed all 150
  runnable fixtures, with eleven configured skips each.
- Direct `kujo-run /dev/stdin` and `kujo check /dev/stdin` probes verified the exact
  source limit and the lower-bound diagnostic on oversized, invalid UTF-8 input.
- `cargo fmt --all --check`, `git diff --check`, `cargo audit --no-fetch --deny warnings`,
  `bash .github/scripts/check-release-state.sh`, and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
- The full Cargo integration matrix and live Workcell container execution were
  outside this receipt.
