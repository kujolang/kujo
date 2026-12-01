# Kujo editor, DocGen, and AI request hardening, 2026-11-30

## Repository and baseline

Kujo is a Rust-based programming language with a bytecode VM, a tree-walking interpreter, optional JIT and host-effect APIs, editor tooling, and a documentation generator. This pass started on clean `main` at `0d4d2a91bf9b10e94cbac4d874f1929e5cb7aea5`. The verified implementation ends at `76a079c4f8fa81e9b10afd2b33c372715a7de998`. Its main integration boundaries are LSP/JSON-RPC clients, DocGen language adapters and build caches, and OpenAI-compatible AI providers and local replay cassettes.

Pre-edit `cargo fmt --check` passed. The cold all-feature `cargo test --locked --offline` was stopped in dependency compilation after checking available storage and the previous pass's failed link. The published 1.10.0 runtime passed 150 runnable fixtures each in VM and dual mode. The released source matches the baseline's editor resolver, rename implementation, and DocGen discovery files. The performance comparison uses a separately compiled checkout of the exact starting editor sources.

## Findings and fixes

| ID | Priority | Finding and evidence | Correction and coverage | Status |
| --- | --- | --- | --- | --- |
| ED-01 | P0 | References assigned loop and catch bindings to the outer scope. An outer use after either body could resolve to the wrong local. | Assign the binding to the body. Reuse the real iterable parser to locate the loop body's opening brace. Rename tests cover outer binding use in the iterable and after the loop and handler. | Fixed |
| ED-02 | P0 | Local rename selected matching member names, including field accesses and declaration and initialization labels. | Exclude member access and struct labels and leave dictionary key expressions eligible. Tests include fields, optional chaining, method calls, enum variants, and a variable used as a dictionary key. | Fixed |
| ED-03 | P0 | A replacement spelling could shadow a different declaration or capture an existing use. | Verify resolved bindings in both directions before producing edits. Tests cover same-scope conflicts, both directions of shadowing, and independent sibling scopes. | Fixed |
| ED-04 | P0 | A binding used inside interpolation could be partially renamed. The published CLI renamed `let value` but left `${value}` in the output. | Reject the edit when interpolation would be affected. Ordinary string text, members, and an interpolation tied to a shadowing parameter remain eligible for independent edits. | Fixed |
| ED-05 | P1 | Separate definition and reference collectors omitted generator names and anonymous parameters and repeated whole-document work. | Share declaration collection and indexed resolution. Definition lookup returns the location directly. Tests cover generator names, anonymous parameters, generic annotations, and lookup order. | Fixed |
| ED-06 | P1 | Both editor scope arrays copied the full ancestor path per token, and same-name reference lookup scanned declarations repeatedly. | Represent each scope by its parent and opening token. Index the selected spelling by containing scope and precompute inherited lookup results. | Fixed |
| ED-07 | P1 | CLI rename searched line buckets repeatedly and copied the source into per-line UTF-32 buffers. The server built a full rewritten document and discarded it. | Copy the original UTF-8 spans in one pass for the CLI. The server produces LSP edits alone. Regression tests cover multiple edits on a line, Unicode, CRLF, and a final line without a newline. | Fixed |
| ED-08 | P1 | Requests resolving unopened documents used unbounded disk reads on both source and analysis entry points. | Apply the 8 MiB LSP message ceiling to disk-backed source and enforce the ceiling while reading. The boundary test covers exact size and one excess byte. | Fixed |
| DG-01 | P1 | Discovery retained all regular-file paths, then trimmed to the configured maximum. The pre-read size check also allowed a growing file to exceed the read budget. | Keep only the globally earliest paths in a capped heap while still counting skipped paths. Read at most one extra byte to detect growth. Tests cover selection order, omitted-file count, and bounded reader behavior. | Fixed |
| DG-02 | P0 | Cache writes truncated the published file before writing replacement JSON. A concurrent reader could observe an empty or partial entry, and a failure could leave it that way. | Serialize a borrowed symbol slice into an adjacent staged file and publish it after flushing. The cache snapshot test holds a pre-replacement reader open and sees complete JSON on both sides. | Fixed |
| DG-03 | P1 | DocGen duplicated the entire source corpus for gap analysis, and two extraction branches repeated the same work. | Move the retained source strings into the gap-analysis map, release them when analysis finishes, and share cache-miss and uncached extraction logic. | Fixed |
| AI-01 | P1 | Each tool-loop step cloned all history entries and rebuilt request options. Valid UTF-8 responses copied the entire HTTP body into a new buffer. | Share history while serializing, append after the request returns, validate extra-body options once and reuse the buffer for valid UTF-8. The two-step replay test independently computes both hashes with tool schemas, tool-call identifiers, and extra-body options. | Fixed |

## Performance and resources

The paired source probes compiled the baseline and candidate with `rustc 1.96.0`, edition 2021 and `-C opt-level=2` on x86-64 macOS. Both binaries used the same compiler and locked lexer dependencies. Each run checked all output positions or complete rewritten source. The timed operation excludes process startup and source construction. Peak RSS is whole-process `/usr/bin/time -l`. These are stress probes for the affected paths.

| Workload | Start median (range) | Candidate median (range) | Start → candidate median peak RSS |
| --- | ---: | ---: | ---: |
| References across 2,000 nested brace scopes, three returned locations | 1,100.198 ms (863.330–1,235.776) | 5.163 ms (2.888–6.328) | 128.27 → 1.88 MiB |
| Rename with 30,001 edits across 30,001 lines, 390,015 output bytes | 9,397.201 ms (9,132.942–11,231.983) | 500.827 ms (457.601–550.691) | 24.21 → 21.14 MiB |

Three alternating pairs compared the starting commit with the editor changes
at `2008b536`. The nested source is a lexer/editor stress input above the
runtime's block-depth limit. The rename probe starts with `let value := 1`
and repeats `print(value)` 30,000 times, replacing `value` with `total`.
Both variants produced matching locations and equivalent rewritten source.
The later enum variant adjustment does not affect either workload.

The DocGen heap retains at most the configured file-count ceiling across directory traversal. One directory's sortable entry list remains live along each traversal level. The source read collects at most the configured size plus one byte. These are bounds checked through the implementation and regression tests. The pass leaves wall time, peak heap, binary size, and DocGen output volume unmeasured. Tool-loop provider payloads still carry the full accumulated history and tool schemas. Runtime allocation work was reduced without a measured change in provider tokens or packet size.

## Compatibility and trust boundaries

- Public Rust interfaces, CLI flags, response field sets, cache format, dependency set, and cassette checksum format are preserved. Resolution and rename responses change for the corrected cases through the existing success and error shapes.
- Rename edits are single-document local binding edits. An affected interpolation produces an error because that expression has no edit span in the current editor model. Source outside CLI edits stays byte-identical.
- LSP requests that need an unopened file above 8 MiB receive an invalid-parameters error. Existing open-document transport limits still apply.
- DocGen keeps lexical selection order before language filtering and retains exact omitted-file counts. Cache publication changes on-disk replacement semantics so readers with an open handle keep the previous snapshot. Cache access assumes write permission to its directory.
- Inspected local LSP request framing and disk loading, DocGen canonical path and read limits, cache publication, AI egress and replay calls, and the locked advisory gate. The implementation adds no capabilities. Power-loss durability and the Windows filesystem behavior were outside local verification.
- No downstream repository change is required.

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Inspected Git/release state, Rust dependencies and platform profiles, previous hardening reports, advisory and build workflows, runtime fixtures and editor conformance fixtures. Ran available baselines and paired editor probes. |
| 2–4 | Followed editor declaration and span copying, file discovery and source ownership, cache serialization, and tool-loop buffer ownership through their normal entry points. |
| 5–6 | Checked linked agent instructions and machine-readable output, LSP responses, DocGen gap generation, tool schemas, replay and record-fallthrough behavior, and retained history. Kept the documented response fields and useful evidence. |
| 7–9 | Checked rename capture and scope, document size errors, DocGen filtering before read, cache replacement visibility, and replay input and output validation. |
| 10–11 | Checked editor and CLI contract docs, DocGen schemas, locked dependencies, and release validation. Reused the parser, filesystem staging library, and runtime value representations. |
| 12–13 | Added ordinary unit and contract regressions. Kept measured timings out of CI assertions. |
| 14–16 | Updated the protocol, DocGen, AI runtime and changelog docs. Removed overlapping editor declaration walks and redundant source materialization. Preserved historical audit and release evidence. |
| 17–18 | Implemented and verified the selected fixes in separate editor, DocGen, and AI commits. |

## Verification

- `cargo fmt --check`, `git diff --check`, `cargo metadata --locked --offline --format-version 1 --no-deps`, `cargo audit --no-fetch --deny warnings`, `bash .github/scripts/check-contract-version-sync.sh`, `bash .github/scripts/check-release-state.sh`, and `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
- `OPENSSL_NO_VENDOR=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=3 cargo test --locked --offline --no-default-features --features runtime-network --lib` passed 1,198 tests with two ignored.
- `OPENSSL_NO_VENDOR=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 cargo test --locked --offline --no-default-features --features runtime-network --test lsp_conformance_harness --test docgen_universal --test ai_tool_history_contracts` passed all 60 tests. The strict replay test ran a two-step transcript with tool schemas and an extra-body option.
- The `cli_json_contracts` harness was compiled using `rustc --edition=2021 --test -Ccodegen-units=1` against the locked network-only library, with `CARGO_BIN_EXE_kujo` pointing to the matching binary. All 19 tests passed.
- `/Users/robertdevore/.local/bin/kujo test --runtime vm` and `/Users/robertdevore/.local/bin/kujo test --runtime dual` passed all 150 runnable fixtures using the published runtime. The same commands using `target/debug/kujo` passed 138 fixtures each. Nine database fixtures, two image fixtures, and the standard library fixture that reaches archive APIs require features disabled in the candidate.
- `npm test --prefix npm` passed all 17 tests.

P1 verification gap remains for the full default-feature Cargo suite on this host. The editor deliberately rejects renames that would affect interpolations until the resolver has source spans for embedded expressions.
