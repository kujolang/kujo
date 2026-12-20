# Final trial production measurements

Baseline 1a454bd7 and candidate aae05ebcf6b124f0f787f4b666f18efde1caf300 use the same native-default release profile. [Raw data](production/) and [reproduction steps](../../../benchmarks/cross-language/native-runtime/qualification/README.md).

## Startup and size

Times in ms. The first two pairs use the OS peak wrapper from Phase V across 11 launches. The final two pairs use 40 independent launch rounds through spawn_process. Compare only within each pair.

| Platform | Startup Main → Trial | Check Main → Trial | Launch Main → Trial | Check Main → Trial | VM launch Trial | Binary MiB Main → Trial |
|---|---:|---:|---:|---:|---:|---:|
| linux-x86_64 | 22.666 → 22.864 | 22.836 → 22.912 | 30.79 → 30.792 | 30.777 → 30.78 | 30.82 | 49.34 → 49.34 |
| linux-aarch64 | 21.733 → 22.857 | 22.071 → 21.975 | 31.167 → 31.173 | 31.146 → 31.139 | 31.165 | 43.88 → 43.88 |
| macos-x86_64 | 13.799 → 15.053 | 14.049 → 15.448 | 34.589 → 33.815 | 38.177 → 38.69 | 32.214 | 40.04 → 40.05 |
| macos-aarch64 | 14.096 → 11.842 | 14.189 → 13.551 | 54.313 → 56.645 | 40.386 → 40.355 | 56.323 | 37.12 → 37.12 |
| windows-x86_64 | 9.684 → 9.799 | 9.908 → 9.975 | 17.231 → 17.106 | 17.271 → 17.268 | 17.147 | 48.16 → 48.17 |

Paired launch ratios Trial/Main with median intervals using order statistics 14 and 27 of 40. Smaller is faster. Counts give pairs where Trial took over 5% longer.

| Platform | Version | Check | VM | Automatic |
|---|---:|---:|---:|---:|
| linux-x86_64 | 1 [1, 1] · 0/40 | 1 [1, 1] · 1/40 | 1 [1, 1] · 0/40 | 1 [1, 1] · 6/40 |
| linux-aarch64 | 1 [1, 1] · 0/40 | 1 [1, 1] · 0/40 | 1 [1, 1] · 0/40 | 1 [1, 1] · 0/40 |
| macos-x86_64 | 1.08 [0.61, 1.3] · 21/40 | 1.1 [0.92, 1.67] · 24/40 | 0.92 [0.59, 1.08] · 14/40 | 1.07 [0.81, 1.17] · 21/40 |
| macos-aarch64 | 1.06 [0.97, 1.56] · 23/40 | 0.95 [0.67, 1.11] · 15/40 | 0.96 [0.62, 1.22] · 17/40 | 1.09 [0.64, 1.43] · 21/40 |
| windows-x86_64 | 1 [0.99, 1] · 1/40 | 1 [0.99, 1.01] · 4/40 | 1 [0.99, 1] · 0/40 | 1 [0.99, 1] · 0/40 |

## Automatic execution and peak memory

Times are µs per invocation. First includes initial promotion where applicable. Warm uses the median of 11 process medians after excluding the first invocation. Main/Trial above one is faster. Trial/C below one beats the reference. Signal compares Main with Trial. Peak MiB covers the entire process, including compilation. Exactly 15% fails.

### linux-x86_64

| Workload | First Trial | Warm Main | Warm Trial | C | Main/Trial | Trial/C | Signal | Trial VM MiB | Trial auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 47.4 | 51.36 | 16.26 | 3874.57 | 3.16 | 0 | improvement | 15.43 | 15.73 | 2 |
| calls | 34.78 | 6.49 | 4.06 | 367.63 | 1.6 | 0.01 | improvement | 15.55 | 15.67 | 0.8 |
| dynamic | 178.33 | 9.87 | 9.96 | 7.68 | 0.99 | 1.3 | noise_or_mixed | 18.2 | 18.27 | 0.43 |
| fib | 166.34 | 125.99 | 125.89 | 137.73 | 1 | 0.91 | noise_or_mixed | 15.54 | 15.82 | 1.81 |
| fixed8 | 109.26 | 164.65 | 70.82 | 66.63 | 2.32 | 1.06 | improvement | 15.5 | 15.8 | 1.92 |
| invoice | 306.96 | 238.37 | 244.1 | 150.63 | 0.98 | 1.62 | noise_or_mixed | 17.68 | 17.68 | 0 |
| lucas | 107.3 | 103.34 | 66.83 | 144.28 | 1.55 | 0.46 | improvement | 15.59 | 15.8 | 1.35 |
| short | 35.28 | 2.34 | 2.29 | 2.35 | 1.02 | 0.97 | noise_or_mixed | 15.56 | 15.86 | 1.93 |
| strided7 | 167.72 | 129.31 | 128.95 | 127.85 | 1 | 1.01 | noise_or_mixed | 15.42 | 15.75 | 2.15 |
| tree | 48.71 | 11.48 | 11.46 | 52.71 | 1 | 0.22 | noise_or_mixed | 15.5 | 15.74 | 1.54 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 17.43, 22.03, 22.81, 22.81.

### linux-aarch64

| Workload | First Trial | Warm Main | Warm Trial | C | Main/Trial | Trial/C | Signal | Trial VM MiB | Trial auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 49.2 | 46.86 | 17.44 | 3545.53 | 2.69 | 0 | improvement | 12.68 | 12.93 | 1.97 |
| calls | 37.25 | 7.37 | 5.41 | 258.86 | 1.36 | 0.02 | improvement | 12.8 | 12.93 | 0.98 |
| dynamic | 100.7 | 14.14 | 14.1 | 12.53 | 1 | 1.13 | noise_or_mixed | 15.43 | 15.43 | 0 |
| fib | 161.41 | 109.86 | 110.62 | 172.19 | 0.99 | 0.64 | noise_or_mixed | 12.8 | 12.93 | 0.98 |
| fixed8 | 151.07 | 113.15 | 113.11 | 102.81 | 1 | 1.1 | noise_or_mixed | 12.8 | 12.93 | 1.01 |
| invoice | 275.53 | 214.38 | 221.85 | 171.31 | 0.97 | 1.3 | noise_or_mixed | 14.79 | 14.79 | 0.03 |
| lucas | 131.4 | 132.83 | 79.71 | 118.46 | 1.67 | 0.67 | improvement | 12.8 | 12.93 | 0.98 |
| short | 35.47 | 3.74 | 3.69 | 1.67 | 1.01 | 2.21 | noise_or_mixed | 12.8 | 12.93 | 0.98 |
| strided7 | 198.42 | 155.79 | 160.13 | 212.64 | 0.97 | 0.75 | noise_or_mixed | 12.8 | 12.93 | 1.01 |
| tree | 57.41 | 17.8 | 17.74 | 51.58 | 1 | 0.34 | noise_or_mixed | 12.8 | 12.93 | 0.98 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 15, 18.86, 19.39, 19.39.

### macos-x86_64

| Workload | First Trial | Warm Main | Warm Trial | C | Main/Trial | Trial/C | Signal | Trial VM MiB | Trial auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 62.6 | 63.81 | 33.33 | 3665 | 1.91 | 0.01 | improvement | 4.61 | 4.55 | -1.1 |
| calls | 49.29 | 14.22 | 11.62 | 357 | 1.22 | 0.03 | improvement | 4.61 | 4.56 | -1.1 |
| dynamic | 140.45 | 18.91 | 21.58 | 16 | 0.88 | 1.35 | regression | 6.79 | 6.79 | 0.06 |
| fib | 207.58 | 169.02 | 167.5 | 170 | 1.01 | 0.99 | noise_or_mixed | 4.61 | 4.57 | -0.76 |
| fixed8 | 191.3 | 134.86 | 148.4 | 100 | 0.91 | 1.48 | noise_or_mixed | 4.63 | 4.59 | -0.84 |
| invoice | 411.96 | 351.19 | 346.71 | 539 | 1.01 | 0.64 | noise_or_mixed | 6.32 | 6.32 | 0.06 |
| lucas | 169.69 | 186.23 | 122.33 | 174 | 1.52 | 0.7 | improvement | 4.63 | 4.57 | -1.27 |
| short | 47.19 | 8.79 | 8.6 | 2 | 1.02 | 4.3 | noise_or_mixed | 4.62 | 4.68 | 1.44 |
| strided7 | 235.19 | 248.65 | 197.46 | 200 | 1.26 | 0.99 | improvement | 4.62 | 4.59 | -0.68 |
| tree | 67.22 | 22.81 | 26.09 | 90 | 0.87 | 0.29 | noise_or_mixed | 4.55 | 4.57 | 0.34 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 8.69, 10.05, 11.59, 11.59.

### macos-aarch64

| Workload | First Trial | Warm Main | Warm Trial | C | Main/Trial | Trial/C | Signal | Trial VM MiB | Trial auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 32.67 | 63.54 | 19.63 | 4377 | 3.24 | 0 | improvement | 6.95 | 6.98 | 0.45 |
| calls | 23.13 | 7.17 | 4.33 | 367 | 1.65 | 0.01 | noise_or_mixed | 7.02 | 7.03 | 0.22 |
| dynamic | 40.46 | 12.29 | 11.25 | 9 | 1.09 | 1.25 | noise_or_mixed | 9.27 | 9.28 | 0.17 |
| fib | 173.83 | 156.63 | 154.92 | 246 | 1.01 | 0.63 | noise_or_mixed | 7.22 | 7.05 | -2.38 |
| fixed8 | 115.29 | 98.38 | 98.25 | 136 | 1 | 0.72 | noise_or_mixed | 7.11 | 7.06 | -0.66 |
| invoice | 219.96 | 214.79 | 207.79 | 205 | 1.03 | 1.01 | noise_or_mixed | 8.77 | 8.78 | 0.18 |
| lucas | 99.79 | 107.33 | 79.17 | 168 | 1.36 | 0.47 | improvement | 7 | 7.05 | 0.67 |
| short | 19.54 | 2.5 | 2.42 | 2 | 1.03 | 1.21 | noise_or_mixed | 7.22 | 7.28 | 0.87 |
| strided7 | 139.46 | 119.5 | 116.13 | 160 | 1.03 | 0.73 | noise_or_mixed | 7.13 | 7.06 | -0.88 |
| tree | 32.63 | 13.25 | 13.5 | 72 | 0.98 | 0.19 | noise_or_mixed | 7 | 7.05 | 0.67 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 10.78, 12.95, 17, 17.

### windows-x86_64

| Workload | First Trial | Warm Main | Warm Trial | C | Main/Trial | Trial/C | Signal | Trial VM MiB | Trial auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 50.3 | 46.6 | 15.6 | 3387.6 | 2.99 | 0 | improvement | 9.18 | 9.22 | 0.38 |
| calls | 42.7 | 7 | 4.8 | 274.4 | 1.46 | 0.02 | improvement | 9.21 | 9.22 | 0.17 |
| dynamic | 85.7 | 11.4 | 11.5 | 9.2 | 0.99 | 1.25 | noise_or_mixed | 11.75 | 12.01 | 2.23 |
| fib | 137.3 | 92.9 | 93.8 | 150.2 | 0.99 | 0.62 | noise_or_mixed | 9.21 | 9.23 | 0.21 |
| fixed8 | 125.5 | 75.9 | 77 | 74.3 | 0.99 | 1.04 | noise_or_mixed | 9.2 | 9.25 | 0.64 |
| invoice | 324.7 | 162.4 | 159.6 | 161.2 | 1.02 | 0.99 | noise_or_mixed | 10.73 | 10.67 | -0.58 |
| lucas | 110.7 | 101.5 | 63.4 | 109.7 | 1.6 | 0.58 | improvement | 9.19 | 9.23 | 0.38 |
| short | 45 | 3.2 | 3.2 | 1.8 | 1 | 1.78 | noise_or_mixed | 9.26 | 9.29 | 0.38 |
| strided7 | 181.3 | 135 | 132.5 | 135.1 | 1.02 | 0.98 | noise_or_mixed | 9.18 | 9.26 | 0.81 |
| tree | 55.6 | 10.6 | 14.2 | 44.2 | 0.75 | 0.32 | regression | 9.2 | 9.21 | 0.21 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 9.99, 11.55, 13.31, 13.31.

## Record processing

Warm ms for 12,000 operations, followed by Main/Trial and the paired median interval using order statistics 2 and 10 of 11. No C reference for these specific bridge-cost probes.

| Platform | JSON Main → Trial | Gain | Split miss Main → Trial | Gain | Split hit Main → Trial | Gain |
|---|---:|---:|---:|---:|---:|---:|
| linux-x86_64 | 10.107 → 9.938 | 1.02× [1, 1.04] | 5.422 → 5.431 | 1× [0.96, 1.01] | 7.038 → 7.043 | 1× [0.96, 1] |
| linux-aarch64 | 16.594 → 16.508 | 1.01× [0.97, 1.03] | 8.266 → 8.405 | 0.98× [0.97, 0.99] | 10.963 → 11.113 | 0.99× [0.96, 1] |
| macos-x86_64 | 36.947 → 37.106 | 1× [0.89, 1.08] | 19.255 → 18.489 | 1.04× [0.98, 1.05] | 27.735 → 28.235 | 0.98× [0.93, 1.02] |
| macos-aarch64 | 13.693 → 11.824 | 1.16× [0.96, 1.4] | 5.407 → 5.616 | 0.96× [0.9, 1] | 8.327 → 8.169 | 1.02× [0.82, 1.03] |
| windows-x86_64 | 14.294 → 14.287 | 1× [0.93, 1.03] | 5.818 → 5.949 | 0.98× [0.89, 1.05] | 9.412 → 9.442 | 1× [0.94, 1.04] |

## First use and crossover

Each cell shows Main → Trial. Crossover is the first invocation from which cumulative median automatic time stays at or below explicit VM time through the measured window. A dash means no sustained crossover. Near ties can produce unstable counts even for VM-only paths. All times here are µs.

### linux-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 43948.77 → 43358.29 | 81.68 → 47.4 | 1 → 1 | 44172.89 → 43388.57 | 3727.37 → 3724.47 |
| calls | 18592.53 → 18483.26 | 36.78 → 34.78 | 1 → 1 | 18486.54 → 18437.46 | 302.22 → 301.99 |
| dynamic | 180.5 → 158.89 | 149.85 → 178.33 | 1 → 12 | 9.83 → 9.85 | 10.54 → 9.94 |
| fib | 62530.53 → 62062.88 | 160.43 → 166.34 | 1 → 1 | 63294.4 → 62048.37 | 276.74 → 247.41 |
| fixed8 | 21911.75 → 22012.71 | 207.16 → 109.26 | 1 → 1 | 21878.37 → 21881.4 | 84.84 → 84.93 |
| invoice | 347.29 → 324.74 | 323.54 → 306.96 | 1 → – | 247.99 → 227.37 | 254.99 → 240.68 |
| lucas | 61271.22 → 61085.93 | 145.34 → 107.3 | 1 → 1 | 61325.88 → 61169.24 | 248.34 → 252.2 |
| short | 157.41 → 152.88 | 34.85 → 35.28 | 1 → 1 | 121.35 → 120.05 | 4.76 → 4.75 |
| strided7 | 35271.6 → 35359.79 | 173.51 → 167.72 | 1 → 1 | 35345.96 → 35348.11 | 167.96 → 169.44 |
| tree | 19423.86 → 19467.56 | 46.16 → 48.71 | 1 → 1 | 19524 → 19545.24 | 34837.87 → 34986.19 |

### linux-aarch64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 63760.66 → 64227.98 | 76.66 → 49.2 | 1 → 1 | 63743.02 → 64115.95 | 3920.35 → 3920.07 |
| calls | 28168.91 → 28125.29 | 40.36 → 37.25 | 1 → 1 | 28124.19 → 28050.61 | 327.29 → 326.52 |
| dynamic | 109.87 → 101.14 | 108.42 → 100.7 | 23 → – | 14.08 → 14.09 | 14.12 → 14.08 |
| fib | 90656.02 → 91525.08 | 163.57 → 161.41 | 1 → 1 | 90506.4 → 91482.32 | 335.88 → 335.97 |
| fixed8 | 29964.24 → 30180.63 | 158.22 → 151.07 | 1 → 1 | 29897.34 → 30100.53 | 175.62 → 175.19 |
| invoice | 264.52 → 281.83 | 269.23 → 275.53 | – → 5 | 214.24 → 221.95 | 214.99 → 222.59 |
| lucas | 88239.2 → 89160.41 | 189.89 → 131.4 | 1 → 1 | 88263.72 → 89185.46 | 422.73 → 422.21 |
| short | 210.58 → 210.73 | 35.97 → 35.47 | 1 → 1 | 183.34 → 183.12 | 10.46 → 10.59 |
| strided7 | 47981.14 → 48180.7 | 201.12 → 198.42 | 1 → 1 | 47922.13 → 48133.86 | 330.36 → 329.75 |
| tree | 27290.26 → 27632.5 | 61.01 → 57.41 | 1 → 1 | 27264.3 → 27497.75 | 47287.5 → 47205.22 |

### macos-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 186645.51 → 190340.67 | 95.97 → 62.6 | 1 → 1 | 195491.65 → 194503.44 | 5410.01 → 4601.07 |
| calls | 82355.7 → 80494.35 | 54.08 → 49.29 | 1 → 1 | 80488.39 → 79835.32 | 481.96 → 485.16 |
| dynamic | 121.66 → 129.64 | 121.95 → 140.45 | 2 → – | 19.11 → 21.53 | 19.06 → 21.55 |
| fib | 189186.16 → 194820.04 | 209.22 → 207.58 | 1 → 1 | 196986.56 → 189858.44 | 458.67 → 458.47 |
| fixed8 | 91675.63 → 97090.23 | 180.39 → 191.3 | 1 → 1 | 93746.02 → 96823.13 | 139.22 → 141.58 |
| invoice | 425.12 → 406.57 | 421.99 → 411.96 | – → – | 340.29 → 344.27 | 349.82 → 352.21 |
| lucas | 199057.87 → 210044.97 | 235.2 → 169.69 | 1 → 1 | 194855.53 → 208279.86 | 467.8 → 449.99 |
| short | 582.86 → 561.09 | 48.82 → 47.19 | 1 → 1 | 516.98 → 515.34 | 13.87 → 13.88 |
| strided7 | 159957.15 → 149694.7 | 315.5 → 235.19 | 1 → 1 | 158390.28 → 152699.14 | 274.27 → 279.52 |
| tree | 67799.8 → 71564.82 | 66.74 → 67.22 | 1 → 1 | 68522.62 → 72070.88 | 100206.71 → 104668.4 |

### macos-aarch64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 50442.21 → 48968.13 | 73.83 → 32.67 | 1 → 1 | 49344.25 → 48794.08 | 4735.88 → 4455.08 |
| calls | 20594.79 → 22165.29 | 29.25 → 23.13 | 1 → 1 | 21510.96 → 21970.17 | 395.42 → 383.5 |
| dynamic | 47.67 → 43.04 | 43.21 → 40.46 | – → 1 | 10.46 → 11.96 | 11.33 → 11.96 |
| fib | 71891.54 → 72828.08 | 174.58 → 173.83 | 1 → 1 | 70898.96 → 71876.58 | 308.83 → 313.58 |
| fixed8 | 20017.33 → 20566.88 | 125.5 → 115.29 | 1 → 1 | 20088.75 → 19914.58 | 115.42 → 114.71 |
| invoice | 239.29 → 233.46 | 222.67 → 219.96 | 6 → 5 | 215.75 → 211.42 | 211.29 → 223.04 |
| lucas | 67172.29 → 66236.83 | 128.67 → 99.79 | 1 → 1 | 66274.13 → 66505.63 | 402.71 → 407.79 |
| short | 148.92 → 147.71 | 21.17 → 19.54 | 1 → 1 | 125.08 → 125.38 | 5.25 → 5.21 |
| strided7 | 30857.92 → 34730.83 | 133.46 → 139.46 | 1 → 1 | 31146.33 → 31302.21 | 223.71 → 230.33 |
| tree | 20757.46 → 20247.54 | 36.92 → 32.63 | 1 → 1 | 19893.13 → 20092.42 | 45359.79 → 45662.25 |

### windows-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 34881 → 34642.6 | 69.7 → 50.3 | 1 → 1 | 34315 → 34659.4 | 3470.3 → 3466.8 |
| calls | 16908.7 → 17268.8 | 39.4 → 42.7 | 1 → 1 | 16988.4 → 17290.5 | 289.2 → 285.6 |
| dynamic | 85.2 → 95.3 | 82.7 → 85.7 | 1 → – | 11.6 → 11.5 | 11.5 → 11.5 |
| fib | 68534.1 → 68010.6 | 128.8 → 137.3 | 1 → 1 | 68574 → 67130.5 | 200.5 → 203.5 |
| fixed8 | 20613.5 → 20476.5 | 116.1 → 125.5 | 1 → 1 | 20465.9 → 20365.7 | 94.8 → 93.2 |
| invoice | 293.1 → 320.7 | 311.1 → 324.7 | – → – | 164 → 161.3 | 162.7 → 165.7 |
| lucas | 69480.7 → 69427.9 | 136.4 → 110.7 | 1 → 1 | 68622.7 → 70153.4 | 222.2 → 220.1 |
| short | 138.3 → 163.6 | 32.8 → 45 | 1 → 1 | 109.5 → 113 | 5.4 → 5.4 |
| strided7 | 32989.7 → 33025.9 | 179.2 → 181.3 | 1 → 1 | 33522.6 → 32971.7 | 181.1 → 183.3 |
| tree | 21006.7 → 21270.6 | 45.8 → 55.6 | 1 → 1 | 20919.2 → 20922.7 | 44607.9 → 44114.6 |

## Composed C control

These three loops can combine 256 pure steps. The original C rows above retain the serial loop. Here Clang receives equivalent block composition with precomputed descriptors. Kujo includes guest dispatch. C batches small invocations in one process. Ratios below one favor Kujo.

| Platform | Workload | Kujo µs | Composed C µs | Kujo / composed C |
|---|---|---:|---:|---:|
| linux-x86_64 | short | 2.29 | 0.00196 | 1169.2 |
| linux-x86_64 | calls | 4.06 | 1.3306 | 3.05 |
| linux-x86_64 | arithmetic | 16.26 | 12.5885 | 1.29 |
| linux-aarch64 | short | 3.69 | 0.002079 | 1774.06 |
| linux-aarch64 | calls | 5.41 | 1.11584 | 4.85 |
| linux-aarch64 | arithmetic | 17.44 | 10.4885 | 1.66 |
| macos-x86_64 | short | 8.6 | 0.00256 | 3359.94 |
| macos-x86_64 | calls | 11.62 | 1.32 | 8.8 |
| macos-x86_64 | arithmetic | 33.33 | 12 | 2.78 |
| macos-aarch64 | short | 2.42 | 0.001536 | 1573.47 |
| macos-aarch64 | calls | 4.33 | 1.56 | 2.78 |
| macos-aarch64 | arithmetic | 19.63 | 14.5 | 1.35 |
| windows-x86_64 | short | 3.2 | 0.001818 | 1760.45 |
| windows-x86_64 | calls | 4.8 | 1.276 | 3.76 |
| windows-x86_64 | arithmetic | 15.6 | 11.9 | 1.31 |
