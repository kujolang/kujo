# Install Kujo

Kujo 1.11.0 is the current stable native release. Choose the install that matches what
you need.

## Kujo and the core toolset

On macOS or Linux, this installs the current Kujo runtime, Kennel, and the core
Kujo tools without `sudo`:

```bash
curl -fsSL https://kujolang.ai/install.sh | KUJO_RELEASE_VERSION=v1.11.0 bash
export PATH="$HOME/.local/bin:$PATH"
kujo --version
```

The version override pins the runtime to 1.11.0. Use a reviewed release
manifest to pin the separate ecosystem source snapshots.

The installer downloads a prebuilt Kujo release, verifies its SHA-256 checksum,
and stores source snapshots and tools under `~/.kujo`. Commands go in
`~/.local/bin`. Change those locations with `--prefix` and `--bin-dir`.

Inspect the available profiles before installing more:

```bash
curl -fsSL https://kujolang.ai/install.sh -o install.sh
bash install.sh --list
KUJO_RELEASE_VERSION=v1.11.0 bash install.sh --group ai
```

`--all` installs every profile. `--source` builds Kujo from source instead of
using a release binary. See [ecosystem installation](docs/ECOSYSTEM_INSTALL.md)
for profile contents and pinned multi-repository installs.

## Windows (PowerShell)

On Windows x64, use the native PowerShell installer. It verifies the SHA-256
checksum of `kujo-v1.11.0-windows-x64.zip`, publishes `kujo.exe` atomically,
checks required prerequisites before modifying an existing installation, and
updates the User `PATH` idempotently (no administrator privileges needed).

For a **Bash-free runtime-only install** (`kujo.exe` only, no ecosystem repos or
command shims):

```powershell
$env:KUJO_RUNTIME_ONLY = "1"; irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex
kujo --version
kujo doctor --json
```

For the **full default ecosystem install** (`kujo.exe`, Kennel, and the core
toolset — requires **Git Bash** from Git for Windows for shell-backed `.cmd`
shims such as `spec`, `packwrite`, `runledger`, and `changebucket`):

```powershell
irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex
kujo --version
kujo doctor --json
```

To inspect or customize the install, download the script and pass parameters:

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1 -List
powershell -ExecutionPolicy Bypass -File install.ps1 -RuntimeOnly
powershell -ExecutionPolicy Bypass -File install.ps1 -Prefix "$HOME\.kujo" -BinDir "$HOME\.kujo\bin" -NoModifyPath
```

`-RuntimeOnly` installs only `kujo.exe` (no ecosystem source repos or `.cmd`
shims). `-NoModifyPath` (or `$env:KUJO_NO_MODIFY_PATH="1"`) leaves the User
`PATH` untouched; add `%USERPROFILE%\.kujo\bin` manually in that case. By
default the installer uses `%USERPROFILE%\.kujo` as the root and
`%USERPROFILE%\.kujo\bin` as the command directory. Installing `kujo.exe` there
is recognized as a standalone install by `kujo upgrade`. Use
`$env:KUJO_RELEASE_VERSION="v1.11.0"` or `-Version v1.11.0` to pin the runtime
release, and `-DryRun` to preview actions without downloading or writing files.

Verify a manual Windows x64 `.zip` download with PowerShell:

```powershell
$KujoVersion = "v1.11.0"
$Archive = "kujo-$KujoVersion-windows-x64.zip"
$BaseUrl = "https://github.com/kujolang/kujo/releases/download/$KujoVersion"
Invoke-WebRequest "$BaseUrl/$Archive" -OutFile $Archive
Invoke-WebRequest "$BaseUrl/$Archive.sha256" -OutFile "$Archive.sha256"
$Expected = ((Get-Content "$Archive.sha256" -TotalCount 1) -split '\s+')[0].ToLowerInvariant()
$Actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $Archive).Hash.ToLowerInvariant()
if ($Expected -cne $Actual) { throw "Checksum mismatch for $Archive" }
Expand-Archive -LiteralPath $Archive -DestinationPath "$HOME\.kujo\bin" -Force
& "$HOME\.kujo\bin\kujo.exe" --version
```

The prebuilt Windows release targets x64 only. For Windows ARM64 or other
unsupported architectures, use `-Source` to build from source.

## Runtime only

Download the checksum file and matching archive from the
[v1.11.0 GitHub release](https://github.com/kujolang/kujo/releases/tag/v1.11.0).
Release assets use these names:

```text
kujo-v1.11.0-linux-x64.tar.gz
kujo-v1.11.0-linux-arm64.tar.gz
kujo-v1.11.0-macos-x64.tar.gz
kujo-v1.11.0-macos-arm64.tar.gz
kujo-v1.11.0-windows-x64.zip
```

Each archive has a matching `.sha256` file, and `checksums.txt` lists them all.
Verify the published checksums and release provenance. The annotated release tag
identifies source; it is not a signed assertion over archive digests.
Read [release binaries](docs/RELEASE_BINARIES.md) for manual verification steps.

The lifecycle-script-free npm channel publishes Kujo **1.11.0** for Linux x64
and arm64, macOS x64 and arm64, and Windows x64. Node.js 18 or newer can install
the current runtime package:

```bash
npm install --global @kujolang/kujo-runtime@1.11.0
kujo --version
```

## Install Kennel

[Kennel](https://kennel.kujolang.ai/) manages Kujo packages and global Kujo
tools. It requires Kujo 1.4.0 or newer and currently supports macOS and Linux.

```bash
curl -fsSLO https://kennel.kujolang.ai/install.sh
sh install.sh
. "$HOME/.kennel/env"
kennel --version
```

The shell script starts a Kujo installer, which downloads and verifies the
Kennel release. It installs under `~/.kennel` and adds `~/.kennel/bin` to Bash,
Zsh, and POSIX shell profiles. Use `sh install.sh --no-modify-path` if you want
to manage `PATH` yourself.

Install a project dependency:

```bash
kennel init --name my-project
kennel add ability
kennel install
```

Install a command globally:

```bash
kennel tool install shipcheck
kennel tool list
```

Browse the official packages at
[kennel.kujolang.ai](https://kennel.kujolang.ai/). Public reads need no account.

## Build from source

Source builds need Git and the platform's C build tools. Use Rust 1.89 or newer
on Linux and macOS. Windows requires Rust 1.100.1 or newer.

```bash
git clone https://github.com/kujolang/kujo.git
cd kujo
cargo build --release --locked
cargo install --path . --locked
kujo --version
```

For a faster contributor build:

```bash
cargo run -- run examples/hello.kujo
```

Platform notes:

- macOS: install Xcode Command Line Tools with `xcode-select --install`.
- Ubuntu or Debian: install `build-essential` if the linker is missing.
- Fedora: install `gcc` and `make` if the linker is missing.
- Arch Linux: install `base-devel` if the linker is missing.
- Windows: use the Rust MSVC toolchain (`rustup default stable-x86_64-pc-windows-msvc`),
  install Visual Studio C++ Build Tools for `link.exe`, and install Perl (such as
  Strawberry Perl) for the vendored OpenSSL build. The supported prebuilt release
  target is x64; `install.ps1 -Source` can build from source on other architectures
  when those prerequisites are present.

## Verify the install

```bash
kujo --version
kujo doctor --json
```

Then create a file named `hello.kujo`:

```kujo
print("Hello, Kujo!")
```

Run it:

```bash
kujo check hello.kujo
kujo run hello.kujo
```

## Update

Standalone Kujo installs from v1.3.0 onward can update the runtime from official
GitHub releases:

```bash
kujo upgrade --check
kujo upgrade
```

Select an exact version with `kujo upgrade 1.11.0`. Downgrades require
`--allow-downgrade`. The command verifies the release checksum and keeps a backup
of the previous executable.

Use the original manager for managed installs:

```bash
npm install --global @kujolang/kujo-runtime@1.11.0
cargo install --path . --locked --force
```

Update Kennel separately:

```bash
kennel self update
```

`kujo upgrade` does not update Kennel, ecosystem tools, or project dependencies.
Read [runtime upgrade and recovery](docs/RUNTIME_UPGRADE.md) for ownership checks,
backups, and Windows recovery.

## Troubleshooting

If `kujo` is not found, inspect the command path and add the right directory:

```bash
command -v kujo
export PATH="$HOME/.local/bin:$PATH"
```

For Kennel:

```bash
. "$HOME/.kennel/env"
command -v kennel
```

If a source build fails, first check the toolchain:

```bash
rustc --version
cargo --version
rustup update
```

Open a [GitHub issue](https://github.com/kujolang/kujo/issues) with your OS,
Rust version, full error, and steps to reproduce if the problem remains.

## Uninstall

Remove only the path used by your installer.

- npm: `npm uninstall --global @kujolang/kujo-runtime`
- Cargo: `cargo uninstall kujolang`
- ecosystem installer: remove `~/.kujo` and any Kujo command shims it placed in
  `~/.local/bin`
- Windows PowerShell installer: remove `%USERPROFILE%\.kujo` (including
  `%USERPROFILE%\.kujo\bin\kujo.exe` and `.cmd` shims), then remove
  `%USERPROFILE%\.kujo\bin` from the User `PATH`:

  ```powershell
  $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
  $cleaned = ($userPath -split ';' | Where-Object { $_.TrimEnd([char[]]@('\', '/')) -ine "$HOME\.kujo\bin" }) -join ';'
  [Environment]::SetEnvironmentVariable("Path", $cleaned, "User")
  Remove-Item -Recurse -Force "$HOME\.kujo"
  ```

- Kennel: remove `~/.kennel` and the PATH line its installer added to your shell
  profile

Before deleting a command, use `command -v kujo` or `command -v kennel` (or
`Get-Command kujo.exe` on Windows) so you do not remove a different installation.

For contributor setup and test commands, continue with
[CONTRIBUTING.md](CONTRIBUTING.md).


## Optional standalone search executable

The normal Kujo install includes `kujo grep`. An opt-in build produces the
standalone `rg` executable in the checkout's target directory. See the
[native search installation guide](docs/search/usage.md#optional-standalone-executable).
