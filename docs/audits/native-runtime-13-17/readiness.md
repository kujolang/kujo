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
| Startup | PASS | FAIL | FAIL | FAIL | PASS |
| First output | PASS | PASS | FAIL | FAIL | PASS |
| Bytecode latency | FAIL | FAIL | PASS | PASS | FAIL |
| First compilation | PARTIAL | FAIL | PARTIAL | PARTIAL | PARTIAL |
| Warm throughput | PASS | FAIL | PASS | FAIL | FAIL |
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
