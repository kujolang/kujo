# Kujo hardening follow-up for lint and parser limits

## Repository and baseline

Kujo is a Rust scripting language with a bytecode VM, an interpreter, editor
analysis, and local AI workflows. The clean `main` checkout started at
`9dd0ba1ff28ec22670edcd2129f1e3cf15012ddc`. Verified implementation ends at
`0df3d7248269dfa606db1cef4483a11a890a7a22`. The baseline passed 1,466 locked default-feature tests
with nine ignored across the library and CLI, JSON, and LSP contracts. The
paired lint benchmark retains the historical fixture from the previous lint
audit and uses a fresh baseline binary from this checkout.

## Findings

| ID | Priority | Evidence and correction | Status |
| --- | --- | --- | --- |
| LP-01 | P1 | Export validation cloned the complete token stream, retained AST spans it never read, and constructed edits that it discarded when a name was exported. Transfer token ownership to the same parser, suppress span collection for internal consumers, and prepare fixes after validating exports. | Fixed |
| LP-02 | P1 | Unreachable-code detection built a hash table for all source lines even when it could never enter the unreachable state. Skip that pass when no line has a recognized leading terminator. | Fixed |
| LP-03 | P0 | The type-mismatch regex could report annotation errors for words in comments or strings and initialized its regex set in ordinary lint invocations. Match short token sequences instead and retain one diagnostic per rule per line. | Fixed |
| LP-04 | P2 | The unused-binding pass missed standalone mutable declarations, which use the same binding rules. Include the parser's `mut` declaration form with the existing collision, interpolation, and export checks. | Fixed |
| LP-05 | P0 | Recursive type annotations and nested destructuring bypassed the existing expression-depth accounting. Route them through the shared limit and cover both branches under intentionally small test limits. | Fixed |
| LP-06 | P0 | Recursive exported statements and else-if clauses bypassed statement depth accounting. Route each branch through the shared depth guard and retain normal parsing and recovery. | Fixed |
| LP-07 | P2 | Lint CLI JSON rebuilt each diagnostic and edit as an intermediate JSON value. Use typed serialization in the established key order. Format JSON also cloned formatted text that it could hand off directly. | Fixed |

## Audit evidence

| Phases | Coverage |
| --- | --- |
| 0–1 | Reviewed the current repository guide and the earlier lint and filesystem audits, verified the branch and SHA, and ran the locked baseline. Inspected the CLI, parser, lexer, module loader, LSP analysis and JSON output paths. |
| 2–4 | Inspected token ownership, per-line unreachable facts, AST spans, recursive parse calls and fix construction. The original parser remains the authority for identifying exported names and determining whether recovery makes edits unsafe. |
| 5–6 | Reviewed agent entry points, MCP delegation, replay policy and bounded receipts from the preceding passes. The relevant output change here is removal of transient lint/format JSON copies. Model token counts, tool schema size, and replay throughput were outside measurement. |
| 7–10 | Reviewed invalid source handling, syntax depth, protected external and interpolated names, identifier collisions, CLI exit conventions and JSON ordering. Added regression coverage for malformed modules, comments and strings, valid mutable declarations, and parser diagnostics. |
| 11–13 | Retained the lockfile and existing Serde integration. The normal Rust test suite exercises the regressions. Timing samples were collected without introducing timing gates. |
| 14–16 | Updated the language limit and lint contracts. Kept the public parser span API and existing output shapes. No legacy implementation or integration fixture needed removal. |
| 17–18 | Applied the fixes and ran the checks listed below. |

## Performance

Timed `kujo lint <file> --json` on paired default-feature dev binaries
using seven alternating pairs after one warm-up pair on Intel macOS 26.6.2
with Rust 1.96.0. The fixture contains 1,600 numbered bindings and a print
using each. The module variants add an exported identity function, with one
variant ending in an unused binding. Every comparison produced byte-identical
JSON between builds.

| Workload | Source bytes | Baseline median ms (range) | Candidate median ms (range) |
| --- | ---: | ---: | ---: |
| Script with no issues | 62,270 | 81.3 (79.2–84.9) | 64.6 (63.3–67.5) |
| Module with no issues | 62,315 | 82.6 (79.6–86.2) | 63.0 (61.2–64.5) |
| Module with one autofix | 62,337 | 121.4 (111.8–159.7) | 81.6 (80.1–113.4) |

The exported-module case with a fix took 32.8% less wall time. Its median
was 18.6 ms above the candidate's no-fix module case. That difference includes
the syntax and export check required to offer an edit.

## Security, compatibility and remaining checks

The parser now enforces its existing resource limits on the additional
recursive grammar paths. The public parser still supplies AST spans when
requested through its existing method. Editor and runtime module consumers
retain statements and diagnostics and skip unused spans. Valid exported,
interpolated and colliding names remain protected, and syntax recovery in an
exporting module suppresses prefix fixes. Lint can now flag an unused
standalone mutable declaration and skips type-mismatch lookalikes appearing
only in comments or strings. JSON fields and exit codes, config, cassette
formats, environment variables and dependency versions retain their documented
contracts. The changes are contained in Kujo.

Full integration, Windows, and release-profile timing remain outside the
local verification matrix. Allocation and memory improvements were not
quantified. Recorded timings include startup and the other lint rules.

## Verification

The baseline used the same profile and the library, CLI, JSON, and LSP targets
from the following command. The candidate added parser, diagnostic, and examples
contracts.

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --test cli_json_contracts --test cli_contracts --test lsp_reliability_track \
  --test parser_diagnostics_contract --test diagnostics_golden --test docs_examples
```

- The selected candidate passed 1,505 tests, with nine ignored.
- `target/debug/kujo test --runtime vm` and `target/debug/kujo test --runtime dual`
  each passed all 150 runnable fixtures.
- `cargo fmt --all --check`, `git diff --check`, and
  `cargo audit --no-fetch --deny warnings` passed.
- `bash .github/scripts/check-release-state.sh` and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
