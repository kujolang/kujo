# Phase XII qualification

The registered comparison uses 787211ca (Phase XI) and 1a454bd7 (original
control, also main at kickoff). Keep sequential and block-composed C
separate. Original workflows retain eleven independent processes per
primary case and twelve pairs per supplemental probe. Recheck disputed
throughput with at least 30 fresh pairs, Linux applications with 32
paired processes per shape and launch with 100 balanced pairs per
condition. Repeat independently. Use the entire process as the sampling
unit. Report median, MAD, p95 and exact distribution-free paired median
intervals. Never discard slow samples. Missing data and ties spanning
the threshold leave a gate open. No platform pooling.

Require original-control recovery at median ratio <=1 with upper bound
<=1.03 and p95 ratio <1.05, plus improvement versus Phase XI. Startup
requires median and paired upper bound <1.03 and p95 ratio <1.05.
Peak memory requires auto/VM <1.15 including its upper bound. Preserve
point estimates and absolute values. Full release settings apply to
rollout. Keep engineering variants out of that decision.

## Lifecycle probes

Use only the trusted no-input generated fixture with the snapshot driver.
KUJO_JIT_DIAGNOSTICS=record emits numeric phase durations to stderr.
The snapshot mode also consumes one synchronization byte per event from a
private stdin pipe. Do not set it in normal shells or timing runs. The
observer collects separate child snapshots using the Phase VII OS counters
and twelve independent instrumented launches. Intervals exclude the
preceding observation delay. Stages inside Cranelift define_function
(optimization, allocation and emission) remain a single code_ready cost.
The outer guard and return surround the audited native call. A declined
guard or a missing successful integer return fails the generated probe.
Finalization alone cannot establish execution.

Use the historical Git checkout for historical reconstruction because
the trusted verifier checks Cargo.lock against the measured source.
