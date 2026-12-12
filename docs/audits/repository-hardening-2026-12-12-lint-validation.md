# Kujo lint validation hardening, December 12, 2026

## Baseline and scope

Kujo is a Rust language with a VM, interpreter, editor stack and local AI
workflows. This pass started at `90ff01d7b8a3d992513dbec71b937b1f5cc0863f` on `main`. Verified implementation
ends at `45da5386e4a3c389f58038c3e91f4367cdd0b0f7`. Work used a separate sparse checkout to preserve
the in-progress native-search checkout and fit the available build volume.
The scope covered the lexer, parser, lint and module interface. Existing
Serde JSON and Cargo feature configuration are part of the verified CLI path.

## Findings and changes

| ID | Priority | Evidence and correction | Status |
| --- | --- | --- | --- |
| LV-01 | P1 | Lint export validation still retained every top-level statement and constructed temporary strings for parser lookahead. Validate all statements through the existing parser while keeping only top-level exports, and compare borrowed tokens for enum-tag and throw lookahead. | Fixed |
| LV-02 | P1 | A single autofix indexed every source line and ASCII tokenization allocated a redundant byte-offset table. Stream fix lines in source order and use direct byte offsets on ASCII input. Check the equivalent offsets across ASCII and UTF-8 paths. | Fixed |
| LV-03 | P0 | The fallible-call warning mistook comments and string contents for calls, string braces for control flow, and question marks in text for error handling. Use source tokens for calls, braces, and handling signals. Retain the adjacent-line try heuristic. | Fixed |
| LV-04 | P0 | Destructuring could accept an assignment before a closing delimiter, drop a rest marker with no name, or replace an earlier rest name. Require the delimiter and a single named rest binding per pattern. Retain ordinary and trailing-comma patterns. | Fixed |

The runtime export collector still decides which names are public. Syntax
diagnostics anywhere in an exporting module continue to suppress prefix fixes.
Interpolated names, replacement collisions, identifier length and original line
endings keep their safeguards. The new parser mode retains syntax diagnostics
from both exported and private statements. The public parse API still retains
all statements and spans.

## Performance and verification

The locked default-feature baseline passed 1,460 tests with nine ignored.
The baseline CLI accepted an unclosed destructuring pattern and warned about a
fallible-call spelling inside a comment. The candidate adds regression
coverage for both cases, Unicode byte offsets, and malformed rest bindings.

The baseline ran the following command without `--test diagnostics_golden`.
Both builds reused the local Cargo target and pointed the four Cargo patches
to the matching vendor directories in the original checkout.

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --test parser_diagnostics_contract --test cli_json_contracts \
  --test diagnostics_golden -j 2
```

- The candidate passed 1,465 tests with nine ignored.
- The candidate CLI passed all 150 runnable fixtures in each of
  `test --runtime vm` and `test --runtime dual`. Eleven configured fixtures
  were skipped in each mode.
- `cargo fmt --all --check` and `git diff --check` passed.

- `cargo audit --no-fetch --deny warnings` passed.
- `bash .github/scripts/check-release-state.sh` and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.

Seven alternating measured pairs after one warm-up pair timed
`kujo lint <file> --json` on matching dev builds. The fixture has 1,600
numbered bindings and a print for each. The module adds an exported identity
function. The fix fixture adds an unused binding. The Unicode variant adds a
non-ASCII character in each numbered identifier. Output was byte-identical.
The host was Intel macOS 26.6.2 with Rust 1.96.0 and concurrent local builds.

| Workload | Bytes | Baseline median ms (range) | Candidate median ms (range) |
| --- | ---: | ---: | ---: |
| ASCII script without issues | 62,270 | 63.3 (58.7–72.6) | 50.7 (48.6–66.9) |
| ASCII module without issues | 62,315 | 74.9 (68.3–148.7) | 57.4 (52.9–63.7) |
| ASCII module with one fix | 62,337 | 90.1 (77.6–104.9) | 67.4 (61.8–82.4) |
| UTF-8 module with one fix | 68,737 | 86.2 (78.3–125.2) | 75.8 (66.3–88.4) |

The ASCII module that offers a fix took 25.2% less wall time. A separate
in-process probe timed the parser and export collector on the same fixture
with tokenization outside the timed section. The median went from 15.7 ms to
12.7 ms across 108 samples per implementation. The exported-name result
matched. Probe timing ranges overlapped, including outliers during concurrent
builds. The changes reduce work in validation while retaining the full syntax
check.

## Audit coverage and compatibility

| Phases | Evidence |
| --- | --- |
| 0–1 | Inspected the clean main baseline, previous lint audit, active checkout status, current contracts, CI tests, and the locked build profile. Used local build and benchmark baselines. |
| 2–4 | Read token offset and allocation paths, parser statement retention and lookahead, lint line mapping, and destructuring recovery. Preserved a single parser grammar and streamed temporary data that lint does not retain. |
| 5–6 | Reviewed lexer/parser input to diagnostics, machine JSON receipts, tool-schema delegation and strict cassette replay from the previous audits. This pass preserves the lint issue schema. Token, tool-schema and replay measurements were outside scope. |
| 7–10 | Verified source integrity during recovery, byte offsets, stable diagnostic output, and pattern limits. The fixes produce parser diagnostics for malformed destructuring previously accepted. |
| 11–13 | Kept dependencies and the lockfile. Added regression cases to existing lexer, lint and parser suites. Timing comparisons are evidence rather than timing gates. |
| 14–16 | Updated language syntax and lint contracts. No public API, configuration, file format or environment variable changes were required. |
| 17–18 | Implemented changes and ran the affected verification matrix. |

The task concerns local source integrity and parser correctness. Full
cross-platform integration and release-profile measurements were outside the
local matrix. No changes in companion repositories were needed.
