# Floating-point execution on Linux

On December 30, 2026 we compared Kujo main f0f5979b with 6bc9f66e on the same six-vCPU Intel Core i7-9750H Colima VM as the previous runs. Both binaries ran unchanged source with experimental `--auto-jit`. The optimization runs in the checked bytecode VM. Grace 0.3.6 and Ichor v0.4.1 used their release compilers. Ichor's compiler reports 0.4.0.

## Full-size comparisons

Each cell gives the median process time in milliseconds and median peak RSS in MiB. Each engine ran once in each position over four rounds. The two columns use the midpoint of the middle pair independently. [All 48 runs](compare.csv) passed the original output checks, including Ichor's different N-body energy precision.

| Workload | Main | Updated Kujo | Grace | Ichor | Kujo speedup |
|---|---:|---:|---:|---:|---:|
| Mandelbrot | 77,198.56 / 12.13 | 69,890.02 / 12.06 | 311.91 / 1.00 | 8,123.16 / 1.75 | 1.10× |
| Spectral norm | 428,026.77 / 13.39 | 47,228.51 / 13.35 | 380.78 / 1.00 | 4,610.66 / 1.88 | 9.06× |
| N-body | 551,716.79 / 12.44 | 51,201.98 / 12.63 | 417.23 / 1.00 | 4,083.57 / 1.75 | 10.78× |

N-body and spectral norm spend much of their time on indexed reads, products and divisions. Ordinary execution repeatedly moves these operands through general runtime values. The new loop path copies eligible arrays into contiguous f64 storage once per batch and keeps intermediates in numeric registers. Mandelbrot already had a fast path for short scalar expressions and does little array work. Its smaller gain is consistent with that difference. Both native competitors still lead on all three workloads. See the [workload definitions](../linux-17/README.md) for algorithm and precision differences.

## Application checks

The first VM-only trial left imported scoring functions largely unchanged. Kujo loads those modules through the tree-walking interpreter. We added a guarded reduction for a sum of indexed products there as well. These measurements cover production functions with synthetic data, excluding model calls, worker processes and network access.

| Module and workload | Main ms | Updated ms | Result |
|---|---:|---:|---:|
| Spectre vector_score, 1,500 comparisons of 128 components | 424.15 | 43.34 | 9.79× faster |
| Kujo RAG dot_product and cosine_similarity, 96 pairs of 768 components | 824.88 | 390.29 | 2.11× faster |
| Fence zone summary | 140.75 | 142.98 | 1.6% longer |
| RunLedger report | 1,660.74 | 1,655.84 | 0.3% shorter |

[All 80 outputs](apps.csv) matched byte for byte within each workload using the existing timestamp normalization. Ten rounds alternated which binary ran first. The reporting controls have overlapping timing ranges. Their results do not show a consistent performance change.

## Reproduction

Use the compiler bootstrap and Rust 1.96.0 build settings from the [previous Linux setup](../linux-fills/README.md#reproduction) with the two Kujo revisions above. Build the main and kujo binaries and bootstrap both other compilers in SCRATCH. From this directory, specify absolute paths to local checkouts of the four applications. The preparation scripts export the exact module revisions. Spectre requires access to its local repository.

```bash
set -euo pipefail
bash prepare-apps.sh "$SCRATCH" "$RAG" "$SPECTRE"
(cd ../linux-fills && bash prepare-apps.sh "$SCRATCH" "$FENCE" "$LEDGER")
cp ../linux-fills/apps.sh ../{prepare.sh,prepare-extra.sh,run.sh,mandelbrot.kujo,spectral_norm.kujo,nbody.kujo} "$SCRATCH/"
cd "$SCRATCH"
bash prepare.sh
bash prepare-extra.sh
APP_ROUNDS=10 bash apps.sh rag spectre fence runledger >apps.csv
for r in 1 2 3 4; do
    KUJO_CONTROLS=four FIRST_ROUND=$r ROUNDS=$r bash run.sh mandelbrot spectral_norm nbody >"final-$r.csv"
done
awk 'FNR == 1 && NR != 1 { next } { print }' final-{1,2,3,4}.csv >compare.csv
```

For the measured run we limited the preparation scripts in scratch to these three programs. The source extraction, release flags and timer are unchanged.
