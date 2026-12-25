# Phase A verification

[Implementation checklist](../SERIOUS_SCRIPTING_ROADMAP.md#phase-a) ·
[Starting audit](serious-scripting.md) · 2026-12-25

**Phase A passed with all Cargo features enabled on macOS x86-64.**
The editor and strict CLI identify the same invalid process field before
execution. Offline lookup shows the permission and valid fields. Every
registered name has a reviewed checker signature or an explanation of its
remaining uncertainty. See 924eaab5 for the final implementation.

## Reproduce the process check

Build the CLI from this checkout and put its directory first on PATH for
the child process.

```sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo build --locked --all-features --bin kujo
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
| 02a | 13b34959 and 4cba1c29 · [inventory test](../../tests/serious_scripting.rs) compares every page with registered names, aliases, static flags and available arity. | 479 distinct names at 924eaab5. 106 precise, 274 partial, 99 dynamic and zero missing after fallback. These are checker classifications. Handler behavior requires independent tests. |
| 02b–c | 13b34959 and 4cba1c29 · Process tests cover all eight fields, wrong types, unknown fields, alternate arities, hover, completion, permission denial and successful execution. | Both process helpers infer ProcessResult. The sequential pipeline returns String. All three examples passed in the VM and interpreter with only their listed permission. |
| 02d | 924eaab5 · [family tests](../../tests/serious_scripting.rs) · [precise signatures](../../tests/fixtures/native_precise.tsv) · [gradual reasons](../../src/native_gradual.tsv) · [CI](../../.github/workflows/ci-release-gate.yml) | VM and interpreter agreed on file and JSON round trips, buffered HTTP calls, SQLite transactions and AI replay errors. Strict checks reject known mismatches and accept dynamic inputs. The catalog explains all 373 partial or dynamic entries. |
| 09a–b | 4cba1c29 · [offline contract](../CLI_MACHINE_READABLE_CONTRACTS.md#offline-builtin-discovery) and [catalog](../../src/native_api.rs) | Versioned local search, paging, permission lookup and explicit unknowns. Rich signatures and failure notes cover the process slice. Other families have partial metadata. |
| 09c–d | 4cba1c29 · [editor integration](../../src/lsp_hover.rs) and [discovery tests](../../tests/serious_scripting.rs) | Alias, unknown, ambiguous, database availability and additive-field cases passed. The earlier reduced build covered disabled database support. Exact process lookup emitted 1,426 bytes with an empty temporary home and working directory. All five supplied examples passed strict checking and produced equal VM and interpreter output. |

## Maintaining the inventory

Run `kujo api db_query --exact --json` to see a conditional result. The checker
cannot infer SQL columns or whether PostgreSQL diagnostics were requested.
Use `kujo api ai_chat --exact --json` to check the string and structured
error alternatives. A null signature on a partial entry can still have a
known result type.

For a new concrete signature, check the handler and add the expected argument
and return types to the [precise fixture](../../tests/fixtures/native_precise.tsv).
For partial or dynamic typing, record the class and the specific remaining
uncertainty in the [gradual inventory](../../src/native_gradual.tsv). Both files
use tab-separated columns with a space-separated list of names at the end.
The inventory tests compare live registrations with both files. Duplicate,
stale and unreviewed names fail. These checks measure the checker contract.
Runtime fixtures exercise representative calls in each family.

## All-feature validation

Run the following after the build above. Serial integration builds limit peak
linker disk usage. The HTTP test starts a loopback server and allows private
destinations only in its child process. The AI test uses strict local replay.

```sh
cargo fmt --check
cargo check --locked --all-features --bin kujo
cargo test --locked --all-features -j 1 --test serious_scripting
cargo test --locked --all-features -j 1 --no-fail-fast --test cli_contracts \
  --test cli_json_contracts --test diagnostics_golden --test docgen_universal \
  --test lsp_conformance_harness --test readme_contracts --test markdown_unchecked_contract \
  --test docs_examples --test ai_replay_hermeticity_contract --test native_representation_matrix \
  --test native_representation_parity --test vm_interpreter_parity_surfaces \
  --test token_estimation_release_contract
cargo test --locked --all-features --lib
target/debug/kujo test --runtime vm
target/debug/kujo test --runtime dual
target/debug/kujo test --runtime interpreter
```

The all-feature CLI passed 150 of 150 runnable fixtures in each of VM,
dual and interpreter mode. Each discovered 161 and skipped 11. Dual mode
used zero interpreter fallbacks. The explicit interpreter run exercised
all 150 directly. The earlier network-only run had 12 failures requiring
database, image or archive features. All 12 passed here.

Formatting, the locked build and Cargo check passed. The library passed
1,737 tests with nine marked ignored (benchmarks, a manual measurement
and a child fixture). All 301 integration tests across the 14 targets above
passed, including 12 Phase A tests. The strict trial passed on all 11 Kujo
and Spec sources. This record covers local Phase A verification. It makes
no claim about hosted CI, other platforms or unrelated integration targets.
