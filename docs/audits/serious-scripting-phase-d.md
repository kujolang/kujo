# Phase D audit and evidence

[Checklist](../SERIOUS_SCRIPTING_ROADMAP.md#phase-d) · 2026-12-25

## Before implementation

Compared the Phase C base ec632cb0 with origin/main 61784cb6. Keep the
Phase B report independent. No runtime change is needed.

* S4 and 07. Kujo has POSIX file_lock, bounded no-follow reads and atomic
  file publication. [Dispatch a397e6d](https://github.com/kujolang/dispatch/blob/a397e6d/docs/contracts/recovery/retained-host.md)
  owns inspect, plan, repair and admission. [Retained recovery](../RETAINED_HOST_RECOVERY.md)
  and [parent finalization](../PARENT_FINALIZATION.md) require surviving
  authority, independent lookup and a separate terminal decision.
  [Ability 1310603](https://github.com/kujolang/ability/blob/1310603/docs/controlled-http.md)
  rehearses controlled HTTP publication. Workcell bc3f47a owns workspace
  preservation and cleanup. Use a single local fake with an atomic counter
  for deterministic process kills. Do not add another HTTP write adapter,
  general scheduler or journal repair implementation.
* 11. Existing HTTP options support redirect denial, time and byte limits.
  Replay Lab bc243a5 exercises AI cassettes. Preserve strict AI replay and
  its hermeticity test. Add one opt-in synthetic GET with its own format.
  Reuse Phase C validation before rendering.
* 07e. Eval 80d22be exports check_json_value_equals in src/checks.kujo.
  RunLedger ab0ec5d exports new_record in src/record.kujo. Call the real
  modules from their project roots. Keep evidence separate from authority.

## S4 and 11a–d

[Single-slot fixture e5bd2af6](https://github.com/kujolang/kujo/commit/e5bd2af6),
[replay bundle 366b72ac](https://github.com/kujolang/kujo/commit/366b72ac)
and [operator instructions](../RECOVERABLE_ORDERS.md) define the inputs,
version, request digest, exact response order, limits and grants. The runtime
and Phase B report are unchanged. [Test source 1d9734be](https://github.com/kujolang/kujo/commit/1d9734be)
contains the loopback fixture and the controller kill harness.

| Row | Verification | Observation |
|---|---|---|
| S4 | initialize_store, lookup_publication, submit_publication in [publication_fixture](../../modules/publication_fixture.kujo), finalized in [cfa22bb2](https://github.com/kujolang/kujo/commit/cfa22bb2) | Key, contents and incremented counter survive losing the reply. Unknown key or revision returns conflict. |
| 11a | explicit_capture_allowlist and offline_sequence_and_hermetic_misses | GET /orders arrived twice with the selected headers. The US report matches the first S2 paid row. Ordinal 1 reproduces 503, ordinal 2 exhausts. |
| 11b | Inject Set-Cookie and private response headers, a private body field, an extra argument and an oversized body | Only the canonical fixture was persisted. Both output streams and the artifact were free of the sentinel. Rejected bodies left no file. |
| 11c | Replay with filesystem-read only, a listening proxy and a before/after snapshot of AI cassettes | No accepted connections. Miss, changed region, malformed bytes, forbidden metadata and exhaustion failed deterministically. Existing strict AI replay miss and cassette hygiene tests passed. |
| 11d | [Linux sender and independent macOS recipient](https://github.com/kujolang/kujo/actions/runs/51786560206) | A Linux x64 all-feature build generated the package. A clean macOS arm64 job using the integrity-checked 1.11.0 runtime verified the hashes and reproduced USD 125 and the same HTTP 503 failure in both runtimes. The package transfer and runtime download precede offline execution. |

### Other read sources evaluated separately

| Source | Existing evidence | Decision for the report |
|---|---|---|
| File snapshots | Phase A files_and_json_round_trip_in_both_runtimes and the bundle hash verification | Use exact approved bytes plus a size ceiling and a hash. Do not snapshot arbitrary paths or overwrite a live file on replay. |
| Process output | Phase C tests bound captures and surface truncation and stage status | Keep commands opaque in a plan. Only independently reviewed pure readers could supply fixtures with argv, tool identity, status and complete output. Never use a captured exit code to confirm publication. |
| Database reads | Phase A sqlite_rows_and_transactions_in_both_runtimes | Prefer a local seeded transaction for this workload. A portable result would also need ordered rows, column types, query identity and snapshot semantics. A row fixture cannot confirm a current commit. |
| Injected time | Replay works with clock denied. An expired grant is rejected by uncertainty_never_resubmits. | Keep deterministic ordinals for reproduction. Use the current host clock for fresh approval, never a recorded timestamp. |

## 07a–e recovery crosswalk

The [controller](../../examples/recovery/job.kujo) is a standalone teaching
example. Its checkpoint is private to this fixture. The mapping below
explains the corresponding owner operations. No Dispatch journal is emitted
and no Workcell workspace is reconstructed.

| Example operation | Existing owner operation | Required evidence and invalidation |
|---|---|---|
| Validate and plan | Dispatch inspect and recover plan, Ability input contract | The approved fixture and Phase C checked order determine the report. Bind exact input, local sources, destination scope and output to the key. A changed binding blocks continuation. |
| Render | Dispatch step output and Workcell retained workspace | Register render.tmp in the checkpoint before creating it. Only issue a write with the exact rendered content and fresh authority. |
| Approve and publish | Dispatch review, admission and consumed claim, Ability idempotent participant | A lock covers inspection through publication. The prepared checkpoint precedes the submitting checkpoint. Only prepared work with a confirmed empty slot can cross that boundary. |
| Resume and reconcile | Dispatch resume with independent participant lookup | Only the current matching destination can settle an uncertain reply. Missing intent, unavailable lookup, unexpected absence, changed revision, bad key or expired grant requires review. |
| Repair | Dispatch recover apply and separate readmission | Remove only registered matching scratch data. Retain failure evidence. A repair changes the approval generation and executes no publication. |
| Verify and finalize | [Dispatch terminal decision](../PARENT_FINALIZATION.md), Eval checks, RunLedger correlation | Require the exact parent report, no pending scratch file, current publication and admission. Store the terminal decision last. A damaged receipt fails subsequent verification. |

**07b.** The plan ran before initialization with only filesystem-read. Its
directory remained empty. Repeating plan and inspect after a dropped reply
left every file byte-identical. No process execution was granted.

**07c.** killed_controllers_and_overlapping_resume waits for the fixture's
boundary marker, kills the CLI and starts fresh processes. The destination
counter before restart was 0 for prepared, 1 for committed and 1 for
acknowledged. All resumed runs ended at 1 with the correct key and USD 125.
The lock rejected an overlapping controller. Two racing resumes and another
sequential resume left the same publication.

**07d.** uncertainty_never_resubmits exercised a missing destination, empty
slot after an uncertain submission, conflict, changed input, removed or
expired approval, corrupt or missing intent and a modified parent. No case
silently authorized another submission or terminal success.

**07e.** Denying filesystem-delete retained render.tmp and cleanup-failed.json.
The explicit repair left the checkpoint acknowledged. Reapproval was required.
The ecosystem test separately denied process execution, then used the pinned
Eval and RunLedger sources. Four checks passed, the sanitized receipt matched
the operation and tampering blocked reuse of the terminal decision.

## Reproduce verification

Run from the Kujo checkout with the sibling revisions in the operator guide.
The ecosystem test has an explicit opt-in because it needs both projects.
[CI run 51787257507](https://github.com/kujolang/kujo/actions/runs/51787257507)
at 1d9734be checked out both exact commits on Linux x64 and passed six
Phase D tests plus two existing AI controls. Its macOS arm64 recipient
verified all five checksums and reproduced success and failure in both
runtimes with only read permission.

The same eight tests passed on macOS x64. Ten additional crash-suite runs
covered 60 controller kills across both runtimes and all three boundaries.
Two independently built bundles were byte-identical. The library passed
1,737 tests with nine ignored. All 20 scripting tests from A–C and
297 additional contract and regression tests passed.
Each Kujo runtime mode passed all 150 runnable fixtures with 11 skipped.
Dual used zero fallbacks. Formatting, binary check and strict checks on all
nine new Kujo sources passed.

```sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo fmt --check
cargo check --locked --all-features --bin kujo
cargo test --locked --all-features --no-fail-fast --lib \
  --test serious_scripting --test serious_scripting_phase_b --test serious_scripting_phase_c
cargo test --locked --all-features --test serious_scripting_phase_d \
  --test ai_replay_hermeticity_contract -- --include-ignored
cargo test --locked --all-features --no-fail-fast --test docs_examples \
  --test readme_contracts --test markdown_unchecked_contract --test native_platform_contract \
  --test native_api_security_boundaries --test cli_contracts --test cli_json_contracts \
  --test diagnostics_golden --test vm_interpreter_parity_surfaces
for mode in vm interpreter dual; do target/debug/kujo test --runtime "$mode"; done
for f in modules/order_replay.kujo modules/publication_fixture.kujo examples/recovery/*.kujo scripts/recovery/*.kujo; do
  target/debug/kujo check --strict "$f"
done
```
