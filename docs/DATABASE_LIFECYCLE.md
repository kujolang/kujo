# Database connection lifetime

`db_close(db)` releases the native SQLite, PostgreSQL or MySQL connection before
returning `true`. Aliases in variables, containers and closures share that lifetime.
Repeated close returns `true`. Queries, execution, transaction operations and
last-insert-ID access through a closed alias fail with a database-closed error.
Closing a connection rolls back uncommitted work; it does not commit it.

Previously, `db_close` returned `true` without releasing anything until the final
reference disappeared. Programs that deliberately used a connection after closing
it depended on that bug and must keep it open until their last operation. Assigning
`null` after close is unnecessary, including when deleting SQLite files on Windows.
No syntax, capability, CLI exit-code, JSON, configuration or environment contract
changes accompany this correction. Open-connection SQL and parameter behavior is
unchanged. This is a native resource-lifetime bug correction under the runtime
compatibility policy, with the formerly successful use-after-close behavior
intentionally rejected.

## Pools

`db_pool_release(pool, db)` invalidates that lease and every alias. The underlying
connection can be reset and reused, but a fresh handle represents the next lease.
An old alias cannot query, modify or close another borrower's connection.
Double release and release to another pool remain errors.

`db_close` on a checked-out connection closes its native resource. Call
`db_pool_release(pool, db)` to return its capacity while an alias is still
retained. If every alias is dropped without an explicit release, the pool
discards the connection, reclaims its capacity, and wakes waiting borrowers.
Pool close rejects new acquisitions and lets existing borrowers finish.

Before recycling a connection, SQLite rolls back an open transaction,
including one started through explicit SQL. SQLite connection settings and
temporary tables survive reuse. MySQL resets the session after each release,
including transactions and session variables. A failed reset discards the
connection and returns an error. PostgreSQL resets its session as described
in [the PostgreSQL TLS pool contract](POSTGRES_TLS_POOL.md).

`db_execute` and `db_query` accept an optional parameter array. Omit it or pass
`[]` for SQL without parameters. SQLite reports invalid UTF-8 in a text column
as a query error and represents BLOB results as `"[blob]"`. PostgreSQL
`SMALLINT` maps to a Kujo integer and `REAL` maps to a Kujo float. MySQL
single-precision values also map to floats. MySQL unsigned integers above
`i64::MAX` map to decimal strings to retain every digit.

Operations and close serialize on the native resource. Transaction state changes,
close and pool return also serialize on the shared transaction-state lock. A
query that wins the resource lock completes before close; one that loses receives
a closed error. SQLite close failure restores the live handle for retry. Network
close failures are reported; the consumed network handle remains closed.

MySQL connections use Kujo's persistent async executor for creation, operations,
cleanup and disconnect. The executor remains alive across native calls and handles
calls from synchronous code and Tokio contexts.

## Embedding and verification

The Rust `DatabaseConnection` enum now contains `Arc<DatabaseHandle<T>>` rather than
`Arc<Mutex<T>>`. Rust embedders constructing native values directly must use
`DatabaseHandle::new`; ordinary Kujo code and SDK consumers require no signature
change. No external Rust constructors were found in the inspected ecosystem
checkout (other runtime checkouts contain their own copies).

Run `cargo test --locked --test database_lifecycle` for retained references,
rollback, pool lease isolation, concurrency and both language engines. This test
runs in the existing five-platform native CI matrix. The provider CI additionally
runs `tests/mysql_lifecycle_probe.kujo` against MySQL 8.4 and MariaDB 10.11 in both
engines, and `bash tests/postgres_tls.sh` against PostgreSQL 14 with verified TLS,
RLS, pooling and timeout checks. Provider containers follow their maintained
minor release tags; the Rust dependency graph remains locked.

For a disposable local MariaDB installation, run `bash tests/mysql_lifecycle.sh`.
The harness ignores ambient MySQL configuration, binds only loopback on a temporary
port, creates its own data directory, runs the lifecycle probe in both engines,
and removes the server and data on exit. It does not connect to an existing database.
PostgreSQL 14 TLS, pool, RLS and negative-certificate checks use
`bash tests/postgres_tls.sh`.
