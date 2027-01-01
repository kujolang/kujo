# Runtime foundations and native utilities | 2027-01-01

## Repository and baseline

Kujo (`kujolang/kujo`), branch `codex/runtime-foundations-tiny`.
Starting revision `bbd3ccf3ccc97d319f19f1eed2ffd49db9b0bf94`.
Ending code revision `c4038d5fd23c08ef46800464fc27eb3aa3d8e064`.

Scope was the preceding runtime delivery since 08e991b2. It added four
standard modules wrapping 25 host builtins and brought the 17 Tiny Builds
workloads into the CLI via 14 new commands and three existing commands.
This review followed the public entry points into the Rust byte handlers,
per-interpreter resources and VM/interpreter fixtures. The standalone
compiler, unrelated language features and sibling projects were outside
the change scope.

The [baseline workflow](https://github.com/kujolang/kujo/actions/runs/53092192378)
passed on all five platforms and passed the separate Tiny Builds job.
The original local VM and dual runs each passed 150 runnable cases with
11 skips. No baseline suite failure was attributed to this change.
Targeted probes below exposed gaps in that coverage.

## Findings and changes

Confidence is high for each item. The first four include before/after
executable probes. The remaining evidence comes from control flow and
focused tests. The terminal failure path was inspected without injecting
an OS restoration failure.

| ID | Priority | Area | Finding and impact | Evidence | Action | Status |
|---|---|---|---|---|---|---|
| 1 | P0 | Option parsing | Shared long names could overwrite a file | `sort --output-delimiter=unused` exited 0 and wrote to unused. `wc --count` counted bytes | Match command and option together in tiny/mod.rs. Both now exit 2. Test preserves an existing file | Fixed |
| 2 | P0 | Sort | Floating point merged distinct integer keys | `sort -nu` kept one of 9007199254740993 and 9007199254740992 | Compare canonical sign, integer length, digits and trimmed fraction in tiny/order.rs. Both rows survive in order | Fixed |
| 3 | P0 | Spill | The temporary separator consumed input capacity | With -S1K, an unterminated 8 MiB row failed during reread | Count payload only in tiny/mod.rs. Reuse the last run when possible and buffer partial runs in tiny/order.rs. Test checks exact cap and one over | Fixed |
| 4 | P1 | Sorting cost | Two allocated normalized keys per comparison | Folded comparison traversed full rows even for early differences | Compare filtered iterators lazily in tiny/order.rs. Test folded dictionary and printable modes together | Fixed |
| 5 | P0 | Base64 | Later input could follow final padding across reads | Independently decoded chunks lost padding state | Preserve terminal padding state in tiny/inspect.rs. Test separated quartets and ignored newlines | Fixed |
| 6 | P0 | Follow | A zero-length window replayed history | Early return left the file at offset zero | Seek to EOF for zero windows in tiny/lines.rs. Test both byte and line positions without sleeps | Fixed |
| 7 | P0 | Processes | An accepted write could be dropped and wait could report success | Writer discarded write_all errors. Reader completion did not imply writer completion | Track pending writes and failures in host/child.rs. Wait checks both without locking across pipe I/O. Test a 4 MiB write to a child exiting without reading | Fixed |
| 8 | P0 | Watch | Changing working directory redirected subsequent polls | Watch stored the caller's relative path | Resolve once in host/tree.rs. Change directory between polls in the snapshot test | Fixed |
| 9 | P1 | Terminal | Raw-mode cleanup could fail silently | Drop discarded the only restoration result | Restore explicitly after key reads in host/terminal.rs and keep Drop as fallback. Existing PTY test checks normal restoration | Fixed |
| 10 | P0 | Xargs | An unterminated last token escaped the item cap. Smaller substitutions were overcharged | 262145 items emitted output. Empty -r accepted -n0. A fitting replacement was rejected | Centralize insertion, validate before reading and charge actual expanded argv in tiny/execute.rs. Test exact and oversized replacements | Fixed |

Utility tests live in `tests/tiny_cli.rs` and the follow unit test.
Host behavior runs through both engines in `tests/runtime_foundations.rs`.
Source paths above are relative to `src/` or `src/interpreter/native_functions/`.
The public limits and behavior are recorded in
[Runtime tools](../utilities/RUNTIME_TOOLS.md), the
[standard library](../STANDARD_LIBRARY.md) and the changelog.

## Performance and efficiency

Local macOS release probe using the utility modules with a minimal stdin/stdout
driver. It bypassed workflow discovery and the installed CLI wrapper.
Each row was a zero-padded five-digit value `(i * 997) % 40000` followed
by 12 copies of `-abcDEF` and LF for i from 0 through 39999.
Each process ran `sort -f` with piped input. The harness compared every
output byte with a lexically sorted reference. One warmup was excluded.

| Measure | Baseline | Ending code |
|---|---:|---:|
| Five timed runs, milliseconds | 2355.6, 2344.8, 2386.4, 2411.4, 2331.2 | 168.1, 184.1, 188.6, 188.0, 186.2 |
| Median wall time, milliseconds | 2355.6 | 186.2 |
| Verified output bytes | 3600000 | 3600000 |
| Probe executable bytes | 2570680 | 2575008 |
| Normalized key vectors per folded comparison | 2 | 0 |

These timings describe this workload only. Host load varied. Peak RSS,
build time and installed binary size were not measured. CI checks output
and boundary behavior instead of enforcing a noisy timing threshold.
No dependencies, Cargo features or lockfile entries changed. Streaming
comparisons and elimination of empty spill merges remove redundant work.

## Safety, compatibility and developer experience

- Existing capability checks still gate reads, writes, temporary files
  and child execution. The sentinel test protects unintended destinations.
  Explicit output still overwrites by design. Watches retain the trusted,
  stable tree contract. An absolute path cannot pin an inode.
- Queue accounting is synchronized with submission. Blocking writes stay
  outside the lock. Timeout, cancellation, backpressure and pipe bounds
  still apply. Successful writes cannot establish that a child consumed
  the data. The terminal guard remains active on early errors.
- No public signatures, file formats, machine schemas, configuration,
  environment variables or tool registrations changed. Scripts relying
  on unrelated option aliases now receive usage errors. Decimal prefix
  ordering uses -n. Exponent inputs should use -g. Consumers can now
  observe failed queued writes or terminal restores as runtime errors.
- Help stays short and points to the utility reference. Binary data stays
  on stdout and diagnostics on stderr. Catalog size remains 25 added
  builtins. These paths introduce no AI calls, retries, replay data or
  schema expansion. No additional agent prompts or duplicate context
  payloads are required. Token consumption was not benchmarked.
- The existing matrix runs the new integration tests. Full Linux tests
  also exercise the unit test. Increase a resource bound only alongside
  its documented limit and at-limit and over-limit fixtures.

## Cross-repository follow-ups and remaining work

No sibling changes required. No outstanding confirmed P0–P3 items in the
reviewed fixes. Evidence is limited for OS restoration faults and
performance on other datasets. Those limits preclude broader claims.
An additional runtime dependency or clock-based performance gate is
unwarranted.

## Verification receipt

Local checks passed with `cargo fmt --check` and
`git diff --check bbd3ccf3..HEAD`. Disk space limited the local build
to the isolated utility probe. Its temporary driver and inputs were
kept out of version control. Local probe commands from the worktree root
were as follows.

```sh
bash target/hardening/run.sh before
(cd target/hardening && node measure.cjs before)
bash target/hardening/run.sh final
(cd target/hardening && cargo test --offline --release -q && node measure.cjs final)
```

The probe build used `cargo build --offline --release -q`. Both runs
passed the output comparison. The baseline defects and corrected statuses
are recorded above. The final follow unit test and four direct xargs
boundary probes passed.

[Ending code workflow](https://github.com/kujolang/kujo/actions/runs/53096321965)
passed all six jobs. Linux x64 and arm64, macOS Intel and arm64, and
Windows x64 each passed the following command.

```sh
cargo test --locked --test runtime_foundations --test stdlib_reference_contract --test serious_scripting --test tiny_cli
```

Linux x64 passed the following additional commands with the nine pinned
sibling fixtures from `.github/workflows/runtime-foundations.yml`. VM
and dual each passed 150 runnable fixtures with 11 skips. The full test
run reported 3618 passes across test targets, excluding the earlier
targeted invocation.

```sh
cargo fmt --check
cargo check --locked
cargo run --locked -- test --runtime vm
cargo run --locked -- test --runtime dual
cargo test --locked --no-fail-fast
```

The separate Linux Tiny Builds job passed both checks.

```sh
bash benchmarks/tiny-builds/check-builds.sh
node benchmarks/tiny-builds/verify-results.mjs
```

The [tool artifact guard](https://github.com/kujolang/kujo/actions/runs/53096321978)
also passed. This receipt covers the ending code revision. The subsequent
report commit changes only this Markdown file.
