# Matched source experiments

These trials keep the release binary at 94767d49 and CPython 3.14.10
fixed. The compiler comparison is separate. Both languages received
source changes. See data, inventory and network for code and limits.
The original case generators and independent validators still apply.

From the real-world-applications suite use an isolated CPython environment
and a locked release Kujo build. Use a new directory for a new campaign.

```sh
python3 -B experiments/paired.py experiments/reports --available
python3 -B experiments/paired.py output/new-pairs --kujo ../../../target/release/kujo
```

Run 2 warmup and 16 measured rounds. Every round rotates four fresh
processes and reverses the order every four rounds. Each combination
occupies each position equally often. All share identical regenerated
input copies. Checks include every request and stored row for the API,
every sale and rejection for ETL, inventory and cache exports, and every
outbound HTTP attempt. The verifier checks source hashes, coverage and
contract agreement. The pending file is excluded from totals.

## Intel macOS pilot

Medians, original to candidate, then candidate Kujo / Python peak MiB.
Higher requests/s is better. Lower milliseconds and memory are better.
The shared host was very busy and low on storage. These are exploratory
measurements. Small differences require independent replication.

|Case|Unit|Kujo|Python|Peak MiB|
|---|---|---:|---:|---:|
|01 one client|req/s|170 → 186|186 → 189|6.4 / 20.0|
|01 four clients|req/s|336 → 393|364 → 386|7.0 / 20.4|
|02 settlement, 10k|ms|613 → 246|313 → 257|18.0 / 16.0|
|03 scan, 1k|ms|669 → 267|364 → 311|7.9 / 15.2|
|03 rescan, 1k|ms|398 → 96|203 → 170|8.8 / 15.6|
|04 one client|ms|1747 → 1729|1735 → 1576|9.9 / 21.0|
|04 four clients|ms|717 → 609|828 → 789|10.8 / 21.0|

The clearest practical improvements were batching settlement operations
and avoiding redundant filesystem metadata queries. Median within-round
Kujo elapsed reductions were 59.9% for settlement, 61.3% for scan and
75.2% for rescan. Both languages improved. The single-client HTTP cases
still favor Python on the observed medians. The four-client client-side
optimization increased Kujo peak RSS by about 2% in paired trials.

Application 08 stopped with process exit 120 after 54 successful executions
when free space fell to 322 MiB. The driver received empty stdout and
stderr. Cause unconfirmed. The partial data under interrupted is unscored.
09 and 10 still require timed runs. Recheck on an idle host with disk
headroom before promoting variants or combining scores with other cohorts.
