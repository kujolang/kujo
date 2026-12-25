# Kujo runtime and formatter performance hardening, 2026-12-09

## Repository and baseline

Kujo provides a Rust bytecode VM and interpreter, a CLI and language server,
and deterministic data and AI primitives. Local `main` originally pointed to
`34dd11e5c4fa5ffb9893262d165f172b068a4b0f`. It fast-forwarded to
`1031b668a0c78d10b4f08c4177f60349dead470b` before the audit baseline.
The verified implementation ends at
`de2c9ec61e589d9e24f9cb9ae8a9c1269e408fb0`.

The full-feature test and release-build attempts on the baseline checkout
stopped while Cargo unpacked `azul-layout` because the host volume was full.
The paired builds use Cargo's locked network-enabled profile and system
OpenSSL on a temporary volume. Relevant existing dependencies include regex
for formatting and schema patterns, serde JSON for transport and fixtures,
and the VM's specialized integer and fixed-dictionary representations.

## Findings and changes

| ID | Priority | Area | Evidence | Action and coverage | Status |
| --- | --- | --- | --- | --- | --- |
| D9-01 | P1 | Formatter scalability | A wide line was copied and rescanned once for each quoted string, comment, and operator placeholder. File formatting also copied line, indent, and join buffers. | Borrow source lines and protected spans, write into one document buffer, and restore generated fragments in one scan per kind. Shield literal private-use characters that can otherwise collide with generated placeholders. Exercise Unicode quotes, escaped quotes, comments, CRLF, and operator order. | Fixed |
| D9-02 | P1 | Unicode indexing | The VM and interpreter cached scalar counts but repeatedly scanned from the beginning for late character positions and slices. | Use sparse byte checkpoints after enough prefix scans to pay for indexing. Keep at most 64 entries per thread and 256 offsets per entry. Keep weak references so metadata neither retains text nor survives mutation. Exercise negative indices, float index coercion, combining marks, slice clamping, cache eviction, and mutation. | Fixed |
| D9-03 | P1 | Runtime dictionary equality | Equality cloned both dictionaries and scanned the right-hand keys once for each left-hand key. | Compare native hash or dense representations directly. Index large mixed-representation comparisons by first right-hand match. Retain exact integer/null semantics and the existing behavior for fixed dictionaries constructed through the Rust API with duplicate keys. | Fixed |
| D9-04 | P1 | Schema array validation | Every visited item copied and sorted schema keywords, allocated a singleton type list, and built a fresh pointer path. | Scan borrowed keywords, sort only when validation order needs it, and reuse the per-array path buffer. Return the original lexical error if a reference reaches an unsupported keyword within annotation data. Exercise nested array paths and type-list errors. | Fixed |
| D9-05 | P1 | Schema structural constants | Exact JSON comparison performed a linear right-hand lookup for every key in a wide fixed-layout object. | Build one borrowed index per wide comparison. Traverse with the existing lexical order and retain first-match and exact numeric behavior. Exercise reversed storage order and cross-type numbers. | Fixed |
| D9-06 | P1 | Token estimation memory | Counting message tokens staged a borrowed view of the entire history before costing messages. | Cost one message at a time and retain an estimation error while checking remaining message shapes. Exercise a late malformed message following earlier text above the length limit. | Fixed |

## Performance and allocations

For the original measurements use the driver at `8cf4158f`. For the current
driver add the [single-thread counter flag](../../benchmarks/langarena/probes/ALLOCATION_COUNTERS.md)
to the command below. Keep the driver constant across both builds.

Use the [paired driver](evidence/kujo-runtime-performance-2026-12-09.rs).
It times public Rust entry points for the formatter, runtime value equality,
and native operations. Fixture creation, runtime startup, and result digest
calculation are outside the timed section. Allocation counts include allocation
and reallocation requests. They do not measure live heap or peak RSS.

Five pairs ran in alternating order on Intel macOS 26.6.2 (Core i7-9750H,
Rust 1.96.0). The two libraries used the same unoptimized Cargo dev profile
with debug information and incremental compilation disabled. Each sample
ran in a fresh process. Outputs matched by digest across all ten samples
per workload. See the [raw samples](evidence/kujo-runtime-performance-2026-12-09.json).

| Workload | Baseline ms (range) | Candidate ms (range) | Median allocation requests |
| --- | ---: | ---: | ---: |
| Format 6,000 lines | 319.04 (314.80–335.66) | 179.06 (175.32–195.22) | 264,026 → 32,014 |
| Format one line with 1,500 quoted fields and 3,000 operators | 844.91 (840.88–876.82) | 35.75 (35.66–37.07) | 31,971 → 46 |
| Validate 15,000 three-field records | 665.83 (654.93–675.95) | 503.32 (501.32–518.40) | 554,907 → 194,896 |
| Compare an 8,000-key fixed schema constant | 750.08 (742.91–752.79) | 24.45 (22.91–26.32) | 8,027 → 25 |
| Compare two 8,000-key dictionaries | 969.89 (935.98–978.12) | 4.72 (4.33–6.33) | 16,002 → 0 |
| Compare an 8,000-key dictionary and fixed dictionary | 774.02 (759.05–1,065.44) | 20.00 (18.61–22.26) | 16,002 → 16,003 |
| Estimate tokens for 80,000 messages | 229.15 (224.98–233.75) | 210.33 (207.17–212.05) | 20 → 4 |
| Read 8,000 late Unicode scalars and short slices | 42,560.48 (40,933.94–43,735.54) | 211.81 (198.56–221.39) | 80,002 → 72,003 |
| Read 8,000 late ASCII scalars and short slices | 77.37 (76.73–79.73) | 79.60 (77.73–81.12) | 72,002 → 72,002 |
| Read once from each of 64 long Unicode strings | 158.57 (158.38–159.54) | 160.46 (160.21–160.70) | 139 → 139 |

The wide formatter requested 0.77 MB of allocations and reallocations, down
from 460.74 MB. The token estimator requested 86 bytes, down from 14.68 MB.
Indexing the fixed schema constant and the mixed dictionary adds temporary
index storage. Those workloads requested 1.06 MB and 3.10 MB, respectively,
up from 0.71 MB and 2.69 MB. The ASCII and one-read Unicode controls used the
same number of allocation requests. Their candidate medians were 2.9% and
1.2% higher, respectively, on this host.

For each pinned revision, build `cargo build --locked --offline --no-default-features
--features runtime-network --lib` with `OPENSSL_NO_VENDOR=1`,
`CARGO_INCREMENTAL=0`, and `CARGO_PROFILE_DEV_DEBUG=0`. Link the same driver
against each build from its Cargo target directory.

```sh
rustc --edition=2021 -C opt-level=2 \
  -L "dependency=$kujo_target/debug/deps" \
  -L "native=$(pkg-config --variable=libdir openssl)" \
  --extern "kujo=$kujo_target/debug/libkujo.rlib" "$driver" -o "$probe"
```

## Compatibility and trust boundaries

The changes keep public APIs, CLI flags, exit codes and JSON schemas, file
formats, configuration keys, and environment variables compatible. The
formatter preserves line structure and avoids line wrapping. Literal
private-use characters survive formatting even when their spelling coincides
with a generated placeholder. Runtime indexing still counts
Unicode scalars. Equality preserves right-hand first-match order across
dictionary representations. Schema traversal, diagnostic limits, exact-number
comparisons, and token estimates keep their existing contracts.

The changed paths make no filesystem, process, or network requests.
Validation retains its schema and instance checks, local-reference policy,
and node and diagnostic budgets. The runtime cache holds byte offsets and weak
references. No new dependency or cross-repository changes are required.

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Established the clean upstream base, locked Cargo features, CLI and language contracts, release jobs, and historical performance evidence. Ran the available baseline checks and targeted probes. |
| 2–4 | Traced the normal formatter routes through the CLI and LSP, VM and interpreter string dispatch, runtime map representations, JSON Schema recursion, and token estimation. Inspected allocations, repeated scans, lookup scaling, temporary buffers, and cache lifetime. |
| 5–6 | Reviewed tool-loop request templates, shared conversation history, step bounds, replay paths, diagnostics budgets, LSP framing, and generated tool schemas. Optimized local token-estimation memory. Provider-facing token counts, retries, handoff payloads, and output formats were outside the optimization scope. |
| 7–9 | Checked formatter edge input and indentation, duplicate dictionary keys, schema traversal and malformed inputs, and token error precedence. Reviewed the existing subprocess, module path, and HTTP framing boundaries. No authorization or transport changes were in scope. |
| 10–11 | Checked the runtime and tooling interfaces and locked dependency audit. The optimization introduced no dependency edges. |
| 12–13 | Added behavioral checks and VM/interpreter parity cases to existing suites. Paired timings and allocation measurements are diagnostic. Existing CI runs contract tests independently of host timing. |
| 14–16 | Updated the changelog and language and standard-library contracts. Removed only redundant work on the measured paths. Retained experimental tooling, compatibility modes, release artifacts, and historical benchmark evidence. |
| 17–18 | Applied and verified the changes with the layered checks and paired measurements below. |

## Remaining work

The default-feature build and platform matrix require a host with sufficient
build space. This pass does not establish release-profile, peak-memory, binary
size, or provider-token measurements.

## Verification receipt

- `cargo test --locked` and `cargo build --locked --release` on the baseline
  stopped at the full host disk during dependency extraction. A separate
  network-feature baseline test build was interrupted by a host restart.
- `OPENSSL_NO_VENDOR=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test
  --locked --offline --no-default-features --features runtime-network
  --no-fail-fast --lib --test vm_interpreter_parity_surfaces
  --test schema_vector_hardening_contracts --test serialization_schema_hardening
  --test token_estimation_release_contract --test lsp_conformance_harness
  --test cli_json_contracts` passed 1,212 unit tests and 167 integration tests,
  with two ignored unit tests.
- Compiled both formatter versions together with Rust 1.96.0 and the locked
  regex crate. Their output matched for 557 tracked Kujo files and 2,000
  generated edit buffers with both import-sort settings. The deliberate
  private-use collision correction passed a separate assertion.
- `cargo fmt --check`, `rustfmt --edition 2021 --check` for the paired driver,
  `git diff --check`, `cargo metadata --locked --offline --format-version 1
  --no-deps`, and `cargo audit --no-fetch --deny warnings` passed.
- `bash .github/scripts/check-contract-version-sync.sh`,
  `bash .github/scripts/check-release-state.sh`, and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
