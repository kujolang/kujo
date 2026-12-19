# Kujo Tree-sitter hardening, December 13, 2026

## Repository and baseline

The pass started from kujolang/kujo main at
`e6a5f8b036897b1dac71fb46a51c880159c2fd2a`. The verified implementation is
`fca1195a7ae7589ea524f47ae8e03b125a19df91`. Kujo's Rust parser owns the
language contract, and the separately generated Tree-sitter parser supplies
editor syntax trees and highlighting. The pass ran in an isolated checkout
to preserve in-progress native-search edits.

On macOS with Tree-sitter CLI 0.25.4, `tree-sitter generate` failed on the
baseline with an unresolved `return` and `{` grammar conflict. The LSP
workflow only checked that grammar, corpus, and query source files contained
selected strings, so it could pass without a generated parser.

## Findings and changes

| ID | Priority | Finding and evidence | Correction | Status |
| --- | --- | --- | --- | --- |
| TS-01 | P0 | A standalone-block production and optional return value competed for an opening brace. Generation failed before tests ran. | Align the statement grammar with the Rust parser, retain bare and value returns, and resolve lookahead for struct literals and control bodies. Verify both return forms and preserve dictionary return values. | Fixed |
| TS-02 | P0 | The fixture and query files named async, struct, and match rules the grammar lacked. The match corpus used case bodies without braces. | Implement those constructs, including enum patterns and default cases. Align the corpus and language-reference productions with the accepted braced case bodies. | Fixed |
| TS-03 | P1 | Operators shared a single precedence level. Calls only accepted identifiers, and common code hit errors for assignment, grouping, indexing, and imports. | Apply the language's precedence tiers and support postfix chaining, declarations, assignments, spread, imports, loop control and exception handlers. Distinct ordinary and optional member nodes prevent optional members from becoming assignment targets. Corpus cases verify grouping and malformed assignments. | Fixed |
| TS-04 | P1 | The generic variable query took precedence over more specific identifier captures. There was no checked file-type discovery descriptor. | Order captures so specific ones win. Register `source.kujo` and check keyword, member, function, type and literal captures in a dedicated fixture. | Fixed |
| TS-05 | P1 | CI could report healthy editor assets while the parser failed to generate. | Add a separate CI job that installs the pinned CLI, generates and compiles the parser, compares syntax trees and checks highlights. Keep the Rust asset-presence guard and require the descriptor and highlight fixture. | Fixed |

Generation explicitly emits ABI 14, preserving the editor ABI used by the old
generator fallback. Tree-sitter consumers get new node kinds and fields for
the additional syntax. Existing documented function and call corpus shapes
pass. Kujo execution, runtime CLI payloads, source syntax and Cargo
dependencies stay the same. The CI job adds a pinned development-only npm
tool. Generated parser files stay out of Git.

## Performance and security coverage

Generation now succeeds on the same toolchain that rejected the baseline,
and all tested files produce the expected syntax trees. There is no valid
baseline for measuring parser latency or allocation. No throughput, binary
size, or token savings are claimed.

The pass checked parser recovery and query validation for editor-provided
text, including failure on chained assignment and optional member assignment.
No new runtime trust boundary, subprocess interface, persistence, model
integration, schema, or CI credential is required. No separate security
finding or cross-repository change was identified.

## Scope and remaining work

| Phases | Coverage |
| --- | --- |
| 0–1 | Verified the exact Git baseline, runtime grammar, editor docs, generated-file policy, tools, and previous audit history. Ran the baseline generator and recorded its failure. |
| 2–4 | Reused list productions and modeled operator precedence explicitly. Inspected generated artifacts and preserved runtime dependencies. No resource regression measurement was possible against the invalid baseline. |
| 5–6 | Syntax and highlight checks now emit focused fixture results. Agent schemas, model calls, retries, and context assembly are outside the editor grammar path. |
| 7–10 | Verified syntax-error cases, brace ambiguity, rule and query compatibility, and deterministic regeneration. The editor path adds no persistent state, concurrent writer, network input or runtime capability. |
| 11–13 | Pinned the CI tooling, compiled the parser during checks, and verified actual trees and captures alongside the existing source guard. |
| 14–16 | Updated the editor docs, corrected documented match syntax, and ignored generated parser files. Kept existing queries, corpus and Rust asset guard. |
| 17–18 | Implemented and verified the findings below. |

The Tree-sitter grammar remains a subset for editing. Destructuring bindings
and interpolation structure are outside the checked coverage. Full runtime
parity and host-specific editor installation were outside this pass.

## Verification

- `tree-sitter generate` in the archived baseline failed as expected on the
  pre-existing return conflict.
- `npm --prefix tree-sitter-kujo run check` passed on macOS with Tree-sitter
  CLI 0.25.4, with 13 corpus cases and 11 highlight assertions.
- `tree-sitter parse --quiet --stat` from the grammar directory succeeded for
  twelve examples covering collections, imports, async, pattern matching,
  structs, simple functions and loops.
- `CARGO_MANIFEST_DIR="$PWD" rustc --edition=2021 --test tests/tree_sitter_kujo_assets.rs -o ../tree-sitter-assets`
  and `../tree-sitter-assets` passed. The full Rust suite was outside this
  editor-only pass.
- `cargo fmt --all --check`, `git diff --check`,
  `bash .github/scripts/check-release-state.sh`, and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed. Ruby YAML
  parsing confirmed both jobs are present in the LSP workflow.
