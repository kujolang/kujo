# Engineering ledger

The starting tree is 819901b120ea8632543a77c300e3d8eefde251c7.
The prior published production runtime at 304b8c91 differed under src
only in the VM constructor test injection. Harness changes include memory
and growth sampling. Running the Phase VI verifier on a fresh copy of all
five historical raw directories reproduced readiness.json byte for byte.
[Rebuilt Linux control](https://github.com/kujolang/kujo/actions/runs/50556716886)
checks VM, automatic and eager results before the paired production run.
The stable package was not used as a performance control.

## Findings and interventions

| Priority and area | Evidence and confidence | Intervention and implementation | Risk and validation |
|---|---|---|---|
| 1. First compilation | High for Intel engineering builds. The [same-binary control](engineering/) separates first touch from retention. Phase VI had 24 peak failures. | 8090781c adds a per-VM automatic plan table in jit/precompiled.rs and uses the original argument window in vm.rs. It caches at most 64 bytecode identities including misses. Unsupported outer loops with calls can be rejected before backend construction. | Stale identity, type and depth guards. Exercise callable replacement, task policy, explicit JIT, failure injection and actual automatic paths separately. |
| 2. Scalar loops | High for pure modular updates. A 512-step call took 6–37 invocations to recover first use in Phase VI. | 1621a879 recognizes closed affine updates and a guarded helper call. Compose constant blocks of 64 only with bounds for both the original and transformed arithmetic. [Proof and ablations](../../../benchmarks/cross-language/native-runtime/phase7/affine.md). | Signed cases and overflow use checked steps or decline. Validate 64-step boundaries, random full-width seeds and independent C controls. |
| 3. Recursive frames | Medium. Intel isolated direct → four-level expansion in µs was 914 → 499, 736 → 461 and 249 → 44 for the three tree shapes. | 9f303818 uses bounded expansion after proving both maximum logical depth and a bound on every partial sum. Every child still contributes and no memo table is allocated. | Adjacent terminal pairs require decrements of at most two. General decrements must be positive. Test depth failure, underflow, changed bindings and noninteger arguments. |
| 4. Private arrays | Medium. Isolated Intel high-product reduction gave 350 → 300 and 772 → 580 µs. A precomputed residue cycle gave 533 → 460 µs on the strided path. | cd75e40e proves a private array, direct induction and no escapes. Use at most 128 integer slots and one 128-byte index cycle. Power-of-two unit stride uses a mask. | Aliases, negative seeds, non-coprime strides, invalid bounds or unproved accumulation. Keep ordinary lowering on rejection. Test nontrivial starts, widths, mirror reads and fallback. |
| 5. Dynamic scatter | Medium for isolated arithmetic. 21 rotating batches of 500 runs with 16,384 u16 keys and width 127 gave 49.6 → 42.3 → 35.5 µs for indirect, specialized and paired loops. | 624420ff splits only the proven sum into two partial sums. The existing absolute bound covers every subset. All cell updates stay ordered, including adjacent duplicates. | Bounds still apply on each access. Recheck odd tails, repeated keys, checked fallback and weak view invalidation. |
| 6. Invoices | Low confidence in a historical Linux regression given the broad interval. | dda2b20a bypasses a per-row operand stack for checked integer pairs in vm/borrowed_fold/text.rs. Fields project in source order and the original combine operation is checked. | Verify invalid fields, duplicate projections, overflow, signed remainder, held-out logs and a separate 42-pair Linux VM recheck. |
| 7. Startup | Attribution requires same-host controls. Minimal programs do not need code generation. | 525d6b0f handles exact file-only run and check forms, including quiet check, without building the Clap tree. All ambiguous commands retain normal parsing. | Compare parsed defaults and exit codes, validate output and measure swapped paths, identical copies and Phase V separately. |

Isolated timings use optimized Rust helpers and omit VM setup, parsing,
tier selection and process launch. They guided experiments, never rollout.
Per-platform absolute timings, crossover and peak bytes belong to the
[matched report](platforms.md) and [raw campaign](production/).

## Lifetime, fallback and rejected alternatives

The table belongs to automatic warmup state. Plans retain integer data,
bytecode identifiers and guarded dependency descriptors. They never own
guest values or executable pointers. Lookups recheck runtime argument
types and remaining depth. No live stack address is retained. On failure
ordinary dispatch still owns the original arguments. No visible write,
host effect, caught error or callback can have occurred inside a declined
plan. Captures, methods, handlers, tasks with cancellation and measurements
retain existing execution. Diagnostic IR or assembly requests still select
Cranelift. DEBUG_JIT alone records *completed* worker calls.

No Cranelift context, relocation, writable buffer, module or executable
allocation is needed for a precompiled hit. The optimizing backend still
owns compiled functions and their dependencies for ordinary generated
code. Releasing its mappings while VM callables can reach them would
require a separate lifetime proof. This change neither unloads modules
early nor moves executable memory into another process. There is no new
runtime unsafe block. The Windows observation helper owns a live child
and a synchronous, ABI-sized private output buffer.

The earlier backend-wide speed reduction traded throughput for modest
savings. It was not adopted. Avoiding first touch for proven shapes
also avoids allocator churn and page faults which shrinking scratch
after compilation cannot undo. Neither an alternative allocator nor a
second machine-code backend follows from the measured heap delta.
The existing checked general compiler remains the fallback. The
independent build control tests no LTO with 16 codegen units. No PGO
training corpus or machine-specific ISA setting enters distribution.

The first Linux integration run caught a wrong new oracle for 11 minus
the remainder of 5 by -2 and a filter that intercepted the standalone
failure-injection loop. f864d4c5 corrected the expected result to 10 and
limited eager backedge screening to loops containing calls. The existing
compiler failure assertions remain intact.
