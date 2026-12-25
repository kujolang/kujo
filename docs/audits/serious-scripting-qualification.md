# Serious scripting release qualification

[Checklist](../SERIOUS_SCRIPTING_ROADMAP.md#verification-and-release-checklist) · 2026-12-25

The candidate combines all 52 verified rows at 847320e8 with main 61784cb6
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
