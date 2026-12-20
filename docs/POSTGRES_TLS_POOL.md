# Verified-TLS PostgreSQL pool

Use `db_pool_postgres_tls` for production PostgreSQL traffic. The legacy
`db_pool("postgres", ...)` entry point is retained for compatibility and does
not provide this security contract.

```kujo
let ca_pem := read_file("/run/secrets/postgres-ca.pem")
let pool := db_pool_postgres_tls(
  reveal(secret(env_required("DATABASE_URL"))),
  ca_pem,
  {
    "min_connections": 2,
    "max_connections": 20,
    "acquisition_timeout_ms": 2000,
    "connect_timeout_ms": 10000,
    "idle_timeout_seconds": 300,
    "max_lifetime_seconds": 1800,
    "statement_timeout_ms": 30000,
    "health_check": true
  }
)

let db := db_pool_acquire(pool)
// Use parameterized db_query/db_execute calls and a transaction-local tenant setting.
db_pool_release(pool, db)
```

The API requires an explicit TCP hostname and a non-empty PEM CA bundle of at
most 1 MiB. It forces PostgreSQL TLS, TLS 1.2 or newer, certificate-chain
verification, and hostname verification. It does not fall back to plaintext or
system trust. Connection strings are bounded to 8 KiB. Failures are deliberately
content-free so credentials and certificate material are not returned.

## Experimental reuse

Both switches are independent and default to false. They apply only to the
verified TLS pool. Enable them on a test pool by adding
`"reuse_statements":true` and/or `"persistent_worker":true` to its options.

Statement reuse covers consecutive parameterized calls with identical SQL
of at most 65,536 bytes. Only SQL text and a server statement handle are
retained. Changing SQL, sending an unparameterized call, a driver error,
a transaction boundary or returning the lease clears the entry. PostgreSQL
may choose a generic plan or invalidate a cached plan after schema changes.
Failures propagate to the caller. Kujo never retries a write automatically.
This optimization does not authorize tenant changes. Continue using bound
parameters, restricted roles and transaction-local tenant settings.

A persistent worker lives as long as its connection, including idle time.
Budget up to one additional thread per open connection. It accepts a single
synchronous handoff with no buffered work queue. Operations recheck the
original lease under its lock before touching the client. Reset, transaction
control and connection setup keep their existing blocking paths. There is
no new cancellation guarantee. Per-call statement and pool timeouts still
apply at their existing boundaries.

## Options

Unknown keys and invalid types fail closed.

| Option | Default | Bounds | Meaning |
| --- | ---: | ---: | --- |
| `min_connections` | 2 | 0–64 | Connections created and verified before construction succeeds. |
| `max_connections` | 20 | 1–128 | Atomic upper bound across available, connecting, and leased connections. |
| `acquisition_timeout_ms` | 30000 | 100–300000 | Maximum wait for a lease. |
| `connect_timeout_ms` | 10000 | 100–300000 | Maximum connection/TLS establishment time. |
| `idle_timeout_seconds` | 300 | 1–86400 | Evict an available connection after this idle age. |
| `max_lifetime_seconds` | 1800 | 1–86400 | Evict a connection after this total age. |
| `statement_timeout_ms` | 30000 | 1–300000 | PostgreSQL server-side statement deadline, restored after reset. |
| `health_check` | true | Boolean | Run `SELECT 1` before checkout. |
| `reuse_statements` | false | Boolean | Experimental. Keep one parameterized statement during a lease. |
| `persistent_worker` | false | Boolean | Experimental. Dispatch query and execute calls on one thread per physical session. |

`connection_timeout` remains a deprecated seconds-based compatibility alias
for the acquisition timeout when `acquisition_timeout_ms` is absent. New code
should not use it.

## Lease and reset contract

Each acquired database value is a single lease and must be released exactly
once to the same pool. Double release, cross-pool release, acquire after close,
and reuse of a released lease are application errors. Before reuse, PostgreSQL
connections execute `ROLLBACK`, `DISCARD ALL`, and restore `statement_timeout`.
This removes transaction-local tenant context, session settings, prepared
statements, and other borrower state. A failed reset, health check, expired
lifetime, closed socket, or poisoned connection causes eviction rather than
reuse.

`db_pool_close` stops new acquisitions and closes all currently available
connections. Connections already leased, including returns racing with close,
are discarded rather than re-entering the available queue. Shutdown
code must first stop accepting work, wait for application requests/jobs to
drain within its own bounded shutdown deadline, and then close the pool.

`db_pool_stats` returns `available`, `in_use`, `total`, `min`, `max`, `closed`,
`acquire_timeouts`, `connection_errors`, `evictions`, `health_check_failures`,
and `reset_failures`. Values contain no connection string or certificate data.

## Tenant-isolation gate

Run `bash tests/postgres_tls.sh`. The self-contained gate uses a temporary real
PostgreSQL server, generated test-only CA/server certificates, separate owner
and application roles, forced RLS policies with `USING` and `WITH CHECK`, and
both Kujo runtimes. It verifies hostile TLS cases, complete CRUD and worker-claim
isolation, absent tenant context, pooled-state reset, atomic state/event/outbox
writes and rollback, statement timeout, connection recovery, and lifetime
eviction. It requires local PostgreSQL server tools and OpenSSL; no database
daemon or certificate survives teardown.

The gate pins PostgreSQL major 14 by default and rejects a different server
major so local and CI evidence is comparable. Install PostgreSQL 14 client and
server tools on `PATH`, or set `POSTGRES_TEST_MAJOR` explicitly when qualifying
a deliberate future-major upgrade. OpenSSL is required only to generate the
ephemeral test CA and hostile certificate fixtures.

### Admission under contention

Acquisition uses a FIFO queue shared by clones of the pool. New callers cannot
overtake queued callers when a lease returns. Waiters are notified when capacity
returns or the pool closes; acquisition no longer polls every 20 milliseconds.
Timeouts and connection failures remove their admission ticket so later callers
can proceed. This bounds admission by the configured deadline; it does not
guarantee application latency or replace workload capacity testing.

## Acquisition deadlines

The monotonic budget covers queueing, retries, setup and the final grant. An expired candidate is retired and counts once as an eviction and an acquisition timeout. Blocking I/O can finish after expiry. The deadline prevents late grants and cannot interrupt in-flight I/O.

## Pool timing

Set `timing` to true in pool options to extend db_pool_stats. waiters and waiter_peak count FIFO tickets for blocked callers only. Stages checkout, queue, connect (on demand), probe, detach, reset, rollback, discard and restore each expose suffixes _active, _peak, _total_us, _max_us and four exclusive counts _lt_1ms, _1_10ms, _10_100ms, _ge_100ms. Lower bounds are inclusive. Counts include failed attempts. Counters saturate and active snapshots are approximate. Checkout includes queue and retries. Reset includes its SQL stages. Never add nested durations. Measure application dispatch from scheduled arrival to the call separately, with performance_now(). No per-request identifiers or SQL are stored.

## Bounded admission

Pass an optional non-negative integer remaining budget in milliseconds to db_pool_acquire(pool, budget_ms). Zero expires immediately. Larger budgets cannot extend the pool limit. The optional max_waiters pool setting (0–65535, omitted means unlimited) caps blocked FIFO tickets. Zero permits immediate acquisition only. Overload reports "database pool wait queue full" and increments queue_rejections separately from acquire_timeouts. Configuring the cap exposes queue_rejections, waiters and waiter_peak via db_pool_stats. An available connection may still need probing. No automatic retry or in-flight cancellation is implied.

## Structured statement outcomes

On PostgreSQL, pass the literal "diagnostics" as the fourth argument to db_execute or db_query after an explicit parameter array. Always check ok. Statement failures return a dictionary instead of throwing. Both outcomes carry ok, operation (query or execute), phase (complete, handle, driver or server), sqlstate (five-character server code or null), and value (normal success payload or null on failure). No driver message, query or bind is copied into failure fields. Success rows still contain application data. Capability and invalid argument failures remain errors. There is no retry or implicit rollback. Existing two- and three-argument calls are unchanged.

## Local regression probes

After building the release CLI, run `scripts/test-local-pg-pool.sh` as an unprivileged user with OpenSSL and PostgreSQL tools on PATH and loopback port 55483 available. Set KUJO_BIN to select another binary. The script provisions a temporary cluster, runs both engines and shuts it down. The budget probe deliberately holds one session while eight callers compete for one waiting slot. The diagnostics probe covers server failures, rollback, role denial, zero queue capacity, released handles and typed rows.
