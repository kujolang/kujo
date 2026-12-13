# Native Find verification

The bounded implementation was reviewed independently in the feature worktree.
The review covered the shared ignore walker, its work-stealing queues, native
path fidelity, fd 10.5.2 behavior, and the runtime capability boundary.
The review led to preserving the public grep options type, draining accepted
parallel events at the visit limit, handling dangling links, and refusing
Windows batch files in argv-only execution. Cursor cancellation is attached to
the opening task. The follow-up qualification changed confined discovery to
hold a root descriptor and open each descendant directory without following links.

The [Software Factory team plan](evidence/factory-team-plan.json) selected
planning, implementation, test, architecture, and review roles. Its controller
marks this plan planning-only. Implementation, review, and executable
acceptance used the isolated Git worktree and the native Rust toolchain.
Factory's scoped change inspection ran PatchBrief, ChangeBucket, and Concord.
Its snapshot excludes oversized files and supplementary evidence. The
independent review covered the shared traversal files directly.

## Reproduce the gates

```sh
cargo fmt --check
cargo test --locked --no-default-features --features runtime-network,find-fd,search-rg \
  --test find_contracts --test search_cli_contracts --test search_native_contracts
python3 scripts/native_find_verify.py --fd /path/to/upstream/fd \
  --kujo target/debug/kujo --kujo-fd target/debug/fd --output /tmp/find-parity.json
spec validate docs/find/native-find.spec.yml --strict --json
kujo run /path/to/eval/main.kujo run docs/find/native-find.eval.json
kujo run /path/to/shipcheck/shipcheck.kujo gate --dir "$PWD" --format json
```

The differential fixture has independent expected behavior from the upstream
fd binary. Each case is checked with one and four workers through both
Kujo executables. It compares exit status, diagnostics, and a sorted multiset
of NUL-delimited bytes. Rust contracts cover resource limits, core filtering,
raw path round trips, failed permission reads where supported, symlink loops,
dangling links through the oracle, FIFO ignore files, oversized ignore rules,
and a generated comparison of serial and parallel traversal. The Eval suite
runs both executables and the confined workspace example through both
execution engines.

## Benchmark

Use the same pinned tree for the native, fd, bfd and platform find commands.
The harness verifies output before accepting timings, retains mismatches,
alternates comparator order, and saves wall time, per-process CPU time, peak
RSS, throughput, output hashes and binary sizes. Sorted workload timings
include the same external NUL-safe sorting pipeline for all comparators.
The traversal-only case visits the complete tree and selects no results.
An optional cold-cache command runs before each timed trial. Run it only
where the cache boundary and command effects are under your control.

```sh
cargo build --locked --release --features find-fd --bin kujo --bin fd
clang -O2 -dynamiclib -o /tmp/macos_allocations.dylib benchmarks/native-find/macos_allocations.c
python3 scripts/native_find_benchmark.py \
  --kujo target/release/kujo --kujo-fd target/release/fd \
  --fd /path/to/upstream/fd --bfd /path/to/blood/bfd \
  --corpus kujo "$PWD/src" --corpus monorepo /path/to/monorepo \
  --corpus linux-6.12 /path/to/linux-6.12 \
  --generate /path/to/new-million-entry-tree \
  --threads 1 8 --rounds 7 --output /tmp/native-find-benchmark.json
```

Add `--macos-allocations /tmp/macos_allocations.dylib` on macOS to capture
allocator request counts and requested bytes in separate untimed trials.
On Linux, use a profiler such as heaptrack with the same argv recorded in
the report. RSS includes allocations outside the interposed functions.

The published bfd 0.1.2 manifest has macOS arm64, Linux arm64 and x86-64,
and Windows x86-64 artifacts. Intel macOS has no published executable.
Supply a verified bfd binary on a supported host to rerun the same workloads.
The Linux kernel corpus is the
[Linux 6.12 source archive](https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.12.tar.xz).
See [fd 10.5.2](https://github.com/sharkdp/fd/releases/tag/v10.5.2) and the
[bfd 0.1.2 release manifest](https://blood-lang.org/releases/bfd/latest.json)
for the comparator downloads.

## Intel macOS benchmark results

The [matrix](evidence/benchmark-matrix-intel-macos.json) records two timed
warm-cache trials per comparator, workload, and thread count on macOS 26.6.2.
The corpora were Kujo source, a synthetic 60,000-file monorepo with ignored,
hidden and dependency directories, and the Linux 6.12 source archive.
The benchmark used an optimized isolated build of the same discovery and CLI
source and compared it with the published fd 10.5.2 and BSD find where their
semantics matched. Other builds were active on the host. Repeated local
measurements establish behavior on these workloads without a platform-wide
performance guarantee.

The isolated engine had lower median wall time in 48 of 54 fd comparisons.
The six losses were the serial Kujo-source regex case, the parallel
synthetic-monorepo regex case, serial Linux default and extension, and
parallel Linux default and all-file listing. Linux default at eight workers
took 570 ms for Kujo and 416 ms for fd. That row recorded 384,757 versus
532,079 allocation requests in untimed probes. The isolated Kujo executable
was 4,415,608 bytes and the upstream executable was 3,252,896 bytes.
The machine-readable report includes BSD find results, CPU and RSS samples,
startup, zero-output traversal, and full-output and sorted workloads.

The [million-file stress sample](evidence/benchmark-million-intel-macos.json)
used eight workers and one measured trial after output verification.
Both tools emitted 1,000,004 records with identical sorted hashes.
Kujo took 4.07 s with 3.47 MiB peak RSS. fd took 5.28 s with 8.12 MiB peak RSS.
The synthetic generator also creates ignore-rule files and a 65-level
directory chain. Cold-cache timing remains unmeasured.

During the initial Intel macOS run, the local Linux guest failed to start a benchmark container because its
container store returned an I/O error. The Intel macOS host cannot run any
published bfd 0.1.2 artifact. The shared engine and CLI passed an isolated
Windows x86-64 compile check. Windows runtime execution was outside that initial verification run.

The [Intel macOS verification record](evidence/verification-intel-macos.json)
binds the targeted build and test profile to the executed contract suites.
All 31 Rust contracts passed, including 23 grep regressions. Both native Find
executables matched the fd oracle in
[188 cases](evidence/fd-differential-intel-macos.json). Two isolated matcher
unit tests and all four Eval checks passed. Strict Spec validation passed.
[ShipCheck](evidence/shipcheck.json) returned zero errors and four warnings.
The full default-feature Cargo suite and other native runtime platforms
remain outside this verification run.

The repository-built optimized Intel macOS fd candidate passed
[94 additional differential checks](evidence/release-fd-parity-intel-macos.json)
and a [four-case benchmark smoke](evidence/release-fd-smoke-intel-macos.json).
The local archive pairs that executable with the verified debug Kujo runtime
and includes license notices and SHA-256 hashes. It is available at
`target/native-find-artifacts/native-find-intel-macos.tar.gz` in the feature worktree.
