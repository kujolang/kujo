# Phase VII native performance review

**Decision — keep automatic execution opt-in.** The independently
reconstructed peak result is 50/50. The broader rollout is blocked by
startup uncertainty, application regressions, incomplete teardown and
package evidence. Stable 1.10.0, shipping features and CLI defaults are
unchanged. No merge, publication or release is part of this trial.

## What changed

A bounded table can select a precompiled Rust implementation of a proven
pure recurrence, private cyclic array or additive tree. A hit avoids loading
the optimizing compiler into the working set. Every primary campaign
verified eight such paths separately from two VM reductions. Automatic
execution did not construct Cranelift on those ten probes. Other programs
can still compile, fall back or remain interpreted by the VM. The separate
IR check exercises the generating backend. Startup handles simple file
arguments directly. Checked row reductions and packed scatter avoid work
inside their inner loops.

## Results

The candidate is 6f8204e56942f81ce77ce30afdbc5af8c4975f2f on
codex/native-performance-phase-7. Both builds used native-default, the
production release profile and locked dependencies. Controls start at
819901b120ea8632543a77c300e3d8eefde251c7 unless otherwise specified.
The original VI campaign passed 26/50. This table uses newly paired
VI and VII warm medians divided by the same runner's sequential Clang
median. The speedup range divides VI by VII on each individual machine.

| Workload | VI / serial C | VII / serial C | VI / VII |
|---|---:|---:|---:|
| Arithmetic | 1.02–1.07 | 0.013–0.017 | 60.47–82.11 |
| 80,000 calls | 1.00–1.12 | 0.020–0.040 | 25.99–53.46 |
| 512 calls | 2.40–4.55 | 1.23–3.65 | 1.25–2.00 |
| Fibonacci | 0.73–1.51 | 0.60–0.97 | 1.05–2.08 |
| Lucas | 0.81–1.54 | 0.61–1.12 | 0.90–2.04 |
| Recursive tree | 0.77–1.27 | 0.18–0.33 | 2.82–4.48 |
| Fixed array | 0.90–1.69 | 0.77–1.53 | 0.90–1.54 |
| Strided array | 1.29–1.53 | 0.74–1.02 | 1.34–2.08 |
| Dynamic scatter | 1.23–1.48 | 1.08–1.28 | 1.12–1.32 |
| Invoice | 0.99–1.59 | 0.66–1.52 | 1.04–1.75 |

The first three can compose 64 guest steps per block. Against a second
Clang implementation using the same transformation, arithmetic takes
0.99–1.28×, long calls 1.14–3.08× and short calls about 300–663× as
long. That last comparison uses a batched C kernel and includes Kujo
guest dispatch. It illustrates the fixed overhead at this scale.
Do not infer universal C parity, arbitrary call speed or JIT code quality
from these three rows.

The worst automatic peak excess was 1.133% on Windows. Intel Mac startup
improved in both direct paired comparisons. Other launch methods disagree.
The first action before promotion is to reproduce those launch conditions
on isolated hardware, then separate guest entry, guard and timing costs
at small call sizes. Retest the two warm regressions, the Linux UTF-8
scan and the application workloads on independent hosts.

## Evidence

- [Technical analysis and remaining gaps](native-runtime-phase-7/analysis.md)
- [Optimization ledger and safety invariants](native-runtime-phase-7/findings.md)
- [Per-platform timing, peak, C and crossover tables](native-runtime-phase-7/platforms.md)
- [Direct launch, absolute peaks and residency](native-runtime-phase-7/details.md)
- [Application samples, call sweeps and frontend controls](native-runtime-phase-7/applications.md)
- [Validation and CI](native-runtime-phase-7/validation.md)
- [40-gate decision](native-runtime-phase-7/rollout.md) and [machine-readable evidence](native-runtime-phase-7/rollout.json)
- [Primary data](native-runtime-phase-7/production/), [peak summary](native-runtime-phase-7/readiness.json) and [reproduction](../../benchmarks/cross-language/native-runtime/phase7/README.md)

## Trial and rollback

Build with `cargo build --locked --release --features native-default --bin kujo`
to test ordinary trusted invocations. In a JIT-enabled standard build use
`run --auto-jit`. Explicit `--jit` remains the eager route. To roll back,
use `run --vm`, set `DISABLE_JIT=1` or rebuild without the trial feature.
Use `--interpreter` for explicit interpreter selection. A VM reduction can
still run in VM mode. Capability restrictions and task cancellation take
priority over an optimization opportunity.
