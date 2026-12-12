# Kujo hardening follow-up, December 12, 2026

## Repository and baseline

Kujo is a Rust scripting runtime with interpreter, VM and JIT paths, editor
tooling, and native and local agent workflows. This pass continued the
isolated `codex/runtime-hardening-20261212` branch at clean commit
`b206713ae018fb1f3e431cca0ee7ef3d55dbd92f`. Native search development was
active in the original checkout. Implementation ends at
`ed32459efa66595bea26cd0b29b42804c14d1bab` before this report. The earlier
runtime hardening report covers
the baseline before formatter lexical spans and Workcell isolation.

Baseline `cargo fmt --all --check` and the default-feature library, CLI,
CLI JSON, diagnostics, and docs-example matrix passed. There were 1,514
passing tests and nine configured skips. Direct probes reproduced the
failures below. One baseline trial lost two of 32 writes to a fresh KV
store. A second trial retained all keys, consistent with a timing-dependent
read-modify-write race.

## Findings and implementation

| ID | Priority | Area | Baseline and correction |
| --- | --- | --- | --- |
| D12F-01 | P0 | KV data integrity | Writers read, modified and truncated the same JSON path independently. Hold an exclusive sibling lock through read and publication. Publish fully encoded snapshots with atomic replacement, and keep stored keys ordered. |
| D12F-02 | P1 | KV resource bounds | Reads and writes could consume all store bytes in memory. Check the opened regular file against 8 MiB, then cap the read. Stream serialization under the same ceiling and leave the prior store intact on failure. |
| D12F-03 | P1 | Digest working set | `md5_file` buffered the entire input. Use the standard library's bounded streaming copy into the digest while preserving its output and return types. |
| D12F-04 | P0 | Source integrity | Formatter and lint rewrites truncated the original path before publication. Stage beside the resolved target, check that the source still matches, preserve permissions, and replace atomically. The plain formatter preview also emits exactly the bytes write mode would save. |
| D12F-05 | P1 | Formatter limits | A large `--indent` value panicked with a capacity overflow at baseline. Bound CLI source input to 1 MiB and generated formatter output to 8 MiB, using checked indentation accounting and a normal failure status. |
| D12F-06 | P0 | Lint and editor positions | The lexer counted bare CR as a newline while fix assembly and LSP ranges split only on LF. In a mixed-ending file, lint detected an unused declaration on line 2 but emitted no fix. Share lexer line boundaries among lint, editor line lookup, code actions and range extraction. |
| D12F-07 | P0 | Diagnostic accuracy | A valid boolean initializer `1 == 1` executed successfully and failed lint with exit 4. Suppress the literal check if an expression continuation follows, including a continuation on the next line. |
| D12F-08 | P0 | Bench automation | A parse failure produced three failed mode reports and still exited 0. Return exit 4 for an empty run or failure in the required interpreter/VM modes. Reject zero measured iterations and cap benchmark source-file reads. Optional JIT output remains diagnostic. |
| D12F-09 | P1 | Doctor metadata | Optional npm script discovery read all of `package.json` before parsing. Use the shared regular-file reader with the 8 MiB metadata budget. Unavailable metadata continues to yield no script suggestions. |

The regression fixtures exercise concurrent KV writers and readers, a refused
KV update leaving the previous snapshot intact, symlink edits and existing
open readers, oversized indentation, mixed CR and LF positions including a
surrogate pair, expression continuations, and benchmark exit status.

## Compatibility and security

- KV storage remains a JSON object of string pairs. Existing permissions
  survive replacement, and new Unix files use owner-only permissions. Writers
  coordinate through the reserved sibling `.kujo-kv.lock`. Existing symlinks to
  regular stores are supported. An oversized store or dangling symlink
  surfaces an error. Other hard links continue to refer to the previous inode.
- Source edits require a regular file and a writable containing directory for
  staging. Symlinks remain intact. The stale-input check covers changes
  observed before publication, with atomic visibility for readers. It is not
  a compare-and-swap primitive against arbitrary external editors.
- JSON schemas, environment variable names, dependency versions and exported
  Rust signatures are unchanged. The benchmark and formatter failure-status
  changes apply at their CLI boundaries. No adjacent repository changes.
- KV is intended for lightweight state. Each write still serializes the
  complete store, and same-directory writes are serialized. No throughput
  improvement is claimed for that operation.

## Audit scope

| Phases | Evidence |
| --- | --- |
| 0–1 | Reviewed the active branch, prior pass, locked build configuration, language and CLI contracts, runtime dispatch, and baseline tests. |
| 2–4 | Examined native file and JSON buffering, digest I/O, formatter allocation, CLI source input and bench source ingestion. |
| 5–6 | Reviewed the Agent Project context cap and tool receipt path from the previous pass, npm script discovery, lint issue shape and formatter output. Provider token counts, schema registration size and retry behavior received no changes in this pass. |
| 7–10 | Traced KV load and publish operations, source editing and symlink targets, lexer/editor line coordinates, and the CLI exit paths for bench, lint and formatting. |
| 11–13 | Reused existing cap-std, fs2, serde and tempfile dependencies. Ran the locked advisory check and added behavioral cases to existing test targets. |
| 14–16 | Updated CLI, performance and builtin contracts. Retained optional JIT modes, historic audit artifacts, and current output schemas. |
| 17–18 | Implemented the nine findings and ran the verification below. |

## Performance

On Intel macOS with Rust 1.96.0, the development CLI ran
`kujo run hash.kujo -- md5-input` on a 128 MiB sparse zero-filled file.
The program printed `md5_file(args()[0])`. Measurements used
`/usr/bin/time -l`, one warm-up pair, and three alternating measured pairs.
The baseline and candidate emitted the same digest
(`fde9e0818281836e4fc0edfede2b8762`). Workstation load varied.

| Build | Peak RSS median MiB (range) | Wall median seconds (range) |
| --- | ---: | ---: |
| Baseline | 139.2 (139.2–139.7) | 9.57 (6.89–10.05) |
| Streaming | 11.5 (11.5–11.6) | 6.24 (5.49–8.79) |

The measured median peak RSS fell about 92%. Wall-time ranges overlap.
The initial candidate supplied the measurement. The subsequent lock
initialization and LSP test corrections did not touch the digest path.
Release-profile performance, model tokens, and KV throughput were unmeasured.

## Verification

The final default-feature Cargo selection used the sibling ecosystem fixture
root through `KUJO_AGENT_FIXTURE_ECOSYSTEM_ROOT`.

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast -j 2 \
  --lib --test cli_contracts --test cli_json_contracts --test docs_examples \
  --test diagnostics_golden --test lsp_reliability_track --test agent_project_contracts
```

The final selection passed 1,539 Rust tests with 9 configured skips.
Baseline used the same profile and the library, CLI, CLI JSON,
docs-example, and diagnostics targets. The first candidate passed all selected
integration targets and caught two library failures. Concurrent lock-file
creation exposed an open race in the first implementation. The other failure
was an old UTF-16 test oracle that counted the CR byte as a column. Both were
corrected. The corrected KV unit tests also passed five repeated runs using the
same source modules and cached dependencies.

`cargo audit --no-fetch --deny warnings`, `cargo fmt --all --check`,
`git diff --check`, `bash .github/scripts/check-release-state.sh`, and
`bash scripts/release_candidate_gate.sh --roadmap-only` passed.
The full integration and non-macOS platform matrices were outside this local
receipt. Stale generated build caches were reclaimed to make space for
verification.

The final CLI passed all 150 runnable fixtures in both `kujo test --runtime vm`
and `kujo test --runtime dual`, with eleven configured skips per suite.
Three fresh-store probes each retained all 32 simultaneous KV process
writes. Direct invocation verified the 1 MiB source boundary for
`format --write`, `lint --fix`, and `bench` and checked that rejected edits
left the original source bytes intact.
