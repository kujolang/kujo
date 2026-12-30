# Kujo, Grace and Ichor across 17 Linux workloads

[All time and memory medians](medians.md) · [Nine new workloads](extra.csv) · [Previous eight](../linux-numeric/samples.csv) · [Kujo report generator](report.kujo)

Optimized Kujo led **2 of 17** on this VM, Collatz and SHA-256. It also beat Ichor on Base64, JSON array counting and standard sort. Grace and Ichor both finished ahead of Kujo on the nine additional workloads. These results describe the tested programs and their libraries. They cannot predict performance across general applications.

## Where a small change helped

The strongest lead for compiler work is [array churn](../churn.kujo). A [separate experiment](probes.csv) kept the same 500 array constructions, 500 million values and sum. The original expression is `(i * 17 + r) % 997`. Starting each pass with `x = (r + 980) % 997` and updating `x = (x * 1 + 17) % 997` before each store generates the same sequence. This form fits the [existing packed multiply-add loop](../../../src/vm/local_ops/packed_math.rs). The multiplication by one makes the compiler sensitivity visible.

| Diagnostic | Original median | Alternate median | Speedup |
|---|---:|---:|---:|
| Churn, 5 passes | 2,850.80 ms | 149.92 ms | 19.02× |
| Churn, 500 passes | 259,652.43 ms | 11,569.22 ms | 22.44× |
| Spectral norm, N=200 | 5,266.17 ms | 3,819.35 ms | 1.38× |

All three full-size alternate runs produced 248999187750. The alternate median was close to Ichor's 11,646.28 ms, with overlapping ranges in separate trials. The main table retains the original direct formula. Test general support for modular addition and induction variables in packed fills, with guards for signed remainder, overflow and observable intermediate states. Validate against application code before adopting it.

The smaller spectral test advanced the denominator by the difference of successive triangular numbers. Both forms gave 1274223601 at N=200. No full-size spectral speedup is inferred. The [probe script](../probe-extra.sh) runs these diagnostics separately.
## What to investigate

1. **Profile indexed numeric loops.** N-body and spectral norm account for most of the time in the new Kujo suite. Count dispatches and allocations on small representative loops before changing the VM. Measure repeated float array reads and writes, mixed integer and floating arithmetic, division and square root independently. The existing [float plan](../../../src/vm/local_ops/float.rs) covers short expressions with local operands. A broader plan would need to preserve operation order, bounds checks, type changes and error exits.
2. **Measure memory per dictionary entry.** The integer map peaked at about 446 MiB against 18.5 MiB for Grace and 20.3 MiB for Ichor. Separate capacity, key and value storage, growth and removal costs with a memory profile. Compare a real indexing or aggregation job before changing the representation. RSS alone cannot attribute the cost to one of these.
3. **Test byte-buffer operations and library coverage.** The sieve and fill/sum exercise many byte accesses. Check whether a typed loop for contiguous and strided byte operations benefits real file processing. CRC32C separately illustrates a missing library primitive. The Kujo implementation uses a software lookup table while the native entries use accelerated library calls. A portable, hardware-dispatched CRC32C API would make sense if real workloads need it.
4. **Distinguish library sort from user-written quicksort.** The fast standard sort already uses a native sort for eligible packed buffers. The Hoare implementation repeatedly compares and swaps indexed values in Kujo. Preserve the algorithm for this test. Prefer the standard sort in applications that only require an ordered result.

## What was measured

December 30, 2026 on the same Intel i7-9750H Colima Linux 6.8.0-117-generic x86-64 guest, six vCPUs, 6.3 GiB visible RAM, AVX2 and no SHA-NI. The screenshot used a different Ryzen CPU. No published wall times enter this table. The shared host introduces noise, particularly for short processes. Three observations per engine show direction, with limited precision.

- The nine additions used a fresh Linux release build of **main at `be12f728`**, SHA-256 `30f2627a94be7442a27f9c26bb39f03dd2780ea4ee59fb978e2d89c0a3614953`. The earlier eight are the [verified optimized measurements](../linux-numeric/README.md) from the same VM at `8d6f7080`. Git shows no differences in `src`, `Cargo.toml` or `Cargo.lock` between those commits. Both builds identify as 1.11.0 and run the checked VM with the compatibility flag `--auto-jit`. The published 1.11.0 artifact is a different binary.
- Each new workload ran once per sweep, with three sweeps and a rotating start order. The timer measures a complete process, including startup and input construction, and reports peak RSS in KiB. Programs ran sequentially. The runner rejects nonzero exits and incorrect outputs. The combined report checks 153 primary samples and ignores the previous 12 auxiliary controls. The raw files preserve run order.
- The [pinned Grace driver](https://github.com/egoist/grace/blob/f70bf317bf4245f1bfd6d8107bd5efdad660384f/bench/vs_ichor.py) defines the inputs and expected outputs. Grace 0.3.6 and Ichor tag v0.4.1 (reports 0.4.0) were compiled inside the guest. Mapint corresponds to hashmap in the graphic, and quicksort_2m to quicksort.

## Port differences

| Case | Timed Kujo implementation |
|---|---|
| churn | Allocate, fill and sum 500 fresh arrays of one million values. The VM may pack local ranges. The nominal 4 GB refers to the upstream i64 payload, not measured Kujo allocation volume. |
| heap | A binary max heap in Kujo with one million pushes and one million pops. Verify descending order and the rolling checksum. The other programs call library heaps. |
| mapint | One million integer-key inserts, one million successful reads, 500,000 removals and a final size check. Kujo starts with an empty dictionary. The others reserve capacity. |
| quicksort_2m | Hoare partition with a midpoint pivot. A stack of index pairs defers the larger partition, keeping mutations local to one array. The standard sort is never called. |
| sieve_50m | A 50 million byte buffer, strided composite marking and full scan. |
| sum_proved | Write then read all 100 million values. Kujo uses a contiguous byte buffer because the values fit in 0–255 and generated ranges are capped at one million elements. Upstream uses i64. This is a result and element-count comparison, not equal memory traffic or evidence of bounds-check removal. |
| crc32c | Generate a Castagnoli table, build the same 100 MB input, touch every 4096th byte and process every byte in Kujo. |
| spectral_norm | N=2000, ten iterations and all 40 products. Use the Grace driver's parity source, as the standalone source uses 2500. Kujo allocates each output and inlines matrix element evaluation. |
| nbody | Five bodies and five million steps. Kujo and Grace round the two energies at 1e9 and return -338158298. Ichor truncates at 1e8 and returns -33815829. Verify each against its own upstream value. |

Kujo builds zero-filled buffers by doubling and concatenating byte sequences. Temporary storage and setup are included. See the [earlier port notes](../REPRODUCE.md#workload-differences) and [optimized VM changes](../IMPROVEMENTS.md) for the other eight.

## Reproduce

Follow the [pinned clone and bootstrap instructions](../REPRODUCE.md) through building the Grace and Ichor compilers. Use the [matched Rust 1.96.0 build settings](../linux-optimized/README.md#how-to-reproduce) at `be12f728` for Kujo. Put the resulting binary, benchmark scripts and Kujo files in the scratch directory alongside both compiler checkouts.

```bash
set -eo pipefail
bash prepare-extra.sh
bash run-extra.sh | tee extra.csv
bash probe-extra.sh >probes.csv
```

For a smoke test use `ROUNDS=1 bash run.sh mapint`. To refresh the original eight as well, run `bash prepare.sh` followed by `bash run.sh >samples.csv`. To regenerate the combined report, use the checked-in directory layout with the new file at `linux-17/extra.csv` and the earlier file at `linux-numeric/samples.csv`. From `linux-17`, run `kujo run report.kujo >medians.md`.
