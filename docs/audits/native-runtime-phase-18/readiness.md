# Native default readiness

[Evidence and thresholds](readiness.json) · [Raw observations](production/)

| Gate | linux-aarch64 | linux-x86_64 | macos-aarch64 | macos-x86_64 | windows-x86_64 |
|---|---|---|---|---|---|
| 1. VM | PASS | PASS | PASS | PASS | PASS |
| 2. Interpreter | PASS | PASS | PASS | PASS | PASS |
| 3. Automatic | PASS | PASS | PASS | PASS | PASS |
| 4. Explicit JIT | PASS | PASS | PASS | PASS | PASS |
| 5. Trial default | PASS | PASS | PASS | PASS | PASS |
| 6. No JIT | PASS | PASS | PASS | PASS | PASS |
| 7. Minimal features | PASS | PASS | PASS | PASS | PASS |
| 8. Compiler failure | PASS | PASS | PASS | PASS | PASS |
| 9. Unsupported operations | PASS | PASS | PASS | PASS | PASS |
| 10. Binding changes | PASS | PASS | PASS | PASS | PASS |
| 11. Primitives | PASS | PASS | PASS | PASS | PASS |
| 12. Integer errors | PASS | PASS | PASS | PASS | PASS |
| 13. Depth | PASS | PASS | PASS | PASS | PASS |
| 14. Cancellation | PASS | PASS | PASS | PASS | PASS |
| 15. Exceptions | PASS | PASS | PASS | PASS | PASS |
| 16. Ownership | PASS | PASS | PASS | PASS | PASS |
| 17. Mutation | PASS | PASS | PASS | PASS | PASS |
| 18. Closures | PASS | PASS | PASS | PASS | PASS |
| 19. Modules | PASS | PASS | PASS | PASS | PASS |
| 20. Capabilities | PASS | PASS | PASS | PASS | PASS |
| 21. AI replay | PASS | PASS | PASS | PASS | PASS |
| 22. Async and generators | PASS | PASS | PASS | PASS | PASS |
| 23. CLI JSON | PASS | PASS | PASS | PASS | PASS |
| 24. Startup | PASS | PASS | FAIL | FAIL | PASS |
| 25. First output | PASS | PASS | PASS | FAIL | PASS |
| 26. Bytecode latency | PASS | PASS | FAIL | FAIL | FAIL |
| 27. First compilation | PASS | FAIL | FAIL | PASS | PASS |
| 28. Warm throughput | PASS | PASS | PASS | FAIL | FAIL |
| 29. Peak memory | FAIL | FAIL | FAIL | FAIL | PASS |
| 30. Retained memory | PASS | PASS | PASS | PASS | PASS |
| 31. Executable memory | PASS | PASS | PASS | PASS | PASS |
| 32. Compiler teardown | PASS | PASS | PASS | PASS | PASS |
| 33. Sustained load | PASS | PASS | PASS | PARTIAL | PASS |
| 34. Execution coverage | PASS | PASS | PASS | PASS | PASS |
| 35. Platform CI | PASS | PASS | PASS | PASS | PASS |
| 36. Windows | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | PASS |
| 37. Reproducibility | PASS | PASS | PASS | PASS | PASS |
| 38. Packaging | PASS | PASS | PASS | PASS | PASS |
| 39. Overrides | PASS | PASS | PASS | PASS | PASS |
| 40. Rollback | PASS | PASS | PASS | PASS | PASS |
