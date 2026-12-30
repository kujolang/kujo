# Sparse integer dictionaries on Linux

On December 30, 2026, we reran [mapint](../mapint.kujo) against main eebb8a39, Grace 0.3.6 and Ichor v0.4.1. The script still inserts a million entries, sums one million lookups and removes half a million keys. All programs returned 1500006000000.

## Four-way results

Kujo ran **5.07× faster** than the incoming main and used **29.8% less peak memory**. It still took 1.98× Ichor's time and 4.58× Grace's. This is one workload.

| Build | Median ms | Median peak MiB |
|---|---:|---:|
| Grace | 159.00 | 18.49 |
| Ichor | 367.44 | 20.32 |
| Updated Kujo 5c5025ba | 728.34 | 77.69 |
| Kujo main eebb8a39 | 3,693.44 | 110.63 |

[All 48 process samples](compare.csv) used the same six-vCPU Intel Core i7-9750H Colima VM. The first four balanced rounds showed large outliers, so we added eight more rounds and retained every observation. Each column averages the middle two sorted measurements. The timer includes process startup. Both Kujo binaries used experimental --auto-jit with checked VM execution. Compilers and flags match the previous setup below.

## Where time went

The compiler already emitted a guarded rebind for remove. But the checked VM's local loop handled array accumulation only, could not keep a newly declared modular key in the loop, and returned to normal dispatch for sparse writes and removal. The native programs also start with capacity for a million entries. Kujo started with an empty dictionary and repeatedly grew its table.

[Four alternating rounds](phases.csv) timed the three loops independently with [time_us](phases.kujo). Medians in ms include key arithmetic. The removal phase includes the immediate dictionary rebind. These diagnostics exclude startup and teardown, so their sum need not match process timings.

| Phase | Main | Updated |
|---|---:|---:|
| Insert | 1,402.94 | 418.10 |
| Lookup and add | 1,266.61 | 196.25 |
| Remove | 974.90 | 109.13 |

The largest absolute reduction came from lookups. Insertion remained the most expensive phase. The following [separate four-round run](stages.csv) interleaved the four Kujo builds to measure each change on the same script. Each build ran once in each position.

| Build | Change | Median ms | Median peak MiB |
|---|---|---:|---:|
| main eebb8a39 | Baseline | 3,682.33 | 110.69 |
| first 21244ca9 | Checked local operations and private pair reuse | 1,457.37 | 110.38 |
| spans 45abc5ba | Batch bounded counting loops | 798.95 | 110.37 |
| kujo 5c5025ba | Reserve proven distinct keys and discard unused removal results | 656.43 | 77.63 |

## Application checks

[Ten alternating rounds](apps.csv) used the [same pinned modules, drivers and fixtures](../linux-fills/README.md#application-checks). Each driver produced byte-identical output across builds after the existing timestamp normalization. All 94 byte offsets also matched an independent awk scan.

| Workload | Main ms | Updated ms | Change in median time |
|---|---:|---:|---:|
| Fence zone summary | 133.42 | 132.53 | −0.7% |
| RunLedger report | 1,503.33 | 1,527.01 | +1.6% |
| Source index | 497.97 | 454.49 | −8.7% |
| Shift coverage | 16.36 | 16.55 | +1.2% |

The source index exercises sparse writes over real source text and showed a lower median despite two slower outliers. The existing Fence and RunLedger modules primarily use string keys. Their timing ranges overlap, with no clear general speedup. Shift coverage provides a separate array control.

## Reproduce

Use the [previous setup](../linux-fills/README.md#reproduction) with the four Kujo revisions and binary names in the build table above. Keep the baseline history for the source fixture. Copy phases.kujo, phases.sh and stages.sh beside run.sh and the binaries. Run from the scratch directory with Bash 4 or later.

```bash
set -euo pipefail
KUJO_CONTROLS=four ROUNDS=12 bash run.sh mapint >compare.csv
bash phases.sh >phases.csv
bash stages.sh >stages.csv
APP_ROUNDS=10 bash apps.sh >apps.csv
```
