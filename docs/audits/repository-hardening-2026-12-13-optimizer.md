# Kujo bytecode optimizer hardening, December 13, 2026

The pass started at kujolang/kujo main
`b51124504d9ee44e05c4d43ad83d382cd68652d2`. The verified code revision is
`956c32b779947d4289ff1e4fc48f484bb1abc046`. The bytecode optimizer runs between compilation and VM
execution. Its passes fold constants, remove unreachable code, and
rewrite local instruction sequences. The interpreter provides an
independent comparison for source-level behavior.

## Baseline

The six existing optimizer unit tests passed with the prior verified
macOS binary. The baseline probe exercised both runtime paths. For
two floats within the runtime epsilon, the optimizing VM returned
`false` for literal equality and `true` for literal inequality.
The interpreter returned `true` and `false`. The VM already returned
`true` when the same equality used a variable. The baseline debug
receipt confirmed three constant folds.

## Findings

| ID | Priority | Finding | Correction and coverage |
| --- | --- | --- | --- |
| OPT-01 | P0 | Literal float equality used Rust's exact comparison while the VM and interpreter use Kujo's float equality. | Fold equality and inequality with the shared runtime predicate. Compare literal and variable cases below and above the tolerance in both runtimes. |
| OPT-02 | P0 | The discarded-load peephole could erase a conversion error, including an attempted load of a valid type-annotation constant. | Elide only infallible primitive loads. A direct VM test verifies the same error before and after optimization. |
| OPT-03 | P1 | The optimizer indexed the constant pool before it could decline to fold an unavailable operand. | Use checked lookups and leave instructions intact when an operand index is unavailable. The optimizer test checks that neither folding nor the discarded-load rule consumes those instructions. |
| OPT-04 | P1 | Reachability recursively followed branches, making host stack depth depend on control-flow shape. | Iterate over fallthrough paths and pending branch targets. A synthetic 8,192-branch graph runs on a small worker stack and retains every reachable instruction. |
| OPT-05 | P1 | Recursing into compiled functions overwrote instruction totals and optimizer reuse carried stale counters. | Aggregate counts across the invocation and reset once at its public entry point. Test before and after totals on nested bytecode and repeat optimization with the same instance. |

The affected API surfaces are folded VM equality, optimizer error
preservation, and per-invocation statistics. The rewrite continues to
relocate jump targets, catch ranges, and instruction source locations.
No throughput, memory-growth coefficient, or token estimates are claimed.
An explicit worklist makes branch traversal independent of call-stack
depth. Bytecode is an internal runtime format.

## Scope

| Phases | Coverage |
| --- | --- |
| 0–1 | Verified the main baseline and existing control-flow audit coverage. Read compiler, optimizer, bytecode, runtime equality, and existing tests. |
| 2–4 | Reused the native equality predicate and reviewed constant-pool reads, branch traversal, and nested statistics. |
| 5–6 | Checked the debug optimization receipt. This compiler path adds no model-context activity, tool registration, replay, or retries. |
| 7–10 | Verified conversion failure, unavailable operands, relocation, nested accounting, and VM/interpreter behavior. The optimizer assumes bytecode supplied for VM execution has valid operands. |
| 11–13 | Reused existing runtime components and extended the optimizer and runtime-parity test suites. |
| 14–16 | Updated architecture notes and release notes. Retained the existing passes and public entrypoints. |
| 17–18 | Implemented and verified all five findings. |

No cross-repository follow-ups arose from this pass.

## Verification

- `cargo test --locked --offline --no-default-features --features runtime-network,runtime-jit --lib --test loop_return_contracts --test cli_contracts --test cli_json_contracts --test diagnostics_golden --test jit_execution_contract -j 3`
  passed 1,459 tests on Intel macOS, including 1,382 library tests.
  Nine library tests were marked ignored. The build used a separate
  Cargo target, disabled debug info and incremental compilation, and
  linked the local OpenSSL installation through `OPENSSL_NO_VENDOR=1`.
- The paired `kujo run baseline-floats.kujo` and
  `kujo run --interpreter baseline-floats.kujo` probe changed the VM
  receipt from `false, true, false, true` to `true, false, false, true`.
  The final VM output matched the interpreter byte for byte. The VM
  debug receipt continued reporting three constant folds.
- `cargo fmt --all --check`, `git diff --check`,
  `bash .github/scripts/check-release-state.sh`, and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
- `cargo audit --no-fetch --deny warnings` passed against the local
  advisory database.

The full default-feature and cross-platform release matrix was outside
this verification scope.
