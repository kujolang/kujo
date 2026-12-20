# Native-default rollout

Approval is false. See [gate evidence](rollout.json) for scope, observed results, risks and remediation. PASS for a selected test means that test passed on the target, without certifying every possible program.

| Gate | Linux x64 | Linux ARM64 | Mac x64 | Mac ARM64 | Windows x64 |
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
| Startup | PASS | PASS | PARTIAL | FAIL | PASS |
| First output | PASS | PASS | PASS | PASS | PASS |
| Bytecode latency | PASS | PARTIAL | PASS | PARTIAL | PARTIAL |
| First compilation | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Warm throughput | FAIL | PARTIAL | FAIL | PARTIAL | FAIL |
| Peak memory | FAIL | FAIL | FAIL | FAIL | PASS |
| Retained memory | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Executable memory | PASS | PASS | PASS | PASS | PARTIAL |
| Compiler teardown | PASS | PASS | PASS | PASS | PARTIAL |
| Sustained load | PASS | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Execution coverage | PASS | PASS | PASS | PASS | PASS |
| Platform CI | PASS | PASS | PASS | PASS | PASS |
| Windows | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | PASS |
| Reproducibility | PASS | PASS | PASS | PASS | PASS |
| Packaging | PASS | PASS | PASS | PASS | PASS |
| Overrides | PASS | PASS | PASS | PASS | PASS |
| Rollback | PASS | PASS | PASS | PASS | PASS |
