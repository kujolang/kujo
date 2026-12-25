# Kujo serious scripting hardening · 2026-12-25

## Repository and baseline

The target was the integrated A–E candidate in `kujolang/kujo` on
`feat/serious-scripting-hardening`. The clean starting point was
`2b7a3a32b711d3869642dc3f4641623a3df0e352` and the verified implementation
ends at `1cf5f22cb94e53a501a77921869ac32da1f5acee`. The audit covers all twelve entries in the
[roadmap](../SERIOUS_SCRIPTING_ROADMAP.md). No prior issue count or speed
factor was assumed. See the [prior qualification](serious-scripting-qualification.md)
for earlier evidence and the independent trial requirement.

The runtime, editor, CLI and Rust probe share the Rust crate. The Kujo
modules and Orders bundle also run on the pinned 1.11.0 recipient.
The recovery example interoperates with Eval and RunLedger. Kujo, PHP,
JavaScript and Python drive the same report process. No changes outside
this repository were needed.

On the starting source the installed runtime passed the existing CLI
fixture on both engines and all 84 host checks. Direct probes exposed
uncovered cases. The four callers forwarded a successful response containing
a string in place of the result array. Short replay printed usage on stdout
and returned success. Parsing `-o --` consumed the terminator and a separated
empty label failed even with allow_empty. A nested unknown empty property
was reported as its parent. Empty job lists bypassed width checks.
The original tests and operational controls remained in place.

## Findings and changes

All rows have high confidence from implementation inspection and executable
checks. P0 marks a correctness failure, P1 a resource or regression risk,
and P2 a simplification or supporting improvement. Each row names its
regression evidence. The presence of a control does not imply a defect.

| ID | Priority | Area | Finding and evidence | Action | Status |
|---|---|---|---|---|---|
| A01 | P1 | Strict and editor diagnostics | Each fallback location scanned tokens backwards. The 1,200-error fixture exercises repeated lookups. | In src/lsp_diagnostics.rs lazily index the last identifier token once and retain quoted-name priority and location order. Compare diagnostic bytes and five sorted locations. | Fixed |
| A02 | P0 | Native typing | Optional arity erased the type of process options although all five consumers call parse_process_options. | In src/type_checker.rs refine only the optional slot after arity checking. tests/serious_scripting.rs covers bad values, omission, mixed dictionaries and shadowing. | Fixed |
| A09 | P1 | API discovery | Each returned item scanned the full catalog for aliases. | Group aliases in the existing sorted pass in src/native_api.rs. Compare every row to the independent reverse scan in tests/serious_scripting.rs. | Fixed |
| B04 | P0 | CLI | Empty alias defaults and incomplete lookahead misclassified values. Resolution repeatedly scanned all occurrences. | modules/cli.kujo honors empty values, recognizes the terminator and declared inline flags, slices remaining positionals and indexes last occurrences. tests/cli_module.kujo checks literals and error indices. | Fixed |
| B03 | P2 | Distribution | An intentional parser edit changes the source digest. The pinned launcher was already checking it. | Refresh only the reviewed CLI digest in scripts/orders-bundle/orders.lock.json. Verify independent builds, relocation and rollback. | Requalified |
| C05 | P0 | Jobs | Empty waves could silently accept fractional width and invalid controls. | modules/pipeline_jobs.kujo checks job list, width, path and integer timeout before dispatch. tests/fixtures/phase_c/jobs.kujo includes empty work. | Fixed |
| C06 | P1 | Records | A one-row read fetched the full budget plus lookahead. | Grow the buffer on demand in web_data/records.rs. A counting cursor and tests/serious_scripting_phase_c.rs cover small reads, split CRLF, budget edges, multiline UTF-8 and resume. | Fixed |
| C08 | P0 | Validation | Skipping every empty path segment lost an unknown empty name. | modules/validation.kujo skips only the root and avoids copying empty nested errors. tests/fixtures/phase_c/validate.kujo checks wildcard paths and truncated integer errors. | Fixed |
| D11 | P0 | Replay | A malformed invocation could succeed. The matched response was decoded again. | examples/recovery/replay.kujo checks argument count. modules/order_replay.kujo checks integer ordinals and reuses approved data after exact byte equality. Construct the alternate region only on mismatch. | Fixed |
| D07 | P0 | Recovery | Initializing beside orphan evidence and ignoring surplus parameters could mislead operators. | Reject four more markers and surplus arguments in init, job and modules/publication_fixture.kujo. Reuse the locked zero-slot comparison. tests/serious_scripting_phase_d.rs checks usage and preserved evidence alongside crash recovery. | Fixed |
| E10 | P0 | Host protocol | Valid JSON with the wrong result type passed four transports. | examples/report-host/caller.* check mutually exclusive response shapes, positions, version and exit status. scripts/report-host/check.kujo drives seven extra faults per client from tests/fixtures/report_host/envelope.kujo. | Fixed |
| E12 | P1 | Embedding experiment | Pre-entry cancellation testing missed the second check. | Inject a poll function in examples/report_host_probe.rs and deterministically flip cancellation between stages. Assert no delivery and retain sink failure and task counters. | Covered |

## Compatibility and review boundaries

- Strict and editor checks now diagnose known non-dictionary options.
  Ordinary check, dynamic calls, CLI JSON shapes, exit classes and catalog
  ordering remain unchanged. Use inline syntax for literal option-shaped
  strings. The example wave helper expects positive whole milliseconds.
- Keep the original checkout for active recovery runs. Tool hashes include
  the changed modules. Start new work in a fresh directory. The example
  recovery usage errors and stricter consumer rejection are intentional.
  The host tests check framing. Applications still own full payload validation.
  The private experiment makes no public embedding or preemption guarantee.
- No schema migration, dependency, feature, environment or configuration
  change. The bundle pin changes with its source. No registry action,
  external repository patch or release is required.
- Skill review areas 0–7 covered ownership, baseline, repeated work, resource
  bounds, machine output and failures. For area 8 the existing capability
  and replay tests serve as behavior controls. This was a correctness and
  performance pass, without vulnerability discovery or a security claim.
  Areas 9–16 covered recovery concurrency, cancellation, interfaces, pins,
  regression tests, CI, docs, machine consumption and redundant work.
  Areas 17–18 correspond to the fixes and verification below. No new
  agent prompt surface, token estimate or global cache changes.

## Verification receipt

Local host was macOS x86_64, rustc 1.96.0, Node 26.12.1. All Cargo
commands used the locked dependencies where applicable, incremental off
and dev debug info off. The temporary directory used for children was
outside the build tree. The installed recipient was Kujo 1.11.0.

```bash
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR=$(mktemp -d)
cargo fmt --check
cargo test --locked --all-features -j4 --no-fail-fast \
  --test serious_scripting --test serious_scripting_phase_b \
  --test serious_scripting_phase_c --test serious_scripting_phase_d \
  --test serious_scripting_phase_e -- --include-ignored
```

The starting point passed format and 30 tests including the sibling-backed
recovery check. The candidate passed format and the same command with
`--example report_host_probe` inserted before `--`, 32 integration tests
plus one lifecycle test. Cold build 16m52s and cached rebuild 2m40s
are different workloads and cannot establish build acceleration.

```bash
bash scripts/generate_v1_code_todo_triage.sh --strict
git diff --check
cargo check --locked --all-features -j4
cargo clippy --locked --all-features -j4 --bin kujo --no-deps
cargo test --locked --all-features -j4 --lib small_batches_do_not_read_the_full_budget
cargo test --locked --all-features -j4 --test docs_examples --test readme_contracts
for mode in vm interpreter dual; do target/debug/kujo test --runtime "$mode"; done
scripts/report-host/verify.sh
scripts/report-host/verify.sh "$PWD/target/debug/kujo"
for folder in first second; do
  kujo run scripts/orders-bundle/build.kujo -- macos-x64 "$(command -v kujo)" "target/h/$folder"
done
scripts/orders-bundle/verify.sh target/h/first target/h/second
ORDERS_MINIMUM=300 target/h/first/orders-report --use-env examples/orders-report/orders.csv --json
```

The generated triage delta moves one source reference from line 5198
to 5217. Each language mode passed 150 runnable fixtures with 11 policy
skips and zero dual fallback. The installed and rebuilt hosts passed 112
checks each. During development the Kujo consumer attempted to negate an
integer predicate. Explicit zero comparisons fixed that error before the
final runs. The installed runtime lacks pipe_bytes, so the actual job
waves were verified with the candidate runtime. The two recipient trees
matched, relocation, permissions, diagnostics, integrity and rollback
passed and the environment override returned USD 375.

### Independent CI

- [Combined all-features suite](https://github.com/kujolang/kujo/actions/runs/51802263363)
  passed on Ubuntu 24.04 with nine pinned ecosystem checkouts. The
  [workflow](../../.github/workflows/scripting-qualification.yml) runs
  formatting and check, then `cargo test --locked --all-features --no-fail-fast`
  with `--lib --bins --examples`, `--doc` and all 310 integration targets
  in batches. The counting cursor passed. The three language modes
  independently repeated 150 passes each. Ordinary Cargo ignore policy
  applies in CI. Local A–E runs explicitly included ignored tests.
- [Orders recipient matrix](https://github.com/kujolang/kujo/actions/runs/51802263398)
  passed on both Linux and macOS architectures and Windows x64 with
  the published runtime. Linux ran the offline check and x64 rejections.
  [Artifact guard](https://github.com/kujolang/kujo/actions/runs/51802263562)
  passed.
- [Release probe](https://github.com/kujolang/kujo/actions/runs/51802263388)
  passed with `cargo build --locked --release --all-features --bin kujo --example report_host_probe`,
  `target/release/examples/report_host_probe "$PWD/target/release/kujo"`,
  `node scripts/phase-c/pipeline.cjs --large`, `node scripts/phase-c/data.cjs`
  and `scripts/report-host/verify.sh "$PWD/target/release/kujo"`.
  The independent million-row oracle matched for CSV (4.89 s, peak
  26,902,528 bytes) and JSONL (6.31 s, peak 27,463,680 bytes) with 100
  groups and 4,096-row batches. These are candidate observations only.

All local commands in the receipt passed. Clippy reported dependency
warnings from openssl-src, hyphenation and tiny_http. The five invalid
process calls that passed strict checking before the change now produce
five ordered diagnostics and exit 4. No independent V5 session occurred.

## Performance and efficiency

[Raw samples, command arguments, exit codes, byte counts and output digests](repository-hardening-2026-12-25-serious-scripting.json)
come from the two all-feature debug binaries on the same host after the
builds completed. Node timed synchronous child launches with performance.now,
discarded one warm-up per side, then alternated launch order across nine
pairs per fixture. Timing includes startup and capturing output. All
pairs produced byte-identical payloads. Timings below are medians in ms.

| Fixture | Before | After | Interpretation |
|---|---:|---:|---|
| 48 CLI options resolved 25 times | 768.593 | 439.594 | 42.8% lower |
| Exact API lookup | 34.701 | 36.052 | 3.9% higher, overlapping ranges |
| API page of 100 | 49.486 | 45.254 | 8.6% lower |
| Strict check with 1,200 errors | 237.382 | 105.322 | 55.6% lower |
| 2,048 one-row reads | 1,213.025 | 828.778 | 31.7% lower |

The cursor test reduces bytes requested from the reader on its first
small batch from 1,048,577 to 4,096. That is a logical read count, not
physical disk traffic or peak RSS. Larger records still use up to the
budget plus lookahead. The diagnostic index trades space proportional to
distinct identifiers for fewer scans. Alias grouping adds bookkeeping even
for one result. The local binary grew from 129,651,356 to 129,714,156 bytes.
No before/after RSS, release speedup, universal factor or fixed defect count
is inferred from these samples.

### Reproduction

Use an empty scratch `target/h` in the candidate checkout. Save the
baseline binary at `target/h/original/kujo` and its modules/cli.kujo in
`target/h/oldmods/`. Use the candidate binary at `target/debug/kujo`.
The JSON contains the exact argument arrays. Set KUJO_MODULE_PATH to
the absolute oldmods or candidate modules path for the corresponding
process. The CLI workload at `target/h/cli.kujo` is below.

```kujo
from cli import command_tokens,command_values
mut options := []
mut argv := []
for i in range(48) {
 let name := "n"+to_string(i)
 options = push(options,{"name":name,"kind":"value","type":"int"})
 argv = push(argv,"--"+name+"="+to_string(i))
}
let descriptor := {"options":options}
let tokens := command_tokens(argv, descriptor)
for i in range(25) {
 let result := command_values(tokens,descriptor,{},{})
 assert_equal(result["value"]["options"]["n47"],47)
}
print("passed")
```

Generate many.kujo by joining statements `let vN: int := "bad"` with
newlines for N from 0 through 1199. Require a 1,200-entry array on stderr.
Generate big.csv by repeating `USD,125,true` plus LF 100,000 times.
Use this cursor.kujo and require offset 26624.

```kujo
mut offset := 0
for i in range(2048) {
 let b := read_records("target/h/big.csv","csv",offset,1,1048576)
 offset = b["offset"]
}
print(offset)
```
