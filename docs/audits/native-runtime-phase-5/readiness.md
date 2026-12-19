# Phase VI decision record

**Proceed with expanded opt-in engineering trials. Keep default-enabled builds
limited to the existing explicit trial.** No release candidate, new stable
default, merge or publication is approved by these results. The automatic
tier still runs through VM dispatch and falls back to the VM. It cannot
produce a standalone native executable.

The [five-target parity run](https://github.com/kujolang/kujo/actions/runs/50507527180)
used 3b175401. Its jobs covered Linux [x64](https://github.com/kujolang/kujo/actions/runs/50507527180/job/155844296226)
and [ARM64](https://github.com/kujolang/kujo/actions/runs/50507527180/job/155844296153),
macOS [x64](https://github.com/kujolang/kujo/actions/runs/50507527180/job/155844295939)
and [ARM64](https://github.com/kujolang/kujo/actions/runs/50507527180/job/155844296195),
and [Windows x64](https://github.com/kujolang/kujo/actions/runs/50507527180/job/155844296182).
See the [measurement evidence](platforms.md) for a3034318. The runtime
sources and manifests match. VM and interpreter claims cover the named
programs and the existing parity contract, not all possible programs.

## Matrix

The evidence column applies to all marked platforms unless qualified.
PASS denotes positive verification of the named gate. PARTIAL denotes
bounded probes or remaining uncertainty. FAIL denotes a missed objective.
The peak target uses at most 15% automatic uplift over explicit VM for
every case in the production set. It is a trial decision aid, never a
shared-runner CI assertion.

| Gate | Linux x64 | Linux ARM64 | macOS x64 | macOS ARM64 | Windows x64 | Evidence |
|---|---|---|---|---|---|---|
| 1 Standard VM | PASS | PASS | PASS | PASS | PASS | Ordinary feature library suite and explicit VM controls |
| 2 Interpreter compatibility | PASS | PASS | PASS | PASS | PASS | Phase V arrays compare with interpreter, generated six-mode cases |
| 3 Automatic JIT | PASS | PASS | PASS | PASS | PASS | automatic_tiering and closed worker traces |
| 4 Explicit JIT | PASS | PASS | PASS | PASS | PASS | jit_scalar_recursion, native_collections, phase5_arrays |
| 5 Native-default trial | PASS | PASS | PASS | PASS | PASS | Second parity step and measured binary mode assertions |
| 6 Explicit VM rollback | PASS | PASS | PASS | PASS | PASS | native_rollout_and_vm_override_have_distinct_entry_policies |
| 7 DISABLE_JIT rollback | PASS | PASS | PASS | PASS | PASS | Same test with environment override |
| 8 Unsupported native environment | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL | Guard misses tested, no forced executable-page denial on each OS. Separate Linux no-JIT gate |
| 9 Restricted execution | PASS | PASS | PASS | PASS | PASS | automatic_tiering denial and restricted differential mode |
| 10 Capability equivalence | PASS | PASS | PASS | PASS | PASS | task_jit_policy and restricted disallowed-effect cases |
| 11 Recursion limit | PASS | PASS | PASS | PASS | PASS | jit_callback_depth, phase5_recursion and recursive error recovery |
| 12 Cancellation | PASS | PASS | PASS | PASS | PASS | Native backedge cancellation and task callback recovery |
| 13 Exception propagation | PASS | PASS | PASS | PASS | PASS | jit_error_propagation, caught overflow and depth exceptions |
| 14 Memory ownership | PASS | PASS | PASS | PASS | PASS | native_owned cleanup, alias invalidation and checked view tests |
| 15 Native teardown | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL | Repeated exits and cleanup tests. No OS-level executable page accounting after module destruction |
| 16 Startup | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL | Per-host process trials. Mac x64 follow-ups changed with executable copies |
| 17 First use | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL | Cold samples and crossover vary by program, especially short calls |
| 18 Warmed performance | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL | See each C ratio. Strided or short work retains a material gap |
| 19 Peak memory | PASS | PASS | FAIL | FAIL | FAIL | Production peaks and separate Intel engineering measurements |
| 20 Retained memory | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL | Live checkpoints through 160 sites and another 1,000 calls, no long-duration heap attribution |
| 21 Long-running stability | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL | Bounded stress and admission checks, no multi-day soak |
| 22 Cross-platform CI | PASS | PASS | PASS | PASS | PASS | Linked parity jobs |
| 23 Windows compatibility | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | NOT APPLICABLE | PASS | [Eight independent dispositions](windows.md) and repeated private snapshot test |
| 24 Benchmark reproducibility | PASS | PASS | PASS | PASS | PASS | Paired executable hashes, frozen checksums, report reconstruction and differential checks |
| 25 Public contract readiness | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL | Rollback and trial documented. Release features and artifact policy unchanged |

## Before any shipping decision

1. Profile first execution separately from dynamic loader and file identity
   costs. Run fixed-power, isolated repeats on representative short scripts.
2. Attribute retained RSS to compiler data, executable mappings and allocator
   high-water marks. Compare scratch reuse against immediate context release
   with identical admission budgets. Verify post-teardown mappings and extend
   mixed-service soak tests.
3. Investigate VM-only invoice throughput and strided arrays independently.
   Avoid routing very small work to a worker whose setup exceeds its savings.
4. Exercise forced backend initialization failure on all platforms. Keep the
   explicit VM and interpreter controls and test the packaged artifacts in
   the exact proposed feature configuration before a separate rollout vote.
