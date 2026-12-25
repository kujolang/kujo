# Phase A verification

[Implementation checklist](../SERIOUS_SCRIPTING_ROADMAP.md#phase-a) ·
[Starting audit](serious-scripting.md) · 2026-12-25

**The process API passed the first acceptance test.** The same invalid
field can be found by the editor and rejected before execution. Offline
lookup shows the permission and valid fields. Family-wide qualification
remains active in 02d. This is development evidence on macOS x86-64.

## Reproduce the first slice

Use a build containing 062df720, 13b34959 and 4cba1c29. From the checkout,
build the CLI and put its directory first on PATH for the child process.

```sh
cargo build --locked --no-default-features --features runtime-network --bin kujo
export PATH="$PWD/target/debug:$PATH"
kujo api spawn_process --exact --json
kujo api process-exec --limit 5 --json
```

Save the following as `process.kujo` in a temporary directory.

```kujo
let p := spawn_process(["kujo", "--version"])
print(p.success)
```

Run `kujo check --strict process.kujo` and then
`kujo run --untrusted --allow-process-exec process.kujo`. Expect `true`.
Remove the permission and expect denial. Change `success` to `sucess`.
Compare `kujo lsp-diagnostics process.kujo --json` with
`kujo check --strict process.kujo --json`. The latter exits 4 and emits
the error on stderr. Restore the correct spelling and check again.

## Evidence by checklist row

| Rows | Owner revision and evidence | Observed result |
|---|---|---|
| S1, 01a–c | 062df720 · [compatibility and strict tests](../../tests/serious_scripting.rs) · [policy](../OPTIONAL_TYPING_DESIGN.md) | Baseline controls also passed on installed 1.11.0. Invalid local and imported calls, assignment and return mismatches fail opt-in checking. Valid, shadowed and dynamic controls pass. No top-level write occurred. |
| 01d | 062df720 · Run `kujo check --strict --quiet FILE` for each file under `modules/*.kujo` and Spec `cd548f6` under `src/*.kujo`. | All six modules and five Spec sources passed. The initial trial flagged two dynamic spreads in jq and 14 cross-type equality checks in Spec. Dynamic spreads now preserve uncertainty. Legal equality remains advisory. No default changed. |
| 02a | 13b34959 and 4cba1c29 · [inventory test](../../tests/serious_scripting.rs) compares every page with registered names, aliases, static flags and available arity. | 479 distinct names. 106 precise, 265 partial, 108 dynamic and zero missing after fallback. These are checker classifications. Handler behavior requires independent tests. |
| 02b–c | 13b34959 and 4cba1c29 · Process tests cover all eight fields, wrong types, unknown fields, alternate arities, hover, completion, permission denial and successful execution. | Both process helpers infer ProcessResult. The sequential pipeline returns String. All three examples passed in the VM and interpreter with only their listed permission. |
| 02d | 13b34959 and 4cba1c29 · [gradual baseline](../../tests/fixtures/native_gradual.txt) and [CI](../../.github/workflows/ci-release-gate.yml) | File, JSON, HTTP, database and AI samples have regression checks. A new partial or dynamic entry requires review. Query rows depend on the driver and mode. HTTP success varies by response mode. Per-name verification or rationale for remaining gradual entries is still open. |
| 09a–b | 4cba1c29 · [offline contract](../CLI_MACHINE_READABLE_CONTRACTS.md#offline-builtin-discovery) and [catalog](../../src/native_api.rs) | Versioned local search, paging, permission lookup and explicit unknowns. Rich signatures and failure notes cover the process slice. Other families have partial metadata. |
| 09c–d | 4cba1c29 · [editor integration](../../src/lsp_hover.rs) and [discovery tests](../../tests/serious_scripting.rs) | Alias, unknown, ambiguous, disabled database and additive-field cases passed. Exact process lookup emitted 1,293 bytes with an empty temporary home and working directory. All five supplied examples passed strict checking and produced equal VM and interpreter output. |

## Validation boundary

Ran `cargo fmt --check`, the build above and
`cargo check --locked --no-default-features --features runtime-network --bin kujo`
with debug info and incremental compilation disabled. Both build and check
passed with warnings. The targeted integration tests were compiled with
`rustc --test` against the built library and CLI to limit disk use. For normal
CI use the following Cargo targets.

```sh
cargo test --locked --test serious_scripting --test cli_contracts \
  --test cli_json_contracts --test diagnostics_golden --test docgen_universal \
  --test lsp_conformance_harness --test readme_contracts --test markdown_unchecked_contract
cargo test --locked --test docs_examples docs_kujo_snippets_parse_or_expected_fail
```

132 checks passed across Phase A (6), CLI (42), CLI JSON (22), diagnostics
(2), docgen (55), LSP (1), README (2), Markdown (1) and snippets (1).

Available disk space fell below 600 MiB. Full default-feature Cargo testing
and hosted CI remain unverified. The new reduced CLI ran `kujo test --runtime vm`
and `kujo test --runtime dual`. Each passed 138 of 150 runnable fixtures.
Nine database fixtures, two image fixtures and one archive-dependent fixture
required disabled features. Both modes passed 150 of 150 using the installed
1.11.0 CLI as a control. Repeat both on the changed default-feature build
before release. No release or platform claims change.
