# Kujo formatting and package hardening, December 12, 2026

## Repository and baseline

Kujo is a Rust language runtime with a CLI, editor server and local package
workflow. The pass started at `4dc44cf74f822b27305413138f2df774cdf0ec0a`
on `main`. The implementation ends at `5f33bc5c678ea74b0bc5e09a071da39608bdbd87`. Work used the existing
isolated main worktree and preserved the native-search checkout.

The exact starting revision had 1,470 passing targeted Cargo tests,
42 passing supplemental Rust tests, and 150 runnable fixtures passing in
each of VM and dual runtime modes. Baseline CLI probes reproduced both
formatter defects and accepted oversized and blank package metadata.

## Findings and fixes

| ID | Priority | Finding and correction | Status |
| --- | --- | --- | --- |
| FP-01 | P0 | Formatting a valid block comment rewrote its delimiters and made the saved source fail to parse. Protect complete block comments before spacing, indentation and import sorting. The CLI regression verifies the file still passes `kujo check` after `format --write`. | Fixed |
| FP-02 | P0 | Formatting treated nested quotes in interpolation as closing the outer string, so `"a+b"` became `"a + b"`. Keep the full interpolation opaque. An LSP range cutting through a comment or literal now produces an empty edit list, and a valid range is borrowed directly from the source. | Fixed |
| FP-03 | P1 | Local package commands had unbounded reads and could parse files larger than the existing 8 MiB local metadata convention. Use regular, bounded reads from the resolved path or the already-locked manifest handle. Limit generated updates and lockfiles before publication. The boundary regression checks exact-size input, an oversized edit and an oversized frozen lockfile. | Fixed |
| FP-04 | P0 | `init` could create a project with a blank package name, and hand-edited manifests could carry blank dependencies that `package-add` would reject. Validate package configuration before creating or using it. | Fixed |
| FP-05 | P2 | Frozen installs cloned the manifest into an unused expected lockfile before validating the existing lockfile. Build the derived lockfile only for install runs that publish it. | Fixed |
| FP-06 | P1 | A formatting request could multiply indentation by nesting depth and allocate an oversized result. CLI and LSP requests now cap formatted output at 8 MiB and reject an over-budget indent before allocation. CLI formatting reads regular files within the same budget. A failed in-place request leaves source bytes untouched. | Fixed |
| FP-07 | P2 | An unchanged `format --write` rewrote the file and changed its mtime. Preserve the write-mode receipt and skip the filesystem write when the output equals the input. | Fixed |

The formatter preserves interior bytes of comments and string literals,
including multiline fragments and CRLF within them. Quoted import sorting
still uses the original spelling. Package metadata commands keep their
atomic publication, manifest locking, and symlink-target behavior. Oversize
inputs or outputs use exit code 5. Blank dependency metadata is a manifest
error with exit code 4, and a blank `init --name` is a usage error with exit
code 2. The CLI reports oversized formatter output with exit code 4. JSON fields,
file formats, external package transport, configuration,
and environment variables are unchanged.

## Measurement

A same-host probe formatted 454 lexable Kujo sources under `examples/`
and `tests/` with import sorting disabled. It compared lexer token kinds
against the original source. The baseline altered tokens in eight files.
The candidate preserved all 454 token streams and produced identical
output on a second pass for every file.

The same unoptimized Rust probe timed the two implementations in alternating
order on three 1,200-line fixtures, with 20 measured runs per version after
warm-up. It checked byte-identical output on these ordinary inputs.

| Fixture | Baseline median ms (range) | Candidate median ms (range) |
| --- | ---: | ---: |
| Code | 64.0 (58.9–79.8) | 64.9 (59.4–79.5) |
| Lines with comments | 82.9 (75.2–97.4) | 82.2 (75.2–103.0) |
| Lines with strings | 73.6 (67.5–87.2) | 74.7 (70.3–81.1) |

The ranges overlapped and median differences stayed within 2%. The
package bounds provide a fixed input budget. Peak memory and lockfile
verification timing were unmeasured.

## Verification

The selected locked Cargo suites passed 1,457 tests with 9 ignored.
The shared build reused the matching vendor directories from the original
checkout.

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --test package_module_workflow_integration --test cli_json_contracts -j 1
```

The candidate passed all 150 runnable fixtures in each of
`kujo test --runtime vm` and `kujo test --runtime dual`. The fixture
inventory skipped 11 in each mode. `cargo fmt --all --check` passed.
Four supplemental package registry, documentation policy and README contract
tests passed when compiled with `rustc --edition=2021 --test -C debuginfo=0`
and the worktree's Cargo manifest directory.

- `cargo audit --no-fetch --deny warnings` passed.
- `bash .github/scripts/check-release-state.sh` and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
- `git diff --check` passed.

## Audit scope and compatibility

| Phases | Evidence |
| --- | --- |
| 0–1 | Inspected the main SHA, existing changes, previous full targeted baseline, and CLI and LSP entry points. Reproduced corruption and invalid metadata acceptance against the starting binary. |
| 2–4 | Reused protected source fragments for code indentation and removed a needless LSP range copy. Reused a capped reader, retained the locked file handle, and removed the frozen-install clone. |
| 5–6 | The formatter and package surfaces emit the same machine-readable shape. No prompt, schema registration, replay/retry, or agent-handoff implementation is on the changed path. |
| 7–10 | Verified source integrity, bounded local I/O, decoded UTF-8 inputs, exact failure categories, and deterministic lockfile publication. Existing operation ordering, manifest locks and publication mechanisms remain in place. |
| 11–13 | Kept dependencies and the lockfile. Regression tests extend existing suites without a timing-based gate. |
| 14–16 | Updated the language specification, CLI contract and changelog. Public signatures and companion-repository contracts are unchanged. |
| 17–18 | Implemented and verified the findings above within the local macOS matrix. |

No companion-repository changes are required. Cross-platform and
release-profile performance checks remain outside this pass.
