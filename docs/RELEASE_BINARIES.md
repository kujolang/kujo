# Release Binaries

This document explains how Kujo release binaries are built, named, published,
and installed.

## Supported Release Assets

For tag `<TAG>` such as `v1.11.0`, the release workflow publishes these assets:

| Platform | Runner | Archive | Binary inside |
| --- | --- | --- | --- |
| Linux x64 | `ubuntu-22.04` | `kujo-<TAG>-linux-x64.tar.gz` | `kujo` |
| Linux arm64 | `ubuntu-24.04-arm` | `kujo-<TAG>-linux-arm64.tar.gz` | `kujo` |
| macOS Intel | `macos-15-intel` | `kujo-<TAG>-macos-x64.tar.gz` | `kujo` |
| macOS Apple Silicon | `macos-15` | `kujo-<TAG>-macos-arm64.tar.gz` | `kujo` |
| Windows x64 | `windows-latest` | `kujo-<TAG>-windows-x64.zip` | `kujo.exe` |

Each archive has a matching SHA-256 file:

```text
<archive>.sha256
```

The release also includes a consolidated `checksums.txt`.

## How The Workflow Runs

The release workflow lives at:

```text
.github/workflows/release-binaries.yml
```

It runs in two modes:

- automatically when a `v*` tag is pushed
- manually from GitHub Actions with `workflow_dispatch`

For a tag release, the workflow:

1. runs the release gate on Ubuntu
2. runs `bash scripts/build_linux_release.sh` on Linux x64 and
   `cargo build --release --locked` on the other targets
3. smoke-tests each binary with:
   - `kujo --version`
   - `kujo run examples/hello.kujo`
   - `kujo lsp --help`
4. packages each platform archive
5. writes per-archive SHA-256 files
6. publishes the GitHub release, generated release notes, and release assets when the ref is a tag
7. dispatches the published-artifact smoke workflow for that tag

Manual runs upload artifacts to the workflow run, but they do not publish GitHub
release assets unless the run is for a `v*` tag.

### Linux x64 package

On the Ubuntu 22.04 x64 builder, the release script produces one relocatable
`kujo` executable. The static PIE runs native commands directly. For the
language CLI and extended tool modes it executes an embedded GNU/Linux
binary by file descriptor. This keeps the host dynamic loader and
glibc in the language runtime and preserves the process ID, input streams,
exit status and the installation path used for upgrades and self-invocation.
The kernel reports the embedded image as the running executable after exec.

The launcher normally uses a sealed memory file. When memory file creation
or execution fails, it writes the same bytes in a private directory under
a trusted, root-owned `/tmp`, reopens the file read-only, verifies its
identity and removes the directory and file before executing it. The
fallback needs space for the runtime and an executable filesystem.
A writable shared `/tmp` must have the sticky bit. If neither route is
allowed the launcher reports both errors and exits with code 6.

Without procfs the launcher resolves the kernel-provided executable path
and uses descriptor execution on Linux hosts supporting execveat.
Check `kujo run examples/hello.kujo` on the deployment host. The version
command exercises only the native entry point. The ordinary Cargo build
retains the shared object loader, so its startup timings can differ.
Other platform builds are unchanged.

## npm Runtime Packages

The npm packaging under `npm/` reuses the binaries built and smoke-tested by
this matrix. `@kujolang/kujo-runtime` is a lifecycle-script-free resolver and
launcher with exact-version optional dependencies on these native packages:

| Runtime target | npm package |
| --- | --- |
| Linux x64 (glibc) | `@kujolang/kujo-linux-x64` |
| Linux arm64 (glibc) | `@kujolang/kujo-linux-arm64` |
| macOS Intel | `@kujolang/kujo-darwin-x64` |
| macOS Apple Silicon | `@kujolang/kujo-darwin-arm64` |
| Windows x64 | `@kujolang/kujo-win32-x64` |

Installation performs no download in `preinstall`, `install`, or `postinstall`.
npm selects an optional platform package, and the launcher resolves only the
allow-listed package for `process.platform` and `process.arch`. It starts the
bundled executable directly with `shell: false`.

Each native npm tarball also contains a generated `metadata.json` provenance
record with `runtimeVersion`, the full 40-character `gitCommit`, the npm
`target`, and the SHA-256 digest of its bundled executable. Release packaging
derives this record from the tested binary and `GITHUB_SHA`; source templates do
not carry stale provenance.

Run the local manifest, resolver, and package-content rehearsal with:

```bash
npm test --prefix npm
npm run pack:dry-run --prefix npm
```

The tagged workflow validates all six npm tarballs and their versions before
publishing. It requires npm to return the tarball's exact integrity for each
native package before publishing the same-version neutral resolver. A rerun
skips versions with matching integrity and fails on a conflict. Both workflows
use the protected `npm` environment and npm trusted publishing/OIDC. For manual
publication, supply a successful `release-binaries` run at the requested release
tag's commit. Preserve the protected-job log as registry evidence.

## Manual Dry Run

Use this before a release tag when you want to verify the artifact matrix.

1. Open the Kujo repo in GitHub.
2. Go to **Actions**.
3. Select **release-binaries**.
4. Choose **Run workflow**.
5. Optionally set `version`, for example `v1.11.0-rc-dry-run`.
6. Download the uploaded artifacts from the completed workflow run.

The manual artifact names use the supplied version value, or `manual-<run number>`
when no value is supplied. A custom name starts with a letter or digit and uses
only letters, digits, dots, underscores, and hyphens. Manual runs upload build
artifacts to Actions. A matching version tag pushed to the repository triggers
GitHub Release and npm publication.

## Installing A Binary

Download the asset for your platform from the GitHub release page.

macOS Apple Silicon:

```bash
KUJO_VERSION="v1.11.0"
ARCHIVE="kujo-${KUJO_VERSION}-macos-arm64.tar.gz"
BASE_URL="https://github.com/kujolang/kujo/releases/download/${KUJO_VERSION}"

curl -sSfL "${BASE_URL}/${ARCHIVE}" -o "${ARCHIVE}"
curl -sSfL "${BASE_URL}/${ARCHIVE}.sha256" -o "${ARCHIVE}.sha256"
shasum -a 256 -c "${ARCHIVE}.sha256"

mkdir -p ~/.local/bin
tar -xzf "${ARCHIVE}"
cp kujo ~/.local/bin/kujo
chmod +x ~/.local/bin/kujo
~/.local/bin/kujo --version
```

Linux x64:

```bash
KUJO_VERSION="v1.11.0"
ARCHIVE="kujo-${KUJO_VERSION}-linux-x64.tar.gz"
BASE_URL="https://github.com/kujolang/kujo/releases/download/${KUJO_VERSION}"

curl -sSfL "${BASE_URL}/${ARCHIVE}" -o "${ARCHIVE}"
curl -sSfL "${BASE_URL}/${ARCHIVE}.sha256" -o "${ARCHIVE}.sha256"
sha256sum -c "${ARCHIVE}.sha256"

mkdir -p ~/.local/bin
tar -xzf "${ARCHIVE}"
cp kujo ~/.local/bin/kujo
chmod +x ~/.local/bin/kujo
~/.local/bin/kujo --version
```

Windows x64 PowerShell:

```powershell
$KujoVersion = "v1.11.0"
$Archive = "kujo-$KujoVersion-windows-x64.zip"
$BaseUrl = "https://github.com/kujolang/kujo/releases/download/$KujoVersion"

Invoke-WebRequest "$BaseUrl/$Archive" -OutFile $Archive
Invoke-WebRequest "$BaseUrl/$Archive.sha256" -OutFile "$Archive.sha256"

$Expected = (Get-Content "$Archive.sha256").Split(" ")[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 $Archive).Hash.ToLower()
if ($Expected -ne $Actual) { throw "Checksum mismatch" }

New-Item -ItemType Directory -Force "$HOME\.kujo\bin" | Out-Null
Expand-Archive $Archive -DestinationPath "$HOME\.kujo\bin" -Force
& "$HOME\.kujo\bin\kujo.exe" --version
```

For an automated checksum-verified install with optional ecosystem `.cmd` shims,
use [`install.ps1`](../install.ps1) instead of the manual commands above:

```powershell
irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex
```

By default it installs the verified `kujo.exe` into `%USERPROFILE%\.kujo\bin`,
which `kujo upgrade` recognizes as a standalone installation; pass
`-RuntimeOnly` to skip ecosystem sources and shims.

You can run Kujo by full path, from the extracted directory, or by placing the
binary directory on your `PATH`.

## Post-Publish Smoke Test

The published release assets are verified by:

```text
.github/workflows/release-published-artifact-smoke.yml
```

That workflow downloads each published archive/checksum pair from the release,
verifies the checksum, extracts the binary, and runs the same command smoke
checks used during packaging.

On failure, the native-install job records GitHub API response headers using the
upgrader's user agent. Inspect the status and rate-limit headers before retrying
shared-runner API failures. This diagnostic does not suppress the failed check
or print response bodies or credentials.

## Notes For Maintainers

- Keep asset names stable. Onboarding bundles, install docs, and downstream
  automation should be able to derive the archive name from `<TAG>` and platform.
- Use `.tar.gz` for Unix-like platforms and `.zip` for Windows.
- If a new platform is added, update this document, `INSTALLATION.md`,
  `docs/INSTALL_MATRIX.md`, `docs/RELEASE_ARTIFACT_VALIDATION.md`, and
  `docs/RELEASE_ARTIFACT_CHECKLIST_V1_0_0.md` in the same change.

## Native runtime upgrade

Standalone releases containing the command support `kujo upgrade` (latest),
`kujo upgrade 1.2.4` (exact stable version), and `kujo upgrade --check --json`
(read-only inspection). Same versions are no-ops; explicit downgrades require
`--allow-downgrade`, and latest never downgrades. npm/Cargo installations use
their package manager. Only the runtime changes; ecosystem sources, profiles,
and package pins are preserved. Older releases need an installer bootstrap.
See [native upgrade and recovery documentation](RUNTIME_UPGRADE.md)
for installation recognition, retained backups, Windows recovery, JSON, and limits.

Published-install CI waits up to 40 minutes for at least eight unauthenticated
GitHub API requests on a shared runner before executing native upgrade checks.
Quota exhaustion fails the job after that bound; checksum, execution, no-op and
cross-version upgrade assertions are never skipped.
