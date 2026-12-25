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
