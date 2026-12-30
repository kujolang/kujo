# Packed array fills and sparse integer dictionaries

On December 30, 2026, we reran the two affected workloads from the [17-case comparison](../linux-17/README.md). Both Kujo binaries used the original scripts and `run --auto-jit`. The checked VM handles the new fill path. No manual rewrite of the recurrence was needed.

## Four-way comparison

Each cell shows median elapsed milliseconds / median peak RSS in MiB. Lower is better. [All 32 samples](compare.csv) passed the output checks against Grace's published checksums. The four rounds rotate the order so that each engine runs in each position once. Medians average the middle two measurements independently.

| Workload | Kujo main bdb7b1bd | Kujo 4bb6cb1f | Grace 0.3.6 | Ichor v0.4.1 |
|---|---:|---:|---:|---:|
| [Array churn](../churn.kujo) | 294,203.92 / 18.88 | 1,846.98 / 18.94 | 1,084.63 / 7.57 | 12,615.02 / 9.41 |
| [Hash map](../mapint.kujo) | 4,772.97 / 446.41 | 4,052.79 / 110.63 | 147.50 / 18.48 | 364.78 / 20.35 |

Array churn ran 159.3× faster than main across 500 million indexed writes. Kujo beat Ichor but still took 1.70× Grace's time. The map used 75.2% less peak memory and took 15.1% less time than main. It still took about 11× Ichor's time and 27× Grace's. The memory improvement applies to sparse integer keys with integer values. Borrowed access can materialize boxed values as described in the [architecture notes](../../../docs/ARCHITECTURE.md#modular-array-fills-and-sparse-integer-dictionaries).

## Application checks

The [first three rounds](apps.csv) included substantial timing variation, so we ran [ten more rounds](repeat.csv) alternating which binary went first. The table uses those ten rounds alone, in the same units as above. All 104 application outputs matched their respective controls byte for byte after fixing record dates and normalizing RunLedger's report timestamp.

| Application | Main | Updated | Change in median time |
|---|---:|---:|---:|
| Fence zone summary, 3,500 violations | 151.36 / 15.73 | 154.17 / 15.50 | +1.9% |
| RunLedger report, 1,150 records | 1,791.33 / 28.19 | 1,819.16 / 28.00 | +1.6% |
| Source line index | 746.19 / 118.70 | 622.65 / 72.00 | −16.6% |
| Shift coverage | 839.67 / 15.06 | 19.82 / 14.81 | −97.6% |

The first two use unmodified application modules with synthetic inputs. Both were slightly slower at the median with overlapping ranges. There is no demonstrated speedup for those reporting workflows.

The last two are new tools designed to exercise the changed paths. The source index mapped line starts across 186,855 lines of actual Kujo Rust source. All 94 lookups matched an independent byte-counting awk scan. Peak RSS fell 39.3%. The scheduling tool built three annual minute calendars and counted shifts across midnight at fixed offsets. Each office accounted for all 2,004 minutes. These results depend on the algorithms used here.

## Reproduction

We ran one child at a time on the same six-vCPU Colima Linux x86-64 VM (Intel Core i7-9750H, kernel 6.8.0-117-generic). Grace's measure.c times the whole process including startup and reports peak RSS in KiB. Shared host activity can affect these results.

1. Follow the two compiler bootstrap steps in [REPRODUCE.md](../REPRODUCE.md) in a scratch directory. Stop before the Kujo release download. Ichor's v0.4.1 tag reports 0.4.0.
2. In separate Kujo checkouts at bdb7b1bd and 4bb6cb1f, build with Rust 1.96.0 and system OpenSSL. Copy target/release/kujo to the scratch directory as main and kujo respectively.

```bash
OPENSSL_NO_VENDOR=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  cargo build --locked --release --no-default-features --features runtime-network --bin kujo -j 5
```

3. From this directory, set SCRATCH to that absolute path and FENCE and LEDGER to local checkouts of kujolang/fence and kujolang/runledger. The preparation script pins their source revisions. Use a Kujo checkout containing the baseline history.

```bash
set -euo pipefail
bash prepare-apps.sh "$SCRATCH" "$FENCE" "$LEDGER"
cp apps.sh ../{run.sh,prepare-extra.sh,mapint.kujo,churn.kujo} "$SCRATCH/"
cd "$SCRATCH"
bash prepare-extra.sh
KUJO_CONTROLS=four ROUNDS=4 bash run.sh mapint churn >compare.csv
bash apps.sh >apps.csv
APP_ROUNDS=10 bash apps.sh >repeat.csv
```
