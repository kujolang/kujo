# Serious scripting release qualification

[Checklist](../SERIOUS_SCRIPTING_ROADMAP.md#verification-and-release-checklist) · 2026-12-25

The candidate combines 52 initiative rows at 847320e8 with main 61784cb6
in 04db83cd. It retains the current safe VM, API discovery and synchronous
diagnostics. It does not restore the removed native backend. The private
probe uses the same safe Unix resource wrapper as the runtime.

## Evidence audit before qualification

| Phase | Evidence already available | What needs a fresh check |
|---|---|---|
| [A](serious-scripting-phase-a.md) | Strict diagnostics, native coverage, editor and JSON discovery contracts | Recheck inventory and both CLI fast paths on the integrated VM. |
| [B](serious-scripting-phase-b.md) | Five recipient systems verified a pinned 1.11.0 directory | Check the command consumer and empty arguments. Keep historical distribution timings separate. |
| [C](serious-scripting-phase-c.md) | Five-target byte tests, independent record oracle, predeclared RSS limits | Exercise effect denial, redaction and limits. Repeat the workload after integration. |
| [D](serious-scripting-phase-d.md) | Offline receipt, lost-reply recovery and local ecosystem consumers | Include the opt-in Eval and RunLedger round trip. |
| [E](serious-scripting-phase-e.md) | Four callers, lifecycle tests and release measurements | Recheck callers, teardown and S3 against the integrated release build. |

Automated recipients provide repeatability evidence. V5 requires a separate
human observation before any new release claims.

## Scope and review

The comparison base moved from 3abd1362 to 61784cb6. The first integrated build exposed a stale Unix process group
helper. [47d68cf0](https://github.com/kujolang/kujo/commit/47d68cf0)
uses the runtime's checked session wrapper for both command paths and
keeps the Windows job owner. Each stage is owned before either output
pipe is taken, so a capture setup failure also runs teardown.

The connected review pack returned HTTP 429 before providing receipts.
Local Git supplied the footprint. Local ShipCheck 1.0.2 at 7eedd9e
scanned the integration worktree at 12d4c58e. Its metadata gate passed
with 12 of 16 checks, zero errors and four warnings. It could not infer
format, lint or entry commands or find a Kennel manifest. This Rust
repository declares the CLI in Cargo.toml and uses Cargo formatting and
Clippy in CI. A metadata scan does not establish test or release status.

## V1 · regression evidence

[Final Linux x64 run at 528878ba](https://github.com/kujolang/kujo/actions/runs/51796430221/job/160129403568)
passed formatting, locked all-feature checking, the library (1,618 passed,
two ignored), binaries, examples, documentation tests and all 310 integration
targets. Each language mode passed 150 runnable cases and skipped 11. Dual
used the VM throughout. Standard Cargo ignores still apply, including manual
measurements and external fixture suites. The Phase D ecosystem test was
run explicitly on macOS. These results qualify the combined scripting
changes against the recorded main revision. They confer no release approval.

The runtime, examples, modules and tests are unchanged since 12d4c58e.
The [full suite](../../.github/workflows/scripting-qualification.yml)
uses the release gate's nine pinned sibling fixtures. It enumerates
integration targets from Cargo metadata, runs batches of 24 and removes
only linked test executables from each completed batch on the fresh runner.
The first attempt had no SDK fixtures and assumed a single Cargo output
layout. After the workflow fix the [full run](https://github.com/kujolang/kujo/actions/runs/51795161630)
caught four failures across three targets. [528878ba](https://github.com/kujolang/kujo/commit/528878ba)
corrects the inclusive arity notation, separates conditional permissions
from static grants, adds both builtins to the reference and refreshes a
shifted type-checker line number with the triage generator.

On macOS x64, formatting, the locked all-feature build and check, and the
zero-unsafe inventory passed. The library passed 1,603 tests with two
ignored. Six upgrade tests initially rejected a temporary path under the
build directory as a development install. The identical test executable
passed with a separate system temporary directory. The local selection
passed 344 distinct tests across 20 integration targets, including all 30
A–E tests, and the host lifecycle test passed separately. The three
corrected targets passed along with docs, README and checklist checks.
VM, interpreter and dual each passed 150 runnable fixtures with 11 skipped.
Dual used no fallback. Strict checks passed for 30 Kujo files including
11 modules and five Spec sources at cd548f6.

For a repeat with the ecosystem check, use sibling Eval 80d22be and
RunLedger ab0ec5d. Keep the temporary directory outside target. Use the
workflow for the full Linux matrix and these commands for the local core.

```sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo fmt --check
cargo check --locked --all-features
cargo build --locked --all-features --bin kujo
cargo test --locked --all-features --lib --example report_host_probe
cargo test --locked --all-features --no-fail-fast \
  --test serious_scripting --test serious_scripting_phase_b \
  --test serious_scripting_phase_c --test serious_scripting_phase_e \
  --test cli_contracts --test cli_json_contracts --test diagnostics_golden \
  --test native_api_security_boundaries --test vm_interpreter_parity_surfaces \
  --test docs_examples --test readme_contracts --test markdown_unchecked_contract \
  --test stdlib_reference_contract --test stdlib_reference_policy_contract \
  --test generated_artifact_freshness_contract --test safe_backend \
  --test captured_scope_embedding_contracts --test task_embedded_globals_contracts
cargo test --locked --all-features --test serious_scripting_phase_d \
  --test ai_replay_hermeticity_contract -- --include-ignored
for mode in vm interpreter dual; do target/debug/kujo test --runtime "$mode"; done
scripts/report-host/verify.sh "$PWD/target/debug/kujo"
cargo run --locked --manifest-path scripts/unsafe-inventory/Cargo.toml -- --check --zero
```

## V2 · consumer contracts

The all-feature discovery catalog at 12d4c58e reports 481 names (106
precise, 276 partial, 99 dynamic, zero missing). The two extra partial
entries since A describe the format-dependent record cursor and the
pipeline result. The [JSON suite](../../tests/cli_json_contracts.rs)
passed all 23 cases on macOS x64, including the new cross-command checks.
The Linux release job and local development build each passed the 84
consumer checks from E.

| Surface | Compatibility boundary | Verification |
|---|---|---|
| Strict checking | Plain check keeps its existing behavior. Strict error JSON goes to stderr with exit 4. Editor diagnostics keep warning severity. | [CLI JSON regression](../../tests/cli_json_contracts.rs) checks both LSP flag orders, code, message and coordinates. [Phase A](../../tests/serious_scripting.rs) checks ordinary calls, imports and absence of execution. |
| Discovery | [kujo.api/v1](../CLI_MACHINE_READABLE_CONTRACTS.md#offline-builtin-discovery) is additive. Capability arrays describe static grants. | Full inventory and reviewed uncertainty reasons, pagination, aliases, examples, effect flags and exact selectors. |
| Script argv | No leakage of runner flags into an empty argv. Preserve literal separators. | [Phase B](../../tests/serious_scripting_phase_b.rs) runs the existing measurement CLI and report in both modes. |
| Recovery and host output | Script-owned JSON and exit statuses are separate from native CLI diagnostics. | [Phase D](../../tests/serious_scripting_phase_d.rs) compares receipts. [Phase E](../../tests/serious_scripting_phase_e.rs) compares fixed responses and status against the S2 oracle. |

The [unreleased changelog](../../CHANGELOG.md) and [machine contracts](../CLI_MACHINE_READABLE_CONTRACTS.md)
describe these changes. No diagnostic golden was replaced.

## V3 · who enforces each limit

| Boundary | Runtime or application enforcement | Host responsibility |
|---|---|---|
| A and B | Strict checking has no script effects. Process examples require process execution. The packaged runner grants file reads and only opts into environment reads explicitly. | Authenticate the entire application and control executable and import roots. A filesystem grant does not confine reads to a directory. |
| C pipeline | Process execution for 1–32 argv stages. Stop file requires read and output sink requires write. The parent redacts captured stdout, stage stderr and the saved output. Caps apply per capture with a 64 MiB combined ceiling. Timeout and cancellation terminate managed groups or jobs. | Bound disk for full output and resource use of children. Intermediate pipe bytes are raw. Deadlines are checked between OS calls. Escaped descendants and hard isolation remain host concerns. |
| C records | Read permission, 1–65,536 rows, 1–1,048,576 bytes per batch with one byte of lookahead. The report separately caps currencies at 4,096 and requires write for publication. Field diagnostics omit input values. | Keep input stable and control destination and total job size. RSS samples measure the run without enforcing an allocation cap. |
| D | Offline replay needs read only. Live synthetic capture needs network client and write. The local fake requires explicit approval and fresh clock checks. Deletion and receipt execution have separate grants. | Keep state private, preserve the same operation key and destination, and resolve ambiguous outcomes without resubmission. No general exactly-once claim. |
| E | The fixed wrapper grants no host effects, accepts at most 65,536 bytes, returns at most 8,192 bytes and rejects unknown selectors. | The caller controls the child, time limit, cancellation and protocol verification. In-process cancellation is cooperative. A restricted script alone is not a sandbox. |

The [restricted mode tests](../../tests/serious_scripting_phase_c.rs)
passed all six cases on Intel macOS, including a denied read, permission
for just the cursor, sink denial without a write grant, and redaction in
both parent drains and the saved file. All six recovery tests and both
AI replay controls passed, including local Eval 80d22be and RunLedger
ab0ec5d. The [hosted pipeline matrix](https://github.com/kujolang/kujo/actions/runs/51794166299)
at 12d4c58e checked backpressure, byte equality, early exit, startup failure,
timeout, cancellation and redaction with all features. Measurements are
one development run per input, in bytes. Unix measures the parent process.
Windows samples the retained process handle. Each passed the memory gate.

| System | 4 MiB | 40 MiB |
|---|---:|---:|
| Linux x64 | 49,377,280 | 49,201,152 |
| Linux arm64 | 38,244,352 | 38,178,816 |
| macOS x64 | 11,083,776 | 11,001,856 |
| macOS arm64 | 22,528,000 | 22,593,536 |
| Windows x64 | 13,496,320 | 13,131,776 |

## V4 · verified for the specified workloads

[Clean Linux x64 job](https://github.com/kujolang/kujo/actions/runs/51794166161/job/160122204688)
at 12d4c58e on Ubuntu 24.04 ran the [release workflow](../../.github/workflows/report-host-probe.yml).
[Raw samples and input sizes](serious-scripting-qualification-results.json)
include 21 measurements per host path, the first included, nearest-rank
p95 at rank 20, and all ten generated data trials. The same locked all-feature
release build with LTO off and 16 codegen units supplied the CLI and library.
All outputs matched the independent oracles. S3 reads the 73-byte CSV and
the other paths use a 259-byte request or 3,544-byte panel.

| Path | First ms | Median ms | p95 ms | Reports per second |
|---|---:|---:|---:|---:|
| S3 source | 4.343 | 4.085 | 5.201 | 233.46 |
| One process | 4.388 | 3.781 | 4.019 | 263.18 |
| One process, 16 reports | 11.868 | 12.128 | 12.565 | 1,313.40 |
| Fresh interpreter | 2.348 | 1.005 | 1.183 | 923.20 |
| Fresh interpreter, 16 reports | 8.764 | 8.589 | 9.202 | 1,828.38 |

Both process paths meet the [predeclared p95 budgets](serious-scripting-phase-e.md#decision-rule-declared-before-measurements)
of 150 and 500 ms. The first single process took 0.045 ms longer than S3,
while its median was 0.304 ms lower. The batch takes longer per invocation
and delivers more reports per second. S3 includes file I/O and different
validation. Do not infer a general speedup or attribute differences from
earlier hosted runs to a single change. Peak RSS stayed at 18,251,776 bytes
and thread count at one across 200 lifecycle cycles. The measured decision
to defer public embedding stands.

The [pipeline budget](serious-scripting-phase-c.md#budgets-declared-before-trials)
limits parent peak RSS to 256 MiB and growth from 4 to 40 MiB to 32 MiB.
The release process measured 16,687,104, 16,334,848 and 15,654,912 bytes
at 4, 40 and 256 MiB respectively. All streamed bytes matched. This excludes
child memory and disk. The single million-row runs with 100 currencies and
4,096-row batches took 3.997 s for CSV (12,450,020 input bytes, 28,364,800
peak bytes) and 5.446 s for JSONL (42,450,000 input bytes, 28,889,088 peak
bytes). Both wrote 1,685 bytes. These are observations without throughput
thresholds. Earlier debug runs, package launch times and unsupported native
compilation paths provide no comparable release latency baseline.

## V5 · prepared, independent observation outstanding

The developer rehearsal on 12d4c58e returned true for the restricted
pipeline, the S2 totals at two rows per batch, no output file on key
budget rejection, and the expected denied and granted process outcomes.
The local dropped-reply exercise reached awaiting evaluation through
resume. The host accepted version 1 and rejected version 2 with exit 4.

[Participant instructions and return sheet](../SERIOUS_SCRIPTING_TRIAL.md)
separate the no-install recipient from the developer workstation. On Intel
macOS, two fresh 1.11.0 packages matched byte for byte. A clean environment
returned EUR 200 and USD 500, then USD 375 with the minimum filter. A missing
asset exited 5. Both fallback and restoration returned the original totals.
The first replay rehearsal exposed an import error when started outside the
bundle. Running inside replay as documented returned USD 125 and the expected
recorded 503 with exit 4. These are facilitator checks. No independent user
timing, intervention record or release approval has been inferred.
