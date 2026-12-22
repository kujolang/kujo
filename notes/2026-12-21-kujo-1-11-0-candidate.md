# Kujo 1.11.0 candidate review

Candidate `82c79a67849d8b8c1ddf6998df3a64dea2c7aadc` includes native
file discovery, experimental search, pool controls and VM and opt-in native
runtime changes. These additions warrant a minor release. The release scope
excludes unmerged local branches and the three dirty search files in the
primary checkout. Stable remains 1.10.0 until publication.

- [Rehearsal 50922969262](https://github.com/kujolang/kujo/actions/runs/50922969262)
  passed the dependency audit, full release gate with socket and benchmark
  checks, RAG fixture, source packaging, five native builds and npm packing.
  Both publication jobs were skipped by design.
- [Initial rehearsal](https://github.com/kujolang/kujo/actions/runs/50917924959)
  exposed invalid legacy benchmark inputs. The gate now runs two checked
  fixtures and the four working top-level examples. All six passed on VM
  and interpreter locally. JIT did not support these inputs. This provides
  no performance or JIT qualification. The old bench_fib30 example still
  reports stack underflow on VM and immutable assignment on interpreter.
- Local checks passed with `bash scripts/release_candidate_gate.sh --roadmap-only`,
  `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo audit --deny warnings`, `cargo deny check` (0.22.3, duplicate
  dependency warnings), `bash .github/scripts/check-release-state.sh`,
  `bash .github/scripts/check-contract-version-sync.sh`, `bash tests/install_release_manifest.sh`,
  `KUJO_RELEASE_TAG=v1.11.0 bash .github/scripts/check-tag-version.sh`
  and VS Code extension `npm ci && npm run check`. The 13 focused Cargo tests
  passed across release_candidate_identity, readme_contracts, release_packaging_contract,
  docs_policy_consistency_contract, architecture_docs_contract and
  v1_maturity_boundary_alignment_contract. The local full test build was
  stopped for disk space. Use the hosted full run for suite results.
- The macOS x64 rehearsal archive passed `shasum -a 256 -c`. Its binary
  matched the npm platform binary installed with scripts disabled. Both
  reported `kujo 1.11.0`. No crate publication is planned.
