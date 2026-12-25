# Phase B acceptance record

[Roadmap](../SERIOUS_SCRIPTING_ROADMAP.md#phase-b) · 2026-12-25

## Audit before implementation

Compared Kujo f7d515af with origin/main 3abd1362. The pure
[parser](../../modules/cli.kujo) already scans aliases, repeated options,
equals values and the terminator. Keep parse and the legacy adapters intact.
[Repo Gate](../../examples/repo_gate/repo_gate.kujo) manually scans four
flags and repeats usage on errors. [Utility summary](../../scripts/utility_summary.kujo)
indexes argv directly and prints CSV. Use the latter as the second consumer
so the existing examples-directory import contract of Repo Gate stays intact.
Preserve its positional filename and CSV output.

Kennel 8e12896 src/cli_adapter.kujo maintains a command-first adapter with
its own boolean list and help. ShipCheck 7eedd9e shipcheck.kujo dispatches
commands and separately lists them in print_help. Neither needs to be forked.
Kennel's lockfile and global tool installer already own dependency resolution
and installation. No registry or package resolution belongs in this report.

[Bytecode](../BYTECODE_ARTIFACTS.md) captures sibling modules and matches a
specific ABI. The trusted lean runner cannot express the required read grant.
[Experimental native compilation](../EXPERIMENTAL_AOT.md) targets a limited
Linux subset. The native-find experiment packs a particular search executable
and shared library, without a general application asset contract.

## S2 and S3 · baseline

[Independent fixtures and hashes](../../examples/orders-report/fixtures.sha256).
In examples/orders-report on macOS x86-64, installed 1.11.0 (release
82c79a67), `/usr/bin/time -l kujo run --vm report.kujo -- orders.csv`
took 0.05 seconds wall and 5,382,144 bytes maximum RSS in one run before
the command layer. VM and interpreter matched both output files and rejected
invalid.csv at row 3 with exit 2. This is a small correctness baseline.
No large generated dataset or performance threshold is implied.

## 04 · shared commands

Revisions e6676cd0 and 4b40babc preserve the original report outputs and
the measurement tool's filename and CSV contract. See the
[command description](../CLI_PARSER_PACKAGE.md#command-descriptions),
[parser fixture](../../tests/cli_module.kujo) and
[consumer tests](../../tests/serious_scripting_phase_b.rs). Run both
consumers from the repository root for the shared cli module. Subcommands
share one option set. The report and the timing tool use a positional file
without requiring a subcommand. Help and static Bash completion use the
same descriptions. The report returns JSON alone on stdout. Invalid flag
values and invalid orders emit diagnostics on stderr and exit 2.

## 03a · compare the same report

On macOS x86-64 at 7bab6c5c, used the locked all-feature debug CLI and
kujo-bytecode runner with debug symbols and incremental compilation disabled.
The comparison below times a process launch through JSON output and exit,
including checksums and extraction where applicable. Values are medians of
five alternating local runs with concurrent builds. They are observations,
not performance targets. All successful runs returned the exact JSON fixture.

| Form | Bytes | Median | Runtime boundary |
|---|---:|---:|---|
| Direct source | 140,484,236 CLI plus 17,956 inputs | 86 ms | VM, sibling cli module and CSV. No external tools needed after the build. |
| Explicit bytecode | 125,904,484 runner plus 19,608 artifact and 73 CSV | 83 ms | Sealed sibling module text, matching ABI and live CSV. |
| Experimental AOT | No executable | Unavailable | Batch compiler rejects imports at line 1, exit 4. |
| Released runner directory | 42,023,399 payload | 772 ms | Pinned 1.11.0 CLI, shell, OS checksum tools, sibling module, notices and CSV. |
| POSIX self-extractor | 19,888,664 file | 4,514 ms | Same directory, plus temporary executable storage, tail and tar with gzip. |

Reproduce from the root with the CLI and bytecode runner built together.
The direct report entry exceeded the v1 bytecode subset (exit 4). The
following thin entry delegates to the unchanged report logic, making the
module text visible in the artifact. Neither approach hides source.

```sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo build --locked --all-features --bin kujo --bin kujo-bytecode
stage=$(mktemp -d)
cp modules/cli.kujo examples/orders-report/report.kujo examples/orders-report/orders.csv "$stage/"
sed 's/^func main(/export func main(/; /^main(args())/d' "$stage/report.kujo" > "$stage/app.kujo"
printf 'from app import main\nmain(args())\n' > "$stage/entry.kujo"
target/debug/kujo run --vm --isolated-imports --untrusted --allow-fs-read "$stage/report.kujo" -- "$stage/orders.csv" --json
target/debug/kujo build-bytecode "$stage/entry.kujo" -o "$stage/app.kujobc"
target/debug/kujo-bytecode --untrusted --allow-fs-read "$stage/app.kujobc" -- "$stage/orders.csv" --json
# Expected rejection until the native subset supports this program
target/debug/kujo native --batch "$stage/report.kujo" --target linux-x86_64 -o "$stage/native"
```

## 03b–e · directory acceptance

[Delivery guide](../ORDERS_REPORT.md) · [Assembly](../../scripts/orders-bundle/build.kujo) and
[recipient workflow](../../.github/workflows/orders-report.yml) at 7bab6c5c.
[Hosted verification](https://github.com/kujolang/kujo/actions/runs/51740487217)
uses installed-release artifacts selected by the committed publication
record. These tests are distinct from the all-feature development build.
Local assembly rejected a wrong-platform runner, existing destination,
missing CSV and appended unreviewed import before producing a new directory.

Both Linux hosts ran a fresh Ubuntu 24.04 container with networking disabled,
read-only root, empty temporary storage and only the two bundles mounted
read-only. No checkout, Kujo, Kennel or dependency cache was installed.
The [offline test](../../scripts/orders-bundle/offline.sh) verified exact
totals, streams, missing asset exit 5 and rollback. The
[POSIX checks](../../scripts/orders-bundle/verify.sh) also compared every
file after two builds, poisoned import paths, exercised a moved directory
and Unicode input, denied filesystem access and changed the asset and module.
The [PowerShell trial](../../scripts/orders-bundle/verify-windows.ps1)
compared two payloads and exercised relocation, missing assets and rollback.

Keep the directory as the delivery format. The prototype self-extractor
saves transfer bytes but re-extracts the entire application per invocation,
requires executable temporary storage and complicates signing. There is
no signing, notarization or native compilation claim for the application.

[Repeat the one-file experiment](../../scripts/orders-bundle/measure-one-file.sh)
with `scripts/orders-bundle/measure-one-file.sh first /tmp/orders-trial`
using a new path outside the input directory. Compare both launchers with
`--sample --json` from an unrelated directory. Use only trusted local input.

## Local regression gate

The example smoke test exposed a host argument bug. Before ed387d05,
`kujo run --interpreter FILE` could pass FILE to the script as its first
argument. The report tried to parse its source as CSV. Both runtimes now
use the parsed argument list, preserving empty strings and literal unit
separators. The [legacy override](../CLI_MACHINE_READABLE_CONTRACTS.md#source-script-arguments)
remains available. The report bundle uses isolated imports and exact argv
on the published runtime.

```sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo fmt --check
cargo check --locked --all-features --bin kujo
cargo test --locked --all-features --lib
cargo test --locked --all-features -j 3 --no-fail-fast \
  --test serious_scripting_phase_b --test bytecode_artifact \
  --test installed_tool_imports --test cli_contracts --test cli_json_contracts \
  --test repo_gate_example_contract --test serious_scripting --test docs_examples \
  --test markdown_unchecked_contract --test readme_contracts
cargo test --locked --all-features -j 2 --no-fail-fast \
  --test light_runtime --test utility_cli --test import_capability_policy \
  --test vm_interpreter_parity_surfaces --test diagnostics_golden
for mode in vm dual interpreter; do target/debug/kujo test --runtime "$mode"; done
for file in modules/cli.kujo examples/orders-report/report.kujo scripts/utility_summary.kujo scripts/orders-bundle/build.kujo; do
  target/debug/kujo check --strict --quiet "$file"
done
```

All 254 integration checks across these 15 targets passed. Each runtime
strategy passed 150 of 150 runnable fixtures with 11 skipped. Dual mode used
no fallback. All four strict checks passed. The rebuilt bytecode trial
matched expected.json. Reassembly with the development CLI gave identical
macOS x64 payloads to assembly with the published runtime.

Formatting, the all-feature CLI and bytecode runner build, and Cargo check
passed. The library passed 1,737 tests with nine marked ignored. This
exercise covers the Phase B contracts on the development build and the
actual pinned delivery runtime on each recipient. It does not assert that
other Cargo integration targets or other feature combinations were run.

## Target evidence

The [second recipient matrix](https://github.com/kujolang/kujo/actions/runs/51742340227)
at b67c45b3 adds [assembly rejection tests](../../scripts/orders-bundle/rejections.sh)
on Linux x64. Each row checks that the right platform runner executes.

| Target | Evidence | Result |
|---|---|---|
| Linux x64 | [Ubuntu 24.04](https://github.com/kujolang/kujo/actions/runs/51742340227/job/159955938172) | Passed, including offline delivery and rejected inputs |
| Linux arm64 | [Ubuntu 24.04 arm](https://github.com/kujolang/kujo/actions/runs/51742340227/job/159955937945) | Passed, including offline delivery |
| Windows x64 | [Windows](https://github.com/kujolang/kujo/actions/runs/51742340227/job/159955938301) | Passed with PowerShell |
| macOS x64 | [macOS 15 Intel](https://github.com/kujolang/kujo/actions/runs/51742340227/job/159955938458) | Passed on the hosted runner and locally |
| macOS arm64 | [macOS 26 Apple Silicon](https://github.com/kujolang/kujo/actions/runs/51742340227/job/159955938309) | Passed on the hosted runner |

The earlier macOS 15 arm64 job was cancelled while queued. The second
matrix completed all five jobs. Cross-assembly on Intel also reproduced
identical arm64 payloads and rejected local execution with exit 5.
