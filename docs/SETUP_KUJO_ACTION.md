# Setup Kujo in GitHub Actions

The repository publishes a composite action at `.github/actions/setup-kujo`. Pin the action itself to an immutable Kujo commit and pass an exact published release tag:

```yaml
- name: Setup Kujo
  uses: kujolang/kujo/.github/actions/setup-kujo@22582e7f0111a1005002579b44f5d03cd2ed1c9c
  with:
    version: v1.10.0
- run: kujo --version
- run: kujo check main.kujo
- run: kujo test
```

The action supports Linux x64/arm64, macOS x64, macOS arm64, and Windows x64 GitHub-hosted runners. It downloads the release archive and its release-provided SHA-256, verifies the archive before extraction, and caches by version/OS/architecture. On every run it executes the installed binary by path and requires a successful exit and an exact version match before adding the directory to `PATH` and exposing the executable path, version, checksum, asset name, and release URL as outputs.

POSIX runners need `bash`, `curl`, `tar`, and either `sha256sum` or `shasum`; these are present on supported GitHub-hosted images. Windows uses PowerShell, `Invoke-WebRequest`, `Get-FileHash`, and `Expand-Archive`.

The setup action installs prebuilt binaries and does not compile OpenSSL. The Windows release workflow compiles vendored OpenSSL through Cargo. Source builds should use `cargo build --release --locked` with the platform build tools and can cache Cargo separately.

An unsupported runner, malformed/non-exact tag, missing release asset, malformed checksum, checksum mismatch, or binary-version mismatch fails with a `setup-kujo:` diagnostic. The action never falls back to an ambient or source-built runtime.
