# Kujo hardening follow-up for input boundaries and ordering

## Repository and baseline

Kujo is a Rust scripting runtime with a bytecode VM, interpreter, editor tooling,
DocGen, and local agent workflow primitives. This pass started on `main` at
`06a5106d10a55588f8e6a73fb81332a48b3aa3b4`, following the earlier runtime I/O
audit. The verified implementation ended at `7be96c2f5e1d4861fffbfd93f4163349f1d732a8`.
Relevant dependencies are cap-std, Tokio, Serde JSON, the CSV reader, and
TOML package metadata.

The locked default-feature library baseline passed 1,403 tests, with nine
ignored. An ordinary mixed array came back in the wrong order, and positional
CSV containing a UTF-8 signature before a quoted field returned a quoting
error. Both checks ran on the baseline CLI before edits. The locked advisory
audit covered 625 crates.

## Findings

| ID | Priority | Finding and evidence | Action and status |
| --- | --- | --- | --- |
| IB-01 | P0 | `read_file`, `read_file_sync`, `read_file_async`, `read_file_lossy`, `read_binary_file`, and `read_lines` probed size by pathname, then read a separately opened input to completion. | Use the shared regular-file reader with an 8 MiB byte budget. Keep strict and lossy decoding and async promise errors. Test the exact limit, every entry point on a larger file, and non-regular input. Fixed. |
| IB-02 | P0 | A replay cassette was read into memory before validation without a file size limit. Recording used unlimited serialization into a staging file. | Read and serialize up to 64 MiB. An oversized replay file is a read error. An oversized record fails before publication. Test the cassette read error and the shared writer's exact boundary. Fixed. |
| IB-03 | P1 | `kujo mcp make` checked candidate Kennel manifest paths and then read the selected file to completion. | Verify canonical package identity using a regular UTF-8 manifest up to 8 MiB. Test discovery with an ordinary manifest and with an oversized one. Fixed. |
| IB-04 | P1 | DocGen local-anchor checking read each target completely. Unreadable targets were reported as missing anchors without a reason. | Apply an 8 MiB regular UTF-8 file limit and cache the validation result, including failures. Preserve the failure gate and include the reason in its diagnostic. Test repeated anchor lookups and oversized targets. Fixed. |
| IB-05 | P0 | The native `sort` comparator treated unrelated types and NaN as equal to numbers while ordering the numbers themselves. The comparison was inconsistent. | Define stable groups with numbers first, NaN last among numbers, strings next, and other values in input order. Test precision past 2⁵³, infinity, NaN, and mixed values. Fixed. |
| IB-06 | P0 | CSV prevalidation considered the leading UTF-8 signature part of a plain field. The CSV reader already interprets it as encoding metadata. | Align both passes and preserve quote-error offsets in the original input. Test a signature followed by a quoted field and one followed by invalid quoting. Fixed. |

## Audit coverage

| Phases | Evidence and decisions |
| --- | --- |
| 0–1 | Read the repository guide, prior audit, dependency configuration, runtime contracts, and CI entry points. Ran the library baseline and two CLI checks. |
| 2–4 | Inspected whole-file readers, async work scheduling, CSV row validation, collection comparisons, DocGen anchor caching, and staged cassette writes. Reused the shared bounded reader and writer. |
| 5–6 | Reviewed the AI request hash, token estimator, replay branching, workflow output limits, and MCP package lookup. Retained existing tool registration and result schemas. Strict replay still returns before network use. |
| 7–8 | Inspected size checks, opened handles, archive and filesystem capability documentation, and cassette publication. Changes guard local file and cache inputs. |
| 9–10 | Checked catalog discovery, stable sorting, header ordering, atomic cassette replacement, promise delivery, and error shapes. The same comparator handles both runtime entry points. |
| 11–13 | Ran the locked RustSec audit and added regression cases to the normal Rust suite. Existing CI accepts these checks without new timing gates. |
| 14–16 | Updated the affected references and changelog. Retained the cassette schema, module lookup precedence, CSV library, published APIs, and compatibility aliases. |
| 17–18 | Implemented all six findings and ran the checks below. |

## Compatibility and resource impact

The filesystem readers keep their existing 8 MiB limit and now enforce it
during the read. These functions accept regular files, including symlinks to
regular files. Use the streaming APIs where content can exceed the whole-file
limit. Recordings and replay fixtures must fit the 64 MiB JSON limit. The
cassette version, request hashes, archive format, environment variables and
configuration keys retain their existing definitions.

Mixed-array ordering now has an explicit contract. Numeric-only and string-only
sorts preserve existing useful ordering, and CSV result shapes are unchanged.
The local-anchor diagnostic keeps the same finding category and gate behavior.
No schema or dependency version changed. No throughput, RSS, or token
reductions were measured. Byte limits describe the amount of input accepted
and the maximum cassette file published.

Reviewed Email and SSG sorting call sites use strings for representative
directory listing, key, and search-index workflows. This pass did not require
changes in those repositories.

## Verification

On Intel macOS with Rust 1.96.0, the baseline used the command below with
only `--lib -j 3` after `--locked`. The final pass ran:

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --bin kujo --test ai_replay_hermeticity_contract \
  --test mcp_make_contracts --test native_representation_matrix \
  --test native_representation_parity --test cli_json_contracts \
  --test docgen_universal --test docs_examples -j 3
```

- 1,409 library tests, 1,453 binary tests, and 126 integration checks passed.
  Eighteen unit cases were ignored by suite configuration.
- `target/debug/kujo test --runtime vm` and `target/debug/kujo test --runtime dual`
  each passed all 150 runnable fixtures. Eleven configured fixtures were skipped in each run.
- `target/debug/kujo run` and `target/debug/kujo run --interpreter` produced
  byte-identical output for the mixed-sort and CSV signature checks. The input
  was a mixed array `[3,"item",1,2]` and a CSV string beginning with U+FEFF
  before the quoted field `"first"`.
- `cargo fmt --all --check`, `git diff --check`, `cargo audit --deny warnings`,
  `bash .github/scripts/check-release-state.sh`, and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.

## Remaining work

- **P0 and P1:** No unresolved findings from this pass.
- **P2 verification:** Full platform, release-profile, and Clippy matrices remain outside the local receipt.
- **Needs more evidence:** Measure large, legitimate SSG source workloads before changing that separate read pipeline or adopting an aggregate file budget.
