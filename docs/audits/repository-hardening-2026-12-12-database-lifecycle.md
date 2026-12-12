# Repository hardening, pass 5 — database leases and query results

## Repository and baseline

`kujolang/kujo`, branch `codex/runtime-hardening-20261212`, started at
`7353ced8ed13df7e6a0c9ccdd903a3da0fe12f34`. Verified implementation:
`c243d98473610b414397a086764c6a38dbd530c9`. Work ran in the isolated hardening worktree.

The previous four passes covered CLI and package inputs, Workcell and Agent
Project state, formatting and editor positions, KV stores, fixture and DocGen
output, HTTPS server TLS, and native filesystem batches and archives. This
pass followed VM and interpreter calls into shared database dispatch, lease
accounting, provider reset and TLS setup, and result conversion. The existing
dependencies are rusqlite, postgres, mysql_async and OpenSSL.

Formatting and the preserved fourth-pass default-feature library executable
passed at the starting commit with 1,465 tests and 9 ignored. A direct SQLite
VM probe observed a returned borrower's uncommitted row and a pool still
reporting one occupied slot after its last lease alias was dropped. A baseline
32 MiB SQLite BLOB query returned the documented `"[blob]"` placeholder.

## Findings

| ID | Priority | Area | Finding and evidence | Action | Status |
|---|---|---|---|---|---|
| D12D-01 | P0 | Lease capacity | Dropping the final connection alias freed the DB handle but left its slot checked out. The VM probe retained one slot in use. | Observe final handle drop after disposing of the native connection, release the slot and notify waiters. Test retained and dropped aliases and replacement acquisition. | Fixed |
| D12D-02 | P0 | SQLite pooling | Pool reset returned an open transaction to the next borrower. The VM probe counted the prior borrower's pending insert. | Read SQLite's autocommit state under its native lock and roll back any open transaction. Test a SQL-started transaction. | Fixed |
| D12D-03 | P0 | MySQL pooling | The reset path skipped MySQL, allowing borrower-owned transaction and session state to persist. | Use the driver's reset command, with its documented change-user fallback for old servers. The provider probe checks reuse, rollback, and cleared session variables. | Fixed |
| D12D-04 | P0 | Pool deadlines | Work started before the deadline could finish late and still be handed out. | Check the deadline at checkout, discard late connections and count timeouts. The regression seeds an expired slot without relying on a sleep. | Fixed |
| D12D-05 | P0 | PostgreSQL TLS | The connector builder loads ambient trust anchors. The previous setup appended the caller's certificates to that store even though the documented contract was exclusive trust. | Replace the store with one built solely from the supplied bundle. Check that the disposable server still requires the explicit bundle when the test CA is present in the default file. | Fixed |
| D12D-06 | P0 | SQLite result integrity | SQLite text decoding failures silently became null. | Decode the native text slice and propagate the conversion error with column context. Confirm the next query still succeeds. | Fixed |
| D12D-07 | P0 | SQL options | A third argument of the wrong type silently fell back to no parameters. | Validate the optional parameter array before executing SQL. Test both public entry points. | Fixed |
| D12D-08 | P1 | SQLite allocations | Binding copied owned values into boxes. Reading a BLOB copied its contents even though the API discarded them for the placeholder. Column names were allocated per row. | Borrow parameters and result fields, and share column names across rows. Measure a byte-equivalent BLOB result. | Fixed |
| D12D-09 | P0 | PostgreSQL scalar results | Result conversion omitted `SMALLINT` and `REAL`, which fell through to null. | Decode the two types and check values and SQL NULL in both engines. | Fixed |
| D12D-10 | P0 | MySQL scalar results | A float was truncated to an integer and unsigned values above the Kujo integer range wrapped. | Return single-precision values as floats and large unsigned values as exact decimal strings. Cover both width boundaries. | Fixed |
| D12D-11 | P1 | Provider latency | Pool acquisition and provider I/O use different deadlines. The synchronous connect and health calls can outlast the lease deadline even though the pool now discards late results. | Document the distinction. A future end-to-end deadline requires cancellable provider I/O and tests against a deliberately slow disposable server. | Open |

## Coverage and compatibility

| Checklist | Evidence |
|---|---|
| 0–1 | Reviewed four prior audits, database dispatch and capability contracts, provider CI, starting revision, baseline format and library results, and direct SQLite probes. |
| 2–4 | Read handle ownership, waiter and slot accounting, provider reset, row binding, decoding, allocation, and connection lifetimes. The SQLite benchmark compares process RSS, time, and output under the same binaries and workload. |
| 5–6 | Database rows feed automation directly. This pass preserves result shape and redacts verified TLS failures. Prompts, replay, provider AI retries, model schemas, and handoffs do not run through these database paths. |
| 7–10 | Reviewed deadline admission, lease ownership, reset failure, trust store, capabilities, malformed values, argument validation, and provider scalar compatibility. |
| 11 | Reused the locked provider crates and TLS API. No dependency, runtime-feature, or supply-chain changes. |
| 12–14 | Added Rust and language regression coverage to the existing host and provider gates. Updated the standard-library, lifetime, TLS, and changelog documentation. |
| 15–16 | Kept runtime help surfaces, Rust constructors, provider fixtures, legacy connectivity APIs and capability mappings. Detailed evidence remains in the audit and fixture logs. |
| 17–18 | Implemented the fixes and reran the gates below. |

Language builtin names, argument counts, CLI exit mapping, schemas, file
formats and environment settings retain their existing contracts. Changes
that can affect callers include rejecting non-array parameters and malformed
SQLite text, accurately representing previously lost numeric values, and
clearing uncommitted or session state before reuse. SQLite temporary tables
and connection settings still survive a normal pool return. PostgreSQL
verified TLS callers must supply every required trust anchor in the bundle.

This pass did not redesign provider connection transport, change legacy
plaintext entry points, or change whole-result materialization. Whole-result
limits need usage evidence and an explicit API design. Provider deadlines
are the remaining P1 item. No cross-repository changes are required.

## Measured SQLite behavior

Five alternating before/after pairs ran the same VM script with the locked
macOS debug binaries. It queried one 32 MiB SQLite BLOB and each run returned
the identical `"[blob]"` line. Process peak RSS came from `/usr/bin/time -l`.

| Measurement | Before median | After median | Range observed |
|---|---:|---:|---|
| Peak RSS | 76.48 MiB | 44.42 MiB | Before 76.46–76.52 MiB, after 44.36–44.50 MiB |
| Elapsed time | 0.17 s | 0.11 s | Before 0.17–0.18 s, after 0.11–0.14 s |

Peak process RSS fell about 42% on this BLOB workload. The elapsed samples
describe this host and input. Other provider workloads, cross-platform
performance, and model token use were outside this benchmark.

## Verification

```sh
cargo fmt --all --check
git diff --check
bash -n tests/postgres_tls.sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --lib \
  --test database_lifecycle --test native_api_security_boundaries -j 1
"$CARGO_TARGET_DIR/debug/deps/kujo-679a4ee51e69a7b0"
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked \
  --test database_lifecycle --test native_api_security_boundaries -j 1
KUJO="$CARGO_TARGET_DIR/debug/kujo" bash tests/postgres_tls.sh
KUJO="$CARGO_TARGET_DIR/debug/kujo" bash tests/mysql_lifecycle.sh
"$CARGO_TARGET_DIR/debug/kujo" test --runtime vm
"$CARGO_TARGET_DIR/debug/kujo" test --runtime dual
"$CARGO_TARGET_DIR/debug/kujo" test --runtime interpreter
```

The combined Cargo invocation reached the host storage limit while linking the
CLI. Its already-linked library suite passed directly with 1,469 tests and
9 ignored. The targeted integration invocation was retried independently
after reclaiming the library executable's scratch space. Database lifecycle passed
6 tests and native API boundaries passed 94. Disposable PostgreSQL 14.20 and
MariaDB 10.11.18 passed both runtime probes. The positive and negative
PostgreSQL TLS gates, session reset, and provider scalar assertions
passed on the local providers. VM, dual and interpreter each passed all 150
runnable fixtures, with 11 configured skips. Both SQLite runtime probes
confirmed zero leaked transaction rows and zero abandoned lease slots.
Formatting, whitespace and shell syntax checks passed.

The full Rust integration matrix and Windows and Linux provider builds were
outside the local verification run.

Verbose logs and the benchmark harness are under the original checkout's
ignored `.audit-evidence/hardening-round5-20261212/` directory.
