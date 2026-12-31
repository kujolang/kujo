# Kujo Ecosystem Installation

The supported onboarding path is the repository's [`install.sh`](../install.sh). It installs Kujo and the local-first tooling needed to turn an ordinary agent request into scoped work, focused context, implementation, verification, and a durable handoff.

## One-command install

Install the current stable Kujo runtime and the current ecosystem sources:

```bash
curl -fsSL https://kujolang.ai/install.sh | KUJO_RELEASE_VERSION=v1.12.0 bash
export PATH="$HOME/.local/bin:$PATH"
kujo --version
```

Use a source build explicitly when testing the current runtime source instead of
the published archive:

```bash
curl -fsSL https://raw.githubusercontent.com/kujolang/kujo/main/install.sh | bash -s -- --source
```

The installer uses user-owned directories by default and does not require `sudo`:

| Location | Purpose |
| --- | --- |
| `~/.kujo/sources/` | Source snapshots for the selected tools |
| `~/.kujo/install.json` | Selected ref, profiles, and install paths |
| `~/.local/bin/` | Kujo and stable command shims |

Use `--prefix` and `--bin-dir` to change these locations. Use a release tag or commit ref for reproducible onboarding; `main` is the development default.

### Windows (native PowerShell)

[`install.ps1`](../install.ps1) is the native Windows counterpart to `install.sh`.
It supports Windows PowerShell 5.1 and PowerShell 7+, checks required
dependencies before modifying an existing installation, and mirrors the same
profiles, pinned ref validation, release manifest rules, and checksum-verified
runtime install.

For a Bash-free runtime-only install (`kujo.exe` only):

```powershell
$env:KUJO_RUNTIME_ONLY = "1"; irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex
```

For the default ecosystem install (requires Git Bash from Git for Windows for
shell-backed `.cmd` shims such as `spec`, `packwrite`, `runledger`, and
`changebucket`; optional profiles with `.js` entrypoints or `-WithDeps` also
require Node.js/npm):

```powershell
irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex
```

For scripted or customized installs, download `install.ps1` and invoke it with
parameters such as `-Core`, `-Group <name>`, `-All`, `-Package dispatch`,
`-ReleaseManifest <path-or-url>`, `-Ref`, `-RepoRef`, `-Prefix`, `-BinDir`,
`-Version`, `-Source`, `-RuntimeOnly`, `-NoModifyPath`, or `-DryRun`:

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1 -List
powershell -ExecutionPolicy Bypass -File install.ps1 -Package dispatch -ReleaseManifest .\dispatch-v1.2.0.refs
```

Windows default locations:

| Location | Purpose |
| --- | --- |
| `%USERPROFILE%\.kujo\sources\` | Source snapshots for the selected tools, with `.kujo-install-ref` markers |
| `%USERPROFILE%\.kujo\install.json` | Selected ref, profiles, and install paths |
| `%USERPROFILE%\.kujo\bin\` | `kujo.exe` and native `.cmd` command shims |

`set "DISPATCH_ROOT=..."`, `AI_SDK_PATH`, and `DISPATCH_SDK_BRIDGE_SCRIPT` are set
by the generated `dispatch.cmd`. Shell-kind ecosystem tools receive `.cmd`
wrappers that invoke Git Bash (or Node.js for `.js` entrypoints); library and
content repos receive no shim. `-RuntimeOnly` installs only the checksum-verified
`kujo.exe`. `KUJO_GITHUB_TOKEN` is sent only to supported GitHub hosts, and
remote release manifests must use HTTPS.

Verify a Windows install in PowerShell:

```powershell
$env:Path = "$HOME\.kujo\bin;$env:Path"
kujo --version
kujo doctor --json
.\kennel.cmd --version
.\eval.cmd --help
```

### Reproducible product installs

Products that span repositories publish a release manifest containing strict `repo=ref` pins. Install the tested dependency closure with `--package` and `--release-manifest`:

```bash
bash install.sh --package dispatch \
  --release-manifest https://raw.githubusercontent.com/kujolang/dispatch/v1.2.0/release/dispatch-v1.2.0.refs
```

Remote manifests and their redirects must use HTTPS. The installer sends `KUJO_GITHUB_TOKEN` only to supported GitHub hosts. Unknown repositories, invalid refs, duplicate pins, and missing required dependency pins fail before package downloads begin. The install receipt records the manifest source and resolved per-repository refs. `--repo-ref repo=ref` is available for controlled development overrides. Release automation should use a reviewed manifest.

If a release artifact is unavailable for an explicitly selected ref, the installer falls back to building from source. If a downloaded release fails checksum validation, extraction, or executable staging, the installer exits with an error and preserves the previous executable. The staged executable replaces the installed path after the copy and permission changes succeed.

If the GitHub repositories are still private during a pre-launch test, provide a short-lived GitHub token through the environment rather than putting it in a URL:

```bash
export KUJO_GITHUB_TOKEN='your-token'
bash install.sh --source --ref main
```

## Profiles

The default is `core` plus `operating`. It is intentionally small enough for every Kujo developer or coding agent while still providing the complete local proof loop.

| Profile | Contents | Why it belongs there |
| --- | --- | --- |
| `core` | Kujo, Kennel, Spec, Eval, Scout, Scent, PackWrite, RunLedger, CaseFile, PatchBrief, ChangeBucket, Muzzle | Runtime, dependency foundation, task contracts, context, execution packs, verification, evidence, and quiet bounded runs |
| `ai` | AI SDK, Agents SDK, Dispatch, Watchdog, MCP, RAG, Relay | Provider-gated AI, agent orchestration, telemetry, gateways, retrieval, and resumable missions |
| `quality` | Concord, ShipCheck, Fence, Redact, Lens, Tribunal, Workcell, Howl | Cross-artifact drift, release checks, architecture boundaries, privacy, browser proof, review, Docker-backed execution, and asset rendering |
| `showcases` | SSG, CMS, CRUD API, AI Chat, Intake, Site Kit | Copyable applications and design/publishing surfaces; not required to write Kujo tools |
| `agent` | AI SDK, Agents SDK, Dispatch, Watchdog, MCP, RAG, Workcell | Focused environment for normal Kujo Agent Projects without installing every showcase or quality tool |
| `operating` | Kujo Skills, Kujo Agents, Kujo Workflows | Agent-readable instructions, role contracts, and runnable end-to-end workflow kits |

Install one additional profile with `--group`:

```bash
KUJO_RELEASE_VERSION=v1.12.0 bash install.sh --group ai
KUJO_RELEASE_VERSION=v1.12.0 bash install.sh --group agent
KUJO_RELEASE_VERSION=v1.12.0 bash install.sh --group quality --group showcases
```

Install everything with:

```bash
KUJO_RELEASE_VERSION=v1.12.0 bash install.sh --all
```

`--all` installs source snapshots for all profiles. Optional Node dependencies for AI Chat, Intake, Site Kit, and the CRUD API frontend are installed only when requested:

```bash
KUJO_RELEASE_VERSION=v1.12.0 bash install.sh --all --with-deps
```

This keeps the default path free of Node, browser, Docker, provider credentials, and network-service setup. Those are environment-specific prerequisites, not safe universal defaults.

## Core command map

The core shims are installed into the selected bin directory:

| Command | Repository | Role |
| --- | --- | --- |
| `kujo` | Kujo | Language runtime and CLI |
| `kennel` | Kennel | Package and lockfile workflows |
| `spec` | Spec | Structured task contracts |
| `eval` | Eval | Deterministic acceptance checks |
| `scout` | Scout | Repository intelligence and onboarding packs |
| `scent` | Scent | Bounded, redacted task context |
| `packwrite` | PackWrite | Agent execution packs |
| `runledger` | RunLedger | Run receipts, usage, verdicts, and comparisons |
| `casefile` | CaseFile | Reproducible failure evidence |
| `patchbrief` | PatchBrief | Diff summaries and implementation handoffs |
| `changebucket` | ChangeBucket | Change footprint and blast-radius budgets |
| `muzzle` | Muzzle | Quiet workflow execution with complete logs |

Optional profiles add stable shims for their CLI-bearing repositories. Library and content repositories are still installed under `~/.kujo/sources/` and are intentionally not made into fake commands.

## Agent handoff

Give an agent this file together with the installed root path. The normal sequence is:

```text
1. Read the repository's AGENTS.md and the relevant installed Kujo skill.
2. Use Spec for the task contract and Scout/Scent for bounded context.
3. Use PackWrite or a workflow kit for repeatable execution.
4. Use Eval and the repository's tests for verification.
5. Record the run with RunLedger and capture failures with CaseFile.
6. Use PatchBrief and ChangeBucket for reviewable handoff and scope control.
```

The installer provides tools and source; it does not grant an agent authority to commit, push, deploy, access credentials, or run untrusted code. Review each repository's security and readiness documentation before using optional tools in a sensitive or production environment.

## Verification

After installation:

```bash
export PATH="$HOME/.local/bin:$PATH"
kujo --version
kujo doctor --json
spec --help
scout --help
eval --help
runledger --help
```

For a pinned release, verify the downloaded Kujo archive checksum. For a source install, the installer runs `cargo build --release --locked`; the supported Rust version and platform matrix remain documented in [`INSTALLATION.md`](../INSTALLATION.md).

## Release boundary

Kujo's tagged binaries, checksum files, and published-artifact smokes are the
canonical runtime onboarding path. Treat ecosystem repositories' `main` branches
as development state. For a reproducible multi-repository product install, use
that product's reviewed release manifest rather than assuming all repositories
share the Kujo runtime's tag.

## Native runtime upgrade

Standalone releases containing the command support `kujo upgrade` (latest),
`kujo upgrade 1.2.4` (exact stable version), and `kujo upgrade --check --json`
(read-only inspection). Same versions are no-ops; explicit downgrades require
`--allow-downgrade`, and latest never downgrades. npm/Cargo installations use
their package manager. Only the runtime changes; ecosystem sources, profiles,
and package pins are preserved. Older releases need an installer bootstrap.
See [native upgrade and recovery documentation](RUNTIME_UPGRADE.md)
for installation recognition, retained backups, Windows recovery, JSON, and limits.
