# Real-World Applications • Intel macOS • 29 December 2026

## Developer summary

The scripting sweep did not repeat. For small fresh processes Kujo
finished sooner in six cases. For the two services Python handled more
requests per second despite taking longer to start and finish. Using
request throughput for those services gives Python six leads and Kujo
four. Kujo used less peak memory in nine small comparisons. Neither count
predicts performance at larger sizes. The clearest engineering result was
a VM callback lifetime issue only visible during sustained traffic.

## Primary measurements

Kujo 1.11.0 VM from 04e4d11a versus CPython 3.14.10. Track A, one
client or worker, default profile. For each row K / P means Kujo then
Python. Medians of 15 rounds following two warmups per language. Smaller
times and memory are preferable. Higher request rates are preferable.
The lead column selects request rate for 01 and 10 and wall time elsewhere.
It records the observed ordering without a statistical significance claim.

|Application and input|Wall ms K / P|CPU ms K / P|Peak MiB K / P|Requests/s K / P|Lead|
|---|---:|---:|---:|---:|---|
|01 Stock API, 1k rows|336 / 487|162 / 315|6.44 / 19.49|233 / 255|Python|
|02 ETL, 10k rows|482 / 212|474 / 204|25.54 / 15.80|—|Python|
|03 Scan, 1k files|355 / 237|349 / 223|10.07 / 15.49|—|Python|
|04 HTTP, 100 IDs|913 / 862|442 / 408|9.61 / 20.82|—|Python|
|05 Exact retrieval, 100 documents|58 / 157|52 / 147|10.97 / 16.02|—|Kujo|
|06 Replay, 1 session|29 / 97|23 / 89|3.86 / 13.81|—|Kujo|
|07 Queue, 1k jobs|733 / 827|404 / 492|6.13 / 16.24|—|Kujo|
|08 Logs, 10 MB|416 / 210|407 / 202|10.33 / 13.70|—|Python|
|09 Invoices, 1k orders|89 / 105|82 / 98|6.54 / 14.27|—|Kujo|
|10 Mixed service, 32 calls|311 / 483|81 / 239|7.46 / 20.18|277 / 301|Python|

The measured machine had an Intel i7-9750H, six physical cores, twelve
logical CPUs and 16 GiB RAM on macOS 26.6.2. The laptop shared CPU and
storage with other activity. Power limits varied. See reports/baseline/primary
for host, toolchains, hashes, samples and actual load. Use the closest
paired comparison for decisions. Separate sessions vary substantially.
The Python 3.10.5 cohort is in reports/extended/historical.

## Scaling and parallelism

At 100k rows ETL ran at 19.5k vs 71.4k rows/s. At 100 MB, log rates
were 24.5 vs 73.0 decimal MB/s. Both use three measured pairs. The
1,000-document retrieval case took 380 vs 803 ms while memory rose to
28.5 vs 18.8 MiB. At 100 sessions replay took 179 vs 102 ms. At 10k
orders invoices took 701 vs 179 ms. Both reverse the small-case lead.
The rescan still spends time walking the tree and serializing the cache.
See baseline/scale, batches, agent and extended/profiles.

With four clients the stock API reached 515 vs 464 requests/s and the
outbound client finished in 496 vs 579 ms. The latter had worse p95
latency at 24.7 vs 18.2 ms. Four workers took 908 vs 1,122 ms to drain
the queue, slower than one for both programs. Peak RSS is the largest
single process. See baseline/parallel. Neither these points nor the
controlled client fixture establish maximum concurrency.

## Package and development costs

In the separate CPython 3.10.5 Track B cohort, the small FastAPI/Uvicorn
case handled 210 requests/s against Kujo's 283. For the remaining cases
Kujo and the Python package took 495 and 1,181 ms for pandas, 420 and
994 ms for four-way aiohttp, and 61 and 407 ms for NumPy. These fresh
processes include import cost. Larger or warm workloads could give a
different ordering. See extended/packages for the complete distributions.

Both standard tracks avoid external application packages. Python provides
standard iterators and a mature library choice. Kujo's vector and schema
functions support deterministic local workflows. Input limits motivated
sharding, and cache precision and HTTP lifecycle behavior deserve examples.
Source bytes, lines, nonblank lines and common token counts appear in
summary.csv. The 09 maintenance exercise covers seven edits including
migration and backward compatibility. Edit counts describe the prescribed
changes only. Refer to WORKLOADS.md for contracts and LIMITATIONS.md for
missing features, platforms and measurements.

## Verification and engineering

All exported pairs passed their case oracle on every warmup and measured
execution. The checks include persistent state, independent expected rows,
ordered rankings, errors and retry traces. The aiohttp pilot exposed a
duplicate attempt. Its pinned adapter disables the internal retry and
retains explicit application retries. The pilot is excluded from scoring.
See METHODOLOGY.md for aggregation and sample boundaries, REPRODUCIBILITY.md
for commands, OPTIMIZATIONS.md for SQLite, HTTP and the rejected log
variants, and gaps.json for the engineering queue.

## Sustained traffic and runtime changes

One five-minute window per runtime per cohort, four clients, including
scheduled idle periods. Every response and the final database passed.

|Cohort|Requests/s|p95 ms|Peak MiB|
|---|---:|---:|---:|
|Baseline VM 04e4d11a|84.29|94.93|83.37|
|CPython 3.14.10 with baseline|594.85|9.04|22.06|
|Updated VM 94767d49|529.51|8.73|9.27|
|CPython 3.14.10 with update|433.19|11.29|22.04|

The updated VM processed 158,888 requests. The earlier VM processed
25,312. These are separated in time by two runtime changes, with a large
change in Python throughput as well. Use the alternating control for
attribution. The SQLite control on its own reduced paired elapsed time
7.91% on ETL and 2.87% on the queue. Neither runtime change crossed the
scripting regression review threshold. See reports/extended/endurance
and reports/extended/soak-fixed for the five-second observations.

The isolated callback change delivered 4.08× median paired throughput
with 79.8% lower peak RSS over three 45-second pairs versus the SQLite-only
build. This comparison uses two Kujo binaries. See reports/windows.json.

## Additional version check

The same ten default inputs passed on CPython 3.12.13 in a dedicated
environment, using the initial Kujo executable (extended/py312).
Kujo again had six lower end-to-end time medians. The API throughput
comparison was close at 169 vs 167 requests/s. Laptop power and load
varied across version blocks. Do not use these results to rank interpreters.

## Gigabyte log run

The 1 GB mixed, sharded corpus produced medians of 28.01 s and 9.59 s
(35.7 vs 104.3 MB/s, peak RSS 19.50 vs 15.12 MiB). All ten executions
passed, including warmups. Only three measured pairs, with variable
system conditions. See extended/gigabyte. Multiple gigabytes would
exceed the available storage budget with duplicate input trees.
