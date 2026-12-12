# Kujo lint and parser hardening, December 12, 2026

## Baseline and scope

Kujo is a Rust programming language with a VM, interpreter and CLI.
This pass started from `2b3d0d01fb581cbcb3a0b2db1fb105b1473282fd` on
`main`, with 1,465 passing Rust tests and nine ignored in the prior locked
verification at that exact revision. The implementation ends at `8a0f70b8fa9058935dbdbd6f86e9d788a5a5a576`.
A separate sparse checkout preserved
the existing native-search work. The previous report is
[Kujo lint validation hardening](repository-hardening-2026-12-12-lint-validation.md).

## Findings

| ID | Priority | Area | Evidence, impact and correction | Status |
| --- | --- | --- | --- | --- |
| LP-01 | P1 | Parser | The parser parsed identifier-led expression statements twice, including calls that lint must validate. Reuse the first expression when the next token is outside the assignment grammar. This also removes duplicate expression spans. | Fixed and measured |
| LP-02 | P1 | Parser | An expression with no binary operator went through eight precedence levels during export validation. Use one precedence loop with recursion limited by strictly increasing precedence. Preserve left associativity, the operator tiers used by collection literals, and the parser's full syntax validation. | Fixed and measured |
| LP-03 | P0 | Parser | Speculative destructuring left diagnostics behind for valid array and dictionary expression statements. Restore the diagnostic checkpoint when falling back to expression parsing. Malformed destructuring assignments still get diagnostics. | Fixed |
| LP-04 | P0 | Editor spans | The AST used a Unicode identifier's character width as its byte width, which could produce a byte range that ends inside a UTF-8 code point. Use the source spelling's byte length for identifiers while preserving character-based columns. | Fixed |
| LP-05 | P2 | Lint | Autofix discarded the second and later suggestions on a line. Verify each prefix insertion against the original line, apply them together, and preserve original line endings. Unfamiliar or conflicting replacements keep the existing first-fix behavior. | Fixed |

Lint still parses every statement when export validation is required.
The runtime's export collector identifies public bindings. Any parser
diagnostic in such a module suppresses prefix fixes. Tests cover export
protection, interpolated uses, name collisions, identifier length,
mixed line endings, same-line UTF-8 edits and the CLI's single JSON
issue array.

## Performance

Seven alternating measured pairs after a warm-up pair timed
`kujo lint <file> --json` on Intel macOS with Rust 1.96.0 and local build
activity. Both binaries used the default features and unoptimized dev profile.
The fixture used 1,600 bindings, each followed by a print call. The modules
added an export and the fix workloads added an unused private binding. The
Unicode fixture used a non-ASCII character in every numbered identifier.
The baseline and candidate returned byte-identical JSON throughout.

| Workload | Bytes | Baseline median ms (range) | Candidate median ms (range) |
| --- | ---: | ---: | ---: |
| ASCII script, no issues | 62,270 | 50.4 (44.4–74.0) | 53.7 (47.0–55.5) |
| ASCII module, no issues | 62,315 | 50.6 (47.8–61.1) | 51.4 (46.7–200.9) |
| ASCII module with one fix | 62,337 | 62.3 (57.8–71.4) | 54.5 (50.6–67.2) |
| UTF-8 module with one fix | 68,737 | 64.6 (60.5–80.1) | 56.1 (53.1–67.0) |

The ASCII module with a fix was 12.5% faster end to end. The UTF-8 module
with a fix was 13.2% faster. The two workloads that skip export validation
serve as timing controls and showed overlapping ranges.

An isolated debug probe timed the same full parser pass and runtime export
collector on the ASCII fixture, excluding tokenization and token copying.
It verified the same exported name and measured 108 samples per build. The
median fell from 15.0 ms (11.2–29.7 ms) to 5.2 ms (4.3–18.2 ms), a 65.4%
reduction for the isolated validation pass. Peak memory, binary size and release-profile timing remain unmeasured.

## Source integrity and compatibility

`src/parser.rs` shares one grammar between lint and runtime validation.
`tests/parser_diagnostics_contract.rs` covers operator precedence, single span
recording, collection statement recovery, and UTF-8 byte boundaries.
`src/linter.rs` composes verified edits. The lint unit tests and
`tests/cli_json_contracts.rs` cover same-line edits and a clean second run.
Autofix keeps the runtime export check, interpolation checks and recovery
diagnostics. Public signatures, the issue JSON schema, environment variables,
configuration and file formats are unchanged. A consumer of parser spans
may observe the removal of duplicate spans and valid UTF-8 ranges. A caller
of `lint --fix` can see several prefixes applied in one pass.

## Verification

Locked default-feature Cargo verification passed 1,470 tests with
9 ignored. The command reused the local target and the four matching
vendor patch directories from the original checkout.

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --test parser_diagnostics_contract --test cli_json_contracts \
  --test diagnostics_golden -j 1
```

- The documented and general CLI suites passed against the candidate
  `kujo` binary. The unchanged suites `tests/docs_examples.rs`,
  `tests/readme_contracts.rs`, and `tests/cli_contracts.rs` were compiled
  with `rustc --edition=2021 --test -C debuginfo=0`, the Cargo test
  environment and the locked local dependencies. They passed 6, 2 and 34
  tests respectively.
- `kujo test --runtime vm` and `kujo test --runtime dual` passed all 150
  runnable fixtures in each mode. Eleven fixtures were skipped by policy.
- A differential probe compared AST hashes and diagnostic counts for
  456 checked-in Kujo files under `tests/` and `examples/`. AST hashes
  matched. The deliberately malformed DocGen fallback fixture lost one
  diagnostic from the speculative destructuring branch and retained the
  original syntax failure.
- `cargo fmt --all --check`, `git diff --check`,
  `cargo audit --no-fetch --deny warnings`,
  `bash .github/scripts/check-release-state.sh` and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.

## Cross-repository follow-ups and remaining work

There are no required companion-repository changes or open issues from
the verified paths. Release-profile and cross-platform performance
remain unmeasured.

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Compared the current main SHA, exact prior baseline artifacts and isolated checkout status. Used the repository's locked Rust tests and the CLI fixture path. |
| 2–4 | Removed repeated expression construction, lookaheads through precedence layers and duplicate span entries. Kept the parser and export collector as the single authority for syntax and export names. |
| 5–6 | The touched path emits the same lint JSON fields and needs no prompt, tool schema, replay cassette, retry or agent context. These workflows had no implementation changes and were outside performance measurements. |
| 7–10 | Checked syntax recovery, exported and interpolated references, prefix collisions, UTF-8 byte boundaries, stable precedence and source line endings. No package, file permission, network, capability or concurrency contract changed. |
| 11–13 | Reused existing tests and dev build configuration. The lockfile and dependencies were unchanged. Timing results are evidence, without a timing-based pass condition. |
| 14–16 | Updated the CLI contract and changelog. Existing structured issue locations and replacement text remain based on the original input. No companion repository changes were needed. |
| 17–18 | Implemented the fixes and verified the parser, lint and runtime paths detailed above. |

Local verification used macOS and the default Cargo feature set.
Cross-platform and release-profile checks were outside the local matrix.
