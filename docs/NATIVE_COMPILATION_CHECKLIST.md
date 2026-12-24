# Standalone native compilation checklist

[Roadmap](../ROADMAP.md#standalone-native-compilation) · Development work · 2026-12-23

**First decision.** Can a developer compile a useful Kujo command-line tool
and run it on a clean Linux x86-64 machine without installing Kujo? The
first stable scope can be a documented subset. Stability means users can
rely on every advertised operation and get a clear diagnostic for the rest.

Keep `kujo run` VM-first. This effort generates an executable ahead of time
(AOT). It does not change the [JIT rollout](../ROADMAP.md#native-execution-evaluation),
the research LLVM compiler, the five targets for the Kujo CLI or the
[existing v1 scope](V1_SCOPE.md). The [experimental build](EXPERIMENTAL_AOT.md) adds a feature-gated command.

## Starting evidence

- Preserve [bench/http-pong-size](https://github.com/kujolang/kujo/tree/8d7a8604a720fa4789b4f4dbace9d483abf9c82f)
  as a reference. The [compiler and reproduction instructions](https://github.com/kujolang/kujo/tree/2c744b8b080007c05d5110090cd67505f7b97e37/benchmarks/http-pong)
  are pinned to the measured revision. Start implementation branches from
  current main. Review and port individual changes without merging the
  benchmark history, moving its ref or rewriting its measurements.
- The direct emitter produced a 783-byte Linux x86-64 ELF with 120 bytes of
  headers, 610 bytes of instructions and 53 bytes of literals. The example
  serves loopback HTTP and uses direct Linux syscalls. It has no VM capability
  enforcement. Treat it as a local experiment.
- The earlier assembly template and C backend are historical results. Keep
  them out of the new compiler. Track size, startup, throughput and build
  cost separately. File length alone demonstrates neither speed nor general
  language support.

## How to track progress

Each table row is a work item. Replace **Open** with **In progress**,
**Blocked** or **Verified** as work advances. Link the implementing commit,
test or report in the status cell. For blocked work, name the decision and
owner. Record the compiler revision, host, target, commands and observed
results with each phase decision. A deferred feature must remain rejected
and documented outside the proposed scope. Deferral cannot waive a failed
test for an advertised feature.

| Phase | Milestone | Reviewer | Depends on |
| --- | --- | --- | --- |
| 0 | Scope and baseline | Language and release maintainers | Prototype |
| 1 | Opt-in development build | CLI and compiler maintainers | 0 |
| 2 | Verified Linux emitter | Backend maintainer | 1 |
| 3 | Language parity | Language and VM maintainers | 2 |
| 4 | Effects and isolation | Runtime and security reviewers | 2, then 3 for promotion |
| 5 | Public experimental preview | Tooling and release maintainers | 3 and 4 |
| 6 | Beta for named targets | Platform maintainers and adopters | 5 |
| 7 | Stable release and support | Release owner | 6 per target |

## Phase 0 — Decide the first support boundary

| ID | Work and required evidence | Status |
| --- | --- | --- |
| 0.1 | Rebuild the pinned compiler on a clean host. Compile pong twice with an empty executable search path. Compare the full SHA-256 with the pinned README, inspect ELF headers and run both verification scripts on Linux. Record any drift before proceeding. | Verified · [baseline](https://github.com/kujolang/kujo/actions/runs/51504972448) |
| 0.2 | Audit the [prototype source](https://github.com/kujolang/kujo/tree/2c744b8b080007c05d5110090cd67505f7b97e37/src/runtime_cli/native) against the current parser, compiler, CLI and VM. Inventory supported constructs, hard limits, private operations, omitted checks and duplicated semantics. | Verified · [audit and scope](EXPERIMENTAL_AOT.md#phase-0-scope-and-audit) |
| 0.3 | Define the first use cases and exclusions. Start with pure computation and bounded stdin/stdout filters. Decide separately whether local file tools and loopback HTTP can qualify. Record OS, CPU baseline, kernel assumptions and supported build hosts. | Verified · [audit and scope](EXPERIMENTAL_AOT.md#phase-0-scope-and-audit) |
| 0.4 | Approve the direct-emission contract. The installed compiler must generate the target file in process without C, LLVM, an assembler, an external linker, program templates or a VM payload. Document how building the compiler itself differs from compiling user programs. | Verified · [audit and scope](EXPERIMENTAL_AOT.md#phase-0-scope-and-audit) |

**Exit.** Publish a reviewed support matrix with a positive fixture and an
explicit rejection case for each feature family. Assign an owner for every
proposed stable target. Stop expansion if the maintenance cost is unjustified.

## Phase 1 — Integrate an opt-in compiler

| ID | Work and required evidence | Status |
| --- | --- | --- |
| 1.1 | Decide the public spelling, target selection, output path, overwrite policy and experimental switch. Check compatibility with script arguments and workflow packs. Treat prototype `kujo native` as provisional. | Verified · [Linux gates](https://github.com/kujolang/kujo/actions/runs/51507025833) |
| 1.2 | Reuse source limits, lexing, parsing, spans and lexical resolution from the [frontend](ARCHITECTURE.md). Keep target checks independent of VM execution. Test that compiling a script never executes its effects. | Verified · [Linux gates](https://github.com/kujolang/kujo/actions/runs/51507025833) |
| 1.3 | Separate type and effect analysis, register IR, target code generation and executable layout. Add a build gate, a default build without the feature and a CI build with it. Verify unchanged VM, interpreter and JIT defaults. | Verified · [Linux gates](https://github.com/kujolang/kujo/actions/runs/51507025833) |
| 1.4 | Specify diagnostics for unsupported constructs, invalid targets, resource exhaustion, output conflicts and internal failures. Preserve source locations, stdout/stderr rules and [exit codes](CLI_MACHINE_READABLE_CONTRACTS.md). Update contracts, changelog and golden tests together for any JSON changes. | Verified · [Linux gates](https://github.com/kujolang/kujo/actions/runs/51507025833) |
| 1.5 | Stage output beside its destination, validate before publishing and test interrupted writes, existing files, links and permission failures. A failed build must leave existing files intact and no partial executable. | Verified · [Linux gates](https://github.com/kujolang/kujo/actions/runs/51507025833) |

**Exit.** A fresh development build compiles a minimal program, rejects an
unsupported program with a source diagnostic and passes existing CLI contracts.
No silent VM fallback or execution of input code is permitted.

## Phase 2 — Establish backend correctness

See the [backend contract and reproducibility tests](EXPERIMENTAL_AOT.md#phase-2-backend-contract).

| ID | Work and required evidence | Status |
| --- | --- | --- |
| 2.1 | Specify word widths, value layouts, ownership, lifetimes, branch joins, syscall clobbers and overflow semantics. Verify definitions, operand types, block targets and initialization before encoding. Reject invalid IR in tests. | Implemented |
| 2.2 | Bound call expansion, temporary storage, stack frames, dataflow work, code size and fixup passes. Test just below, at and beyond each limit. Reject unsupported recursion with a diagnostic until a tested calling convention exists. | Implemented |
| 2.3 | Port and test constant folding, copy propagation, dead-code elimination, loop liveness, register allocation and spills. Compare optimized and unoptimized results, including effects, traps and partial writes. | Implemented |
| 2.4 | Exercise x86-64 immediates, extended registers, memory widths, stack offsets, short and long branches, data references and syscall arguments. Check instruction bytes against independent decoding in tests only. | Implemented |
| 2.5 | Validate ELF identity, entry point, segment bounds, alignment, stack policy and permissions. Inspect for writable executable mappings, dynamic loaders and unintended libraries. Run on clean Linux machines without Kujo installed. | Implemented |
| 2.6 | Compile the same sources in separate directories and processes with different locale, time, environment and file ordering. Require byte-identical output for identical compiler versions, inputs, flags and targets. Record input and output hashes. | Implemented |

**Exit.** CI validates the emitter with independent tools instead of relying on the compiler's
size counters. Every declared build host produces the same
target bytes for the locked corpus. No external code generator is invoked.

## Phase 3 — Qualify the language subset

See the [qualification corpus and admission decisions](EXPERIMENTAL_AOT.md#phase-3-subset-qualification).

| ID | Work and required evidence | Status |
| --- | --- | --- |
| 3.1 | Build a differential runner using the [language specification](LANGUAGE_SPEC.md) and VM as references. Feed identical inputs to VM and executable. Compare raw output, error category, exit status and observable effects. Triage known [interpreter divergences](VM_INTERPRETER_PARITY_MATRIX.md) separately. | Implemented |
| 3.2 | Cover integer boundaries, checked arithmetic, booleans, truth conditions, evaluation order, UTF-8, embedded NULs, empty values, scalar versus byte lengths and invalid input. Include runtime-dependent cases that cannot be constant-folded. | Implemented |
| 3.3 | Cover lexical shadowing, immutability, reassignment, nested loops, early returns, call arity, type joins and independent function specializations. Include negative tests for captures, inconsistent returns and unsupported dynamic values. | Implemented |
| 3.4 | Decide support for modules, package inputs and locked imports. For admitted forms, verify deterministic resolution, cycle diagnostics and frozen builds without network access. Reject all other import forms explicitly. | Implemented |
| 3.5 | Track arrays, dictionaries, allocation, strings, closures, recursion, floats, exceptions, async and generators individually. Require a value model, resource policy and parity fixtures before admitting each family. | Implemented |
| 3.6 | Add seeded generated programs and reduce mismatches to committed fixtures. Run existing language examples that fall inside the matrix. Report unsupported cases and skips separately from passes. | Implemented |

**Exit.** Every supported matrix row passes the corpus with zero unexplained
mismatches. Every excluded family has a reliable rejection test. Resolve
specification conflicts before designating expected behavior.

## Phase 4 — Enforce capabilities and bound effects

**2026-12-24 scoped decision.** Codex reviewed [the standalone effect
boundary](NATIVE_API_SECURITY_POSTURE.md#standalone-executable-review) at
`985abdba`. The [Linux x86-64 qualification job](https://github.com/kujolang/kujo/actions/runs/51615917423/job/159539456562)
passed 1,942 tests with 9 ignored, including 90 VM/ELF comparisons. The
syscall trace and separate clean Linux execution passed. The approved
experimental scope covers pure computation and the two standard streams.
No independent human review or filesystem or HTTP qualification is claimed.
See the review for the commands, threat model and remaining owner decisions.

| ID | Work and required evidence | Status |
| --- | --- | --- |
| 4.1 | Map each admitted [builtin](STANDARD_LIBRARY.md) to its required effects. Separate build-time access to source and output from permissions granted to the executable. Review the [native trust model](NATIVE_API_SECURITY_POSTURE.md). | [Verified · profiles](EXPERIMENTAL_AOT.md#phase-4-executable-capabilities) |
| 4.2 | Specify how the executable enforces its approved capabilities without the VM. Test trusted and restricted behavior, deny-by-default operation, narrower grants and denial before any host effect. Reject builds requiring a policy the target cannot enforce. | [Verified · policy tests](../tests/native_effects.rs) |
| 4.3 | Keep memory and syscall operations private to reviewed library modules. Verify user identifiers, imports, callbacks and shadowing cannot acquire those privileges. Document residual host privileges and external isolation requirements. | [Verified · IR checks](../src/runtime_cli/native/verify.rs) |
| 4.4 | Test short reads and writes, EOF, interrupted calls, invalid UTF-8, input limits, descriptor cleanup and resource exhaustion. Admit filesystem operations only after path scope, permission checks and failure behavior match the stated contract. | [Verified · streams](../scripts/check_aot_effects.sh). Filesystem deferred to runtime maintainers pending path policy. |
| 4.5 | For HTTP, test explicit network-server permission, loopback binding, route matching, fragmented requests, idle deadlines, header limits, disconnects, port conflicts and repeated requests. Document unsupported protocol features. Keep HTTP experimental if any required check is missing. | [Deferred · HTTP disabled](NATIVE_API_SECURITY_POSTURE.md#standalone-executable-review). Runtime and security maintainers own protocol qualification. |
| 4.6 | Review executable permissions, address layout, stack limits, data lifetime and diagnostics for sensitive output. Assign findings to owners and retest fixes. Never market a native executable as a sandbox. | [Reviewed · standalone scope](NATIVE_API_SECURITY_POSTURE.md#standalone-executable-review) |

**Exit.** Security review signs off on the exact allowed effects and negative
tests. A pure or stdin-only profile may advance while unqualified host APIs
stay disabled. A smaller binary never overrides a denied operation.

## Phase 5 — Publish a reproducible experimental preview

| ID | Work and required evidence | Status |
| --- | --- | --- |
| 5.1 | Ship examples for a text filter, a computation with register spills and a multi-function utility. Include a capability-denied case and the unchanged pong source as a separate size experiment. Document build, inspection, execution and failure recovery. | [Examples and verification](../benchmarks/aot-preview/README.md) |
| 5.2 | Set per-workload size, compilation time, peak memory, cold start and throughput budgets before collecting results. Record hardware, OS, toolchain, sample counts, variance and baseline VM commands. Report code, literal, header and total bytes separately. | [Budgets and measurements](AOT_PREVIEW_RESULTS.md) |
| 5.3 | Compare identical workloads and outputs. Track regressions with a reproducible report and explain size increases from safety or compatibility work. Keep the 783-byte result as historical evidence without imposing it as a release ceiling. | [Baseline and variance](AOT_PREVIEW_RESULTS.md#original-summaries) |
| 5.4 | Package the experimental compiler separately from stable installer defaults. Publish a pinned source archive, host binaries, checksums, provenance, supported-target table, known limits and verification instructions using the [release process](RELEASE_PROCESS.md). | Staged only. No further releases in this repository after v1.11. |
| 5.5 | Have an independent reviewer download the public artifacts without repository credentials, verify checksums and rebuild examples in a fresh directory. Run the resulting files in a clean target environment. Record failures and remediation. | [Clean-runner checks passed](AOT_PREVIEW_RESULTS.md#reproduction-and-evidence). Independent public review pending. |

**Exit.** A reviewer can reproduce the published results using only the listed
prerequisites. Public pages label the preview experimental and distinguish
the host compiler download from generated executables.

## Phase 6 — Qualify beta by target

| ID | Work and required evidence | Status |
| --- | --- | --- |
| 6.1 | Freeze the proposed command, diagnostics, language subset, effect policy and target identifiers for a beta cycle. Publish a migration note for changes since the preview. | Open |
| 6.2 | Require independent adopters to build at least two useful applications outside the benchmark suite. Record source revisions, unsupported operations, workarounds, install failures and results on actual target machines. | Open |
| 6.3 | Run parity, deterministic rebuilds, stress, resource limits and clean-install tests on every supported host/target pair. Confirm all agreed budgets or document a reviewed change with fresh measurements. | Open |
| 6.4 | Evaluate additional targets independently. Linux arm64 needs its own instruction encoder and syscall ABI. macOS needs Mach-O, platform ABI and signing checks. Windows needs PE, calling conventions and OS import rules. Document dependencies and scope per target. | Open |
| 6.5 | Require a named maintainer, CI runner and real-machine evidence for each promoted target. Keep unqualified targets unavailable or explicitly experimental. A cross-build alone does not qualify a target. | Open |

**Exit.** Publish a beta decision for each proposed target and profile. Record
the adopter evidence, compatibility changes and remaining risks. Linux x86-64
can proceed independently of other targets.

## Phase 7 — Promote and maintain stable support

| ID | Work and required evidence | Status |
| --- | --- | --- |
| 7.1 | Review the final support matrix and pin the candidate commit. Resolve all correctness, capability, data-loss and reproducibility blockers. Rerun affected gates after every candidate change. | Open |
| 7.2 | Run formatting, build, full Rust suite, VM and dual suites, CLI and JSON contracts, diagnostics goldens, examples and release checks. Include default and native-enabled builds, the native parity corpus and clean target execution. | Open |
| 7.3 | Document stable source compatibility, supported hosts and targets, runtime dependencies, unsupported features, output compatibility across compiler upgrades and deprecation policy. Keep VM execution the default. | Open |
| 7.4 | Rehearse rollback to the previous compiler, withdrawing a bad artifact and rebuilding affected user executables. Explain that upgrading the compiler does not patch binaries already deployed. | Open |
| 7.5 | Obtain a release decision tied to exact evidence. Publish signed release metadata, checksums, release notes, changelog and scoped documentation. Verify public downloads before changing installer defaults. | Open |
| 7.6 | Assign ongoing ownership for regression reports, security updates, target support and performance budgets. Repeat parity and reproducibility checks on every release and review any expansion of the stable surface. | Open |

**Exit.** The release owner records the exact stable scope and links the
published artifact checks. Leave any failing profile or target at its
previous maturity level. A later proposal to change default execution
requires an independent roadmap decision.

## Decision record for each promotion

Copy this table into the phase report and link it from the relevant rows.
Keep earlier decisions available when a later review changes scope.

| Field | Required entry |
| --- | --- |
| Scope | Phase, current and proposed maturity, compiler revision, supported features and exclusions |
| Environment | Build host, execution target, toolchain, flags, capability profile and dependencies |
| Evidence | Commands, corpus revision, pass/fail/skip counts, parity differences, hashes and benchmark report |
| Decision | Advance, hold or narrow scope, with rationale, reviewer and date |
| Follow-up | Remaining blockers, owner, retest criteria, rollback instructions and next review trigger |
