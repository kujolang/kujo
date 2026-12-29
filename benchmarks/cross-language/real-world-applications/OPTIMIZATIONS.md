# Engineering record

## SQLite execution

Baseline code 04e4d11a, application checkout 522eb553, baseline receipts
b1ff6bff, runtime change 6e8350e1. The 100,000-row settlement case took
5,121 ms on Kujo and 1,401 ms on CPython 3.14.10. A separate diagnostic
run used the unmodified release binary with the generated medium order
fixture. Reproduce with the application command in 02 and
`/usr/bin/sample PID 3 1` from another terminal. The first six collapsed
top-of-stack rows included free_tiny (113), tiny_free_no_lock (108),
tiny_malloc_should_clear (108), platform memmove (79), tiny_free_list_add_ptr
(76) and tiny_malloc_from_free_list (69). The binary was stripped. These
counts indicate allocation activity and cannot assign time to a Rust caller.

Inspection of the SQLite db_execute branch confirmed one heap allocation
per boxed parameter, another copy of each string, two temporary vectors
and a new prepare on each insert. The same path serves repeated job
updates. Use the per-connection rusqlite cache for parameterized SQL up
to 4096 bytes with unchanged trim boundaries. Stream borrowed values
through params_from_iter. Preserve Debug conversion for other value types.
Keep whitespace-sensitive SQL and parameterless calls on normal prepare.
The cache clears bindings on return. SQLite handles expired statement
plans. No new language API, bytecode, permission, transaction or durability
setting was introduced. Read-only and other database engines retain
their existing access controls. A cached plan can retain connection memory.

The public regression covers a constraint failure, missing parameters,
schema change, rollback, Unicode, booleans, floats and null under both
engines. The native test exercises the lower-level helper. The controller
checks every accepted row, every rejection and every worker outcome.
See reports/paired/changes.csv and the two input CSVs. In 15 measured
pairs after two warmups, unchanged 10k ETL median elapsed fell from
460.91 to 428.02 ms. The median paired reduction was 7.91% in time
and 8.58% in CPU. Queue elapsed fell from 716.31 to 680.61 ms,
2.87% paired, with a 6.31% paired CPU reduction. These are combined
cache and allocation changes. Their separate effects remain unknown.
The updated ETL still took 429.78 ms versus 211.96 ms on Python in a
separate comparison. Reproduce using the compare command in README.

## Negative results and regression checks

No script crossed the predefined dispersion-adjusted review boundary in
the initial control. Across 25 task-level paired ratios, the median elapsed
ratio was 1.0064 and peak RSS 0.9988. Drawdown was 13.16% slower by paired
elapsed, below its 24.95% variability threshold. Sort CPU increased 11.17%.
Retain those observations. An unrelated script may be sensitive to layout,
frequency or system activity, and no causal explanation was established.

At 100 MB the log pipeline took 4,082 ms on Kujo versus 1,370 ms on Python.
Track C keeps the original build and substitutes optimized source in both
languages. At 10 MB the original medians were 416.44 and 210.25 ms.
The alternate implementations took 428.62 and 222.45 ms. These separate
cohorts provide no case for promoting either variant. No changes to regex
semantics, line handling or fixed input data were used to improve the score.

The 1k invoice result reversed at 10k. The 1-session replay advantage
also reversed by 100 sessions. Both need profiling across scales before
assigning blame to imports, VM dispatch, history handling or allocation.
The larger retrieval case traded speed for higher RSS. Keep separate
optimization targets for persistence and search. No provider or vector
quality conclusions follow from these measurements.

## HTTP callback lifetime

During the first 300-second service test, throughput collapsed even
outside the planned idle intervals. Across the full schedule the VM
processed 25,312 requests (84.29/s), p95 94.93 ms, with peak RSS 83.37
MiB. Python managed 594.85/s, p95 9.04 ms, peak RSS 22.06 MiB. Interval
samples are under reports/extended/endurance. The differing early and late
values justified investigation beyond RSS alone.

VM::call_http_handler_vm created a fresh globally visible handler name
for every call, then stored null in that binding. This retained an
ever-growing collection of names in shared state exposed to subsequent
snapshots. Conversion failures could skip even the null assignment.
94767d49 loads the normalized argument and callable directly onto the
temporary VM stack. The callback retains the existing Call dispatcher,
capability policy, shared application globals and interpreter fallback.
The wrapper no longer creates request-specific global variables. A Rust
regression exercises repeated calls and conversion failure. Both service
contracts exercise real callbacks and verify persisted database state.

The 15 short, alternating trials against the SQLite-only build show
a 1.78% elapsed reduction for 01 and 3.68% increase for 10. Paired
peak RSS fell 9.94% and 10.48%, respectively. The short server burst
is sensitive to launch and scheduling. No comparison crossed the
dispersion-based review threshold, including all 25 scripting tasks.
See reports/http-controls for every measurement, including increases.

### Matched four-client windows

See reports/windows.json. Against the SQLite-only build the new handler
processed 812 vs 187, 762 vs 187 and 411 vs 158 requests/s in three
alternating 45-second windows. Median within-round new/old ratios were
4.076 for throughput, 0.148 for p95 and 0.202 for peak RSS. All six runs
passed the same endpoint and inventory checks. Throughput varied widely,
but the direction was consistent. Only the callback implementation changed
between these two binaries. The improvement is specific to this traffic
pattern and duration. Check longer intervals on a controlled machine.
