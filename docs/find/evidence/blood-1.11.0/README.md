# Kujo 1.11.0 against Blood on December 22, 2026

![Kujo wins against both Blood builds across search and file discovery](kujo-vs-blood.png)

[Download the interactive chart](kujo-vs-blood.html) and open it locally to filter the 492 trial groups and compare median times.

Kujo's standalone rg won 76 of 78 comparisons against published bgrep
and 63 of 78 against bgrep built with Blood 0.0.19. Both Kujo search
commands beat ripgrep in every measured case. Neither Find command
passed the strict requirement to beat bfd on every row.

| Blood build | Kujo command | Wins vs Blood | Blood time / Kujo time | Wins vs upstream |
|---|---|---:|---:|---:|
| Stable | kujo grep | 75/78 | 1.368× | 78/78 |
| Stable | rg | 76/78 | 1.394× | 78/78 |
| Stable | kujo find | 129/168 | 1.098× | 160/168 |
| Stable | fd | 158/168 | 1.133× | 167/168 |
| Tag | kujo grep | 60/78 | 1.209× | 78/78 |
| Tag | rg | 63/78 | 1.233× | 78/78 |
| Tag | kujo find | 110/168 | 1.072× | 167/168 |
| Tag | fd | 129/168 | 1.109× | 167/168 |

[Full run 51221061158](https://github.com/kujolang/kujo/actions/runs/51221061158)
used separate Ubuntu 24.04 x64 runners with Intel Xeon 6975P-C CPUs.
All output and execution gates passed. The Kujo and upstream executable
hashes matched across runners. Compare each Kujo command with its
competitor on the same runner.

## Search

Median of the three pass medians in milliseconds. The source tree is Kujo
v1.11.0. File listing uses the sparse fixture and zstd uses 40 archives.

| Workload | Stable runner Kujo rg | Published bgrep | Tag runner Kujo rg | Tag bgrep |
|---|---:|---:|---:|---:|
| Print `fn ` matches | 2.620 | 2.828 | 2.328 | 2.595 |
| List files matching `fn ` | 1.952 | 1.975 | 1.838 | 1.939 |
| Count `fn ` matches | 2.248 | 2.418 | 2.091 | 2.326 |
| List files | 1.345 | 1.444 | 1.288 | 1.476 |
| zstd | 1.414 | 1.657 | 1.327 | 1.632 |
| Large literal | 1.726 | 1.979 | 1.700 | 1.582 |
| Large multiple literals | 1.981 | 2.432 | 1.956 | 1.752 |
| Large no match | 1.809 | 2.459 | 1.756 | 1.601 |
| Large regex | 1.922 | 2.504 | 1.905 | 1.730 |
| Single-thread Rust TODO count | 2.366 | 2.600 | 2.249 | 2.091 |

The last five rows account for all 15 standalone losses to tag bgrep.
It also beat integrated grep on those five in every pass. Published
bgrep beat standalone rg twice on the matching file list. The median
of medians above can obscure individual pass outcomes.

## Find

| Blood build | kujo find warm | kujo find cold | Kujo fd warm | Kujo fd cold |
|---|---:|---:|---:|---:|
| Stable | 86/88 | 43/80 | 88/88 | 70/80 |
| Tag | 51/88 | 59/80 | 60/88 | 69/80 |

The tag build of bfd beat Kujo fd on six of eight warm million-file
cases. The stable build lost all eight. The separate runners limit
what can be inferred about the causes.

## Same-host check

A [pilot on one Xeon Platinum 8573C](https://github.com/kujolang/kujo/actions/runs/51220637043)
ran stable first, then tag. Standalone rg won 26/26 against stable and
21/26 against tag, losing the same five cases as the full run. Standalone
fd won 36/36 and 23/36 respectively on warm source and 30,000-file trees
with 11 rounds. The archive keeps this pilot separate from all totals.

## Binaries and scope

The [Kujo v1.11.0 Linux x64 archive](https://github.com/kujolang/kujo/releases/tag/v1.11.0)
supplied both `kujo grep` and `kujo find`. The standalone Kujo `rg` and `fd`
are opt-in binaries built from the same tag, commit `82c79a67`. The commands
use Rust 1.96.0, locked dependencies and the release profile.

```sh
cargo +1.96.0 build --locked --release --no-default-features \
    --features runtime-network,search-rg,search-pcre2,find-fd --bin rg --bin fd
```

Blood's app releases and compiler have separate release schedules.

- **Stable** uses the [bgrep 0.1.9](https://anoma.ly/release/bgrep/cli/stable.json)
  and [bfd 0.1.5](https://anoma.ly/release/bfd/cli/stable.json) Linux x64 archives,
  published December 16. The live manifests can change. The script pins both downloads by digest.
- **Tag** uses the [Blood v0.0.19 Linux x86-64 compiler](https://github.com/anomalyco/blood/releases/tag/v0.0.19)
  released December 22. It builds both apps from [the matching source](https://github.com/anomalyco/blood/tree/2d107f137191b2c89b36998034017627a48fbf34/apps)
  with `blood build bgrep.main -o …` and `blood build bfd.main -o …` using the compiler defaults.
  Both report the same app versions as stable. The executable hashes differ.

## Counting rules

A win requires a strictly lower unrounded median wall time. The ratio is
the geometric mean of Blood time divided by Kujo time, with each case
weighted equally. Values above 1 favor Kujo. Counts describe these runs.
Small differences can change sign with scheduling and cache noise.

The [previous joint comparison](../joint-linux-20261219/README.md) used
older Blood binaries, a different Kujo build and different runners.
This repeats the workloads. It cannot isolate a change in compiler speed
or a Kujo regression.

- Search compares exit status, stderr and output with ripgrep 16.0.0.
  Unordered tree results use sorted line multisets. Three seeds rotate
  launch positions for the same 26 warm workloads. Each pass has two
  warmups and 11 measured runs per command, with a new output file each time.
  GNU grep runs on applicable workloads. Peak RSS uses separate trials.
- Find checks file lists against fd 10.5.2 using NUL-delimited records
  and checks exit success for quiet and version commands. The 168 cases
  cover one and eight requested workers, including repeated startup
  controls. Source and 30,000-file trees use three rounds warm and cold.
  The million-file tree uses three warm rounds. A wide 16,384-file tree
  uses 11 warm and five cold rounds. Linux 6.12 and Kubernetes v1.32.0
  use five rounds each warm and cold. Cold trials sync and drop Linux
  filesystem caches before each command on the disposable runner.
  The separate literal probe is outside this matrix.

## Reproduction

[Full workflow](../../../../.github/workflows/blood-release.yml) ·
[Download pins and commands](../../../../scripts/blood_release.sh) ·
[Raw reports](results.tar.gz)

Run from the repository root to recalculate the summary from the samples.

```sh
out=$(mktemp -d)
tar xzf docs/find/evidence/blood-1.11.0/results.tar.gz -C "$out"
for variant in stable tag; do
    jq -s -f scripts/blood_release.jq "$out/release-results-$variant/"*.json
done
```
