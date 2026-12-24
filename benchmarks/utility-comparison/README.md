# Kujo, Blood and the original utilities

Open [the explorer](site/public/index.html) in a browser from a local checkout.
The static page includes all 36 cases. Switch between the two batches and use **CSV** for the selected summary.
For a single offline HTML file, run the following from the repository root with Node.

```sh
node benchmarks/utility-comparison/site/export.mjs /tmp/kujo-utilities.html
```

## Scope

Both batches use optimized Kujo Linux x64 subcommands, at `01566fd0`
for Batch 01 and `304463bb` for Batch 02, with the same `5fc56cda` harness. It is separate from the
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
Strict wins exclude ties. Each batch is a warm snapshot with limited
tail samples. It does not establish general compatibility or performance
for other workloads, systems, standalone launchers or conventional builds.

## Verify the snapshot

The CSV in `site/public/data.js` is the Batch 02 summary with a JS wrapper
for file:// use. Batch 01 is preserved in `site/public/baseline.js`.
With the matching Batch 02 raw runs.csv and the exported HTML,
the optional Linux smoke check recomputes timings and checks both pages.
Use Node 22 with libnss3 installed. Set scratch to a disposable directory.

```sh
npm install --prefix "$scratch" --no-audit --no-fund --ignore-scripts \
  playwright-core@1.53.2 @sparticuz/chromium@137.0.1
NODE_PATH="$scratch/node_modules" node benchmarks/utility-comparison/site/verify.cjs \
  runs.csv /tmp/kujo-utilities.html
```

## Batch 02 · Rig · 24 December 2026 UTC

| Kujo | vs original | vs Blood | Fastest median |
|---|---:|---:|---:|
| du | 1.67× | 1.56× | 12/12 |
| awk | 3.47× | 1.91× | 12/12 |
| jq | 7.80× | 1.83× | 12/12 |
| All | 3.56× | 1.76× | 36/36 |

All 29 previous wins held. At 100,000 inputs the geometric mean speedup
over Blood was 1.50×. The table shows all seven previous losses in
milliseconds, from the packaged release run. Batch 01 and Batch 02 ran
separately. Compare implementations within each batch.

| Case | Output | Kujo | Blood | Original |
|---|---|---:|---:|---:|
| du summary | null | 85.417 | 88.331 | 149.378 |
| du summary | file | 74.261 | 81.400 | 148.001 |
| du directories | null | 71.736 | 83.245 | 148.172 |
| jq extract | null | 12.823 | 18.590 | 145.204 |
| jq extract | file | 13.117 | 18.632 | 146.555 |
| jq construct | null | 17.006 | 26.967 | 269.355 |
| jq construct | file | 18.302 | 28.744 | 273.585 |

The closest median win was du summary to /dev/null. Its P95 was
131.815 ms versus 119.139 ms for Blood. The 36 wins refer to medians only.
The release build passed 13 utility tests and 118 reference comparisons.
The chart check requires all prior cases, all 24 rounds per case, correct
median and P95 calculations, and a strict median win against both references.

SHA-256 for the packaged run

```text
d5d640fe28ea9b350933cb9a3d7f680affb40c1224ebe5b00f6cf693b22d7e6c  runs.csv
1f295c3214209f9cd068c8f6860d1e25bc8d29e2a233ce8ae165a1f889a4dfc0  summary.csv
```

## Batch 01 · Rig · 24 December 2026 UTC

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

## Share charts

[Open the Worker](https://kujo-utility-benchmarks.devio-digital.workers.dev/)
or [download the twelve PNGs](https://kujo-utility-benchmarks.devio-digital.workers.dev/share/kujo-utilities.zip).
The gallery covers all 36 cases in nine tool and input-size charts, plus
the overall results, the seven changed outcomes and a landscape link preview.
All times come from the committed snapshots. Chart generation runs no benchmarks.

From `site/`, use Node, playwright-core 1.65.1 on the Node module path,
a Chromium executable and zip. Set `CHROME_BIN` to the browser path.
`node share.cjs` rebuilds the cards and archive using the Tiny Builds style,
the local K mark and bundled Departure Mono. Regenerate the offline export
after rebuilding the cards. The Worker serves only `site/public/`.
Run `wrangler deploy` from `site/` to publish an approved refresh.

## Standard release comparison

The utility release comparison workflow builds the unmodified default
Linux x64 CLI on Ubuntu 22.04 with stable Rust and
`cargo build --release --locked`. It packages just `kujo`, extracts it
and checks byte equality. No standalone launchers or extra features are
enabled. The candidate is a development build until its commit is released.
Use the commit and executable SHA-256 to identify it, since the version
string alone can match an earlier release.

For an existing extracted archive, use the same Linux references and Rust
command as above, skipping the launcher build. Set `bin` to the extraction
directory, pass `--search` after `target/blood` to blood.sh, and run the
normal 36 cases. To measure search separately with the same executable run

```sh
target/compare --search "$bin/kujo" /usr/bin/find /usr/bin/grep \
  target/blood/bfd target/blood/bgrep >search-runs.csv 2>search.csv
```

The additional 24 cases use GNU find and grep, bfd 0.1.5 and bgrep 0.1.9.
Find lists regular files under tree or selects just the files named alias.
Kujo and bfd use `-t f` with `.` or `alias`. GNU find uses `-type f` and
optionally `-name alias`. The harness sorts paths for the output check.
Grep searches data.jsonl with `-F id` (all rows) or `-F :0,` (one row).
Programs may short-circuit when writing to /dev/null. Use the file sink
for comparisons that require writing the full result. Keep these workloads
separate from the original utility chart.

[Standard Linux x64 release candidate results and raw data](release-linux-x64/README.md)
