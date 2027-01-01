# Runtime filesystem performance | 2027-01-01

## Repository and baseline

Kujo (`kujolang/kujo`) on `codex/runtime-foundations-tiny`.
Starting SHA `e4b57b7354dc1e84bdefd2645f1733d6cd29c349`.
Ending code SHA `a28ef7d9de594404f81062805347ae38a298f20f`.

This follow-up to the [filter audit](native-utility-filters.md) measured
the standard filesystem primitives used in local automation. The review
followed VM and interpreter dispatch, per-interpreter handles, capability
checks, the vendored globset matcher, trusted directory traversal and
watch state. CLI utilities, provider integrations, standalone compilers
and sibling repositories were outside the implementation scope.

The starting worktree was clean. Local formatting, a locked CLI build,
11 runtime foundation tests and four workload probes passed before edits.
Initial unpaired macOS development-build medians were 5284.6 ms for
repeated globs, 321.8 ms for listing, 675.4 ms for unchanged polling and
629.2 ms for changing polling. Build activity and host load varied.
The comparisons below reran both binaries together after compilation.

## Findings and changes

High confidence from implementation, exact result checks and paired
measurements. Paths below are relative to `src/interpreter/native_functions/`.

| ID | Priority | Area | Finding | Evidence | Action | Status |
|---|---|---|---|---|---|---|
| 1 | P1 | glob_match | Repeated calls rebuilt the same glob and compiled a matcher for each path | 1000 calls with alternating matching and nonmatching paths | Keep one successful matcher per interpreter in host.rs. In host/tree.rs reuse only on an exact pattern match | Fixed |
| 2 | P1 | tree_list | Listing built a timestamped map despite returning only paths | Each of 4128 entries required full metadata and ordered insertion | In host/tree.rs use directory entry types for listing. Sort siblings once and traverse iteratively in component order | Fixed |
| 3 | P1 | watch_poll | Each snapshot pair triggered repeated map lookups, duplicate changes and a final sort | Both key sets were visited even for identical snapshots | Build ordered vectors with entry metadata and compare them in one linear merge. Emit each changed path once | Fixed |

The shared traversal still collects a complete snapshot before tree_copy
creates the destination. Tests in `tests/runtime_foundations.rs` cover
pattern changes, invalid patterns, directory names that prefix siblings,
nested listing and copying, additions, deletions, content length changes,
file-to-directory changes and empty follow-up polls in both engines.
A Unix unit test checks that link rejection leaves the previous successful
watch snapshot available for the next poll.

## Performance and efficiency

The [benchmark](../../benchmarks/runtime-fs/measure.mjs) runs the actual
Kujo CLI in VM mode. Each case checks exit status, stdout, stderr and
in-script assertions. It alternates executable order, discards one warmup
per executable and reports five timed runs. These are medians in
milliseconds with min–max on one macOS host, including startup. Both
binaries used Cargo's unoptimized dev profile with debug symbols and
incremental builds disabled.

| Workload | Before | After | Speedup |
|---|---:|---:|---:|
| 1000 calls with one glob | 3792.0 (3736.9–4112.6) | 90.8 (90.2–95.7) | 41.76× |
| Six listings of 4128 entries | 279.2 (276.6–282.4) | 115.0 (112.9–117.2) | 2.43× |
| Start and six unchanged polls | 483.7 (475.8–510.9) | 237.2 (232.4–240.4) | 2.04× |
| Start and six polls alternating create/delete | 514.0 (501.8–522.1) | 258.0 (252.2–262.0) | 1.99× |

A separate local optimized driver exercised the same tree handler with
minimal host and value scaffolding. It checked all 4128 listed names,
match results and deltas. Five post-warmup medians for six listings
were 291.473 and 73.083 ms. Six unchanged polls with an existing handle
took 396.946 and 167.549 ms. These supplemental figures exclude CLI
startup, VM execution and watch creation. They do not predict installed
release performance.

The dev executable grew from 130950688 to 130951800 bytes. The tradeoff
for repeated globs is one optional boxed matcher per interpreter. Pattern
length stays capped at 4096 bytes. Replacement occurs after successful
compilation and dropping the interpreter releases the matcher. Failed
compilations, paths and match results are never cached. Polling still
scans the tree each time. Peak RSS and comparable clean build time
were not measured.

## Safety and compatibility

- The trusted, stable-tree requirement remains. Directory entry types
  and non-following metadata reject detected links and special entries.
  Listing no longer requests unused modification times. This can allow
  listing on filesystems that expose types without usable timestamps.
  Copies and watches still require metadata. No filesystem cache, new
  worker, lock or shared global state was introduced.
- The 128-level, 32768-entry and 8 MiB traversal budget checks apply
  before queuing entries. Sorted siblings are pushed in reverse order
  for parent-first traversal. The merge preserves native path ordering.
  Watch state advances only on a successful scan.
- No signature, CLI syntax, exit, schema, file format, configuration,
  environment, dependency or release changes. No downstream migration
  required. Existing process and filesystem capability boundaries remain.
- The [standard library reference](../STANDARD_LIBRARY.md) explains the
  matcher lifecycle and measurement command. Benchmark output is one
  JSON record per case and build. Temporary fixture data stays local.
  No changes to AI tool registration, schema size, model calls, retries,
  replay or prompt context. No token measurements apply.
- Existing CI runs the behavioral checks. Timing is opt-in to avoid
  host-sensitive failures. Keep expected paths and workload definitions
  together when intentionally changing fixtures. The old per-entry map
  and redundant sorting were removed. No compatibility surface was retired.

## Cross-repository follow-ups and remaining work

No sibling changes required. No confirmed outstanding P0–P3 items in
this scope. Additional measurements would be needed for other filesystems,
frequently alternating patterns or installed release timings. A larger
matcher cache lacks supporting workload evidence.

## Verification receipt

Local commands passed with `CARGO_PROFILE_DEV_DEBUG=0` and
`CARGO_INCREMENTAL=0`. The integration test ran before and after
with 11 and 13 passes respectively. The CLI binaries were saved under
the ignored target directory for comparison.

```sh
cargo fmt --check
cargo build --locked --bin kujo
cargo test --locked --test runtime_foundations
cargo test --locked --lib failed_scan_preserves_last_successful_watch
node target/fs-pass/measure.mjs target/fs-pass/before
node benchmarks/runtime-fs/measure.mjs target/fs-pass/before target/fs-pass/after
git diff --check e4b57b73..HEAD
```

The first invocation used the same harness before it was tracked.
Supplemental local driver commands in `target/fs-pass` were
`bash build.sh old`, `bash build.sh new`, `./old` and `./new`.
They used `cargo build --release --offline -q` with the repository's
vendored globset and regex-syntax. Existing vendored dependency warnings
were left unchanged.

Both the [starting matrix](https://github.com/kujolang/kujo/actions/runs/53106889029)
and [ending code matrix](https://github.com/kujolang/kujo/actions/runs/53108264045)
passed all six jobs. The [artifact guard](https://github.com/kujolang/kujo/actions/runs/53108263985)
passed. Linux x64 and arm64, macOS Intel and arm64, and Windows x64
passed the targeted suite.

```sh
cargo test --locked --test runtime_foundations --test stdlib_reference_contract --test serious_scripting --test tiny_cli
```

Linux x64 passed the following additional checks with the pinned sibling
fixtures. VM and dual each passed 150 runnable fixtures with 11 skips.
The full suite reported 3631 passes excluding the targeted command.

```sh
cargo fmt --check
cargo check --locked
cargo run --locked -- test --runtime vm
cargo run --locked -- test --runtime dual
cargo test --locked --no-fail-fast
```

The separate Tiny Builds job passed both commands.

```sh
bash benchmarks/tiny-builds/check-builds.sh
node benchmarks/tiny-builds/verify-results.mjs
```

The follow-up commit contains only this audit.
