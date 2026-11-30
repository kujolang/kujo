# Kujo runtime and tooling hardening, 2026-11-30

## Repository and baseline

Kujo is a Rust-based programming language and runtime with a default bytecode VM, a tree-walking interpreter, optional JIT and host-effect libraries, and CLI, LSP, and local package tooling. This pass started on clean `main` at `9cd7128e5f46aef7361c993e93be6ac18df01eb1`. The verified implementation ends at `3419c2a745d0b8e00fe70a8a7274ee3f9b8ee159`.

The pre-edit `cargo fmt --check` passed. The full default-feature `cargo test` was stopped during dependency compilation because the workspace volume could not hold the full test matrix. With the locked network-only profile, the baseline library suite passed 1,178 tests, failed three tests that assumed the optional JIT was enabled, and ignored two. The installed 1.10.0 runtime passed all 150 runnable Kujo fixtures in each of the VM and dual modes when run sequentially. The initial concurrent run exposed colliding filesystem paths in the two fixtures listed below.

## Findings and fixes

| ID | Priority | Area | Evidence and correction | Status |
| --- | --- | --- | --- | --- |
| KJ-01 | P0 | Package integrity | `package-install` truncated a custom destination directly and could overwrite the manifest. Stage and sync an adjacent temporary file, reject paths that resolve to the manifest or its file identity, and preserve access mode for existing lockfiles. Tests cover aliases, old-reader consistency, symlink targets, and frozen verification. | Fixed in `395a9687` and `3419c2a7` |
| KJ-02 | P0 | JSON validation | Dense integer-only dictionaries could fail the object type check and bypass property rules. Use existing dictionary lookup for all representations, with explicit null slots counted as present. Traverse object keys lexically and check comparison width before allocating and normalizing children. Tests cover validation parity and diagnostic order. | Fixed in `deba3ab6` |
| KJ-03 | P0 | JSONL determinism | Local chunk sorting preserved ties by input order, while the merge compared the serialized record text on ties. Tie-breaking now follows run order. Tests compare byte-for-byte results from one-run, multi-run, and multilevel inputs. | Fixed in `deba3ab6` |
| KJ-04 | P1 | JSONL resources | The initial sort phase held a file and a path entry for every chunk until input ended. Compact 32 consecutive runs at a time and merge remaining levels in input order. Each level retains at most 31 runs between insertions. Merge fan-in stays between 2 and 32. Tests cover multilevel merge and empty output, including cleanup when publication fails. | Fixed in `deba3ab6` |
| KJ-05 | P0 | Collection lifecycle | Concurrent release of a shared spine could send the final reference through `Arc::try_unwrap`'s error destructor and recursively reenter node destruction. Use consuming `Arc::into_inner` so the final owner continues the iterative release. A small-stack test releases two stacks sharing a long suffix. | Fixed in `deba3ab6` |
| KJ-06 | P0 | Lexer consistency | The decoded-text limit was checked only after ordinary characters. Apply the same check after escapes and retain diagnostic recovery. Tests cover the exact limit and one excess scalar before either the closing quote or interpolation. | Fixed in `fafd4432` |
| KJ-07 | P1 | LSP semantic tokens | The editor rescanned strings to the next visible quote, which could be inside interpolation. Use the lexer's end offset, count CRLF as one newline, and emit UTF-16 ranges by line. Tests cover interior quotes, blank lines, emoji, and coordinates for the next token. | Fixed in `fafd4432` |
| KJ-08 | P1 | Benchmark integrity | Failed parses timed an empty program. The interpreter runner ignored runtime errors, the directory runner silently omitted unreadable sources, and builds with disabled JIT could report ordinary VM samples as JIT. Preserve diagnostics, report unreadable files, order directory results, and mark disabled JIT unavailable. JIT-specific assertions stay in the JIT feature profile. | Fixed in `04dde070` |

| KJ-09 | P1 | Fixture isolation | Concurrent VM and dual suites shared paths in the OS/path and private spool fixtures, leading to missing files and failed assertions. Each fixture now uses an invocation-specific directory with its original golden output. The simultaneous suites both passed after the change. | Fixed in `bf31ce64` |

## Resource measurement

A local probe sorted 2,048 descending, unique-key JSONL records with a 1-byte chunk budget. The same parent process counted live staging files every 2 ms. The published 1.10.0 binary contains the same sort code as the baseline commit. The candidate was built with the locked network-only profile.

| Runtime | Largest observed staging file count | Output bytes |
| --- | ---: | ---: |
| Published 1.10.0 | 2,046 | 32,768 |
| Candidate | 63 | 32,768 |

Both files matched ascending reference output with SHA-256 `57f131041815a2101427142b994aa5e6a79b4dc824691ee9fa16fe218c3d1e91`. The counts are sampled lower bounds. The comparison measures filesystem staging pressure. Different build profiles preclude a wall-clock speed claim.

## Compatibility and security boundaries

Public Rust signatures, CLI options, JSON field sets, package schemas, runtime capabilities, and dependency requirements retain their existing contracts. Object diagnostics now have a specified order and validate all runtime dictionary representations. Invalid benchmark samples are excluded from timing as failures and source file results are ordered. Valid semantic token tuples retain their wire format and multiline interpolation produces per-line tuples.

Package installation requires write access to the destination directory for replacement. It stages replacements privately, preserves the existing lockfile's mode and follows symlinks to existing regular files. Custom destinations that alias the manifest, use the reserved package-edit lock name, or are dangling symlinks return an I/O error. Replacement gives the destination a new file identity. Existing readers or other hard links to a separately named old lockfile retain the old snapshot. Atomic visibility is covered by tests. Power-loss durability after rename was outside verification.

The runtime changes use the existing capability checks. No changes to the network, database, process, or archive trust boundaries were required. The locked dependency advisory scan was run without refreshing its local database. No changes are required in downstream repositories.

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Checked repository and release identity, Rust feature matrix and dependencies, previous hardening records, CI and advisory jobs, and runtime fixtures. Established the network-only library baseline and published-runtime smokes. |
| 2–4 | Followed schema normalization and traversal, sorted chunk/merge ownership, persistent node destruction, and lexer/editor string scanning through actual entry points. Measured temporary run count. Schema allocation, elapsed time, and peak heap were unmeasured. |
| 5–6 | Reviewed token fitting and AI request hashing, per-call tool schema use, bounded tool-loop steps, cassette replay, and existing capped workflow previews. Agent skills and provenance already use linked, progressive context. No change to AI wire traffic, model context, or handoff formats arose from the selected fixes. |
| 7–9 | Inspected package replacement, external-sort failure cleanup, schema structural budgets, persistent ownership, and benchmark errors. Kept capability checks and constrained failure tests to local fixtures. |
| 10–11 | Checked the CLI, LSP, JSON Schema, JSONL and filesystem contracts, release workflows, and locked dependency advisories. Reused existing filesystem, tempfile, and runtime collection APIs. |
| 12–13 | Added regression tests to existing unit and package contract suites. Kept timing and sampled file counts out of CI assertions. |
| 14–16 | Updated the language, protocol, standard-library and changelog documentation. Removed duplicate string boundary parsing and incomplete benchmark parse/dispatch paths. Prior performance snapshots retain release provenance. |
| 17–18 | Implemented the supported corrections in six commits and reran targeted gates. |

## Verification

- `cargo fmt --check`, `git diff --check`, `cargo metadata --locked --offline --format-version 1 --no-deps`, `cargo audit --no-fetch --deny warnings`, both release-state and contract-version scripts in `.github/scripts`, and `bash scripts/release_candidate_gate.sh --roadmap-only` passed. The advisory check scanned all 625 locked dependencies.
- `cargo test --locked --offline --no-default-features --features runtime-network --lib` passed 1,186 tests with two ignored. It used system OpenSSL, incremental compilation off, and debug information disabled.
- Combined Cargo integration linking hit the local disk limit. Building the locked network-only CLI with direct `rustc`, one codegen unit, and no post-link stripping recovered the build. The `package_module_workflow_integration`, `cli_contracts`, and `cli_json_contracts` harnesses were linked separately using `rustc --edition=2021 --test` and the locked libraries. Those suites and the Cargo-built `ai_tool_history_contracts` and `lsp_conformance_harness` passed 71 checks.
- `kujo test --runtime vm` and `kujo test --runtime dual` both passed 150 fixtures concurrently using the published binary and the isolated fixtures. Each candidate run passed 138 fixtures. The remaining 12 exercised database, archive, and image APIs disabled in the candidate profile. Both changed filesystem fixtures passed in both candidate runs.
- `npm test --prefix npm` passed 17 tests.

The remaining verification boundary is a full default-feature test run, including JIT-enabled execution and Windows lockfile behavior. See the release CI matrix for those profiles. No further repository implementation changes were established by this pass.
