# Kujo performance roadmap to the top five

[Main regression report](LANGUAGE_INDEX_MAIN.md) · All six modes passed the family regression gate. Source peak RSS rose 2.07%.

**In progress · 2026-12-24 · Kujo 1.11.0 baseline**

[Kujo vs. the 94-entry field](LANGUAGE_INDEX_COMPARISON.md) · [Benchmark runbook](LANGUAGE_INDEX_BENCHMARKS.md) · [Native compiler checklist](NATIVE_COMPILATION_CHECKLIST.md) · [Performance guide](PERFORMANCE.md)

**Success means a published rank of 5 or better** for a supported Kujo release
in the [Agentic Language Index](https://language-index.parkerhunt.me/).
Aim for a two-point lead over fifth in qualification. Track default VM and
opt-in executables separately. Confirm with the index maintainer which build
and launch modes qualify before investing in a submission. If the index
continues to run source only, the source path must earn the rank.

## Baseline and cost model

[Edition 12](https://language-index.parkerhunt.me/languages/kujo/) ran
Kujo 1.11.0 at 82c79a67849d on an i9-14900HX. Its host reported pressure
and throttling. Use these figures for sizing the problem. Establish a new
same-host control for every optimization.

| Entry | Rank | Index | Wall ms | CPU ms | Peak KiB | Typical tokens |
|---|---:|---:|---:|---:|---:|---:|
| Kujo | 69 | 22.57 | 33.78 | 31.71 | 17,606 | 81 |
| C | 13 | 50.00 | 0.5665 | 0.4419 | 2,081 | 105 |
| H0 | 5 | 69.57 | 0.5545 | 0.3992 | 214 | 46 |

Each task earns `100 × C cost / (C cost + Kujo cost)` per measure.
Average wall and CPU for speed, peak RSS for memory, and the three tokenizer
scores for source. Give each category one third. Average within each of
24 families and then across families. The separate startup probe does not
score, but every measured batch includes process launch.

Kujo earned 1.45 speed, 10.57 memory and 55.68 source points. Holding
source constant requires about 153.03 combined speed and memory points
to tie fifth. Even matching H0's two category scores yields only 65.48.
At C speed, perfect memory still yields only 68.56. **Both runtime costs
must fall, and source brevity must survive.** Replaying the actual scorer
with each task at 60% of C wall and CPU and 7% of C RSS gives 70.54.
For a margin, aim for 55% and 5% respectively (about 71.8 points).
These are modeled ratios, neither forecasts nor guaranteed future ranks.

## Delivery sequence

Each row is a proposed engineering exit gate. Relative gates use the same
workload, host and build options on both sides. Measure with the
[runbook](LANGUAGE_INDEX_BENCHMARKS.md), including its regression rules.
Every phase records wall, CPU, RSS, startup, source score and coverage.
Keep the emitted source fixed through all five phases.

| Phase | Owner | Comparison | Required improvement |
|---|---|---|---|
| 1. Persistent bytecode | Frontend and VM | Warm source vs cache disabled | ≥30% lower startup and ≥15% lower batch wall |
| 2. Precompiled artifacts | Bytecode and CLI | Explicit artifact vs phase 1 warm source | ≥20% lower startup and ≥10% lower RSS |
| 3. Lightweight launch | Runtime and packaging | Same artifact before and after | ≥50% lower startup and RSS, target ≤3 ms and ≤4,096 KiB |
| 4. VM execution | VM and standard library | Same phase 3 launcher, old vs new VM | ≥2× throughput, ≥30% lower batch CPU and wall |
| 5. Native executable | Compiler and release | Complete native suite vs contemporaneous C | Index ≥71.57 on edition 12 inputs and ≥2 points over the latest fifth-place reference for submission |

Run phases 1 and 2 against one bytecode format. Start phase 3 profiling
and phase 5 feasibility alongside phase 1. Freeze the phase 3 launcher for
phase 4 attribution. Native code generation can proceed independently of
VM speed work once language and effect boundaries are agreed. A missed
gate triggers investigation and a recorded decision to revise, retry or
drop the optimization. Never lower a target after seeing results without
documenting the original result and rationale.

## 0. Establish the control

[Phase 0 and 1 measurements and open gates](LANGUAGE_INDEX_PHASE_0_1.md)

- [x] Verify the archived score and cutoff with the upstream scorer.
- [x] Verify one measured block per program with Kujo 1.11.0 on macOS.
  All 15,360 answers matched. Suite SHA-256
  `47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a`.
- [x] Pin release and main separately on Linux x86-64. All three control
  pairs per build passed the ≤5% spread gate. [Results](LANGUAGE_INDEX_PHASE_0_1.md#linux-controls).
- **Open** Verify exclusive CPU reservation and throttling telemetry on the
  qualification host. Hosted runs pinned CPU 3 without physical exclusivity.
- [x] Record startup (one checked input), batch (160), and the upstream
  --volume panel (160 and 1,280 inputs, one program per family). Report
  verified answers per second including startup.
- [x] Trace src/runtime_cli.rs from source read through parse, compile,
  VM creation and execution. Correlate runtime counters with external time,
  page faults, loaded libraries and allocation samples in separate runs.
  Treat inclusive spans as overlapping. Do not sum them as a timing model.
- [x] Add empty script, hello, import-heavy, JSON and denied-effect controls.
  [Frozen controls](../benchmarks/language-index/controls.sh) passed on macOS Kujo 1.11.0, including exact denied-effect stderr and exit 4.

## 1. Persistent bytecode cache

The index launches one 26,989-byte suite for each selected task. A fresh
VM without caching parses and compiles all 96 functions. The 26.77 ms published
one-input probe includes work beyond compilation. Measure the removable
cost directly.

- [x] Define a versioned, deterministic representation for compiler chunks in
  [the private codec](../src/runtime_cli/cache/codec.rs). Encode instructions, constants, spans, functions,
  binding kinds and captures. Rebuild process-local identities and tables.
  Exclude runtime values, secret wrappers, grants and JIT pointers. Source
  literals require [private storage](BYTECODE_CACHE.md).
- [x] Key the entry on source content and identity, compiler lockfile, ABI,
  target and flags. Since no dependencies are compiled into this entry,
  resolve imports and transitive content live on every run. Require a full
  dependency and project lockfile key before caching any resolved graph.
- [x] Integrate lookup before parsing in src/runtime_cli.rs. Recheck source
  limits, read rights and import policy on every launch. Start opt-in with
  private per-user storage, bounded size, eviction, atomic replacement and
  concurrent writer tests. Disable implicit disk access in restricted mode.
- [x] Verify lengths, operand types, branch targets, stack depth, slots,
  captures and resource bounds before use. A checksum alone cannot establish
  trust. Reject untrusted storage. Invalid entries must fall back to source
  once, before any user effects, with unchanged stdout and diagnostics.
- [x] Measure disabled, first fill, warm hit, changed dependency, corrupt
  entry and read-only cache across fresh processes. In a separate diagnostic
  pass prove 100% warm hits, zero parse/compile calls on hits and zero stale
  executions. All 96 profiled warm launches skipped compilation and passed.
- [x] Meet Phase 1 budgets on the [direct Linux VM](LANGUAGE_INDEX_PHASE_0_1.md#direct-linux-result).
  Startup fell 50.5%, batch wall 26.3% and RSS 11.8%. First-fill p95
  was 106.1% of disabled. All three pairs passed. The ordinary embedded
  launcher missed the speed gates. Keep both changes opt-in.
- [x] Ship a disable switch and cache purge procedure before considering
  defaults. Preserve no-write behavior when disabled.

## 2. Explicit precompiled bytecode

A build step should let a user deploy a validated program without supplying
its source tree. This artifact still needs a compatible VM.

[Artifact format and rebuild policy](BYTECODE_ARTIFACTS.md) ·
[Paired trials and reproduction](LANGUAGE_INDEX_PHASE_2.md)

- [x] Specify build and run interfaces, extension, compatibility window,
  overwrite rules and diagnostic codes. Reuse phase 1 verification, add a
  manifest for entrypoint, dependencies, debug maps and required features.
  Treat required capabilities as requests only.
- [x] Produce identical bytes in two clean directories. Normalize paths and
  ordering. Compile without running top-level effects. Define whether each
  import is embedded or must be resolved at launch and fail closed on drift.
- [x] Load directly into a fresh VM without frontend initialization. Preserve
  argv, working directory, relative imports, error locations and exit codes.
  Reject truncated, incompatible and unsupported artifacts before execution.
  Never silently rebuild explicit artifacts from neighboring source.
- [x] Compare the same suite from warm source and a read-only artifact on a
  clean host without source. Require zero frontend calls and 96/96 parity.
  Record artifact bytes, build time, build RSS and break-even launches
  (ceil of build time divided by positive per-launch savings). Report no
  break-even if savings are nonpositive. The standard runner passed 96/96,
  with a 34,043-byte artifact and a 20-launch break-even.
- **Open** Enforce the phase table. Standard runner startup fell 13.86% (target
  ≥20%) and peak RSS fell 14.87% (target ≥10%). Packed Linux layout
  reduced startup 10.05% and RSS 23.84%. The original runner still misses startup.
  Phase 3 clears both thresholds with the optional Linux static launcher.
- [x] Test rollback by running the original source with an empty cache.
  Publish the format version and rebuild policy before distribution.

## 3. Lightweight runtime initialization

[Launcher contract](LIGHT_RUNTIME.md) · [Verification and trials](LANGUAGE_INDEX_PHASE_3.md)

- [x] Profile full CLI, existing kujo-run and kujo-data where supported.
  Record their trust and feature limitations. Use them as diagnostic
  controls only. Attribute loader, registry, VM setup, allocator and I/O
  costs using page maps and sampled stacks.
- [x] Split execution from tooling registration. Defer unused AI, database,
  network, media and other heavyweight initialization until authorized use.
  Share immutable metadata and right-size initial stack and table capacities.
- [x] Keep capability checks before effects. Exercise first use, repeated
  use, concurrent initialization, denied operations, missing dependencies
  and initialization failure. Preserve builtin discovery and error semantics.
- [x] Compare empty, one-input, batch, imports and first JSON operation.
  Require both relative and absolute phase targets on the reference Linux
  host. Limit p95 first-use regressions to 5% per affected subsystem.
  Report file size and mapped versus resident pages separately.
- [x] Verify the ordinary source path benefits too. Keep eager initialization
  selectable during trials and revert individual deferred modules that regress.

**Verified on Linux x86-64** with the opt-in static PIE at `af46c5a7`.
Startup fell from 2.922 to 1.260 ms, peak RSS from 12,514 to 2,074 KiB
and batch p95 from 59.863 to 32.295 ms. The balanced first-use repeat at
`3ebb2156` passed JSON and import gates. Ordinary source import p95 fell
52.94%. All 96 tasks passed on an isolated host. Retain this launcher for
Phase 4. Profile the individual Josephus slowdown (34–45% across six pairs) despite passing family
medians. See [paired evidence](LANGUAGE_INDEX_PHASE_3.md#phase-3-qualification).

## 4. VM execution and allocation

The [register VM](LANGUAGE_INDEX_PHASE_4.md) runs inside the Phase 3
launcher. Local debug verification
passed 207 integration tests, all 96 first batches and 3,220 source-free
held-out inputs. Timing and allocation gates use independent Linux builds.

- [x] Rank families by lost index points and sampled CPU. Start with
  combinatorics, dynamic programming and ordering, then re-profile. Measure
  instructions, call dispatch, allocations, copies and output operations per
  verified answer in diagnostic builds.
- [x] Inspect src/vm.rs, src/compiler.rs and native collection helpers.
  Prioritize checked integer loops, local loads, byte indexing, length,
  function calls and scratch-array growth. Preserve aliasing, immutable
  bindings, captures, dynamic rebinding, overflow and bounds errors.
- [x] Prototype one change per paired comparison. Use guarded fast paths
  with ordinary semantics on misses. Keep output ordering and error flushing.
  Do not recognize benchmark programs, specialize answers or change algorithms.
- [x] Run VM/interpreter differential tests on valid and failing inputs,
  including empty arrays, invalid indices, nested closures and integer limits.
  Preserve documented divergences and run existing JIT parity coverage.
- [x] Apply throughput gate to 1,280-answer runs and CPU/wall gates to
  160-answer runs. Require ≥30% fewer allocated bytes per answer in the
  three highest-allocation families using a pinned allocator profiler.
  Report missing counters as unavailable. Remove unproven fast paths.

**Linux qualification passed.** Relative to Phase 3, throughput rose 2.57×,
wall fell 38.08%, CPU fell 39.73% and the top three allocation families
used 76.56–82.94% fewer bytes per answer. Josephus wall fell 82.73%
against Phase 3 and 74.86% against Phase 2. See the [paired results](LANGUAGE_INDEX_PHASE_4.md#linux-results).

## 5. Ahead-of-time native compilation

**Edition 12 performance gate passed.** The [Phase 5 report](LANGUAGE_INDEX_PHASE_5.md)
records 73.45 against 43.32 for the paired Phase 4 control. The
[follow-up](LANGUAGE_INDEX_EDIT.md) scored 73.37 against a fresh Phase 5
control of 72.77 on a different machine. The [comparison](LANGUAGE_INDEX_COMPARISON.md)
estimates fourth against the frozen field. Publication remains open.

Use the [standalone compiler checklist](NATIVE_COMPILATION_CHECKLIST.md)
as the authority for implementation and promotion. The first experiment
targets Linux x86-64 direct machine code and ELF emission. The HTTP prototype
alone establishes no index coverage. Keep normal source execution VM-first.

- [x] Complete native phases 0–2. Inventory all 96 kernels **and the shared
  driver** against supported operations. Track function-value selection,
  argv parsing, UTF-8 bytes, arrays, integer arithmetic, branches and printing.
  Reject unsupported constructs explicitly. No VM fallback in native results.
  [Batch inventory](LANGUAGE_INDEX_PHASE_5.md#coverage-and-limits) covers the
  unchanged driver and all 96 kernels. Cross-emulation matched 15,360 answers.
- [x] Validate all 96 in one ELF against the VM and the upstream oracle.
  All four coverage milestones passed. The clean host verified 3,220 inputs.
- **Open** Complete broader native phases 3–4, including independent capability
  review. The experimental batch profile rejects unsupported host effects.
- [x] Measure code, data, headers, total file size, build time and compiler
  peak separately. Target ≤1 MiB executable and ≤2 seconds compilation on
  the reference host. Inspect dynamic dependencies and run on a clean host.
  The executable measured 28,576 bytes and compiled in 18.70 ms at median.
- [x] Reproduce ≥71.57 three times with 55.68 source points. The buffered
  executable scored 73.48, 73.45 and 73.43.
- **Open** Target per-task wall and CPU ≤0.55× C and RSS ≤0.05× C. Track the
  number of tasks meeting each ratio, worst outliers and family scores.
  Use the actual upstream score as the aggregate gate. Preserve ≥55.68
  source points on the pinned suite. Wall passed 75/96, CPU 79–81/96 and
  RSS 96/96 in Phase 5. After the follow-up, wall passed 79–80/96,
  CPU 83–84/96 and RSS 96/96. Partition is now the largest time gap.
- **Open** Complete native phase 5 independent preview and clean-install checks.
  Qualify each advertised target under phases 6–7 before stable claims.
  Rebuild after compiler fixes and retain the previous known-good release.

### Edit-distance follow-up

- [x] Profile the original loop and verify checked indexing, pure conditional
  assignments and register spills against the unchanged edition 12 driver.
  The [first paired run](LANGUAGE_INDEX_EDIT.md#compiler-changes) cut
  edit wall time by more than half at the median. It remained the largest
  wall and CPU outlier against C, so the first change alone was insufficient.
- [x] Verify all 3,220 held-out answers in the optimized cross-build.
  Compare another 60 edit inputs against the VM and both native executables.
- [x] Verify the final compiler on Linux against all 96 tasks, the Phase 5
  binary and all five control languages. Check family regressions and tails.
  No family exceeded the 5% regression threshold. Batch p95 fell 33.1%.
- [x] Confirm edit distance is no longer the worst time outlier against C.
  Edit beat C in all three trials. Its median paired wall ratio against
  Phase 5 was 0.26559. [Evidence](LANGUAGE_INDEX_EDIT.md#final-linux-results).

## Promotion and submission checklist

- **Open** For each phase attach a receipt with mode, commit pair, toolchain,
  hashes, environment, raw runs, coverage, per-family deltas, cold and warm
  p50/p95, CPU, RSS, source, index, rejected pairs and rollback decision.
  Name the reviewer and link the retained evidence beside the checkbox.
- **Open** Run cargo fmt --check, cargo check --locked, cargo test --locked,
  VM and dual suites, CLI JSON, diagnostics, runtime measurements, import
  capability and parity contracts. Update contracts, tests and changelog
  together for any user-visible change. Run release gates on supported hosts.
- **Open** Recheck the latest edition, eligibility and cutoff. Repeat the full
  comparison with current controls. Local three-entry rank cannot establish
  top five. Give upstream reproducible build instructions, release hashes,
  the general-purpose port, exact launch mode and complete correctness data.
- **Open** Record the public edition URL, accepted version, mode, rank, category
  scores and omission range. If still outside fifth, prioritize measured
  point losses and open a new iteration. Keep performance claims scoped to
  the measured release, machine and workloads.
