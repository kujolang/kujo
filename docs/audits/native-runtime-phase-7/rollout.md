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
| Async and generators | PASS | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| CLI JSON | PASS | PASS | PASS | PASS | PASS |
| Startup | PASS | PASS | PARTIAL | PARTIAL | PASS |
| First output | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| Bytecode latency | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| First compilation | PASS | PASS | PASS | PASS | PASS |
| Warm throughput | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Peak memory | PASS | PASS | PASS | PASS | PASS |
| Retained memory | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Executable memory | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Compiler teardown | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Sustained load | PASS | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Execution coverage | PASS | PASS | PASS | PASS | PASS |
| Platform CI | PASS | PASS | PASS | PASS | PASS |
| Windows | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | PASS |
| Reproducibility | PASS | PASS | PASS | PASS | PASS |
| Packaging | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| Overrides | PASS | PASS | PASS | PASS | PASS |
| Rollback | PASS | PASS | PASS | PASS | PASS |
