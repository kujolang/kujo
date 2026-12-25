# Serious scripting audit

[Kujo roadmap](../../ROADMAP.md) · 2026-12-24 · Planning evidence

The question for each investment is which existing contract a script author
can use today and which behavior still needs evidence. The numbers match the
twelve proposed initiatives. They are independent of release and compiler phases.

## Scope and method

Reviewed [Kujo main at 3abd1362](https://github.com/kujolang/kujo/tree/3abd1362d67af095dc693cb02766e764206b2dab)
against the [1.11.0 release boundary](../RELEASE_NOTES_1_11_0.md).
Traced CLI dispatch, analysis, builtins, module and runner implementations,
then compared tests and contracts with the local ecosystem revisions below.
A separate experiment is cited by commit. Main includes development features.
A local checkout, a registry entry and a published runtime have different scopes.

This is a targeted source and documentation review. The only live language
probe below used the installed 1.11.0 CLI. Existing test files identify coverage
to reuse. This review did not requalify every package, platform or branch.
Before implementing a row, compare newer upstream changes and record any
existing solution that passes the proposed acceptance test.

## Findings by initiative

| ID | What already works or has an implementation | Remaining decision and reuse boundary |
|---|---|---|
| 01 | [Optional typing](../OPTIONAL_TYPING_DESIGN.md) preserves dynamic execution. [Analysis](../../src/analyzed_program.rs) feeds editor diagnostics. [CLI check](../../src/runtime_cli.rs) compiles without running the script. | Expose an opt-in failure policy over shared diagnostics. Account for the fast CLI parser as well as the full command path. Preserve default execution and existing warning behavior. |
| 02 | [Native parity inventory](native-api-representation-parity.md) identifies runtime names, arity and representation tests. [Type checker](../../src/type_checker.rs) registers both process helpers with unspecified return types. [ProcessResult](../STANDARD_LIBRARY.md) has documented fields. | Close the gap between runtime values and static shapes. A process result is a struct, whereas the current pipeline returns text on success. Avoid guessing from the comment in the checker. |
| 03 | [Bytecode artifacts](../BYTECODE_ARTIFACTS.md) capture supported module text and run with a matching VM. [Lean runner](../../src/bin/kujo-run.rs) is trusted. [Native compilation](../NATIVE_COMPILATION_CHECKLIST.md) already has its own target and capability gates. | Test a portable application directory first. Account for import restrictions, visible module text, assets, dependency locks and runner identity. Route native work to its checklist. A bundled VM and a native executable have separate release claims. |
| 04 | [CLI parser](../CLI_PARSER_PACKAGE.md) handles flags, aliases, repeated options and structured errors. [Workflow packs](../WORKFLOW_PACKS.md) extend local command namespaces. | Build help, typed conversion and output conventions around the pure parser. Keep standalone application commands usable outside a pack. |
| 05 | [Process implementation](../../src/interpreter/native_functions/system.rs) already handles per-command limits and cancellation. In `pipe_commands`, each completed stdout becomes `previous_output` for the next command. Final output is decoded as UTF-8. | Add overlapping stages only for workloads requiring bytes or bounded streaming. Preserve the sequential helper and test downstream failure while upstream is writing. |
| 06 | [Standard library](../STANDARD_LIBRARY.md) has whole-text CSV parsing, JSONL chunking, queries, writes and external sorting. [awk](../../modules/awk.kujo) and [jq](../../modules/jq.kujo) expose record and JSON visitors. | Compose these before adding readers. Prove quoted CSV across chunk boundaries and bound aggregation state separately from input buffers. |
| 07 | [Retained-host recovery](../RETAINED_HOST_RECOVERY.md) separates repair from resumption. [Effect contracts](../EFFECT_CONTRACT_DIRECTION.md) cover bounded profiles. Dispatch owns admission. | Simplify the author experience for one ordinary job. Preserve uncertainty after a lost reply. A completed child, receipt or repaired journal alone cannot authorize continuation. |
| 08 | [Language declarations](../LANGUAGE_SPEC.md) and [schema validation](../STANDARD_LIBRARY.md) already describe and check data. The supported JSON Schema subset has explicit limits. | Specify the mapping and construction of a typed value. Reuse the validator and reject unsupported mappings explicitly. |
| 09 | [Docgen](../../src/docgen/core.rs) sorts runtime builtin names in `add_kujo_builtins` and initializes their signatures to `None`. [Editor completion](../../src/lsp_completion.rs) already consumes analysis. | Generate searchable metadata from 02, reconcile with docs and distinguish unavailable information from a zero-argument or effect-free API. |
| 10 | [CLI JSON rules](../CLI_MACHINE_READABLE_CONTRACTS.md) establish stream and exit conventions. Ability defines schemas and handler semantics. Dispatch participant codecs exchange bounded handoffs. | Test a plain exported function from another language. Keep the calling convention independent of workflow admission and transport-specific SDKs. |
| 11 | [AI runtime](../AI_RUNTIME.md) implements strict cassette misses. [Hermeticity tests](../../tests/ai_replay_hermeticity_contract.rs) establish a model for offline checks. | Trial one read-only HTTP adapter. Separate sanitized fixtures from passive logs and from permission to carry out writes. |
| 12 | [Rust library](../../src/lib.rs), [fresh VM runner](../../src/data_runner.rs) and [captured environment tests](../../tests/captured_scope_embedding_contracts.rs) demonstrate host access. A [separate native export experiment](https://github.com/kujolang/kujo/blob/a1cd08282063e8b8776c70c40e2fab6e1bd28109/tools/exports/README.md) generates libraries and embeds source. | Measure the cost of 10 before stabilizing any new interface. Reuse lifecycle and buffer tests from the experiment if applicable. A branch prototype carries no public ABI promise. |

## Reproducible typing baseline

Save this as a temporary file named `copies.kujo` outside the project.

```kujo
func copies(count: int) -> int { return count }
print(copies("three"))
```

| Probe on installed 1.11.0 | Observed |
|---|---|
| `kujo check copies.kujo --json` | Status was `ok`. |
| `kujo run copies.kujo --untrusted` | Printed `three`. |
| `kujo lsp-diagnostics copies.kujo --json` | Warning `KUJOLSP002` at line 2, column 7 identified the Int/String mismatch. |

Keep all three as compatibility controls. The opt-in check should identify
the same mismatch without running the print statement. Include a valid sibling
fixture so an implementation that rejects every annotated call cannot pass.

## Ecosystem evidence

Revisions identify local source snapshots. Inspect each listed repository at
that commit with `git show REV:README.md` unless another path is given.
Check the owner repository for release status before depending on a feature.

| Local repository and revision | Reuse and scope |
|---|---|
| Kennel `8e12896`, kennel-registry `09fee04` | Project resolution, lock and tool installation. Checked `official-packages.json` for existing owners. Keep publication separate from local artifact assembly. |
| Dispatch `a397e6d`, Workcell `bc3f47a` | Use Dispatch's `docs/contracts/recovery/retained-host.md` and Workcell's `docs/contracts/git-assurance-profile.md` for state and effect verification. Keep experimental profiles opt-in. |
| Ability `1310603`, Dispatch `a397e6d` | Compare `schema/ability.schema.json` and Dispatch's `docs/contracts/participant-sdk/design.md` before designing invocation. Participant SDKs remain experimental and unpublished. |
| Spec `cd548f6`, Eval `80d22be`, kujo-workflows `d57ac7e` | Express acceptance criteria, verify observable outputs and package examples as workflow kits where useful. Avoid a second test framework. |
| RunLedger `ab0ec5d`, Watchdog `bbc822a`, agents-sdk `61e9ad9` | Retain run evidence, observe resource use and apply agent budgets in their respective layers. An observation is not an enforced host limit. |
| kujo-replay-lab `bc243a5` | Reuse recorded model replies and evaluation fixtures as controls for 11. Preserve AI cassette compatibility. |
| kujolang-mcp `606f709`, mcp `e7dfac4` | The former serves a read-only ecosystem catalog. The latter helps build servers. Either can consume an offline index without becoming the source of runtime signatures. |

## Decisions to revisit

- If a matching runner plus artifact already meets the clean-host requirement,
  record that result before funding single-file work.
- If an existing package meets a fixture, document its version and installation
  path. Add the missing example or adapter there.
- If a feature depends on an experimental profile, keep that dependency visible
  in its example, CI matrix and release notes. Maintain a usable stable path.
