# Native runtime XII qualification ledger

**Decision pending.** Keep the shipping VM default. The development trial
uses `--features native-default`. Explicit `run --vm` and
`DISABLE_JIT=1` are rollback controls. No release or merge is authorized.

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
