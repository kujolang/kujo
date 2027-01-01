# v1.0.0 Release Artifact Checklist

Before promoting automatic execution, review the
[Phase VI measurements](audits/native-runtime-phase-6.md) and independently
verify the unflagged packaged executables, restricted mode and VM rollback.

Development-only rollout evidence lives in the
[Phase V readiness matrix](audits/native-runtime-phase-5/readiness.md).
Do not infer a change in release features from a trial build. Verify the
selected Cargo features and explicit rollback on each artifact platform.

## Artifact Requirements

- [x] Tagged-release workflow publishes prebuilt binaries for Linux, macOS, and Windows (`.github/workflows/release-binaries.yml`)
- [x] Tagged-release workflow publishes per-asset SHA-256 checksum files and consolidated `checksums.txt`
- [x] Install guide includes copy/paste standalone binary install + checksum verification steps (`INSTALLATION.md`)
- [x] Published-artifact smoke workflow validates artifact-only install/exec path (`.github/workflows/release-published-artifact-smoke.yml`)
- [x] Artifact validation matrix remains active for clean-root local install/checksum verification (`.github/workflows/release-artifact-validation-matrix.yml`)

## Validation Commands

- `bash .github/scripts/validate-release-artifact.sh`
- `cargo test --test vm_interpreter_parity_surfaces`
- `cargo test --test cli_json_contracts`
- `cargo test --test package_module_workflow_integration`
- `cargo test --test stdlib_reference_contract`
- `cargo test --test native_api_security_boundaries`

## Release Asset Naming Contract

For tag `<TAG>` (example: `v1.0.0`), release workflow publishes one archive/checksum pair per supported runner platform and architecture:

- `kujo-<TAG>-linux-x64.tar.gz`
- `kujo-<TAG>-linux-x64.tar.gz.sha256`
- `kujo-<TAG>-macos-x64.tar.gz`
- `kujo-<TAG>-macos-x64.tar.gz.sha256`
- `kujo-<TAG>-macos-arm64.tar.gz`
- `kujo-<TAG>-macos-arm64.tar.gz.sha256`
- `kujo-<TAG>-windows-x64.zip`
- `kujo-<TAG>-windows-x64.zip.sha256`
- `checksums.txt`

## Tag-Time Sign-Off

These rows were completed during the real release publication event under the
explicit `UNBLOCK_V1_RELEASE` directive defined in `docs/RELEASE_PROCESS.md`.

- [x] Publish the actual `v1.0.0` GitHub release.
- [x] Confirm Linux, macOS, and Windows artifact assets are attached to the release.
- [x] Confirm per-asset `.sha256` files and `checksums.txt` are attached to the release.
- [x] Confirm `.github/workflows/release-published-artifact-smoke.yml` passes for the published release.
- [x] Record artifact URLs, checksum values, and command logs in a dated `notes/` evidence file.

## Notes

- Artifact publication and post-publish smoke validation are automated for release tags.
- Final release evidence (artifact URLs + checksums + command logs) is recorded in `notes/2026-08-08_05-25_v1-0-0-launch-evidence.md`.

## Phase VII engineering trial

Before promoting the automatic execution trial, verify the [five-host decision](audits/native-runtime-phase-7.md) against the exact packaged runtime. Exercise explicit VM rollback, the JIT disable override and feature-minimal builds. A successful trial is not a release authorization.

### Automatic native execution trial

- [ ] Rebuild [Phase XII evidence](audits/native-runtime-phase-12.md) for the exact candidate and verify the [approval command](../benchmarks/cross-language/native-runtime/phase12/README.md) exits zero.
- [ ] Check the Windows executable mapping lifetime test after any backend update.
- [ ] Verify packaged trusted and restricted execution, explicit `--vm`, `--interpreter` and `DISABLE_JIT=1`. Keep the VM default while any required gate is open.

## Future releases with Node imports

- [ ] Run the [packed consumer](../npm/IMPORTS.md) on each supported OS/CPU and Node engine floor.
- [ ] Verify CLI and addon checksums, version, commit, native linkage, notices and packed size change for all five platform tarballs.
- [ ] Confirm the six-package dry run, optional dependency failures, installed CLI and no-CLI import demo before publication. Check the published smoke workflow afterward.
