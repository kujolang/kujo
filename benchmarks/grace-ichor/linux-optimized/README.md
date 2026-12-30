# Optimized Kujo vs Grace and Ichor on Linux

Kujo beat Grace on **1 of 8** workloads and Ichor on **3 of 8**. JSON array counting moved from last to second. Grace led every workload except SHA-256.

## Median time in milliseconds

Lower is better. Bold marks the fastest of the three interleaved entries. The final column is a separate rerun of the published Kujo binary on the same VM.

| Workload | Optimized Kujo | Grace | Ichor | Kujo 1.11.0 release |
|---|---:|---:|---:|---:|
| sha256 | **835.77** | 1,194.41 | 4,136.91 | 930.67 |
| base64 | 310.75 | **57.50** | 875.83 | 430.03 |
| json | 60.31 | **23.71** | 90.28 | 749.54 |
| tail_lcg | 9.23 | **0.71** | 2.01 | 2,255.44 |
| vec_sum | 578.21 | **14.05** | 33.91 | 11,022.40 |
| sort | 5,389.36 | **60.49** | 191.88 | 2,874.15 |
| collatz | 31,808.75 | **318.07** | 899.76 | 4,788.46 |
| mandelbrot | 78,078.76 | **374.39** | 9,081.47 | 81,145.12 |

[Interleaved samples](samples.csv) · [All medians and peak memory](medians.md) · [Release control](release.csv)

- **JSON counting** took 60.31 ms versus Ichor's 90.28 ms. Kujo used 18.75 MiB peak RSS, down from 223.18 MiB in the release control. The workload validates an array and reads its length. Applications that need the parsed records will exercise a different path.
- **Vector sum and LCG** were 19× and 244× as fast, respectively, as the release control. The unchanged vector loop now finishes close to the manually hoisted variant (578.21 vs 578.06 ms). LCG is short enough that process startup matters.
- **Sort and Collatz** took 1.88× and 6.64× as long as the release control. All three optimized runs were slower than every release run for each workload. Sort peak RSS fell from 551.18 to 26.88 MiB. Profile the integer loop and time array construction, sorting and validation separately before attributing the gap to a particular operation.
- **Mandelbrot** remains the largest absolute gap. Kujo needed 78 seconds, Ichor 9.1 seconds and Grace 0.37 seconds. The two Kujo timing ranges overlap.

The [matched macOS builds](../IMPROVEMENTS.md) isolate the four optimization commits. This Linux comparison answers how the current branch stacks up against the other compilers and a released executable. The release has experimental automatic JIT tiering. On this branch the same `--auto-jit` flag selects the checked VM. The feature sets and build profiles also differ. The release comparison alone cannot identify which change caused a timing difference.

## How to reproduce

Measured December 30, 2026 on the original Colima VM, Ubuntu Linux 6.8.0-117-generic x86-64, i7-9750H, 6 vCPUs, 6.3 GiB visible RAM, AVX2 and no SHA-NI. The SHA-256 ranking may change with hardware acceleration. The host was shared. Three samples are sensitive to startup and scheduling, particularly for the shortest workloads.

Use the [pinned sources, bootstrap steps and payload generator](../REPRODUCE.md). Grace 0.3.6 and Ichor tag v0.4.1 (self-reported 0.4.0) were freshly built inside the guest. Save the extracted Kujo 1.11.0 release binary as `release`. Build the optimized executable from Kujo commit `1a84baa9` with Rust 1.96.0 and system OpenSSL in Linux.

```bash
export OPENSSL_NO_VENDOR=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --locked --release --no-default-features --features runtime-network --bin kujo -j 5
```

Copy `target/release/kujo` into the guest scratch directory as `kujo`. Run the unmodified benchmark scripts there.

```bash
bash prepare.sh
bash run.sh > samples.csv
./kujo run summary.kujo > medians.md
sed -e 's/engines=(grace ichor auto-jit)/engines=(auto-jit)/' \
    -e '/engines+=/d' -e 's|cmd=(./kujo run|cmd=(./release run|' run.sh > control.sh
bash control.sh > release.csv
```

Grace's Linux timer includes launch through process exit. Native builds are excluded. Kujo loads and compiles source on each run. The primary engines rotate over three rounds with no excluded warm-up. Extra controls use the same definitions as the original harness. The release ran afterward in a separate batch. All 84 interleaved and auxiliary results plus 24 release results matched the upstream checksums.

| File | SHA-256 |
|---|---|
| Optimized Kujo | `79528ad25c4321512786f2c1cfd21cb90fa92b5ca0597b112bf087a53ca0b910` |
| Released Kujo | `13ffe52404c73c9fd5ca6e679e25c65f18eb431b51715914172a4d0fad2fc255` |
| JSON payload | `3e902759134b5aea659e3c8204569a7fd767aaf81e6aa6afe8815b2c10f4c156` |
