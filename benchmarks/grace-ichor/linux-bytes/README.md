# Byte buffers on Linux

On December 30, 2026 we compared main at 91771d00 with da43ddbe on the same six-vCPU Intel Core i7-9750H Colima Linux VM as the previous rounds. The guest exposed AVX2 and SSE4.2. Grace used 0.3.6 and Ichor used tag v0.4.1 (compiler banner 0.4.0). Both Kujo binaries ran the unchanged programs with experimental `--auto-jit`. The optimizations run in the checked VM and shared builtins.

## Four balanced rounds

Cells give median elapsed milliseconds / median peak RSS in MiB for the full process, including input construction. Each engine ran in each position once. The two medians use the middle pair independently. All [48 runs](compare.csv) passed the original checksum checks. The CSV labels the updated binary `auto-jit`.

| Workload | Main | Updated Kujo | Grace | Ichor | Main / updated time |
|---|---:|---:|---:|---:|---:|
| CRC32C, 100 MB | 344476.08 / 198.87 | 363.57 / 107.81 | 117.96 / 95.34 | 164.51 / 96.88 | 947.5× |
| Sieve, 50 million bytes | 161414.81 / 105.35 | 1465.97 / 60.29 | 1266.61 / 47.63 | 1588.43 / 49.24 | 110.1× |
| Base64, 32 MiB round trip | 326.87 / 110.94 | 280.84 / 110.93 | 106.52 / 74.66 | 793.55 / 76.18 | 1.16× |

Repeated VM calls and indexing dominated CRC32C. Kujo now checks the whole table before dispatching Castagnoli updates to the CRC32C library. Input construction still matters. A diagnostic run ending after allocation alone took 276–286 ms on the first candidate, so the final version also handles unequal zero blocks and sparse modular fills. The sieve uses bounded strided writes and equality scans. Large shared byte concatenations avoid an extra allocation.

Grace led all three medians. Kujo finished ahead of Ichor on Base64 and the sieve. The sieve order against Ichor split two rounds each. Short timings fluctuated substantially. The first Base64 round took over a second for Kujo. We kept it and ran [12 additional balanced Base64 rounds](base64.csv) separately. Medians were 535.02 ms for main, 483.74 ms for Kujo, 131.05 ms for Grace and 1383.23 ms for Ichor. Kujo beat main in seven of those twelve rounds. The application checks below give clearer evidence for the codec change.

## Application checks

[Ten alternating rounds](apps.csv) per workload compared both Kujo binaries and checked output byte for byte. The inputs use the 662,956-byte VM source from 91771d00. These are production module functions exercised offline and a separate file check. They exclude application startup beyond the driver and imports, network access and external services.

| Workload | Main ms | Updated ms | Speedup |
|---|---:|---:|---:|
| Fence utf8_byte_length, 32 calls | 83.61 | 41.33 | 2.02× |
| ReaderSignal utf8_size, 32 calls | 44.18 | 23.40 | 1.89× |
| File CRC32C and newline offsets | 2416.43 | 14.86 | 162.6× |

Both modules returned 21214592 bytes across 32 calls. An independent bitwise checksum and byte scan confirmed CRC32C 2008950653, 14767 newlines and offset sum 5077236808.

## Reproduction

Use the [same compiler preparation](../README.md) with Grace f70bf317 and Ichor dd901a18. Build each Kujo revision with Rust 1.96 and system OpenSSL, setting `CARGO_PROFILE_RELEASE_LTO=false`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` and `OPENSSL_NO_VENDOR=1`. Run `cargo build --locked --release --no-default-features --features runtime-network --bin kujo` and copy each executable to scratch as `main` and `kujo` respectively. From this directory run the following with an absolute scratch path.

```bash
set -euo pipefail
bash prepare-apps.sh "$SCRATCH" "$FENCE" "$READERSIGNAL"
cp ../{prepare.sh,prepare-extra.sh,run.sh,base64.kujo,crc32c.kujo,sieve_50m.kujo} "$SCRATCH/"
cd "$SCRATCH"
bash prepare.sh
bash prepare-extra.sh
APP_ROUNDS=10 bash apps.sh fence readersignal checksum >apps.csv
for r in 1 2 3 4; do
    KUJO_CONTROLS=four FIRST_ROUND=$r ROUNDS=$r bash run.sh base64 sieve_50m crc32c >"pass-$r.csv"
done
awk 'FNR == 1 && NR != 1 { next } { print }' pass-{1,2,3,4}.csv >compare.csv
KUJO_CONTROLS=four ROUNDS=12 bash run.sh base64 >base64.csv
```

We restricted preparation in scratch to the three programs under test. The release flags, sources and timer were unchanged. Main advanced to 2256c942 during the comparison. Its networking changes were integrated after timing, keeping both measured revisions fixed.
