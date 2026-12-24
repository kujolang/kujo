# Utility merge checks

**Repository** kujolang/kujo, branch `codex/utility-megaprompt`.
Reviewed from `574e5096` through `51b79698`. Scope is the experimental
utility integration and its merge checks. The [PR](https://github.com/kujolang/kujo/pull/34)
records the platform jobs and final CI outcome.

## Findings and changes

| ID | Priority | Area | Finding and evidence | Action | Status |
|---|---|---|---|---|---|
| U1 | P0 | Windows CLI | Only Unix supplies inode identity in records.rs. The module rejected even a single file with -b, contradicting first_run. | In modules/du.kujo, read the apparent size of a non-directory without an identity only for a single operand or explicit link counting. | Fixed |
| U2 | P1 | Portability | The embedded cancellation fixture used allocated sizes. CI ran search tests without utility_cli. | Exercise cancellation with explicit apparent sizes and link counting. Include utility_cli in all three native-search jobs. | Added |
| U3 | P1 | Release checks | The unsafe and TODO inventories referenced the old runtime entry signature and source positions. | Regenerate the Markdown and CSV files. Their digests matched independent Rig output. | Updated |
| U4 | P1 | Linux lint | Clippy rejected four u64-to-u64 casts in disk.rs. | Pass the stat fields directly to the existing hard-link set. | Fixed |

## Compatibility and boundaries

The new outcome is limited to apparent file sizes without Unix metadata.
No synthetic identity, fallback allocation estimate, directory recursion
or implicit multiple-operand deduplication is used on that path. The same
filesystem-read check precedes metadata access. Test coverage includes
denied reads, bytes and count in event mode, explicit repeated operands,
and non-Unix rejection of unsupported modes. The CLI status and event
schemas, library signatures, output formats, configuration and environment
variables are unchanged. See [utility limits](../utilities/README.md).

The review covered dispatch, error handling, output, hard-link accounting,
resource limits and cancellation. No new traversal, cache, worker, dependency,
subprocess or remote service is needed. No prompt, tool registration, model
retry, replay or handoff behavior changed. Agent documentation remains in
the linked utility guide. No obsolete public interface was removed. Broader
language changes, third-party services and unrelated repository cleanup were
outside the scope of this pass. No cross-repository action is required.

## Verification on Rig

A Linux default-feature container used two build jobs, disabled incremental
compilation, system OpenSSL and zero debug info. The baseline at 574e5096
passed all 13 utility tests. On 93ccda0b the first group passed 164 tests
and the second passed 273. The original Clippy failure was isolated to U4.

```sh
cargo test --locked --test utility_cli
cargo fmt --check
cargo test --locked --no-fail-fast --test utility_cli --test find_contracts \
  --test search_cli_contracts --test search_native_contracts \
  --test stdlib_reference_contract --test stdlib_reference_policy_contract \
  --test readme_contracts --test diagnostics_golden --test cli_contracts --test cli_json_contracts
cargo test --locked --no-fail-fast --test vm_interpreter_parity_surfaces \
  --test native_representation_matrix --test native_representation_parity \
  --test token_estimation_release_contract --test native_api_security_boundaries \
  --test package_module_workflow_integration --test docs_examples
cargo clippy --locked --keep-going --all-targets --all-features -- -D warnings
```

The [36-case comparison](../../benchmarks/utility-comparison/README.md)
measured optimized Linux builds before this pass. The Windows change does
not change those execution paths. No new runtime, size, memory or token
claims follow from these checks. Full Windows allocation and traversal
remain unsupported pending a reliable native identity and allocation API.

At 51b79698, Rig passed formatting and the all-target Clippy command
above. The first group reran with `--test generated_artifact_freshness_contract`
appended and passed 167 tests. All five changed files matched the local
candidate by SHA-256. The default debug binary passed all 150 runnable
fixtures in each mode, with 11 skipped by policy and no interpreter fallback
in dual mode.

```sh
target/debug/kujo test --runtime vm
target/debug/kujo test --runtime dual
```

## Search benchmark dependency

PR run 51500373171 stopped before timing on Linux x64 because the pinned
bgrep 0.1.7 URL returned HTTP 404. For new runs the search jobs and joint
script pin bgrep 0.1.9 from the [vendor manifest](https://anoma.ly/release/bgrep/cli/stable.json).
The downloaded Linux x64 archive matched the manifest SHA-256 and contained
the expected bgrep executable. Historical search and utility results retain
their original versions.
