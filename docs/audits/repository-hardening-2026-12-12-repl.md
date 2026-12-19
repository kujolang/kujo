# Kujo REPL hardening, December 12, 2026

## Repository and baseline

Kujo is a Rust language runtime. The REPL uses Rustyline and the
tree-walking interpreter. This pass started on `main` at
`da4668211f8da6372d2b8a09232e3ef6368d1fbe` and implementation ends at
`6add833d8711e0289ece1604b86ea2ff8171fff7`. The isolated main checkout preserved the native-search
worktree. Main advanced during verification to
`86cef003a6ba96c78c1d49e18e0fead749d1511f`. Both commits since the verified
runtime revision `4f66603864b84f833125cd73a8ac44ed8345a768` touched only
the CI artifact script.
That revision passed 1,457 targeted Rust tests, three supplementary docs
checks, and 150 fixtures in each runtime mode.

Fresh baseline transcripts reproduced unread submissions following a
line comment with an unmatched brace, a division error repeated during
the following valid submission, and a placeholder response from `:vars`.
Source review and regressions exercise the other editor boundaries.

## Findings and fixes

| ID | Priority | Finding and correction | Status |
| --- | --- | --- | --- |
| RP-01 | P0 | The delimiter scanner counted braces in slash comments, treated nested interpolation quotes as string delimiters, and waited for invalid closers and bare continuation backslashes. Reuse lexer tokens and its unfinished block-comment/interpolation state, and use a delimiter stack with immediate diagnostics for mismatches. | Fixed |
| RP-02 | P0 | Completion advanced one byte after a Unicode separator and could slice into a UTF-8 character. Advance by the separator's UTF-8 width. | Fixed |
| RP-03 | P0 | Interpreter errors from a REPL expression could survive into the next submission, and the submission continued running after a failure. Take the pending error at the evaluation boundary, and stop the failing submission while keeping the session and its prior bindings. | Fixed |
| RP-04 | P0 | EOF silently dropped an incomplete submission, and editor read errors did not reach the CLI status. Preserve the editor's incomplete state through EOF, report the error, and return the existing REPL runtime exit category. | Fixed |
| RP-05 | P1 | The REPL accepted source that exceeded Kujo's source-file budget. Enforce the shared 1 MiB submission limit before lexing or retaining it in history. | Fixed |
| RP-06 | P0 | `:vars` printed a placeholder. Render user bindings in alphabetical order, omit startup names and redact secrets, with coverage for `:reset`. Display control characters in strings and dictionary keys as escape sequences and order struct fields consistently. | Fixed |
| RP-07 | P2 | The REPL performed duplicate completeness work and built AST spans that it discarded. Hand the editor's completed token stream to evaluation and use the parser mode that omits AST spans. | Fixed |

The lexer retains its public result and diagnostic types. REPL syntax and
ordinary successful commands keep their existing entry points. Failed
submissions keep reported diagnostics and side effects that completed
before the first failure. The 1 MiB ceiling controls lexing and history
retention after the editor supplies input. Strings in interactive result
displays use escaped quoted text. JSON schemas, configuration, file formats
and environment settings are unchanged.

## Performance

A paired debug probe processed a complete 1,200-statement submission and
checked identical lexer tokens. It compared the prior two completeness
scans plus lexing with the new shared token scan. Over 20 alternating
pairs after four warm-up pairs, median thread CPU time fell from 18.54 ms
(16.98–18.99) to 14.79 ms (14.01–15.36), a 20.2% reduction. The probe
excluded parsing, editor I/O and execution.

## Verification

The selected suites passed 1,496 tests with 9 ignored.
The initial locked Cargo command encountered a local disk-space failure
while writing the library. Verification recovered on a dedicated RAM-backed
scratch volume by replaying Cargo's Rust 2021 compiler invocation with the
same default feature flags, dependency artifacts and vendor build outputs.
The replay used the cached linkable `.rlib` files, redirected the output
and temporary paths, and built the normal `src/main.rs` CLI,
`src/lib.rs --test`, and the two integration programs. Runtime and
integration checks invoked that CLI directly.

The original verification command was:

```sh
cargo --config 'profile.dev.package.kujolang.debug=0'   --config 'profile.dev.incremental=false' test --locked --no-fail-fast   --lib --test cli_contracts --test parser_diagnostics_contract -j 1
```

Both `kujo test --runtime vm` and `kujo test --runtime dual` passed all 150
runnable fixtures. The inventory skipped 11 per run. The focused Rust harness
also passed 24 tests covering lexer and REPL helpers. Formatting, whitespace,
dependency audit, release-state and roadmap checks passed.

```sh
cargo fmt --all --check
git diff --check
cargo audit --no-fetch --deny warnings
bash .github/scripts/check-release-state.sh
bash scripts/release_candidate_gate.sh --roadmap-only
```

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Confirmed main and its CI-only delta, preserved the active local checkout, inspected the editor and interpreter boundaries, and captured baseline transcripts. |
| 2–4 | Reused lexer state, transferred completed tokens between editor and evaluation, removed the second submission buffer and omitted unused AST spans. Bound source and history retention. |
| 5–6 | Reviewed the interactive command result, diagnostic detail and completion list. Prompt, model tools, replay, and retry behavior lie outside this subsystem. |
| 7–10 | Checked Unicode byte boundaries, delimiter ordering, interpreter error ownership, source limits, EOF behavior, deterministic values and redaction. The changes use the existing interpreter capabilities. |
| 11–13 | Retained the dependency graph and lockfile. Unit and piped CLI regressions check behavior without timing gates. |
| 14–16 | Updated CLI documentation and changelog. The former fallback delimiter scanner and placeholder inspection were removed through their existing entry points. |
| 17–18 | Implemented and verified the fixes within the local macOS matrix. |

No companion-repository changes are required. Cross-platform editor
interaction and release-profile timings were outside this pass.
