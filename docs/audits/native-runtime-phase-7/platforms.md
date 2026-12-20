# Phase VII production measurements

Baseline 819901b1 and candidate 6f8204e56942f81ce77ce30afdbc5af8c4975f2f use the same native-default release profile. [Raw data](production/) and [reproduction steps](../../../benchmarks/cross-language/native-runtime/phase7/README.md).

## Startup and size

Times in ms. The first two pairs use the OS peak wrapper from Phase V across 11 launches. The final two pairs use 40 independent launch rounds through spawn_process. Compare only within each pair.

| Platform | Startup VI → VII | Check VI → VII | Launch VI → VII | Check VI → VII | VM launch VII | Binary MiB VI → VII |
|---|---:|---:|---:|---:|---:|---:|
| linux-x86_64 | 3.866 → 4.024 | 3.944 → 4 | 10.881 → 10.89 | 10.9 → 10.899 | 10.892 | 48.39 → 48.41 |
| linux-aarch64 | 3.434 → 3.598 | 3.971 → 3.627 | 10.859 → 10.866 | 10.865 → 10.855 | 10.859 | 41.76 → 41.76 |
| macos-x86_64 | 12.761 → 14.082 | 13.43 → 14.049 | 36.146 → 45.096 | 40.063 → 42.55 | 49.254 | 43.29 → 43.31 |
| macos-aarch64 | 14.828 → 19.536 | 14.759 → 18.531 | 49.26 → 57.162 | 46.735 → 58.187 | 44.329 | 39.16 → 39.19 |
| windows-x86_64 | 7.595 → 7.744 | 8.403 → 7.902 | 17.489 → 17.316 | 18.074 → 17.527 | 17.452 | 49.62 → 49.65 |

Paired launch ratios VII/VI with median intervals using order statistics 14 and 27 of 40. Smaller is faster. Counts give pairs where VII took over 5% longer.

| Platform | Version | Check | VM | Automatic |
|---|---:|---:|---:|---:|
| linux-x86_64 | 1 [1, 1] · 1/40 | 1 [1, 1] · 0/40 | 1 [1, 1] · 0/40 | 1 [1, 1] · 1/40 |
| linux-aarch64 | 1 [1, 1] · 1/40 | 1 [1, 1] · 2/40 | 1 [1, 1] · 2/40 | 1 [1, 1] · 2/40 |
| macos-x86_64 | 0.88 [0.69, 1.04] · 13/40 | 1.01 [0.87, 1.2] · 18/40 | 1 [0.8, 1.21] · 18/40 | 1.26 [0.99, 1.63] · 26/40 |
| macos-aarch64 | 0.99 [0.71, 1.33] · 19/40 | 0.93 [0.69, 1.15] · 17/40 | 1.05 [0.72, 1.48] · 20/40 | 1.08 [0.79, 1.63] · 23/40 |
| windows-x86_64 | 0.99 [0.98, 1] · 1/40 | 0.97 [0.66, 0.98] · 1/40 | 1 [0.99, 1] · 4/40 | 1 [0.99, 1] · 0/40 |

## Automatic execution and peak memory

Times are µs per invocation. First includes initial promotion where applicable. Warm uses the median of 11 process medians after excluding the first invocation. VI/VII above one is faster. VII/C below one beats the reference. Signal compares VI with VII. Peak MiB covers the entire process, including compilation. Exactly 15% fails.

### linux-x86_64

| Workload | First VII | Warm VI | Warm VII | C | VI/VII | VII/C | Signal | VII VM MiB | VII auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 62.67 | 3490.64 | 45.96 | 3340.74 | 75.95 | 0.01 | improvement | 32.4 | 24.61 | -24.04 |
| calls | 22.1 | 283.1 | 6.07 | 282.53 | 46.65 | 0.02 | improvement | 32.39 | 24.64 | -23.94 |
| dynamic | 52.94 | 13.43 | 11.64 | 9.09 | 1.15 | 1.28 | noise_or_mixed | 35.68 | 35.63 | -0.13 |
| fib | 173.07 | 117.75 | 112.57 | 137.34 | 1.05 | 0.82 | noise_or_mixed | 32.35 | 24.79 | -23.38 |
| fixed8 | 121.83 | 101.74 | 89.52 | 74.12 | 1.14 | 1.21 | improvement | 32.46 | 24.94 | -23.17 |
| invoice | 241.81 | 148.87 | 142.9 | 93.92 | 1.04 | 1.52 | noise_or_mixed | 33.59 | 33.42 | -0.51 |
| lucas | 167.97 | 93.23 | 103.2 | 114.76 | 0.9 | 0.9 | noise_or_mixed | 32.36 | 24.77 | -23.47 |
| short | 21.14 | 4.37 | 2.43 | 1.82 | 1.79 | 1.34 | improvement | 32.47 | 31.36 | -3.42 |
| strided7 | 192.07 | 169.39 | 126.86 | 131.62 | 1.34 | 0.96 | improvement | 32.5 | 24.91 | -23.35 |
| tree | 34 | 38.78 | 13.77 | 43.06 | 2.82 | 0.32 | improvement | 32.36 | 24.6 | -23.98 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 37.96, 40.98, 47.56, 47.56.

### linux-aarch64

| Workload | First VII | Warm VI | Warm VII | C | VI/VII | VII/C | Signal | VII VM MiB | VII auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 56.44 | 3603.98 | 45.87 | 3545.75 | 78.58 | 0.01 | improvement | 27.09 | 20.86 | -22.97 |
| calls | 18.22 | 290.16 | 7.01 | 258.85 | 41.4 | 0.03 | improvement | 27.1 | 20.99 | -22.56 |
| dynamic | 74.08 | 15.37 | 13.61 | 12.54 | 1.13 | 1.08 | improvement | 31.52 | 31.51 | -0.01 |
| fib | 123.25 | 216.66 | 104.36 | 172.51 | 2.08 | 0.6 | improvement | 27.09 | 20.98 | -22.55 |
| fixed8 | 123.83 | 173.43 | 112.96 | 102.77 | 1.54 | 1.1 | improvement | 27.1 | 20.86 | -23.02 |
| invoice | 234.6 | 256.93 | 219.86 | 171.16 | 1.17 | 1.28 | improvement | 29.52 | 29.52 | 0 |
| lucas | 150.62 | 183.21 | 132.8 | 118.79 | 1.38 | 1.12 | improvement | 27.09 | 20.99 | -22.53 |
| short | 15.7 | 5.99 | 3 | 1.67 | 2 | 1.79 | improvement | 27.09 | 25.98 | -4.07 |
| strided7 | 169.49 | 328.84 | 158.2 | 214.39 | 2.08 | 0.74 | improvement | 27.09 | 20.86 | -23 |
| tree | 31.07 | 65.87 | 17.29 | 51.69 | 3.81 | 0.33 | improvement | 27.1 | 20.98 | -22.57 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 34.2, 40.85, 42.47, 42.47.

### macos-x86_64

| Workload | First VII | Warm VI | Warm VII | C | VI/VII | VII/C | Signal | VII VM MiB | VII auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 81.64 | 3681.86 | 60.89 | 3600 | 60.47 | 0.02 | improvement | 5.37 | 5.29 | -1.53 |
| calls | 34.68 | 301.31 | 11.59 | 291 | 25.99 | 0.04 | improvement | 5.38 | 5.29 | -1.53 |
| dynamic | 110.5 | 21.11 | 18.82 | 16 | 1.12 | 1.18 | improvement | 7.58 | 7.58 | 0 |
| fib | 198.41 | 256.64 | 164.88 | 170 | 1.56 | 0.97 | improvement | 5.42 | 5.3 | -2.16 |
| fixed8 | 166.2 | 124.63 | 137.91 | 90 | 0.9 | 1.53 | regression | 5.36 | 5.3 | -1.17 |
| invoice | 341.61 | 517.32 | 295.06 | 447 | 1.75 | 0.66 | improvement | 7.11 | 7.11 | -0.05 |
| lucas | 195.35 | 220.05 | 162.32 | 175 | 1.36 | 0.93 | improvement | 5.38 | 5.3 | -1.53 |
| short | 30.74 | 9.1 | 7.29 | 2 | 1.25 | 3.65 | improvement | 5.37 | 5.4 | 0.66 |
| strided7 | 217.42 | 252.4 | 188.7 | 185 | 1.34 | 1.02 | improvement | 5.36 | 5.3 | -1.17 |
| tree | 46.62 | 92.94 | 20.81 | 73 | 4.47 | 0.29 | improvement | 5.36 | 5.3 | -1.17 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 10.85, 12.34, 14.22, 14.24.

### macos-aarch64

| Workload | First VII | Warm VI | Warm VII | C | VI/VII | VII/C | Signal | VII VM MiB | VII auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 75.92 | 4858.08 | 59.17 | 4553 | 82.11 | 0.01 | improvement | 8.25 | 8.13 | -1.52 |
| calls | 19.79 | 374.25 | 7 | 357 | 53.46 | 0.02 | improvement | 8.13 | 8.09 | -0.38 |
| dynamic | 47.96 | 13.21 | 10 | 9 | 1.32 | 1.11 | improvement | 10.48 | 10.48 | 0 |
| fib | 164.75 | 302.83 | 151.13 | 237 | 2 | 0.64 | improvement | 8.27 | 8.14 | -1.51 |
| fixed8 | 112.75 | 122.42 | 104.88 | 136 | 1.17 | 0.77 | improvement | 8.23 | 8.17 | -0.76 |
| invoice | 229.29 | 258.08 | 215.17 | 204 | 1.2 | 1.05 | noise_or_mixed | 10.03 | 10.03 | 0 |
| lucas | 121.42 | 207.46 | 101.67 | 168 | 2.04 | 0.61 | improvement | 8.31 | 8.14 | -2.07 |
| short | 17.08 | 4.83 | 2.46 | 2 | 1.97 | 1.23 | improvement | 8.38 | 8.39 | 0.19 |
| strided7 | 147.63 | 223.38 | 126.04 | 155 | 1.77 | 0.81 | improvement | 8.23 | 8.17 | -0.76 |
| tree | 28.04 | 58.25 | 13 | 71 | 4.48 | 0.18 | improvement | 8.13 | 8.13 | 0 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 12.83, 14.75, 19.31, 19.31.

### windows-x86_64

| Workload | First VII | Warm VI | Warm VII | C | VI/VII | VII/C | Signal | VII VM MiB | VII auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 73.1 | 3484.7 | 46 | 3346.4 | 75.75 | 0.01 | improvement | 9.34 | 9.34 | -0.04 |
| calls | 33.5 | 280.9 | 6.6 | 265.9 | 42.56 | 0.02 | improvement | 9.35 | 9.36 | 0.17 |
| dynamic | 85 | 13.9 | 12.2 | 9.5 | 1.14 | 1.28 | improvement | 12.07 | 12.21 | 1.13 |
| fib | 129.5 | 106.8 | 92.9 | 147.3 | 1.15 | 0.63 | improvement | 9.37 | 9.37 | 0 |
| fixed8 | 121.7 | 97.9 | 78.5 | 77.8 | 1.25 | 1.01 | improvement | 9.34 | 9.38 | 0.46 |
| invoice | 180.6 | 153.3 | 146.7 | 155.2 | 1.04 | 0.95 | noise_or_mixed | 11.14 | 11.16 | 0.11 |
| lucas | 144.9 | 93.8 | 104.1 | 116.1 | 0.9 | 0.9 | regression | 9.36 | 9.37 | 0.04 |
| short | 32.8 | 4.8 | 3 | 1.7 | 1.6 | 1.76 | improvement | 9.42 | 9.45 | 0.25 |
| strided7 | 173.1 | 183.9 | 129.3 | 141.4 | 1.42 | 0.91 | improvement | 9.36 | 9.39 | 0.33 |
| tree | 45.5 | 35 | 11.4 | 45.5 | 3.07 | 0.25 | improvement | 9.36 | 9.36 | 0.08 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 10.2, 11.93, 14.23, 14.23.

## Record processing

Warm ms for 12,000 operations, followed by VI/VII and the paired median interval using order statistics 2 and 10 of 11. No C reference for these specific bridge-cost probes.

| Platform | JSON VI → VII | Gain | Split miss VI → VII | Gain | Split hit VI → VII | Gain |
|---|---:|---:|---:|---:|---:|---:|
| linux-x86_64 | 8.948 → 9.293 | 0.96× [0.95, 0.97] | 5.956 → 5.76 | 1.03× [1.02, 1.04] | 7.25 → 7.213 | 1.01× [0.99, 1.02] |
| linux-aarch64 | 15.396 → 15.397 | 1× [0.99, 1] | 9.372 → 9.368 | 1× [1, 1.01] | 11.476 → 11.547 | 0.99× [0.99, 1] |
| macos-x86_64 | 36.383 → 35.643 | 1.02× [0.98, 1.04] | 20.352 → 20.675 | 0.98× [0.95, 1.01] | 29.726 → 30.005 | 0.99× [0.97, 1.01] |
| macos-aarch64 | 11.74 → 11.518 | 1.02× [0.93, 1.06] | 6.502 → 6.402 | 1.02× [0.95, 1.07] | 8.989 → 9.049 | 0.99× [0.92, 1.04] |
| windows-x86_64 | 13.975 → 13.761 | 1.02× [0.99, 1.03] | 7.268 → 7.015 | 1.04× [1, 1.07] | 10.82 → 10.57 | 1.02× [1, 1.05] |

## First use and crossover

Each cell shows VI → VII. Crossover is the first invocation from which cumulative median automatic time stays at or below explicit VM time through the measured window. A dash means no sustained crossover. Near ties can produce unstable counts even for VM-only paths. All times here are µs.

### linux-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 33648.47 → 37875.02 | 4124.55 → 62.67 | 1 → 1 | 32089.62 → 32254.49 | 3436.44 → 3454.38 |
| calls | 21513.92 → 18173.59 | 905.55 → 22.1 | 1 → 1 | 17757.64 → 16851.24 | 277.7 → 279.61 |
| dynamic | 45.34 → 46.4 | 44.35 → 52.94 | – → – | 12.11 → 11.56 | 13.51 → 11.65 |
| fib | 55075.28 → 56291.94 | 1504.73 → 173.07 | 1 → 1 | 53210.95 → 53805.2 | 202.07 → 299.04 |
| fixed8 | 24784.58 → 23029.63 | 804.4 → 121.83 | 1 → 1 | 20901.22 → 21010.3 | 136.81 → 91.44 |
| invoice | 180.19 → 296.2 | 172.06 → 241.81 | – → 1 | 148.91 → 251.03 | 148.02 → 141.46 |
| lucas | 64368.83 → 63023.07 | 1738.68 → 167.97 | 1 → 1 | 62762.04 → 62247.99 | 224.45 → 224.63 |
| short | 176.19 → 184.68 | 199.77 → 21.14 | 9 → 1 | 116.08 → 109.46 | 4.68 → 4.55 |
| strided7 | 35316.24 → 33276.07 | 865.28 → 192.07 | 1 → 1 | 33232.25 → 32050.72 | 167.91 → 195.89 |
| tree | 17531.93 → 17561.54 | 1662.62 → 34 | 1 → 1 | 15996.83 → 16197.96 | 29993.49 → 29658.38 |

### linux-aarch64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 57531.57 → 57282.57 | 9201.78 → 56.44 | 1 → 1 | 57560.83 → 57252.41 | 3873.26 → 3869.88 |
| calls | 29828.96 → 30057.15 | 6067.17 → 18.22 | 1 → 1 | 29724.23 → 29944 | 327.42 → 325.56 |
| dynamic | 74.64 → 73.08 | 73.6 → 74.08 | – → – | 15.49 → 13.47 | 15.58 → 13.56 |
| fib | 87813.71 → 87448.97 | 6371.33 → 123.25 | 1 → 1 | 87659.29 → 87246.46 | 334.85 → 334.97 |
| fixed8 | 31619.96 → 32075.73 | 5297.21 → 123.83 | 1 → 1 | 31476.54 → 31833.18 | 174.44 → 173.29 |
| invoice | 273.3 → 243.26 | 274.39 → 234.6 | 6 → – | 258.41 → 219.05 | 257.14 → 220.34 |
| lucas | 102981.38 → 103167.82 | 6714.98 → 150.62 | 1 → 1 | 102761.57 → 102867.42 | 425.11 → 424.59 |
| short | 204.22 → 210.42 | 213.19 → 15.7 | 38 → 1 | 193.53 → 194.68 | 8.1 → 8.26 |
| strided7 | 50375.84 → 50806.74 | 6382.69 → 169.49 | 1 → 1 | 50320.16 → 50536.85 | 328.6 → 328.79 |
| tree | 26531.04 → 26521.95 | 5960.55 → 31.07 | 1 → 1 | 26422.63 → 26286.68 | 46049.82 → 45421.33 |

### macos-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 175093.04 → 163739.98 | 4477.31 → 81.64 | 1 → 1 | 173647.86 → 164080.53 | 4531.61 → 4384.33 |
| calls | 69843.28 → 69244.32 | 1114.5 → 34.68 | 1 → 1 | 69557.02 → 69719.29 | 400.89 → 383.43 |
| dynamic | 122.15 → 122.49 | 117.43 → 110.5 | – → – | 21.18 → 18.78 | 21.2 → 18.97 |
| fib | 211279.12 → 199813.05 | 2778.56 → 198.41 | 1 → 1 | 209179.31 → 215038.28 | 481.21 → 458.87 |
| fixed8 | 90258 → 88919.18 | 1021.51 → 166.2 | 1 → 1 | 89821.04 → 88688.39 | 126.13 → 126.24 |
| invoice | 562.67 → 363.49 | 561.42 → 341.61 | – → 1 | 510.31 → 297.98 | 517.01 → 293.25 |
| lucas | 242540.86 → 242972.84 | 3061.47 → 195.35 | 1 → 1 | 245583.3 → 241708.12 | 419.85 → 420.88 |
| short | 489.17 → 480.94 | 508 → 30.74 | 6 → 1 | 447.17 → 448.46 | 11.56 → 11.53 |
| strided7 | 144010.11 → 145345.35 | 1291.8 → 217.42 | 1 → 1 | 147891.82 → 145456.28 | 254.29 → 253.49 |
| tree | 57531.89 → 57394.62 | 2813.43 → 46.62 | 1 → 1 | 58007.13 → 57225.21 | 96108.76 → 90628.72 |

### macos-aarch64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 48601.88 → 50284.96 | 5333.71 → 75.92 | 1 → 1 | 47038.08 → 49976.46 | 4853.71 → 4841.75 |
| calls | 20951.58 → 22028.75 | 790.25 → 19.79 | 1 → 1 | 21019.25 → 21107.79 | 375.63 → 382.21 |
| dynamic | 60.33 → 63.92 | 54.33 → 47.96 | 40 → – | 13.58 → 9.83 | 12.88 → 10.04 |
| fib | 66895.04 → 67298.29 | 1478.63 → 164.75 | 1 → 1 | 66453.92 → 67197.33 | 290.38 → 293.63 |
| fixed8 | 20331.92 → 20332.21 | 561.79 → 112.75 | 1 → 1 | 20466.92 → 20336.96 | 122.58 → 122.63 |
| invoice | 284.54 → 237.38 | 280.25 → 229.29 | – → 1 | 253.79 → 210.71 | 255.42 → 221.38 |
| lucas | 80289.46 → 80911.79 | 1663.13 → 121.42 | 1 → 1 | 78851.5 → 79328.38 | 408.58 → 415.42 |
| short | 156.54 → 158.17 | 169.75 → 17.08 | 7 → 1 | 131.67 → 130.92 | 5.46 → 5.29 |
| strided7 | 37078.92 → 33824.58 | 804.08 → 147.63 | 1 → 1 | 33207.29 → 34534.83 | 226.71 → 224.42 |
| tree | 19946.83 → 19945.75 | 1448.58 → 28.04 | 1 → 1 | 19901.5 → 20000.5 | 46337.17 → 46139.25 |

### windows-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 31899.2 → 32489.2 | 4331.3 → 73.1 | 1 → 1 | 31920.2 → 32395.5 | 3447.7 → 3431.1 |
| calls | 17617 → 17693.4 | 1049.2 → 33.5 | 1 → 1 | 17624.7 → 17705.7 | 274.2 → 277 |
| dynamic | 86.6 → 83.3 | 83.6 → 85 | 1 → 33 | 13.9 → 12.2 | 13.7 → 12.2 |
| fib | 71623.1 → 70757.6 | 1904.2 → 129.5 | 1 → 1 | 71875 → 71741.3 | 203.5 → 205.2 |
| fixed8 | 22800.3 → 22647 | 1085 → 121.7 | 1 → 1 | 22615.2 → 22517.2 | 98.7 → 97.8 |
| invoice | 201.1 → 197 | 214.4 → 180.6 | 4 → 1 | 152 → 145.6 | 151.2 → 145.7 |
| lucas | 90716.2 → 87667.3 | 2233.4 → 144.9 | 1 → 1 | 90002.1 → 88766.8 | 233.5 → 233.1 |
| short | 129.5 → 152.8 | 144.4 → 32.8 | 11 → 1 | 116.1 → 118 | 5.2 → 5.2 |
| strided7 | 35596 → 35931.7 | 1263.6 → 173.1 | 1 → 1 | 35767.8 → 35716.5 | 183.3 → 184.5 |
| tree | 22739.1 → 21923.5 | 2144.5 → 45.5 | 1 → 1 | 22543.2 → 21928.3 | 46441.4 → 45749 |

## Composed C control

These three loops can combine 64 pure steps. The original C rows above retain the serial loop. Here Clang receives equivalent block composition with precomputed descriptors. Kujo includes guest dispatch. C batches small invocations in one process. Ratios below one favor Kujo.

| Platform | Workload | Kujo µs | Composed C µs | Kujo / composed C |
|---|---|---:|---:|---:|
| linux-x86_64 | short | 2.43 | 0.01 | 299.65 |
| linux-x86_64 | calls | 6.07 | 3.56 | 1.71 |
| linux-x86_64 | arithmetic | 45.96 | 44.84 | 1.03 |
| linux-aarch64 | short | 3 | 0.01 | 307.91 |
| linux-aarch64 | calls | 7.01 | 3.29 | 2.13 |
| linux-aarch64 | arithmetic | 45.87 | 41.36 | 1.11 |
| macos-x86_64 | short | 7.29 | 0.01 | 662.57 |
| macos-x86_64 | calls | 11.59 | 3.76 | 3.08 |
| macos-x86_64 | arithmetic | 60.89 | 47.5 | 1.28 |
| macos-aarch64 | short | 2.46 | 0.01 | 309.83 |
| macos-aarch64 | calls | 7 | 6.16 | 1.14 |
| macos-aarch64 | arithmetic | 59.17 | 57.5 | 1.03 |
| windows-x86_64 | short | 3 | 0.01 | 354.02 |
| windows-x86_64 | calls | 6.6 | 3.71 | 1.78 |
| windows-x86_64 | arithmetic | 46 | 46.55 | 0.99 |
