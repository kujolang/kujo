# Persistent invoice work queue

Run suite 07 with 1,000 / 10,000 / 100,000 jobs and 1–16 processes.
Standard libraries only, SQLite 3.35+ with RETURNING. case.py prepares
a duplicate-rich inbox, indexed SQLite queue and invoice fixture.
submit inserts unique IDs, cancels multiples of 101 and emits submitted.
Each unique worker name claims at most 32 eligible rows by priority then
ID in an IMMEDIATE transaction. Delays are worker-local logical ticks.
Each worker updates progress, emits attempts and exits at drain.
Outputs cycle over SKU JSON, invoice SHA-256, addition, line total and
1 ms simulated I/O. Multiples of 17 exhaust three tries. Other multiples
of 11 retry once. The validator reopens the DB and checks every result,
attempt, final state, worker registration and progress count.

Run python3 test_recovery.py /absolute/path/to/kujo for duplicate submission
and a controlled worker exit after durable claim. Only run recover offline
after all workers exit. It requeues unfinished claims before restart.
This tests process exit between transactions, not power failure. Queue
drain rate counts all terminal states and process startup.
