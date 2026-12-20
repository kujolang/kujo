# Native runtime performance, phases VIII–XI

**Hold the default.** The VM remains the ordinary runtime. Use `kujo run --auto-jit program.kujo` for opt-in tiering. The unpublished `native-default` feature exercises automatic selection. Use `--vm` or `DISABLE_JIT=1` for rollback and keep `--interpreter` for explicit interpreter runs. No release, registry or branch-default change follows from these measurements.

## Decision record

- [Forty checks per host](native-runtime-phase-8-11/rollout.md) and [machine-readable evidence](native-runtime-phase-8-11/rollout.json)
- [Primary measurements, startup, warmup and C controls](native-runtime-phase-8-11/platforms.md)
- [First output, frontend, actual compiler activation and call sweep](native-runtime-phase-8-11/controls.md)
- [Independent application checks](native-runtime-phase-8-11/applications.md)
- [Raw observations](native-runtime-phase-8-11/production/), [archive digests](native-runtime-phase-8-11/archives.json), [job receipts](native-runtime-phase-8-11/validation.json) and [offline reconstruction](../../benchmarks/cross-language/native-runtime/qualification/README.md)

The baseline is merged main 1a454bd7141014940467f5a80e065e2a00816fc6. The measured trial is aae05ebcf6b124f0f787f4b666f18efde1caf300. Both use the locked native-default production profile, fat LTO, one codegen unit and symbol stripping. Every gain below compares matched builds within one hosted campaign. Historical 1.10.0, Phase VI and VII times came from different builds or machines. Chaining those gains would give an invalid cumulative speedup.

## VIII — Convergence

[Linux pilot](native-runtime-phase-8-11/engineering/phase8-linux.json) at 35a6bafa, [job](https://github.com/kujolang/kujo/actions/runs/50640424178). The initial arithmetic, long-call and invoice gains were 3.11×, 1.61× and 1.07×. Short calls were mixed.

- d6e02bde aligns affine composition to the existing 256-step cancellation interval. Only proven modular updates can combine. The serial remainder and original polling boundary remain. A separate contiguous traversal applies to wide aligned power-of-two rings from width 32. Four alternating extracted-worker trials on Intel Mac favored keeping the masked path at widths 8 and 16. A four-index temporary group gave mixed results and was dropped. The fixed-eight benchmark cannot substantiate a wide-ring speedup.
- e75813b1 restores a terminal JSON projection that borrowed dispatch could preempt. Only disposable top-level VM calls with the candidate store suffix defer to the owning bridge. The existing complete suffix proof still decides. The regression test checks stack preservation. The held-out function-body decoder does not exercise this terminal case.

## IX — Generalization

dfd77038 admits weighted indices and constant additions to the same checked affine plan. Guards prove nonnegative operands and safe intermediate products and sums. Rejected input follows the existing generic path. Seeded differential checks cover changed constants and negative cases. This is a precompiled Rust worker. The independent generator probe separately verifies one backend activation and one emitted body.

[Earlier five-host results](native-runtime-phase-8-11/engineering/pre-terminal.json), [controls](native-runtime-phase-8-11/engineering/pre-terminal-controls.md) and [digests](native-runtime-phase-8-11/engineering/archives.json) document 6927d82c plus the runtime-equivalent application run e71d8fc7. Windows Lucas increased from 150.6 to 161.7 µs. In isolated alternating Intel Mac trials, folding one proven terminal level cut two unit-edge cases from 458,468 to 274,004 ns and 343,552 to 207,463 ns. Equal steps of two gave mixed results. aae05ebc restricts folding to an adjacent terminal pair with a unit edge, after checking the full original depth and sum bound. It preserves the order of both children. No memoization, new unsafe code or executable cache was added.

Standalone AOT remains open. The JIT module owns live function addresses and resolves helpers in this process. An object emitter, stable helper ABI, relocation and linker integration, runtime binding checks, module packaging and verified mixed VM fallback would be needed before those plans could become portable executables. The offline npm trial installs the Kujo runtime.

## X — Qualification

All 50 original process peaks passed the strict 15% limit. The worst was 2.23%. Eight paths used precompiled workers and two used VM reductions. None activated Cranelift. With verified code generation the excess was 18.88% on Linux x64, 19.48% on Linux ARM64, 22.60% on Intel Mac, 22.67% on Apple Silicon and 9.92% on Windows. On Apple Silicon the medians were 6,504,448 VM and 7,979,008 automatic bytes. Whole-process peaks cannot isolate compiler text from scratch storage. Attribute that difference with synchronized backend checkpoints before changing allocator policy.

The weighted worker reduced whole-process time by 1.33–1.92× and used less peak memory than explicit VM on all targets. In contrast, compact and sparse Linux application overhead reached 16.56% and 15.28%. Wide input was 13.03%. Dynamic log processing took 4.9–6.8% longer across shapes, including a slowdown under explicit VM. Inspect split, indexed conversions and dispatch using matched builds. This path does not run the terminal JSON projection. The 10,000-file pipeline was effectively flat and strict replay medians changed from 20.507 to 20.729 ms.

Arithmetic improved 1.91–3.24×, long calls 1.22–1.65× and Lucas 1.36–1.67× over main. The sequential C loop performs each update. Against C with the same block transformation, arithmetic still cost 1.29–2.78× and long calls 2.78–8.80×. The composed short control takes only a few ns in a batch. Guest dispatch and clock overhead dominate the Kujo measurement, so this ratio cannot isolate call cost. Short calls against sequential C ranged from 0.97 to 4.30×. No claim about compiling faster than Go or Rust, Rust-equivalent memory safety or universal C parity follows from these tests.

Intel Mac paired startup medians were 10.421 → 10.287 ms. The shared runner cannot settle the historical regression. Require dedicated mirrored launches against the older controls. Windows tree elapsed time increased 34% and Intel Mac scatter 14% in this campaign. The accumulator tree follows a different worker from the adjacent-terminal improvement. Confirm code layout and instruction costs before attributing either regression.

## XI — Continuing checks

The [parity suite](https://github.com/kujolang/kujo/actions/runs/50645296356), [platform contracts](https://github.com/kujolang/kujo/actions/runs/50645306937), [lifetime tests](https://github.com/kujolang/kujo/actions/runs/50645310145), [feature suites](https://github.com/kujolang/kujo/actions/runs/50645303358), [matched campaign](https://github.com/kujolang/kujo/actions/runs/50645299919) and [application checks](https://github.com/kujolang/kujo/actions/runs/50645314262) cover different risks. Earlier standard release hit a closed-pipe search test. The [independent release retry](https://github.com/kujolang/kujo/actions/runs/50643198727) passed with 20 additional repetitions. The Intel parity job initially hit the PDF renderer concurrency limit and passed unchanged on retry. Neither result establishes that the intermittent failures are gone.

Counts in validation.json sum test summaries, including nested invocations. Phase VI's CLI compiled internal modules a second time. Current src/main.rs delegates to the library and its binary suite runs zero unit tests. No existing tests were removed in this branch. Windows lacks the post-destruction mapping check. The Linux mixed soak cannot establish indefinite leak freedom or stability on other platforms. No new sanitizer or Miri results are claimed.

Schedules take effect on the default branch only. Keep the pinned baseline until reviewed. Require separate evidence for cold build latency, first compiler activation, retained memory and production startup. A passing measurement job means valid observations, including failures. The rollout matrix stays closed on incomplete or failed gates.

### Independent repeat

[Run 50648357546](https://github.com/kujolang/kujo/actions/runs/50648357546) rebuilt 28ba4249 with identical runtime and build sources. The [reconstructed results](native-runtime-phase-8-11/engineering/repeat.json) and [archive digests](native-runtime-phase-8-11/engineering/repeat-archives.json) preserve a separate comparison. All original memory cases passed again. Only Windows passed the generated-code peak check. Windows tree took 31% longer and Intel Mac scatter took 14% longer. Arithmetic and Lucas improved on every host. The Linux x64 long-call median improved but the repeat interval was mixed. Short calls remained mixed everywhere. Do not pool the campaigns or substitute a favorable repeat for a failed gate.

The primary matrix contains 166 passes, 8 failures, 22 partial results and 4 inapplicable checks. Apple Silicon startup p95 rose 8.86% despite a slightly lower median. The mixed Linux soak completed 171,709,117 iterations in 1,800 seconds with 21,132 KiB sampled RSS after the initial observation. Neither the setup nor the sample rate rules out transient peaks.

The next admission decision needs a matched retest of all three repeated slowdowns, compiler peak relief on both Linux and Mac architectures, application peaks, Windows teardown verification and dedicated startup controls. Preserve both explicit rollback and the independent generated-code gate.
