# Linux x64 utility package comparison

The [final package](https://github.com/kujolang/kujo/actions/runs/51629930037)
at `8d6ef02e` beat both references on all 60 cases on each of three
GitHub-hosted runners. Each used the same 52,209,104-byte executable,
SHA-256 `512cf6cbcb15be5f3f1e0553aef9aceadb10598a0a85d3c8a4720455bc2d34f1`.
This is a release candidate. No public release was made.

| Command | Wins vs both | vs original | vs Blood |
|---|---:|---:|---:|
| du | 36/36 | 1.84× | 1.31× |
| awk | 36/36 | 3.26× | 1.88× |
| jq | 36/36 | 6.24× | 1.54× |
| find | 36/36 | 1.90× | 1.42× |
| grep | 36/36 | 1.50× | 2.22× |
| All | 180/180 | 2.54× | 1.64× |

The table uses runs 2–4 below. Ratios are geometric means of reference
median time divided by Kujo median time, with equal weight for each case
and runner. A win requires a strictly lower median rounded to microseconds
than both references. The closest result was the 100,000-entry du
directory listing to /dev/null at 85.706 ms versus 88.840 ms for Blood.
These are warm medians. Tails, memory use, other inputs, architectures
and deployment environments can differ.

| Raw timings and summaries | Runner | Wins vs both | vs original | vs Blood |
|---|---|---:|---:|---:|
| [1](run-1/) | Xeon Platinum 8573C | 60/60 | 2.64× | 1.73× |
| [2](run-2/) | EPYC 9V74 | 60/60 | 2.57× | 1.65× |
| [3](run-3/) | EPYC 7763 | 60/60 | 2.56× | 1.62× |
| [4](run-4/) | Xeon 6973P-C | 60/60 | 2.51× | 1.65× |

[Run 1](https://github.com/kujolang/kujo/actions/runs/51626868048)
was the initial sweep at `6a618d8d`, before formatting and workflow
changes. Its separate executable had SHA-256
`822ca23940f31fa92ef0590b01fe74e7b27f374c8dc97d5dede68f2060102d7a`.
An earlier [baseline](https://github.com/kujolang/kujo/actions/runs/51615536484)
won 30/60. Hosts varied, so score changes do not isolate individual optimizations.

## Reproduction

The release and comparison workflows call the same
[Linux packaging script](../../../scripts/build_linux_release.sh) on
Ubuntu 22.04 with rustc 1.101.0. See [runtime requirements](../../../docs/RELEASE_BINARIES.md).
Actions archives only kujo, compares the unpacked bytes and verifies
the checksum again on each measurement host. The extracted package
also passed 86 CLI contracts. Ordinary Cargo builds use a different
startup path. These results apply to the Linux x64 package only.

The [harness and methods](../README.md) are unchanged from `9c439d7c`.
Each runner verified output before timing 24 invocations per program
per case in balanced order inside an Ubuntu 26.04 container without
network access. Each tool has two workloads at 1, 1,000 and 100,000
entries with both regular file and /dev/null output. The latter permits
early exit by grep. File timings include writing all matching lines.

References were GNU du 9.7, gawk 5.3.2, jq 1.8.1, GNU find 4.10.0,
GNU grep 3.12, bdu 0.1.3, bawk 0.1.3, bjq 0.1.2, bfd 0.1.5 and bgrep 0.1.9.
Use the Actions logs for binary checksums. Each folder includes
runs.csv and search-runs.csv with nanoseconds plus summary.csv and
search.csv with median and P95 microseconds and peak memory in KiB.
