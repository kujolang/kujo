# Rust source migration on December 23, 2026

**8 explicit blocks remain out of 620.** The [site ledger](evidence/zero-unsafe/sites.csv)
tracks every baseline block by file, line and column at `8cf4158f`, along with
the relevant commits for its file. Review priority estimates the consequence
of a mistake in that area. It does not establish a defect. Effort applies to
a group of related operations, from a local edit (S) to a harness rewrite (M),
a platform or dependency migration (L) or a new interface contract (XL).

| Source group | [Baseline](ZERO_UNSAFE_BASELINE.md) | Remaining | Change |
| --- | ---: | ---: | --- |
| Runtime | 51 | 8 | Borrow VM state, resolve frames after callbacks, use owned platform handles |
| Unit and integration tests | 108 | 0 | Use borrowed contexts, typed system APIs and allocator observers |
| Checker inputs | 5 | 0 | Pass positive and negative Rust snippets to the checker on stdin |
| Probes, examples and historical drivers | 87 | 0 | Use allocator counters, mapping queries and JIT invocation helpers |
| Vendored pulp and rav1e | 369 | 0 | Upgrade EXR, enable its parallel decoder directly and drop unused AV1 dependencies |

## Open work

| Ledger IDs | Current location | Contract to preserve | Review priority | Effort |
| --- | --- | --- | --- | --- |
| 121–122 | src/jit.rs 61, 69 | Convert finalized Cranelift addresses to the correct ABI for each entry | High | XL |
| 124–125 | src/jit.rs 315, 340 | Call generated code while its context, literals and compiler remain live | High | XL |
| 130, 190 | src/jit.rs 9220 and src/vm.rs 433 | Retire private code only after all VM users finish | High | XL |
| 92, 89 | src/interpreter/native_functions/confined_write_windows.rs 46, 65 | Rename the original open file into an open directory and preserve NT errors | High | XL |

The two function pointer types and one release function declaration add three
more sites to the [token inventory](../generated/UNSAFE_INVENTORY.json).
The current Cranelift interface returns raw addresses and requires explicit
proof that nobody can still execute retired code. A replacement needs typed
entries tied to a live owner, both calling conventions and reliable page
reclamation. Simply dropping the release operation retains executable pages.
Windows needs a safe API for both original handles. Reopening the source by
name could publish a different object. No such replacement was verified here.

Rust integrations must migrate raw context constructors, helper pointers
and cache calls. See [native ownership](../NATIVE_OWNERSHIP.md#rust-jit-integration)
for borrowed arguments and the removal of unmangled helper names. The public
callers still have to respect compiler lifetimes.

## Checks and scope

Run from the repository root.

```sh
cargo test --locked --manifest-path scripts/unsafe-inventory/Cargo.toml
cargo run --locked --manifest-path scripts/unsafe-inventory/Cargo.toml -- --check
bash scripts/generate_unsafe_inventory.sh --strict
cargo run --locked --manifest-path scripts/unsafe-inventory/Cargo.toml -- --zero
```

CI checks the reviewed positions and kinds. The last command fails today.
The scan tokenizes 559 tracked Rust files plus nonignored untracked Rust files,
including inactive targets and macro bodies. It excludes strings and comments
from the executable count. It cannot see expansions, build output or external
dependencies. A separate macOS x64 default Cargo metadata survey counted
28,503 explicit blocks across 10,231 source and build files from 533 registry
packages, including inactive paths. This is a source count across packages,
not a measurement of code linked or run.

Two source counts agreed on the eight blocks. Scanner, inventory, freshness,
gate and JIT checker tests passed. Rust metadata checks covered the integrated
library, JIT tests, the JIT-disabled library, affected callers and standalone
Windows modules. Isolated Unix lifecycle and file tests and both codec builds
passed targeted checks. Full runtime execution, Windows execution and
[paired performance checks](ZERO_UNSAFE_PERFORMANCE.md) remain pending.
Repository formatting checks reproduce existing differences in search
command, scan and walk files at the baseline.
