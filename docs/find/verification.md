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

The ordinary Linux qualification baseline is `7eb4ba04`. Its historical
feature set (`--no-default-features --features runtime-network,find-fd`)
won 52 of 160 strict Blood comparisons. A separate release-feature run
uses the default Kujo release features with the optional `find-fd` target
enabled. Both builds use the repository's ordinary Cargo release profile.
The workflow rebuilds the candidate and the same baseline revision on
the same host with the same features. It records the features and hashes
the exact executables. The strict acceptance score comes from the
ordinary executables. The layout trials below are diagnostic evidence.

The ordinary workflow also runs a separate `std.find` workload through
the VM and interpreter. Each executable collects and serializes 2,048
entries with metadata. The workflow alternates seven trials per baseline
and candidate, checks full JSON output byte for byte, and stores the raw
wall time, CPU time and memory samples. This measures language result
construction and serialization independently of the CLI's Blood gate.

The startup work also targets runtime data in the ordinary executable.
Time-zone formatting reads the same bundled IANA release and parses a
zone when first requested. The parsed-zone cache is bounded by the bundled
name list. An isolated Intel macOS release probe compared 5,980 offsets
against the pre-parsed database and matched every one. The probe executable
was 748,976 bytes with raw rules versus 834,624 bytes with pre-parsed
rules. This component measurement has no weight in the Linux speed gate.

The builtin registry keeps its 476 names in one string with a compact
length table. An isolated comparison preserved every name in its original
order. On Intel macOS, rebuilding the membership set 10,000 times took a
median 94.106 ms versus 104.908 ms in eleven paired component trials. The
probe executable was 12,288 bytes smaller. The runtime builds that set on
first use and reuses it. This diagnostic has no weight in the Linux gate.

The ordinary build also exercises the ASCII suffix-class matcher with the
regex engine as an oracle. Unicode class behavior and malformed byte
boundaries are retained by the shared matcher used by both executables.
The earlier launcher layout reports for that source change stay in the
trial history below.

Use the same pinned tree for the native, fd, bfd and platform find commands.
The ordinary release qualification measures the kernel 6.12 release archive
and the Kubernetes v1.32.0 Git checkout in warm and cold runs. The workflow
pins the kernel archive checksum and the Kubernetes commit.
The harness verifies output before accepting timings, retains mismatches,
alternates comparator order, and saves wall time, per-process CPU time, peak
RSS, throughput, output hashes and binary sizes. Use `--baseline-kujo`
and `--baseline-kujo-fd` to compare a previous revision with the same
build profile, host, inputs and timing rounds. Sorted workload timings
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

The Blood acceptance gate checks each scenario and each Kujo executable.
It requires equivalent verified output and a strictly lower median wall
time than the pinned bfd. Ties and missing results fail the gate.
Qualification also requires every scenario in the warm, cold, and
million-entry reports.

```sh
python3 scripts/native_find_performance_gate.py --require-qualification-matrix \
  qualification/linux-{warm,cold,million-warm}.json
```

Linux qualification measures the child with a small static launcher. This
keeps the Python driver's resident memory out of child peak RSS and starts
the clock inside the launcher before it spawns the search. Reports identify
which launcher produced the data. Earlier reports used Python's subprocess
launcher, so their wall times and RSS should be compared within their own
runs. To reproduce the Linux launcher, build it and pass its path to
`native_find_benchmark.py --linux-measure`.

```sh
cc -O2 -Wall -Wextra -Werror -static \
  -o /tmp/native-find-linux-measure benchmarks/native-find/linux_measure.c
```

The native Find qualification workflow uploads the full reports even when
the performance gate fails. The Linux static PIE experiment evaluates the
same executables built with a statically linked C runtime and packed relative
relocations. Its Ubuntu 22.04 smoke uses the Linux release floor. Compare
the experimental results with the default link configuration before
changing the release build.

The single-file Linux bundle experiment links both native search commands
into a small launcher and appends the runtime as an ELF shared object.
The launcher runs ordinary Find arguments directly. Full argument parsing
and non-search Kujo commands load a sealed embedded object when needed.
Standalone fd has its own smaller bundled fallback. The launcher opens its
running inode via `/proc/self/exe`. The workflow
builds in a disposable checkout, compares runtime output to the monolithic
binary, and records the warm cost of loading the runtime for `kujo run
--help`. It archives both candidate and baseline binaries by checksum
alongside the warm and cold Find measurements. This layout depends on
Linux procfs and executable memfds and is an experimental build.
The packed launcher option also uses the GNU unwind archive and
`DT_RELR`, which requires a supporting loader such as glibc 2.36 or later.
The regular deferred launcher remains available for comparison.

For short ASCII extension lists, Find matches suffixes directly, including
Unicode simple folds and the fd requirement for a Unicode character other
than a newline before the dot. A bounded suffix matcher also lowers simple
end-anchored regexes. The full regex engine handles other patterns. The
differential fixture exercises newline and malformed UTF-8 stem boundaries.
When the shared Linux walker can decide ignore policy from the basename
alone, plain output writes the directory prefix and basename together
without building a temporary path. Metadata and structured callers can
still receive complete paths.

Add `--macos-allocations /tmp/macos_allocations.dylib` on macOS to capture
allocator request counts and requested bytes in separate untimed trials.
On glibc Linux, build the untimed allocation probe with
`cc -O2 -fPIC -shared -o /tmp/linux-allocations.so benchmarks/native-find/linux_allocations.c`
and pass `--linux-allocations /tmp/linux-allocations.so`. Hosted warm qualification
runs this probe. It counts calls and bytes requested through the interposed
`malloc`, `calloc`, and `realloc` symbols, including dependency calls that use them.
Reports flag allocation probe errors independently of measured runs. RSS also
includes memory outside these allocator calls.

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
directory chain. The Intel macOS sample used warm caches.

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

## Descriptor-relative and hosted qualification

Confined traversal holds the caller's directory capability across iteration.
The race contracts replace a child after discovery reports it and before
descent, using a symbolic link on Unix and a junction on Windows. They
check that traversal skips the replacement target. The Unix anchor test
renames the held directory, installs a replacement at its former path,
and verifies that results and metadata come from the held directory.
A third contract exercises confined exclusions, extensions, size, and metadata.

[GitHub Actions run 49130662034](https://github.com/kujolang/kujo/actions/runs/49130662034)
passed 8 runtime contracts on Windows Server 2022 x64 and 11 on Ubuntu
24.04 x64. The Windows run exercised the CLI and embedded API in both
execution modes, including the junction replacement race. The first
Windows attempt stopped during AWS-LC compilation because the runner lacked
NASM. The successful run installed checksum-pinned NASM 2.16.03.
[Windows test output](evidence/qualification/windows-runtime.txt) ·
[Linux test output](evidence/qualification/linux-runtime.txt) ·
[Run provenance](evidence/qualification/hosted-run.json)

The hosted Ubuntu run built both Kujo executables in the locked release
profile and compared them with fd 10.5.2, Blood bfd 0.1.2 for baseline Linux
x86-64, and GNU find 4.9.0 on equivalent workloads. The [warm](evidence/qualification/linux-warm.json)
and [cold](evidence/qualification/linux-cold.json) reports each contain 32
verified scenarios and three timed samples per comparator across Kujo
source and a synthetic 30,000-file tree. The cold run flushed writes and
dropped the guest's page, dentry, and inode caches before each timed trial.
[Linux kernel cache documentation](https://docs.kernel.org/admin-guide/sysctl/vm.html#drop-caches)

Blood bfd had lower median wall time than `kujo find` in all 64 scenarios
and lower median wall time than Kujo's standalone fd in 62. The table
shows the full synthetic file listing at eight workers. All four
executables emitted the same set of NUL-delimited paths for that case.

| Executable | Warm median | Cold median |
| --- | ---: | ---: |
| `kujo find` | 10.38 ms | 31.84 ms |
| Kujo `fd` | 9.14 ms | 24.81 ms |
| Upstream fd | 10.32 ms | 28.83 ms |
| Blood bfd | 4.73 ms | 19.09 ms |

## Native Find performance follow-up

Plain output from streaming traversal is rendered into bounded chunks per worker. The shared writer receives only complete records. Structured output,
command execution, confined traversal and searches with explicit limits use
the existing discovery interface. Quiet searches without diagnostic output use
one worker and stop on the first match within the configured depth.

The Linux streaming walker reads native directory records through rustix and
uses recorded types when available. An unknown type still requires a metadata
lookup. The Linux leaf prefilter rejects unmatched basenames before building
a full path. The plain CLI returns each processed leaf's path storage to
the walker for reuse. Directories and followed links go through the normal
traversal. Linux serial searches with ordinary traversal options stream
through the same walker. At the streaming depth boundary, they continue
through the existing serial iterator with inherited ignore rules and full
depth. A dedicated CLI test checks ignored entries and depth filters across
this boundary. Descriptor-relative confinement keeps its existing contract.

[Hosted qualification run 49138770844](https://github.com/kujolang/kujo/actions/runs/49138770844)
built both executables from `1c47c94e` and the previous qualification
revision `7d1dcf87` on the same Ubuntu 24.04 x64 runner with Rust 1.96.0
and the same release profile. Each result is the median of three timed
trials. All listing outputs matched fd 10.5.2 before timing. Blood bfd
0.1.2 and GNU find used equivalent options where supported. Cold trials
used the [recorded cache reset](evidence/performance/cold-filesystem-cache.sh)
before each measured command.

| Search matrix | `kujo find` faster than previous Kujo | `kujo find` faster than Blood bfd |
| --- | ---: | ---: |
| [Warm source and 30,000-file tree](evidence/performance/linux-warm.json) | 28 of 32 | 1 of 32 |
| [Cold source and 30,000-file tree](evidence/performance/linux-cold.json) | 29 of 32 | 0 of 32 |
| [Warm million-file tree](evidence/performance/linux-million-warm.json) | 7 of 8 | 3 of 8 |

| Million-file workload | Workers | Previous Kujo | `kujo find` | Blood bfd |
| --- | ---: | ---: | ---: | ---: |
| Complete listing | 8 | 345.30 ms | 149.03 ms | 150.58 ms |
| Traversal and matching without results | 8 | 199.66 ms | 118.26 ms | 139.82 ms |
| Traversal and matching without results | 1 | 474.25 ms | 302.70 ms | 349.13 ms |

Blood still leads most smaller workloads and the cold search matrix.
On the source corpus, `kujo find --version` took 22.21 ms from
cold caches and `bfd --version` took 7.78 ms. Startup trials are reported separately
from the search totals. The [machine-readable summary](evidence/performance/performance-summary.json)
and full reports retain all losses, command lines, output hashes, wall and
CPU samples, peak RSS and binary sizes.

Linux passed 14 Find contracts and 23 grep contracts. Windows passed
10 Find contracts. These runs preserved descriptor-relative directory
replacement handling. An isolated Linux build of the final engine passed
94 fd differential cases. The local macOS tests and Eval report capture
additional checks run during the tuning pass.
[Linux contracts](evidence/performance/linux-runtime.txt) ·
[Windows contracts](evidence/performance/windows-runtime.txt) ·
[Linux fd differential](evidence/performance/linux-isolated-fd-parity.json) ·
[macOS contracts](evidence/performance/macos-contracts.txt) ·
[Eval](evidence/performance/eval.txt)

### Linux startup profiling

The [normal Linux profile](https://github.com/kujolang/kujo/actions/runs/49143164655)
reported 71,626 relative relocations for the full `kujo` executable,
11,341 for Kujo's standalone `fd`, and 1,205 for Blood bfd 0.1.2. The
recorded cold version trial incurred 29, 13, and 17 major page faults,
respectively. These are diagnostic probes outside the timed benchmark.
[Loader and page-fault logs](evidence/blood-parity/dynamic-startup)

In the [static PIE experiment](https://github.com/kujolang/kujo/actions/runs/49144311211),
the full runtime retained position-independent loading and its packed
relative relocation table occupied 22,288 bytes. On the source corpus,
cold `kujo find --version` fell from 24.55 ms to 19.08 ms in the same
runner job. Blood bfd took 9.93 ms. Cold first-match search took 31.46 ms
for the static full CLI and 11.46 ms for bfd. The two static executables
won 28 of 72 warm comparisons, 2 of 72 cold comparisons, and 7 of 16
million-file comparisons against bfd. All 188 fd differential cases passed.
Ubuntu 22.04 ran both commands and the confined workspace example through
the VM and interpreter. The experiment did not meet the complete speed gate.
[Static PIE reports and Ubuntu 22.04 smoke](evidence/blood-parity/static-pie)

The resolver for dynamic packed relative relocations was added in glibc
2.36. The experiment links its own C runtime. Current Linux release
qualification includes Ubuntu 22.04.
[glibc 2.36 release notes](https://sourceware.org/pipermail/glibc-cvs/2022q3/079946.html)

### Strict Blood comparison after the second tuning pass

The [qualification run for 67955d73](https://github.com/kujolang/kujo/actions/runs/49146892508)
compared both default-link Kujo executables and the same-host baseline
against Blood bfd 0.1.2. All benchmark outputs passed the fd oracle.
The new gate rejected the candidate at 24 of 160 strict wins.

| Matrix | Combined Kujo wins against bfd | Total comparisons |
| --- | ---: | ---: |
| Warm source and 30,000 files, including startup | 8 | 72 |
| Cold source and 30,000 files, including startup | 6 | 72 |
| Warm million-file workloads | 10 | 16 |

At one million entries with eight workers, `kujo find` completed the
extension workload in 96.11 ms, down from 118.30 ms for the previous
Kujo revision. Blood bfd took 102.24 ms. The root comparisons keep the
same output modes, flags, test fixtures, and sandbox boundaries.

The production build uses bounded directory-record staging when it can
replace separate ignore-file probes, reuses per-worker storage, and reads
file-size filters relative to the opened parent directory. ASCII extension
matching preserves Unicode folding through the existing matcher. Ordinary
argument forms use the same token reader as native grep. The canonical
parser remains responsible for help, diagnostics, and the wider option
surface.

Linux passed 16 Find and 23 grep contracts. Windows passed 11 Find
contracts. The isolated Linux engine passed 94 fd differential cases
and 10 unit tests, including the parser comparison over generated argv.
[Qualification reports, output hashes, and gate results](evidence/blood-parity/qualification)

### Deferred-runtime Linux bundle trial

The [bundle trial](https://github.com/kujolang/kujo/actions/runs/49156171237)
at `c8497725` exercised the single-file launcher and the unchanged standalone
fd build. Both native commands passed 188 upstream fd comparisons together.
The bundled Kujo passed native grep smoke and produced byte-identical Find
workspace examples in the VM and interpreter. The [raw reports and runtime
hashes](evidence/blood-parity/bundled-linux/summary.json) accompany the trial.

Both executables together beat Blood in 30 of 72 warm comparisons, 6 of 72
cold comparisons, and 12 of 16 million-entry comparisons. The bundle improved
every warm and cold scenario against the monolithic Kujo built on the same
runner. For one-worker source-tree cold startup, it took 6.75 ms versus
12.37 ms for monolithic Kujo and 5.83 ms for Blood. The bundle was 35.45 MB,
compared with 30.11 MB for monolithic Kujo. The strict Blood gate failed.

### Local post-link layout trial

A standalone Linux x64 probe passed 96 fd comparisons after LLVM BOLT
reordered its hot blocks and functions. Both layouts won 11 of 18 warm
rows against the same native baseline. Separate and compact text layouts
won 6 and 5 rows against Blood, respectively. Separate text grew the
binary from 3.63 MB to 8.69 MB. Reusing the original text reduced that to
4.00 MB. Both layouts took longer than Blood on both startup rows. Neither
layout was selected for the release candidate. The [local report](evidence/blood-parity/local-layout-summary.json)
includes matched output, timings and peak RSS. This local guest was used
for warm trials.

To repeat, retain symbols and link the probe with `--emit-relocs` and
`--no-relax`. The trial used LLVM BOLT 21 instrumentation on the probe's
`src` and `vendor` trees with ordinary listing, extension, regex, size,
quiet, and version commands. Merge the per-process profiles and apply
`-reorder-blocks=ext-tsp -reorder-functions=cdsort -split-functions`.
For the compact variant also apply
`-use-old-text -no-huge-pages -align-text=64`. Strip the final executables
and check fd parity before timing. The separate Linux launcher smoke
verified correct output, propagated a child's failure status, and returned
distinct peak RSS measurements for the comparator executables.

### Shared-streaming Linux qualification

The [standard Linux and Windows qualification](https://github.com/kujolang/kujo/actions/runs/49157850205)
at `145ac9f5` passed 16 Linux Find, 23 Linux grep, and 11 Windows Find
runtime tests. Both native binaries beat Blood on all 16 million-entry
warm comparisons. At eight workers, the full million-entry output took
102.34 ms with `kujo find`, 101.39 ms with Kujo's `fd`, and 112.56 ms
with Blood bfd. The smaller corpora yielded 17 of 72 warm wins and 5 of
72 cold wins, so the strict full gate failed. [Raw qualification reports](evidence/blood-parity/streamed-leaves/summary.json)
include both wins and losses.

### Deferred argument parsing qualification

The [second bundle trial](https://github.com/kujolang/kujo/actions/runs/49160066939)
at `036a4703` checked both single-file bundles with the static Linux
measurement launcher. It passed all 192 fd differential comparisons,
matched both monolithic help screens, and produced identical VM and
interpreter workspace results. Together the bundles won 52 of 72 warm
rows, 18 of 72 cold rows, and all 16 million-entry rows against Blood.
The full gate failed. Small source-tree default searches and cold
first-match searches were among the remaining losses. [Raw reports and
verification hashes](evidence/blood-parity/deferred-cli/summary.json)
include the timed samples and output fingerprints.

Single-root CLI scans skip parent Git rules outside the nearest repository.
Ordinary parent ignore files continue to apply. When the caller requests
ignore diagnostics, the full parent loading path remains available.
An isolated Linux probe passed 96 fd comparisons and nested-repository
parity after this change. On a small repository search with an explicit
worker count, `strace` recorded 26 file-opening and metadata syscalls
after the change versus 52 before it. The probe also removed the startup
read of `/proc/self/cgroup` for this query.

### Packed launchers on Linux x64

The [packed bundle trial](https://github.com/kujolang/kujo/actions/runs/49161431679)
at `04c5ca68` passed 192 fd comparisons and the bundled VM, interpreter,
and native grep smoke checks. It improved the strict gate to 108 of 160
wins. Both bundles won all eight cold startup comparisons. The remaining
losses included the packed `kujo` first-match cases, default small-tree
searches, and both eight-worker million-entry full-listing comparisons.
The experiment's warm `kujo run --help` median was 14.73 ms compared with
1.67 ms for monolithic Kujo. The packed layout remains experimental.
[Raw reports, binary checksums and runtime hashes](evidence/blood-parity/packed-launchers/summary.json)
accompany the trial.

### Parent-rule qualification on hosted Linux and Windows

The [packed parent-rule trial](https://github.com/kujolang/kujo/actions/runs/49162875272)
at `5c4fe162` won 111 of 160 output-verified comparisons against Blood
bfd. Both launchers beat bfd in all 16 million-entry comparisons. They won
59 of 72 warm and 36 of 72 cold comparisons. The packed Kujo warm
`run --help` median was 13.24 ms, compared with 1.70 ms for ordinary Kujo.
The [repeat run](https://github.com/kujolang/kujo/actions/runs/49163301661)
at `d9103db0` won 104 of 160, including all 16 million-entry comparisons,
62 of 72 warm comparisons and 26 of 72 cold comparisons. Both runs passed
192 fd differential comparisons and the runtime smoke checks. Compare
medians within a report because the hosted runners differ. The raw matrices,
failure rows, and binary checksums are recorded for the
[first run](evidence/blood-parity/packed-parent-rules/summary.json) and
[repeat run](evidence/blood-parity/packed-parent-rules-replication/summary.json).

The [ordinary release-profile run](https://github.com/kujolang/kujo/actions/runs/49162847842)
at `d928c01b` passed 18 Find and 23 grep contracts on Linux and 13 Find
contracts on Windows. Both hosts passed the directory-replacement test,
and Linux passed the open-anchor rename test. The ordinary binaries lost
123 of 160 Blood comparisons. See the [Linux](evidence/blood-parity/parent-rules-runtime/linux-runtime.txt)
and [Windows](evidence/blood-parity/parent-rules-runtime/windows-runtime.txt)
test transcripts and the [strict gate](evidence/blood-parity/parent-rules-runtime/unbundled-performance-gate.txt).

### Matcher pools and monolithic packing

The [explicit matcher-pool trial](https://github.com/kujolang/kujo/actions/runs/49165097229)
at `a6a20a79` raised the best bundled result to 116 of 160 output-verified
wins against Blood bfd. Both binaries won every million-entry comparison.
The small matrices recorded 65 of 72 warm and 35 of 72 cold wins. Default
ignore-aware searches remained the largest warm loss. The
[report](evidence/blood-parity/packed-regex-pools/summary.json) includes
all rows and 192 passing fd comparisons.

The [packed monolithic trial](https://github.com/kujolang/kujo/actions/runs/49165433402)
at `702ae2a1` kept the entire runtime linked into each executable.
It won 62 of 160 comparisons against Blood bfd, including 16 of 16
million-entry comparisons. Monolithic packing kept warm `kujo run --help`
within 0.01 ms of the ordinary build and reduced `kujo` from 30.10 MB to
28.44 MB. The [raw reports](evidence/blood-parity/packed-monolithic/summary.json)
include the losses and 192 passing fd comparisons.

### Linux kernel and Kubernetes source trees

The [real-tree job](https://github.com/kujolang/kujo/actions/runs/49163301661)
at `d9103db0` tested the same packed binaries on Linux 6.12 and
Kubernetes v1.32.0 on a separate Linux x64 host. All search outputs
matched upstream fd and Blood bfd. Kujo won 62 of 72 warm and 39 of 72 cold
comparisons. Default ignore-aware traversal lost on both trees in the
warm run. Cold first match, metadata and other workload losses are retained
in the [real-tree matrices](evidence/blood-parity/real-source-trees/summary.json).

### Find-first single-file launcher

The [Find-first packed trial](https://github.com/kujolang/kujo/actions/runs/49166233256)
at `cca3298b` moved native grep into the embedded Kujo runtime alongside
the general CLI. It won 131 of 160 comparisons against Blood bfd, including
64 of 72 warm, 51 of 72 cold and all 16 million-entry comparisons. The
experiment passed 192 fd differential comparisons and preserved native
grep output and exit statuses. Warm grep took 11.91 ms with the experimental
launcher and 2.55 ms with ordinary Kujo. The ordinary release keeps its
existing packaging. The [raw measurements](evidence/blood-parity/packed-find-first/summary.json)
include the remaining default and cold metadata losses.

The [ignore-storage repeat](https://github.com/kujolang/kujo/actions/runs/49167369702)
won 130 of 160 comparisons. Its 54 of 72 cold wins were the best of these
trials. It won 14 of 16 million-entry comparisons and lost both eight-worker
full listings by 3.34–4.89 ms. Native fd passed all 192 differential comparisons.
See the [repeat report](evidence/blood-parity/packed-ignore-storage/summary.json).

The [ordinary fortified qualification](https://github.com/kujolang/kujo/actions/runs/49167991356)
passed 18 Linux Find, 23 Linux grep and 13 Windows Find contracts. It ran
the directory-replacement test on both hosts and the open-anchor rename
test on Linux. The ordinary build won 37 of 160 Blood comparisons on this
runner. In its separate one-worker warm source default allocation probe,
`kujo find` requested 784,735 bytes across 4,376 glibc calls, compared
with 1,496,469 bytes across 7,741 calls for the same-host prior Kujo.
Blood bfd requested 289,080 bytes across 42 interposed calls. These are
glibc request counts. Custom allocator activity can fall outside the probe.
See the [runtime transcripts and raw measurements](evidence/blood-parity/fortified-runtime/).

The [Find-first real-tree repeat](https://github.com/kujolang/kujo/actions/runs/49166233256)
won 59 of 72 warm and 56 of 72 cold comparisons, with equivalent output on
both pinned trees. Warm one-worker default discovery on Linux 6.12 took
49.91 ms for `kujo find`, 49.99 ms for Kujo's `fd` and 42.54 ms for Blood
bfd. The [repeat matrices](evidence/blood-parity/real-source-find-first/summary.json)
retain both binaries' results for all 144 comparisons.

### Lazy ignore-file setup

The [packed trial at `a75aeff1`](https://github.com/kujolang/kujo/actions/runs/49169761891)
won 133 of 160 output-verified comparisons against Blood bfd, including 67 of
72 warm, 50 of 72 cold, and all 16 million-entry comparisons. Repository
default search remained behind bfd. The binaries passed 192 fd comparisons.
The [raw reports](evidence/blood-parity/packed-ignore-open/summary.json) include
all timing samples and losses.

The [Windows run at `133ad817`](https://github.com/kujolang/kujo/actions/runs/49170953803)
passed all 14 Find contracts. It verified both directory replacement during
confined descent and ignore rules at nested repository boundaries.
See the [Windows runtime transcript](evidence/blood-parity/inactive-git-runtime/windows-runtime.txt).

### Separate embedded grep image

The [separate-image trial](https://github.com/kujolang/kujo/actions/runs/49170806080)
at `96f3501f` preserved native grep output and exit statuses using a smaller
embedded library in the single executable. Warm grep took 3.70 ms against
2.52 ms for ordinary Kujo on that host. The original Find-first trial had
measured 11.91 ms against 2.55 ms on its host. The separate-image candidate
won 125 of 160 Blood comparisons and passed 192 fd differential checks.
General runtime commands still load the full embedded library. The
[raw measurements](evidence/blood-parity/packed-separate-grep/summary.json)
include the remaining losses.

### Packed trial replications and glob matching

The matcher-priority, raw-output and inactive-Git builds won 122, 119 and
130 of 160 comparisons, respectively. Each passed all 192 fd comparisons
and won all 16 million-entry comparisons. The
[replication results](evidence/blood-parity/packed-trial-replications.json)
identify each hosted run and record its remaining losses. The strict
Blood gate failed in all three trials.

The shared glob engine now compares small groups of literal prefixes and
suffixes directly. Find also uses its strategy-based matcher for single
globs. The Linux x64 probe passed 355 glob engine tests, 15 Find and
traversal tests, and 96 fd comparisons. Six additional warmed comparisons
covered an extension glob, a full-path glob and a mixed wildcard at one
and eight workers. The output path sets matched both upstream fd and
Blood bfd. The newer probe was 3–13% faster than the preceding probe
across those six comparisons. Blood was faster in all six on the guest.

The [separate-image real-tree repeat](evidence/blood-parity/real-source-separate-grep/summary.json)
won 61 of 72 warm and 52 of 72 cold comparisons. All path verifications
passed. Blood still led all eight warm default comparisons. On Linux 6.12
with eight workers, warm default traversal took 20.44 ms and 20.47 ms
for Kujo's commands, versus 18.33 ms for Blood.

A local Linux x64 trial combined ignore-file name validation with the
initial directory read. It passed 219 ignore tests and 96 fd comparisons.
The [warmed trial](evidence/blood-parity/local-dot-prefix-warm.json)
verified every timed output against upstream fd and Blood bfd. It showed
mixed results on the source and 100,000-entry workloads, so the change
was dropped.

The [lazy ignore-file candidate on production trees](https://github.com/kujolang/kujo/actions/runs/49169761891)
won 62 of 72 warm and 33 of 72 cold comparisons. Both commands' outputs
were equivalent to fd and Blood across the matrix. Its synthetic-matrix
lead did not carry over to cold runs on the two larger source trees.

The [ordinary mixed-glob qualification](evidence/blood-parity/mixed-glob-runtime/summary.json)
passed 19 Find and 23 grep contracts on Linux, and 14 Find contracts on
Windows. Directory replacement passed on both hosts and the open-anchor
rename passed on Linux. The normal release profile won 42 of 160 verified
Blood comparisons, including 17 warm, 11 cold and 14 million-entry wins.
The same revision's packed trial won 130 of 160 comparisons and passed all
192 fd comparisons. It lost both warm source-default rows at one and eight
workers. The [replication results](evidence/blood-parity/packed-trial-replications.json)
include the remaining losses.

The [32 KiB raw-directory buffer trial](evidence/blood-parity/local-wide-page-warm.json)
passed 219 ignore tests and 96 fd comparisons. The original buffer was
faster on five of six warmed comparisons, including both runs on a flat
directory of 50,000 files, so the existing buffer size was retained. All
timed outputs matched both comparators.

The [inactive-Git production-tree run](evidence/blood-parity/real-source-inactive-git-summary.json)
won 64 of 72 warm and 42 of 72 cold comparisons. Both commands beat Blood
on warm default discovery in Linux 6.12 at one and eight workers. At eight
workers they took 31.79 ms and 31.83 ms, versus Blood's 35.01 ms. Both still
lost the equivalent warm Kubernetes comparisons. All path verifications passed.

The shared glob matcher skips overlapping-match collection when a regex
group contains only one pattern. Its 356-test suite checked that the match
keeps the correct global index alongside literal matches. A combined
[local trial](evidence/blood-parity/local-plain-leaf-warm.json) also tried
writing matched leaves directly from the CLI visitor. That candidate was
slower on both eight-worker workloads, so the CLI change was dropped.
All trial outputs matched upstream fd and both checksum-pinned Linux
x64 builds of Blood bfd 0.1.2. The optimized x86-64-v3 Blood build also
remained ahead on the warm default source queries.

The hosted glob-edge trial won 120 of 160 Blood comparisons and passed
all 192 fd comparisons. It retained 64 warm, 41 cold, and 15 million-entry
wins. Its [strict gate results](evidence/blood-parity/packed-trial-replications.json)
include the losses. The same revision passed all
[14 Windows Find contracts](evidence/blood-parity/glob-edge-runtime/windows-runtime.txt).

The lone-regex change by itself passed 96 fd differential checks. In a local
flat-directory probe with 50,000 files and a bracket-expression ignore rule,
the new matcher reduced the one- and eight-worker medians by about 4% and 5%.
Both versions beat both Blood builds on that workload. The new version was
slightly slower in the four wider diagnostic comparisons. Each timed sample
wrote its full output to a file, and every output hash matched fd and both
Blood builds. See the [ignore-rule probe](evidence/blood-parity/local-lone-regex-filter-warm.json)
and the [broader comparisons](evidence/blood-parity/local-lone-regex-warm.json).

The [ordinary glob-edge qualification](evidence/blood-parity/glob-edge-runtime/summary.json)
passed 19 Find and 23 grep contracts on Linux, including directory
replacement and open-anchor rename. Both ordinary executables beat Blood
on all 16 million-entry comparisons. They won 21 of 72 warm comparisons
and 6 of 72 cold comparisons on the smaller corpora. All output checks
passed, and the strict gate failed.

The same packed binaries won 57 of 72 warm comparisons against the
checksum-pinned x86-64-v3 Blood release on a Linux guest. Both binaries beat
it on the generated 100,000-entry default searches with one and eight
workers. Both lost the source-tree default searches. The
[v3 diagnostic](evidence/blood-parity/glob-edge-runtime/local-packed-v3-warm.json)
used seven rounds with equivalent output and is separate from hosted
cold-cache qualification. The lone-regex revision separately passed
[14 Windows Find contracts](evidence/blood-parity/glob-edge-runtime/windows-lone-regex-runtime.txt),
including directory replacement and nested repository rules.

The mixed-glob build won 67 of 72 warm production-tree comparisons and
38 of 72 cold comparisons. Its five warm losses were the four Kubernetes
default comparisons and one startup comparison. Both commands beat Blood
on warm default discovery on Linux 6.12. The
[production-tree replication](evidence/blood-parity/real-source-mixed-globs-summary.json)
records the exact loss rows. All outputs matched both comparators.

The local one-worker source profile recorded 30 directory reads for each
packed Kujo binary and Blood bfd v3. Kujo used 112 traced syscalls per
process, compared with 114 for Blood within the same syscall filter. In
separate `perf stat` runs with output checked on every invocation, mean task
CPU time was 2.73 ms for `kujo find`, 2.67 ms for Kujo's `fd` and 1.60 ms
for Blood. These diagnostics use a Linux guest and do not count toward the
wall-time qualification matrix. See the [profiles](evidence/blood-parity/glob-edge-runtime/).

In a separate symbolized one-worker probe, about 13% of samples fell in
three regex determinization routines. The profile verified all 49,500
output records across 300 invocations. The
[profile](evidence/blood-parity/glob-edge-runtime/local-symbolized-source-profile.txt)
uses software task-clock sampling on the Linux guest.

The [glob-edge production-tree replication](evidence/blood-parity/real-source-glob-edges-summary.json)
won 65 of 72 warm and 42 of 72 cold comparisons. All outputs matched fd
and Blood, and the strict gate still failed.

The [ordinary lone-regex run](evidence/blood-parity/lone-regex-release-summary.json)
won 40 of 160 comparisons, with 22 warm, 4 cold and 14 million-entry wins.
Its [Linux transcript](evidence/blood-parity/glob-edge-runtime/linux-lone-regex-runtime.txt)
records 19 Find and 23 grep passes, including both confinement race tests.
The corresponding packed run won 121 of 160 and passed all 192 fd
differential checks. The [packed replication report](evidence/blood-parity/packed-trial-replications.json)
includes its 64 warm, 43 cold and 14 million-entry wins and the loss rows.

Letting glob-set DFA states compile on demand cut the local warm default
source median from 8.11 to 6.34 ms with one worker and from 11.13 to 9.35 ms
with eight workers. Blood remained faster on this source tree. Kujo beat
both Blood builds on the two generated workloads, with a small one-worker
loss against its prior revision on the flat ignore-filter case. The
candidate passed 356 glob matcher tests and 96 fd differential checks.
The [local report](evidence/blood-parity/local-lazy-dfa-warm.json) includes
all output checks and samples.

In the [follow-up symbolized profile](evidence/blood-parity/glob-edge-runtime/local-symbolized-lazy-dfa-profile.txt),
the determinization routines each fell below the 0.5% reporting threshold.
The dynamic loader and page faults accounted for the largest individual
sample groups. All 49,500 output records matched the reference across
300 invocations.

The [static GNU unwind-only probe](evidence/blood-parity/local-static-unwind-only-warm.json)
removed the shared `libgcc_s` dependency without requiring packed
relocations. It passed 96 fd comparisons and won only six of 16 warmed
comparisons against the existing lazy-DFA build. Both source-default rows
regressed, so this linker change was dropped.

The [lone-regex production-tree run](evidence/blood-parity/real-source-lone-regex-summary.json)
won 58 of 72 warm and 36 of 72 cold comparisons. All search outputs matched.

The packed lazy-DFA candidate won 52 of 72 in the separate
[local v3 repeat](evidence/blood-parity/lazy-dfa-runtime/local-packed-v3-warm.json).
It improved each of the four source-default medians against the earlier
packed Kujo built at `bd9fc320` on the same guest. Blood led those four rows.
Both Kujo commands won the generated default rows at one and eight workers.
The lazy-DFA revision also passed all
[14 Windows Find contracts](evidence/blood-parity/lazy-dfa-runtime/windows-runtime.txt),
including directory replacement at descent and nested repository rules.

The [ordinary lazy-DFA qualification](evidence/blood-parity/lazy-dfa-runtime/summary.json)
passed 19 Find and 23 grep contracts on Linux. Both confinement race tests
passed. It won 22 of 72 warm, 4 of 72 cold and 14 of 16 million-entry
comparisons against baseline Blood bfd. All timed output checks passed, and
the strict gate failed.

The [packed lazy-DFA qualification](evidence/blood-parity/packed-lazy-dfa/summary.json)
won 116 of 160 comparisons, with 66 warm, 34 cold and all 16 million-entry
wins. It passed 192 fd differential checks and the VM, interpreter and
native grep smoke checks. Warm `kujo run --help` took 17.93 ms, compared
with 1.93 ms for ordinary Kujo on the same host. The ordinary release
continues to use its existing layout.

In the local loader diagnostic, glibc recorded 71,633 unpacked relative
relocations for ordinary `kujo`, 11,370 for ordinary Kujo `fd`, and 1,205
for Blood bfd v3. The comparison used the exact hosted binaries with
`LD_DEBUG=statistics` across five invocations per executable. These
[loader statistics](evidence/blood-parity/lazy-dfa-runtime/)
are diagnostic and do not count toward the timing gate.

The [ELF section counts](evidence/blood-parity/lazy-dfa-runtime/local-relative-relocation-targets.json)
place 67,003 of ordinary Kujo's relative relocations in `.data.rel.ro`.
The safe identical-section-folding trial produced a byte-identical
standalone probe, with 8,754 relative relocations and all 96 fd
comparisons passing for both configurations. It provided no size or
startup advantage to measure.

The [lazy-DFA production-tree run](evidence/blood-parity/real-source-lazy-dfa/summary.json)
won 65 of 72 warm and 48 of 72 cold comparisons. On Linux 6.12, both Kujo
commands won warm default traversal with eight workers (16.67 and 16.62 ms,
versus 17.70 ms) and cold default traversal with one worker (501.29 and
502.06 ms, versus 506.16 ms). Blood still led default Kubernetes discovery
at both worker counts and cache states. All outputs matched both oracles.

The [128 KiB output-buffer trial](evidence/blood-parity/local-output-128k-warm.json)
passed 96 fd comparisons. It won four of 12 warmed comparisons against
the existing 64 KiB buffer and used more peak memory, particularly with
eight workers on 100,000 entries. The existing buffer was retained.

### Parent-rule lookup follow-up

Two Linux x64 probes tested shorter candidate paths for ancestor ignore
rules. [Rebasing to the immediate parent](evidence/blood-parity/followup-parent-rules/rebased-parent-warm.json)
slowed both anchored-rule searches. [Passing only basenames to qualifying ancestor rules](evidence/blood-parity/followup-parent-rules/parent-basename-warm.json)
improved the one-worker basename workload from 19.90 to 18.59 ms, while
Blood took 14.98 ms. Its eight-worker run and both source-tree runs were
slower than the existing Kujo build. Both probes passed 96 upstream fd
comparisons, including output checks before timing. Neither was adopted.

An [optimistic single-steal trial](evidence/blood-parity/local-steal-active-warm.json)
let active workers take one directory before entering the idle lock.
It passed 219 traversal tests and 96 fd comparisons. It improved two
directory-heavy cases but lost six of nine warm comparisons to the existing
scheduler, including all three 100,000-entry cases. The existing scheduler
was retained.

### Deferred global Git ignores

Native Find now opens global Git configuration and rule files when it first
reaches a repository on the single-root streaming path that requires Git.
Later repositories reuse the same matcher. The isolated Linux probe passed
220 ignore tests, 96 fd comparisons and 27 additional comparisons covering
global rules inside and outside a nested repository.

In the [configured Linux warm run](evidence/blood-parity/deferred-global-rules/configured-warm.json),
the one-worker non-Git source search took 3.30 ms, down from 4.75 ms for the
prior build. Blood v3 took 3.20 ms. The configured Git-source cases still
lost to Blood and slowed against the prior Kujo. The
[default configuration run](evidence/blood-parity/deferred-global-rules/default-warm.json)
had mixed results. The [filesystem trace](evidence/blood-parity/deferred-global-rules/non-git-filesystem-probes.json)
confirmed that the non-Git source tree no longer opens Git configuration
or global ignore files, with matching output in both configurations.
The [hosted Windows run](evidence/blood-parity/deferred-global-rules/windows-runtime.txt)
passed all 15 Find contracts, including nested global Git rules and confined
directory replacement.

The [hosted Linux run](evidence/blood-parity/deferred-global-rules/hosted-linux/)
passed 20 Find and 23 grep contracts. Its ordinary release binaries won
19 of 72 warm, three of 72 cold and 14 of 16 warm million-entry
comparisons. The runner dropped the Linux filesystem cache before each cold
sample. Output checks passed and the strict Blood gate failed.

The [packed Linux build](evidence/blood-parity/deferred-global-rules/hosted-packed/)
of the same revision won 65 of 72 warm, 43 of 72 cold and 14 of 16
warm million-entry comparisons. The strict gate failed. Its warm
`kujo run --help` median was 14.14 ms, compared with 1.74 ms for the
ordinary build on that runner.

The [production-tree run](evidence/blood-parity/deferred-global-rules/real-source/)
won 66 of 72 warm and 45 of 72 cold comparisons. Both native commands
beat Blood on warm Linux 6.12 default discovery at one and eight workers.
Blood still led default Kubernetes v1.32.0 discovery at both worker counts
and cache states.

### Same-package Linux runtime experiment

The packed candidate's embedded runtime pays to copy and relocate its
image when a command needs it. A local Linux x64 prototype mapped matching
runtime images installed alongside the launcher. It verified identical
output for help, grep, VM and interpreter commands and matching grep
failure statuses. The [13-sample run](evidence/blood-parity/sibling-runtime/local-runtime-probe.json)
measured ordinary, embedded and sibling `kujo run --help` at 7.83, 50.46
and 9.71 ms respectively. The corresponding medians for native grep were
7.35, 11.61 and 5.10 ms. The Blood gate uses the hosted discovery runs.
The experimental workflow includes the companion libraries in its
checksum and size manifests.

The [hosted sibling run](evidence/blood-parity/sibling-runtime/hosted/)
passed 192 fd comparisons and verified both runtimes, native grep, launch
from a different directory and failure when the runtime image is absent.
It won 64 of 72 warm, 49 of 72 cold and 14 of 16 million-entry
comparisons. The strict gate failed. Warm `kujo run --help` took 1.61 ms
versus 1.39 ms for ordinary Kujo. Native grep took 1.69 ms versus 2.13 ms.
The launcher and its two libraries total 36,891,208 bytes, versus
30,138,624 bytes for ordinary Kujo.

The [sibling production-tree job](evidence/blood-parity/sibling-runtime/real-source/)
won 117 of 144 comparisons, including 53 of 72 cold comparisons. Both
native commands beat Blood on Linux 6.12 default discovery at both worker
counts and cache states. Blood still led both commands on warm Kubernetes
default discovery and on its eight-worker cold default search.

The [current thin-LTO sibling candidate](evidence/blood-parity/sibling-runtime/current-hosted/)
at `7946787c` passed all 192 fd comparisons and won 142 of 160
against Blood. It won 68 of 72 warm, 59 of 72 cold and 15 of 16
million-entry comparisons. Blood led default Kujo-source discovery at
both worker counts and both cache states. Kujo `fd` was 1.11 ms behind
on the eight-worker million-entry all-file search. Warm runtime help
took 1.67 ms for the sibling candidate and 1.46 ms for ordinary Kujo.

On the [pinned production trees](evidence/blood-parity/sibling-runtime/current-real-source/),
the same candidate won 65 of 72 warm and 42 of 72 cold comparisons.
Blood still led warm default Kubernetes discovery. A separate
[Kujo Eval run](evidence/blood-parity/sibling-runtime/current-hosted/eval/)
passed all four checks against the checksum-verified package, covering
both native commands and confined discovery in both runtimes.

The [fat-LTO sibling trial](evidence/blood-parity/sibling-runtime/fat-hosted/)
passed all 192 fd comparisons and won 139 of 160 against Blood on a
separate runner. It won 66 of 72 warm, 57 of 72 cold and all 16
million-entry comparisons. Each launcher was about 111 KiB smaller
than its thin-LTO sibling candidate. The strict gate failed. The
[fat-LTO Eval run](evidence/blood-parity/sibling-runtime/fat-hosted/eval/)
passed all four acceptance checks and verified its artifact manifest.
On the [pinned production trees](evidence/blood-parity/sibling-runtime/fat-real-source/),
the fat-LTO candidate won 65 of 72 warm and 46 of 72 cold comparisons.

In the [same-host Linux warm comparison](evidence/blood-parity/sibling-runtime/lto-pair/),
fat LTO beat thin LTO in 45 of 72 comparisons and Blood v3 in 61 of
72. It improved default Git-source discovery for each command at both
worker counts, while Blood still led those four cases. Both packages
had the same native source and passed output verification in every row.

### Linux file-type filtering

Known Linux leaves now use a type mask before the walker constructs a
path. The direct Find visitor can then skip the second type check.
Directories still descend, and followed links and unknown entry types
use normal traversal.

Two [mask-only runs](evidence/blood-parity/linux-leaf-types/) won 16 and 18
of 30 warm comparisons against the previous native build. Removing the
duplicate visitor check then won 17 of 30 against the mask-only build,
including the 100,000-entry all-file case with eight workers (67.99 ms
versus 72.39 ms). It won 21 of 30 against Blood bfd v3, which still led
default Git-source discovery. The native probes passed 96 fd comparisons
and 12 focused checks of file types, directory descent and symlinks.

### CLI argument allocation

Both native entry points pass ownership of the process arguments to the
streaming parser. The canonical parser reads them again when required.
The [15-sample warm comparison](evidence/blood-parity/process-arguments/)
recorded seven to ten fewer allocation requests per one-worker search.
Timing was mixed, with 16 of 30 wins against the buffered parser and
seven of 30 wins against Blood v3. Version startup was unchanged in this
measurement. Both parser variants passed all 96 fd comparisons.

The [hosted ordinary release](evidence/blood-parity/process-arguments/hosted-linux/)
passed 21 Find and 23 grep contracts. Both native commands improved on
all 72 warm comparisons against the same-host prior Kujo build.
They were faster in 153 of 160 comparisons against that build across
the three matrices. They won 34 of 160 against Blood. The
[packed candidate](evidence/blood-parity/process-arguments/hosted-packed/)
won 125 of 160 against Blood. Both strict gates failed.

### Git configuration without a global ignore override

The shared ignore engine checks for the required ASCII key before
compiling the Git configuration regex. It reads candidate config files
directly, removing the unused buffered-reader allocation.

With an ordinary Git configuration containing no override, the
[21-sample Linux probe](evidence/blood-parity/git-config-prefilter/)
reduced one-worker default Git-source discovery from 9.03 to 7.50 ms
and reduced allocation requests from 3,668 to 1,756. With eight workers,
it took 10.66 ms, down from 12.45 ms. Blood v3 still took 5.07 and
7.62 ms. Measurements outside Git or with ignores disabled were mixed.
The shared walker passed 222 unit tests and the probe passed 96 fd
comparisons. [Intel macOS](evidence/blood-parity/git-config-prefilter/macos-runtime.txt)
passed 18 Find contracts, including both confinement race tests.
[Windows x64](evidence/blood-parity/git-config-prefilter/windows/windows-runtime.txt)
passed 15 Find contracts, including directory replacement at descent.
The [hosted ordinary Linux build](evidence/blood-parity/git-config-prefilter/hosted-linux/)
passed 21 Find and 23 grep contracts. It won 22 of 72 warm, 12 of 72
cold and all 16 million-entry comparisons against Blood. Both native
commands improved on all 72 warm comparisons against the prior Kujo
build measured on the same host. The strict Blood gate failed.

The [packed Linux build](evidence/blood-parity/git-config-prefilter/hosted-packed/)
of the same revision passed 192 fd comparisons and won 135 of 160
against Blood. It won 66 of 72 warm, 53 of 72 cold and all 16
million-entry comparisons. The strict gate failed. Warm
`kujo run --help` took 12.25 ms versus 1.76 ms for ordinary Kujo on
that host. The [packed production-tree run](evidence/blood-parity/git-config-prefilter/real-source/)
won 62 of 72 warm and 43 of 72 cold comparisons. Both commands won
default Linux 6.12 discovery in warm caches at one and eight workers.
Blood still led warm default Kubernetes discovery.

The [one-worker default-search trace](evidence/blood-parity/git-config-prefilter/default-trace-summary.json)
recorded 75 calls in the filesystem and directory-read trace categories
for the native probe, 70 for Blood v3 and 114 for upstream fd. All three
produced the same 165 records. Kujo and Blood each made 30 directory
reads, so the counts point to startup and ignore handling for further
profiling. The trace collected counts outside the timing runs.

The [ignore-source allocation trial](evidence/blood-parity/local-ignore-provenance/)
deferred source path ownership until a rule compiled successfully. The
candidate passed 223 shared ignore tests and 96 fd comparisons. It won
three of 12 warm comparisons against the existing parser and left
one-worker allocation counts unchanged. The existing parser was retained.

### x86-64-v3 target

The [x86-64-v3 standalone probe](evidence/blood-parity/local-x86-64-v3/)
passed 96 fd comparisons. It won 23 of 54 warm comparisons against the
generic x64 build and 19 of 54 against the matching Blood bfd target.
Default Git-source discovery improved at one worker and regressed at
eight. The normal build retains the generic target.

### Abort-profile diagnostic

The [standalone abort-profile probe](evidence/blood-parity/local-abort-profile/)
was 306,616 bytes smaller and passed all 96 fd output comparisons.
Another compiler was active on the guest during timing, so these samples
are diagnostic. The release profile retains unwinding and its existing
panic exit behavior.

### Profile-guided code generation

A Linux x64 standalone probe compiled the native Find modules directly.
Rust 1.96 generated profiles from 21 searches on a separate corpus and
merged them with its bundled `llvm-profdata`. Each build passed 96 fd
comparisons. The [profile-guided build](evidence/blood-parity/local-throughput-pgo/warm.json)
was 62,656 bytes smaller and won 25 of 54 warm comparisons against the
unprofiled build. It won 21 of 54 against Blood v3. Both local Git-source
default comparisons regressed, so the release profile stayed unchanged.

### Rule-checked leaves and Git ignore startup

The Linux borrowed-leaf path also ran with active ignore rules. It used
the existing ignore matcher and carried the same hidden whitelist and
native filename semantics. The trial also tightened trailing-space parsing
and added an early rejection for multi-pattern ignore regexes.

The [thin sibling build at `9b0f5a85`](evidence/blood-parity/rule-checked-leaves/thin/)
passed 192 fd comparisons and won 141 of 160 synthetic comparisons against
Blood bfd. It won 68 of 72 warm, 57 of 72 cold and all 16 million-entry
comparisons. The same package won 127 of 144 on the
[pinned production trees](evidence/blood-parity/rule-checked-leaves/thin-real/),
including 68 of 72 warm and 59 of 72 cold. Both commands won cold default
Kubernetes discovery at one and eight workers. Blood led warm default
Kubernetes discovery at eight workers.

The [fat sibling build at `5b68a6f6`](evidence/blood-parity/rule-checked-leaves/fat/)
also walked the ignore ancestry once per entry and stopped after a
higher-priority match. It passed 192 fd comparisons and won 146 of 160
synthetic comparisons, with 68 of 72 warm, 63 of 72 cold and 15 of 16
million-entry wins. All four warm default source comparisons still lost.
The one remaining million-entry loss was eight-worker full output, where
`kujo find` took 223.373 ms and Blood took 223.097 ms. Both strict gates failed.

The [local trials](evidence/blood-parity/rule-checked-leaves/local/) covered
repository-marker reuse and lazy tokenization of simple literal, basename
and extension globs. The marker trace recorded one repository-marker
`statx` call in place of two, with identical output. Lazy tokenization saved
106 allocation requests and 13,611 requested bytes on one-worker default
Git-source discovery, while that row still ran slower against the previous
probe. Local warmed standalone timings are diagnostic because another
compiler ran on the guest during some samples. Each local candidate passed
96 fd comparisons. The later candidate passed 225 shared traversal tests,
358 glob tests with the optional features enabled and 19 Intel macOS Find
contracts, including both descriptor-relative directory race tests.

The [ordinary Linux build at `ff608fe8`](evidence/blood-parity/rule-checked-leaves/linux-simple/)
passed 22 Find and 23 grep contracts. It won 20 of 72 warm, four of 72
cold and 14 of 16 million-entry comparisons. The [thin sibling package](evidence/blood-parity/rule-checked-leaves/simple-thin/)
passed 192 fd comparisons and won 65 of 72 warm, 57 of 72 cold and all
16 million-entry comparisons. Neither passed the strict Blood gate.
[Windows x64](evidence/blood-parity/rule-checked-leaves/factory/windows/)
passed all 16 Find contracts, including directory replacement at descent.
[Spec, ShipCheck and Eval](evidence/blood-parity/rule-checked-leaves/factory/)
passed. Eval ran four checks on the checksum-verified `5b68a6f6` fat
sibling package and verified its nine-file artifact manifest.

The [paired Linux guest comparison](evidence/blood-parity/rule-checked-leaves/local/fat-layout-paired-rules-warm.json)
used the downloaded `5b68a6f6` and `4ee01d01` fat sibling packages.
The newer package won 15 of 24 comparisons against the prior one and
17 of 24 against Blood v3. Both Kujo commands took less time than the
prior package on both default Git-source rows. Blood still led those rows.

Short byte wildcards and bounded, component-aware star sequences removed
the [three remaining regex compilations](evidence/blood-parity/rule-checked-leaves/local/scoped-regex-selection.txt)
observed while compiling the scoped source-tree parent rules. The final
[standalone probe](evidence/blood-parity/rule-checked-leaves/local/fd-component-stars-probe-warm.json)
reduced default Git-source allocation requests from 1,224 to 688 at one
worker and from 1,626 to 821 at eight workers. Median wall time changed
from 4.906 to 3.799 ms and from 7.282 to 6.735 ms, respectively. Blood v3
took 3.414 and 5.105 ms. The probe passed 96 fd comparisons, 360 glob
tests and 225 shared traversal tests. On Intel macOS, the same source
passed 19 Find and six native grep contracts, including both Find
confinement races. These results qualify the trial for hosted measurement.

The [fat sibling production-tree run](evidence/blood-parity/rule-checked-leaves/fat-real/)
won all 72 warm comparisons against Blood on Linux 6.12 and Kubernetes
v1.32.0, and won 45 of 72 cold comparisons. Cold output cost varied
across runners. For example, on the fat package's runner, eight-worker
sorted Linux discovery took 457 to 484 ms for the native commands versus
209 ms for Blood, with native CPU medians of 217 to 219 ms against Blood's
230 ms. The [later thin sibling run](evidence/blood-parity/rule-checked-leaves/simple-real/)
won 67 of 72 warm and 62 of 72 cold comparisons on the same pinned source
versions. The strict real-tree gate failed for both packages.

[Windows x64 on `847c3531`](evidence/blood-parity/rule-checked-leaves/factory/windows-component-stars/)
passed all 16 Find contracts, including directory replacement at descent.

The [short-wildcard fat package](evidence/blood-parity/rule-checked-leaves/byte-fat/)
won 145 of 160 synthetic comparisons, including all 16 million-entry
comparisons. The [component-star thin package](evidence/blood-parity/rule-checked-leaves/component-thin/)
won 70 of 72 warm, 60 of 72 cold and 14 of 16 million-entry comparisons.
Its standalone `fd` won every warm row. On the two remaining warm source
default rows, `kujo find` trailed by 0.023 ms and 0.000105 ms. Both packages
passed 192 fd comparisons and both strict performance gates failed.

The [ordinary Linux build of `847c3531`](evidence/blood-parity/rule-checked-leaves/linux-component/)
passed 22 Find and 23 grep contracts. It won 47 of 160 comparisons against
Blood. It improved on the prior Kujo build measured on the same host in
143 of 160 comparisons, including every warm comparison. Separately, the
direct glob matcher agreed with the regex reference in [429,682 generated
byte-path comparisons](evidence/blood-parity/rule-checked-leaves/local/globset-generated-paths.txt).

The [local filesystem diagnostic](evidence/blood-parity/rule-checked-leaves/local-vfs/)
remounted a read-only, memory-backed ext4 corpus before each timed command.
This cleared metadata and directory state for the corpus without a
host-wide cache drop. The comparators used checksummed packages, ordinary
output capture and the same workloads. Both Kujo commands together won
18 of 32 comparisons against Blood v3. The process input-operation median
matched Blood for both commands in all 16 scenarios. The timing launcher
also records filesystem output operations and major page faults. The
backing image and executable pages stayed warm, so this diagnostic does
not count toward the hosted cold gate.

For the remount diagnostic, create an ext4 image on tmpfs, populate it
with the same corpus paths and mount its loop device read-only. Run the
benchmark harness with the recorded `--cold-cache-command` and keep
measurement output outside the corpus mount. The reset helper unmounts
and remounts only the specified corpus. The recorded I/O counters are
Linux process resource-usage fields.

Two local probes skipped constructing an inherited ignore node and removed
a temporary vector for custom ignore sources. Each passed 96 fd comparisons
and won five of 12 warm comparisons against its direct predecessor. Neither
was selected.

The [component-star thin production-tree run](evidence/blood-parity/rule-checked-leaves/component-real/)
won 55 of 72 warm and 35 of 72 cold comparisons. The four published
production-tree runs show different cold wall times even where Kujo uses
less CPU. On the `5b68a6f6` fat package's runner, for example, the sum
of the native user and system medians was lower than Blood's for all
27 cold wall-time losses. The I/O counters in the later measurement
launcher provide more context for comparing those losses.

The [serial directory-order trial](evidence/blood-parity/rule-checked-leaves/native-order/)
kept the filesystem's sibling order on the Linux worker's bounded
depth-first stack. It passed 225 shared ignore tests and 96 fd
comparisons. It won nine of 12 local warm comparisons against the prior
engine and five of eight single-worker filesystem-remount comparisons.
On the one-worker Git-source default row in the remount test, it took
4.732 ms against 5.101 ms for the prior engine and 4.780 ms for Blood v3.
The no-match row on the same corpus slowed from 3.776 to 4.888 ms.

The [fat component-star package at `f0f23fc0`](evidence/blood-parity/rule-checked-leaves/io-fat/)
passed 192 fd comparisons and won all 72 warm and all 16 million-entry
comparisons. It won 51 of 72 cold comparisons. The separate
[cold loss summary](evidence/blood-parity/rule-checked-leaves/io-fat/cold-loss-io.json)
keeps wall, CPU, peak RSS, I/O operations and page faults for each
of the 21 losses. Kujo had a lower sum of user and system CPU medians
for 19 of those losses. The strict Blood gate still failed.

The [short-wildcard fat package on production trees](evidence/blood-parity/rule-checked-leaves/byte-real/)
won 69 of 72 warm and 56 of 72 cold comparisons. Both commands won all
four cold Linux 6.12 default rows. The later full warm and million-entry
sweep package also passed [all four Kujo Eval checks](evidence/blood-parity/rule-checked-leaves/io-fat/eval/)
and verification of its nine-file artifact manifest.

The [same fat package with I/O measurements on production trees](evidence/blood-parity/rule-checked-leaves/io-real/)
won 70 of 72 warm and 54 of 72 cold comparisons. Kujo recorded fewer
process input operations in 16 of the 18 cold losses and a lower sum
of CPU medians in 11. The two warm losses were standalone fd, by
0.071 ms for Linux 6.12 extension discovery with one worker and
0.019 ms for Kubernetes default discovery with eight workers.

The [hosted serial directory-order package](evidence/blood-parity/rule-checked-leaves/native-order/hosted/)
won **152 of 160** synthetic comparisons, including **67 of 72 cold**
comparisons. It won 71 of 72 warm and 14 of 16 million-entry comparisons.
The remaining warm row was standalone fd default discovery on Kujo
source with eight workers. Both remaining million-entry rows were
eight-worker full output. The package passed 192 fd comparisons, four
Kujo Eval checks and the nine-file Eval artifact manifest verification.
Its strict Blood gate remains open.

The [serial directory-order package on production trees](evidence/blood-parity/rule-checked-leaves/native-order/real/)
won 71 of 72 warm and 50 of 72 cold comparisons. Both commands won every
warm Linux 6.12 row. On Kubernetes, the single warm loss was
eight-worker default `kujo find` at 12.819 ms versus Blood's 12.719 ms.
The previous high of 129 of 144 production-tree wins remains on record.

The [inline descriptor trial](evidence/blood-parity/rule-checked-leaves/inline-openat/)
opens a child relative to the parent descriptor during inline Linux
descent. Inline descent already occurs when the work queue reaches its
bound. The trial reuses the open parent for that duration and preserves
pathname lookup for followed links and filesystem-boundary checks.
On a wide Linux tmpfs tree, the untimed trace moved 16,320 of 16,384
directory opens onto parent descriptors with identical sorted output.
The trial passed 226 Linux ignore tests, 224 Intel macOS ignore tests and
96 fd comparisons.

The guest exposed two logical CPUs. On the 16,384-directory fixture,
one-worker default discovery took 110.438 ms for this probe and 118.066
ms for Blood v3. At eight workers, it took 359.519 ms versus 155.538 ms.
The prior Kujo probe took 367.475 ms at eight workers. Blood's published
design passes child directories to work-stealing workers and describes
serial readdir ordering and 64 KiB output flushes. Its published timings
use warm caches. [Blood bfd design and benchmarks](https://blood-lang.org/bfd).

The [batched queue-wake trial](evidence/blood-parity/rule-checked-leaves/queue-wake/)
commits a notification every four published directory jobs, then flushes
the tail when a directory completes. On the two-CPU guest's wide tree
with eight requested workers, default discovery fell from 365.662 to
208.523 ms. Blood v3 took 149.397 ms. With two workers on the same tree,
the candidate won default, full output, and traversal-only comparisons
against Blood v3. Against the preceding probe it won eight of 12 rows
in the wider workload matrix. It passed 226 ignore tests, including
parked workers with a partial batch, and 96 upstream fd comparisons.

The [early-wake trial with a larger batch](evidence/blood-parity/rule-checked-leaves/queue-wake/adaptive/)
wakes peers for the first two jobs from a directory, then notifies in
groups of 16. It improved every row on the wide tree against the batch
of four, including reducing eight-worker default traversal from 194.521
to 157.256 ms in the paired run. Blood v3 took 148.549 ms on that row.
All six one- and two-worker wide rows beat Blood. The smaller Git-source
workloads had mixed results. The trial passed 226 Linux ignore tests and
96 fd comparisons.

The [larger wake batch](evidence/blood-parity/rule-checked-leaves/queue-wake/wide-batch/)
keeps the first eight notifications immediate and batches subsequent
directory submissions in groups of 32. It won all nine wide-tree
comparisons against Blood v3 on the same two-CPU guest, across one, two
and eight requested workers. At eight workers, default discovery took
153.140 ms, full output took 133.631 ms, and traversal-only took
144.370 ms. Blood took 162.565, 150.775, and 149.479 ms, respectively.
The nine smaller Git-source rows had three wins against Blood. This trial
passed 226 Linux ignore tests, the Intel macOS parked-worker test, and
96 upstream fd comparisons.

The [hosted inline descriptor package](evidence/blood-parity/rule-checked-leaves/inline-openat/hosted/)
won 140 of 160 synthetic comparisons, including all 16 million-entry
comparisons. On the [pinned production trees](evidence/blood-parity/rule-checked-leaves/inline-openat/real/),
it set a new high of **136 of 144**, with **71 of 72 warm** and **65 of
72 cold** wins. All eight remaining production-tree losses were within
1.1% of Blood. Output verification passed and both strict gates failed.

The [hosted four-job wake package](evidence/blood-parity/rule-checked-leaves/queue-wake/hosted/)
swept all 72 warm rows, won 50 of 72 cold rows and won 15 of 16
million-entry rows. The strict gate failed. The larger wake-batch
candidate also matched all 16,384 sorted paths on three consecutive
runs with 32 workers, each bounded to ten seconds.

[Suppressing callbacks for filtered directories](evidence/blood-parity/rule-checked-leaves/queue-wake/filtered-directories/)
won nine of 18 paired local rows against the large-batch candidate.
The cutoff test confirmed that matching descendants still reached the
visitor through the serial frontier. The selected trial retains the
existing callback behavior.

The [four-job wake package on production trees](evidence/blood-parity/rule-checked-leaves/queue-wake/real/)
swept all 72 warm comparisons and won 49 of 72 cold comparisons.
The [larger wake-batch package](evidence/blood-parity/rule-checked-leaves/queue-wake/wide-batch/hosted/)
won 147 of 160 synthetic comparisons, with 70 of 72 warm, 61 of 72 cold
and all 16 million-entry wins. It passed 192 fd comparisons and verified
all four Eval checks and their nine-file manifest. The strict gates remain
open.

A [paired run of the checksummed native packages](evidence/blood-parity/rule-checked-leaves/queue-wake/wide-batch/paired-packages-warm.json)
confirmed that both `kujo find` and standalone `fd` beat Blood v3 in
all 18 wide-tree comparisons on the same guest. At eight workers,
default discovery took 138.863 and 138.001 ms, respectively, versus
146.606 ms for Blood. The prior package took 335.870 and 336.743 ms.
Both commands together won 11 of 18 smaller Git-source comparisons
against Blood on that run.

The [larger wake-batch Windows runtime](evidence/blood-parity/rule-checked-leaves/queue-wake/wide-batch/windows/)
passed all 16 Find contracts on Windows x64 for revision `8eb36ff0`.
The suite exercised both executables and both language runtimes, including
native NUL output with active ignore rules and directory replacement at
confined descent. [Hosted run](https://github.com/kujolang/kujo/actions/runs/49220685305).

The [ordinary Linux build of the same revision](evidence/blood-parity/rule-checked-leaves/queue-wake/wide-batch/linux/)
passed 22 Find and 23 grep contracts, including both the open-anchor
rename and the directory replacement tests. Benchmark output matched
on every scheduled row. Against the previous ordinary Kujo build it
won 147 of 160 rows, including 70 of 72 warm, 65 of 72 cold and 12 of 16
million-entry rows. Against the pinned Blood bfd it won 36 of 160 rows,
including 21 warm, one cold and 14 million-entry rows. This build uses
the ordinary runtime layout. Its performance gate failed.

The [larger wake-batch comparison on pinned Linux and Kubernetes sources](evidence/blood-parity/rule-checked-leaves/queue-wake/wide-batch/real/)
used the same checksummed package as its synthetic run. It won **127
of 144** rows against Blood bfd, including 69 of 72 warm and 58 of 72
cold. All output checks passed. The largest cold loss was standalone
`fd` traversal-only on Kubernetes with eight workers, at 290.623 ms
versus Blood's 280.943 ms. The production-tree gate failed. [Hosted run](https://github.com/kujolang/kujo/actions/runs/49218000324).

The [ASCII suffix-class trial](evidence/blood-parity/rule-checked-leaves/ascii-suffix/)
reduced matcher-only time on Intel macOS and passed byte and Unicode
regex differential tests. On the two-CPU Linux guest's 100,000-entry
corpus, its standalone probe won all three regex rows against both the
prior probe and Blood v3, with 20,000 output paths per comparison. The
smaller Git-source results and the default and extension control rows
were mixed. Full package measurements use the separate exact revision
`40a867a2`. [Hosted run](https://github.com/kujolang/kujo/actions/runs/49222568899).

The [integrated branch's thin embedded package](evidence/blood-parity/rule-checked-leaves/integrated-runtime/embedded-synthetic/)
at `7eb4ba04` won **all 72 warm** and **all 16 million-entry** rows in one
run. It won 41 of 72 cold rows, leaving the strict gate open. Output
checks and all 192 fd comparisons passed. This package uses embedded
runtime images. [Hosted bundle run](https://github.com/kujolang/kujo/actions/runs/49222408296).
The [same branch revision on Windows x64](evidence/blood-parity/rule-checked-leaves/integrated-runtime/windows/)
passed all 16 Find contracts, including directory replacement at
confined descent. [Hosted runtime run](https://github.com/kujolang/kujo/actions/runs/49222408339).

The [integrated branch's ordinary Linux build](evidence/blood-parity/rule-checked-leaves/integrated-runtime/linux/)
passed 22 Find and 23 grep contracts, including the descriptor anchor
rename and directory replacement cases. On this runner both native
executables won all 16 million-entry rows against Blood. They also won
26 of 72 warm and 10 of 72 cold rows. Output checks passed and the
ordinary layout's performance gate failed.

The [ASCII suffix trial's hosted fat sibling package](evidence/blood-parity/rule-checked-leaves/ascii-suffix/hosted/)
won all 72 warm and all 16 million-entry rows against pinned Blood bfd.
It won 53 of 72 cold rows. All output checks passed, including 192
upstream fd comparisons, four native CLI and language Eval checks, and
nine Eval artifact checksums. The package's strict gate failed. Cold
one-worker regex search on the generated corpus took 179.133 ms for
`kujo find` and 171.608 ms for `fd`, versus 128.515 ms for Blood.

The [integrated thin embedded package on pinned Linux and Kubernetes sources](evidence/blood-parity/rule-checked-leaves/integrated-runtime/embedded-real/)
matched the checksums of the integrated synthetic run. The same package
won **all 160 warm rows** across the synthetic, million-entry and
production-tree suites. It won 55 of 72 production-tree cold rows. All
outputs passed verification. The largest cold gap was standalone `fd`
on single-worker Kubernetes traversal-only discovery, at 655.236 ms
versus Blood's 628.716 ms. The strict gate remains open.

The [hosted paired artifact comparison](evidence/blood-parity/rule-checked-leaves/ascii-suffix/paired-hosted/)
put the exact fat sibling packages `40a867a2` and `8eb36ff0` on one host.
Seven trials per row measured the entire synthetic matrix with identical
output and cache-reset controls. Both packages passed 192 fd comparisons.
The suffix trial won **149 of 160** Blood comparisons, and the preceding
package won **150 of 160**. The suffix trial beat the preceding package
in all eight warm regex rows and five of eight cold regex rows. Both
packages beat Blood in all 16 regex rows. The suffix trial also won all
16 million-entry rows. Its sole warm loss was one-worker default discovery
with standalone `fd`, at 1.643 ms versus 1.642 ms. All ten cold losses were
under 3%. [Hosted comparison](https://github.com/kujolang/kujo/actions/runs/49225651055).

Repeat the paired comparison through the bundle workflow at `e6e8f401`
on `codex/native-find-paired-qualification`. Supply both previous bundle
run IDs using `pair_candidate_run` and `pair_baseline_run`. The workflow
verifies each archive against its own measurement checksums before
running the benchmarks.

The [suffix trial on pinned Linux and Kubernetes sources](evidence/blood-parity/rule-checked-leaves/ascii-suffix/hosted-real/)
used the exact package from its hosted synthetic run. It won 70 of 72
warm and 49 of 72 cold comparisons. Both warm losses were one-worker
Kubernetes extension discovery. All output checks passed. The strict
gate failed, so the suffix change remains on its trial branch. [Hosted run](https://github.com/kujolang/kujo/actions/runs/49222568899).

The [second paired artifact run](evidence/blood-parity/rule-checked-leaves/native-order/paired-hosted/)
compared the earlier serial-order package `2e5c9c38` with the integrated
traversal source `8eb36ff0`, both built with the fat sibling layout.
Both packages won all 72 warm and all 16 million-entry rows against
Blood. The serial-order package won 58 of 72 cold rows, while the
later package won 59. Both passed 192 upstream fd comparisons, and all
benchmark outputs matched. The serial-order package's earlier 67 cold
wins did not recur in this paired run. The strict gate remains open.
[Hosted comparison](https://github.com/kujolang/kujo/actions/runs/49226874253).

The follow-up [RunLedger receipt](evidence/blood-parity/rule-checked-leaves/factory/runledger.json)
binds the tests and paired reruns to the final evidence revision. The
integrated branch also passed [strict Spec validation](evidence/blood-parity/rule-checked-leaves/factory/spec-integrated.json)
and the [ShipCheck gate](evidence/blood-parity/rule-checked-leaves/factory/shipcheck-integrated.json),
which reported four warnings.

## Ordinary-build follow-up

Revision `c19aeada` compared the runtime record and serialization changes
with `7eb4ba04` on one Linux runner using the historical ordinary features.
The VM's median for collecting and serializing 2,048 entries with metadata
fell from 11.833 to 8.790 ms. The interpreter's fell from 12.974 to 9.550 ms.
Every timed output matched the baseline. The Linux runner passed 22 Find,
23 grep, two JSON, and 192 upstream fd comparisons.

The CLI won 41 of 160 historical-profile cases against Blood: 20 of 72 warm,
seven of 72 cold, and 14 of 16 million-entry rows. The prior Kujo executable
pair won 42 of 160 against Blood on that run. The strict gate remained open.
[Same-host reports and samples](evidence/ordinary-runtime/records-historical/).
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49300346339).

The first [default-release control run](evidence/ordinary-runtime/release-baseline/)
built identical candidate and baseline binaries: SHA-256 matched for
both `kujo` and `fd`. The two arms won 37 and 42 of 160 comparisons
against Blood on one host. The 52-win historical result used the narrower
qualification feature set. Warm `kujo find --version` took 1.426 ms,
standalone `fd` took 0.697 ms, and Blood took 0.623 ms. The loader probe
counted 89,697 relative relocations for full Kujo, 11,398 for standalone
`fd`, and 1,205 for Blood. [Hosted control](https://github.com/kujolang/kujo/actions/runs/49299588343).

The [raw-time-zone candidate at `26377b9d`](evidence/ordinary-runtime/timezones-historical/)
won 46 of 160 historical ordinary rows against Blood, the same count as
its paired Kujo baseline. It beat that prior Kujo build in 98 of 160 rows.
All 16 million-entry comparisons beat Blood. The standard `kujo`
executable was 121,600 bytes smaller. On the one-worker Kujo source startup
row, the warm median went from 1.980 to 1.860 ms and the cold median went
from 13.009 to 12.547 ms. Blood took 0.900 and 6.903 ms respectively.
The engine's full JSON collection workload improved from 19.163 to
13.139 ms in the VM and from 18.799 to 13.240 ms in the interpreter.
Outputs matched, and all five date checks passed. [Hosted run](https://github.com/kujolang/kujo/actions/runs/49302149372).

The same [runtime record change with default release features](evidence/ordinary-runtime/records-release/)
reduced the median of the full JSON collection workload from 14.148 to
10.632 ms in the VM and from 15.628 to 11.497 ms in the interpreter.
Both engines produced the baseline's exact output. Median RSS dropped
from 23.61 to 21.40 MiB and from 24.04 to 21.99 MiB, respectively.
The CLI won 41 of 160 rows against Blood versus 44 for the paired prior
release. [Hosted release run](https://github.com/kujolang/kujo/actions/runs/49300352543).

On the [full default release](evidence/ordinary-runtime/timezones-release/),
`26377b9d` won 41 of 160 synthetic comparisons against Blood, the same as
the prior Kujo build. On the Linux and Kubernetes trees, the candidate
won 62 of 144 Blood comparisons and the prior version won 54. The
candidate won 29 of 72 cold production rows and the prior version won
18. The full ordinary executable was 117,760 bytes smaller, and its
startup trace counted 88,447 relative relocations. The VM's full JSON
collection workload went from 17.721 to 12.626 ms and the interpreter's
from 17.141 to 13.360 ms. The strict CLI gate remained open.
[Hosted production and synthetic run](https://github.com/kujolang/kujo/actions/runs/49302154813).

The [registry candidate at `62b1c1ac`](evidence/ordinary-runtime/registry-historical/)
won 47 of 160 historical-profile comparisons against Blood versus 48
for its paired prior build. Both won all 16 million-entry comparisons.
The historical candidate after both startup source changes was 128,832
bytes smaller than the prior build. It was 7,232 bytes smaller than the
earlier time-zone candidate and retained the 70,422 historical relative
relocations in the loader trace. The actual warm source startup median
was 2.183 ms versus 2.088 ms for the prior Kujo build on this runner.
The existing builtin dispatch coverage test passed.
[Hosted historical run](https://github.com/kujolang/kujo/actions/runs/49305779145).

With [ordinary release features](evidence/ordinary-runtime/registry-release/),
`62b1c1ac` won 60 of 160 synthetic and 84 of 144 production comparisons
against Blood. The paired prior release won 58 and 82 on the same host.
The candidate won 22 of 72 synthetic warm rows, 22 of 72 synthetic cold
rows, and all 16 million-entry rows. It won 54 of 72 production warm rows
and 30 of 72 production cold rows. The one-worker Kujo startup median was
2.279 ms warm and 14.665 ms cold, versus 0.842 ms and 6.125 ms for Blood.
The VM's complete JSON workload improved from 17.873 to 13.579 ms and
the interpreter's from 18.694 to 14.037 ms. Output parity and both
matrix-completeness checks passed. Both strict speed gates failed.
[Hosted release run](https://github.com/kujolang/kujo/actions/runs/49305785705).

The [ordinary suffix candidate at `08c3fdd5`](evidence/ordinary-runtime/suffix-release/)
won 55 of 160 synthetic and 80 of 144 production comparisons against
Blood. Its paired prior release won 56 and 89 on the same host. The
candidate passed output verification and both completeness checks.
Counts in the table use the strict median wall-clock comparison.

| Workload group | `kujo find` wins | Kujo `fd` wins | Paired prior Kujo wins, combined |
| --- | ---: | ---: | ---: |
| Synthetic warm | 5/36 | 20/36 | 24/72 |
| Synthetic cold | 1/36 | 13/36 | 16/72 |
| Million-entry warm | 8/8 | 8/8 | 16/16 |
| Linux and Kubernetes warm | 26/36 | 28/36 | 54/72 |
| Linux and Kubernetes cold | 10/36 | 16/36 | 35/72 |

For warm one-worker startup on the Kujo source fixture, `kujo find`
took 2.224 ms, Kujo `fd` took 0.923 ms and Blood took 0.847 ms. The cold
medians were 16.557 ms, 7.796 ms and 7.578 ms. In the byte-verified
`std.find` collection and JSON workload, the VM median fell from 17.025
to 13.140 ms and the interpreter median fell from 17.327 to 13.381 ms.
Full release `kujo` shrank by 124,160 bytes against the paired baseline.

Linux passed 22 Find, 23 grep, two regex, two JSON, five date, one
builtin registry, and 192 upstream fd comparisons. The Windows x64 job
passed 16 runtime contracts at the same revision, including confined
directory replacement. Both strict speed gates failed.
[Hosted release run](https://github.com/kujolang/kujo/actions/runs/49308081128).

The [ordinary-build RunLedger receipt](evidence/ordinary-runtime/factory/runledger.json)
records the partial qualification outcome. The [strict Spec check](evidence/ordinary-runtime/factory/spec.json)
passed. The [ShipCheck gate](evidence/ordinary-runtime/factory/shipcheck.json)
passed with four warnings.

## Ordinary startup and discovery cost

This pass starts at `ec13a759`. The last ordinary run before the pass won
55 of 160 synthetic and 80 of 144 production comparisons against Blood.
Its loader trace placed 88,447 relative relocations in the ordinary Kujo
executable. The same warm startup fixture took 2.224 ms through `kujo find`
and 0.847 ms through Blood bfd.

Run `native-find-qualification.yml` with `build_features=release` and a
`baseline_revision` of the exact preceding source commit to isolate a
change. The default baseline stays at the integrated `7eb4ba04` revision
for historical reporting. `profile_relocations=true` produces an additional
GNU ld or LLD map after the benchmark. The diagnostic records both binary
hashes. The benchmark uses the ordinary copies and completes independently
of map generation. Relocations are attributed by destination address and
input object. Likely Rust source locations are labeled as estimates.

| Priority | Observed cost | Source change and check |
| --- | --- | --- |
| P1 | Legacy Linux Kujo contains 9,853 pointer relocations for HTML entity keys. | Keep the same upstream entity names, values and PHF ordering in compact static data. Exercise direct lookup and PHF indexing for every entity and prefix, and verify the language tokenizer. |
| P1 | The legacy binary also carries a 2,938-entry Unicode simple case folding table with per-key pointers. It is linked by both native commands. | Keep the original generated Unicode data and use compile-time offsets into a shared scalar array. Compare every folded mapping and run the upstream regex-syntax tests. |
| P2 | Size-only Linux discovery asks for the full metadata structure, and each `std.find` result constructs its own runtime type string. | Tested a size-only `statx` request and restored `statat` after a paired regression. Shared the immutable result labels. Both interfaces preserved equivalent output. |
| P2 | Bounded serial traversal performs a locked atomic increment on every visit. | Use one writer in serial, sorted and confined traversal. Keep the existing atomic increment for parallel workers and exercise cancellation and budget exhaustion in all modes. |

These changes use the existing ordinary release features, capabilities,
CLI arguments and result formats. The scope is native discovery and startup
data reached by the same executable. Other language subsystems and service
integrations are outside this pass except for tokenizer and regex tests that
exercise the changed tables.

The first entity-table implementation rebuilt a PHF map on first use. A
21-round paired Intel macOS component probe measured first lookups at
8.527 microseconds for upstream and 335.222 microseconds for the lazy map.
Direct packed lookup took 10.453 microseconds. The same 700,000 warmed
lookups took 39.059, 37.931 and 37.821 ms, with matching sums of codepoints.
The direct lookup probe executable was 167,736 bytes smaller than the
upstream probe. This isolates the HTML lookup tradeoff and has no weight in
the ordinary Linux benchmark gate.

The [first profiling control](evidence/ordinary-runtime/loader-control/)
built `d3e8ce6d` and `08c3fdd5` on one host. Both Kujo executable pairs
were byte-identical, including the diagnostic relink of `kujo`. They
won 24 and 23 of the 144 synthetic warm and cold comparisons against
Blood. Seven identical VM samples had medians of 8.672 and 9.289 ms.
The map parser expected GNU ld and rejected the runner's LLD map, so this
run ended before the million-entry and production matrices. LLD support
was then verified with a linked x86-64 ELF fixture and the map diagnostic
was moved after benchmark acceptance. [Hosted control](https://github.com/kujolang/kujo/actions/runs/49321256540).

In a separate Intel macOS component probe, both Unicode table versions
produced identical parser output for four representative Unicode regexes.
The packed version took 950.545 ms versus 1,012.730 ms for 4,000
compilations in 17 paired rounds. The probe executable shrank by 306,608
bytes. These numbers cover regex compilation only.

Packing the generated Unicode property aliases removes another set of
per-string relocations from the regex parser. All 149 regex-syntax unit
tests passed, including equality for every upstream property name and
alias. The isolated case-fold-only and alias-inclusive builds produced
identical parser output. Their 4,000-compilation medians in the same
17-round Intel macOS comparison were 493.470 and 490.464 ms. The upstream
build took 514.284 ms. These component timings do not establish a CLI win.

The [case-fold-only increment](evidence/ordinary-runtime/unicode-fold-partial/)
at `464daeba` paired against `413627bb` and beat Blood on 35 of 144 completed
synthetic rows versus 31 for the baseline. The 27 warm and eight cold wins
came with equal outputs. Both binaries were faster than their paired
baseline on 96 of 144 rows combined. One-worker warm startup improved
from 1.958 to 1.889 ms for `kujo find` and from 0.933 to 0.891 ms for Kujo
`fd`. Cold startup was slower, from 13.901 to 14.941 ms and from 6.297
to 6.443 ms respectively. The release binaries shrank by 129,664 and
120,040 bytes. Candidate loader traces counted 75,660 and 8,465 relative
relocations respectively. The same profiler error prevented the remaining
matrices. All 148 regex-syntax tests and the packed HTML entity test
passed on the Linux runner alongside 192 upstream fd comparisons.
[Hosted case-fold trial](https://github.com/kujolang/kujo/actions/runs/49324697750).

The [metadata and label trial](evidence/ordinary-runtime/metadata-release/)
at `8aa6b6a3` won 43 of 160 synthetic and 64 of 144 production comparisons
against Blood. Its paired ordinary baseline won 44 and 67. Both versions
won all 16 million-entry rows. The size-only `statx` path was faster than
the paired `statat` implementation in nine of 32 metadata cases, including
only one of 16 warm cases. Synthetic warm metadata was 2.2% slower by the
median of paired ratios. The experiment was removed from the source. The
unchanged-output language workload improved from 14.860 to 14.634 ms in the
VM and from 15.255 to 14.992 ms in the interpreter with shared result tags.
The 192 differential checks and both matrix completeness checks passed.
[Hosted metadata trial](https://github.com/kujolang/kujo/actions/runs/49322286041).

The [lazy HTML-table trial](evidence/ordinary-runtime/html-lazy-partial/)
at `413627bb` reduced full `kujo` executable size by 409,216 bytes and
the candidate startup trace counted 78,616 relative relocations. Against
its paired source baseline, one-worker `kujo find` startup moved from
2.394 to 2.259 ms warm and from 22.772 to 21.756 ms cold. Blood took
0.992 and 10.763 ms. The candidate won 26 of 144 completed synthetic
rows versus 29 for its baseline. Output equality and all 192 differential
checks passed. This diagnostic run ended at the old map parser. The
final HTML lookup implementation reads the packed table directly.
[Hosted HTML storage trial](https://github.com/kujolang/kujo/actions/runs/49324035758).

The [single-producer budget trial](evidence/ordinary-runtime/budget-release/)
at `a5a1a2b9` kept equivalent output and passed the expanded cancellation
and budget test in serial, parallel, sorted and confined modes. The bounded
language workload went from 15.631 to 15.308 ms in the VM and from 15.879
to 15.949 ms in the interpreter. The CLI won 44 of 160 synthetic and 75 of
144 production comparisons against Blood versus 49 and 66 for the paired
baseline. These CLI workloads use the unbudgeted path. Both versions won
all 16 million-entry comparisons. Output verification and all 192 upstream
fd comparisons passed. [Hosted budget trial](https://github.com/kujolang/kujo/actions/runs/49322971543).

The [combined packed-table release](evidence/ordinary-runtime/loader-packed-release/)
at `5ab60ad1` paired against the ordinary `08c3fdd5` baseline. The warm
one-worker `kujo find` startup median fell from 2.801 to 2.430 ms, while
Blood took 1.132 ms. Its cold startup median increased from 18.098 to
20.470 ms, versus 10.369 ms for Blood. The full executable shrank by
533,632 bytes. The ordinary binary and the LLD diagnostic relink were
byte-identical. The map attributed 75,614 relative relocations in the
executable, and the dynamic loader reported 75,646 across the process.
The earlier ordinary loader trace counted 88,447. The candidate won 53 of
160 synthetic and 77 of 144 production rows, versus 50 and 77 for the
prior build on this host. Both matrices and all outputs verified. The
language collection workload improved from 16.497 to 16.447 ms in the VM
and from 17.783 to 17.185 ms in the interpreter. [Hosted packed release](https://github.com/kujolang/kujo/actions/runs/49328208917).

The [current ordinary source at `a2f3ac27`](evidence/ordinary-runtime/statat-restored-release/)
restored `statat` and was faster than the immediate `statx` baseline in
23 of 32 metadata rows. The complete same-host synthetic score against
Blood was 45 of 160 versus 43 for its baseline. The production score was
67 of 144 versus 65. Both CLI speed gates remain open.

| Current workload | `kujo find` wins | Kujo `fd` wins |
| --- | ---: | ---: |
| Synthetic warm | 5/36 | 20/36 |
| Synthetic cold | 0/36 | 6/36 |
| Million-entry warm | 7/8 | 7/8 |
| Linux and Kubernetes warm | 22/36 | 27/36 |
| Linux and Kubernetes cold | 3/36 | 15/36 |

One-worker warm startup took 1.259 ms for `kujo find`, 0.683 ms for Kujo
`fd`, and 0.616 ms for Blood. Cold startup took 15.119, 8.032, and
7.763 ms respectively. Both current binaries lost the unrestricted
eight-worker million-entry output workload at 221.242 and 225.142 ms
versus 119.176 ms for Blood. All five Kujo and Blood arms had at least
one sample around 220 ms with similar CPU work and file output. All
samples remain in the comparison. The separately verified language
collection was slower than the immediate baseline on this run, at
8.504 versus 7.935 ms in the VM, and 8.345 versus 8.049 ms in the interpreter.

Relative to `08c3fdd5`, current ordinary binary sizes are smaller by 581,760
bytes for `kujo` and 163,912 bytes for Kujo `fd`. The loader traces fell from
88,447 to 73,952 relative relocations for `kujo`, and from 11,399 to 6,770
for Kujo `fd`. Linux passed 22 Find, 23 grep, 149 regex syntax, one entity
table, two regex suffix, two JSON, five date, one builtin registry, and 192
upstream fd checks. Both paired Kujo builds passed tokenizer assertions through
both runtime engines, and both benchmark matrices were complete with verified
outputs. [Windows x64](evidence/ordinary-runtime/statat-restored-windows/)
passed 16 runtime contracts including the directory replacement race.
[Hosted current release](https://github.com/kujolang/kujo/actions/runs/49333246118).

The [property-alias increment](evidence/ordinary-runtime/unicode-alias-release/)
at `14a89728` paired against `5ab60ad1`. The candidate won 53 of 160
synthetic and 70 of 144 production comparisons against Blood, versus 50 and
62 for its baseline. Packed aliases reduced the ordinary executables by
another 47,744 and 44,848 bytes respectively. On the one-worker Kujo-source
startup row, Kujo `fd` took 0.800 ms warm and 10.700 ms cold, versus Blood
at 0.824 and 10.922 ms. The paired Kujo `fd` baseline took 0.845 and
11.414 ms on that fixture. Both `kujo find` startup comparisons still trailed
Blood. The byte-verified language workload improved from 10.831 to 10.058
ms in the VM and from 11.351 to 10.978 ms in the interpreter. Both matrices,
all 192 fd comparisons and the Windows runtime contracts verified. Both
strict speed gates failed. [Hosted alias trial](https://github.com/kujolang/kujo/actions/runs/49330337568).

The [startup pass RunLedger](evidence/ordinary-runtime/factory-startup/runledger.json)

records partial qualification and binds the raw evidence to the archived

revision. The [strict Spec check](evidence/ordinary-runtime/factory-startup/spec.json)

and [ShipCheck gate](evidence/ordinary-runtime/factory-startup/shipcheck.json)

passed. ShipCheck reported four warnings.

## Parallel traversal and output qualification

The ordinary release baseline is `a2f3ac275240111d2b8560f5419bfdc83fecd426`.
These candidates keep the default release features, Linux compatibility floor,
benchmark commands, output destinations and workload matrix.

| Change | Expected effect | Executable check |
| --- | --- | --- |
| Begin eligible single-root walks on the caller and start peers when the frontier branches or the initial directory budget expires. Transfer pending work, buffers and the visitor into the pool. | Eliminate worker startup for flat walks and avoid idling workers during initial root setup. | Count visitor construction on flat and branching fixtures. Compare emitted paths and run Find and grep contracts. |
| Prepare a bounded list of file-rule matchers in precedence order for each eligible directory. Use the general matcher for absolute parents, overrides, types and deeper rule stacks. | Resolve repository boundaries and ignore category precedence per directory. | Exercise nested repositories, parent anchors, hidden whitelists, native paths and all upstream fd comparisons. |
| Start a bounded output queue after sustained parallel NUL output. A dedicated writer drains complete records and returns reusable buffers. Closing the output receiver stops producers. | Overlap stdout writes with traversal while keeping queued bytes bounded by worker and buffer limits. | Verify all output records and termination after an output reader closes. Compare equivalent output sets on the full release matrix. |

The qualifying workflow is `native-find-qualification.yml` with
`build_features=release` and the exact baseline SHA above. Its strict speed
gate includes both executables and all warm, cold, startup, million-entry,
and production comparisons.

| Ordinary paired trial | Synthetic wins against bfd | Production wins against bfd |
| --- | ---: | ---: |
| [Lazy worker startup](evidence/ordinary-runtime/architecture/bootstrap-cd213de6.md) | 72/160 versus paired 72/160 | 89/144 versus paired 83/144 |
| [Prepared ignores and queued output](evidence/ordinary-runtime/architecture/pipeline-52d82633.md) | 50/160 versus paired 49/160 | 75/144 versus paired 74/144 |
| [Shared walker preparation](evidence/ordinary-runtime/architecture/architecture-b76d872f.md) | 54/160 versus paired 58/160 | 68/144 versus paired 65/144 |

The paired output-queue runs lost the eight-worker unrestricted
million-entry listing to their respective Kujo baselines through both
executables. The first run took 283.995 and 282.617 ms through `kujo find`
and standalone Kujo `fd`. Its baseline took 279.727 and 279.442 ms. The
second run took 225.648 and 222.740 ms versus 221.781 and 220.544 ms.
`bedc3ee2` restored direct writes of bounded, complete-record chunks.

The later Linux scheduler at `5d871757` releases eligible sibling work
while the caller reads the root directory. The caller keeps its directory
descriptor, directory-record buffer and visitor. The root test covers a
flat directory, a two-branch directory and a frontier larger than the
worker queue's inline descent threshold. Basename-only ignore scopes use
the compiled pattern strategies on borrowed directory records. Anchored
and mixed scopes retain path matching.

The [Linux component diagnostics](evidence/ordinary-runtime/architecture/frontier-component-diagnostics.tar.gz)
used Rust 1.96.0 and the same direct writer on both scheduler variants.
All 96 fd differential checks passed, as did the targeted frontier test.
The wide corpus has 4,096 sibling directories with four files each.
Every comparable output verified. These are eight-worker medians from
the two-vCPU Linux guest.

| Cache | Workload | Earlier scheduler (ms) | Early frontier release (ms) | Blood bfd (ms) |
| --- | --- | ---: | ---: | ---: |
| Warm | Default | 53.266 | 35.671 | 39.922 |
| Warm | Unrestricted output | 52.742 | 34.947 | 39.593 |
| Warm | Extension | 53.233 | 37.530 | 40.924 |
| Warm | Traversal only | 49.116 | 33.481 | 37.337 |
| Guest cold | Default | 810.782 | 222.746 | 220.371 |
| Guest cold | Unrestricted output | 588.705 | 182.482 | 190.351 |
| Guest cold | Extension | 838.488 | 201.427 | 220.303 |
| Guest cold | Traversal only | 1,271.959 | 234.673 | 275.587 |

The earlier component had SHA-256
`cdcde484f29244a045966b0148294c5b1baf0735c786cc2751d34b77dc3b29ee`.
The early-release component had SHA-256
`78b1374a9361cc788bfd47e4c2e11e540edd2b067d6da7925834e81d48400d62`.
A warm control compared two copies of the earlier binary using the
same benchmark commands. The copies won 24 and 23 of 36 against Blood.
The full ordinary release workflow now measures the wide fixture with
`--layout wide --entries 16384` in addition to the existing matrices.

The [borrowed basename trial](evidence/ordinary-runtime/architecture/fast-leaves-dc0031a9.md)
at `dc0031a9` won 54 of 160 synthetic comparisons and 80 of 144
production comparisons against Blood. Its paired ordinary baseline won
51 and 74. Both commands swept the 16 million-entry comparisons. Linux
passed 24 Find and 23 grep contracts, including the anchored ignore
fallback test. All 192 upstream fd comparisons and all 16 Windows
runtime contracts passed. [Hosted run](https://github.com/kujolang/kujo/actions/runs/49353180460).

The [direct-output trial](evidence/ordinary-runtime/architecture/direct-leaves-bedc3ee2.md)
at `bedc3ee2` won 62 of 160 synthetic and 82 of 144 production
comparisons against Blood. Its paired baseline won 59 and 76. Both
commands won all 16 million-entry comparisons. The eight-worker
unrestricted million-entry wall times were 139.395 and 138.743 ms, with
paired Kujo medians of 138.044 and 137.486 ms. Blood took 167.363 ms.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49357437742).

The [early-frontier ordinary release](evidence/ordinary-runtime/architecture/frontier-cbb37a1a.md)
at `cbb37a1a` ran on hosted Linux x64 with the default release features
and the opt-in fd target. Each entry counts strict wins against Blood
bfd 0.1.2. The paired baseline is `a2f3ac27` from the same runner.

| Matrix | Early frontier | Paired baseline |
| --- | ---: | ---: |
| Synthetic, including million entries | 48/160 | 49/160 |
| Linux and Kubernetes production trees | 69/144 | 59/144 |
| Wide sibling frontier, warm | 16/16 | 16/16 |
| Wide sibling frontier, cold | 6/16 | 7/16 |

On the warm eight-worker unrestricted wide listing, medians were
7.439 ms through `kujo find`, 6.500 ms through Kujo `fd`, and 9.182 ms
through Blood. The paired Kujo medians were 7.466 and 6.520 ms. Cold
medians were 79.676, 67.974, and 70.023 ms respectively. Warm startup on
the one-worker Kujo-source fixture was 1.331, 0.666, and 0.645 ms. Cold
startup was 15.337, 7.983, and 8.315 ms.

Both executables lost the unrestricted eight-worker million-entry
median at about 230 ms against Blood's 118.919 ms. Their paired baselines
took 105.670 and 106.129 ms. The observed wall times ranged from 102 to
371 ms across the compared arms, with each Kujo arm keeping similar CPU
time across rounds. The raw reports preserve every timed sample.

Linux passed 24 Find, 23 grep, and 192 upstream fd checks. The VM and
interpreter produced identical structured discovery output. Windows x64
passed all 16 runtime contracts, including directory replacement during
confined descent. The Intel Mac dependency suites passed 222 ignore
and 360 globset tests. The [raw reports and logs](evidence/ordinary-runtime/architecture/frontier-cbb37a1a.tar.gz)
include warm and cold runs, the two language workloads, binary
checksums, and local strict gate checks for all three matrices. The
strict speed gate remains open. [Hosted run](https://github.com/kujolang/kujo/actions/runs/49359740523).

The [RunLedger receipt](evidence/ordinary-runtime/architecture/frontier-runledger.json)
records partial qualification. The [Factory and macOS test evidence](evidence/ordinary-runtime/architecture/frontier-factory-checks.tar.gz)
contains the strict Spec pass, ShipCheck gate pass with four warnings,
and both macOS dependency suites.

## Startup data layout trial

The paired ordinary release baseline is `cbb37a1a51a1899621e2ce3d45ca270a723f8e78`.
Its warm one-worker source startup took 1.331 ms through `kujo find` and
0.666 ms through Kujo `fd`. Blood bfd 0.1.2 took 0.645 ms. Loader
diagnostics reported 73,951 and 5,460 relative relocations for those Kujo
executables and 1,205 for Blood.

This trial uses compile-time offsets into static storage for Unicode class
range lookup. The parser retains binary search and borrowed ranges. The
shared file-type catalog stores names, aliases, and globs as a single
static string and reads them when grep requests type definitions. Tests
compare every generated Unicode class, alias, and glob with its source
definition. The ordinary release feature set and Linux loader floor apply
to both builds. The qualification workflow compares both executables on the
complete synthetic, production, and wide-directory matrices.

The JWT provider trial switches to jsonwebtoken's maintained RustCrypto
backend. Kujo continues to use the existing HS256 encoder, decoder, and
claim validation. The dependency graph drops AWS-LC. The Linux qualification
exercises Kujo's JWT contracts, including a fixed interoperable HS256 token.
This measures the effect of linked authentication code on an ordinary
full-feature process that starts a filesystem search.

The scoped HS256 trial keeps jsonwebtoken's parsing and validation and
passes Kujo's existing HMAC-SHA256 primitive to the operation. It honors
a provider already chosen by an embedding application. The ordinary
binary need only link the signing algorithm exposed by Kujo's JWT
builtins. This trial compares that arrangement with the original
ordinary release baseline.

## Ordinary Linux runtime startup

The runtime startup trials use the default Cargo release features plus
`find-fd`, Rust 1.96.0, upstream fd 10.5.2, and Blood bfd 0.1.2. They
use the same workload, output and cache procedure for every arm. Each
paired baseline runs on the same host as its candidate. The
[previous qualification](https://github.com/kujolang/kujo/blob/0238087a1a6591e85cf4220ee8c0b27072fc9a44/docs/find/verification.md)
records the full results for the scoped HS256 baseline.

The [initial deferred-tracing trial](evidence/ordinary-runtime/runtime-startup/tracing-initial-scores.md)
at `49608ee8` put HTTP and other runtime tracing metadata behind
first use. The measured executable and attribution link had the same
SHA-256. Its executable-relative relocation count fell from 68,267 to
65,821. Warm loader cycles on the diagnostic startup invocation were
231,267 and 231,207, respectively. The number of warm minor faults was
458 and 462. The main binary grew from 48,768,904 to 49,075,848 bytes.

The full CLI won 47 of 168 comparisons and standalone Kujo fd won
109 of 168. The paired baseline won 52 and 100, respectively. Both
commands lost one of their eight million-entry comparisons. Warm
Kujo-source startup took 1.257 ms through `kujo find`, 0.642 ms
through Kujo fd, and 0.620 ms through bfd. Cold startup took 14.442,
7.529, and 7.766 ms. All scheduled outputs verified.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49393900611).
[Raw results and loader attribution](evidence/ordinary-runtime/runtime-startup/tracing-initial.tar.gz).

The [inactive-span trial](evidence/ordinary-runtime/runtime-startup/tracing-inactive-scores.md)
at `95fe8653` avoided metadata initialization for disabled spans when
the log bridge is off. Its full CLI and standalone won 42 and 101
comparisons, respectively, against 43 and 108 for the paired baseline.
The full CLI still had 65,821 executable-relative relocations. On that
host, the source fixture took 1.386 ms warm and 14.174 ms cold through
`kujo find`. The same-host baseline took 1.350 and 14.160 ms, and
Blood took 0.650 and 8.087 ms. All scheduled outputs verified.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49394937707).
[Raw results and loader attribution](evidence/ordinary-runtime/runtime-startup/tracing-inactive.tar.gz).

A separate Intel macOS tracing probe used the pinned crates and six
balanced execution orders, with 54 samples per arm and operation. The
direct publication code restored enabled-event time from 17.916 ns
with the deferred getter to 15.354 ns, versus 15.710 ns with eager
metadata. Disabled spans took 3.689 ns with direct publication versus
2.830 ns with eager metadata. These measurements cover tracing
overhead and are separate from Linux Find qualification.
[Probe source, samples and Factory checks](evidence/ordinary-runtime/runtime-startup/local-checks.tar.gz).

The [shared Rust zlib trial](evidence/ordinary-runtime/runtime-startup/rust-zlib-scores.md)
at `72b5514c` removed `libz.so.1` from the full executable's
`DT_NEEDED` entries. MySQL retains compressed connections and uses
the zlib-rs implementation already selected by ZIP. Its full executable
grew by 100,480 bytes and had 66,067 executable-relative relocations,
versus 65,821 in its paired baseline. The standalone executable had
already linked without `libz.so.1`.

On the matched source startup fixture the full CLI took 1.474 ms warm
and 12.682 ms cold. The paired baseline took 1.481 and 14.803 ms,
and Blood took 0.666 and 8.132 ms. Cold loader time in the separate
diagnostic fell from 2,196,955 to 1,635,234 cycles. The full CLI and Kujo
fd won 51 and 97 comparisons, versus 49 and 109 in the paired baseline.
All scheduled outputs verified. Five release ZIP tests passed, along
with the database workflow's compressed MySQL 8.4 and MariaDB 10.11
connections in both Kujo engines.
[Hosted benchmark](https://github.com/kujolang/kujo/actions/runs/49396655410).
[Database verification](https://github.com/kujolang/kujo/actions/runs/49398304494).
[Raw results and loader attribution](evidence/ordinary-runtime/runtime-startup/rust-zlib.tar.gz).

The [direct metadata publication trial](evidence/ordinary-runtime/runtime-startup/published-metadata-scores.md)
at `4632b3f9` completes the four ordinary release runs. It won 159
of 336 comparisons against Blood and its paired baseline won 154.
The full CLI won 50 of 168 and standalone Kujo fd won 109 of 168.
All seven reports were complete and all scheduled outputs verified.
The speed gate failed.

| Source startup | kujo find | Paired kujo find | Kujo fd | Paired Kujo fd | Blood bfd | Upstream fd |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Warm median (ms) | 1.335 | 1.334 | 0.662 | 0.651 | 0.638 | 1.041 |
| Cold median (ms) | 12.398 | 13.061 | 7.910 | 9.268 | 7.897 | 11.954 |

The ordinary CLI dispatches Find before initializing the runtime or
parsing with Clap. The latest exact-byte linker map still attributes
66,072 executable-relative relocations across 325 destination pages.
The main Kujo object contributes 8,208, OpenSSL's object database
4,326, Cranelift code generation 2,632, and SQLite 1,649. The
standalone binary has 4,504 executable-relative relocations and bfd
has 1,205. The local tracing and archive changes leave most of the
full CLI's loader work in place.

Linux passed 24 Find and 23 grep contracts, the 192 upstream fd
comparisons, five archive checks, and the concurrent tracing test.
The VM and interpreter produced identical structured discovery
output. Windows passed 16 contracts, including directory replacement
during confined descent. The [RunLedger receipt](evidence/ordinary-runtime/runtime-startup/runledger.json)
records partial qualification and recovery of local evidence after a
host restart.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49397474048).
[Raw results and loader attribution](evidence/ordinary-runtime/runtime-startup/published-metadata.tar.gz).

## OpenSSL object tables and whole-program optimization

The pinned OpenSSL object database contributed 4,326 executable-relative
relocations to `4632b3f9`. The packed table in `ffbfd5d3` stores the same
builtin NIDs, names, and DER bytes in immutable static data. It stores
offsets instead of pointers and leaves dynamic object registration in
OpenSSL. The subsequent compact-index change keeps short-name and long-name
searches on separate 16-bit offset arrays.

The [Intel macOS diagnostic](evidence/ordinary-runtime/loader-tables/openssl-local.tar.gz)
compared all 1,492 valid builtin objects and exercised dynamic
registration for both packed layouts. The compiler emitted 4,326 data
relocations for the original object file and zero for the packed table.
This diagnostic uses the pinned OpenSSL source and the same compiler flags
for all arms. It is separate from the Linux qualification.

| OID diagnostic | Upstream | Initial packed table | Compact indices |
| --- | ---: | ---: | ---: |
| Record access (ns) | 8.868 | 10.843 | 7.453 |
| Short-name lookup (ns) | 219.513 | 261.023 | 218.168 |

Each median has 42 samples across six balanced arm orders. The probe
verified matching result checksums. The [database-provider run](https://github.com/kujolang/kujo/actions/runs/49417060786)
passed the MySQL, MariaDB, and PostgreSQL TLS contracts with the initial
packed table.

The same ordinary Cargo build command also tests a source revision with
whole-program LTO as its default release profile. Both the whole-program
and thin-LTO builds keep the full runtime feature set, Linux loader
requirements, and executable interface.

The [initial packed-table build](evidence/ordinary-runtime/loader-tables/oid-tables-scores.md)
at `ffbfd5d3` won 69 of 168 full CLI comparisons and 124 of 168
standalone comparisons. Its paired baselines won 64 and 116. Warm
source startup improved from 2.120 to 2.031 ms through the full CLI,
against Blood's 0.980 ms. Cold startup rose from 16.591 to 17.865 ms,
against Blood's 8.406 ms. Linux verified all 1,492 OIDs. All scheduled
outputs verified and the strict speed gate failed.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49417053136).
[Raw results](evidence/ordinary-runtime/loader-tables/oid-tables.tar.gz).

The [thin-LTO compact-index build](evidence/ordinary-runtime/loader-tables/oid-split-scores.md)
at `44c8c6e6` had 61,744 executable-relative relocations, down from
66,072 in its paired baseline. The loader diagnostic recorded 439
warm minor faults, down from 460. The measured `kujo find` executable
was 88,832 bytes smaller.

Warm source startup improved from 1.225 to 1.182 ms for the full
CLI. Blood took 0.636 ms. Cold source startup improved from 11.855 to
11.608 ms, against Blood's 7.687 ms. The full CLI won 48 of 168
comparisons and Kujo fd won 110 of 168. Their paired baselines won 50
and 115. Output equivalence passed for all work. The speed gate failed.
Linux verified all 1,492 OIDs, and the separate [provider checks](https://github.com/kujolang/kujo/actions/runs/49418743540)
passed for MySQL, MariaDB, and PostgreSQL TLS.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49418737461).
[Raw results](evidence/ordinary-runtime/loader-tables/oid-split.tar.gz).

The [whole-program LTO control](evidence/ordinary-runtime/loader-tables/oid-fat-lto-scores.md)
at `19426a70` used the initial packed table in both arms. The full CLI
went from 61,744 to 49,259 executable-relative relocations. Its warm
source startup went from 1.879 to 1.701 ms and cold startup from
19.039 to 15.442 ms. Blood took 0.938 and 10.255 ms. On both startup
cases standalone Kujo fd beat Blood. The full CLI won 53 of 168
comparisons and standalone won 117 of 168. The paired baselines won
51 and 113. All outputs verified and the strict speed gate failed.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49417331639).
[Raw results](evidence/ordinary-runtime/loader-tables/oid-fat-lto.tar.gz).

The [combined build](evidence/ordinary-runtime/loader-tables/oid-combined-scores.md)
at `dd9d4adc` uses the compact indices and whole-program LTO through
the default Cargo release profile. Its exact-byte linker maps record
49,259 executable-relative relocations for `kujo` and 2,730 for Kujo
fd, down from 66,072 and 4,504 in the paired baseline. The relocation
destinations occupy 247 and 16 pages. The full binary is 2,950,528
bytes smaller. Its warm loader diagnostic recorded 372 minor faults,
down from 459.

| Kujo-source startup | kujo find | Paired kujo find | Kujo fd | Paired Kujo fd | Blood bfd | Upstream fd |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Warm median (ms) | 1.215 | 1.373 | 0.591 | 0.648 | 0.643 | 1.040 |
| Cold median (ms) | 11.519 | 12.528 | 7.653 | 8.031 | 8.223 | 12.445 |

The full CLI won 49 of 168 comparisons and Kujo fd won 122 of 168.
The paired scores were 50 and 107. Both commands lost one
million-entry comparison. All 336 comparisons had verified results.
The strict gate failed on wall time. Linux passed 24 Find, 23 grep,
192 upstream fd comparisons, five ZIP checks, and the 1,492-object
comparison. Both Kujo runtimes produced the same structured data.
Windows passed all 16 runtime contracts, including directory
replacement during confined descent.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49419678334).
[Raw results and both linker maps](evidence/ordinary-runtime/loader-tables/oid-combined.tar.gz).

The [RunLedger receipt](evidence/ordinary-runtime/loader-tables/runledger.json)
records partial qualification across four complete paired runs. The
standalone profile's remaining Rust source locations are led by
regex-automata, regex-syntax, and aho-corasick. The full executable
still has large relocation groups from the merged Rust link and
OpenSSL's provider code.

## What separates Blood bfd and ordinary Kujo

Blood describes directory work stealing, buffered output, and a direct
search for regex patterns that contain only literal characters. Kujo's
shared walk already schedules directory work across workers and publishes
buffered output. The Find engine also lowered some anchored expressions,
but short unanchored literals still reached the general regex compiler.
Blood documents ASCII-only case folding and a fixed depth limit. Kujo
keeps Unicode folding and its own depth and confinement contracts.
[Blood's implementation and compatibility notes](https://blood-lang.org/bfd).

The paired combined build above gives a control for the startup
difference. Both Kujo commands enter the same Find engine. At one
worker on the source tree, standalone startup was 0.591 ms and the
full CLI took 1.215 ms. Blood took 0.643 ms. The executables were
4,169,104, 46,263,944, and 1,805,328 bytes, respectively. Linux applied
2,730, 49,259, and 1,205 executable-relative relocations. The full
executable incurred 372 warm minor faults in the separate startup
diagnostic, against 105 for standalone and 142 for Blood. Its early
dispatch avoids VM and Tokio initialization. The loader still prepares
the full executable before dispatch.

| Warm source fixture, one worker | kujo find (ms) | Kujo fd (ms) | Blood bfd (ms) |
| --- | ---: | ---: | ---: |
| Version | 1.215 | 0.591 | 0.643 |
| First result | 1.320 | 0.654 | 0.677 |
| Default discovery | 1.902 | 1.105 | 1.015 |
| Unrestricted listing | 1.513 | 0.800 | 0.797 |
| Extension filter | 1.480 | 0.785 | 0.828 |
| Regex filter | 1.407 | 0.780 | 0.834 |

Standalone has a residual default-walk gap even on a host where its
startup is faster. The unrestricted listing is within 0.003 ms on
that warm fixture. The difference warrants tracing repository and
ignore setup before revising the worker scheduler. The million-entry,
eight-worker unrestricted wall times also require caution. The
candidate's full CLI rounds were 108, 224, and 226 ms. Blood took
120, 119, and 223 ms. Candidate median CPU time was about 383 ms
and Blood's was about 440 ms. The published wall medians remain
the acceptance result, and the per-round data show why a single
ratio cannot identify a traversal bottleneck.
[Matched timings and loader evidence](evidence/ordinary-runtime/loader-tables/oid-combined.tar.gz).

The literal trial lowers short, unanchored case-sensitive literals
to byte search. Its ASCII folded matcher keeps expressions with
non-ASCII simple folds on the Unicode regex path. The literal workload
runs separately from the established 336 comparisons. The ordinary
release also tests size optimization for selected JIT compiler and
PDF libraries. Both programs keep the default release capabilities
and the same Linux package shape. The optional syscall diagnostic
runs after timing and records startup, default discovery, and
unrestricted listing on the same source fixture.

A [local matcher diagnostic](evidence/ordinary-runtime/literal-loader/local-checks.tar.gz)
compared the Rust pattern code extracted from the two revisions on an
Intel Mac. In ten alternating samples per implementation, its short
case-insensitive literal took 81.749 ns per name through the previous
matcher and 30.241 ns through the candidate. Both arms matched 450,000
names per sample. The differential test compared the shortcuts against
Unicode regex behavior, including Kelvin sign, long s, and malformed
native path bytes.

### Ordinary release results

Run `49432299222` tested `26449819` against the paired `dd9d4adc`
baseline with the ordinary Linux release feature set. All 336 comparisons
verified their outputs against fd 10.5.2. Full Kujo won 53 of 168
comparisons against Blood bfd 0.1.2, and standalone Kujo fd won 138.
The paired baseline won 54 and 125. Standalone won all 16 startup rows.
Full Kujo lost all 16 startup and all 16 first-match rows. The wall-time
gate failed.

| Workload, median in ms | kujo find | Paired kujo find | Kujo fd | Paired Kujo fd | Blood bfd | Upstream fd |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Warm source startup, one worker | 1.070 | 1.062 | 0.588 | 0.627 | 0.625 | 0.968 |
| Cold source startup, one worker | 12.361 | 13.254 | 8.596 | 7.487 | 8.703 | 13.377 |
| Warm default discovery, one worker | 1.809 | 1.687 | 1.079 | 1.029 | 0.999 | 3.394 |
| Warm unrestricted listing, one worker | 1.323 | 1.283 | 0.780 | 0.753 | 0.775 | 1.785 |
| Warm 30,000-entry literal, one worker | 9.349 | 10.300 | 8.626 | 9.294 | 9.596 | 20.166 |
| Warm 30,000-entry literal, eight workers | 5.506 | 6.510 | 4.819 | 5.689 | 5.406 | 12.460 |
| Warm million-entry unrestricted listing, eight workers | 220.596 | 106.023 | 192.961 | 105.617 | 119.743 | 207.479 |

The literal rows are a separate diagnostic. They verified the same outputs
and improved for both candidate commands versus their same-host baselines.
For the eight-worker million-entry listing, both candidate commands and
Blood had individual samples near 220 ms. Fast samples were 105 ms in both
Kujo commands and 118 ms in Blood. Median total child CPU time was 383 ms
for full Kujo, 386 ms for standalone, and 438 ms for Blood. The median
wall-time loss is reproducible across consecutive runs. The spread
justifies tracing worker progress and output writes before assigning the
loss to a particular part of the walker.

The full binary shrank from 46,263,944 to 44,969,096 bytes. Executable-relative
relocations increased from 49,259 to 49,620 and touched 248 pages. The
standalone binary had 2,732 relocations, and Blood had 1,205. The full
binary's warm version invocation incurred 373 minor faults, compared
with 104 for standalone and 144 for Blood. Size optimization of these
compiler and PDF libraries delivered no source-tree warm startup gain
on the paired run. The JIT and PDF probes verified functionality.
Their runtime throughput was outside this benchmark.

The syscall profiles made 30 `getdents64` calls per tool in both source
walks. Enabling default ignore rules added 35 calls to each Kujo
command and 33 to Blood. In standalone Kujo this included 17 additional
`open` and six `statx` calls. Blood added 15 `openat` and six
`readlink` calls. These counts do not explain the default-run margin
by themselves. A targeted follow-up can time ignore file loading and
rule matching separately. Full Kujo's startup penalty persists on
`--version`, before the filesystem walk. Closing that gap requires
reducing the loader work tied to unrelated runtime features or moving
it behind those features' first use while keeping the ordinary release
interface and support floor.

Linux passed 24 Find tests, 23 grep tests, 192 fd differential cases,
five ZIP tests, the OpenSSL object comparison, and the JIT and PDF
probes. Windows passed all 16 Find contracts. Both platforms passed the
directory replacement regression during confined descent. The VM and
interpreter emitted identical structured results.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49432299222).
[Complete scorecard](evidence/ordinary-runtime/literal-loader/scores.md).
[Raw evidence](evidence/ordinary-runtime/literal-loader/run-49432299222.tar.gz).
[RunLedger receipt](evidence/ordinary-runtime/literal-loader/runledger.json).

## Output contention and deferred OpenSSL diagnostics

The output trial keeps each parallel worker's pending records in a bounded
buffer. If another worker is writing at the normal 64 KiB threshold, the
worker can keep traversing until its pending buffer reaches 128 KiB, then
wait. Each write still runs under the shared output lock. The new unit test
holds that lock while exercising the first threshold and then verifies that
the second flush emits all complete NUL-delimited records. The Linux
measurement launcher also records both kinds of child context switch from
the existing `wait4` call.

A Linux guest probe compared isolated builds of the shared Find source,
with the same compiler and output destination for each arm. In eleven
Rust 2021 samples, the eight-worker full listing took 307.130 ms with the
baseline and 315.433 ms with the trial. Blood took 345.750 ms. The trial's
median voluntary context switches fell from 168 to 125. An earlier probe
built with Rust 2024 took 296.926 ms before and 282.564 ms after. The
wall-time improvement did not repeat. In separate Rust 2021 syscall
traces, the number of futex calls fell from 484 to 134, writes fell from
856 to 744, and the directory calls stayed at 30,164. Both probe builds
verified complete output against upstream fd. The twelve isolated Find
unit tests passed. An optimistic work-stealing trial also passed output
verification and took longer than its paired baseline in both the listing
and traversal-only workloads. It was left out of the candidate.
[Local probes](evidence/ordinary-runtime/output-contention/local-probes.tar.gz).

The OpenSSL trial packs the pinned generated diagnostic strings and their
reason codes into immutable text and offset tables. Each table publishes
the original records through OpenSSL's once primitive on first registration.
This removes ELF pointer fixups tied to diagnostics without changing the
supported messages. In a Linux x64 translation-unit comparison, all 1,815
enabled reasons matched by code and string across concurrent registration.
The original objects contained 1,815 absolute data relocations. The
converted objects contained zero. The ten compression reasons were outside
the compiled OpenSSL feature set. The separate packed static OpenSSL build
passed the TLS context, invalid PEM, and dynamic error-registration probe.
[Local checks](evidence/ordinary-runtime/packed-errors/local-checks.tar.gz).

### Ordinary output contention qualification

Run `49571798326` compared `3ca675c4` with `26449819`. The
full CLI won 71 of 168 comparisons against Blood, and standalone
Kujo fd won 135. The paired baseline won 73 and 137. Both builds
won every million-entry comparison. All 336 outputs matched the
fd oracle. The strict wall-time gate failed.

| Eight-worker million-entry listing | kujo find | Paired kujo find | Kujo fd | Paired Kujo fd | Blood bfd |
| --- | ---: | ---: | ---: | ---: | ---: |
| Median wall time (ms) | 319.811 | 319.088 | 314.898 | 313.880 | 338.392 |
| Median child CPU time (ms) | 545.245 | 546.162 | 542.702 | 546.060 | 622.607 |
| Median voluntary context switches | 117 | 194 | 85 | 194 | 239 |

The parallel writer reduced voluntary context switches in the
full qualification too. The same-host wall medians remained within
about 1 ms of their paired baseline. The full CLI's warm source
startup was 1.502 ms versus 1.476 ms for the baseline, 0.751 ms
for standalone Kujo fd, and 0.811 ms for Blood. This trial isolated
output contention while leaving startup as the larger gap.

Linux passed 24 Find and 23 grep tests and all 192 upstream fd
comparisons. Windows passed all 16 Find contracts, including confined
directory replacement. The VM and interpreter emitted the same
structured results.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49571798326).
[Complete scorecard](evidence/ordinary-runtime/output-contention/scores.md).
[Raw evidence](evidence/ordinary-runtime/output-contention/run-49571798326.tar.gz).
[RunLedger receipt](evidence/ordinary-runtime/output-contention/runledger.json).

### Ordinary packed diagnostics qualification

Run `49577271403` compared `6a5f87ea` against `3ca675c4` on the
ordinary release. The full CLI won 57 of 168 comparisons against
Blood and standalone Kujo fd won 124. The paired baseline won 51
and 132. All 336 outputs matched the upstream fd oracle. Both
candidate commands won all eight million-entry comparisons. The
strict wall-time gate failed.

| Median in ms | kujo find | Paired kujo find | Kujo fd | Paired Kujo fd | Blood bfd | Upstream fd |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Warm source startup, one worker | 1.022 | 1.044 | 0.606 | 0.579 | 0.621 | 0.970 |
| Cold source startup, one worker | 10.591 | 11.214 | 6.894 | 6.980 | 7.676 | 11.888 |
| Warm source first result, one worker | 1.109 | 1.129 | 0.618 | 0.628 | 0.659 | 1.442 |
| Warm source default discovery, one worker | 1.599 | 1.566 | 1.007 | 1.019 | 0.974 | 3.291 |
| Warm million-entry unrestricted listing, eight workers | 222.728 | 222.577 | 222.465 | 101.391 | 223.196 | 220.811 |

The full executable's relative relocations fell from 49,621 to 47,812.
The linker maps match the timed executable hashes for both commands.
The full binary shrank by 49,408 bytes, and warm minor faults in the
separate version diagnostic fell from 374 to 362. Standalone's count
was 2,733 in both builds. The full binary's remaining loader work
still precedes the first filesystem access.

The isolated pinned OpenSSL check alternated 31 first-initialization
samples per library. Median initialization went from 1.139 ms before
packing to 1.313 ms after packing. Each sample verified an error
lookup after initialization. This cost belongs to OpenSSL's first
use. The same Linux guest separately attributed the largest SQLite
object relocation groups to the extension API (274), opcode names
(191), and builtin functions (181).
[Runtime probes](evidence/ordinary-runtime/packed-errors/runtime-probes.tar.gz).

Linux passed 24 Find and 23 grep tests, 192 fd comparisons, five ZIP
tests, the 1,492-object OpenSSL comparison, the error registration
and TLS probe, and the PDF and JIT checks. Windows passed all 16
Find contracts. Both platforms verified confined directory replacement.
Both language runtimes returned the same structured results.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49577271403).
[Complete scorecard](evidence/ordinary-runtime/packed-errors/scores.md).
[Raw evidence](evidence/ordinary-runtime/packed-errors/run-49577271403.tar.gz).
[RunLedger receipt](evidence/ordinary-runtime/packed-errors/runledger.json).

## Deferred language CLI in the ordinary GNU/Linux release

The normal locked release build embeds the language runtime in a
read-only ELF load segment. Native Find and grep dispatch before the
runtime is opened. Linux loads the image on the language CLI path in the
same process, and Cargo still installs one executable. The original
bundled launcher experiments remain reproducible from their recorded
revisions.

A stand-in runtime built with the same build script and image loader
exercised installation, executable relocation, exit statuses, the older
memory-file flags, and the private-file fallback with and without procfs.
It verified runtime dispatch by syscall trace and verified the native
path without a runtime memory file.
[Loader review](evidence/ordinary-runtime/deferred-cli/loader-review.md).
[Local loader probe](evidence/ordinary-runtime/deferred-cli/loader-probe.tar.gz).

The shared Linux walk was also tested with a 32 KiB directory page
and with growth from 8 KiB to 32 KiB after draining two pages. On an
isolated Linux guest, both candidates preserved the complete fd output.
On a flat 65,536-entry directory their one-worker listing traces used
82 and 83 `getdents64` calls, compared with 323 at 8 KiB. Median wall-time
changes varied by workload. The adaptive trial improved eight-worker
wide listing from 32.647 to 31.558 ms and regressed one-worker wide
listing from 24.415 to 25.600 ms in the same series. Both trials are
recorded separately from the ordinary release.
[Directory page probes](evidence/ordinary-runtime/deferred-cli/directory-page-probe.tar.gz).

The loader's bounded-copy follow-up writes the image in 1 MiB chunks
and discards each copied range of whole source pages from the process
mapping. In a stand-in executable with a 40 MiB image, fifteen paired
samples returned the same output. Median child peak RSS went from
42.70 MiB to 2.99 MiB. Wall time was 46.394 ms with the original
copy and 42.604 ms with the bounded copy. The stand-in measures the
mapping behavior separately from the ordinary Kujo qualification.
[Mapping probe](evidence/ordinary-runtime/deferred-cli/mapping-probe.tar.gz).

The Ubuntu 22.04 release-performance comparison exercised the locked
one-file build against the previous ordinary CLI. The runtime and static
analysis outputs matched. In the initial deferred-loader candidate,
the process-inclusive language startup median rose from 3.061 ms to
32.741 ms. A 10,000-call workload rose from 14.723 ms to 44.418 ms,
and 200,000 sustained calls rose from 222.468 ms to 249.435 ms. The
instrumented peak RSS for the smaller call workload rose from 11.75
MiB in the separate A/A reference to 55.50 MiB in the candidate.
These measurements precede the bounded image-copy follow-up.
[Ubuntu 22.04 hosted run](https://github.com/kujolang/kujo/actions/runs/49597151114).
[Ubuntu 22.04 runtime evidence](evidence/ordinary-runtime/deferred-cli/ubuntu-22.04-runtime.tar.gz).

A separate 40 MiB stand-in test copied the embedded image from the
running executable to a memory file with Linux `sendfile`. In 21
paired samples its wall median was 45.409 ms, compared with
50.867 ms for the bounded userspace copy in that series. Both
arms verified their runtime output. The copy probe measures the
loader in isolation and did not enter the release candidate.
[File-copy probe](evidence/ordinary-runtime/deferred-cli/file-copy-probe.tar.gz).

The first full ordinary Linux and Windows qualification compared
`e923e4b3` with monolithic `6a5f87ea` on the same hosted Linux runner.
The linker map was byte-verified against the measured executable.
The executable's relative relocations fell from 47,812 to 3,879, and
4 KiB pages targeted by those relocations fell from 241 to 21. Strace
confirmed that `kujo find --version` did not stage the runtime. The
relocated executable ran both language engines, including the fallback
when `memfd_create` returned `ENOSYS`.

| One-worker startup on the Kujo source tree | Paired `kujo find` | Deferred `kujo find` | Kujo `fd` | Blood `bfd` | Upstream `fd` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Warm median | 1.230 ms | 0.647 ms | 0.657 ms | 0.651 ms | 1.061 ms |
| Cold median | 11.904 ms | 7.892 ms | 7.545 ms | 8.025 ms | 12.755 ms |

Both Kujo binaries matched the reference output in all 336 scored
comparisons. Strict wins against Blood were 100/168 for `kujo find`
and 121/168 for Kujo `fd`, compared with 55/168 and 125/168 for the
paired baseline. The gate failed. The Linux tests passed (24 Find,
17 grep CLI, and six native grep contracts) and all 16 Windows Find
tests passed,
including the directory replacement tests on both hosts. The 192-case
`fd` parity test and structured VM and interpreter results passed.

The remaining losses include warm default ignore processing and cold
I/O. For a one-worker warm Kujo-source default search, medians were
1.195 ms for `kujo find`, 1.110 ms for Kujo `fd`, and 1.042 ms for
Blood. The cold first-result query on the Linux 6.12 source tree reported
6,368 filesystem input operations for `kujo find`, compared with 4,632
for both standalones.
One million unfiltered entries with eight workers also lost on wall time
for both Kujo binaries despite lower median CPU time than Blood.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49595385317).
[Full scorecard](evidence/ordinary-runtime/deferred-cli/initial-scores.md).
[Raw qualification evidence](evidence/ordinary-runtime/deferred-cli/initial-linux-windows.tar.gz).

An isolated linker probe moved the 40 MiB stand-in image after `.bss`
and aligned it to the linker's maximum page size. GNU ld and LLD both
placed the image in its own read-only segment and produced the expected
output. In a guest ext4 volume backed by RAM, evicting only the test
executable's pages gave LLD medians of 2.538 ms for the original layout
and 2.531 ms for the tail layout, but median input blocks rose from 688
to 768. GNU ld medians were 2.446 and 2.395 ms, with median input
blocks falling from 824 to 808. This mixed result did not justify a
production linker change.
[Linker placement probe](evidence/ordinary-runtime/deferred-cli/tail-layout-probe.tar.gz).

The second full qualification measured `318ecf2b` against the initial
loader `e923e4b3`. Both builds used the ordinary locked release features.
The measured standalone `fd` had the same SHA-256 in both arms. The score difference for that binary is measurement variation.
The integrated executable retained 3,879 relative relocations across
21 target pages. Traces for both `kujo find --version` and `kujo --version`
were empty, while the relocated language commands loaded the runtime.

| Kujo source tree, one worker | `kujo find` | Kujo `fd` | Blood `bfd` | Upstream `fd` |
| --- | ---: | ---: | ---: | ---: |
| Warm startup median | 0.604 ms | 0.598 ms | 0.627 ms | 0.984 ms |
| Cold startup median | 7.482 ms | 6.982 ms | 7.577 ms | 11.497 ms |
| Strict wall-time wins against Blood | 112/168 | 137/168 | — | 2/168 |

The strict gate failed again. All 336 compared outputs matched, and
both executables swept the wide sibling matrix in both cache states.
The largest group of remaining losses was the cold synthetic and production
matrix. On the warm one-worker repository default search, `kujo find`
took 1.092 ms and Kujo `fd` took 1.032 ms versus 0.964 ms for Blood.
The one-million-entry eight-worker plain listing also failed for both Kujo
binaries on wall time. Median CPU time remained below Blood's in that run.

In the same paired run, the unchanged `std.find` benchmark output matched
through both language engines. The bounded loader reduced median child peak
RSS from 61.90 to 19.21 MiB for the VM and 62.41 to 19.74 MiB for the
interpreter. Median process-inclusive wall time was 24.845 versus 25.460 ms
for the VM and 24.569 versus 24.553 ms for the interpreter. Bounded loading
addresses the observed working-set cost. First-use staging still takes
roughly the same time in this paired comparison.

The Linux Find and grep contracts, VM and interpreter parity, 192-case
`fd` differential, OpenSSL, ZIP, PDF and JIT tests passed. All 16 Windows
Find contracts passed. The directory-replacement test passed on both hosts,
and the Linux open-anchor rename test passed. Spec validation passed and
the ShipCheck metadata gate passed with four warnings. The Blood
performance gate remains the release blocker for this candidate. The
ordinary language startup regression also remains open.
[Hosted run](https://github.com/kujolang/kujo/actions/runs/49602913128).
[Full scorecard](evidence/ordinary-runtime/deferred-cli/bounded-scores.md).
[Raw qualification evidence](evidence/ordinary-runtime/deferred-cli/bounded-linux-windows.tar.gz).

## Linux discovery locality trial

The ordinary baseline is `87e28635`, with 112/168 integrated and 137/168
standalone wins in the preceding qualification. This trial groups startup,
Find, traversal and I/O functions in both GNU/Linux binaries. It also
lets the shared walker evaluate inherited basename-only ignore rules
directly on directory records. Path-sensitive ancestor rules still use
canonical rewriting. The existing matrix, pinned tools, cold-cache policy
and strict per-row comparison apply.

The local Linux traversal probe used the previous standalone probe
manifest and the shared Find, search walker, ignore and globset sources.
On a 32,768-file fixture with inherited extension rules and a
`!keep*.tmp` exception, the first change alone still required path
reconstruction. The extension-indexed wildcard matcher now reports
basename eligibility when every entry is a basename wildcard. General
regexes and path-dependent patterns retain the existing matcher.

| Local Linux median, 21 samples | Prior walker | Grouped code and inherited rules | Plus extension wildcard recognition |
| --- | ---: | ---: | ---: |
| One worker | 31.730 ms | 30.208 ms | 18.679 ms |
| Four workers | 91.435 ms | 88.416 ms | 57.324 ms |

Every timed invocation produced the same 24,576 records as the
diagnostic path. A separate deterministic differential probe compared
120 randomized ignore configurations with one and four workers, including
newlines and invalid UTF-8 bytes. All 240 comparisons matched. These
isolated measurements have their own fixture and exclude the Blood gate.
[Probe data and scripts](evidence/ordinary-runtime/discovery-locality/linux-ignore-probes.tar.gz).

The [first hosted run](https://github.com/kujolang/kujo/actions/runs/49805463221)
measured `c327b0c1` against `87e28635`. Both candidates matched all 336
outputs and won all eight million-entry cases each. Integrated and
standalone totals fell to 110 and 120 wins against Blood, compared with
115 and 131 in the paired baseline. On the one-worker source-tree cold
first match, the integrated median rose from 9.454 to 13.835 ms. The
linker grouped 352,156 bytes in the executable discovery section. The
trial did not establish a cold startup gain, so the final walker-only
candidate restores the original linker layout.
[Full results](evidence/ordinary-runtime/discovery-locality/layout-scores.md).
[Raw evidence](evidence/ordinary-runtime/discovery-locality/layout.tar.gz).

The [second hosted run](https://github.com/kujolang/kujo/actions/runs/49806752286)
tested the wildcard eligibility change with the grouped code layout at
`c4202065`. All 336 outputs matched. Integrated and standalone strict
wins were 104 and 119 versus 105 and 142 for the same-host baseline.
The largest standalone regression was in the synthetic cold group,
with 11 versus 24 wins out of 36. Both runs passed 25 Linux Find,
17 grep CLI, six native grep and 16 Windows Find contracts.
[Full results](evidence/ordinary-runtime/discovery-locality/layout-wildcard-scores.md).
[Raw evidence](evidence/ordinary-runtime/discovery-locality/layout-wildcard.tar.gz).

The [walker-only qualification](https://github.com/kujolang/kujo/actions/runs/49820153933)
tested `c315a757` against `87e28635` with the original release linker
layout. The normal locked Linux build used default features and the
optional `find-fd` target. Both binaries won all eight million-entry
workloads. The per-case speed requirement failed.

| Strict median wins against Blood | Integrated | Standalone | Paired integrated | Paired standalone |
| --- | ---: | ---: | ---: | ---: |
| Warm including million entries | 72/88 | 82/88 | 75/88 | 84/88 |
| Cold | 32/80 | 55/80 | 34/80 | 46/80 |
| Total | 104/168 | 137/168 | 109/168 | 130/168 |

The one-worker Kujo-source default search took 1.622 ms warm and
19.204 ms cold for the integrated command, versus 1.597 and 21.641 ms
for its paired baseline. Blood took 1.512 and 16.055 ms. The narrower
ignore-rule improvement on the local fixture did not translate into a
consistent whole-matrix improvement. All 336 output checks and 192
differential cases passed. VM and interpreter output matched. Linux
passed 25 Find and 23 grep contracts and Windows passed 16 Find contracts.
Both hosts passed the directory replacement test. ShipCheck's metadata
gate passed with four warnings.
[Full scorecard](evidence/ordinary-runtime/discovery-locality/walker-scores.md).
[Raw evidence](evidence/ordinary-runtime/discovery-locality/walker.tar.gz).

## Cold executable I/O

At `ef3ccc9e`, cold synthetic unrestricted searches recorded a median
of eight additional major page faults and 1,968 additional filesystem
input operations for the integrated command relative to Blood. The
standalone had one fewer major fault and 224 additional input operations.
For the same cold regex cases, the corresponding excesses were 11 faults
and 2,496 operations integrated, 4.5 faults and 788 operations standalone.
These are medians of per-case differences from the preceding walker
scorecard. The source-tree unrestricted syscall summaries recorded 30
directory reads for all three commands. These observations motivate
testing asynchronous read hints for native executable pages and reducing
the regex compiler code needed for short queries. Keep both the measured
I/O costs and the original all-row wall-time gate.

The [previous cold breakdown](evidence/ordinary-runtime/cold-io/previous-cold.md)
groups the 73 losses by query. Each delta is the median of per-case
differences between tool medians. Positive values indicate more time,
faults or input operations for Kujo. The input counters are process
resource usage, so they include libraries and filesystem reads.

The [read-ahead trial](https://github.com/kujolang/kujo/actions/runs/49840126347)
at `b6a428ff` advised the kernel to read the main executable code segment
during query setup. It won 92/168 integrated and 113/168 standalone
versus 101 and 117 for its paired baseline. Across cold cases the
integrated command still incurred eight additional major faults relative
to Blood. All 336 comparisons passed output verification.
[Scorecard](evidence/ordinary-runtime/cold-io/prefetch-scores.md),
[cold deltas](evidence/ordinary-runtime/cold-io/prefetch-cold.md),
[raw evidence](evidence/ordinary-runtime/cold-io/prefetch.tar.gz).

The [combined trial](https://github.com/kujolang/kujo/actions/runs/49840407210)
at `130d60f4` added direct compilation of simple end-anchored regexes.
It won 107/168 and 138/168 versus 109 and 137 paired. All 336 output
comparisons passed. The cold regex medians improved by 1.013 ms and
0.600 ms relative to the respective baseline arms. Outside timing,
the one-worker unrestricted listing traced `MADV_WILLNEED` for
3,547,248 and 2,537,664 bytes respectively. Blood 0.1.2 issued only
two 16 KiB `MADV_DONTNEED` calls among the three paging calls traced.
These traces cover this invocation and do not establish internal design.
The original executable paging policy was restored for the isolated
regex trial.
[Scorecard](evidence/ordinary-runtime/cold-io/combined-scores.md),
[cold deltas](evidence/ordinary-runtime/cold-io/combined-cold.md),
[raw evidence](evidence/ordinary-runtime/cold-io/combined.tar.gz).

The [isolated suffix run](https://github.com/kujolang/kujo/actions/runs/49840467775)
at `447b567e` retained the ordinary release linker and paging behavior.
For the eight cold regex cases, the median paired reduction was four
major faults for each binary, 336 and 288 input operations, and 1.215
and 1.679 ms respectively. The new matcher handles simple ASCII suffix
literals and alphanumeric classes, with Unicode simple folds for Kelvin
sign and long s. Other syntax retains the general compiler. The three
suffix tests and all 336 output comparisons passed. Both tools won
all eight cold startup comparisons. The integrated executable lost all
eight cold first-match comparisons, with a median excess of 5.5 major
faults and 1,744 input operations versus Blood. Strict totals were
102 and 126 wins compared with 106 and 131 for the paired builds.
[Scorecard](evidence/ordinary-runtime/cold-io/suffix-scores.md),
[cold deltas](evidence/ordinary-runtime/cold-io/suffix-cold.md),
[raw evidence](evidence/ordinary-runtime/cold-io/suffix.tar.gz).

The [size optimization trial](https://github.com/kujolang/kujo/actions/runs/49859016628)
compared `19a45819` to `447b567e`. Compiling the argument, time and
regex dependencies for size reduced the integrated executable from
50,535,856 to 49,773,016 bytes and standalone from 4,170,888 to
3,779,848 bytes. Relative relocations rose from 3,879 to 3,977 and
2,733 to 2,840. Median paired cold first-match wall time increased
by 0.372 and 0.205 ms. The smaller builds won 92 and 120 cases versus
103 and 128 paired. The dependency profile was restored.
[Scorecard](evidence/ordinary-runtime/cold-io/size-scores.md),
[cold deltas](evidence/ordinary-runtime/cold-io/size-cold.md),
[raw evidence](evidence/ordinary-runtime/cold-io/size.tar.gz).

The retained production code and build profile match `447b567e`.
All four matrices passed output verification. Each run passed 25 Linux
Find, 23 Linux grep and 16 Windows Find contracts, including directory
replacement on both hosts. The retained build passed the 192-case
differential and VM/interpreter parity checks. The speed gate remains
open with 90 cold and 18 warm losses in its direct qualification.

### Linux file page attribution

The ordinary release at b21aaf2d won 27 and 43 of 80 cold rows.
After timed trials, the relocation diagnostic now traces its own Linux
children at exit. It records present file offsets from pagemap for all
mapped files and executable cache offsets from mincore after a separate
cache reset for each command. Compare the same binary's version and
first match against a source listing and regex query. Intersect byte
offsets with readelf section file ranges. Shared pages can span sections.
Present pages include neighboring translations and relocated private
copies. Cached pages also include speculative reads. Neither proves
which individual instructions ran. The comparison keeps all timed
commands, ordinary build flags and strict gates unchanged.

The second layout candidate follows translated basic blocks from an
untimed x86-64 QEMU trace of the reduced Find probe. A single-worker
first-match query entered 93 distinct input text sections including
Rust startup, allocation, iterator and drop helpers. The earlier
module-only ordering missed these helpers. The linker now orders these
families with traversal and places small constants ahead of LLD's
exception table. No profile input, post-link rewrite or alternate
executable is needed by Cargo. On the reduced probe with only executable
pages evicted, first match fell from 461 to 222 cached pages versus 416
for bfd. This diagnostic does not qualify the production build.

Run `python3 scripts/native_find_page_report.py QUALIFICATION_DIRECTORY`
on a Linux artifact with page traces to reproduce the page table.
Present and cached totals refer to the executable file. New pages are
a set difference between two independently launched processes, so the
totals can vary with address randomization. Section columns count cached
pages touching just that allocated section. Pages crossing sections and
other sections are included in the totals only. The final column sums
present offsets for other file mappings. All offsets are in bytes in
the raw JSON. A single trace describes residency, separate from the
timing medians.

The next layout uses the production linker map and page offsets from
run 49879412170. The Rust allocator shared a fault neighborhood with
Aho-Corasick, shared walk setup with grep type parsing, and OpenSSL CPU
initialization with Zstandard code. Its string constants were near the
embedded image. The layout keeps initialization and the allocator near
startup and places shared walk setup and CPU detection for byte searches
near discovery. Neighboring file offsets establish page sharing and
read-ahead exposure. They do not show that Find ran a decompressor.

[Retained ordinary build evidence and reproduction tables](evidence/ordinary-runtime/pages/README.md)
include the incomplete attempts, full measured losses and paired
controls. On cb80f01b the two commands beat Blood in 135 and 142 of
168 comparisons. All cold startup and first-match cases won. The
strict speed gate remains open.

### Directory latency and scheduling v1

Baseline 660ab47e, ordinary matrix 49894139324, had 59 strict losses.
The unrestricted cold 4,096-directory sibling walk with one worker
took 835.112 ms integrated, 845.162 ms standalone and 833.306 ms for
Blood. Median voluntary context switches were 4,192, 4,185 and 4,198.
These include other blocking operations. The small source walk with
eight requested workers still incurred almost the same switches as
its serial counterpart. The initial worker policy released work on
queue depth or record count alone.

Test a bounded startup delay for the existing opt-in walker. Keep the
single-worker policy, caller-only single-child chains and default
shared walker contracts. Compare with the original release flags, all
outputs and strict gates. Collect wall time inside system calls only
after all benchmark timings. Traced calls include instrumentation
overhead and overlapping worker waits, so never add them to wall time
or substitute them for trial medians.

The first trial used total elapsed time at directory boundaries. It
improved small cold parallel walks but the eight-worker warm default
source walk rose from 1.008 to 1.382 ms integrated and 0.965 to 1.326 ms
standalone. The second trial subtracts thread CPU time, leaving blocking
and descheduling as the signal. If the thread clock fails the original
queue and record budgets still apply. An untimed reduced QEMU trace of
default versus unrestricted discovery with the repository ignore file
also identified byte search, environment and parser helpers outside the
entry section. The second trial groups those functions as well, so its
wall deltas measure both changes together.

The second trial reduced warm default eight-worker source walks to 1.037
and 1.004 ms. Its parallel cold source trace cached 461 executable pages
integrated and 350 standalone. A separate translated block trace on a
wide directory showed deque operations, epoch management, thread-local
storage, spawn hooks and erased callbacks outside the startup region.
The third trial groups those worker lifecycle functions without changing
worker count or timing methodology.

The worker layout trial won 295 of 336 comparisons against Blood while
its paired control won 301. We removed the extra worker grouping and
kept the CPU-aware scheduler and ignore helper placement from 12ea9123.
See the [directory I/O trials](evidence/ordinary-runtime/directory-io/README.md)
for all three matrices, controls and remaining losses.

### Scoped wildcard trial v1

Baseline 063799d9 retained 293/336 wins. The one-worker warm source
default lost on four hosts. Test whether excluding disjoint compiled
wildcards from immediate parent matching avoids rebuilding absolute leaf
paths. Preserve rule order, errors and the general matcher for ambiguous
patterns. Require equivalent path sets before timing and compare both
ordinary binaries against the paired baseline and Blood.

[Scoped parent trial](https://github.com/kujolang/kujo/actions/runs/49952613897)
won 292/336 against Blood versus 288 for its paired control. All eight
source default medians improved against control. The one-worker warm
integrated default was still 0.982 ms against Blood's 0.970 ms.

### Linux sibling locality trial v1

At 86bf6d74 the integrated one-worker cold kernel regex search took
642.826 ms against 595.357 for Blood. Test inode order as a locality hint
for already queued siblings. Use only the existing 64-slot streaming
stack, no new metadata probes or workers. Test complete path membership
across queue overflow and compare with 86bf6d74 on the same host.

The [paired sibling trial](evidence/ordinary-runtime/parent-scope/README.md)
won 273/336 against Blood while its control won 278. Removed inode
sorting and kept the queue capacity regression test. Both trial archives
include all timings and the failed strict gates.

### Leaf-heavy startup and suffix masks v1

The retained f51bfcbc production sources won 292/336 and 278/336 on
two hosts. The latter source trace includes seven clone3 calls for 30
directory reads at eight workers. Test whether a serial prefix dominated
by completed leaves can use the normal queue and record budgets instead
of treating startup waits as sibling demand. Separately replace per-scalar
Unicode range construction for simple suffixes with ASCII masks and explicit
Unicode folding. Require differential suffix tests, branch and leaf timing
regressions, full output validation and both ordinary release matrices.

### Monotonic prefix timing v1

Run 49973336572 eliminated seven traced worker launches on the small
source tree, but the candidate won 270/336 versus the control's 275.
The thread CPU clock still initializes on the parallel path before the
walker knows whether it will use its timing signal. Trial a monotonic
elapsed-time check behind the queue policy. Compare the combined changes
to f51bfcbc again, retaining both complete results.

The [two complete matrices and eight-run history](evidence/ordinary-runtime/prefix/README.md)
record 291/336 for 95521e8a versus 273 for f51bfcbc on the same host.
The strict speed gate remains open. All 45 remaining losses count,
including 37 where the sample ranges overlap.

### Default parallel diagnostics

Repeat qualification against f51bfcbc without changing either binary's
production sources. After timing, capture page residency for eight-worker
source and generated default searches, and directory syscall summaries
for one and eight workers with ignore rules enabled. Compare these with
the unrestricted traces. Keep historical reports replayable.

### Prefix helper locality v1

Run 49993507233 repeated the retained sources at 298/336 versus 296.
The eight-worker default source probe cached 363 executable pages
integrated and 301 standalone without peer launches. Compared with the
serial default, the integrated ELF picked up a separate cached range at
file offset 0x2fe6000. The checksum-matched linker map places Timespec,
Instant and current thread setup nearby. Test grouping only these helpers
with the walker, leaving the peer-only code alone. Compare to 95521e8a
on the same host. Residency alone does not establish execution.

[Timer layout results and ten-run history](evidence/ordinary-runtime/prefix/README.md)
show 294/336 versus 292 for the paired control. Both targeted cold
default gaps narrowed. Standalone lost three wins versus control and
the strict gate failed. See the archived samples for the million-entry
timing swing and the full paired comparison.

### Cold executable regions v1

Baseline 850324c4 won 294/336 with 40 cold losses. The eight-worker
default source and generated searches lost ten integrated runs. The
source probe cached separate 32-page ranges starting at offsets
0x2fe7000 and 0x2f09000. A reduced Linux Find translation trace showed
the thread-local guard key initializer outside the entry section only
with multiple requested workers. The full checksum-matched map puts it
at virtual address 0x2fe81f0. Both executables also have overlapping
string cleanup and byte-search helpers on the other range's first page.
Test clustering these small helpers. Check actual region removal and
wall time independently against 850324c4 with unchanged release flags.

### Cold documentation placement v1

Run 50044770435 removed both targeted cached regions from the source
default probe and won the integrated generated cold default for the
first time in eleven trials. It won 298/336 versus the paired 300.
Integrated source default still lost by 0.517 ms. The full linker map
contains a 91,763-byte anonymous constant at 0x2d0f0, matching the grep
option inventory included for manual and completion generation. Give
this array a named read-only section outside the startup constant group.
Check the full map, grep generation and both ordinary binaries against
the original 850324c4 control. Do not change the timed commands.

### Narrow startup groups v1

Run 50060635378 won 298/336 versus 295 for control, with 29 cold
losses. The inventory moved to 0x13db5a and the constants section shrank
to 0x3f1f0, but the integrated source default probe still cached 299
pages. The map places 39,333 bytes of std::io and 23,958 bytes of
IntoIter code in the entry group. Narrow these selectors to the stdout,
buffer, error-kind and vector iterators observed in the reduced trace.
Leave general iterator and unrelated I/O implementations at their normal
addresses. Check for new fault ranges against 850324c4.

### Worker locality after startup v1

Run 50073174664 beat Blood on integrated cold source default at eight
workers for the first time, 13.150 ms versus 13.208 ms. Generated default
still lost by 1.397 ms. The latter cached 401 pages versus 289 for
source, including a separate 67-page span covering queue and callback
code. Place these families after the startup group so serial code
addresses remain stable. Compare with ff6f23a1. This differs from the
earlier worker layout that inserted the families before the ignore parser.

Run 50088673185 grouped worker code and won 305/336 against Blood.
Its paired ff6f23a1 control won 312/336. Restore ff6f23a1 and retain
the [four paired trials](evidence/ordinary-runtime/regions/README.md)
including the regression. Six cold comparisons lost on both hosts
running the retained code. The strict gate remains open.

### Bounded inline directory buffers v1

Baseline f1246601 had six recurring cold losses. Single-worker Linux
6.12 traversal-only fd lost by 17.596 and 55.452 ms, despite fewer
input blocks on the first host. The wide single-worker trace recorded
4,036 openat calls. The initial hypothesis was that each inline descent dropped
its buffers before the next sibling. Reuse up to four idle listings per worker, keeping active
parent pages separate. Check nested ignore scope, path membership,
allocation requests, and all strict comparisons against f1246601.

### Directory path recycling v1

The reduced Linux probe disproved the sibling buffer hypothesis.
Same-depth siblings already shared scratch space. On 4,096 directories
the pool changed 4,164 allocation requests to 4,165 for unrestricted
file output. Restore the original scratch handling. Recycle instead
the owned path released by Find after visiting a directory. Keep at
most 64 paths of up to 4 KiB per worker. A visitor keeping the entry
returns no path. Child prefixes, open descriptors and queued paths
remain independently owned. Compare the ordinary build to f1246601,
including the full output gate and single-worker sample residuals.

The [paired results and allocation evidence](evidence/ordinary-runtime/reuse/README.md)
record 297/336 for path recycling versus 289/336 for the paired control.
All 176 warm comparisons won. The 39 cold losses include three of the
six recurring misses. The strict gate remains open. Reject the separate
shallow inline openat experiment after its allocation and timing regression.

### Keep a single queued child local v1

At f3e15fd2 the eight-worker cold generated default trace recorded
177 futex calls versus 41 for Blood despite 314 getdents64 calls each.
The generated tree includes a long chain. The shared walker previously
notified an idle peer on the first child of every listing even when
the producer was about to take that child. For batched Linux walks,
keep a sole child available to active thieves without waking parked
peers. Publish normally when a second job provides parallel work.
Check deep branching trees, wake/shutdown, all outputs and strict
medians against the paired ordinary f3e15fd2 release. Traced wait sums
overlap and cannot be subtracted from elapsed time.

### Single-worker queued sibling descriptors v1

Kubernetes cold default at one worker lost by 42.657 ms despite
3.362 ms less median CPU time in run 50113184046. A reduced probe
moved 739 of 820 directory opens to the parent handle without recursive
descent or more allocations. Test retaining one descriptor for the
current serial sibling range. Preserve ordinary lookup at a range
boundary, on descriptor exhaustion, and outside plain serial Find.
Check nested roots and ignored paths, and compare both binaries against
f3e15fd2 in a full ordinary release run.

### Worker-owned child and ignore listing checks v1

Runs 50132716608 and 50134139033 cut futex counts but won 295
and 300 against same-host controls of 303 each. Remove the descriptor
cache. Reserve the first batched child outside the shared deque until
the producer's next iteration. Expose additional jobs normally. Count
that private slot against the existing limit and check cancellation
before processing it. For complete listings check ASCII on the
contiguous name buffer and only inspect dot entries for ignore markers.
Compare to f3e15fd2 on an ordinary host.

### Serial ancestor handles v1

Run 50151667243 won 290/336 against a 296 control. Revert the private
child and marker changes. On a three-level Linux tree strace showed
Blood opening siblings from descriptors 3, 4 and 5. Test a depth-indexed
stack of at most 16 ancestor handles while preserving the serial LIFO
work order. Drop completed subtrees, release handles before ignore probes
and at descriptor limits, and never borrow the stack for parallel walks,
followed links or boundary checks. Compare against f3e15fd2.

### Retry local ignores under descriptor pressure v1

A 40-level tree with three siblings per level exceeded the 64-job
queue. At RLIMIT_NOFILE=5 both f3e15fd2 and the ancestor trial
returned 451 files instead of 432. Inline listings occupied the last
descriptor and ignore file open errors were treated as absent rules.
Preserve exhaustion errors, release the listing for one retry before
any output, and verify the reopened directory identity. Reject the
subtree on persistent exhaustion or replacement. Check exact membership
under multiple limits, including nested .fdignore rules.

### Separate recovery from ordinary listings v1

Run 50169323403 passed the descriptor regression and won 297/336
versus 310/336 for f3e15fd2. Remove the ancestor cache and move retry
work into a cold helper. Reset the staged prefix and directory cursor
only when recovery succeeds. Recheck both binaries under low limits
and compare ordinary releases against the same baseline.

[Six paired trials](evidence/ordinary-runtime/solo/README.md) include
the rejected scheduling and descriptor experiments. Retain 53e98b54
for the ignore fix. Run 50180652491 won 300/336 against Blood and the
same-host control won 302/336. All 36 remaining losses are cold.
The strict performance gate remains open.

### Linux entry and constant adjacency v1

The ordinary 1ddf61fd control won 300/336 in run 50180652491,
with 36 cold losses. Its integrated entry started at file offset
0x2cbe600, separated from constants at 0x19580 by the deferred
runtime and other read-only data. Place initializers and entry code
on the page following the constants, after loader relocations.
Preserve distinct R and RX loads, GNU RELRO, and the read-only runtime.
GNU ld and LLD reduced probes with a 40 MiB inert section matched
the sorted NUL output of the prior generated search. Test both
ordinary binaries and the on-demand runtime against 1ddf61fd.

### Compact worker startup v1

Run 50195427291 reduced integrated generated default residency from
403 to 369 pages and standalone from 319 to 265. The candidate won
295/336 versus 301 for the paired control. Its integrated linker map
places work stealing and peer startup in two further ranges at file
offsets 0x2e2c000 and 0x2fe5000. Test co-location with the front entry
and include the version printer adapter identified by the reduced trace.
Check R and RX segment isolation on both ordinary Linux executables.

### Contiguous startup data v1

The front layout still faults the relocated data at the far end of
each executable. Keep TLS, constructors, dynamic data and GOT together
under the default linker rules. Place remaining text and read-only
sections after BSS with separate page protections. Both reduced linker
probes produced matching paths and retained GNU RELRO and unwind headers.
Require both headers in qualification and compare the ordinary release
against the same 1ddf61fd control, including the full runtime smoke tests.

The contiguous trial won 307/336 compared with 314/336 for its
same-host control. Restore the worker layout from f1a1f3a5, which
won 312/336 versus 309/336. Keep the additional ELF checks.

### Sibling wait sampling v1

Run 50207775016 lost all samples on cold source default and metadata
with eight workers in the integrated binary. A leaf-heavy root disables
timing for all subsequent directories. Test restarting the timer after
the root to distinguish startup overhead from slow sibling reads.
Preserve visitor counts and budgets, exercise delayed children and
compare both ordinary releases against f1a1f3a5 and Blood.

### Short class sequences v1

Run 50219419986 won 316/336, tied with the control. Both integrated
source cases with separated sample ranges in the previous run now win.
Kubernetes default lost on both commands at both worker counts.
Its ignore rules include sequences of ASCII classes that still require
the regex compiler. Use bounded masks around at most one star, with the
original regex fallback. Require byte-level differential coverage,
ignore precedence and path parity. Compare to a1e4f317 and Blood.

The [five complete matrices and replay instructions](evidence/ordinary-runtime/compact/README.md)
record 319/336 for e52786eb versus 314/336 for the same-host control.
Both binaries won all warm cases. The strict gate failed on eight cold
integrated and nine cold standalone comparisons. The one-worker
Kubernetes default now wins for both, while the eight-worker case
remains slower than Blood for both.

### Streaming marker collection v1

The ordinary 71eefa73 baseline won 319/336 in run 50228355080.
Both eight-worker Kubernetes default searches lost. The shared walker
copies up to 128 directory records, then scans all of them again for
case ambiguity and once more for ignore files. Accumulate marker presence
while copying and trust it only on complete unambiguous listings.
Preserve wide-directory, custom-name, non-ASCII, descriptor exhaustion
and ignore precedence behavior. Require all output checks, both runtime
suites and the unchanged ordinary release matrix against 71eefa73.

### First streaming write v1

Integrated eight-worker sorted source lost four times in the last five
runs. Both tools pipe the same complete records through the same sorter.
Measure the output change independently of marker staging, restoring
the baseline walker for this trial. Give readers one early complete-record
batch after 4 KiB, then use 64 KiB worker batches with the existing
128 KiB backpressure limit. Check first-write visibility, contention,
reader failure and output equivalence. Use the unchanged 71eefa73 control.

Run 50286637240 won 309/336 against 310 for its control. Run
50286905222 won 293/336 versus 302. Keep the ambiguity regression
and the output contention gate, and remove both candidate changes.

### Per-directory rule offsets v1

In 50286905222 the integrated Kubernetes default search took 278.513 ms
at eight workers versus 254.872 for Blood. For path-sensitive ignore
rules the Linux streamed leaf path strips a shared directory prefix and
rediscovers the final component for each rule set on each file.
Compute relative offsets at directory entry. Preserve rule order,
root spelling, nested rule scopes and arbitrary bytes. Test against
the ordinary path matcher, the existing fd parity suite and 71eefa73.

### Native entry adapters v1

The 71eefa73 launcher groups whole modules with the search entry.
Its map includes non-streaming traversal, execution, error formatting
and regex construction in that range. Place those functions alongside
ordinary text and move process argument dispatch next to main.
Require ordinary GNU Linux executables, the same baseline, matching
output and a read-execute mapping for the moved code. Reduced link
checks with GNU ld and LLD each moved 0x70aa bytes out of the initial
entry group while preserving all paths in the generated walk.

### Argument locality v1

Run 50301722605 scored 314/336 against 308 for its control. Run
50302045905 tied at 297/336. The latter reduced standalone startup
residency from 147 to 115 pages but the integrated process still
cached 154. Its 0x7b000 range included only one present page and
32 cached pages. The linker map places UTF-8 conversion and slice
helpers there. Keep argument conversion and destruction beside process
dispatch, restore ordinary adapter placement and retain the offsets.
Compare the combined build with 71eefa73 and require the same full gate.

[Five ordinary release trials, controls and archived reports](evidence/ordinary-runtime/streaming/README.md)
record 309/336 for 16622691 against 309/336 for the paired baseline.
Both commands beat the control and Blood on all cold startup rows.
The previous 319/336 score did not repeat. The strict gate failed on
24 cold searches and three warm cases.

### Native entry and anonymous data v1

The ordinary 39f2641a baseline won 309/336 with 24 cold losses and
three warm losses. Two eight-worker integrated losses had no sample
overlap, source default and generated traversal-only. On those cases
Kujo fd won, respectively 0.505 and 0.616 ms faster than kujo find.
The integrated ELF maps a 0x59000 entry offset against about 0x3f000
standalone. Anonymous data in that gap includes a 22,926-byte grapheme
automaton. Test placing anonymous constants together at the start of
regular read-only data, keeping the entry close to the loader. Check
read-only and executable segment permissions, both native tools, parity
and the full unmodified ordinary release matrix against 39f2641a.

### Concurrent worker launch v1

Isolate worker creation against 39f2641a with its original linker layout.
The two fully separated losses in run 50316867747 both requested eight
workers. Bootstrapping a wide queue serializes seven thread launches.
After building every visitor, let the first peer start half of the
remaining peers. Keep the original thread count, idle accounting and
scoped panic handling. Exercise even and odd counts, cancellation and
exact membership. Require output parity and compare the ordinary builds
on every workload including warm and single-worker controls.

### Single active producer v1

In the 39f2641a diagnostic for generated default at eight workers, each
tool issued 314 getdents64 calls. Kujo find, Kujo fd and Blood issued
208, 187 and 46 futex calls respectively. Trace durations overlap and
are separate from scoring. Test whether a batched worker left alone
can consume one local child without waking a peer. Keep the job on the
shared deque, publish the next child normally and preserve the active
producer's obligation to drain work before parking. Unlike 85332fb2,
retain ordinary notifications while other workers are active.
Compare independently against 39f2641a using the original launch path.

The paired report reuses the verified history reader and each run's
same-host control. It counts changes in strict outcomes separately from
direct speed differences, then follows every prior loss into the new
matrix. It does not change timing or the release gate. In 50316867747
the candidate and control both had 309 wins. The candidate gained
16 cases, lost 16 others and shared 11 losses with the control.
Of 24 cold losses, 14 were control wins and ten were shared losses.

### Compact listing index v1

Restore ordinary worker notifications after 304 wins against a paired
313. Test whether a 16-byte directory record can replace a 32-byte
range tuple on x86-64 and let more complete listings avoid separate
ignore probes. Keep the 8 KiB name threshold and 4 KiB maximum index.
The start offset is bounded before append and the length is bounded
by the Linux record size. Check ignore filtering across both record
limits and the byte threshold, then compare with 39f2641a.

### Short wildcard dispatch v1

Isolate ignore matcher costs from directory staging. On the first
three hosts, warm Kubernetes default at one worker took 56.453,
56.664 and 29.109 ms integrated against Blood at 52.802, 53.374
and 27.860 ms. Multiple short wildcards independently test literal
prefixes on every entry. Index eligible pattern positions by the first
byte of the full path or basename. Keep prefix-free rules in every
candidate set, preserve original order and verify each selected rule
with the existing matcher. Test collisions, empty inputs, parent scope
restriction and overlapping rules. Compare ordinary binaries to
39f2641a with the unchanged gate.

### Prepared directory rules v1

39f2641a lost integrated Kubernetes default on all five hosts for warm
one-worker and cold eight-worker traversal. Short wildcard dispatch cut
the warm serial time from 55.164 to 53.681 ms against 51.731 for Blood.
Extend that candidate by using the prepared precedence and path offsets
for known child directories when the list includes every applicable
matcher. Preserve the full path for directory-only scopes, unknown types,
followed links and debug tracing. Check anchored and nested directory
rules, negation, cross-category precedence and regular files with similar
names. Compare to the same 39f2641a control.

### Leading character classes v1

Run 50405643221 improved by seven wins against its control. Warm
Kubernetes default at one worker was still 1.296 ms behind Blood.
Short wildcards starting with ASCII classes entered every candidate set.
Fold their accepted bytes into the existing index without growing it.
Only filter mandatory initial classes, keeping leading-star, empty and
unconstrained cases on the original path. Compare against 39f2641a.

### Ordinary Linux paired results

The [seven trials and replay instructions](evidence/ordinary-runtime/frontier2/README.md)
cover all 27 prior losses. Retained wildcard indexing, prepared directory
rules and leading class dispatch at f99c5f44 won 312/336 against 289 for
the same-host control. Twenty cold and four warm losses remain.
The 336/336 speed requirement is open.

### Borrowed Linux directory prefixes v1

Run 50415631181 recorded 312/336 with four warm and twenty cold
losses. Twelve cold losses used one worker. Integrated Linux kernel
default spent about 115 ms of 1108 ms on CPU with 6140 voluntary
context switches. Blood took 1079 ms with 6149 switches. Beneath that
wait time every directory path was copied even when the CLI immediately
returned ownership. Allow a synchronous visitor to borrow the directory,
then transfer its path into the listing buffer. Keep the prior owned
callback and reuse limit. Verify exact native bytes, trailing separators,
recursion, multiple workers and every ordinary comparison against 34a3f06f.

### Active batch transfers v1

The 50415631181 cold eight-worker generated default trace counted
171 futex calls integrated against 40 for Blood. The scheduler
registered workers as idle even when they could immediately take a
batch of directories. Test a batch transfer while still active when
there are no registered sleepers. This differs from taking one job
per steal. Publish transferred work to newly parked peers, and keep
the locked queue recheck before sleeping or declaring completion.
Stress exact membership on skewed trees. Isolate from directory prefix
ownership by using 34a3f06f for both the walker base and paired control.

### Directory output eligibility v1

Borrowed prefixes were ahead of the paired control in 106/160 cold
cases. Active batch transfers were ahead in 75/160 and increased
futex calls in both generated default traces at eight workers. Restore
locked steals. For CLI queries that exclude directories, avoid the
directory output callback after opening the listing and loading rules.
Never suppress descent, errors or structured visitor callbacks. Leave
followed links on the ordinary route. Test directory, file and mixed
types with depth limits, nested ignore rules and one or eight workers.
Qualify with borrowed prefixes against the same 34a3f06f control.

### Directory path qualification results

[All three completed ordinary runs](evidence/ordinary-runtime/serial2/README.md)
passed correctness and failed the speed gate. Keep synchronous directory
borrowing and the CLI output eligibility check. Restore locked batch
transfers. The final ordinary build won 149 integrated and 158 standalone
comparisons, with 23 cold and six warm losses.

### Linux leaf predicate selection v1

Run 50436715506 had 29 losses. Of the 23 cold losses, 15 used one
worker. Its only fully separated loss was integrated generated traversal
at eight workers. Extension, regex and no-match queries all repeated
filter selection for every known leaf. Select single-pattern and single
ASCII extension predicates once per walk while retaining the general
path for intersections and the existing Unicode fallback. Verify exact,
folded, full-path and combined filters, then compare ordinary releases
against aa6c9e1d using the full output and speed gates.

### Cancellation cache locality v1

Every streaming record checks a stop flag that previously shared
storage with the idle count, condition variable and parking lock. The
eight-worker cold generated default trace had 147 integrated futex
calls and 39 for Blood. Separate the read-mostly cancellation flag
from those writes on Linux x86-64 while retaining the same atomics and
wake protocol. Compare to aa6c9e1d independently of matcher changes.
Check quit propagation during work transfers and verify both output
and elapsed medians on the complete ordinary matrix.

### Short serial sibling groups v1

All 15 single-worker cold losses in 50436715506 used less median CPU
time than Blood. Four sorted comparisons include another process.
Measure a change in directory access order on unlimited, single-root
Linux CLI searches. Consume the oldest job when at most eight jobs
are pending and the newest above that threshold. Preserve the 64-item
queue limit, inline overflow, directory rule ownership and ordered,
limited, followed-link and boundary-aware routes. Verify exact membership
across both queue thresholds and compare independently with aa6c9e1d.

### Combined leaf and cancellation paths v1

Restore ordinary serial order after the grouped queue lost four wins
against its paired control. The predicate and stop flag trials gained
two and ten wins respectively, with lower elapsed medians than their
controls in 106 and 109 of 160 cold cases. Test both changes together
against aa6c9e1d without changing timed steps or output validation.

### Literal smart case without AST loading v1

All three completely separated losses in run 50449520679 were integrated
traversal-only searches. An uppercase string between anchors reached
the regex AST parser solely to decide case sensitivity before compiling
as an exact literal. For plain literals with optional outer anchors,
inspect the literal scalars directly. Preserve parsing for metacharacters,
escapes and named captures. Verify Unicode and byte matching and compare
against aa6c9e1d. Add an untimed anchored Makefile page trace after
benchmarking to measure the parser footprint with an independent query.

### File matcher locality v1

Run 50449520679 tracked a distinct 32-page cached range at 0x2ebf000
for integrated regex and 0x2d6000 standalone. The integrated linker map
put Pattern::matches at virtual address 0x2ec17d0 in that first region
and ascii_extension at 0x2ec11e0. Group both and the reverse UTF-8
decoder with the CLI filter code. Verify actual residency with an added
untimed extension trace, retain segment permission checks, and qualify
the combined changes against the same aa6c9e1d control.

### Shared CLI matcher state v1

The matcher locality build won 316/336 against 313 for aa6c9e1d.
Regex avoided the remote matcher range, but the anchored and extension
traces both included a cached range starting at 0x2dea000. Its first
page includes String::clone. Both specialized filters cloned a string
already owned by the immutable shared filter. Share the compiled filter
with each callback and use the same single-pattern route for exact
matches. Check the page ranges and both commands against aa6c9e1d.

### Lazy complete-record capacity v1

Eight of the 20 losses on e2d97062 involved sorted output. The
eight-worker unrestricted million-entry integrated listing also lost.
Test reserving one output chunk and 4 KiB of record headroom only
after a match. If the writer is busy, reserve for the existing second
chunk. Keep the 64 and 128 KiB flush thresholds, untruncated long paths
and the same output destinations. Check growth at both thresholds and
compare the full combined build against aa6c9e1d.

### Record processing qualification

The [eight ordinary Linux trials](evidence/ordinary-runtime/round3/README.md)
passed correctness and failed the strict speed gate. Retain depth-first
traversal with compiled leaf checks, an isolated stop flag, literal
smart-case detection, adjacent matcher code, shared strings and lazy
output capacity. The final build won 312/336 against 310 for its paired
control. Nineteen cold and five warm comparisons remain open.

### Outstanding worker notifications v1

Run 50462045349 won 312/336. The eight-worker generated default cold
diagnostic counted 127 integrated futex calls vs 46 for Blood. Workers
remain registered as idle until they reacquire the lock. Bound pending
notifications by that count under the existing lock. Preserve publication,
termination and batch stealing. Check repeated parking, quit and exact
membership. Add untimed producer traces with the same downstream sort
after scoring. Compare both ordinary binaries against 564e2848 and Blood.

### Single buffering for streamed output v1

Independently restore the original scheduler. Streaming already batches
complete paths in each worker. Remove the second 64 KiB allocation and
tail copy for that path. Keep the outer buffer for structured output.
Check short writes and errors on the final partial chunk, all matrices,
and the producer write count including small parallel tails. The latter
can increase when the final writes no longer coalesce.

### Bounded parallel steals v1

Single buffering won 175 warm but only 108 cold comparisons on
50487222068. It was directly faster than control in 101 cold cases.
Keep it for this trial. Crossbeam can transfer 32 of 64 pending
directories while holding the idle lock. Limit batched Linux streaming
transfers to one worker share of a full queue, at least two. Preserve
local LIFO processing, the default generic walker and shutdown protocol.
Verify skewed tree membership and repeat the unchanged release matrix.

### Stream writer placement v1

Run 50487222068 added a remote 32-page range for unrestricted
output that was absent for quiet first-match and no-match queries.
The first page at file offset 0x2ea7000 contains Write::write_all
at 0x2ea7ab0. Group those implementations with standard output
in both ordinary Linux entry sections. Restore baseline scheduling.
Check cached executable ranges, final partial write errors, correctness
and all timings against 564e2848.

### Extension argument storage v1

On 50495541109 unrestricted output no longer cached the remote write
span. Both commands lost cold serial extension searches on Linux and
Kubernetes. Extension alone still cached a separate 32-page region
at 0x2ea9000 integrated and 0x2ce000 standalone. The integrated map
places Vec::push_mut at file offset 0x2ea9510. The extension parser
pushes an owned string. Test grouping this helper with vector growth
and check both extension ranges against control and complete results.

### Occupied worker frontier v1

Both eight-worker cold sorted source walks lost on 50495541109.
Traced producer writes took under 0.1 ms each in total. The root
timer resets even when there is already a directory for every worker.
Keep the startup grace period for underfilled leaf-heavy queues and
use elapsed root latency when the queue is full enough to engage all
workers. Test the transition before the record budget, keep all
single-worker behavior and compare against the same ordinary control.

### Parallel output tail coalescing v1

On 50502116070 and 50502254872 both eight-worker cold sorted
source probes issued seven writes against one for the control.
Coalesce short worker tails in parallel while passing full chunks
through directly and leaving serial capacity at zero. Restore the
original root promotion heuristic. Verify short writes and errors,
source pipe writes, extension locality and the full ordinary matrix.

### Buffered flush locality v1

Run 50510473723 passed all 176 warm rows, as did the control, but
lost 32 cold rows. The sorted source probe returned to one producer
write. Unrestricted output cached 262 and 217 executable pages versus
229 and 186 for control. The integrated map locates the 44-byte
BufWriter Write::flush implementation at file offset 0x2ef6210 in
the first page of the extra range. Keep this trait method with the
already grouped inherent buffer helpers. Verify both executable
ranges and all 336 comparisons against the unchanged control.

### Primary Linux directory reads v1

50519254092 eliminated the separate flush region, yet all 54 losses
used less CPU than Blood. The wide single-worker probe spent 88% of
traced syscall time in getdents64 and made 8,210 reads against 8,198.
Earlier guest-only page tests had mixed results. Test a 32 KiB reusable
primary listing per streaming worker on the ordinary hosts. Keep nested
inline overflow listings at 8 KiB so recursion does not multiply the
extra space. Require exact membership across multiple large refills,
worker and serial walks, and the full paired matrix.

### Explicit primary buffer ownership v1

Review of eee83f4b found that followed-link and filesystem-boundary
walks clear the parent origin before inline descent. Track the primary
buffer explicitly at worker construction. Temporary buffers created
by recursive descent default to the smaller capacity regardless of
path resolution policy. Exercise refills with both policies as well
as ordinary serial and parallel listings.

### Directory latency window v1

50527091552 lost the warm eight-worker source metadata query with
every integrated sample slower, even though CPU was lower. Elapsed
time accumulates across many short directories in the startup
prefix. Measure at most two consecutive directories per window so
that cheap reads and per-file metadata calls do not eventually
trigger a late launch by themselves. Keep the record and frontier
limits, the leaf-heavy root reset, slow child release, and immediate
branching semantics. Compare all rows against 564e2848.

### Directory read and output qualification

The [eleven full ordinary Linux comparisons](evidence/ordinary-runtime/round4/README.md)
include post-timing sorted pipe traces. Retain serial output pass-through,
parallel tail coalescing, native output and option code placement,
worker-owned primary directory buffers and the two-directory latency
window. The final build won 176/176 warm and 122/160 cold compared
to 174/176 warm and 113/160 cold for the same-host control. The strict
gate failed. Direct medians improved against control in 148/336 cases.

### Native utility integration v1

Integrate e69733f2 with main b5d0925b. Preserve main's VM launcher,
database and batch runtime changes. Use the shared ignore traversal for
Find and search, including grep's bounded serial preview and external
directory rules. The previous Find-only qualification won 298/336.
The previous grep qualification used a different feature set and host.

Build kujo, fd and rg together with the ordinary default release profile
and find-fd, search-rg and search-pcre2. Verify hashes before and after
measurement. Run both standard library modules, Find parity, ripgrep
differentials, the complete Find matrix and three rotating grep passes.
Keep correctness and performance results separate. The control for both
suites is the Find parent rebuilt with identical features.

The [joint Linux scorecard](evidence/joint-linux-20261219/README.md) records
all four commands, paired controls, platform checks and corrected regression
results. Find won 289/336 against bfd. Grep won 156/156 against bgrep across
three passes. The strict Find performance target remains open.
