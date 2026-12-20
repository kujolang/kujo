# Native default decision

HOLD. The VM remains the default. [Reviewed evidence](readiness.json) includes each previous decision, source, observed result, threshold, risk and next action.

| Gate | Linux ARM64 | Linux x64 | Apple Silicon | Intel Mac | Windows x64 |
|---|---|---|---|---|---|
| VM | PASS | PASS | PASS | PASS | PASS |
| Interpreter | PASS | PASS | PASS | PASS | PASS |
| Automatic | PASS | PASS | PASS | PASS | PASS |
| Explicit JIT | PASS | PASS | PASS | PASS | PASS |
| Trial default | PASS | PASS | PASS | PASS | PASS |
| No JIT | PASS | PASS | PASS | PASS | PASS |
| Minimal features | PASS | PASS | PASS | PASS | PASS |
| Compiler failure | PASS | PASS | PASS | PASS | PASS |
| Unsupported operations | PASS | PASS | PASS | PASS | PASS |
| Binding changes | PASS | PASS | PASS | PASS | PASS |
| Primitives | PASS | PASS | PASS | PASS | PASS |
| Integer errors | PASS | PASS | PASS | PASS | PASS |
| Depth | PASS | PASS | PASS | PASS | PASS |
| Cancellation | PASS | PASS | PASS | PASS | PASS |
| Exceptions | PASS | PASS | PASS | PASS | PASS |
| Ownership | PASS | PASS | PASS | PASS | PASS |
| Mutation | PASS | PASS | PASS | PASS | PASS |
| Closures | PASS | PASS | PASS | PASS | PASS |
| Modules | PASS | PASS | PASS | PASS | PASS |
| Capabilities | PASS | PASS | PASS | PASS | PASS |
| AI replay | PASS | PASS | PASS | PASS | PASS |
| Async and generators | PASS | PASS | PASS | PASS | PASS |
| CLI JSON | PASS | PASS | PASS | PASS | PASS |
| Startup | PASS | PASS | FAIL | FAIL | PASS |
| First output | PASS | PASS | PASS | FAIL | PASS |
| Bytecode latency | PASS | PASS | PASS | FAIL | FAIL |
| First compilation | PARTIAL | FAIL | PARTIAL | PARTIAL | PARTIAL |
| Warm throughput | PASS | PASS | PASS | FAIL | PASS |
| Peak memory | FAIL | FAIL | FAIL | FAIL | PASS |
| Retained memory | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Executable memory | PASS | PASS | PASS | PASS | PASS |
| Compiler teardown | PASS | PASS | PASS | PASS | PASS |
| Sustained load | PASS | PASS | PASS | PASS | PASS |
| Execution coverage | PASS | PASS | PASS | PASS | PASS |
| Platform CI | PASS | PASS | PASS | PASS | PASS |
| Windows | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | PASS |
| Reproducibility | PASS | PASS | PASS | PASS | PASS |
| Packaging | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Overrides | PASS | PASS | PASS | PASS | PASS |
| Rollback | PASS | PASS | PASS | PASS | PASS |

## Decision and reproduction

XI recorded 166 passes, 22 partials, eight failures and four exclusions.
XII records 171 passes, 14 partials, 11 failures and four Windows-only
exclusions. Additional coverage exposed timing misses. Each column is a
separate decision. No platform qualifies. See [production results](platforms.md)
and [validation](validation.md). The paired campaigns measured 7ac03ff5 and
b8113eb9. Both have the same runtime sources as a7d2dcaa, the contract
revision. The final ownership run used 9a555461 with the import order
normalized by rustfmt.

From the repository root, set DRIVER to an independent absolute Kujo VM
path. Use a new output directory. The negative decision exits 1 and must
match the checked-in report.

```bash
set -eu
p=benchmarks/cross-language/native-runtime/phase12
tmp=$(mktemp -d)
bash "$p/rebuild.sh" "$DRIVER" "$tmp/verified"
rc=0
bash "$p/approve.sh" "$DRIVER" "$tmp/verified" >"$tmp/decision" || rc=$?
test "$rc" = 1
cmp docs/audits/native-runtime-phase-12/readiness.json "$tmp/decision"
bash "$p/test-approval.sh" "$DRIVER"
```

The trust anchors are the reviewed job receipts and the archive digests
in this revision. Verification reconstructs measurements offline. It does
not authenticate a modified checkout or rerun hosted jobs. The two
collectors use authenticated job metadata and logs, with the lifetime
collector also requiring verified archives. The receipt count is pinned
for this decision. Do not grant approval by editing recorded outcomes.

Use `kujo run --auto-jit` for the experiment. Use `kujo run --vm` for
rollback. The `native-default` trial feature remains outside the ordinary
build. Neither deployment nor publication is authorized by this result.
