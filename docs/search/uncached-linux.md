# Uncached Linux grep follow-up

See the [full release I/O comparison](grep-release-io.md) for subsequent measurements.

The target is for ordinary Kujo grep to beat both default rawgrep and
rawgrep with its Fragment Cache disabled on the same two queries as the
[earlier comparison](rawgrep-comparison.md). No Kujo cache directory,
watcher, index, special filesystem permissions or results from prior
queries are used. The operating system's page cache remains warm.

**The uncached target remains open.** Five warmups preceded 75 measured
rounds per pattern in rotating order. Means and medians in milliseconds
are from the same series, including process launch and output to /dev/null.
The harness compared sorted paths, line numbers, contents and multiplicity
before timing. All variants agreed on 1,015 literal and 645 regex records.

| Search build | TODO mean (median) | `[A-Z]+_SUSPEND` mean (median) |
| --- | ---: | ---: |
| Before | 199.40 (180.52) | 170.67 (161.36) |
| Streaming only | 185.40 (170.67) | 160.74 (148.77) |
| Both changes | 182.61 (168.01) | 145.33 (136.48) |
| rawgrep | 86.03 (46.53) | 42.72 (38.38) |
| rawgrep --no-cache | 118.32 (106.70) | 107.36 (99.48) |

Both changes together reduced mean search time by 8.4% and 14.8%.
The candidate beat the baseline in 49 and 59 of the 75 rounds respectively.
The rawgrep literal outliers illustrate the host variability.
[All 750 timings](evidence/grep-uncached.csv) include those outliers.
A separate exploratory 15-round series had mean times of 260.53 and
303.61 ms before and 239.36 and 229.38 ms after. Do not pool the series.

## What costs time

- **P1, traversal.** The old normal-output path queued individual files
  and resolved each path from the working directory. On a sufficiently
  branched Linux root, the candidate reuses the existing ignore walker's
  streaming mode, distributes directories and opens known regular leaves
  from their parent descriptor. It keeps validation of the opened file,
  refuses replaced links and retains the normal path for long names.
  Flat roots retain file scheduling. A bounded preview of the first 64
  entries only influences scheduling. Selection still belongs to the walker.
- **P1, scanning.** Sparse numbered output counted newlines in files with
  no possible matches. A mandatory literal can now reject the first
  window of an ordinary untranscoded file when a separate positional
  read confirms EOF. It never infers EOF from metadata or a short read.
  Growth, ambiguous probes, BOMs, inverted selections, statistics and
  missing filters retain the existing scanner. Positive files still go
  through ordinary record matching, numbering and binary handling.
- **P1, remaining I/O.** A separate traced literal run showed 13,349
  positional reads in both Kujo builds. The new path reduced openat
  calls from 6,694 to 6,305 and fstat from 6,690 to 6,262. Statx calls
  rose from 20 to 449. Syscall counts include startup and traversal.
  Traced times were excluded. A four-worker Rust probe with pre-enumerated
  paths averaged 124.39 ms for open, regular-file check, read through EOF
  and close over 15 runs. Without metadata checks it averaged 107.34 ms.
  These are separate diagnostics under variable load, not additive timings
  or a theoretical lower bound.
- **P1, competitor.** With the Fragment Cache warm, rawgrep reported
  searching 398 files (26.48 MiB) for the literal and 204 (12.81 MiB)
  for the regex. With it disabled rawgrep searched all 6,255 files
  (144.84 MiB) but retained its directory and binary caches. It also
  had read access to the dedicated loop volume. Kujo used file APIs.

## Scope and verification

The starting point was kujolang/kujo at a2d059fa on perf/grep-warm.
The streaming pilot corresponds to 03ee0423 before a closure parameter
cleanup. The combined source is fc7eeb0c. No new dependency, unsafe code,
CLI flag, runtime API, JSON change,
persistent state, service or cross-repository dependency. The work was
limited to search. AI prompts, model registration, replay, token costs,
package size and unrelated subsystems were outside scope. No fallback
was removed. The timing harness stays outside CI.

This rerun used a new Ubuntu 24.04 Lima guest, four vCPUs and 4 GiB RAM,
the same Linux 7.3 drivers/net C and header subset (151,880,057 bytes)
on ext4 and the same checksum-verified rawgrep 0.3.1 binary. The Mac
was heavily loaded, reported CPU speed limits as low as 44% and had
little free disk space. Compare only within this run. The prior 46 ms
reference and prior full CLI timings do not transfer to these conditions.

The timed Kujo builds use the repository search sources, path security
module, process signal handlers, lockfile dependency versions and vendored
walkers in a focused Rust 1.96.0 release binary. Its entry point calls
search::cli after skipping the executable and grep arguments. The full
runtime was excluded for disk and CPU pressure. The short program name
in the timing driver affects help and shell completions. The full grep
dispatch first checks a single-file -F path that does not apply to -n.
These measurements isolate the search changes and cannot establish an
end-to-end Kujo binary win.

Focused build and test commands ran inside the guest. The micro package
included the unmodified search module, path_security.rs and the source
signal handlers. Cargo built the timing variants with release optimization.
For the focused tests only, the pilot package used opt-level 0 with release
dependencies. The first CLI test run exposed the timing driver's shortened
name in Nushell completion. Repeating with the actual grep dispatch and
name from src/main.rs passed all 23 tests. No production completion change
was needed. The new test compares serial and parallel output with a
split match, UTF-16 BOM, NUL, last line without newline, nested rules,
hidden entries and links. All 102 search unit tests passed.

```sh
cargo build --offline --release -j2
cargo test --offline --release --bin pilot -- search:: --test-threads=2
CARGO_BIN_EXE_kujo="$PWD/target/release/pilot" \
  cargo test --offline --release --test search_cli_contracts -- --test-threads=2
rustfmt --edition 2021 --check src/search/mod.rs tests/search_cli_contracts.rs scripts/grep_head_to_head.rs
git diff --check
```

The last two commands passed in the source checkout. SHA-256 checks
matched the changed search modules, CLI contract source and benchmark
harness between host and guest. The full runtime, native API integration,
optional search features, other platforms and whole-repository suite were
not built in this follow-up. Use full release builds on an idle host before
drawing conclusions about end-to-end speed.

Run the comparison on full binaries with the earlier build settings.
The three Kujo slots here correspond to the baseline, streaming alone
and both changes. The harness labels them release, main and candidate
respectively. They are branch variants in this experiment.

```sh
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o compare
RUNS=75 ./compare ./before ./streaming ./after ./rawgrep corpus/drivers/net --uncached
```

The next useful measurement is the same series on an idle Linux machine
with full release builds, including a flat tree and a tree dominated by
one large directory. Verify file selection and per-query results before
considering further changes to file scheduling or read batching.
