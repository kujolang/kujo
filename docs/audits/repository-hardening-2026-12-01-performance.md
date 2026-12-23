# Kujo runtime and tooling performance hardening, 2026-12-01

## Repository and baseline

Kujo provides a Rust bytecode VM and interpreter, a CLI and language server,
and native data, math, and rendering helpers. This pass started on clean
`main` at `5a03396884553b1e69240b73c12d607fca00c293`. The verified implementation
ends at `a54f28a9a228dd8002ec04069a63fedaea7ffe31`. The selected paths serve command-line lint
clients, DocGen and its agent gap reports, the SSG Markdown renderer, data
conversion callers, and local vector ranking.

The locked network-enabled library baseline passed 1,198 tests with two
ignored. The paired probes used the existing library artifact built from that
source and a candidate from the same profile. No baseline test failures were
observed in this profile.

## Findings and fixes

| ID | Priority | Area | Evidence | Change and coverage | Status |
| --- | --- | --- | --- | --- | --- |
| D1-01 | P1 | Lint scaling | Each fallible call restarted a source-line iterator to inspect its preceding line. Nested try blocks also rescanned active depths. | Keep the previous-line flag and pop exited try depths from the stack. Exercise CRLF and the exact preceding-line heuristic. | Fixed |
| D1-02 | P1 | Lint lexical work | Unused and unreachable rules tokenized the whole document independently. Delimited terminators scanned forward from every opener. | Share one token stream and match each delimiter kind in one pass. Preserve behavior for incomplete text and mixed delimiter kinds. Test nested return expressions. | Fixed |
| D1-03 | P2 | Lint allocations | Every lint compiled three patterns, cloned identifiers for analysis and sort keys for output, and assembled fixes from owned copies of all lines. | Cache the ordered literal-type rules as a regex set. Borrow token names and sort keys. Write fixes directly into one output string. | Fixed |
| D1-04 | P1 | DocGen context | Each gap traversed every line of its source file to emit at most five numbered lines. | Group gaps by source path and share a borrowed line table per file. Test CRLF, internal blank lines, and file bounds. | Fixed |
| D1-05 | P1 | DocGen call indexing | Call matching compiled an escaping-based regex set for every symbol and cloned matched keys in the line loop. | Use the already-locked Aho–Corasick engine for overlapping literal matches, index only gap symbols, and cap each symbol by distinct matched lines. Check against the legacy search for overlapping names, punctuation, Unicode, duplicates, missing names, and result order. | Fixed |
| D1-06 | P1 | Markdown rendering | The renderer retained a surface-wide line vector, allocated each output fragment separately, then joined them. Unchanged inline text was copied. | Stream with one-line lookahead and append markup to a single output buffer. Borrow plain inline text and keep the order of escaping and markup substitutions. Test list, table, paragraph, quote, whitespace, and URI escaping boundaries. | Fixed |
| D1-07 | P1 | CSV input | Record iterators cloned or allocated strings and offset buffers per record. Header-aware parsing allocated identical key strings for every row. | Reuse records in both input modes and share header keys via the existing ref-counted representation. Keep strict quoting and record-width and field-count checks. | Fixed |
| D1-08 | P1 | CSV output | Per-row sorted maps, temporary string vectors, and scalar strings were rebuilt for each record. | Establish one lexical header order and reuse column slots, a record buffer, and numeric formatting scratch space across both dictionary representations. Verify escaping, missing cells, compound rejection, and secret redaction. | Fixed |
| D1-09 | P1 | Vector staging | Top-k created a floating-point allocation per row, including when no rows could be scored or scores were all tied at zero. | Validate every cell in the original order, stage scored rows contiguously, and emit only selected zero-score ties. Verify parallel output order, bit-identical nonzero cosine scores, and matrix error precedence. | Fixed |

## Performance and allocations

Five pairs ran in alternating order on Intel macOS 26.6.2 (Core i7-9750H,
Rust 1.96.0). Both libraries used the locked network-enabled Cargo test
profile with debug information and incremental compilation disabled. Both
drivers used `rustc --edition=2021 -C opt-level=2` and two Rayon threads. Each
sample ran in a fresh process. Internal timers exclude runtime and fixture
construction, process startup, and output hashing. Each workload had one
matching digest across all ten samples.

| Workload | Baseline ms (range) | Candidate ms (range) | Median allocation requests |
| --- | ---: | ---: | ---: |
| Lint 2,000 lines with fallible calls | 1,230.5 (1,009.5–1,694.3) | 76.8 (70.8–92.7) | 33,648 → 14,042 |
| DocGen for 600 undocumented symbols in one file | 1,960.6 (1,769.1–2,673.2) | 38.5 (29.0–43.7) | 45,014 → 17,139 |
| Render 1,500 mixed Markdown sections | 264.5 (234.4–282.7) | 247.5 (200.1–302.8) | 66,735 → 17,223 |
| Parse 18,000 headerless CSV rows | 242.4 (201.0–416.4) | 218.9 (184.6–257.9) | 234,029 → 180,029 |
| Parse 18,000 CSV records with headers | 686.8 (575.0–784.6) | 356.0 (327.3–370.4) | 324,037 → 108,039 |
| Export 18,000 CSV records | 423.9 (379.8–533.0) | 236.9 (208.9–278.9) | 126,012 → 20 |
| Top 20 from 16,000 vectors of 16 dimensions | 211.8 (174.2–346.1) | 118.5 (104.2–246.8) | 48,106 → 112 |
| Validate the same matrix with k = 0 | 117.5 (107.0–129.4) | 53.0 (51.6–58.0) | 48,022 → 9 |

Markdown and headerless CSV timing ranges overlap. The allocation reductions
were repeatable. CSV export requested about 2.10 MB of allocations and
reallocations, down from 11.39 MB. DocGen requested about 2.00 MB, down from
9.30 MB. The DocGen line table lives for one source file at a time.

For the original measurements use the driver at `8cf4158f`. For the current
driver add the [single-thread counter flag](../../benchmarks/langarena/probes/ALLOCATION_COUNTERS.md)
to the command below. Keep the driver constant across both builds.

See the [driver](evidence/kujo-runtime-performance-2026-12-01.rs) and
[paired samples](evidence/kujo-runtime-performance-2026-12-01.json). To repeat,
build each pinned revision using the test command below with `--no-run`. Link
the same driver against each matching library and dependency directory. The
`kujo_lib` variable is the matching Cargo-built `libkujo-*.rlib`.

```bash
rustc --edition=2021 -C opt-level=2 -L "dependency=$kujo_deps" \
  -L "native=$(pkg-config --variable=libdir openssl)" \
  --extern "kujo=$kujo_lib" "$driver" -o "$probe"
RAYON_NUM_THREADS=2 "$probe" lint
```

Run both binaries in alternating order for each workload named in the samples.
The driver emits milliseconds, allocation requests, requested bytes, and a
digest per run.

## Compatibility and trust boundaries

The affected Rust APIs, CLI flags and output schemas, data formats, environment
variables, and egress behavior retain their documented contracts. Lint retains
the stable order and CRLF-fix behavior. DocGen keeps the six-line call-site
limit and the five-line source windows. Extremely large literal indexes can
now produce call-site evidence in cases where regex compilation previously
failed. CSV preserves lexical headers, typed input behavior, quoted fields,
and secret redaction. Vector operations retain their limits, score ties, and
first-error order. The Markdown trust boundary still escapes HTML and checks
link targets before emitting attributes.

The DocGen matcher now declares Aho–Corasick as a direct dependency. Version
1.1.5 was already locked transitively. No package versions were added or
upgraded. Locked advisory checking used the existing local advisory snapshot.
No cross-repository update is required.

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Checked Git identity, prior audits, release and feature gates, public contracts, and locked source and test dependencies. Ran the existing library baseline and measured the selected production paths. |
| 2–4 | Followed source scans, match engines, staging and conversion buffers, formatting, and output construction on normal entry points. Measured time, allocation requests, and output equality. |
| 5–6 | Checked DocGen gap report limits, machine-readable lint and DocGen output, and the prior tool-loop sharing work. Model history, tool schemas, replay/retry behavior, handoffs, and provider token use were outside the changed paths. |
| 7–9 | Checked malformed records, first-error selection, link escaping, deterministic source and result order, and Rayon row ownership. File publication, subprocess lifetime, transport, and credential handling were outside this performance pass. |
| 10–11 | Reviewed native APIs, CLI schemas, fixture contracts, and the direct locked dependency edge. |
| 12–13 | Added targeted behavioral regressions. Timing and allocator measurements are diagnostic. Existing tests enforce the public contracts without machine-specific thresholds. |
| 14–16 | Updated DocGen and vector contracts and the changelog. Removed repeated work from the affected paths. Kept unrelated compatibility and release assets. |
| 17–18 | Implemented and verified the optimizations against the locked network-enabled profile. |

## Verification

- Pre-edit `OPENSSL_NO_VENDOR=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=3 cargo test --locked --offline --no-default-features --features runtime-network --lib` passed 1,198 checks, with two ignored.
- Candidate `OPENSSL_NO_VENDOR=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=3 cargo test --locked --offline --no-default-features --features runtime-network --lib --test csv_rows_contracts --test serialization_schema_hardening --test schema_vector_hardening_contracts --test docgen_universal --test cli_json_contracts` passed 1,203 unit and 96 integration checks, with two ignored.
- The published `kujo test --runtime vm` and `kujo test --runtime dual` each passed 150 fixtures. With `target/debug/kujo`, each mode passed 138 fixtures and reported 12 fixtures that require disabled database, archive, or image APIs. This reproduces the previous network-enabled build's fixture boundary.
- `cargo fmt --check`, standalone `rustfmt --edition 2021 --check` for the probe, `git diff --check`, `cargo metadata --locked --offline --format-version 1 --no-deps`, `cargo audit --no-fetch --deny warnings`, `bash .github/scripts/check-contract-version-sync.sh`, `bash .github/scripts/check-release-state.sh`, and `bash scripts/release_candidate_gate.sh --roadmap-only` passed.

**P1 verification boundary.** The full default-feature matrix was outside the
local run. Released builds additionally include database, archive, image, PDF,
and JIT support. Allocation-request measurements do not describe peak RSS,
and this pass did not measure LTO, binary size, or provider token usage.
