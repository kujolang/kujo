# HTTP application experiments

These are alternate sources for the unmodified 01, 04 and 10 contracts in
[applications](../../applications/). Keep the measured originals and runtime
build comparisons separate. Run the correctness probes from the suite root
with `python3 -B experiments/network/check.py`. Set KUJO_BIN to the absolute
release binary if it lives outside target/release. Only the two main files
in each subdirectory belong in the measured application.

## SQLite lease reuse in 01 and 10

Both programs still open a fresh HTTP connection for every request in the
driver. They now lease an exclusive SQLite handle from a pool of up to four,
created lazily. Kujo uses db_pool. Python uses a bounded semaphore and an idle
queue. The exclusive lease allows Python to reuse a handle across request
threads with check_same_thread disabled. The ten-second acquisition and busy
limits are independent. FULL synchronization, default DELETE journal, foreign
keys for 01, transaction boundaries and SQL remain unchanged. Python also
skips decoding a synthetic JSON null when no request body arrived.

Pooling may save connection setup, schema loading and page-cache churn.
The cost is more retained resources and queuing above four simultaneous
database operations. Kujo can retire connections after its default idle or
lifetime thresholds. Python retains idle handles until the driver drains and
stops the server. Interpret longer windows accordingly. Neither program
caches query results. A duplicate explicitly rolls back. An exception
discards the connection so SQLite rolls back any active transaction before
another request. The extra 01 probe injects six malformed batches after a
valid first row, checks absence each time, then writes and reads that ID.

## Worker scheduling in 04

Both clients split the ordered ID range into at most the requested number
of nonempty contiguous portions. Each future loops over its portion,
maintaining per-ID timings and worker-local totals. This avoids waiting for
the slowest response between batches and reduces task creation. A slow
portion can still dominate completion time. Kujo reuses URL prefixes across
pages and attempts. Neither program coalesces requests or reuses sockets.
The same fixture verifies every attempt, page, retry and aggregate. The
probe uses 81 IDs so four workers receive uneven portions and reports
whether fixture handlers overlapped. OS scheduling can affect this
observation. This small check excludes the timeout ID at 999.
