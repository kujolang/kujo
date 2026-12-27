# Linux grep comparison on network drivers

See the [uncached follow-up](uncached-linux.md) for a separate evaluation
of the default search path with all Kujo reuse disabled.

The question was whether Kujo could beat rawgrep with and without its
Fragment Cache, and separately average under 46 ms. Use the measured
means for that decision. The 46 ms target came from a previous run on
the same Mac. It is not a portable performance budget.

## Results

Times in milliseconds across three series of 75 runs per query. Each cell
shows the arithmetic mean followed by the median in parentheses.

| Configuration | `TODO` | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Kujo v1.11.0 published | 48.60 (45.83) | 239.90 (232.34) |
| Kujo main | 52.18 (49.53) | 299.26 (298.42) |
| Kujo candidate, default | 52.16 (49.69) | 52.33 (50.08) |
| Kujo candidate, warm metadata cache | 28.57 (27.24) | 26.53 (25.72) |
| Kujo candidate, warm watcher | 14.58 (14.15) | 11.87 (11.61) |
| rawgrep | 14.56 (14.21) | 14.75 (14.31) |
| rawgrep `--no-cache` | 32.02 (31.38) | 35.16 (34.32) |

Main took 7.4% longer for the literal and 24.7% longer for the regex than
the published release on this setup. Build differences limit attribution.
The default fix reduced regex time by 82.5% versus main and had essentially
no effect on literal time. Neither default mean met 46 ms or beat rawgrep
with its Fragment Cache disabled.

Both optional modes cleared 46 ms on both queries. Metadata reuse beat
rawgrep `--no-cache` by 10.8% and 24.5% respectively. With the watcher,
the regex took 19.5% less time than default rawgrep and won 210 of 225
paired rounds. Treat the literal as a tie. Kujo won 118 of 225 rounds,
but its mean was 0.02 ms higher. The three series had literal means of
14.74, 14.79 and 14.22 for watched Kujo versus 14.97, 14.67 and 14.03 for
rawgrep. The watcher took 83.67 to 97.57 ms to prepare per query, excluded
from the table. This mode suits repeated identical searches on unchanged
inputs. A new pattern needs its own preparation.

The earlier 46 ms reference was much slower than rawgrep in these runs.
Clearing that threshold alone would overstate competitiveness here.

## Baselines and procedure

This review covers `kujolang/kujo` branch `perf/grep-warm`. The baseline
was main at `59ece306ba1f90935c4f551111059e5eb0644d44`. Main advanced to
`84200d19a9f5b3c105f659ea18f279bda754fcfc` during the build. Source,
vendor, Cargo manifest and lockfile, build script, configuration and modules
were identical across these revisions. The tested code ends at
`500a7e9581fa0f4f9a070d27d9acd705835b2b06`.

The [published Kujo 1.11.0 Linux x64 archive](https://github.com/kujolang/kujo/releases/tag/v1.11.0)
and [rawgrep 0.3.1 x86-64 binary](https://github.com/rakivo/rawgrep/releases/tag/v0.3.1)
matched their published SHA-256 digests. The two source builds used the
same Rust 1.96.0 compiler, release optimization, 16 codegen units, system
OpenSSL and runtime-network without other default runtime features or LTO.
The published release used its own build settings. Comparing main with
the candidate isolates source changes better than comparing either with
the release artifact.

One four-vCPU Ubuntu 24.04 Lima VM with 4 GiB of memory on an Intel
i7-9750H ran both tools. The source tree was on an ext4 loop volume.
Only that volume was made readable to rawgrep. Kujo used ordinary file
access. Input was the 6,255 C and header files under drivers/net from
[Linux 7.3](https://cdn.kernel.org/pub/linux/kernel/v7.x/linux-7.3.tar.xz),
151,880,057 bytes. The Linux patterns and warm-run count follow the
[rawgrep methodology](https://rakivo.github.io/rawgrep-website/#bench).
This is a smaller tree. Neither cold OS caches nor Chromium were tested.

Each timed command launched a new process with `-n`, default worker count
and stdout redirected to /dev/null. Five warmups per command preceded 75
measured runs per pattern with rotating order. The harness checks matching
paths, line numbers, contents and multiplicity through pipes before timing.
It sorts records and removes the one separator space added by rawgrep.
The watcher runs once per query before timing. Every timed watch client
still requests the path list and searches the current contents of the
candidate files. Rawgrep's `--no-cache` leaves directory and binary verdict
caches active. Neither tool's repeated-query results measure cold startup.

### Reproduction

Build main and the candidate from their respective checkouts, saving each
binary at a distinct path. In an isolated Linux environment use an ext4
test volume accessible to rawgrep, a private cache path outside the corpus
that does not yet exist, and the generic x86-64 rawgrep release.

```sh
OPENSSL_NO_VENDOR=1 CARGO_PROFILE_RELEASE_LTO=false \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
cargo +1.96.0 build --locked --release --no-default-features \
  --features runtime-network --bin kujo

rustc --edition=2021 -O scripts/grep_head_to_head.rs -o compare7
./compare7 ./release ./baseline ./candidate ./rawgrep corpus/drivers/net \
  "$PWD/final-cache" > runs.csv 2> results
```

The harness expects the Linux driver paths without colons. It stops its
own watchers when done. Remove the dedicated cache after the run. The
[raw samples](evidence/grep-head-to-head.csv) retain outliers. Compare
same-run timings because host load and virtualized I/O varied considerably.

## Review and changes

| Priority | Finding and evidence | Action and status |
| --- | --- | --- |
| P1 | A class followed by a literal suffix could lack a usable prefix. The line scanner then dispatched the regex on millions of records. | `scan.rs` extracts a mandatory trailing HIR literal for single-line concatenations. It locates candidate records and rechecks the complete line. Count paths that move a match cursor still require a prefix. Implemented and differentially tested. |
| P1 | Reopening and reading 144.84 MiB for each repeated query dominated sparse searches. | `miss_cache.rs` and `command.rs` reuse negative results only after metadata validation. Traversal and ignore rules remain live. Implemented as an opt-in. |
| P1 | Even the negative cache repeats traversal and thousands of metadata lookups. | `watch.rs` and `walk.rs` allow a foreground process to monitor stable directories and supply matching paths to parallel workers. Larger files start first. Implemented with an explicit trust boundary. |
| P2 | An earlier release-only comparison could not isolate main or detect a different output set. | The standalone Rust harness adds paired builds and normalized record checks. No timing threshold runs in CI. |

### Boundaries and limitations

Default searches write no persistent cache. The optional Linux settings
`KUJO_GREP_CACHE` and `KUJO_GREP_WATCH` are documented in the
[usage guide](usage.md). They change neither JSON, exit conventions,
the embedded API nor capability checks. No new dependencies, network
services, raw-device access or unsafe Rust were added to Kujo.

The miss cache uses eight bounded slots with a maximum of 32,768 metadata
records each, private modes, checked reads, checksums and serialized atomic
publication. It assumes trusted local files and reliable timestamps. The
watcher caps tree entries and path payload, checks for pending events before
sending names, and exits on change, overflow or inactivity. Clients require
the same query and root, bound the response and validate relative paths.
A watcher needs an explicit warmup and a separate process. Neither optional
mode is appropriate for hostile trees, unreliable change notifications or
memory-mapped writers. Same-user cache tampering is outside the trust model.
No lines are replayed. Ignore changes, permissions, directory membership,
caller configuration and output destinations need to remain within the
documented limits. There is no cross-repository dependency.

The hardening review covered search dispatch, matcher and reader cost,
bounded memory, ownership, diagnostics, concurrent workers, file selection,
CLI and embedded contracts, existing dependencies, tests, CI and docs.
Model registration, prompts, replay and retries are outside this local
search path. The harness prints short summaries and stores detailed samples
separately. No evidence justified removing existing fallbacks. Peak RSS,
package size, token usage and unrelated runtime behavior were not measured.

## Verification

- `cargo fmt --check`, `rustfmt --edition 2021 --check scripts/grep_head_to_head.rs`
  and `git diff --check` passed. The build commands above passed on both revisions
  with existing warnings outside search. SHA-256 comparisons verified the 13
  baseline search Rust files and all changed search sources, the CLI test
  and the timing harness in the guest.
- The focused Linux unit harness used `rustc --edition=2021 --test` with
  release dependencies, the search module, path validation and the runtime
  signal handlers. Running `./suite search:: --test-threads=2` passed 102
  tests including split records, invalid UTF-8, alternation, miss-cache
  corruption, replacement and watch invalidation.
- The two integration test files were compiled directly with
  `rustc --edition=2021 --test`, release dependencies and
  `CARGO_BIN_EXE_kujo` set to the final executable.
  `./search_cli_contracts --test-threads=2` passed 22 tests and
  `./search_native_contracts --test-threads=2` passed six. These include
  stdin, ignore rules, helpers, mutation, exit codes and embedded search
  in both runtimes. An exploratory search-only executable could not run
  Kujo scripts. The full executable passed those six contracts.
- The benchmark was repeated three times with fresh Kujo directories.
  All seven configurations returned the same 1,015 literal and 645 regex
  lines. The harness verifies the watch process remains alive throughout.
  Full-repository tests, optional PCRE2 and other platforms were outside
  this focused Linux comparison. The VM's limited disk space motivated the
  focused Rust harnesses and the smaller runtime feature set.

## Checking consistency with cache and watcher disabled

For new `--uncached` comparisons, use a multiple of ten measured rounds.
The harness rotates five tools and reverses the sequence after five
rounds. Every tool runs twice in each position, and every ordered pair
of distinct tools occurs twice as neighbors within rounds over a cycle.
Earlier CSVs used cyclic rotation alone. Standard error reports strict
same-round wins against the baseline and both rawgrep modes. The target
still uses unrounded means. See the [balanced confirmation](grep-output-prefix.md).
