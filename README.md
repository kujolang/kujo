# Kujo

[![Version](https://img.shields.io/badge/version-1.12.0-black)](docs/RELEASE_NOTES_1_12_0.md)
[![License](https://img.shields.io/badge/license-MIT-lightgrey)](LICENSE)
[![built with Rust](https://img.shields.io/badge/built%20with-Rust-white.svg)](https://www.rust-lang.org/)

Kujo is a programming language for local-first automation, AI-native software,
and practical application scripting. The runtime is written in Rust. `kujo run`
uses the bytecode VM by default; a tree-walking interpreter remains available for
compatibility and debugging.

[Kujo 1.12.0](docs/RELEASE_NOTES_1_12_0.md) adds array and dictionary
comprehensions, offline builtin lookup with `kujo api`, and optional type
checks with `kujo check --strict`. When upgrading a test suite, add a sibling
`.exit` file for each fixture that intentionally exits with a nonzero status.

The [standalone compiler experiment](docs/EXPERIMENTAL_AOT.md) adds
`kujo native` only when built with `--features experimental-aot`. It targets
bounded stdin filters and computation on Linux x86-64. See the
[example sizes and reproduction steps](docs/AOT_PREVIEW_RESULTS.md).

Discover files with [`kujo find` and `std.find`](docs/find/README.md) and search text with `kujo grep`. See the
[workspace discovery example](examples/native_find_workspace.kujo).

Kujo 1.12.0 uses checked Rust execution plans with bytecode fallback.
Use `kujo run --vm` to compare ordinary bytecode. The older `--jit` and
`--auto-jit` options remain compatible with scripts that pass those flags.
The [native runtime studies](docs/PERFORMANCE.md) refer to earlier builds.

The [Rust source inventory](docs/generated/UNSAFE_INVENTORY.md) covers Kujo's
runtime, tools, tests and checked-in Rust dependencies. To verify a checkout,
run `cargo run --locked --manifest-path scripts/unsafe-inventory/Cargo.toml -- --check --zero`.
This check excludes external dependencies fetched by Cargo and native code
in other languages. It makes no sandbox guarantee.

## Install

On macOS or Linux, the Kujo installer sets up the current runtime and the core
Kujo toolset in user-owned directories:

```bash
curl -fsSL https://kujolang.ai/install.sh | KUJO_RELEASE_VERSION=v1.12.0 bash
export PATH="$HOME/.local/bin:$PATH"
kujo --version
```

On Windows x64, use the native PowerShell installer. For a Bash-free
runtime-only install (`kujo.exe` only):

```powershell
$env:KUJO_RUNTIME_ONLY = "1"; irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex
kujo --version
```

For the full default ecosystem install on Windows (requires Git Bash from Git
for Windows for shell-backed command shims such as `spec`, `packwrite`,
`runledger`, and `changebucket`):

```powershell
irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex
kujo --version
```

The default install includes Kujo, Kennel, and the core tools used for packages,
task specs, context, tests, and run records. See [Installation](INSTALLATION.md)
for a runtime-only npm install, Windows steps, source builds, profiles, updates,
and uninstall instructions.

Concurrency behavior and validation for the current development branch are
recorded in [the runtime completion record](docs/RUNTIME_CONCURRENCY_COMPLETION.md).
Async tasks are bounded, generator aliases share progress, and detached work has
no implicit process-exit join.

## Run your first program

Create `hello.kujo`:

```kujo
func greet(name) {
    print("Hello, " + name + "!")
}

greet("Kujo")
```

Then check and run it:

```bash
kujo check hello.kujo
kujo run hello.kujo
```

For development builds, see [experimental Node.js imports](npm/IMPORTS.md) to call Kujo functions directly from JavaScript.

## Add packages with Kennel

[Kennel](https://kennel.kujolang.ai/) is Kujo's package manager and official
package registry. Public package reads need no account. Install the current
Kennel client on macOS or Linux after installing Kujo 1.4.0 or newer:

```bash
curl -fsSLO https://kennel.kujolang.ai/install.sh
sh install.sh
. "$HOME/.kennel/env"
kennel --version
```

Add a project dependency:

```bash
kennel init --name my-project
kennel add ability
kennel install
```

Or install a command you can use from any directory:

```bash
kennel tool install shipcheck
shipcheck --help
```

Kennel writes `kennel.toml` and `kennel.lock`. Kujo also has a smaller built-in
`kujo.toml` / `kujo.lock` workflow. The formats serve different jobs and are not
interchangeable. Read [Packages with Kennel](https://docs.kujolang.ai/learn/packages/)
before choosing one.

## What Kujo includes

- A VM-first runtime with functions, modules, collections, structs, enums,
  pattern matching, exceptions, async work, and generator support with documented
  VM/interpreter limits.
- Native filesystem, process, network, HTTP, crypto, database, and data helpers.
- Deterministic AI request hashes, record/replay cassettes, streaming callbacks,
  multimodal messages, token estimates, secret redaction, JSON Schema validation,
  and vector math.
- A formatter, linter, test runner, LSP, documentation generator, static server,
  benchmarks, diagnostics, and stable machine-readable output contracts.
- Capability controls for scripts that should not receive ambient host access.

Core AI-native runtime mechanisms are implemented for deterministic request hashing, offline record/replay cassettes, structured response metadata, JSON Schema validation, vector math, token budgeting, runtime secret redaction, dedicated AI egress capability controls, streaming callbacks, and multimodal message builders.

Dotted module import workflows are supported on the default VM path. Package
workflows are deterministic: `kujo init`, `kujo package-add`, `kujo package-install`, and `kujo package-install --frozen` work with nested source layouts and reproducible `kujo.lock` snapshots.

## Everyday commands

```bash
kujo run app.kujo                 # run on the VM
kujo check app.kujo               # validate without running
kujo format --write app.kujo      # format in place
kujo lint app.kujo                # find common problems
kujo test                         # run snapshot fixtures
kujo test-run tests.kujo          # run test declarations
kujo doctor --json                # inspect the environment
kujo mcp make [dir]               # generate a repo-specific MCP server
kujo serve [dir]                  # preview a static directory
kujo lsp                          # start the language server
```

Use `--` before script arguments that could be mistaken for Kujo options:

```bash
kujo run tool.kujo -- --help
```

Discover files with `kujo find -e kujo` or use `std.find` from a script.
The [Native Find guide](docs/find/README.md) covers filters, root confinement,
resource limits and the optional `fd` executable.

Development builds include experimental [disk usage, record processing and JSON filtering](docs/utilities/README.md) through `kujo du`, `kujo awk` and `kujo jq`.

Search a directory with `kujo grep "TODO" .`. The [native search guide](docs/search/usage.md)
covers CLI options, the optional standalone executable, and `std.search`.

## Safety Model Snapshot

Kujo is not a sandbox. A normal `kujo run` is trusted and can use host-effect
APIs. For code you do not trust, start with `--untrusted` and grant only the
capabilities it needs:

```bash
kujo run --untrusted --allow-fs-read report.kujo
kujo run --untrusted --allow-ai agent.kujo
```

Use `--deny-private-net` when network clients must reject local, private,
link-local, multicast, and unspecified destinations. For AI-only access, prefer
`--allow-ai` to broad network access and set `KUJO_AI_ALLOWED_ENDPOINTS` to the
provider URLs the script may call.

Read [Secure AI scripting](docs/SECURE_AI_SCRIPTING.md) and the
[native API security posture](docs/NATIVE_API_SECURITY_POSTURE.md) before running
untrusted code on a shared or sensitive machine.

## AI-Native Runtime Snapshot

Kujo keeps deterministic mechanisms in the runtime and leaves provider routing,
RAG policy, agent frameworks, and observability to packages.

- `ai_chat`, `ai_stream_chat`, `ai_embedding`, and `ai_tool_loop` share replay,
  response, and error contracts.
- `ai_request_hash` creates credential-free cache and cassette keys.
- `ai_text`, `ai_image_url`, and `ai_message` build portable messages.
- `ai_count_tokens` and `ai_fit_context` provide deterministic estimates.
- `secret`, `reveal`, and `is_secret` keep values redacted until code reveals them.

Run the replay example without live provider credentials:

```bash
KUJO_AI_REPLAY=tests/fixtures/ai_cassettes \
KUJO_AI_REPLAY_MODE=strict \
cargo run -- run examples/ai_enterprise_replay_showcase.kujo
```

The short and full verification commands are:

```bash
bash scripts/enterprise_verify.sh --minimal
bash scripts/enterprise_verify.sh --full
```

See [AI runtime](docs/AI_RUNTIME.md) and the
[standard library](docs/STANDARD_LIBRARY.md) for the complete contracts.

## Runtime Mode Recommendations

- Use `kujo run <file>` for normal work. Developers should not need `--interpreter` for ordinary modular project layouts.
- Use `--interpreter` to isolate a compatibility or runtime-path problem.
- Kujo uses guarded Rust plans by default. Unsupported calls run as ordinary bytecode. Use `--vm` to bypass function plans.
- The legacy `--jit` and `--auto-jit` flags select the same safe runtime. Native code generation and the Cargo feature `runtime-jit` are unavailable in this release.
- To inspect the legacy flag, use `DEBUG_JIT=1 kujo run --jit file.kujo`. The diagnostic reports checked execution and counts dispatches for up to 512 distinct bytecode function names in the main VM. These counts include ordinary bytecode calls and do not measure optimized plan hits.
- The [source inventory](docs/generated/UNSAFE_INVENTORY.md) covers repository Rust, including vendored source. Third-party dependencies downloaded by Cargo are outside this count.
- Use `kujo package-install --frozen` to check `kujo.toml` and `kujo.lock`
  without changing either file.
- `kujo package-publish`: preview package publish metadata only. It does not
  publish to Kennel. Kennel owns registry installation and distribution.

See the [VM/interpreter migration playbook](docs/VM_INTERPRETER_MIGRATION_PLAYBOOK.md).

## 1.0 Release Status

Release boundary: Kujo `v1.12.0` is the current stable release; explicit deferrals and compatibility guarantees are governed by `docs/V1_SCOPE.md`.

- Kujo 1.12.0 is released for Linux x64/arm64, macOS x64/arm64 and Windows x64; see [release notes](docs/RELEASE_NOTES_1_12_0.md).
- The source tree is currently at `1.12.0` in `Cargo.toml`; the latest published stable release tag is `v1.12.0`.
- The signed release, native/source archives, checksums, and all six npm packages
  passed their published-install verification matrices.
- Prebuilt Linux x64/arm64, macOS x64/arm64, and Windows x64 binaries ship with
  SHA-256 checksums.
- Kujo v1.0 package scope was local manifest and lockfile determinism only; it
  did not include a public Kennel registry or package publish transport. That
  describes the historical 1.0 runtime boundary. The separate Kennel registry is
  now live at [kennel.kujolang.ai](https://kennel.kujolang.ai/).
- The v1.0 launch record remains in
  [the completed release checklist](docs/V1_0_OFFICIAL_RELEASE_CHECKLIST.md).

## Build and test from source

Kujo requires Rust 1.89 or newer on Linux and macOS. Windows requires Rust
1.100.1 or newer for handle-relative file replacement.

```bash
git clone https://github.com/kujolang/kujo.git
cd kujo
cargo build --release
cargo test
cargo run -- test --runtime vm
cargo run -- test --runtime dual
```

This first-ten-minutes path gives you a normal script, a replay-only AI example,
and a least-privilege execution example. The longer contributor workflow lives in
[CONTRIBUTING.md](CONTRIBUTING.md).

The default CLI includes [17 runtime utilities](docs/utilities/RUNTIME_TOOLS.md), including experimental byte filters, sorting, comparison and argv batching.

[Tiny Builds](benchmarks/tiny-builds/) contains a standalone benchmark compiler, the HTTP pong server and 17 command-line tools with reproducible measurements.

## Core Reference Links

- [Rust source inventory and remaining unsafe boundaries](docs/audits/ZERO_UNSAFE_MIGRATION.md)

- [Language specification](docs/LANGUAGE_SPEC.md)
- [Standard library](docs/STANDARD_LIBRARY.md)
- [AI runtime](docs/AI_RUNTIME.md)
- [CLI machine-readable contracts](docs/CLI_MACHINE_READABLE_CONTRACTS.md)
- [Workflow-control JSON contracts](schemas/workflow-control/README.md)
- [Architecture](docs/ARCHITECTURE.md)
- [v1 scope and deferrals](docs/V1_SCOPE.md)
- [Optional typing policy](docs/OPTIONAL_TYPING_DESIGN.md)
- [ROADMAP.md](ROADMAP.md)
- [AI-native release evidence](docs/AI_NATIVE_ENTERPRISE_RELEASE_EVIDENCE.md)
- [v1.0 release checklist](docs/V1_0_OFFICIAL_RELEASE_CHECKLIST.md)
- [Secure AI scripting](docs/SECURE_AI_SCRIPTING.md)
- [Security response](docs/SECURITY_RESPONSE.md)
- [Release process](docs/RELEASE_PROCESS.md)
- [VM/interpreter migration playbook](docs/VM_INTERPRETER_MIGRATION_PLAYBOOK.md)

## Upgrade

Standalone releases from v1.3.0 onward can update themselves:

```bash
kujo upgrade --check
kujo upgrade
```

Use the original package manager for npm or Cargo installs. `kujo upgrade`
changes only the runtime; it does not update Kennel, tools, or project packages.
See [runtime upgrade and recovery](docs/RUNTIME_UPGRADE.md).

Kujo is available under the [MIT License](LICENSE).
