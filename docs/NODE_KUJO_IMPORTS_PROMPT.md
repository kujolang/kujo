# Implementation prompt for direct Kujo imports in Node.js

Give this entire file to the implementation agent. The APIs below are proposed. The baseline is kujolang/kujo main at `08e991b2` and npm 1.12.0.

## Assignment

Implement, test and document synchronous named imports of Kujo functions in Node.js. Work through the release packaging and installed consumer tests. Start from current main, read AGENTS.md, inspect local changes, and reconcile newer code with the baseline below. Preserve unrelated work. Commit and push focused changes on a feature branch. Leave publishing, tagging and release version selection to the release owner.

The acceptance demo uses a clean consumer with only the locally packed runtime and its matching platform dependency installed. No global Kujo, compiler, generated files in the consumer, or network at execution time.

```kujo
// math.kujo
func twice(n) { return n * 2 }
export func calculate(n) { return twice(n) }
```

```js
// app.mjs
import assert from 'node:assert/strict'
import { calculate } from './math.kujo'
import * as math from './math.kujo'
assert.equal(calculate(42), 84)
assert.equal(math.calculate, calculate)
assert.equal('twice' in math, false)
console.log(calculate(21))
```

```sh
node --import @kujolang/kujo-runtime/register app.mjs
```

Expect stdout `42` followed by a newline and exit 0. Also support `await import('./math.kujo')` after registration. Explain that npm install alone cannot teach Node a new extension. A static import in the same graph as a side-effect registration import can link too early. Show the preload command in an npm script. Calls return values directly, without Promises, subprocesses, source interpolation or stdout parsing.

## Code to follow

- Read docs/LANGUAGE_SPEC.md §5.10, docs/VM_INTERPRETER_PARITY_MATRIX.md, docs/NATIVE_API_SECURITY_POSTURE.md and docs/STANDARD_LIBRARY.md. Trace `vm_import_all` and selective imports in src/vm.rs into src/module.rs. The default CLI uses the VM, but the shared loader parses and evaluates module initializers via `Interpreter::for_import`, collects explicit exports and binds captured environments. Use that same path. Compare behavior with an actual Kujo importer in both runtimes.
- Inspect `ModuleLoader::load_shared_module`, `collect_exported_symbol_names`, `bind_export_value_to_module_env`, src/interpreter/mod.rs (`call_user_function`, capability policy), src/interpreter/value.rs, src/runtime_limits.rs, tests/captured_scope_embedding_contracts.rs and tests/task_embedded_globals_contracts.rs. The callable API is crate-private. src/native_api.rs is offline builtin discovery. Neither is a ready-made Node binding.
- Read npm/README.md, npm/runtime/{package.json,index.js,index.d.ts,bin/kujo.js}, npm/platforms/*/package.json, npm/scripts and npm/test. The current CommonJS root resolves a CLI binary, and the bin script uses spawnSync. Keep both working unchanged, including when no addon is available. Preserve package.json access and existing error contracts.
- Follow [Node synchronous hooks](https://nodejs.org/api/module.html#moduleregisterhooksoptions) and [Node-API](https://nodejs.org/api/n-api.html). Verify the actual package engine floors on Node 22, 24 and 26. Keep the addon independent of V8 internals.

## Milestone 1 — Prove the Rust call boundary

Write failing fixture tests first. Add a narrow safe Rust embedding module in the library. Keep `#![forbid(unsafe_code)]`. Model a session with an immutable policy, source roots, loader, live callable handles and owned data values. Provide operations equivalent to inspect, instantiate and call by handle plus public name. Keep internal environments and arbitrary builtin dispatch private.

1. Accept an exact canonical entry file from the host. Kujo import names reject absolute paths. Factor the existing resolved-file load path so the host can supply a checked root and exact file without changing language lookup or resolving by stem. Test two directories with identical basenames, dotted filenames, spaces, Unicode and symlinks. Preserve relative and dotted dependencies, lockfile rules, cycle chains, 64 active initializers and the 1 MiB UTF-8 regular-file limit. Never chdir or edit process environment to resolve imports.
2. Inspect with the real lexer, parser and AST. Collect sorted explicit synchronous function declarations only. No regex, initializer execution or native calls during linking. Keep private helpers private. For v1 reject unsupported public declarations, duplicate names, reserved `default` and `then` (dynamic import thenable assimilation) with actionable diagnostics. Support valid names through safe export aliases. Verify the instantiated exports match inspected declarations. Bind both phases to the same checked source snapshot or reject changes before evaluation.
3. Evaluate once per canonical module per Node environment and policy. Share captures across exports and nested imports. Exercise arity, recursion, mutable state and recovery after a failed call. Reuse runtime errors and normal argument binding. Keep JS module identity stable until environment teardown. Reconcile the loader's source refresh with that rule without changing CLI refresh behavior. No hot reload.
4. Default to denied host effects with only the module reads necessary for approved source roots. Specify how the application root is selected, check canonical containment for entry and transitive dependencies, and keep ambient paths outside it disabled. Distinguish loading source from granting arbitrary file reads. Apply policy before initialization and during every call. Do not change trusted CLI defaults. Document trusted local code only. This is no sandbox.
5. Before loading in Node, ensure embedded code cannot terminate the host. In particular src/interpreter/native_functions/system.rs implements `exit` with `std::process::exit`. Return a typed embedding error even during nested initialization. Check process-wide operations, background execution and blocking I/O. Enforce existing limits and bound recursion and conversion. Document synchronous event-loop blocking and any limits that cannot preempt execution. Test exit in a disposable Node child with an explicit success marker after the error.

Gate this milestone on Rust tests using real modules, including a private helper, shared state, a failing initializer and a denied effect. Avoid a second language implementation or a new CLI command.

## Milestone 2 — Cross the Node boundary

Use a separate Rust cdylib crate depending on the local kujo library and a maintained Node-API binding such as napi-rs. Pin dependencies, review feature selection, licenses and lockfiles, and keep normal CLI builds independent of Node tooling. Use the lowest compatible stable Node-API level. Keep each environment's state local, with deterministic cleanup, no cross-worker JS handles and no locks held across JS callbacks. Reject reentrant calls. Handle pending JS exceptions and Rust failures without unwinding through FFI. Check the release panic profile. Test worker creation and teardown repeatedly.

Define one conversion contract for both directions, with fixtures at every boundary.

| JS input | Kujo | JS output |
| --- | --- | --- |
| null, boolean, well-formed string | Null, Bool, Str | same primitive |
| safe integral Number except negative zero | Int | Number if safe, otherwise BigInt |
| signed 64-bit BigInt | Int | same output rule as other Int values |
| other finite Number including negative zero, excluding unsafe integers | Float | finite Number |
| Buffer or Uint8Array | Bytes | copied Uint8Array |
| dense array, plain own string-keyed data record | Array, string-keyed dictionary | copied array, null-prototype record |

Reject undefined, nonfinite numbers, out-of-range integers, lossy strings, sparse arrays, accessors, symbols, cycles, opaque handles, secrets, functions as data, async results and unsupported variants. Never stringify arbitrary values or expose secret payloads. Avoid invoking getters or proxy traps during validation. Treat special keys like `__proto__` as data. Specify depth, element and byte budgets, account for repeated references, and test one below, at and above each limit. Cover optimized runtime representations of supported values.

Expose stable JS error codes for platform/version, resolution, parse, unsupported export, initialization, capability, arity, conversion, limits and runtime failures. Include phase, source location when known, export name and argument path where relevant. Preserve redaction and distinguish Node's own link errors. Verify an ordinary failure leaves subsequent calls usable.

## Milestone 3 — Make imports work

Add an opt-in ESM `./register` subpath, its declarations and packed files. Register synchronous `node:module` registerHooks once. Keep the root import side-effect free. Delegate unrelated specifiers, URLs, attributes and formats through the hook chain. Let Node resolve relative file URLs normally, validate exact local .kujo targets, and canonicalize identity using URL/path APIs. Reject unsupported schemes, query/hash variants and import attributes for Kujo. Do not claim extensionless lookup, CommonJS require, bundlers, browsers, Deno or Bun.

In load, obtain the checked export manifest and return a short-circuited ESM source string. Import the bridge by its own resolved module URL so resolution works outside the consumer's directory and with nested installs. Generate fixed local identifiers and correctly escaped string literals for aliases and opaque module IDs. Never paste Kujo source, raw paths or user identifiers into executable JS. Instantiate in module evaluation, then bind stable synchronous wrappers. Keep the binding registry private and shared between the hook and generated module in that environment. Handle failed links without retaining unbounded snapshots.

Test named, namespace and dynamic imports, missing/private exports, empty exports, repeated registration, failed linking without top-level effects, nested dependencies, canonical duplicates, workers, filenames containing quotes, unrelated JS/JSON modules and coexistence with another hook. Show a TypeScript consumer using explicit declarations for the fixture's named exports and a typecheck. Avoid promising automatic inference.

## Milestone 4 — Ship through the existing package layout

- Stage a matching `bin/kujo.node` beside the CLI in each exact-version optional package. Resolve from the allow-listed platform manifest, verify runtime and bridge versions before loading, and report missing, incompatible or corrupt addons with remediation. Never search PATH, download binaries, compile on install or silently fall back to spawning the CLI.
- Update platform file lists, neutral exports and files, npm/scripts/{pack-runtime,pack-platform,package-utils,release-dry-run,publish-cohort}.js as needed, provenance, checksums, notices, inventory tests and release assertions. Preserve the six-package cohort, no lifecycle scripts and optional-dependency omission diagnostics. Measure packed size increase.
- Trace .github/workflows/{release-binaries,npm-release-smoke,publish-npm-runtime,release-artifact-validation-matrix,release-published-artifact-smoke}.yml and supporting scripts. Stage and verify both artifacts from the same revision on macOS and glibc Linux x64/arm64 and Windows x64. Check dynamic dependencies on clean runners. Keep signing, provenance, version checks, publication order and dry-run safeguards. Do not publish during this task.
- Keep fake pack fixtures for manifest checks. Add a separate offline install test using real locally built tarballs with scripts disabled, no checkout resolution and no global Kujo. Run the demo and existing CLI/JS API smoke tests there. Prove ordinary calls stay in process, including when the CLI executable is unavailable after install. Exercise wrong versions and omitted optional dependencies separately.

## Completion evidence

Add a reproducible command for a clean local addon build, pack, installation and consumer test. Record exact commands and results. Run the new Rust and Node suites, the addon crate's own checks if outside the workspace, and the following repository gates.

```sh
cargo fmt --check
cargo check
cargo test
cargo run -- test --runtime vm
cargo run -- test --runtime dual
npm test --prefix npm
npm run pack:dry-run --prefix npm
```

Update README.md, npm and platform docs, examples, architecture, capability guidance, release checklist and CHANGELOG.md. Document unsupported cases, preload ordering, state lifetime, errors and blocking calls. Preserve CLI JSON and syntax. Run affected docs, parity, package and release gates. Measure cold import and repeated warm calls separately, checking initialization count and memory across repeated worker teardown. Report platform results individually, distinguishing configured CI from executed evidence.

Deliver the working code, tests, consumer demo, documentation and commit IDs. Report any unverified targets or blockers explicitly. The feature is complete only when the installed consumer imports and calls the real Kujo function, the old launcher still works, and the host survives the failure fixtures.
