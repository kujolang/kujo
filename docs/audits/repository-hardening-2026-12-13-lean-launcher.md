# Kujo lean launcher hardening, December 13, 2026

## Repository and baseline

This pass used an isolated checkout of kujolang/kujo main at
`425d717ca1da54a1e42b51d0c250b7019f30369b`. The verified implementation is
`a38dbb6e392ee28292cc87c52f4a50a19b4c6666`. The Rust `kujo-run` binary launches trusted programs
directly through Kujo's compiler and VM. The general `kujo` CLI uses the
same runtime components and provides additional capabilities.

With Rust 1.96.0 on Intel macOS, the existing no-default-features launcher
suite passed both tests. A four-case baseline probe found that an oversized
script still executed, an isolated relative `src/` entry missed its project
module, and a literal option filename could not be selected with `--`.
The lexer error probe included all 12 diagnostics in Rust Debug format.
Formatting and release checks passed on the baseline.

## Findings and changes

| ID | Priority | Finding | Correction and test | Status |
| --- | --- | --- | --- | --- |
| LR-01 | P1 | The lean launcher read the entire file before lexing, bypassing the full CLI's source limit. | Share the full CLI's bounded UTF-8 reader. Check the opened file length and cap the read at the limit plus one byte. Verify exact-limit input, oversized input, invalid UTF-8 and stream input. | Fixed |
| LR-02 | P0 | A relative `src/start.kujo` entry could add an empty path as its project root. That path could not be canonicalized, so its root imports failed when implicit imports were disabled. | Share the full CLI's entry-root calculation and verify project root imports with implicit current-directory imports disabled. | Fixed |
| LR-03 | P1 | Lean source errors dumped full Rust diagnostic structures and kept source, parser and syntax state in the launch scope. | Render up to eight human-readable diagnostics with a count of any remaining messages. Scope compilation so source bytes, tokens and syntax trees are released before VM execution. Exercise located lexer and parser errors. | Fixed |
| LR-04 | P2 | The lean parser had no argument terminator for files with option names. | Accept `--` before the file with and without `--jit`. Verify that a file named `--help` runs when selected literally. | Fixed |

The lean CLI still uses exit code 1 for failures. Successful help, version and
program output retain their established formats. The full CLI keeps its
existing syntax, source-size diagnostics and exit codes. PATH and module
configuration, file formats, schemas, capability behavior, and dependency
manifests are unchanged. There is no cross-repository update.

## Efficiency and security coverage

The source limit is 1,048,576 bytes. A known larger regular file is rejected
before allocating its contents. Unknown-length input is capped at 1,048,577
read bytes before validation. The launcher retains source locations for
reported errors and an explicit omission count. With the same 12-line diagnostic fixture the raw stderr receipt fell from
1,773 to 1,120 bytes. The updated receipt contained eight located messages
and explicitly counted the four omitted messages.

The pass checked trusted script input, the scope of module roots, path
arguments and normal parser failure paths. It makes no new sandbox,
resource-time, or JIT performance claims. The source and diagnostic changes
apply to launcher entrypoints, with no model calls, context duplication,
schemas, network retries, or external publication flow added.

## Scope and audit coverage

| Phases | Coverage |
| --- | --- |
| 0–1 | Checked the Git baseline, full and lean entrypoints, parser and module code, runtime workload fixtures, CLI docs and release checks. |
| 2–4 | Removed divergent copies of source reading and entry-root selection. Checked ownership from read and lex through parse, compile and execution. |
| 5–6 | Reviewed error-output volume and retained source locations and counts. Model context, replay, and tool registration are outside this change. |
| 7–10 | Verified length boundaries, UTF-8 validation, diagnostic and exit compatibility, argument parsing, trusted imports and VM/JIT dispatch. |
| 11–13 | Reused standard library and Kujo internals, kept dependency inputs, and extended CLI and launcher regression tests. |
| 14–16 | Updated the performance guide and changelog. Removed duplicate launcher logic and retained the documented feature layout and application contracts. |
| 17–18 | Implemented and verified the scoped findings listed above. |

No open finding requires a cross-repository change. Cross-platform full-feature
release testing and end-to-end runtime performance measurements were outside
this pass.

## Verification

Rust commands ran on Intel macOS with `OPENSSL_NO_VENDOR=1`,
`CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`,
`CARGO_INCREMENTAL=0`, and a separate Cargo target directory.

- `cargo test --locked --offline --no-default-features --test lean_runner_contract -j 3`
  passed both baseline tests and all seven candidate tests.
- `cargo test --locked --offline --no-default-features --features runtime-network,runtime-jit --test lean_runner_contract --test cli_contracts --test cli_json_contracts --test diagnostics_golden --test jit_execution_contract -j 3`
  passed all 76 tests. The selected suite includes the lean launcher, the
  full CLI, JSON contracts, diagnostics goldens, and actual JIT execution.
- The paired launcher probe used the same four fixtures on the baseline and
  candidate binaries built with no default features. The updated launcher
  rejected oversized input, resolved the isolated relative entry's module,
  accepted the literal filename, and reduced the diagnostic receipt. The
  network-and-JIT candidate returned identical receipts.
- `cargo fmt --all --check` and `git diff --check` passed.
- `bash .github/scripts/check-release-state.sh` and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
- `cargo audit --no-fetch --deny warnings` passed against the local advisory
  database for the 625 lockfile dependencies.

The full default-feature Rust suite and other platforms were outside this
verification matrix.
