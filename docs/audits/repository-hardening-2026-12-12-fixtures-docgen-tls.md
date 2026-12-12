# Kujo fixture, DocGen, and TLS hardening, December 12, 2026

## Repository and baseline

Kujo is a Rust scripting runtime, CLI and editor tool with multiple execution
engines and optional native libraries. This third pass continued the clean
`codex/runtime-hardening-20261212` worktree from
`8403a549c0bf839336af279538745f3f1276fe73`. It focused on the fixture harness,
DocGen output publication, and TLS startup. Verified implementation ends at
`0c21097d807839eda9ea947d915259c951f2d932`. Native search and lint work in
the other checkouts were outside the branch.

Baseline formatting and the locked default-feature library suite passed
1,456 tests with nine ignored. Direct baseline probes showed that a fixture
printing a matching golden and exiting 7 passed, and an attempted
`--update` to a directory also passed. A DocGen artifact directed through a
symbolic link overwrote the linked file. Static serve reported port 0
instead of its assigned port and produced an unbracketed IPv6 URL for a raw
IPv6 host. A PEM input over 4 MiB reached the static server parser. All four
existing runtime-error fixtures returned exit 4 in both runtime modes; the
new sibling status files record that established behavior.

## Findings and changes

| ID | Priority | Area | Evidence and correction |
| --- | --- | --- | --- |
| D12T-01 | P0 | Fixture exit handling | Golden comparisons ignored nonzero status when a child printed output. Match both text and exit code in every mode. The default is 0, and an intentional nonzero status is declared in a sibling `.exit` file. |
| D12T-02 | P0 | Fixture process ownership | The unbounded child output call could retain arbitrary output or wait indefinitely for a child or inherited pipe. Route fixtures through the existing process supervisor with a 120-second deadline and 1 MiB per stream. Timeout, cancellation, and truncation fail verification. |
| D12T-03 | P0 | Fixture reads | Failed UTF-8 and read operations became empty strings. Read regular files within explicit size bounds and fail when required input cannot be read. |
| D12T-04 | P0 | Snapshot publication | Snapshot update ignored write failures and could truncate an existing file before failure. Stage complete outputs and publish atomically, after verifying the runtime status. |
| D12T-05 | P1 | Fixture ordering | The harness inherited directory enumeration order and discarded failed entries. Collect discovery errors and sort by path before running. |
| D12T-06 | P0 | DocGen artifacts | Multiple generated outputs opened final paths directly and could overwrite linked files. Preflight enabled destinations, reject final symlinks, and stage each artifact beside its destination. |
| D12T-07 | P0 | Native TLS setup | Permission checks, PEM reads, fingerprinting, and OpenSSL installation reopened configured paths. Load each bounded regular file once, check permissions on the opened private-key handle, and install the parsed chain and key from the checked bytes. |
| D12T-08 | P1 | Static server TLS | Static serving loaded both configured files without regular-file or size limits. Apply a 4 MiB cap to each PEM input before creating the listener. |
| D12T-09 | P0 | Static listener address | Startup printed the requested host and port even after kernel port assignment. Report the bound socket address, with correct IPv6 formatting. |

## Compatibility and security

- The fixture runner retains VM-primary dual fallback, interpreter-specific
  stdout snapshots, ignore headers and summary fields. Validating an
  intentional runtime error requires a sibling status declaration.
  Fixture sources are limited to 1 MiB and goldens to 3 MiB.
- Snapshot and DocGen publication replace files individually. Existing
  Unix permissions are carried forward and existing open readers and
  hard links retain the prior inode. DocGen refuses recognized non-regular
  output destinations before publishing any artifact. It does not offer
  a transaction across the full output directory.
- TLS retains existing minimum-version and key-pair validation. Native
  permissions are checked on the same handle used to read the key.
  The existing CLI argument forms and JSON schemas remain compatible.
- No changes to dependency versions, environment variables or adjacent
  repositories were required.

## Audit coverage

| Phases | Evidence reviewed |
| --- | --- |
| 0–1 | Prior two reports, current branch and changes in other checkouts, locked Rust dependencies and feature flags, release CI, and baseline library and direct command probes. |
| 2–4 | Fixture parsing and capture, snapshot reads and writes, repeated format branches, regular-file checks, bounded PEM loading, and runtime supervision. |
| 5–6 | Existing workflow structured-output caps, the fixture diagnostic receipt, DocGen's AI task outputs, and the prior Agent Project context and replay limits. Tool registration, model tokens and replay behavior received no change. |
| 7–10 | Child exit and timeout paths, fallback and output integrity, generated output destinations, atomic file writes, native TLS permissions, and socket reporting. |
| 11–13 | Locked advisories and release checks, existing integration gates, generated artifact regression tests, fixture validation and TLS tests. |
| 14–16 | CLI, DocGen and builtin contracts. Retained existing snapshot inventories and experimental feature gates. |
| 17–18 | Implemented the nine findings and reran the local checks below. |

## Verification and performance

The following locked default-feature Cargo matrix passed on Intel macOS and
Rust 1.96.0. It reported 1,577 passing tests and nine ignored.

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast -j 2 \
  --lib --test cli_contracts --test cli_json_contracts \
  --test docgen_universal --test diagnostics_golden
```

- `kujo test --runtime vm`, `kujo test --runtime dual`, and
  `kujo test --runtime interpreter` each passed all 150 runnable fixtures
  with 11 configured skips. Dual completed on its primary VM path.
- Direct `kujo serve DIR --host HOST --port 0` probes for `127.0.0.1`, `::1`
  and `[::1]` verified a nonzero port, a valid URL and successful HTTP
  delivery. Direct startup with an oversized TLS certificate returned exit 4
  and the byte-limit diagnostic.
- `cargo fmt --all --check`, `git diff --check`, `cargo audit --no-fetch --deny warnings`,
  `bash .github/scripts/check-release-state.sh`, and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.
- Full release and non-macOS platform matrices were outside this receipt.
  Reproducible stale build caches were reclaimed to make space for testing.

A local timing comparison ran the development CLI on 24 synthetic fixtures
that each printed one integer. Both binaries matched all 24 snapshots.
There were five alternating measured pairs after a warm-up pair. Median
elapsed time was 510 ms (481–681 ms) before and 653 ms (627–695 ms) after.
This is a 143 ms median cost on the small workload. The process supervisor
adds capture, timeout and exit handling, and the observed timing ranges
overlap. No release-profile speed, RSS, model-token, or broad workload gain
is claimed.
