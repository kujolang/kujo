# Ecosystem integration inventory

| Consumer | Observed entry point | Migration contract |
| --- | --- | --- |
| Core Kujo release scripts | Interpreter flag inventory and TODO triage resolve `rg` through PATH. | Preserve selection, sorted output and exit behavior. Test both executables in isolated PATH overlays. |
| Lens | A hardening eval calls `rg`. Runtime reads local inspection artifacts. | Replace only scoped text selection. Preserve inspection policy and file authority. |
| ShipCheck and Eval | `src/checks.kujo` reads local inputs and checks content. | Preserve file selection and machine report contracts. |
| Workcell | Artifact exporter and archive code read admitted files. | Keep path admission in Workcell. Verify limits and symlinks under qualified containment. |
| Dispatch and PackWrite | Workflow loader and repository context selection read local inputs. | Preserve deterministic replay, selected paths and byte budgets. |
| Watchdog and Casefile | Source/delivery and failure evidence are handled by their respective local policies. | Keep redaction and retention rules. Scope discovery to authorized inputs. |
| RAG | Query and ingestion paths operate over namespaced documents. | Offer bounded lexical retrieval as an explicit mode with existing visibility rules. |
| Software Factory | Mission and artifact gates inspect trusted local evidence. | Bind exact source, run ownership, deterministic replay and independent acceptance. |
| Agent Black Box and registry | Scoped inspection did not establish a native migration target. | Define a measured file-search use case before changing retention, registry or caller contracts. |

For MCP exposure, start with an existing read-only repository search ability
if one applies. Bind the workspace, filesystem capability, maximum files
and byte limits before invoking `std.search`. Return structured records
through the existing contract. Verify cancellation and error behavior
before switching any consumers.
