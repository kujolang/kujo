# Kujo Field Notes — Pre-version release readiness

**Date:** 2026-12-31
**Session:** 08:34 local
**Branch/Commit:** main / 52dc2657
**Scope:** Maintenance branch review and local release checks

---

## What I Changed

The [branch review](../docs/audits/release-branch-review-2026-12-31.md)
records the scope, commits and deferrals. Work began at `497a0044`. The
last implementation and contract changes are recorded through `615738ff`.
No version was selected. The stable release remains 1.11.0.

### Local checks on Intel macOS

| Check | Result |
|---|---|
| Locked Rust tests | 3,528 passed, 14 ignored, zero failed across the library, four binaries, 313 integration targets and doctests. |
| Runtime fixtures | 150 of 150 runnable fixtures passed in each of VM, dual and interpreter modes. Each skipped 11 configured cases. Dual used zero fallbacks. |
| Integration | Socket tests enabled. All 33 serve tests also passed serially. PostgreSQL TLS, local pool recovery, SQL diagnostics and MySQL lifecycle probes passed. |
| Developer tools | Formatting, locked Cargo check on Rust 1.96.0 and 1.89.0, strict all-target all-feature Clippy and the five VS Code extension tests passed. The vendored tiny_http dependency still prints two compiler warnings. |
| Dependency gates | Both `cargo audit --deny warnings` and `cargo deny check` exited 0. Duplicate-version warnings remain informational. The strict generated inventory found zero executable unsafe sites. |
| Release checks | Roadmap, repository hygiene, current release state, release fixture benchmarks, recursion, Fibonacci, sorting and string processing smoke checks passed. No performance claims were evaluated. |

## Gotchas (Read This Next Time)

The full gate commands ran separately to fit available disk space. Locked
default tests ran in batches with debug information disabled. Counts use the
last complete result per target, excluding repeat runs. The initial Windows
dependency copy failed the source inventory. It was removed in favor of the
upstream revision. After the Windows-only dependency change, dependency,
minimum Rust, Clippy, fixture and database checks were repeated. The inventory
was regenerated for three shifted string locations. The inventory and standard
library reference tests passed after correcting the generated output and four
handler-defined arity labels.

## Things I Learned

A separate Rust 1.100.1 check compiled the four ArcForge handle operations for
`x86_64-pc-windows-msvc` against the locked Git revision. The cold Cargo Git
cache used approximately 2 GiB.

## Debug Notes (Only if applicable)

The standalone compiler has its own lockfile. The default Cargo check cannot detect drift there. The legacy Linux keyring fixture also resolves dependencies separately.

## Follow-ups / TODO (For Future Agents)

Revisit crates.io when the optional password
store is available there. Native Windows execution, Linux, Apple Silicon,
feature matrices and versioned artifact verification remain release CI work.
This evidence covers local development builds only.

## Links / References

[Release process](../docs/RELEASE_PROCESS.md) · [Changelog](../CHANGELOG.md)
