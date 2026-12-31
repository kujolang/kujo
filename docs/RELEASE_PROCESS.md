# Kujo Release Process

Exact published 1.12.0 source: `c664762ef0e364e5183209b72a74c165e0a252f7`.

Current published stable runtime: `1.12.0` (five native platforms and npm).
The source, signed tag, artifacts and install verification are recorded in
`release/kujo-1.12.0-publication.json`.

This document is the canonical release and compatibility policy for Kujo.
It defines how maintainers cut releases, what compatibility guarantees apply, and which gates must pass before a tag is created.

## 1. Versioning Policy

Kujo follows semantic versioning-oriented release classes:

- `MAJOR` (`X.y.z`): compatibility reset with explicit migration guidance.
- `MINOR` (`x.Y.z`): additive language/runtime/tooling features and planned compatibility updates.
- `PATCH` (`x.y.Z`): compatibility-preserving fixes, security fixes, performance improvements, and documentation/process corrections.

Major-release policy note:

- Version metadata alone does not prove a release was tagged, published, or artifact-validated.
- Future major-version changes must include explicit compatibility and migration guidance.

## 2. Compatibility Policy

### 2.1 Language compatibility

- Previously valid syntax should remain valid within a patch line.
- Parser/runtime behavior changes that alter existing successful program output require explicit changelog notes.
- Intentional breaking language changes require a planned release-cycle callout and migration notes.

### 2.2 Standard library compatibility

- Stable builtin names and documented argument contracts should remain compatible within a patch line.
- Security hardening may tighten behavior (for example rejecting unsafe defaults) when required; such changes must be documented as compatibility-impacting fixes.
- Capability requirements for host-effect APIs are part of the compatibility contract and must be documented in `docs/STANDARD_LIBRARY.md` and `docs/NATIVE_API_SECURITY_POSTURE.md`.

### 2.3 Diagnostics and machine-readable contract stability

- Human-readable diagnostic text may improve over time.
- Diagnostic `code`, `subsystem`, and machine-readable JSON field shape are stability surfaces.
- CLI/LSP JSON field removals or type changes are breaking; additive optional fields are non-breaking.

### 2.4 CLI exit-code stability

Exit code classes are contract-stable for automation:

- `0`: success
- `1`: command/gate failure
- `2`: usage/argument parse failure
- `3`: lexer/parser diagnostics
- `4`: runtime semantic failure
- `5`: IO failure
- `6`: internal/tooling failure

### 2.5 Dependency lockfile determinism

- Kujo package workflows treat `kujo.lock` as the deterministic dependency snapshot derived from `kujo.toml`.
- `kujo package-install` regenerates lockfile state deterministically (stable ordering and schema metadata).
- `kujo package-install --frozen` is the verify mode and must fail when `kujo.lock` is missing or out of date relative to `kujo.toml`.
- Release candidates should include a lockfile verification pass for package workflow fixtures and examples that use manifests.

### 2.6 Package registry and Kennel boundary

- Kujo v1.0 package scope was local manifest and lockfile determinism:
  `kujo init`, `kujo package-add`, `kujo package-install`, and
  `kujo package-install --frozen`.
- Workflow packs are local extension points discovered from project-local,
  user-local, and explicit environment paths.
- Kujo v1.0 did not include the public Kennel registry that exists today.
  Registry resolution and publishing policy remain separate from these built-in
  runtime commands, and this language/runtime repository intentionally has no
  first-party `kennel.toml`.
- `kujo package-publish` is metadata preview only; `--publish` is reserved for
  future registry transport and must fail deterministically until that transport
  exists.
- Current and planned registry semantics belong in Kennel and are summarized in
  `docs/KENNEL_NAMESPACE_PLAN.md`. Do not describe later Kennel features as
  Kujo v1.0 runtime guarantees.

## 3. Required CI And Local Gates

The release gate is enforced by `scripts/release_gate.sh` and CI workflows.

Canonical full gate command:

```bash
bash scripts/release_gate.sh --full
```

For concise agent/CI output with complete evidence retained:

```bash
KUJO_RELEASE_GATE_LOG_DIR=.audit-evidence/release-gate bash scripts/release_gate.sh --full
```

This opt-in mode creates a private, unique run directory and prints each command's
exit code and log path. Each log retains complete stdout and stderr. Failures
stop the gate with the original exit code; an unusable log directory fails before
commands run. Upload or retain the printed directory when the worker is temporary.
Default output and the Kujo CLI's JSON contracts are unchanged. Logs can contain
sensitive diagnostics; choose an appropriate local storage and retention policy.

Release-candidate readiness gate command:

```bash
bash scripts/release_candidate_gate.sh --full
```

Fast smoke gate command:

```bash
bash scripts/release_gate.sh --minimal
```

Roadmap-only readiness precheck:

```bash
bash scripts/release_candidate_gate.sh --roadmap-only
```

Full gate command order:

1. `cargo fmt --check`
2. `cargo clippy --all-targets --all-features -- -D warnings`
3. `cargo test`
4. Focused integration suites:
   - `cargo test --test native_api_security_boundaries`
   - `cargo test --test package_module_workflow_integration`
   - `cargo test --test vm_interpreter_parity_surfaces`
   - optional `cargo test --test serve_command_integration` when `KUJO_ENABLE_SOCKET_TESTS=1`
5. Kujo self-test fixtures: `cargo run -- test`
6. Optional tools when installed: `cargo audit --deny warnings`, `cargo deny check`

The release-binaries workflow requires the reusable supply-chain audit to pass
before building native or source artifacts. Audit warnings fail that job.
For local release sign-off, run both dependency checks explicitly and record their
exit statuses. An optional-tool skip in the local gate does not satisfy sign-off.
The `deny.toml` license policy restricts the MPL exceptions to the exact three
shipped crate versions. Update the source links in `THIRD_PARTY_NOTICES.md`
when those crates change. The GitHub release attaches the notice alongside its
single-executable native archives. The npm platform packages include the notice.

The Windows filesystem dependency is pinned to an upstream ArcForge commit
with its optional password store disabled. Cargo can fetch the Git repository
on any host during dependency resolution. Allow for a large first checkout and
cache it in CI. Prefer a crates.io release with the same feature split once
available. Verify the four handle operations and Windows tests on any change.

The release workflow benchmarks checked loop and collection fixtures in
`tests/fixtures/release_bench` plus recursion, Fibonacci, sorting and text
examples. The parent examples directory also contains legacy diagnostics
and drivers that fail under current language rules. Interpreter and VM
errors fail the gate. Unsupported JIT workloads are reported separately.
Run the same smoke checks locally with the following command.

```bash
KUJO_RELEASE_GATE_RUN_BENCH=1 bash scripts/release_gate.sh --full
```

## 4. Release Candidate (RC) Process

Before tagging a release candidate or final release:

1. Confirm all P0 and P1 roadmap items are complete in `ROADMAP.md`.
2. Confirm every deferred P2 item is explicitly documented.
3. Run full release gate and required integration suites.
4. Validate release-state consistency checks.
5. Record release evidence in `notes/` with exact commands and outcomes.

Recommended RC staging flow:

1. Branch from `main` (for example `release/1.0.0-rc1`).
2. Freeze scope to release blockers only.
3. Re-run full gates after each blocker fix.
4. Cut RC tag only from a clean tree.
5. Promote RC to final tag only after all gates remain green.

## 5. Changelog Format Policy

`CHANGELOG.md` must follow Keep a Changelog structure with concrete user impact.

Required section categories (when applicable):

- `Added`
- `Changed`
- `Fixed`
- `Security`
- `Performance`
- `Removed`

Release-entry template:

```markdown
## [X.Y.Z] - YYYY-MM-DD

### Added
- ...

### Changed
- ...

### Fixed
- ...

### Security
- ...

### Performance
- ...
```

Rules:

- Keep entries specific and user-facing.
- Call out compatibility-impacting changes explicitly.
- Include migration guidance when behavior changes could break automation or scripts.

## 5.1 ShipCheck Release Exceptions

ShipCheck is run as an additional release-readiness scan, but the Kujo runtime repository has Cargo-owned metadata that ShipCheck's generic detectors do not fully recognize yet.

Documented v1.0 exceptions live in `docs/SHIPCHECK_RELEASE_EXCEPTIONS.md` and cover:

- Cargo format command: `cargo fmt --check`
- Cargo lint command: `cargo clippy --all-targets --all-features -- -D warnings`
- Intentional absence of `kennel.toml` for the language/runtime crate
- Cargo binary entry point: `src/main.rs` / `kujo`

## 6. Pre-Release Checklist (Before Version Bump)

1. Confirm local repository state.

```bash
git status --short
git branch --show-current
```

2. Run release gates.

```bash
bash scripts/release_gate.sh --full
bash .github/scripts/check-release-state.sh
```

3. Validate editor extension baseline when cycle scope includes editor/tooling updates.

```bash
cd tools/vscode-kujo-extension
npm ci
npm run check
cd ../..
```

4. Confirm roadmap and artifact checklist status:

- `ROADMAP.md`
- `docs/RELEASE_ARTIFACT_CHECKLIST_V1_0_0.md`

5. Confirm release evidence notes exist and are up to date under `notes/`.

## 7. Version Bump And Documentation Sync

1. Set `[package].version` in `Cargo.toml`. Before publication, keep
   `install.sh` pinned to the latest published stable tag and use
   `KUJO_RELEASE_VERSION=vX.Y.Z` to validate the candidate. Run
   `bash tests/install_release_manifest.sh` to verify both paths. Move the public
   default only after the new tag and hosted artifacts are verified.
2. Create/complete the target release section in `CHANGELOG.md`.
3. Keep public stable-release strings in `README.md`, `ROADMAP.md`, and core policy docs pinned to the latest published GitHub release. A Cargo version bump prepares the next release; it does not publish it.
4. Re-run release-state guard:

```bash
bash .github/scripts/check-release-state.sh
```

After release artifacts and published-install checks pass, synchronize the
canonical `install.sh` into `kujolang/kujolang.ai`'s `public/install.sh` and update
its site-contract version expectation. Deploy and verify the public installer
bytes and a fresh installation in a disposable prefix. Updating prose alone does
not update the installer's pinned runtime. Preserve explicit release-manifest and
environment overrides, and do not rewrite an existing release tag.

Reconcile the two public release consumers before closing publication:

- refresh `kujolang/kujolang-mcp` from the reviewed website and framework pins,
  deploy the generated Worker, then compare the live
  `https://mcp.kujolang.ai/health` catalog revision and exact Kujo item with the
  committed catalog; a successful validation workflow is not deployment proof;
- reverify `robertdevore/kujo.robertdevore.com` with the official release binary,
  update its current course/evidence metadata, deploy the built site, and run its
  production DNS, TLS, route, installation, and exact-version checks against
  `https://kujo.robertdevore.com`.

Record the source commit, deployment result, live version/revision, and production
verification result for each consumer. If either consumer is intentionally
deferred, leave publication open with an explicit owner and blocker instead of
describing the ecosystem as fully promoted.

## 8. Tagging And Publication Order

**Standalone preview.** After v1.11, do not create releases in
`kujolang/kujo`. The [experimental compiler workflow](../.github/workflows/aot-preview.yml)
stages temporary CI artifacts only. It does not change the stable installer.
Public distribution requires a separately authorized destination and
independent verification of those downloads.

### 8.0 Explicit Release Directive

Tagging, crate publication, GitHub release publication, and tag-time artifact
sign-off require an explicit `UNBLOCK_V1_RELEASE` directive in the current
release-execution context.

Without that directive, maintainers and automation may run dry-run gates,
prepare release evidence, and record blockers, but must not:

- create or push the final `v1.0.0` tag
- run `cargo publish`
- publish GitHub release assets
- mark tag-time artifact sign-off rows complete

This is standing release policy, not a session-specific preference.

1. Create release commit.

```bash
git add Cargo.toml Cargo.lock CHANGELOG.md README.md ROADMAP.md docs/RELEASE_PROCESS.md
git commit -m ":rocket: RELEASE: vX.Y.Z"
git push origin main
```

2. Create and push a signed annotated tag. The signing key must be registered with GitHub so the tag is shown as verified.

```bash
git tag -s vX.Y.Z -m "Kujo vX.Y.Z"
git tag -v vX.Y.Z
git push origin vX.Y.Z
```

3. Publish crate (when applicable):

Crates.io is optional and is not part of the canonical native/npm release path.
A Kujo release may be complete without a crate publication when the release
evidence records that disposition explicitly.

The registry package is named `kujolang`; it installs the `kujo` executable and
keeps `kujo` as the Rust library crate name. A registry publication must come
from the exact signed release commit and use the same version as its tag.

Registry publication is an independent distribution gate. `cargo publish
--dry-run --locked` must compile the normalized package tarball, because Cargo
does not preserve local path patches for registry consumers. A failed dry run
blocks registry publication. It does not by itself block the signed GitHub
binary release when the release evidence explicitly records the registry
exception and the published binaries remain the canonical distribution.

```bash
cargo publish --dry-run --locked
cargo publish --locked
```

4. Publish GitHub release artifacts (Linux/macOS/Windows binaries, deterministic
   source archive, and checksums) via release workflows. The published-artifact
   smoke must verify the source checksum and its embedded version contract in
   addition to installing each native target.

   The binary matrix also creates npm platform-package tarballs from those same
   tested executables. Before any npm publication, run:

   ```bash
   npm test --prefix npm
   npm run pack:dry-run --prefix npm
   ```

   The tagged workflow's protected `npm` environment uses npm trusted
   publishing/OIDC to publish all exact-version `@kujolang/kujo-<target>`
   packages before `@kujolang/kujo-runtime`. Configure those package trust
   relationships and required environment reviewers before creating the tag.
   npm publication is an independent registry gate and must not be inferred
   from a successful GitHub release. None of these packages may add
   `preinstall`, `install`, or `postinstall` download behavior.
   Inspect each platform tarball's generated `metadata.json` and confirm its
   runtime version, full source commit, target, and binary SHA-256 before
   publication.

5. Run published-artifact smoke validation and record outcomes.

6. After publication and artifact smoke validation succeed, update public stable-release strings to the new tag and re-run `bash .github/scripts/check-release-state.sh`.

## 9. Dry-Run Workflow (No Tag / No Publish)

Use before high-risk releases:

1. Create dry-run branch.
2. Execute full gates.
3. Apply version/doc edits as rehearsal.
4. Run checks again.
5. Create dry-run commit.
6. Record commands/results in `notes/`.
7. Discard or merge dry-run branch after review.

Dry-run success criteria:

- no undocumented manual steps
- deterministic command outcomes
- release-state guard passes

## 10. Required Release Evidence

Every release (including RC) needs a dated note under `notes/` that includes:

- execution context (local/CI, host details)
- exact commands run
- pass/fail status per command
- warnings/exceptions and rationale
- explicit sign-off statement for release readiness

Do not mark release checklist items complete without evidence.
