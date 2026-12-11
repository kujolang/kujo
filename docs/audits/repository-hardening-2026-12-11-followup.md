# Kujo hardening follow-up, December 11, 2026

## Repository and baseline

Kujo implements a scripting language, VM and interpreter, editor server, and
local AI and package workflows in Rust. This pass started from the first
December 11 audit commit, `4772f48ea518c533aa93b764796cf5dd26dbaab6`, on a clean
`main`. Verified implementation ends at `0451f6727a52e94dca97a797c982489fca16b9c4`. The baseline
default-feature library and six affected integration targets passed 1,468 tests
with nine ignored. The baseline CLI also reproduced the lint mutations, invalid
combined JSON output, and formatter flag conflict below.

## Findings and fixes

| ID | Priority | Finding | Evidence and correction | Status |
| --- | --- | --- | --- | --- |
| D11F-01 | P0 | The unused-variable fix could rewrite a string instead of the declaration. | `check_unused_variables` matched the first printed spelling on the line. Use the identifier's lexer byte offset and preserve tabs, Unicode, and all intervening text. Cover an earlier literal followed by a declaration. | Fixed |
| D11F-02 | P0 | Lint could rename bindings referenced in string interpolation or exported from a module. | The outer tokens omit interpolation references and an export can be used by another file. Traverse nested interpolation expressions and reuse the runtime's export collector. Exercise both in one fixture. | Fixed |
| D11F-03 | P0 | Lint could generate a conflicting or overlong identifier. | Check proposed names against identifiers in both outer tokens and interpolation. Enforce the lexer's identifier length before offering a fix. | Fixed |
| D11F-04 | P0 | Applying or even attempting a lint fix rewrote CRLF to LF. | Keep each original line terminator while applying the edits. Exercise mixed LF and CRLF and a final line with no terminator. | Fixed |
| D11F-05 | P0 | `lint --fix --json` put prose before the issue array. | Write only the existing issue array in JSON mode. Exercise both mutation and no-op through the CLI. | Fixed |
| D11F-06 | P0 | `format --check --write` changed files and still reported a failed check. | Reject the flag combination at argument parsing, for human and JSON output. Verify both cases leave the input bytes intact. | Fixed |
| D11F-07 | P0 | Concurrent `kujo init` calls could overwrite an initializer's files. | Stage each output beside its destination and publish without replacement. Concurrent callers reuse existing paths. Exercise concurrent initialization and an already customized project. | Fixed |
| D11F-08 | P0 | Unopened editor documents and AI replay opened disk paths before checking their file type. | Use the module loader's nonblocking, handle-based regular-file check at both boundaries. Validate before reading and preserve ordinary file symlinks. Test the editor size ceiling, cassette misses, and non-file input. | Fixed |
| D11F-09 | P2 | Formatter mismatch and lint error exit codes were documented as generic failure code 1. | The CLI returned code 4 in both modes before and after this pass. Document the observed contract and verify with a formatting mismatch and lexer-error fixture. | Fixed in documentation |

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Reviewed the previous audit, the locked Cargo profile and CI test matrix, the lint and format CLI contracts, lexer offsets, module export collection, replay fixtures, and package invocation paths. Captured the baseline CLI and selected tests. |
| 2–4 | Inspected the lint passes, edit assembly, source and replay open paths, and DocGen read limits. Reused parser and lexer facts, removed the text search from autofix, and required regular files before LSP and cassette reads. |
| 5–6 | Reviewed request normalization, strict and fallthrough replay, cassette serialization, SSE aggregation, schema delegation from the previous pass, agent-facing docs, and lint JSON emission. Kept diagnostics machine-readable while preserving the existing report shape. Model token and tool schema sizes were outside measurement. |
| 7–10 | Reviewed flag handling and IO exit reporting, LSP file opening and source stream compatibility, cassette miss versus read failure, and package staging. Added fail-closed flag handling, source preservation tests, and create-without-replacement semantics. |
| 11–13 | Reused locked Cargo dependencies, tempfile, cap-std, and cap-fs-ext. Regression assertions run through existing library or integration targets without relying on timing thresholds. |
| 14–16 | Updated the CLI, AI, LSP, and package guide contracts and changelog. Retained CLI source streams, existing cassette format, and release and compatibility artifacts. |
| 17–18 | Implemented the corrections above and ran the checks below. |

## Performance and efficiency

Timed the baseline and candidate dev binaries on Intel macOS 26.6.2 with
Rust 1.96.0 using seven alternating pairs after one warm-up pair. The command
was `kujo lint <file> --json`. The generated files contained 1,600 numbered
bindings and one print using each binding. The module variants added one
exported function, with one variant also ending in an unused binding. Each
pair produced byte-identical JSON. Local build activity contributed timing
variation.

| Workload | Source bytes | Baseline median ms (range) | Candidate median ms (range) |
| --- | ---: | ---: | ---: |
| Script with no issues | 62,270 | 120.4 (92.4–167.8) | 122.8 (97.7–181.3) |
| Module with no issues | 62,315 | 157.1 (110.5–181.9) | 170.1 (124.6–315.0) |
| Module with one autofix | 62,337 | 123.5 (115.2–129.2) | 176.7 (167.5–207.4) |

The first two timing ranges overlap. The module with an autofix pays for an
extra parse to resolve exports reliably. No token, allocation, RSS, or
binary-size measurements were taken.

## Security and integrity

Editor disk reads and cassette replay validate the opened file handle before
reading. Tests exercise the editor size ceiling, file type rejection, and the
strict replay boundary. Startup files are staged before publication and kept
intact when initialization encounters an existing destination.

## Compatibility

The lint issue schema remains an array. Sources keep their line endings and
lint reports describe the original source before applying fixes. Combined
formatter flags now return usage exit code 2. Select check or write for each
invocation. For `kujo init`, each generated file is published independently.
Editor disk reads and cassette replay require regular files. The CLI source
entry point retains its bounded source stream support. The cassette schema,
configuration, environments, and external ecosystem package interfaces remain
compatible.

## Remaining verification and cross-repository work

The full Rust integration suite, release-profile timings, external editors,
and Windows runtime checks were outside this local matrix. The changes and
their regression fixtures are contained in Kujo.

## Verification

Baseline and candidate used the same locked, default-feature selection:

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --test ai_replay_hermeticity_contract --test ai_tool_history_contracts \
  --test cli_contracts --test cli_json_contracts --test lsp_reliability_track \
  --test package_module_workflow_integration
```

- Final candidate passed 1,474 tests in the selected matrix, with nine ignored.
  The first candidate build compiled a draft fixture with unsupported export
  block syntax. The fixture now uses a valid exported constant, and the full
  selected matrix was rerun.

- `kujo test --runtime vm` and `kujo test --runtime dual` passed 150 of
  150 runnable fixtures each. Eleven fixtures were skipped as configured.
- Direct CLI checks verified the corrected lint case, preserved stdin
  execution with `kujo run /dev/stdin`, and established the formatter and lint
  exit codes in both text and JSON modes on both builds.
- `cargo fmt --check`, `git diff --check`, and
  `cargo audit --no-fetch --deny warnings` passed.
- `bash .github/scripts/check-release-state.sh` and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
