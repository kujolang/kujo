# Kujo repository hardening, December 11, 2026

## Repository and baseline

Kujo is a Rust implementation of a scripting language with a bytecode VM,
an interpreter, editor tooling, and local workflow and AI primitives. The audit
started on a clean `main` at `4e53b3638f1b1ae4df0024d083751466c7b2ab0b`.
The implementation ended at `09862489b9b55031a6ab9d884af45e2b3bd8e781`.

The baseline ran from a detached checkout with the default Cargo features.
The full integration build was stopped during dependency compilation to stay
within the available volume space for this repository's hundreds of separately
linked test binaries. The paired checks used the library and affected contract
targets. Four baseline Agent Project cases initially lacked sibling fixture
checkouts. Linking the existing sibling repositories into the temporary
checkout's parent provided the same fixtures used by the candidate.

## Findings and changes

| ID | Priority | Area | Finding and evidence | Action and verification | Status |
| --- | --- | --- | --- | --- | --- |
| D11-01 | P0 | Credential integrity | `parse_env_file` trimmed whole lines, so subsequent reads and unrelated project updates could strip valid trailing bytes. `read_stdin_secret` trimmed every trailing CR and LF and could accept the prefix of a longer input. | Preserve bytes after the first equals sign and allow one optional line ending. Read one byte beyond the largest possible framed value. Exercise the stdin limit and credential round trips through an unrelated update. | Fixed |
| D11-02 | P1 | Editor performance | `check_type_annotation_syntax` rescanned the token suffix for each `Option` and `Result`, including the interior of every nested annotation. | Walk tokens once with an angle-bracket stack. Preserve per-depth comma checks, diagnostic precedence, codes, and positions. Exercise malformed, nested, and unclosed annotations. | Fixed |
| D11-03 | P0 | Source loading | Runtime module loads and type analysis read module files to completion before tokenizing, bypassing the source limit on CLI entry files. Editor overlays could also pass a larger import into type analysis. | Share a regular-file check and a bounded read between the runtime and type checker. Exercise exact-limit reads, growth after caching, non-file sources, and oversized editor overlays. | Fixed |
| D11-04 | P0 | Workflow exit contract | `WorkflowRegistry::execute_external` returned a deserialized report even when the subprocess failed and claimed a passing status. | Return a runtime error for a failed process that emits a non-failure report. Preserve structured `fail` reports and test both cases through `kujo pack run --json`. | Fixed |
| D11-05 | P0 | Pack discovery | `discover_all_packs` split `KUJO_PACK_PATH` at every colon, including a Windows drive letter. | Use the platform path-list separator. Exercise two explicit entries and a path containing spaces through the CLI. | Fixed locally. Windows execution requires the platform matrix. |

## Audit coverage

| Phases | Evidence and decision |
| --- | --- |
| 0–1 | Reviewed the repository guide, `Cargo.toml`, `Cargo.lock`, the language and CLI contracts, representative fixtures, and the CI and release entry points. Established the default-feature baseline and paired runtime and editor checks. |
| 2–4 | Read the editor annotation scan, module loader and type-analysis cache, and DocGen discovery. Removed repeated annotation traversal and bounded imported source reads. DocGen already caps discovery retention and reads. |
| 5–6 | Reviewed `AGENTS.md`, the MCP package delegation in `src/mcp_make.rs`, AI tool-loop and cassette handling in `src/interpreter/native_functions/http.rs`, and workflow output capture. The guide links to detailed contracts, the runtime delegates server scaffolding to the MCP package, strict replay returns before network execution, and tool history remains available with a step ceiling. No schema registration or handoff output redesign was measured in this pass. The workflow runner already bounds stdout and stderr and rejects truncated structured reports. |
| 7–8 | Examined credential validation and redaction, import path confinement, module source handling, subprocess status, and LSP transport framing. Corrected input and exit handling at the consumers and retained existing JSON shapes. |
| 9–10 | Reviewed project credential locking and atomic replacement, source cache invalidation, stable pack discovery order, and VM/interpreter import sharing. Added checks for credentials surviving sibling updates and for cache invalidation when a file grows beyond the source limit. |
| 11 | Ran RustSec against 625 locked packages. Cargo features, vendor patches, and dependency versions retain their existing roles in the platform matrix. |
| 12–13 | Added behavioral unit regressions and extended the existing CLI contract target. The cases run in the normal Rust test suite without timing thresholds. |
| 14–16 | Updated the language spec, LSP reliability guide, workflow-pack and machine-readable CLI contracts, Agent Project guide, and changelog. Retained stable compatibility paths, benchmark evidence, and experimental tooling. |
| 17–18 | Applied the five changes above and reran the paired checks. |

## Performance and efficiency

Timed `kujo lsp-diagnostics <file> --json` on the baseline and candidate
dev binaries, with five alternating pairs after one warm-up pair. The input
repeated the declaration `func check_{i}(value: <type>) { return value }`
with `<type>` built from `Option<` repeated to the stated depth, then `int`,
then ` >` repeated to the same depth. Both binaries produced byte-identical
empty diagnostic arrays. The malformed nested-annotation regression also
produced byte-identical JSON across the two builds.

| Workload | Source bytes | Baseline median ms (range) | Candidate median ms (range) |
| --- | ---: | ---: | ---: |
| 200 functions, eight nested types | 23,090 | 140.7 (133.7–141.5) | 137.4 (133.0–139.7) |
| 800 functions, 48 nested types | 380,690 | 7,556.9 (6,810.4–8,082.8) | 7,737.8 (6,799.1–8,085.7) |

The annotation pass now visits each token once. These end-to-end measurements
include parsing, analysis, and process startup. The ranges overlap and give
no clear end-to-end timing change.

Token counts, allocations, peak memory, release-profile timings, and binary
size were outside the measurements. The module reader enforces the byte cap,
and the boundary tests exercise it.

## Compatibility and scope

Projects with imported modules above 1 MiB must split those modules. Agent
credential files keep their existing format. Bytes after the first equals sign
are literal, including trailing whitespace. Stdin accepts one value and one
optional line ending. On Windows, separate `KUJO_PACK_PATH` entries with
semicolons. Failed workflow-pack children can no longer produce a successful
result by emitting a non-failure report. The JSON report schema, public Rust
signatures, and dependency versions are unchanged.

The scope was this repository and the affected local paths. The sibling
ecosystem checkouts supplied test fixtures.

## Remaining verification

- Platform matrix. The path-list test uses the native separator and passed on
  macOS. Windows behavior still requires the Windows CI runner.
- Broader coverage. The full integration suite, Clippy gate, external editor
  matrix, and release-profile benchmarks were outside the completed checks.

## Verification

Baseline and candidate used Rust 1.96.0 on Intel macOS 26.6.2. The selected
Cargo command was:

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --test cli_contracts --test cli_json_contracts --test diagnostics_golden \
  --test docs_examples --test readme_contracts --test lsp_reliability_track \
  --test agent_project_contracts
```

- Baseline selected targets passed after providing the sibling fixtures and
  rerunning the Agent Project contract binary. The total was 1,463 passing
  tests and nine ignored.
- The candidate ran the command above with four additional targets:
  `--test module_cache_source_state --test package_module_workflow_integration
  --test ai_replay_hermeticity_contract --test ai_tool_history_contracts`.
  All 1,492 tests passed, with nine ignored.
- `kujo test --runtime vm` and `kujo test --runtime dual` passed 150 of 150
  runnable fixtures each on both builds. Eleven fixtures were skipped as
  configured in each run.
- Paired CLI checks confirmed accepted source exactly at the limit in both
  runtimes, proper rejection above the limit, a failing pack process producing
  a runtime error, and exact project credential bytes after a second write.
- `cargo fmt --check`, `git diff --check`, and the locked dependency audit
  passed. The audit used `cargo audit --deny warnings` on the baseline and
  `cargo audit --no-fetch --deny warnings` on the same lockfile after changes.
- `bash .github/scripts/check-release-state.sh` and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
