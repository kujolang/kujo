# VM/Interpreter/Compiler Parity Matrix

Last updated: 2027-01-01

**Kujo 1.12.0** uses checked Rust execution plans with bytecode fallback.
References to Cranelift, native JIT tiers and executable memory below record
earlier implementations. The [current execution flags](CLI_MACHINE_READABLE_CONTRACTS.md#execution-flags-in-kujo-1120)
retain compatibility without native compilation.

This matrix is the release-facing record for VM, interpreter, and compiler
parity. New runtime work must update the table and its named test evidence.

## Invalid-call recovery (2026-11-02)

VM arity validation and non-callable targets use the ordinary exception path,
including handlers in a caller frame. The interpreter reports a runtime error
for non-callable values instead of silently returning zero. Uncaught invalid
calls still fail; caught calls preserve snapshots and permit subsequent calls.
`tests/jit_call_contracts.rs` covers cold invalid calls and hot argument ordering,
dynamic target replacement, field receivers, closures, recursive snapshots and
recovery across VM, interpreter and experimental JIT. This does not resolve all
historical expression-evaluation-order or error-text differences.

## ArgParser stored-field precedence (2026-10-31)

A user-declared `ArgParser` struct with an integer `help` field exposes an existing
difference: VM and experimental JIT return the legacy method marker for
`parser.help`, while the interpreter returns the stored integer. The intended
uniform precedence remains unresolved; preserving this baseline during a
performance change does not classify it as intentionally divergent.
`tests/jit_field_scalar_abi.rs` records the per-runtime expectations and requires
actual native entries in JIT. See the [reproduction and evidence](../benchmarks/langarena/NATIVE_FIELD_ABI_BASELINE_2026_10_31.md).

## Indexed replacement depth policy (2026-10-24)

The VM and experimental JIT enforce the 4,096-level value-nesting limit for
ordinary indexed replacement, including sparse integer dictionary conversion.
The interpreter currently accepts the deeper replacement; this remains a
compatibility difference, not a promise of identical resource limits. This
optimization does not add a new interpreter restriction. Both paths retain
value snapshots. The seven-representation regression is
`jit::tests::generic_index_replacement_preserves_runtime_depth_policies`.
Native indexed replacement and loop behavior also have three-mode source tests
in `tests/jit_nested_paths.rs`.

## 2026-09-06 imported callback bridge

Imported interpreter functions can invoke VM-defined callbacks through the full
VM instruction set. The bridge shares the caller's global environment and
closure cells, retains capability restrictions, preserves returned collection
representations and propagates failures. A thread-local guard bounds synchronous cross-runtime
nesting to 32 entries so creating a child VM cannot reset the recursion bound.
Dedicated results, state, error recovery, arity, capability and recursion
contracts live in `tests/imported_vm_callback.rs`. This does not erase the
unrelated historical divergences below.

`byte_length` is an exact one-argument, capability-free operation over strings
and bytes; it counts UTF-8 octets without Base64 conversion. The same test
suite includes restricted-runtime Unicode, byte, type and arity contracts.

## Closure capture identity audit (2026-09-25)

`tests/closure_capture_audit.rs` characterizes existing behavior: separately
created closures snapshot captured values, while aliases and repeated calls of
the same closure share its state. Parent assignment does not update an existing
capture, and transitive captures snapshot the intermediate state. Both engines
retain captured mutation through the tested caught-throw path.

These tests retain the v1 compatibility baseline without promising shared
parent/sibling lexical cells. The [implementation report](CLOSURE_UPVALUE_IMPLEMENTATION.md)
records completion of explicit VM lexical capture under the resolved snapshot
contract, alongside the remaining interpreter and release-validation limits.

Two former desired-behavior regressions now pass:
`closure_must_capture_the_binding_visible_at_its_definition` (a later
shadowing slot incorrectly supplies `null`) and
`nested_function_must_not_define_a_global_binding` (a nested function leaks
into globals). Definition-site capture descriptors and lexical named-function
locals fix these defects while retaining snapshot identity.

The expanded audit also covers scalar/collection/struct/enum/callable capture,
array/map mutation, captured let/const rejection, conditional early returns,
while/loop snapshots, escape through an exception and deterministic closure
chains at depths 1–12. The formerly ignored
`a_recursive_named_closure_keeps_its_capture_after_parent_return` now passes in
both runtimes using an invocation-local lexical self binding; the audit has no
ignored recursion probe.

`tests/closure_capture_contracts.rs` checks indexed capture sources, transitive
forwarding, unused-local exclusion, last-owner release, invalid operands, VM
recursive closures, JIT cache exclusion/factory fallback and VM capture retention
across generator yields. The generator test does not establish general generator
restoration parity by itself. Phase-B continuation, promise, task and bounded
lifecycle contracts are in `generator_continuation_contracts`,
`promise_completion_contracts`, `language_task_contracts` and
`concurrency_lifecycle_contracts`.

Wave-1 import coverage includes returned and transitive function-local selected
imports, import-all exports and module namespaces. Phase B adds interpreter
namespace-member calls and preserves submitting globals across imported async
callbacks; all nine imported callback contracts require both runtimes to work. Scoped script constants also retain their value and immutable kind after
the defining scope exits. See the [integration review](RUNTIME_HARDENING_WAVE_1_REVIEW.md).

## Status Labels

The post-1.8.1 [native representation inventory](audits/native-api-representation-parity.md)
links covered contracts, deliberate limits, reproductions and results.
`tests/native_representation_matrix.rs` exercises six dictionary storage forms
directly. `tests/native_representation_parity.rs` runs shared source through both
CLI entrypoints against independent expectations, with restricted capabilities.
The existing parity CI job runs both suites with and without JIT. This expands
native parity evidence beyond arity checks; it does not assert exhaustive
equivalence for every native and input combination.


- `supported`: Implemented and parity-covered by tests.
- `unsupported (explicit)`: Rejected intentionally with deterministic errors.
- `not yet parity-covered`: Implemented surface exists, but dedicated parity evidence is still pending.
- `intentionally divergent`: Behavior differs by design and is documented.
- `known divergence (unresolved)`: A reproduced difference awaits a uniform compatibility contract.

## Matrix

| Surface | Compiler | Interpreter | VM | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| Variable/identifier resolution (`let`/`mut`/`const`, undefined identifiers) | lowers locals/globals with mutability metadata | lexical scopes + undefined-variable runtime errors | matching load/store + undefined-variable runtime errors | supported | `vm_and_interpreter_resolve_defined_identifiers`, `vm_and_interpreter_error_on_undefined_top_level_identifier`, `vm_and_interpreter_error_on_undefined_identifier_inside_function`, `vm_and_interpreter_error_on_undefined_identifier_inside_closure` |
| Function/closure/method/async/generator arity | emits callable metadata used by runtime arity checks | shared arity validation | matching callable arity checks | supported | `vm_and_interpreter_error_on_function_arity_too_few`, `vm_and_interpreter_error_on_function_arity_too_many`, `vm_and_interpreter_error_on_closure_arity_mismatch`, `vm_and_interpreter_error_on_method_arity_mismatch`, `vm_and_interpreter_error_on_async_function_arity_mismatch`, `vm_and_interpreter_error_on_generator_arity_mismatch`, `vm_and_interpreter_match_callable_arity_success_paths` |
| Top-level generator iteration (`func*`, `yield`, `for ... in generator`) | lowers generator declarations and generator call sites | generator creation + iteration in interpreter runtime | owned ordinary-dispatch continuation and lazy iteration | supported within documented generator scope | `vm_and_interpreter_match_generator_iteration_surface`, `vm_and_interpreter_error_on_generator_arity_mismatch`, `vm_and_interpreter_error_on_generator_arity_too_many` |
| Struct field and nested assignment | binding-rooted write-back; nested paths use `UpdatePath` | checked updates on an owned root | matching write-back with copy isolation | supported | `assignment_writeback`, `nested_assignment` integration tests |
| Struct methods (`obj.method(...)`) | lowers `MethodCall` to field-get + call | explicit `self` method dispatch | bytecode method dispatch | supported | `vm_and_interpreter_match_struct_method_behavior_contract` |
| User-declared `ArgParser` stored `help` field | ordinary struct and field lowering | stored field wins | legacy method marker wins; experimental JIT matches VM | known divergence (unresolved) | `scalar_field_reads_preserve_tags_owned_results_and_legacy_parser_precedence` |
| Struct generator methods (`func*` inside `struct`) | lowers methods through the ordinary generator-function representation | creates owned continuations with explicit `self` or snapshotted legacy field bindings | matching receiver snapshot, shared alias progress, completion and cached-error behavior | supported | `vm_and_interpreter_support_struct_generator_methods`, `vm_and_interpreter_support_legacy_struct_generator_field_bindings`, `vm_struct_generator_method_snapshots_receiver_and_aliases_share_progress`, `interpreter_struct_generator_method_snapshots_receiver_and_aliases_share_progress` |
| Collections/indexing/mutation | lowers array/dict/index ops and in-place updates | runtime checked index/map semantics | matching checked index/map semantics | supported | `vm_and_interpreter_match_valid_index_assignment_success_path`, `vm_and_interpreter_error_on_invalid_index_assignment_target`, `vm_and_interpreter_error_on_out_of_bounds_array_index`, `vm_and_interpreter_error_on_missing_string_map_key`, `vm_and_interpreter_match_successful_local_map_update` |
| Spread literals + destructuring bindings | emits marker-based spread/dict construction | spread + destructuring execution | matching marker-based spread/dict execution | supported | `vm_and_interpreter_match_spread_destructuring_surface` |
| User-defined enum variants | constructs tagged values | binds positional fields | binds positional fields | supported | `vm_and_interpreter_match_user_enum_payloads`, `user_enum_matching_preserves_output_in_default_vm_and_interpreter` |
| Match/tag bindings (`Result::`/`Option::`) | lowers tag pattern checks | tag-style binding support | matching tag pattern checks | supported | `vm_and_interpreter_match_enum_match_binding_surface` |
| Imports (`import`, `from ... import ...`) | emits VM import native opcodes (`__vm_import_all`, `__vm_import_symbol`) | module-loader-backed import resolution | VM import handlers bind into active scope and retain escaped import captures | supported for selected/unqualified imports and namespace member calls | `vm_and_interpreter_match_import_export_surface`, `vm_and_interpreter_match_dotted_from_import_surface`, `closures_retain_function_local_imports_after_return` |
| Control flow (`if`/`while`/`loop`/`break`/`continue`/top-level `return`) | control-flow opcodes with validation | matching runtime semantics | matching runtime semantics | supported | `vm_and_interpreter_allow_break_and_continue_inside_loop`, `vm_and_interpreter_error_on_break_outside_loop`, `vm_and_interpreter_allow_top_level_return_for_script_exit` |
| Truthiness + short-circuit boolean logic | short-circuit lowering | shared truthiness/short-circuit semantics | matching truthiness/jump semantics | supported | `vm_and_interpreter_match_truthiness_semantics_across_conditionals`, `vm_and_interpreter_short_circuit_logical_operators_skip_rhs_when_possible`, `vm_and_interpreter_short_circuit_logical_operators_evaluate_rhs_when_required` |
| Equality/comparison + numeric safety | equality/comparison opcodes and checked arithmetic | centralized equality/comparison helpers + overflow/zero checks | same helper-backed comparison + checked arithmetic | supported | `vm_and_interpreter_define_cross_type_numeric_and_string_ordering_contract`, `vm_and_interpreter_define_collection_and_callable_equality_contract`, `vm_and_interpreter_reject_integer_add_overflow`, `vm_and_interpreter_reject_float_division_by_zero` |
| Native function parity (VM-allowed natives) | native call opcodes | interpreter native dispatch | VM native dispatch + shared native impl | supported | `vm_and_interpreter_error_on_native_function_arity_mismatch`, `vm_and_interpreter_preserve_variadic_native_contracts` |
| Spawn surface (`spawn { ... }`) | emits `SpawnDetached` | bounded detached task with referenced transferable snapshots | same transfer/admission policy and actual execution | supported; no implicit join | `vm_and_interpreter_match_spawn_surface`, `tests/runtime_semantics_characterization.rs` |

## Command-Level Runtime Path Matrix

| Command/Test Surface | Runtime Path | Alternate Path(s) | Why This Path Exists | Evidence |
| --- | --- | --- | --- | --- |
| `kujo run <file>` | VM (default) | `kujo run --interpreter` | Production/default execution path is VM-first. | `README.md` CLI table, `tests/cli_contracts.rs` |
| `kujo run --interpreter <file>` | Interpreter | VM via default `kujo run` | Explicit fallback/debug path for tree-walk runtime behavior. | `README.md` CLI table |
| `kujo init` / `kujo package-add` / `kujo package-install` / `kujo package-install --frozen` | manifest/lockfile tooling | none (tooling-only) | Deterministic package bootstrap, dependency editing, and lockfile verification. | `tests/package_module_workflow_integration.rs`, `docs/RELEASE_PROCESS.md` |
| `kujo test --runtime dual` | VM-primary with bounded interpreter fallback | `--runtime vm`, `--runtime interpreter` | Legacy fixture snapshots still need deterministic fallback while VM-first coverage expands. | `src/parser.rs::run_all_tests`, `tests/cli_contracts.rs` |
| `kujo test --runtime vm` | VM-only | `dual`, `interpreter` | Explicit strict mode for parity-safe fixture sweeps and drift discovery. | `tests/cli_contracts.rs` (`cli_test_runtime_vm_mode_reports_mismatch_for_vm_drift_fixture`) |
| `kujo test --runtime interpreter` | Interpreter-only | `dual`, `vm` | Explicit compatibility mode for legacy fixture baselines. | `src/main.rs` CLI arg wiring, `src/parser.rs::run_all_tests` |
| `kujo test-run <file>` | Interpreter-hosted test framework execution | none (today) | Framework execution still uses interpreter `TestRunner` surfaces. | `src/main.rs` `Commands::TestRun`, `tests/generators_test.kujo`, `tests/iterators_test.kujo` |
| `cargo test --test native_api_security_boundaries` | Interpreter-focused command execution (`run --interpreter`) | none (today) | Security boundary regressions intentionally pin interpreter host-effect pathways. | `tests/native_api_security_boundaries.rs` |
| `cargo test --test runtime_security` | Interpreter-focused command execution (`run --interpreter`) | none (today) | Runtime security regressions currently target interpreter threat-model enforcement paths. | `tests/runtime_security.rs` |
| `cargo test --test diagnostics_golden` | Interpreter diagnostics command coverage (`run --interpreter`) | parser/lexer diagnostics independent of runtime mode | Golden snapshots lock deterministic diagnostics shape for existing interpreter-bound fixtures. | `tests/diagnostics_golden.rs` |
| `kujo lsp-diagnostics <file>` | Parse/diagnostic pipeline (runtime-agnostic) | n/a | Uses lexer/parser diagnostics without executing VM/interpreter runtime. | `tests/cli_contracts.rs` (`cli_lsp_diagnostics_json_is_valid_json`) |
| `kujo check <file>` | Parse/compile validation (runtime-agnostic) | n/a | Validates source without runtime execution side effects. | `tests/cli_contracts.rs` (`cli_check_does_not_execute_script_side_effects`) |

The VM fixture runner and interpreter fixture runner share the runtime builtin
contract for `assert_equal`, `assert_true`, `assert_false`,
`assert_contains`, and the `time()` compatibility alias. These names are
registered in the static checker as well as the runtime so fixture execution
does not produce false undefined-function warnings. Coverage: the
`runtime_test_builtins_are_warning_free` unit test in `src/type_checker.rs`.

### `kujo test` Default Runtime Decision (2026-05-21)

Updated evidence snapshot: 2026-09-26 compatibility follow-up

- Decision: keep default `kujo test` runtime at `dual` for now.
- Explicit interpreter checking is now part of the full release gate.
- The interpreter fixture sweep passes 149/149 runnable fixtures, with eleven
  explicit dedicated-harness/test-run skips. The generated inventory reports
  149/149 matches in each runtime against its applicable exact expectations.
- Five fixtures intentionally retain different diagnostics through
  `.interpreter.out` expectations; no error/warning lines are filtered. See the
  CLI contract for the exact fixture list and reasons. All other fixtures share
  their expectation. New interpreter mismatches are classified as parity bugs,
  not automatically dismissed as legacy drift.
- PostgreSQL TLS/RLS/pooling and MariaDB lifecycle probes passed through their
  disposable local harnesses in both engines. Their offline inventory skips
  remain deliberate.
- Docgen networking stress now passes 50 consecutive rounds on the local Mac
  and fresh Ubuntu/macOS 26 runners. The [follow-up record](RUNTIME_COMPATIBILITY_FOLLOWUP.md)
  preserves the earlier intermittent host loopback failure, whose root cause
  remains unconfirmed, and the unresolved remote-provider configuration.
- VM-only workflows remain available through `--runtime vm`.

## VM-First Practical Recommendations

- Prefer `kujo run <file>` (VM default) for day-to-day script execution and modular project usage.
- Prefer `kujo package-install --frozen` when you need to verify manifests and lockfiles without rewriting them.
- Prefer `kujo test --runtime dual` for fixture-compatibility regression checks while parity burn-down continues.
- Prefer `kujo test --runtime vm` for strict VM-only gating in migration and parity workflows.
- Treat `--interpreter` as an explicit compatibility/debug tool, not a default requirement for ordinary module-import workflows.

## CI Gate

- CI now includes a dedicated parity job that runs:
  - `cargo test --test vm_interpreter_parity_surfaces`
- The full release gate still requires `cargo test`, but the dedicated parity job fails fast on runtime-path drift.

## Notes

- This matrix tracks interpreter/VM/compiler parity only. JIT remains an
  experimental, opt-in surface (`kujo run --jit`) with explicit
  unsupported-opcode detection and deterministic fallback messaging.
- Any newly added language/runtime surface must update this matrix and add parity evidence in the same change.

## Imported recursion (2026-10-21)

Ordinary AST calls now support the same 256-call budget as VM calls, using guarded
host-stack growth. Imported functions still execute as AST functions with their
module lexical environment; this does not compile imports to bytecode. The
separate 32-entry synchronous callback-bridge guard is unchanged. Regression tests
cover direct and imported mutual recursion, namespace imports, caller-name
shadowing, catchable exhaustion/recovery, and a 2 MiB embedding thread stack.

Generator delegation is bounded to 32 simultaneous resumes in both runtimes,
independently of the 256 ordinary-function recursion limit. Failure remains
sticky on the failed generator; unwinding restores the caller's resume capacity,
so unrelated generators remain usable. The concurrency lifecycle contract checks
the exact boundary and recovery after repeated attempts to resume a failed chain.

Byte values support `for` iteration in both runtimes, including generator bodies.
Each element is an integer in 0–255. Iteration retains the original byte snapshot;
mutating another binding detaches its storage. Empty inputs, break/continue,
return, body errors and generator suspension follow ordinary loop semantics.

## Historical automatic tiering trials

Experimental `run --auto-jit` starts in the VM. It shares the explicit JIT fallback rules and does not select the interpreter. The feature probes compare checked output across runtime choices.
See the [engineering record](audits/native-runtime-performance-2026-12-18.md).

`native_collections` checks borrowed reductions, integer arguments, UTF-8,
shape changes, bounds and late conversion errors. `jit_inline_leaf` covers
nested calls, rebinding and generic diagnostic retry. See the
[Phase II study](audits/native-runtime-phase-2.md).

The [Phase III trial](audits/native-runtime-phase-3.md) checks explicit
`--vm`, automatic entry, opt-out, restricted mode and interpreter agreement
for typed updates, split projections and streaming JSON fallback.

[Phase IV](audits/native-runtime-phase-4.md) adds guarded integer worker
retry and checked reductions. See `tests/phase4_tiering.rs` for VM error
parity, `tests/phase4_arrays.rs` for private counter state and
`tests/phase4_text.rs` for shadowed predicates, escaped values and split
semantics. Successful rollout tests alone do not certify a platform release.

Phase VII automatic workers are checked by `tests/phase7_affine.rs`,
`tests/phase7_arrays.rs` and `tests/phase7_recursion.rs`. A declined
worker keeps the original arguments for ordinary execution, including
type failures, checked arithmetic errors and recursion limits.

Phase VI coverage in `tests/phase6_arrays.rs` and `tests/phase6_calls.rs`
checks signed and wide array cells, overflow retry, recursive base cases,
depth errors and dynamic record loop selection. The VM unit suite injects
a compiler initialization error and checks that VM execution completes.

Phase V regression cases in `tests/phase5_recursion.rs` and
`tests/phase5_arrays.rs` compare typed and generic calls, overflow,
depth errors, reordered labels, changed widths, aliases and COW writes.
The [generated corpus](../benchmarks/cross-language/native-runtime/phase5/differential.kujo)
compares six modes. No new language divergence is accepted.

Both runtimes expose std.stream, std.fs, std.process and std.terminal through
the same native handlers. See tests/runtime_foundations.rs for execution and
capability checks. A handle cannot be transferred to a different interpreter.
