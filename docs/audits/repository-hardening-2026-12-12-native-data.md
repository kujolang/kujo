# Repository hardening, pass 4 — native writes and archive input

## Repository and baseline

`kujolang/kujo`, branch `codex/runtime-hardening-20261212`, started at
`d086238d8b898c631eb6c53a0bb8df1862d64943`. Verified implementation:
`edf85304da44acd7d91c4b6453a3771748f841cb`. Work ran in an isolated checkout, preserving the native
search checkout and its local edits.

The first three passes addressed CLI startup and metadata, Agent Project and
Workcell state, formatting and LSP, KV stores, fixture supervision, DocGen,
and TLS. This pass followed shared VM and interpreter dispatch into filesystem
helpers, bounded web data, ZIP creation, and async batch writes. The relevant
dependencies are Rust's filesystem APIs, cap-std, same-file, fs2, tempfile,
zip, Tokio, and serde_json.

Baseline `cargo fmt --all --check` and the locked default-feature library suite
passed with 1,458 tests and 9 ignored. CLI probes showed that a same-path copy
returned `true` and erased the source, an over-limit JSONL create published
9 bytes before failing, and bare relative JSON and sort outputs succeeded.
An initial ZIP run verified the extracted contents.

## Findings and changes

| ID | Priority | Area | Finding and evidence | Action | Status |
|---|---|---|---|---|---|
| D12N-01 | P0 | Native copy | The copy truncated its own source when the paths referred to one file. The CLI probe left a 9-byte source at zero bytes. | Compare open file handles before truncating. Test same path, hard link, Unix symlink, and a distinct destination. | Fixed |
| D12N-02 | P0 | JSONL write | Serialization and output bounds could fail after the final file was created and bytes were buffered for it. | Serialize bounded batches to private staging and publish new destinations without replacement. Test budget and conversion failures. | Fixed |
| D12N-03 | P0 | JSONL append | Two writers could sample the same length and both spend the remaining budget. | Hold an exclusive file lock across the final length check and streamed append. A two-thread test spends the remaining budget once. | Fixed |
| D12N-04 | P0 | JSONL append | Appending after an unterminated record joined two JSON values. | Insert a newline when needed and count it toward the byte limit. Test failure under the required limit and success at the exact limit. | Fixed |
| D12N-05 | P0 | Async batch | Repeated paths could be truncated and written simultaneously. | Use input order when a normalized path repeats. Test output and ordered results in a batch with repeated and distinct paths. | Fixed |
| D12N-06 | P1 | Async batch | The handler copied every requested write's string contents. | Retain the existing shared strings through scheduling. | Fixed |
| D12N-07 | P1 | ZIP writer | Adding a file allocated a buffer proportional to its length and accepted nonregular inputs. | Open regular input once and stream its opening length. A truncated input errors and discards its incomplete entry when the writer can recover. Verify extracted contents. | Fixed |
| D12N-08 | P0 | ZIP recursion | Directory traversal followed links with no ancestor cycle check or depth limit. | Reject ancestor cycles, cap directory descent at 128 levels, and cover a local directory symlink cycle. | Fixed |
| D12N-09 | P0 | ZIP writer | The output archive could also appear among its inputs. | Compare the opened source against the output identity. Test a hard-link alias and verify the rejected entry stays out of the archive. | Fixed |
| D12N-10 | P0 | ZIP output | Archive creation opened a named-pipe destination in blocking mode before establishing its type. | Open output without truncation or blocking, validate the type, then initialize the regular file. Test rejection of a pipe without a reader. | Fixed |

## Coverage and constraints

| Checklist | Evidence |
|---|---|
| 0–1 | Prior reports, native dispatch and capability inventory, locked dependencies, baseline library and format checks, and CLI probes. |
| 2–4 | Reused regular-file opens, handle identity, locks, and shared ownership. Inspected ZIP buffering, sort merge fan-in, JSONL staging and async in-flight limits. |
| 5–6 | Native results stay compact. The changed paths do not emit prompts, retry model requests, or register new tools. Timing logs stay outside runtime output. |
| 7–10 | Checked regular-file inputs, write ordering, publication, concurrent byte limits, failure cleanup, symlink behavior, and capability mappings. |
| 11 | Existing dependencies support the changes. The manifest, lockfile, and runtime features required no edits. |
| 12–14 | Added behavioral regression tests. Updated the standard library, security posture, and changelog. Default test CI picks up the new tests. |
| 15–16 | Preserved builtin names, result types, compatibility APIs and generated artifacts. Documented filesystem requirements where callers look them up. |
| 17–18 | Implemented the fixes above and ran the gates below. |

Existing append destinations need OS read and write access so the writer can
inspect the record boundary. Append locking coordinates Kujo writers. Readers
can see an in-progress append and process exit can interrupt it. Distinct
copies still overwrite in place. Keep an open ZIP archive at its creation
path. For async batches use one spelling per destination when links or
filesystem case aliases are involved.

The public signatures, result shapes, configuration, and environment variables
are unchanged. No cross-repository changes are required. AI provider replay,
external search and release packaging were outside this pass. Platform-specific
behavior beyond the host test matrix remains subject to release CI.

## Measured write behavior

Three alternating before/after pairs used local macOS `/usr/bin/time -l`,
the locked debug-profile binaries, and VM execution. Each ZIP run wrote
and extracted one 24 MiB file and checked the full payload byte for byte.
Each JSONL run appended 250 one-record batches and checked the complete
final output byte for byte.

| Workload | Before median | After median | Observed range |
|---|---:|---:|---|
| ZIP peak process RSS | 36.26 MiB | 12.42 MiB | Before 36.18–36.28 MiB, after 12.39–12.46 MiB |
| ZIP elapsed time | 0.39 s | 0.38 s | Before 0.38–0.65 s, after 0.38–0.39 s |
| JSONL append elapsed time | 0.12 s | 0.33 s | Before 0.10–0.12 s, after 0.33–0.34 s |

ZIP peak RSS dropped about 66% for this workload. The ZIP timings do not
establish a latency improvement. Staging and locking added about 0.21 seconds
across 250 small appends, or about 0.84 ms per append on this host.
No cross-platform benchmarks or token measurements were collected.

## Verification

```sh
cargo fmt --all --check
git diff --check
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --lib -j 1
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked \
  --test zip_migration_compatibility --test native_api_security_boundaries -j 1
kujo test --runtime vm
kujo test --runtime dual
kujo test --runtime interpreter
```

Formatting and whitespace checks passed. The default-feature library suite
passed 1,465 tests with 9 ignored. The native API boundary suite passed
94 tests and ZIP compatibility passed 3. VM, dual, and interpreter each passed
all 150 runnable fixtures with 11 configured skips. Dual used its VM path
throughout. Both paired benchmarks verified equivalent useful output.

The initial broader Rust run hit the host storage limit. It was narrowed to
the library and directly relevant integration targets in an isolated Cargo
target directory. The full integration matrix and cross-platform builds
remain unverified for this pass. No cross-repository follow-ups or other
open findings were identified within the documented contracts.

Full local logs and the paired benchmark harness are in the ignored
`.audit-evidence/hardening-round4-20261212/` directory of the original checkout.
