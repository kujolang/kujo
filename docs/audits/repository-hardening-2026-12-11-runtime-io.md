# Kujo hardening follow-up, December 11, 2026

## Repository

Kujo is a Rust scripting runtime with bytecode and interpreter engines. This pass followed the default-feature paths for native file reads, local package and pack discovery, DocGen, editor CLI output, and benchmark reporting. It started at `4772f48ea518c533aa93b764796cf5dd26dbaab6` on a clean `main`. Implementation and verification used `codex/kujo-hardening-followup-20261211` to keep another set of changes in the main checkout isolated. The worktree incorporated the parallel changes through `8cbb4cef`. The verified implementation ended at `a42441dc741d5614f1bcb849bf167505f204adb7`.

The file boundaries rely on cap-std, Tokio and the existing filesystem capability. Kennel lockfiles name installed package roots. DocGen uses Serde JSON and workflow packs use YAML. The CLI's mapped JSON output serves editor and automation clients.

## Baseline

The default-feature library run in the main checkout reported 1,393 passing tests and nine ignored. A separate change set was already in progress when Cargo compiled that run. The prior December 11 audit records the baseline for the unchanged starting tree. The exact original benchmark source passed all three standalone tests. The locked dependency audit covered 625 crates. Paired measurements below used the exact original helpers at the starting SHA. No full-release aggregation or platform matrix was run.

## Findings

| ID | Priority | Area | Finding and evidence | Action | Status |
| --- | --- | --- | --- | --- | --- |
| IO-01 | P0 | Asynchronous text I/O | Both async text read APIs used whole-file Tokio reads. They bypassed the 8 MiB limit applied to normal file reads. | Validate the opened file and enforce the same byte cap in both APIs. Preserve promise rejection, input order, and indexed batch errors. | Fixed |
| IO-02 | P0 | Workflow packs | Pack discovery read all manifest bytes before validation. | Read regular UTF-8 YAML files up to 8 MiB and preserve the discovery diagnostic path. | Fixed |
| IO-03 | P0 | Kennel discovery | Automatic imports and named lookup loaded the complete lockfile, and duplicated path validation. | Limit both lookup paths to an 8 MiB regular UTF-8 lockfile. Share installed-directory resolution and preserve selection order. | Fixed |
| IO-04 | P1 | DocGen cache | Cache hits read whole files before validation. Invalid UTF-8 failed generation even though invalid JSON was a cache miss. | Cap entries at 32 MiB, derive a fresh result on malformed or oversized entries, and publish only cacheable entries. | Fixed |
| IO-05 | P1 | CLI output | Mapped JSON retained all mapped records while encoding. TSV formatting copied every field before concatenating. | Encode JSON a row at a time and accumulate TSV directly. Check byte-identical JSON and empty TSV fields. | Fixed |
| IO-06 | P1 | Benchmark statistics | Mean and even median could overflow when adding valid durations. Standard deviation narrowed the entire value to 64-bit nanoseconds. Median sorted the full sample. | Use wide duration arithmetic and select the middle element. Test fractional medians and the full range of `Duration`. | Fixed |

The file readers check metadata on the opened handle and read at most one byte past the configured limit, so subsequent growth cannot bypass the read ceiling. Tests cover exact-limit and over-limit inputs, missing and invalid data, non-file cases, malformed cache recovery, and successful package lookup. Regular-file symlink targets retain existing behavior. Neither the batch result nor the DocGen symbol corpus has a new aggregate memory limit.

## Performance and efficiency

Seven alternating pairs measured the full `Statistics::from_samples` call in optimized standalone Rust on Intel macOS. The workload generated deterministic pseudorandom durations from 0 to 10 ms. A warm-up pair preceded measurement. The original and updated mean, median, standard deviation, extrema, and sample count were equal. Times below are microseconds per batch of repeated calls.

| Inputs and repeated calls | Baseline median (range) | Candidate median (range) |
| --- | ---: | ---: |
| 1,001 inputs, 300 calls | 79,411 (27,029–133,309) | 22,139 (11,511–30,450) |
| 200,000 inputs, eight calls | 403,896 (263,752–857,703) | 67,921 (58,480–106,624) |

The smaller workload's ranges overlap. These figures apply to the statistics helper. A separate allocator-instrumented process measured peak additional requested heap bytes during mapped pretty JSON serialization. The inputs were created before measurement and both builds emitted byte-identical JSON. The process RSS was unmeasured.

| Records | Output bytes | Baseline peak bytes | Candidate peak bytes |
| --- | ---: | ---: | ---: |
| 64 | 16,898 | 141,888 | 50,569 |
| 10,000 | 2,640,002 | 20,781,456 | 6,292,873 |

The CLI emitted the same JSON bytes and tool schemas retained their existing definitions. No binary-size, end-to-end runtime, or RSS comparison was performed.

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Read the repository guide, current hardening audit, feature configuration, release gates, runtime implementation and contract tests. Recorded baseline test, formatting, dependency, and helper results separately. |
| 2–4 | Examined CLI mapped output, statistics, DocGen discovery and cache ownership, async I/O, package resolution and persistent queue lifecycle. Changed duplicated path validation and avoidable temporary allocations. |
| 5–6 | Reviewed AI cassette and tool-loop handling, MCP package delegation, output caps in the workflow runner, command JSON, and agent-facing guide structure. Kept schemas, replay, diagnostic detail and report bytes unchanged. |
| 7–8 | Examined file type and size checks, trust and capability dispatch, subprocess status, static HTTP controls and release downloads. This pass adds regular-file and byte validation to four consumers. |
| 9–10 | Reviewed atomic cache publication, deterministic pack and Kennel discovery, async read ordering, and file and editor output contracts. Preserved existing capability and selection semantics. |
| 11 | Audited the locked dependency graph and reviewed the existing CI advisory gate. Cargo dependency versions and features are unchanged. |
| 12–13 | Added local behavioral regression tests to the existing Rust suite and ran affected CLI, module, documentation and workflow checks. No timing threshold was added to CI. |
| 14–16 | Updated the affected native reference, language spec, pack guide, DocGen guide and changelog. Reviewed optional JIT and benchmark code, compatibility paths, and agent commands. Optional features and experiments retain their existing gates. |
| 17–18 | Implemented the six findings, measured the changed helpers, and ran the checks below. |

## Compatibility and cross-repository follow-ups

Public signatures, JSON schemas, cache format, configuration, and environment variables are unchanged. The text and package metadata readers now reject or ignore inputs above the documented limits. For larger artifacts, callers can use existing range or streaming APIs, or divide the inputs. Larger DocGen results still render and are extracted again on future runs. Mapped serialization now stops at the first serialization error. The shipped CLI call sites map records without side effects and still write complete JSON only after successful serialization.

No changes in adjacent repositories are required by these fixes. Reviewed local SSG, Email, RAG, and SDK Kujo sources did not show calls to the affected asynchronous text helpers. Windows and Linux CI remain the platform evidence for their respective filesystem behavior.

## Verification

The default-feature Cargo verification used Rust 1.96.0 on Intel macOS:

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --test cli_contracts --test cli_json_contracts \
  --test module_cache_source_state --test package_module_workflow_integration \
  --test diagnostics_golden --test docs_examples --test readme_contracts \
  --test docgen_universal --test workflow_control_contracts -j 3
```

- 1,551 Rust tests passed. Eleven were ignored by the suite configuration.
- `kujo test --runtime vm` and `kujo test --runtime dual` each passed 150 runnable fixtures. Eleven configured fixtures were skipped in each run.
- `rustc +1.89.0 --edition=2021 --test src/benchmarks/stats.rs` and the resulting test binary passed four tests.
- `cargo fmt --all --check`, `git diff --check`, and `cargo audit --deny warnings` passed.
- `bash .github/scripts/check-release-state.sh` and `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
- The code diff was byte-identical across the final rebase over the documentation-only commit `8cbb4cef`. Both runtime suites ran from the rebased checkout.

## Remaining work

- **P0 and P1:** No open findings from this pass.
- **P2 verification:** Windows and Linux platform passes, the full Cargo integration matrix, and the full Clippy gate remain outside the local receipt.
- **Needs more evidence:** Aggregate memory policy for asynchronous batch results and the DocGen symbol corpus requires representative workloads and a caller compatibility review.
- **Not worth changing:** The existing detailed diagnostic output and the optional feature gates have supported consumers. This pass preserves them.
