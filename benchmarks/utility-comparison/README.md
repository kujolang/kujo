# Kujo, Blood and the original utilities

Open [the explorer](site/public/index.html) in a browser from a local checkout.
The static page includes all 36 cases. Use **CSV** for the complete summary.
For a single offline HTML file, run the following from the repository root with Node.

```sh
node benchmarks/utility-comparison/site/export.mjs /tmp/kujo-utilities.html
```

## Scope

This comparison uses the optimized Kujo Linux x64 subcommands at
`01566fd0` and harness `5fc56cda`. It is separate from the
[frozen two-way protocol](../../docs/utilities/RESULTS.md).
The originals are GNU du 9.7, GNU Awk 5.3.2 and jq 1.8.1. The Blood
binaries are bdu 0.1.3, bawk 0.1.3 and bjq 0.1.2.
[blood.sh](blood.sh) pins the Linux x64 archives by SHA-256 from
the vendor manifests for [bdu](https://anoma.ly/release/bdu/cli/stable.json),
[bawk](https://anoma.ly/release/bawk/cli/stable.json) and
[bjq](https://anoma.ly/release/bjq/cli/stable.json).

| Case | Arguments after tool name |
|---|---|
| Disk total | `-sk tree` |
| Directory totals | `-k tree` |
| Filter | `-F, '$1 % 2 == 0 {print $0}' data.csv` |
| Group | `-F, '{s[$1]+=$2} END{print s[NR-1]}' data.csv` |
| Extract | `-c '.id' data.jsonl` |
| Construct | `-c '{id,v:.payload.value}' data.jsonl` |

Blood bdu uses `-a` for apparent size. The comparable listing here is
directories only. The [fixture generator](../../scripts/utility_bench.rs)
creates 1, 1,000 and 100,000 files or records. Each directory has up to
100 files of 16 bytes and a hard link to its first file. CSV keys are
unique zero-based indices paired with 2. JSON lines contain the same
zero-based index in id and payload.value.

## Reproduce on Linux x64

Use a fresh checkout, GNU time at /usr/bin/time, GNU awk and the other
references above. The Rig run used rustc 1.100.1, glibc, system OpenSSL,
Ubuntu 26.04.1, two virtual Xeon Cascade Lake CPUs and 4 GB RAM.
The build used the Rust container's GNU du as the reference, copied
out before timing. All timed processes ran on the host.

```sh
set -eu
export OPENSSL_NO_VENDOR=1 CARGO_INCREMENTAL=0
scripts/build_utility_launchers.sh
dir=benchmarks/utility-comparison
"$dir/blood.sh" target/blood
rustc --edition=2021 -O "$dir/compare.rs" -o target/compare
bin=$PWD/target/utility-tools/bin
scripts/utility_parity.sh "$bin" /usr/bin/du /usr/bin/gawk /usr/bin/jq
target/compare "$bin/kujo" /usr/bin/du /usr/bin/gawk /usr/bin/jq \
  target/blood/bdu target/blood/bawk target/blood/bjq >runs.csv 2>summary.csv
```

The harness checks success, empty stderr and matching stdout before timing,
sorting du lines to allow different directory traversal order. It launches
each process 24 times per case with warm inputs and LC_ALL=C, cycling
through all six launch orders four times. File opening and truncation
precede the timer. The time includes startup and writing to /dev/null
or a file without fsync. Peak RSS in KiB is one separate GNU time sample
per program, workload and size with stdout discarded, repeated in both
summary rows.

The CSV reports the mean of the two central times and nearest-rank P95
(sample 23 of 24), rounded to microseconds. The charts compute geometric
means of the ratios of these rounded medians, with equal weight per case.
Strict wins exclude ties. This is a single warm snapshot with limited
tail samples. It does not establish general compatibility or performance
for other workloads, systems, standalone launchers or conventional builds.

## Verify the snapshot

The CSV in `site/public/data.js` is the complete summary with a JS wrapper
for file:// use. With the matching raw runs.csv and the exported HTML,
the optional Linux smoke check recomputes timings and checks both pages.
Use Node 22 with libnss3 installed. Set scratch to a disposable directory.

```sh
npm install --prefix "$scratch" --no-audit --no-fund --ignore-scripts \
  playwright-core@1.53.2 @sparticuz/chromium@137.0.1
NODE_PATH="$scratch/node_modules" node benchmarks/utility-comparison/site/verify.cjs \
  runs.csv /tmp/kujo-utilities.html
```

## Rig results · 24 December 2026 UTC

| Kujo | vs original | vs Blood | Fastest median |
|---|---:|---:|---:|
| du | 1.51× | 1.43× | 9/12 |
| awk | 3.30× | 1.80× | 12/12 |
| jq | 4.57× | 1.07× | 8/12 |
| All | 2.84× | 1.40× | 29/36 |

Kujo beat the original in every case. At 100,000 inputs Blood led in
three of four du cases and all four jq cases. For example, extracting
100,000 IDs to a file took 18.820 ms with bjq, 44.824 ms with Kujo
and 149.204 ms with jq. At this size Kujo's geometric mean speed
relative to Blood fell to 0.92× across the twelve cases.

SHA-256 for the Rig evidence, including headers and final newlines

```text
01036e5a31b6f6c07580e88ddd8120b5e1e0f841eb8e0aa2bf7e2c17bd3b5f9b  runs.csv
f7d9a65dd5a57935859fd32846f9cbacb085bda43a62ce93ce659011cd9dff53  summary.csv
```
