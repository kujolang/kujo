# Native utility throughput | 2027-01-01

## Repository and baseline

Kujo (`kujolang/kujo`), branch `codex/runtime-foundations-tiny`.
Start `35e9714e4689299dc4a14aadf70581bcf0e2a2f0`.
Ending code `7892d3edf5e9af3e5f339b832b77370eb83eff73`.

This follow-up to the [runtime audit](runtime-foundations-hardening.md)
focuses on the newly installed utilities. The review followed dispatch,
file permissions, buffering, byte transforms, diff and output into the
CLI fixtures and matrix in `.github/workflows/runtime-foundations.yml`.
It excludes unrelated language internals, release packaging and changes
to the standalone Tiny Builds compiler. The previous code revision had
passed the full matrix. The starting commit added only its audit.
Local baseline formatting, isolated release compilation, unit test and
output checks passed before implementation. No baseline failures were
observed in these checks.

## Findings and changes

High confidence for all five findings. Evidence combines inspected
operations and output-verified release measurements. Paths are under
`src/tiny/`. Tests are in `tests/tiny_cli.rs`.

| ID | Priority | Area | Finding | Evidence | Action | Status |
|---|---|---|---|---|---|---|
| 1 | P1 | wc | Byte counts paid full UTF-8, word and display width cost | Byte count latency tracked default wc | In inspect.rs select counters once, count LF with existing memchr and process complete ASCII chunks directly. Keep the incremental decoder for partial and non-ASCII text. Test malformed input, Unicode splits and vertical tabs | Fixed |
| 2 | P1 | cat | Even -E scanned flags and called the writer for each ordinary byte | 16 MiB of unchanged text dominated work | In inspect.rs locate LF and write unchanged spans together. Test numbering, squeezing and control display across buffers and files | Fixed |
| 3 | P1 | cut | Byte mode visited every byte and emitted one call per selected byte | Sparse selections still scanned the full payload after reading | In fields.rs slice sorted ranges or gaps. Reuse the bounded record reader in mod.rs. Test adjacent ranges, complement, NUL, short and empty records | Fixed |
| 4 | P1 | uniq | Each input allocated a row and each new group copied a key | One million short records, 400000 groups | In order.rs alternate two reusable vectors and borrow keys by range. Test different field offsets, case folding, width and empty duplicate groups | Fixed |
| 5 | P1 | diff | Default comparisons rebuilt both inputs, then repeatedly compared long lines and retained all scores | Nine million comparisons with long shared prefixes | In compare.rs borrow unchanged inputs, index exact line values on the shorter side, retain one score row and pack deletion choices into bits. Test ties, normalization, deletion, brief output and the cell limit | Fixed |

## Performance and efficiency

Local macOS release builds used the same minimal Rust driver for the
utility modules before and after. It calls the real parser and dispatch
with buffered stdout, omitting workflow discovery and the top-level CLI.
Each sample includes process launch, reads and output capture. The
[benchmark](../../benchmarks/utility-comparison/throughput.mjs) checks
exit status, empty stderr and exact output on every run. The table uses
the final back-to-back comparison of those binaries, one warmup and five
measured runs each. Times are median milliseconds with min–max.
Earlier exploratory runs showed host-load variation, particularly on diff.

| Workload | Before | After | Speedup | Output bytes |
|---|---:|---:|---:|---:|
| wc -c | 110.4 (108.1–112.9) | 12.8 (10.4–13.3) | 8.6× | 14 |
| wc -l | 114.2 (112.8–117.1) | 13.3 (12.0–14.1) | 8.6× | 11 |
| wc default | 117.9 (115.5–118.3) | 30.5 (29.7–31.1) | 3.9× | 32 |
| cat -E | 320.5 (315.1–323.3) | 50.7 (49.5–56.4) | 6.3× | 16842752 |
| cut two ranges | 187.5 (186.0–201.1) | 23.9 (22.9–25.9) | 7.8× | 1179648 |
| uniq | 255.0 (251.5–279.3) | 81.2 (80.0–81.7) | 3.1× | 800000 |
| diff | 1486.3 (1354.9–1644.7) | 83.3 (79.1–84.9) | 17.8× | 6192018 |
| diff -q | 97.6 (93.3–101.6) | 23.8 (21.6–27.7) | 4.1× | 21 |

The first five workloads use a 16 MiB ASCII file. Uniq uses a million
short lines. Diff compares two sets of 3000 distinct lines with 1024
identical leading bytes per line. In a separate single run per binary
with stdout discarded, peak diff RSS fell from 59133952 to 11898880
bytes (80%). The driver grew from 2575112 to 2589248 bytes. Build
time, installed binary size and whole-CLI speedup were not measured.

## Safety and compatibility

- Both record APIs share the original 8 MiB payload check. File opens
  still pass through the same permission checks. Reading wc inputs
  preserves stream semantics and I/O failures. No metadata-only shortcuts.
- Diff checks the cell bound before indexing. Byte equality resolves hash
  collisions. Output order follows input indices and the original
  deletion-first tie rule, independent of hash order. Scores still take
  quadratic time in the unmatched dimensions. No persistent cache,
  new locks, workers, subprocesses or host effects were added to Kujo.
- No changes to public APIs, flags, exits, output formats, schemas,
  configuration, environment variables, release artifacts or package
  contracts are intended. No downstream migration is required. Cargo
  dependencies and lockfile are unchanged. Node built-ins are used only
  by the optional benchmark.
- Tool registration, agent prompts, retries and replay paths stay
  unchanged. Help still points to the [utility reference](../utilities/RUNTIME_TOOLS.md).
  The benchmark emits summary JSON lines and keeps generated payloads
  out of logs and handoffs. No model calls or token measurements apply.
- Regression coverage runs in the existing matrix. The benchmark is
  opt-in to avoid host-dependent CI timing failures. Change the fixture
  and exact output together for intentional behavior changes. Retain
  the older measurements with their original workload definition.
  No historical fixtures or compatibility modes were removed.

## Cross-repository follow-ups and remaining work

No sibling changes or open confirmed P0–P3 findings in this scope.
Claims about other input distributions, platform timings and startup
cost require more evidence. A persistent cache is unwarranted here.

## Verification receipt

Local commands passed. The temporary driver lives outside tracked source.
For repeat measurements on installed binaries, pass each release executable
to the checked-in benchmark as described in the utility reference.

```sh
cargo fmt --check
git diff --check 35e9714e..HEAD
bash target/hardening/run.sh base83
bash target/hardening/run.sh perf1
(cd target/hardening && cargo test --offline --release -q)
node benchmarks/utility-comparison/throughput.mjs target/hardening/base83
node benchmarks/utility-comparison/throughput.mjs target/hardening/perf1
(cd target/hardening && node parity.cjs)
```

The local driver uses `cargo build --offline --release -q`. The temporary
differential test compared status and both streams across 120 seeded
diff pairs with repeated lines and varied formatting flags. Direct probes
also matched for nine cat/wc and seven cut/uniq combinations.
From the driver directory, `/usr/bin/time -l ./base83 diff A B > /dev/null`
and `/usr/bin/time -l ./perf1 diff A B > /dev/null` both returned the
expected difference status 1. Full repository builds ran in CI.

Both the [starting matrix](https://github.com/kujolang/kujo/actions/runs/53098262148)
and the [ending code matrix](https://github.com/kujolang/kujo/actions/runs/53098868247)
passed all six jobs. The [artifact guard](https://github.com/kujolang/kujo/actions/runs/53098868209)
also passed. Linux x64 and arm64, macOS Intel and arm64, and Windows x64
passed the targeted command.

```sh
cargo test --locked --test runtime_foundations --test stdlib_reference_contract --test serious_scripting --test tiny_cli
```

Linux x64 passed the following checks with the workflow's pinned sibling
fixtures. VM and dual each passed 150 runnable fixtures with 11 skipped.
The final full suite reported 3622 passes excluding the targeted invocation.

```sh
cargo fmt --check
cargo check --locked
cargo run --locked -- test --runtime vm
cargo run --locked -- test --runtime dual
cargo test --locked --no-fail-fast
```

The standalone Tiny Builds job passed both commands.

```sh
bash benchmarks/tiny-builds/check-builds.sh
node benchmarks/tiny-builds/verify-results.mjs
```

The follow-up commit contains only this audit.
