# Rust source migration on December 23, 2026

**3 explicit blocks remain out of 620.** The [site ledger](evidence/zero-unsafe/sites.csv)
tracks every baseline block by file, line and column at `8cf4158f`, along with
the relevant commits for its file. Review priority estimates the consequence
of a mistake in that area. It does not establish a defect. Effort applies to
a group of related operations, from a local edit (S) to a harness rewrite (M),
a platform or dependency migration (L) or a new interface contract (XL).

| Source group | [Baseline](ZERO_UNSAFE_BASELINE.md) | Remaining | Change |
| --- | ---: | ---: | --- |
| Runtime | 51 | 3 | Borrow VM state, resolve frames after callbacks, use owned platform handles |
| Unit and integration tests | 108 | 0 | Use borrowed contexts, typed system APIs and allocator observers |
| Checker inputs | 5 | 0 | Pass positive and negative Rust snippets to the checker on stdin |
| Probes, examples and historical drivers | 87 | 0 | Use allocator counters, mapping queries and JIT invocation helpers |
| Vendored pulp and rav1e | 369 | 0 | Upgrade EXR, enable its parallel decoder directly and drop unused AV1 dependencies |

## Open work

| Ledger IDs | Current location | Contract to preserve | Review priority | Effort |
| --- | --- | --- | --- | --- |
| 121, 124 | src/jit.rs 369 | Convert and call a finalized normal entry with live metadata | High | XL |
| 122, 125 | src/jit.rs 392 | Convert and call a direct integer entry with live metadata | High | XL |
| 130, 190 | src/vm.rs 487 | Release the private module after all VM users finish | High | XL |

Three ledger rows marked consolidated share their current line with another
row. The JIT no longer stores callable pointers. Conversion occurs only at
the matching call, and the VM releases the module directly without an unsafe
forwarding function. These operations still run. Two local function pointer
types add two sites to the [token inventory](../generated/UNSAFE_INVENTORY.json).

The current Cranelift interface returns raw addresses and requires explicit
proof that nobody can still execute retired code. A replacement needs typed
entries tied to a live owner, both calling conventions and reliable page
reclamation. Simply dropping the release operation retains executable pages.

Keep native Cranelift enabled until an alternative passes parity and
[paired speed checks](ZERO_UNSAFE_PERFORMANCE.md). Include both ABIs,
script and loop entries, direct recursion, callback reentry, cancellation,
integer overflow, owned return values and VM page reclamation. A smaller
source count alone cannot establish equivalence.

## Windows publication

The Windows module now forbids unsafe code and uses the arcforge-platform-fs
0.1.0 publish and replace APIs. They accept the original open file and parent
directory and convert NT errors inside the dependency. Windows requires
Rust 1.100.1. Linux and macOS retain the Rust 1.89 minimum. The new API
rejects invalid Windows components including trailing periods or spaces
and names over 255 UTF-16 units. Windows CI covers creation, collision,
replacement and cleanup after the staging name has been reused.

## Rust integration

Rust integrations must migrate raw context constructors, helper pointers
and cache calls. See [native ownership](../NATIVE_OWNERSHIP.md#rust-jit-integration)
for borrowed arguments and the removal of unmangled helper names. Public invocation now
requires the originating compiler and rejects foreign entries before calling
generated code.

## Checks and scope

Run from the repository root.

```sh
cargo test --locked --manifest-path scripts/unsafe-inventory/Cargo.toml
cargo run --locked --manifest-path scripts/unsafe-inventory/Cargo.toml -- --check
bash scripts/generate_unsafe_inventory.sh --strict
cargo run --locked --manifest-path scripts/unsafe-inventory/Cargo.toml -- --zero
```

CI checks the reviewed positions and kinds. The last command fails today.
The scan tokenizes 596 tracked Rust files plus nonignored untracked Rust files,
including inactive targets and macro bodies. It excludes strings and comments
from the executable count. It cannot see expansions, build output or external
dependencies. At revision 9bee4901 a separate macOS x64 default Cargo metadata survey counted
28,503 explicit blocks across 10,231 source and build files from 533 registry
packages, including inactive paths. This is a source count across packages,
not a measurement of code linked or run.

Two token scans agree on three blocks. Twenty scanner, inventory, freshness,
gate and JIT checker tests passed. An isolated harness exercised both call
signatures and rejected foreign entries. Locked Cargo checks passed for
the library with and without JIT, all Rust test targets on the default
configuration, and both JIT examples. The checks used system OpenSSL,
one worker and disabled debug information. The Windows module including
its tests passed a separate x86_64-pc-windows-msvc type check with Rust
1.100.1. The Windows test still needs native execution.

At the earlier eight-block revision, isolated Unix lifecycle and file tests
and both codec builds passed targeted checks. The [integrated regression and performance runs](ZERO_UNSAFE_V111_VERIFICATION.md)
found seven distinct runtime regressions. All seven passed after the [VM and JIT port](ZERO_UNSAFE_PORT.md).
Changed Rust files pass formatting. Repository-wide checks previously
reproduced existing differences in search command, scan and walk files.
