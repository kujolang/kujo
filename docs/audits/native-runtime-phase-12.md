# Native runtime XII qualification ledger

**Decision: hold automatic rollout.** Keep the shipping VM default. The development trial
uses `--features native-default`. Explicit `run --vm` and
`DISABLE_JIT=1` are rollback controls. No release or merge is authorized.

[Offline interactive comparison](native-runtime-phase-12/comparison.html) · [Integration and engineering handoff](native-runtime-phase-12/next-agent.md)

## Provenance and preregistration

The starting branch was 15 commits beyond the merged control
`1a454bd7141014940467f5a80e065e2a00816fc6`. Phase XI ended at
`787211ca8ad0e79dfeb7ca82b74bb77a57538ad0`. The archived
[qualification](native-runtime-phase-8-11.md) reconstructed without
a difference using the historical checkout and a separate explicit VM
driver. Rebuild historical reports from that checkout because the lockfile
changed during XII. See the [sampling rules and commands](../../benchmarks/cross-language/native-runtime/phase12/README.md).

The [fresh controls](https://github.com/kujolang/kujo/actions/runs/50654848759)
and [application baseline](https://github.com/kujolang/kujo/actions/runs/50654852831)
precede runtime changes. Run links identify campaigns and do not certify
their outcomes. The [early parity run](https://github.com/kujolang/kujo/actions/runs/50655385586)
passed on five hosts at `bc68c621`. It predates the Windows and return-path changes.

## Generated path baseline

Reconstruction from XI process samples with `phase12/peaks.kujo`.
The last column is the smallest whole-byte reduction for the strict point
gate with unchanged VM median. Page granularity and the paired upper
bound can require more. All 50 historical primary cases clear both tests
without activating the optimizing compiler.

| Host | VM bytes | Automatic bytes | Excess | Paired upper excess | Minimum saving |
|---|---:|---:|---:|---:|---:|
| Linux x64 | 14,608,384 | 17,367,040 | 18.88% | 32.49% | 567,399 |
| Linux ARM64 | 12,111,872 | 14,471,168 | 19.48% | 19.56% | 542,516 |
| Intel Mac | 4,222,976 | 5,177,344 | 22.60% | 22.60% | 320,922 |
| Apple Silicon | 6,504,448 | 7,979,008 | 22.67% | 22.67% | 498,893 |
| Windows x64 | 9,226,240 | 10,141,696 | 9.92% | 10.00% | 0 |

## Candidate changes under evaluation

| Revision | Change | Required evidence |
|---|---|---|
| 7a0bc080 | Bounded expansion of the final five levels of balanced accumulator recursion | Preserve depth, signed updates and order. Compare Windows tree and other recurrences. |
| a54c35ba | Reuse a bounded frequency table for a stable, weakly owned index view | Verify mutation invalidation and ordered fallback. Recheck Intel scatter. |
| bc68c621 | Checked three-operand text folds | Preserve intermediate overflow, compare all three log shapes and explicit VM. |
| e223543b, 8efc22e0 | Windows mapping test and local Cranelift JIT patch | Check live execution and revocation with final private owner retirement. |
| 59f471e8, 7befd836 | Lifecycle probes, direct integer result publication and earlier scratch disposal | Verify success flag, declines, repeated entry, peak and throughput. |

The Windows allocation comes from VirtualAlloc. The vendor patch passes
its original reservation base, zero length and MEM_RELEASE to VirtualFree.
Ownership stays with the backend. Published allocations intentionally
forgotten by the public module stay alive. Private explicit teardown may
reclaim pages only after every callable retires. Never call a stale pointer
to test revocation. Compare [control](https://github.com/kujolang/kujo/actions/runs/50655774320)
and [patched](https://github.com/kujolang/kujo/actions/runs/50655826586).

## Engineering observations

The [Intel debug snapshot](native-runtime-phase-12/engineering/intel-debug-stages.json)
shows resident process bytes rising by 3,371,008 between backend entry
and generated return. Main executable text grew by 3,117,056 bytes,
live heap by 7,536 and physical footprint by 253,952. These overlapping
measures cannot be added. The largest text interval was IR ready to
code ready, 1,662,976 bytes. The pinned backend combines optimization,
register allocation and emission inside define_function. Releasing
scratch before finalization did not unmap the compiler text. A stripped
production comparison is required before attributing a rollout cost.

The [independent chain](native-runtime-phase-12/engineering/intel-debug-chain.json)
recorded two generated bodies, 20 successful returns and ten affine
entries per input. The [one-second check](native-runtime-phase-12/engineering/intel-debug-smoke.json)
exercises the sampling protocol only. Neither debug timings nor the
short check count for rollout. Measurements were taken with other
builds running. No dedicated-host startup conclusion follows.

Local trial executable SHA-256 was `4b1b132e09cc8fa7118e2e26694f401beb2489bde9728ee41c6b4e89c5735f5f` at runtime source 7befd836, built with native-default, dev debug information disabled and incremental compilation off.

## First production comparison

The [Phase XI rebuild](https://github.com/kujolang/kujo/actions/runs/50654848759)
and [first changes](https://github.com/kujolang/kujo/actions/runs/50655374922)
each ran against a freshly built original control on all five hosts. We
verified archive SHA-256 values and reconstructed results and qualification
summaries for all ten host runs. Do not divide medians across different
host runs. The table gives main → bc68c621 warm medians in nanoseconds.
Each cell uses eleven processes, omitting the first invocation within
each process. See [raw samples](native-runtime-phase-12/engineering/50655374922-early.json)
and [Phase XI repeat](native-runtime-phase-12/engineering/50654848759-early.json).

| Platform | Accumulator tree | Scatter |
|---|---:|---:|
| Linux x64 | 15,333 → 5,278 | 15,503 → 3,375 |
| Linux ARM64 | 17,783 → 6,648 | 14,152 → 4,600 |
| Intel Mac | 20,882 → 10,061 | 18,750 → 9,533 |
| Apple Silicon | 13,333 → 4,792 | 9,917 → 3,250 |
| Windows x64 | 20,600 → 8,200 | 15,200 → 6,400 |

On a fresh Windows runner Phase XI tree took 18,100 versus 19,900 ns
for main. This did not reproduce the two historical slowdowns. The Intel
scatter slowdown repeated at 21,217 versus 18,585 ns. Neither observation
replaces the registered three-way checks. The initial generated memory
gate still missed on all four Unix targets.

[Baseline](https://github.com/kujolang/kujo/actions/runs/50654852831)
and [first log trial](https://github.com/kujolang/kujo/actions/runs/50655380631)
used 32 balanced rounds per shape. Ratios below divide candidate time by
the matched main time. The three-operand dispatch experiment was rejected.
It increased the relative cost on every shape, including explicit VM.
A separate Intel integer scan experiment also rejected a word-at-a-time
split prefix because its median exceeded the scalar candidate in all four
input distributions. Isolated Rust timings ran with competing builds and
are unsuitable for release estimates.

| Dynamic logs | Phase XI | First trial | First trial paired upper |
|---|---:|---:|---:|
| Compact | 1.044 | 1.077 | 1.130 |
| Wide | 1.049 | 1.099 | 1.112 |
| Sparse | 1.054 | 1.097 | 1.103 |

## Correctness investigations

The unpatched Windows control failed the post-drop mapping assertion.
The patched run passed three library and 60 integration checks. The
observer queried protection without executing the retired address.
The control artifact digest was
`f80f36e77b2a210c54ddb021dee4bd03cddb573a992854f18d9e0c549829e848`
and the patched artifact digest was
`8b07dd7b00fef57c439169fec163149f9d568eee9ea92bb8e6e4fb358f2f8c2f`.
The source inventory omitted the additional test-only VirtualQuery site
from its expected count. [Platform contracts](https://github.com/kujolang/kujo/actions/runs/50658991556)
caught the mismatch. Revision 284184ff requires the reviewed query and
preserves the 318 other executable sites. All three local inventory
tests passed. The vendor patch is outside that inventory.

Five concurrent PDF suite runs and the isolated four-render test passed
on the Intel debug control. Inspection found that the worker could publish
a completed result before dropping its slot. Revision b9718bab releases
that slot before notification while retaining the permit throughout
rendering even after a client timeout. All 19 PDF tests passed locally.
Causation of the earlier intermittent failure remains unconfirmed. The
unchanged closed-pipe assertion passed 20 sequential and 20 concurrent
Intel debug trials, with four concurrent harnesses per batch.

## First compiler activation

[Matched run 50656294629](https://github.com/kujolang/kujo/actions/runs/50656294629)
at 59f471e8 preceded the direct scalar return change. All five archive
digests and reconstructed summaries matched. The generated control
returned 42 with one activation, emission, finalization and return.
Each peak column is the median of twelve fresh processes. The last two
columns are a **separate diagnostic launch**, from backend start through
module destruction. Those deltas include the observer and are not
additive components of the ordinary peak.

| Host | VM bytes | Auto bytes | Excess | Upper excess | RSS delta | Resident executable delta |
|---|---:|---:|---:|---:|---:|---:|
| Linux x64 | 14678016 | 17557504 | 19.62% | 21.57% | 3645440 | 3014656 |
| Linux ARM64 | 11849728 | 14602240 | 23.23% | 23.23% | 3129344 | 3014656 |
| Intel Mac | 4214784 | 5181440 | 22.93% | 22.93% | 1474560 | 1241088 |
| Apple Silicon | 6537216 | 8077312 | 23.56% | 23.56% | 2260992 | 1916928 |
| Windows | 9203712 | 10096640 | 9.70% | 9.80% | 1429504 | unavailable |

Linux counts other executable mappings, macOS counts main text. Neither
counter isolates a single crate. Windows private commit rose 126976 bytes.
Executable residency persisted past module teardown even though generated
mappings were released in the Windows ownership test. Shrinking the live
heap alone cannot account for the observed Unix cost. See the
[per-stage snapshots and process pairs](native-runtime-phase-12/engineering/50656294629-compiler.jsonl)
and [artifact identities](native-runtime-phase-12/engineering/50656294629-archives.json).

## Paired controls and startup

[Three-way run 50657446986](https://github.com/kujolang/kujo/actions/runs/50657446986)
at 7befd836, before the column cache, passed all five host reconstructions
of the original summaries. Each row uses 36 processes per build and
the median of the last 15 in-process calls per process. The upper
bounds are for paired candidate/control ratios, in table order.

| Probe | Main µs | XI µs | Candidate µs | Upper vs main | Upper vs XI |
|---|---:|---:|---:|---:|---:|
| [Windows tree](native-runtime-phase-12/engineering/windows-tree.json) | 19.900 | 18.000 | 7.800 | 0.392 | 0.436 |
| [Intel scatter](native-runtime-phase-12/engineering/intel-scatter.json) | 18.773 | 21.327 | 9.617 | 0.515 | 0.454 |

For the same run, hosted Intel main and candidate startup medians were
11.294 and 11.351 ms. The paired interval was 0.994–1.007 and the
p95 ratio was 1.010. This is an early hosted comparison.

Local Intel i7-9750H, Darwin 25.6.0, native x86_64, unsigned matched
release trial builds of 787211ca and a7d2dcaa. Both were mode 755 with
no quarantine attribute reported. The historical wrapper clock and
the direct child clock differ. Do not combine them. The two direct
comparisons used 100 pairs per primary condition and identical copies.
[Forward](native-runtime-phase-12/engineering/intel-forward.json) XI
20.539 ms versus candidate 21.623 ms, paired interval 0.961–1.044.
[Reverse](native-runtime-phase-12/engineering/intel-reverse.json)
candidate 20.772 ms versus XI 20.712 ms, interval 0.962–1.045.
The forward identical XI controls differed by 4.45% at the median.
The system reported CPU speed limits of 51% then 48%. These are
shared-machine observations. Dedicated Intel acceptance remains blocked.

## Dynamic log recovery and its cost

[Linux application run 50661087309](https://github.com/kujolang/kujo/actions/runs/50661087309)
compared main 1a454bd7 and a7d2dcaa with matched release trial flags.
Verified archive SHA-256
`6ace59047520092f1bd8223ed58bd418f82b916df15e4551922f0ecd62a6bbc7`.
The [32-round series](native-runtime-phase-12/production/applications/applications.json)
rotates four modes, verifies output and uses the median of calls 2–12 per
process. Times below are µs. Repeat speedup uses main divided by candidate.

| Shape | Main | Candidate | Speedup | Candidate/main interval | Explicit VM speedup |
|---|---:|---:|---:|---:|---:|
| Compact | 39.13 | 12.66 | 3.09× | 0.315–0.345 | 3.02× |
| Wide | 330.57 | 72.49 | 4.56× | 0.211–0.220 | 4.63× |
| Sparse | 168.67 | 40.18 | 4.20× | 0.234–0.240 | 4.17× |

**The first two calls regressed.** The first encounter records a weak
identity. The second packs signed input fields. Subsequent calls still
execute the checked arithmetic. The independent [two-call probe](native-runtime-phase-12/production/applications/held-out.json)
therefore measures a different cost. Its second calls were 2.21×, 1.58×
and 1.40× sequential C respectively, with just one process per shape and
mode. Those comparisons cannot establish sustained C performance.

| Shape | First main → trial | Second main → trial | Third main → trial |
|---|---:|---:|---:|
| Compact | 48.24 → 58.59 | 43.99 → 55.35 | 42.72 → 12.91 |
| Wide | 332.96 → 359.22 | 331.68 → 410.80 | 334.29 → 72.71 |
| Sparse | 174.21 → 188.95 | 170.59 → 197.84 | 169.58 → 40.01 |

An isolated Intel Rust experiment fused packing with checked reduction.
Across five alternating trials of 110 measured builds per variant, results
included a wide slowdown from 839 to 889 µs and a sparse slowdown from
458 to 474 µs. Fusion also conflates a transient arithmetic error with
invalid input. Rejected. The first-call loss remains unresolved.

The [Intel trial](native-runtime-phase-12/engineering/intel-apps.json)
compared XI to a7d2dcaa and yielded 3.83×, 8.97× and 6.96× repeat speedups
respectively. Compact automatic peak was 7327744 bytes versus 6010880
in explicit VM, above budget. This was shared hardware.

## Compiler build experiments

The [size experiment](https://github.com/kujolang/kujo/actions/runs/50657732106)
changed the Rust compilation of cranelift-codegen and regalloc2. Cranelift
still optimized generated code for speed. Neither setting cleared 15%.
The table uses the trial columns of the reverse (s) and forward (z)
series, with twelve pairs each.

| Platform | s excess | z excess |
|---|---:|---:|
| Linux x64 | 16.58% | 17.74% |
| Linux ARM64 | 18.40% | 18.20% |
| Intel Mac | 22.10% | 19.67% |
| Apple Silicon | 22.92% | 18.25% |

[Profile-guided build](https://github.com/kujolang/kujo/actions/runs/50662559244)
at b8113eb9 on Linux x64 used rustc 1.100.1 and LLVM 23.1.5. Training
exercised separate checked loops, CLI startup, VM execution and record
handling. No validation fixture was used for training. Both binaries
used the portable target, release settings and native-default trial.
The forward and reverse observers each verified a generated return.
Run the trusted VM on `phase12/layout.kujo` with a directory containing
forward.json and reverse.json. Input [observations](native-runtime-phase-12/engineering/engineering-profile/)
and [digests](native-runtime-phase-12/engineering/50662559244-archives.json)
are retained.

| Metric | Plain | Profile-guided |
|---|---:|---:|
| VM peak, bytes | 14489600 | 10168320 |
| Automatic peak, bytes | 17039360 | 10924032 |
| Overhead, median ratio | 17.60% | 7.43% |
| Overhead, upper bound | 18.34% | 9.85% |
| Instrumented compiler, µs | 309.72 | 211.40 |
| Instrumented native call, µs | 22.45 | 21.89 |
| Other executable RSS change, bytes | 2752512 | 1048576 |

These are engineering observations. The separate matched production
campaigns used stock release settings. The profile reduced absolute VM
and automatic peak, with a larger reduction in automatic execution.
No release workflow consumes this profile.

The hash-checked V/VI engineering executables gave
[direct launch](native-runtime-phase-12/engineering/intel-old-direct.json)
medians of 32.157 and 32.576 ms. Paired interval 0.974–1.056, p95
ratio 1.002. The [40-round wrapper](native-runtime-phase-12/engineering/intel-old-wrapper.json)
gave 43.943 and 45.476 ms. Using the same wrapper on
[release XI and XII](native-runtime-phase-12/engineering/intel-trial-wrapper.json)
gave 32.377 and 31.847 ms, with check at 32.248 and 31.670 ms. The
profiles differ between these two pairs. Neither the engineering pair
nor a favorable wrapper result supersedes the original production hold.

## Final engineering decision

**Hold automatic execution as an opt-in.** [Readiness](native-runtime-phase-12/readiness.md)
has 171 passing cells, 11 failures, 14 partials and four exclusions.
[Verification](native-runtime-phase-12/validation.md) includes the full
Linux suites, platform jobs, ownership and sanitizer scope.
[Both production runs](native-runtime-phase-12/platforms.md) recovered
the three disputed warm paths. Against original main, repeated throughput
improved 504–506% on wide Linux logs, 475–477% on sparse logs, 314–315%
on compact logs, 96–151% on Windows tree recursion and 95–98% on Intel
scatter. Each figure uses 100 × (main median / trial median − 1) over
36 rotated blocks per run. These workloads differ from the application
measurements above. Compact first traversal took 17–18% longer. Intel
fixed8 remains a regression against main in the repeat.

The release-profile generated-code gate passed only on Windows. All 50
primary cases passed in each campaign. They include precompiled workers,
so their results cannot qualify optimizing compiler memory. The separate
[five-platform build experiment](native-runtime-phase-12/profiles.md)
reduced absolute memory and compiler time but did not close the chain
budget. Intel startup remains unresolved. Obtain dedicated controls before
reconsidering it. No standalone native AOT, general Rust safety equivalence,
universal C parity or cold Go/Rust compile-time advantage was established.

The native-costs workflow defines Sunday 05:23 UTC and manual dispatch.
Scheduled execution depends on the default branch containing the workflow.
The branch was not merged. The VM remains the ordinary runtime, with
`--auto-jit` for the candidate and `--vm` to opt out. No release or
package was published.
