# Repository hardening, pass 6 — module loading and selective imports

## Repository and baseline

`kujolang/kujo`, branch `codex/runtime-hardening-20261212`, started at
`ab0c65ddc53a8742471d28921c27278ca5867fcf`. Verified implementation: `df2bea93bad3f7f4f1cd5f57c8d2fa65bdfeb939`. Work ran
in the isolated hardening worktree.

The previous five passes addressed CLI and package inputs, Workcell and
Agent Project state, formatting and editor positions, KV stores, fixture
and DocGen output, server TLS, native filesystem and archive operations,
and database lifecycle. This pass followed imports from parser output
through the compiler and both runtimes into module evaluation, cache
freshness, and Kennel lockfile discovery. It uses the existing std filesystem,
cap-std, TOML and stacker dependencies.

The starting executable passed 150 runnable fixtures in each of VM, dual,
and interpreter modes, with 11 configured skips. Formatting passed. A benign
self-rewriting module produced `[1, 222]` in both engines because one selective
import mixed exports from two source versions. The baseline benchmark's 1,000
sixteen-symbol imports from a 512-export module yielded the expected
`15000`.

## Findings and changes

| ID | Priority | Area | Finding and evidence | Action | Status |
|---|---|---|---|---|---|
| D12M-01 | P0 | Selective import | VM bytecode and interpreter dispatch loaded the module independently for every selected symbol. The two-engine probe mixed initial and replacement values in one statement. | Resolve once and retrieve all selected exports before binding any name. Test consecutive statements in both engines and multi-symbol callback imports under VM, interpreter and JIT. | Fixed |
| D12M-02 | P1 | Warm cache | A selected symbol cloned the whole evaluated module and export map before copying a single value. | Share the evaluated module and clone only requested values. Keep the public owned Rust APIs. Measure equal VM benchmark output. | Fixed |
| D12M-03 | P0 | Initializer recursion | The active stack detected cycles but had no ceiling for acyclic chains. It recursively evaluated nested initializers on the host stack. | Bound simultaneous initializers at 64, extend the existing stack-growth mechanism to module evaluation, and test boundary failure, cleanup and a valid retry. | Fixed |
| D12M-04 | P0 | Cache freshness | Size and modification time could hide replacement, and pre-open path stats did not identify the file actually read. | Check metadata on the opened source and again after reading. Include Unix identity and change time, or Windows creation time. Test Unix replacement at unchanged size and mtime. | Fixed |
| D12M-05 | P0 | Initializer return | A successful initializer that removed its source hit the mandatory path stat afterward, losing its exports. | Return completed exports and cache only a source with matching available metadata. Test a one-shot module that removes itself. | Fixed |
| D12M-06 | P0 | Resolution precedence | The existence predicate suppressed path I/O errors, allowing a lower-precedence module to hide an invalid higher-precedence candidate. | Distinguish absence from a path error. Keep expected fallback for missing candidates and report unexpected I/O errors. Test with an unresolvable local module path. | Fixed |
| D12M-07 | P1 | Kennel discovery | Multiple search starts in the same project decoded its lockfile repeatedly. Initializer entry also refreshed discovery for roots already present. | Visit each canonical project once per lookup refresh and reuse existing internal registrations. Keep explicit refresh via `add_search_path`. | Fixed |
| D12M-08 | P0 | Kennel consistency | Named lookup checked the first declared installation even if missing, while automatic discovery took the first viable duplicate. | Both paths select the first resolvable install in lockfile order. Cover an uninstalled entry followed by a valid one. | Fixed |
| D12M-09 | P1 | Loader lifecycle | Every cold module evaluation constructed throwaway loaders before and after transferring its active loader. | Move the active loader into the initializer and park it in the existing empty transfer placeholder. Verify one loader across a deep chain. | Fixed |

## Coverage and compatibility

| Checklist | Evidence |
|---|---|
| 0–1 | Reviewed the previous audits, the runtime and package source paths, import resolution and language contracts, the baseline fixtures, and the direct reproducer. |
| 2–4 | Inspected resolver calls, per-symbol copies, path stats, initializer state, stack growth, and repeated lockfile discovery. Measured the warm selective-import workload on the same binaries and input. |
| 5–6 | Imports feed local agent scripts and run without package fetching. Prompt schemas, agent handoff payloads, model token use, receipt sizes, and provider replay or retry behavior remain outside these runtime paths. Benchmark and test logs are stored outside the tracked tree. |
| 7–10 | Reviewed deterministic candidate order, invalid paths, source metadata, cache authority, runtime errors, symbol binding, and recursion. Capabilities still transfer with the active loader. |
| 11 | Existing locked dependencies and host filesystem APIs cover the changes. No Cargo manifest, lockfile or feature changes. |
| 12–14 | Added module and two-engine regressions. The existing test suite picks them up without timing assertions. Updated the language and security contracts and changelog. |
| 15–16 | Kept legacy dotted fallback order, explicit search refresh, owned Rust results and embedded standard-library fallback. No compatibility APIs or historical benchmark artifacts were removed. |
| 17–18 | Applied fixes and reran the verification gates below. |

Public Rust signatures, language syntax, CLI flags, formats, result schemas
and environment settings remain compatible. A failed multi-symbol import
binds none of its requested names. Long acyclic initialization chains now
need to fit the 64-initializer bound. Error handling also distinguishes an
unusable registered candidate from an absent one.

Cache freshness tracks an individual source using filesystem metadata.
Content hashing, transitive invalidation and hostile concurrent changes to
search-root directories were outside this pass. Host filesystem isolation
remains the boundary for the latter. No cross-repository changes are
required. No open P0 or P1 items were established in the scoped contracts.

## Performance

Three alternating pairs used the locked macOS debug-profile binaries, the VM
and the same source files. Each process completed 1,000 sixteen-symbol
imports from one 512-export module and printed exactly `15000`. Timings and
process peak RSS came from `/usr/bin/time -l`.

| Measurement | Before median | After median | Observed range |
|---|---:|---:|---|
| Elapsed time | 9.04 s | 0.56 s | Before 9.02–9.25 s, after 0.53–0.59 s |
| User plus system CPU time | 8.90 s | 0.54 s | Before 8.86–9.11 s, after 0.51–0.57 s |
| Peak RSS | 14.42 MiB | 14.57 MiB | Before 14.39–14.48 MiB, after 14.52–14.59 MiB |

The warm selective-import workload ran about 16 times faster on this host.
Each statement now resolves once and copies only its selected exports.
These results characterize the targeted workload. Cold startup, other module
mixes, cross-platform latency and token use were outside measurement.

## Verification

```sh
cargo fmt --all --check
git diff --check
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --lib \
  --test module_cache_source_state --test import_capability_policy \
  --test callback_module_cache -j 2
export RUSTC_WRAPPER="$EVIDENCE_DIR/rustc-with-ram-link.sh"
export KUJO_PASS6_LINKER="$EVIDENCE_DIR/link-on-ram.sh"
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --lib -j 1
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked \
  --test module_cache_source_state --test import_capability_policy \
  --test callback_module_cache -j 1
"$CARGO_TARGET_DIR/debug/kujo" test --runtime vm
"$CARGO_TARGET_DIR/debug/kujo" test --runtime dual
"$CARGO_TARGET_DIR/debug/kujo" test --runtime interpreter
```

The initial combined and library retries hit the host's storage limit at
link time. Successful retries ran serially. The local wrappers routed link
outputs to a temporary RAM volume and used the normal default-feature build,
assertions and runtime settings. The library suite passed
1,472 tests with 9 ignored. The module-cache, capability-policy and callback
cache integration suites passed 6 tests each. The callback suite exercised
VM, interpreter and JIT dispatch. VM, dual and interpreter each passed all
150 runnable fixtures with 11 configured skips. Dual used its VM path
throughout. Formatting and whitespace checks passed. The full Rust
integration and cross-platform build matrices were outside this local pass.

Detailed baseline, verification and timing logs are under
`.audit-evidence/hardening-round6-20261212/` in the original checkout.
