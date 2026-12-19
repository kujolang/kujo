# Kujo Agent Project hardening, December 13, 2026

## Repository and baseline

Kujo is a Rust language runtime with an Agent Project CLI that validates local
project files and delegates to installed ecosystem packages. This pass started
at `d2813c994cada12345f57bbba521e7e3891b9b21` on `main`. The isolated checkout
preserved the in-progress native-search worktree. The verified implementation
ends at `e28f480f34ee2a2dc05c96461f8e1b74711d348e`.

The preceding exact-revision verification passed 1,496 selected Rust tests and
150 runnable fixtures in each of VM and dual mode. For this pass the inspected
baseline used unrestricted whole-file reads, `Command::output()`, literal
string scans of dependency tables, and multiple reads of provider settings.
A probe using the baseline dependency reader returned an empty map for both
a valid quoted dependency under a commented table header and malformed TOML.
New CLI regressions check those cases separately. The previous Cargo target was
unavailable, so verification used a new RAM-backed scratch build.

## Findings and fixes

| ID | Priority | Finding and correction | Status |
| --- | --- | --- | --- |
| AP-01 | P1 | Agent Project inspection and runtime configuration reads could consume an entire file without a bound. Reuse the regular-file reader and the existing 8 MiB budget for project metadata, prompt files and optional Eval summaries. Verify an exact-limit manifest and reject oversized manifests, provider configurations and prompt files. | Fixed |
| AP-02 | P1 | Agent subprocess pipes were buffered without a ceiling. Share the workflow process capture implementation, preserve null stdin and command settings, and fail explicitly when either stream exceeds 8 MiB. An oversized Eval stream produces an error receipt without publishing partial JSON. | Fixed |
| AP-03 | P0 | Inspection and Doctor inferred dependency metadata by looking for source snippets. This omitted valid quoted and nested TOML entries and made malformed files resemble empty dependency sets. Parse with the existing TOML dependency and report malformed metadata through the normal CLI and Doctor contracts. Interpret installation names as relative paths. | Fixed |
| AP-04 | P0 | Inspection, Doctor and live execution separately reopened provider configuration after validation. Reuse the parsed value and the original validated source during the same command. | Fixed |
| AP-05 | P2 | Context truncation counted every character before reading a bounded prefix. Find the cutoff in one pass and slice on a UTF-8 boundary. | Fixed |

Child launch error categories, versioned JSON envelopes, optional missing
metadata, provider configuration fields and file formats are preserved. A
present malformed `kennel.toml` produces an explicit inspection error and a
failed Doctor check. Existing filenames and result shapes remain compatible.
Agent commands still delegate to the installed packages and retain the
existing provider capabilities, auth settings and Workcell requirements.

## Performance and resource evidence

An isolated optimized Rust probe compared the committed and updated truncation
functions. The input repeated a Unicode text segment 8,192 times and retained
6,000 characters. It checked equivalent output on empty, exact and truncated
prefixes, then measured 20 alternating pairs after four warm-up pairs.
Median wall time per call fell from 0.0711 ms (0.0599–0.0983) to 0.0115 ms
(0.0086–0.0137). This is a prefix-processing measurement. End-to-end agent
latency, hosted model token costs and peak process RSS were outside the probe.

## Verification

The macOS Rust suites ran with network and database support enabled. The Agent
Project suite used local sibling ecosystem checkouts, including a loopback
provider fixture. Two library tests marked ignored by the suite stayed ignored.

| Command | Result |
| --- | --- |
| `cargo test --locked --offline --no-default-features --features runtime-network,runtime-db --lib --test agent_project_contracts -j 3` | 1,273 library tests and all 14 Agent Project contracts passed. |
| `cargo test --locked --offline --no-default-features --features runtime-network,runtime-db --test readme_contracts --test cli_contracts --test cli_json_contracts --test diagnostics_golden --test docs_examples -j 2` | All 72 contract, diagnostic and example tests passed. |
| `cargo fmt --all --check` and `git diff --check` | Passed. |
| `cargo audit --no-fetch --deny warnings` | Passed against the local advisory database. |
| `bash .github/scripts/check-release-state.sh` and `bash scripts/release_candidate_gate.sh --roadmap-only` | Passed. |

The first runtime fixture runs passed 147 of 150 fixtures per mode. The three
failures required image and archive APIs omitted from the Rust test build.
A binary built with `cargo build --locked --offline --no-default-features
--features runtime-network,runtime-db,runtime-image,runtime-archive --bin kujo -j 2`
passed `kujo test --runtime vm` and `kujo test --runtime dual`, with 150 of 150
runnable fixtures in each mode and 11 inventory skips. Neither run needed
interpreter fallback. PDF and JIT support were outside this verification matrix.

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Verified the exact current main revision, previous verification baseline and untouched user worktree. Read the Agent Project loader, inspection and subprocess paths with their documentation and fixtures. |
| 2–4 | Reused bounded reading and workflow capture, reused provider data after validation, and limited the context prefix scan. The 8 MiB threshold reuses the runtime's existing file I/O ceiling. |
| 5–6 | Followed generated Agent Project integration instructions, provider settings and bounded context into their existing consumer. Kept invocation arguments and structured receipts intact. Tested explicit failure for oversized child output. No prompt template, schema registration or retry policy was changed. |
| 7–10 | Checked file eligibility and decoding, dependency grammar and named paths, process capture and cancellation, provider snapshot consistency, and CLI error categories. Existing credentials and provider access rules are preserved. |
| 11–13 | Kept the lockfile and dependency graph. Embedded behavioral tests in existing CLI and unit suites. Timings are evidence without a CI threshold. |
| 14–16 | Updated the Agent Project guide and changelog. Removed the manual TOML scan and duplicate provider parsing after checking consumers. Companion packages require no changes. |
| 17–18 | Implemented and verified the findings within the macOS test matrix listed above. |

Cross-platform/runtime release timings and live hosted providers were outside
this pass. Provider behavior was verified against the local contract fixtures.
