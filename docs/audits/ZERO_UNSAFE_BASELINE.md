# Kujo Rust source baseline

The dedicated worktree starts at `8cf4158f` on 2026-12-23. The working edits
to native search in the original checkout were left there. An unexpanded
Rust token walk and an independent line search agreed on 620 explicit blocks
across 704 tracked Rust files. The scan combines targets and configurations.

| Scope | Blocks |
| --- | ---: |
| Runtime | 51 |
| Unit tests | 67 |
| Integration tests | 41 |
| Checker snippets stored as Rust files | 5 |
| Benchmark probes | 78 |
| Examples | 3 |
| Historical drivers | 6 |
| Vendored pulp | 225 |
| Vendored rav1e | 144 |

The runtime also had 83 unsafe functions, two unsafe function types and one
unsafe external declaration. The older shell report counted matching lines
in a subset of directories. It is not the denominator for this migration.
Legacy symbol attributes such as `no_mangle` are counted separately by the new
scanner. Comments and input snippets are not executable code.

## Reproduction

Use a clean checkout of the baseline and run the inventory binary built
from this branch in that checkout. No dependency code needs to run to count
source tokens. For a quick independent check of the original single-line
forms, run `git grep -nE 'unsafe[[:space:]]*\{' 8cf4158f -- '*.rs'`.
That text search also finds comments and strings in newer revisions.

## Measurement setup

The host was x86_64 macOS on an Intel Core i7-9750H with rustc 1.96.0.
The baseline library, launcher and examples were built with
`CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=0 cargo build --release --locked --lib --bin kujo-run --examples`.
The release settings reduce build cost for these comparisons. They differ
from the shipping profile. Other builds shared the machine. Use repeated
alternating pairs and compare diagnostic output before interpreting timings.
The migration report records the checks performed. No clean-host or
cross-platform speed claim follows from local samples.
