# Linux x64 release candidate on restricted hosts

The [GitHub Actions comparison](https://github.com/kujolang/kujo/actions/runs/51648542361)
at `cbc4dcae` used the release workflow's Linux x64 packaging script on
Ubuntu 22.04 with rustc 1.101.0. Each runner verified the same 52,375,120-byte
executable, SHA-256 `47687cafe8a1b26eda00f896b97bc39839b422aa892910c582a96c9da54240ae`.
The results describe this candidate, not a published release.

| Command | Strict wins against both | vs original | vs Blood |
|---|---:|---:|---:|
| du | 36/36 | 1.89× | 1.35× |
| awk | 36/36 | 3.32× | 1.91× |
| jq | 36/36 | 6.52× | 1.58× |
| find | 36/36 | 1.93× | 1.45× |
| grep | 36/36 | 1.54× | 2.30× |
| All | 180/180 | 2.61× | 1.69× |

| Raw samples | Processor | Wins | vs original | vs Blood |
|---|---|---:|---:|---:|
| [Run 1](run-1/) | Intel Xeon Platinum 8573C | 60/60 | 2.65× | 1.73× |
| [Run 2](run-2/) | AMD EPYC 9V74 | 60/60 | 2.59× | 1.68× |
| [Run 3](run-3/) | AMD EPYC 7763 | 60/60 | 2.61× | 1.65× |

The [same workloads and scoring](../README.md) use warm inputs and
24 launches per command per case in a network-disabled Ubuntu 26.04
container. Each of the five tools has two workloads, three sizes and two
output destinations. The harness checks matching output before timing.
Each speedup is a geometric mean of reference time divided by Kujo time
using per-run medians rounded to microseconds. Ties do not count. The
closest win was du summary to /dev/null on 100,000 entries at 92.982 ms
against 98.576 ms for Blood. This measures medians only. Individual
launches, tail latency and memory use can favor another tool.

## Compatibility checks

The [restricted-host test](https://github.com/kujolang/kujo/actions/runs/51648542361/job/159662414006)
ran the extracted executable as an unprivileged user in Ubuntu 22.04
without procfs, through a relative symlink. It exercised the memory path
and then blocked memfd creation. Both ran a script, a jq stdin pipeline
and help for each utility. With memory files denied and an untrusted
temporary directory the launcher returned exit 6 and left no files.
These are functional tests. Timing runs use ordinary GitHub-hosted runners.

The [package tests](https://github.com/kujolang/kujo/actions/runs/51648542361/job/159662413949)
passed 86 CLI contracts. [Source validation](https://github.com/kujolang/kujo/actions/runs/51648542384)
passed 225 targeted tests, formatting and Clippy.
See [host requirements](../../../docs/RELEASE_BINARIES.md) and the
[earlier package comparison](../packaged-linux-x64/README.md).
