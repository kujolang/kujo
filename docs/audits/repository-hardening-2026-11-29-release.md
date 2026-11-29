# Kujo release-path hardening

## Repository and scope

The work began on clean `kujolang/kujo` `main` at `b2731c34dcfcc516747c76a2d751023eb488f3b9`. The implementation ends at `a5d5adf40fbbedd4f81665587484c54bcef8c737`. Kujo's Rust VM and interpreter ship as native archives and as five platform npm packages plus a neutral resolver. GitHub Actions builds and distributes them, and the Setup Kujo action consumes the native archives. This pass focused on release build, verification, publication, recovery, and consumer installation.

## Baseline

On Intel macOS with Rust 1.96.0, Node 26.12.1, and npm 11.20.0, formatting, the version/contract/roadmap guards, 12 npm tests, and six standalone release packaging contract tests passed. The strict cached RustSec audit passed for 625 locked dependencies. Baseline `cargo test --locked` stopped while unpacking OpenSSL with `ENOSPC`, before any workspace tests ran.

Hosted baseline checks passed formatting, Clippy, MSRV, minimal release and selected parity. Two age checks failed in the full release job. The scheduled fuzz smoke reached compilation of the bounded gzip target and stopped on a byte-value type mismatch. [Baseline release gate](https://github.com/kujolang/kujo/actions/runs/46255346594) · [Baseline fuzz smoke](https://github.com/kujolang/kujo/actions/runs/46283616499)

## Findings

| ID | Priority | Area | Finding and evidence | Action | Status |
| --- | --- | --- | --- | --- | --- |
| REL-01 | P0 | Release publication | Both publisher jobs checked the ref but ignored the event. A manual build dispatched on a matching tag met their publication conditions. The artifact label was also used directly when constructing the Windows archive command. | Require a tag push for automatic publication, validate labels before packaging, and pass archive paths to PowerShell as data. | Fixed in `5e60425d` |
| REL-02 | P0 | npm integrity and recovery | The tagged job published native tarballs before even counting resolver tarballs. The recovery job checked versions incrementally and relied on the operator for workflow and commit identity. Both could advance with an incomplete cohort, and the tagged job treated a partially completed publish as a fresh one on rerun. | Give both workflows one preflight/publisher. Require a complete version-matched cohort, native commit metadata, and exact registry integrity. Require a successful release build at the requested tag for manual recovery. Serialize publication per version. | Fixed in `5e60425d` |
| REL-03 | P0 | Consumer setup | The cached setup path used substring matching on version output. The Windows path could accept matching stdout from an unsuccessful process. The new POSIX regression accepted a wrong version on the baseline. | Require exact stdout and a successful exit before emitting metadata or updating PATH. Parse existing cache metadata as data and derive asset provenance from the requested release. | Fixed in `0acd9aa5` |
| REL-04 | P1 | Windows npm coverage | The local install fixture passed `npm.cmd` to a shell-free Windows spawn. Unlike the shipping packers, it did not invoke npm's Node entry point. The package fixture job covered Linux and macOS. | Use the existing shell-free invocation and add Windows to the isolated npm release-contract matrix. | Fixed in `7045f058` |
| REL-05 | P0 | Release gate | Both checked-in inventories were nine days old under the seven-day freshness gate. The strict baseline generators produced identical CSVs and Markdown rows. The runtime, fixtures, lockfile and generator are unchanged between the baseline and candidate. | Refresh both Markdown files using the strict local TODO generator and the hosted baseline runtime inventory for all 150 fixtures. Keep the existing assertions. | Refreshed in `a5d5adf4` |
| REL-06 | P1 | Fuzz build | CI reported a constructor type mismatch in the gzip harness. ZIP used the same direct enum constructor to pass a vector to an `Arc<Vec<u8>>` variant. | Use the public `Value::bytes` constructor in both harnesses. | Source fixed in `8e8d3e10` |

The release publisher hashes archives incrementally, checks existing packages before the first write, and requires each native package to be visible before publishing the resolver. Polling retains the recovery workflow's bounded 20 retries at 15-second intervals. The npm test harness simulates an interrupted publication, delayed readback, wrong commit, incomplete cohort, conflicting resolver, and a registry error. The POSIX setup regression covers correct versions, prefix-only matches, nonzero exits, and invalid cached checksums.

Runtime behavior, CLI and JSON contracts, artifact formats, package versions, and dependencies are unchanged. Operators can still run manual artifact rehearsals. Manual npm recovery now requires a successful release workflow run at the tagged commit. Consumers retain the same setup inputs and outputs. No cross-repository change is required.

## Checklist coverage

| Phases | Evidence and boundaries |
| --- | --- |
| 0–1 | Checked Git state, the pinned release and CI workflows, Cargo features, existing packaging and release contracts, npm manifests, and the previous release audit. Recorded the local baseline and checked the public release-run metadata against the peeled stable tag. |
| 2–4 | Traced duplicate publication logic, registry state transitions, tarball creation, archive checksums, and package blob hashing. Reused the package target inventory and shell-free npm invocation. Streaming hashes avoid holding the full tarball in memory. No runtime or release throughput benchmark was run. |
| 5–6 | Reviewed agent scaffold directories and fixture tooling, request replay limits and tool-loop step limits in the HTTP builtins, context estimation in the token builtins, and capped workflow process previews. This release-only change adds no tool schemas or model context. Publisher output gives a per-package integrity receipt and leaves process errors in CI logs. No token or output-volume comparison was run. |
| 7–9 | Checked failure and retry boundaries from build event and archive name through npm preflight, readback and resume, and cache validation. Revisited the existing HTTP ingress findings separately from this publication work. |
| 10–11 | Checked existing workflow inputs and setup outputs, package identities and optional dependencies, artifact naming, pinned workflows, and the unchanged locked dependency graph. |
| 12–13 | Added publisher, setup, and tag-guard regressions. Moved npm package checks into an independent three-OS job so native build failures cannot prevent those checks from running. |
| 14–16 | Updated runbooks, changelog and the two expired generated inventories. Kept existing cache and artifact formats. Removed duplicate publication logic and redundant PATH-based setup verification. |
| 17–18 | Committed independently scoped fixes and reran the focused gates below. |

## Verification and remaining work

- `npm test --prefix npm` passed 17 tests locally. `npm run pack:dry-run --prefix npm` checked all six layouts. The tests used fixture tarballs and a simulated registry.
- `CARGO_MANIFEST_DIR="$PWD" rustc --edition=2021 --test tests/release_packaging_contract.rs -o /tmp/kujo-hardening.RrDD9v/final-contract` and the resulting binary passed all seven release packaging checks.
- `cargo fmt --check`, `git diff --check`, Bash syntax checks for both changed shell scripts, and Ruby YAML parsing for the changed workflows and composite action passed.
- `bash .github/scripts/check-release-state.sh`, `bash .github/scripts/check-contract-version-sync.sh`, `bash scripts/release_candidate_gate.sh --roadmap-only`, and `cargo audit --no-fetch --deny warnings` passed. The audit used the local advisory database.
- `bash scripts/generate_v1_code_todo_triage.sh --strict` produced output matching the source-matched hosted artifact, including the CSV. The hosted VM inventory reported `PASS` over 150 fixtures, and its CSV matched the existing CSV byte for byte.
- `bash scripts/fuzz_smoke.sh --check-prereqs` and standalone `rustfmt --check` passed. `cargo check --offline --manifest-path fuzz/Cargo.toml --bin gzip_bounded --bin zip_single_bounded` stopped during dependency resolution at uncached `paste`.
- The full local Cargo build/test baseline stopped for disk space. `cargo check --offline --locked` subsequently stopped at an uncached PrintPDF dependency. The hosted npm contract job passed on macOS and Windows at `971231ac`. Exact-source native CI, fuzz status, and actual publication are separate release evidence. [Artifact validation matrix](https://github.com/kujolang/kujo/actions/runs/46287131423)
- The existing HTTP items remain documented in the [HTTP ingress audit](repository-hardening-2026-11-26-http-ingress.md). Runtime benchmarking and dead-code removal were outside the release-path fix scope.
