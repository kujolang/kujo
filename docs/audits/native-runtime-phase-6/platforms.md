# Phase VI production measurements

Baseline ae7a8c4d and candidate 304b8c91a9949eb320cb4548e9aa03ce12c221ed use the same native-default release profile. [Raw data](production/) and [reproduction steps](../../../benchmarks/cross-language/native-runtime/phase6/README.md).

## Startup and size

Times in ms. The first two pairs use the OS peak wrapper from Phase V across 11 launches. The final two pairs use 40 independent launch rounds through spawn_process. Compare only within each pair.

| Platform | Startup V → VI | Check V → VI | Launch V → VI | Check V → VI | VM launch VI | Binary MiB V → VI |
|---|---:|---:|---:|---:|---:|---:|
| linux-x86_64 | 5.201 → 4.531 | 5.774 → 5.071 | 11.118 → 11.08 | 11.192 → 11.086 | 11.151 | 48.39 → 48.39 |
| linux-aarch64 | 4.168 → 3.581 | 4.505 → 4.203 | 10.943 → 10.931 | 10.93 → 10.947 | 10.961 | 41.76 → 41.76 |
| macos-x86_64 | 14.889 → 15.976 | 15.505 → 15.919 | 39.223 → 34.797 | 37 → 41.237 | 44.384 | 43.28 → 43.29 |
| macos-aarch64 | 15.048 → 12.543 | 16.075 → 15.076 | 50.87 → 47.125 | 52.651 → 44.049 | 49.668 | 39.16 → 39.16 |
| windows-x86_64 | 10.506 → 10.683 | 11.658 → 11.442 | 18.036 → 17.85 | 28.1 → 23.065 | 17.897 | 49.6 → 49.62 |

Paired launch ratios VI/V with median intervals using order statistics 14 and 27 of 40. Smaller is faster. Counts give pairs where VI took over 5% longer.

| Platform | Version | Check | VM | Automatic |
|---|---:|---:|---:|---:|
| linux-x86_64 | 1 [0.99, 1] · 2/40 | 1 [0.99, 1.01] · 4/40 | 1 [1, 1.01] · 3/40 | 1 [0.99, 1] · 4/40 |
| linux-aarch64 | 1 [1, 1] · 2/40 | 1 [1, 1] · 0/40 | 1 [1, 1.01] · 2/40 | 1 [1, 1] · 2/40 |
| macos-x86_64 | 1.21 [0.86, 1.43] · 23/40 | 1.45 [0.93, 2.05] · 23/40 | 1.08 [0.75, 1.42] · 21/40 | 1.08 [0.9, 1.42] · 21/40 |
| macos-aarch64 | 0.92 [0.8, 1.01] · 12/40 | 0.83 [0.71, 1.09] · 14/40 | 0.97 [0.68, 1.26] · 19/40 | 0.95 [0.69, 1.2] · 18/40 |
| windows-x86_64 | 0.99 [0.98, 1.01] · 3/40 | 0.99 [0.98, 1] · 1/40 | 1 [0.99, 1.01] · 6/40 | 0.99 [0.98, 1] · 4/40 |

## Automatic execution and peak memory

Times are µs per invocation. First includes initial promotion where applicable. Warm uses the median of 11 process medians after excluding the first invocation. V/VI above one is faster. VI/C below one beats the reference. Signal compares V with VI. Peak MiB covers the entire process, including compilation. Exactly 15% fails.

### linux-x86_64

| Workload | First VI | Warm V | Warm VI | C | V/VI | VI/C | Signal | VI VM MiB | VI auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 4884.95 | 4141.6 | 4145.67 | 4137.02 | 1 | 1 | noise_or_mixed | 32.46 | 35.57 | 9.6 |
| calls | 971.88 | 335.69 | 339.26 | 346.49 | 0.99 | 0.98 | noise_or_mixed | 32.39 | 29.53 | -8.83 |
| dynamic | 61.01 | 18.58 | 18.55 | 11.71 | 1 | 1.58 | noise_or_mixed | 35.38 | 35.46 | 0.24 |
| fib | 1887.54 | 184.86 | 168.24 | 162.85 | 1.1 | 1.03 | noise_or_mixed | 32.4 | 31.35 | -3.25 |
| fixed8 | 848.67 | 122.73 | 143.55 | 104.73 | 0.85 | 1.37 | noise_or_mixed | 32.36 | 29.32 | -9.4 |
| invoice | 334.71 | 239.88 | 414.06 | 140.29 | 0.58 | 2.95 | noise_or_mixed | 33.45 | 33.27 | -0.55 |
| lucas | 2594.55 | 221.51 | 266.35 | 156.25 | 0.83 | 1.7 | noise_or_mixed | 32.38 | 31.41 | -2.99 |
| short | 295.83 | 4.48 | 5.63 | 2.23 | 0.8 | 2.52 | noise_or_mixed | 32.44 | 35 | 7.91 |
| strided7 | 1006.47 | 319.88 | 241.51 | 249.93 | 1.32 | 0.97 | improvement | 32.26 | 27.46 | -14.88 |
| tree | 2032.56 | 53.42 | 53.94 | 59.58 | 0.99 | 0.91 | noise_or_mixed | 32.47 | 31.13 | -4.11 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 37.82, 40.97, 47.45, 47.45.

### linux-aarch64

| Workload | First VI | Warm V | Warm VI | C | V/VI | VI/C | Signal | VI VM MiB | VI auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 7598.68 | 3604.86 | 3603.34 | 3544.12 | 1 | 1.02 | noise_or_mixed | 27.1 | 29.6 | 9.21 |
| calls | 5182.32 | 290.82 | 289.95 | 258.85 | 1 | 1.12 | noise_or_mixed | 27.1 | 25.03 | -7.65 |
| dynamic | 72.78 | 15.47 | 15.41 | 12.54 | 1 | 1.23 | noise_or_mixed | 31.4 | 31.51 | 0.36 |
| fib | 6613.37 | 217.17 | 216.53 | 172.3 | 1 | 1.26 | noise_or_mixed | 27.08 | 26.8 | -1.02 |
| fixed8 | 6382.31 | 173.19 | 173.57 | 102.83 | 1 | 1.69 | noise_or_mixed | 27.09 | 24.91 | -8.03 |
| invoice | 271.2 | 252.72 | 257.85 | 171.31 | 0.98 | 1.51 | noise_or_mixed | 29.4 | 29.4 | 0 |
| lucas | 6533.03 | 274.64 | 183.35 | 116.77 | 1.5 | 1.57 | improvement | 27.08 | 24.81 | -8.39 |
| short | 219.08 | 5.99 | 5.93 | 1.67 | 1.01 | 3.55 | noise_or_mixed | 27.1 | 30.01 | 10.72 |
| strided7 | 5964.25 | 459.61 | 329.26 | 212.97 | 1.4 | 1.55 | improvement | 27.09 | 25.04 | -7.56 |
| tree | 5759.39 | 66.31 | 66.02 | 51.65 | 1 | 1.28 | noise_or_mixed | 27.01 | 24.68 | -8.61 |

All ten peak comparisons passed.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 34.14, 40.35, 42.22, 42.22.

### macos-x86_64

| Workload | First VI | Warm V | Warm VI | C | V/VI | VI/C | Signal | VI VM MiB | VI auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 4835.94 | 3916.05 | 3886.72 | 3605 | 1.01 | 1.08 | noise_or_mixed | 5.37 | 6.71 | 25.02 |
| calls | 1135.8 | 314.49 | 304.26 | 292 | 1.03 | 1.04 | noise_or_mixed | 5.33 | 6.75 | 26.52 |
| dynamic | 166.71 | 25.43 | 21.66 | 16 | 1.17 | 1.35 | improvement | 7.61 | 7.61 | -0.05 |
| fib | 2512.86 | 244.8 | 245.16 | 170 | 1 | 1.44 | noise_or_mixed | 5.38 | 6.89 | 28.08 |
| fixed8 | 1030.48 | 125.54 | 125.46 | 90 | 1 | 1.39 | noise_or_mixed | 5.38 | 6.77 | 25.76 |
| invoice | 591.41 | 532.21 | 527.69 | 456 | 1.01 | 1.16 | noise_or_mixed | 7.13 | 7.13 | -0.05 |
| lucas | 3098.55 | 315.15 | 220.59 | 175 | 1.43 | 1.26 | improvement | 5.44 | 6.96 | 27.85 |
| short | 504.98 | 9.61 | 9.59 | 2 | 1 | 4.8 | noise_or_mixed | 5.34 | 6.93 | 29.87 |
| strided7 | 1313.52 | 365.68 | 254.03 | 186 | 1.44 | 1.37 | improvement | 5.39 | 6.82 | 26.54 |
| tree | 2769.88 | 93.12 | 93.65 | 73 | 0.99 | 1.28 | noise_or_mixed | 5.32 | 6.95 | 30.69 |

Above or at the limit — arithmetic, calls, short, fib, lucas, tree, fixed8, strided7.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 10.86, 12.35, 14.26, 14.26.

### macos-aarch64

| Workload | First VI | Warm V | Warm VI | C | V/VI | VI/C | Signal | VI VM MiB | VI auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 5416.17 | 4713.75 | 4771.63 | 4660 | 0.99 | 1.02 | noise_or_mixed | 8.3 | 9.89 | 19.21 |
| calls | 801 | 379.63 | 376.42 | 362 | 1.01 | 1.04 | noise_or_mixed | 8.19 | 9.91 | 20.99 |
| dynamic | 48.54 | 12.71 | 12.79 | 9 | 0.99 | 1.42 | noise_or_mixed | 10.7 | 10.58 | -1.17 |
| fib | 1573.17 | 307.79 | 328.92 | 237 | 0.94 | 1.39 | noise_or_mixed | 8.34 | 10.06 | 20.6 |
| fixed8 | 591.96 | 118.46 | 114.75 | 136 | 1.03 | 0.84 | noise_or_mixed | 8.28 | 9.91 | 19.62 |
| invoice | 282.38 | 257.88 | 267.21 | 193 | 0.97 | 1.38 | noise_or_mixed | 10.11 | 10.11 | 0 |
| lucas | 1778.92 | 253.17 | 214.71 | 183 | 1.18 | 1.17 | improvement | 8.33 | 10.14 | 21.76 |
| short | 164.63 | 4.83 | 4.79 | 2 | 1.01 | 2.4 | noise_or_mixed | 8.44 | 10.08 | 19.44 |
| strided7 | 791.67 | 325.71 | 223.67 | 155 | 1.46 | 1.44 | improvement | 8.3 | 9.94 | 19.77 |
| tree | 1578 | 57.79 | 56.21 | 72 | 1.03 | 0.78 | noise_or_mixed | 8.3 | 10.06 | 21.28 |

Above or at the limit — arithmetic, calls, short, fib, lucas, tree, fixed8, strided7.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 12.92, 15.17, 20.13, 20.13.

### windows-x86_64

| Workload | First VI | Warm V | Warm VI | C | V/VI | VI/C | Signal | VI VM MiB | VI auto MiB | Extra % |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| arithmetic | 4956.6 | 4104.3 | 4109.8 | 4134 | 1 | 0.99 | noise_or_mixed | 9.36 | 10.8 | 15.41 |
| calls | 1202.1 | 330.4 | 330.8 | 327.9 | 1 | 1.01 | noise_or_mixed | 9.37 | 10.87 | 16.01 |
| dynamic | 76.1 | 18.7 | 18.6 | 11.8 | 1.01 | 1.58 | noise_or_mixed | 12.05 | 12.05 | -0.03 |
| fib | 2140.5 | 162.7 | 162.9 | 195.8 | 1 | 0.83 | noise_or_mixed | 9.39 | 10.93 | 16.38 |
| fixed8 | 1059.3 | 114.3 | 117.9 | 104.7 | 0.97 | 1.13 | noise_or_mixed | 9.36 | 10.89 | 16.45 |
| invoice | 279.9 | 234.4 | 233.5 | 224 | 1 | 1.04 | noise_or_mixed | 10.96 | 11.14 | 1.6 |
| lucas | 2491.2 | 183.8 | 129.5 | 143.7 | 1.42 | 0.9 | improvement | 9.38 | 10.95 | 16.83 |
| short | 245.6 | 6 | 5.9 | 2.1 | 1.02 | 2.81 | noise_or_mixed | 9.44 | 10.98 | 16.34 |
| strided7 | 1321.7 | 334.8 | 234.8 | 249.9 | 1.43 | 0.94 | improvement | 9.37 | 10.87 | 16.01 |
| tree | 2317.8 | 49.8 | 49.5 | 59.9 | 1.01 | 0.83 | noise_or_mixed | 9.36 | 10.94 | 16.91 |

Above or at the limit — arithmetic, calls, short, fib, lucas, tree, fixed8, strided7.

Median live MiB at baseline, first site, 160 sites and after 1,000 more calls — 10.23, 11.94, 14.17, 14.17.

## Record processing

Warm ms for 12,000 operations, followed by V/VI and the paired median interval using order statistics 2 and 10 of 11. No C reference for these specific bridge-cost probes.

| Platform | JSON V → VI | Gain | Split miss V → VI | Gain | Split hit V → VI | Gain |
|---|---:|---:|---:|---:|---:|---:|
| linux-x86_64 | 27.944 → 13.102 | 2.13× [2.03, 2.17] | 23.649 → 8.465 | 2.79× [2.77, 2.81] | 24.783 → 10.065 | 2.46× [2.42, 2.48] |
| linux-aarch64 | 28.665 → 15.353 | 1.87× [1.85, 1.88] | 23.156 → 9.357 | 2.47× [2.47, 2.48] | 24.656 → 11.435 | 2.16× [2.14, 2.16] |
| macos-x86_64 | 65.264 → 35.878 | 1.82× [1.78, 1.86] | 57.269 → 20.61 | 2.78× [2.75, 2.82] | 62.998 → 29.854 | 2.11× [2.08, 2.14] |
| macos-aarch64 | 24.846 → 10.308 | 2.41× [2.33, 2.47] | 22.872 → 5.865 | 3.9× [3.85, 3.92] | 24.463 → 8.421 | 2.91× [2.87, 2.93] |
| windows-x86_64 | 35.415 → 17.816 | 1.99× [1.94, 2.03] | 30.641 → 9.732 | 3.15× [3.06, 3.18] | 33.245 → 13.723 | 2.42× [2.38, 2.49] |

## First use and crossover

Each cell shows V → VI. Crossover is the first invocation from which cumulative median automatic time stays at or below explicit VM time through the measured window. A dash means no sustained crossover. Near ties can produce unstable counts even for VM-only paths. All times here are µs.

### linux-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 52728.55 → 51956.73 | 4888.7 → 4884.95 | 1 → 1 | 50537.48 → 49662.95 | 4145.79 → 4162.94 |
| calls | 28731.18 → 29622.54 | 959.08 → 971.88 | 1 → 1 | 26772.4 → 25494.93 | 334.16 → 338.72 |
| dynamic | 57.8 → 64.91 | 50.58 → 61.01 | 1 → 18 | 18.56 → 18.82 | 18.42 → 18.72 |
| fib | 78684.02 → 80688.8 | 1856.35 → 1887.54 | 1 → 1 | 76504.04 → 75993.53 | 313.97 → 315.28 |
| fixed8 | 38528.86 → 34098.83 | 882.47 → 848.67 | 1 → 1 | 32816.31 → 32164.6 | 122.87 → 121.98 |
| invoice | 373.95 → 331.39 | 268.58 → 334.71 | 1 → – | 247.07 → 255.51 | 364.71 → 260.41 |
| lucas | 94395.83 → 95826.99 | 2481.49 → 2594.55 | 1 → 1 | 90934.49 → 90171.51 | 319.89 → 314.52 |
| short | 274.62 → 268.73 | 286.64 → 295.83 | 7 → 7 | 176.71 → 167.56 | 6.98 → 6.91 |
| strided7 | 54940.96 → 52627.55 | 1185.54 → 1006.47 | 1 → 1 | 53051.9 → 50825.19 | 319.47 → 266.81 |
| tree | 25051.13 → 25476.45 | 1959.16 → 2032.56 | 1 → 1 | 23030.54 → 22907.87 | 42128.72 → 41982.47 |

### linux-aarch64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 57147.51 → 57486.99 | 9230.99 → 7598.68 | 1 → 1 | 57061.23 → 57586.76 | 3876.66 → 3874.81 |
| calls | 30112.69 → 29791.08 | 5936.13 → 5182.32 | 1 → 1 | 30021.11 → 29739.05 | 324.17 → 327.13 |
| dynamic | 69.87 → 74.47 | 67.46 → 72.78 | – → 66 | 15.34 → 15.45 | 15.5 → 15.52 |
| fib | 87700.99 → 87576.89 | 6001.96 → 6613.37 | 1 → 1 | 87490.38 → 87507.56 | 335.55 → 335.22 |
| fixed8 | 31778.59 → 31625.56 | 5929.9 → 6382.31 | 1 → 1 | 31648.43 → 31510.37 | 174.28 → 173.49 |
| invoice | 268.66 → 274.65 | 268.58 → 271.2 | 5 → 1 | 253.55 → 257.74 | 253.57 → 256.75 |
| lucas | 103523.12 → 102490.85 | 6726.03 → 6533.03 | 1 → 1 | 103318.31 → 102582.28 | 425.16 → 425.59 |
| short | 209.88 → 207.38 | 217.32 → 219.08 | 34 → 37 | 196 → 193.58 | 8.57 → 8.29 |
| strided7 | 50778.74 → 50573.31 | 6326.51 → 5964.25 | 1 → 1 | 50602.79 → 50337.05 | 467.11 → 328.8 |
| tree | 26575.88 → 26400.69 | 7155.31 → 5759.39 | 1 → 1 | 26513.92 → 26296.93 | 45348.86 → 45722.87 |

### macos-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 183313.15 → 187272.33 | 4780.24 → 4835.94 | 1 → 1 | 183484.73 → 188989.42 | 4726.46 → 4574.74 |
| calls | 73513.35 → 71091.5 | 1161.22 → 1135.8 | 1 → 1 | 72725.15 → 70807.31 | 402.03 → 438.17 |
| dynamic | 186.13 → 173.58 | 178.02 → 166.71 | – → – | 25.23 → 21.18 | 25.39 → 22.87 |
| fib | 188649.54 → 183464.41 | 2548.79 → 2512.86 | 1 → 1 | 189077.46 → 183520.34 | 459.15 → 458.65 |
| fixed8 | 88784.73 → 88889.02 | 1022.02 → 1030.48 | 1 → 1 | 88683.94 → 88516.74 | 126.37 → 126.58 |
| invoice | 590.88 → 603.54 | 589.3 → 591.41 | 1 → 4 | 541.27 → 542.09 | 548.38 → 581.25 |
| lucas | 243804.56 → 240794.79 | 3293.15 → 3098.55 | 1 → 1 | 240305.48 → 241872.31 | 421.21 → 422.72 |
| short | 502.29 → 491.63 | 525.59 → 504.98 | 6 → 6 | 459.39 → 448.09 | 11.69 → 11.46 |
| strided7 | 146881.24 → 143888.26 | 1385.63 → 1313.52 | 1 → 1 | 145205.04 → 146178.05 | 366.33 → 262.04 |
| tree | 58067.86 → 57874.28 | 2736.63 → 2769.88 | 1 → 1 | 58438.48 → 57850.55 | 88651.16 → 89394.96 |

### macos-aarch64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 49172.92 → 48152.88 | 5311.42 → 5416.17 | 1 → 1 | 47503.29 → 46723.67 | 4853.88 → 4879.42 |
| calls | 22889.67 → 21155.21 | 803.71 → 801 | 1 → 1 | 22008.79 → 21117.79 | 449.96 → 398.88 |
| dynamic | 44.13 → 46.25 | 45.46 → 48.54 | – → 88 | 12.75 → 12.83 | 12.79 → 12.79 |
| fib | 65781 → 67103.67 | 1544.58 → 1573.17 | 1 → 1 | 62706.79 → 64093.04 | 314.92 → 312.38 |
| fixed8 | 21939.08 → 22767.25 | 594.5 → 591.96 | 1 → 1 | 21592.92 → 21290.92 | 125.21 → 122.58 |
| invoice | 280.04 → 285.13 | 281.92 → 282.38 | – → 6 | 271.25 → 265.08 | 276.17 → 269.42 |
| lucas | 81866.96 → 82641.96 | 1823.71 → 1778.92 | 1 → 1 | 79686.13 → 80954.04 | 435.04 → 428.21 |
| short | 166.21 → 149.88 | 174.79 → 164.63 | 8 → 8 | 132.42 → 131.88 | 5.17 → 5.17 |
| strided7 | 33547.29 → 33317.67 | 859.54 → 791.67 | 1 → 1 | 33653.83 → 33443.79 | 310.54 → 218.75 |
| tree | 22185.79 → 20935.5 | 1631.71 → 1578 | 1 → 1 | 21444.21 → 20489.71 | 48792.88 → 47428.96 |

### windows-x86_64 first use

| Workload | First VM | First automatic | Crossover | Warm VM | Warm eager JIT |
|---|---:|---:|---:|---:|---:|
| arithmetic | 49066.1 → 49360.1 | 4972.2 → 4956.6 | 1 → 1 | 49112.6 → 49077 | 4107.5 → 4115.1 |
| calls | 26264.4 → 27283.1 | 1213.9 → 1202.1 | 1 → 1 | 26452.5 → 27246.4 | 331.3 → 332.6 |
| dynamic | 72.7 → 81.8 | 77 → 76.1 | – → 1 | 18.7 → 18.7 | 18.6 → 18.6 |
| fib | 88720.5 → 93476.1 | 2137.9 → 2140.5 | 1 → 1 | 87747.9 → 92856.6 | 302.6 → 300.3 |
| fixed8 | 30786.2 → 30669.4 | 1060.3 → 1059.3 | 1 → 1 | 30923.6 → 30615.7 | 114.2 → 115.4 |
| invoice | 273.9 → 280.4 | 281.9 → 279.9 | – → 6 | 234.9 → 234.7 | 235.8 → 236.2 |
| lucas | 107864.1 → 111867.2 | 2604.5 → 2491.2 | 1 → 1 | 107405.1 → 110682.1 | 310.7 → 310 |
| short | 194.5 → 221.6 | 231.5 → 245.6 | 10 → 9 | 172.5 → 179.4 | 6.5 → 6.4 |
| strided7 | 49639.1 → 50119.9 | 1390.9 → 1321.7 | 1 → 1 | 49798 → 50061.6 | 336.9 → 234.6 |
| tree | 27821.5 → 28365.8 | 2340.8 → 2317.8 | 1 → 1 | 27764.8 → 28324.7 | 55844 → 56489.5 |
