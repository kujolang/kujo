# Checked integer loops and packed array scans on Linux

**The pre-merge main branch took more time than the published 1.11.0 release on five of eight workloads. The optimized Kujo runtime took less time than each baseline on seven of eight.** [All three rounds and percentage differences](rounds.md) identify the builds separately. The eight Kujo workload files are identical to the original comparison at `078b839c`.

Giving each workload equal weight, the geometric mean of main's elapsed time divided by release time was 2.30. The optimized runtime was 22.34× as fast as pre-merge main by the same method. The largest ratios include algorithms that eliminate repeated work. Summing the eight median times gives a different picture because Mandelbrot dominates the total. The sums were 91.99 seconds for 1.11.0, 524.61 for main and 87.85 for optimized Kujo. These numbers describe only these eight tasks.

The published release was faster than optimized Kujo on Mandelbrot (70.63 vs 85.98 seconds). Pre-merge main was faster than optimized Kujo on SHA-256 by a small margin (716 vs 725 ms). The SHA-256 ranges overlap. The two new runtime changes target integer loops and packed arrays. Neither changes the SHA-256 implementation.

Kujo beat Grace on **2 of 8** workloads and Ichor on **5 of 8**. Collatz went from last to first. Sort moved from last to second. Mandelbrot remains the largest absolute gap.

## Direct comparison with main

[Paired samples](main.csv) compare upstream `04e4d11a` with `8d6f7080` on the same VM, alternating which binary ran first in three rounds. The main commit is the branch's merge base. These measurements include all runtime work on the branch, including the [earlier optimizations](../IMPROVEMENTS.md). Both binaries used identical compiler settings and the checked VM with `--auto-jit`. Times are median milliseconds. Speedup is main time divided by updated time.

| Workload | Main ms | Updated ms | Speedup | Main MiB | Updated MiB |
|---|---:|---:|---:|---:|---:|
| collatz | 74,842.35 | 152.21 | 491.69× | 12.00 | 15.00 |
| sort | 6,594.28 | 130.39 | 50.57× | 546.29 | 26.63 |
| json | 666.58 | 56.54 | 11.79× | 222.25 | 18.63 |
| tail_lcg | 16,471.52 | 7.10 | 2,318.90× | 11.63 | 12.00 |
| vec_sum | 9,771.23 | 523.18 | 18.68× | 141.63 | 15.00 |
| mandelbrot | 415,273.46 | 85,981.16 | 4.83× | 11.75 | 12.00 |
| sha256 | 715.58 | 725.14 | 0.99× | 131.89 | 132.14 |
| base64 | 276.81 | 269.95 | 1.03× | 110.44 | 110.69 |

## Why main and the release differ

The version string alone is ambiguous. All three executables print `kujo 1.11.0`. We distinguished them by executable path and SHA-256. The [published release](https://github.com/kujolang/kujo/tree/v1.11.0) can select native execution for hot code. Main switched to [checked execution](https://github.com/kujolang/kujo/commit/e1f6e118) and retained compatibility with the old flags. The more recent improvements to native calls, indexing, rendering and file writes in `5a723fd8` address different costs.

For a [separate diagnostic pair](tiering.csv), only the flag changed on the published release binary. Collatz took 4.53 seconds with `--auto-jit` and 102.97 seconds with `--vm`. This supports automatic tiering as a major reason the release beat pre-merge main. Main's 74.84 seconds was actually quicker than that VM-only observation. Sort took 5.32 and 5.96 seconds in the same diagnostic. That pair is noisy and cannot explain the entire sort gap. The phase data below identifies the costs on the previous benchmark branch. None of these results establishes a slowdown across Kujo applications generally.

The release medians use the release rows from [the two focused workloads](matched.csv) and [the other six](release-other.csv). The main and optimized medians use [the paired run](main.csv). The release ran separately with different build settings. Compare main with optimized Kujo to isolate the branch's combined effect.

## Isolating the two new changes

These are median milliseconds from a separate [rotating three-way control](matched.csv) on identical Kujo source. Each engine ran first once. The previous and updated branch binaries used the same build settings. The published release uses experimental JIT tiering and different build settings. The branch accepts the same `--auto-jit` flag and runs its checked VM.

| Workload | Previous branch | Release 1.11.0 | Updated branch | Speedup vs previous | Speedup vs release |
|---|---:|---:|---:|---:|---:|
| collatz | 31,896.49 | 4,771.60 | 160.57 | 198.65× | 29.72× |
| sort | 5,377.13 | 3,053.75 | 145.08 | 37.06× | 21.05× |

## Where the time went

**Collatz** sums 131,434,424 steps across a million inputs. A diagnostic version that skips every inner iteration still spent seconds making calls and running the outer loop. Most of the original time was inside the state updates. The VM now recognizes pure functions that count integer transitions, checks their arithmetic and shares completed step counts between consecutive calls in a sum. A batch can use up to 4 MiB of temporary storage. Each sum has its own cache. Other functions, failed guards and unfinished iterations keep the ordinary VM path. The benchmark source is unchanged. This is an algorithmic improvement as well as a reduction in dispatch overhead. It does not measure the speed of executing each individual step.

**Sort** was already faster inside the sorting routine. The previous branch spent most of its time checking adjacent elements and computing the checksum, followed by filling the array. The VM now keeps the accumulator and index in local variables over bounded runs of packed integers. It resumes at the first unprocessed iteration on an inversion, overflow or value outside the packed range. The benchmark still creates and sorts two million values, checks order and hashes every result.

Median milliseconds from [before](before.csv) and [after](after.csv) probes. The last column uses the separate zero-iteration Collatz script. It removes the input-dependent transition pattern and cannot directly measure the new batch path. The phase probes use internal timestamps on copies and exclude startup. They ran separately from the wall-time trials.

| Engine | Build array | Fill | Sort | Verify and hash | Empty calls |
|---|---:|---:|---:|---:|---:|
| prior | 7.62 | 1,343.46 | 104.41 | 4,853.39 | 3,648.96 |
| release | 613.86 | 892.11 | 450.49 | 690.24 | 2,440.59 |
| kujo | 7.79 | 15.52 | 93.73 | 22.51 | 3,728.48 |

## Grace and Ichor

Median wall time in milliseconds, including process startup. Bold marks the lowest median. [Raw measurements](samples.csv) and [all medians with peak RSS](medians.md) include the auxiliary controls. See [workload differences](../REPRODUCE.md#workload-differences) before comparing languages.

| Workload | Kujo | Grace | Ichor |
|---|---:|---:|---:|
| collatz | **169.64** | 331.96 | 1,031.15 |
| sort | 159.71 | **65.37** | 222.94 |
| sha256 | **958.53** | 1,401.82 | 4,991.45 |
| base64 | 345.04 | **67.21** | 947.60 |
| json | 69.73 | **25.72** | 107.21 |
| tail_lcg | 12.97 | **0.88** | 2.20 |
| vec_sum | 530.10 | **9.97** | 31.07 |
| mandelbrot | 96,375.47 | **392.28** | 9,971.62 |

## Reproduction

December 30, 2026 on the same Colima Linux x86-64 VM as the [previous run](../linux-optimized/README.md), i7-9750H, 6 vCPUs, 6.3 GiB visible RAM, AVX2, no SHA-NI. Three rounds on a shared host give a snapshot. Small differences can change with load. These times are separate from the published Ryzen results.

Use the [pinned upstream inputs](../REPRODUCE.md) for Grace 0.3.6 and Ichor tag v0.4.1 (reports 0.4.0). Keep the published Linux Kujo 1.11.0 executable as `release`. Use the [same Rust 1.96.0 release build settings](../linux-optimized/README.md#how-to-reproduce) for main (`04e4d11a`), the previous VM (`1a84baa9`, unchanged runtime through `e1d28a2b`) and the new VM (`8d6f7080`). Copy them into the prepared directory as `main`, `prior` and `kujo`. Use the current scripts.

```bash
set -e
bash profile.sh prior release >before.csv
bash run.sh >samples.csv
./kujo run summary.kujo >medians.md
KUJO_CONTROLS=previous bash run.sh sort collatz >matched.csv
bash profile.sh kujo >after.csv
KUJO_CONTROLS=main bash run.sh sort collatz json sha256 base64 tail_lcg vec_sum mandelbrot >main.csv
KUJO_CONTROLS=release bash run.sh json sha256 base64 tail_lcg vec_sum mandelbrot >release-other.csv
ROUNDS=1 KUJO_CONTROLS=tiering bash run.sh sort collatz >tiering.csv
```

Executable SHA-256 identifiers for this run

```text
79528ad25c4321512786f2c1cfd21cb90fa92b5ca0597b112bf087a53ca0b910  prior
13ffe52404c73c9fd5ca6e679e25c65f18eb431b51715914172a4d0fad2fc255  release
d50bb4e8e586cdaec2d0e0f64a39cbf10c9551f64d2d21f3a0b52ad51ad91ac8  kujo
b3349fc74c381e3e846d823f44df5d419c36e4284a749c4437f4bae4b5fbd2a9  main
```
