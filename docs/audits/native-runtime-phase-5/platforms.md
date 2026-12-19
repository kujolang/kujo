# Production-profile evidence

These are paired native-default builds from 707c1d14 and a3034318 on the same hosted runner per platform. Release settings used thin LTO, one codegen unit and normal stripping. Both binaries executed all ten cases. The driver rotated seven processes per mode, checked every result and ran six-mode output comparisons. The live memory experiment used three rounds per mode, separate from timing. Read the [methodology](../../../benchmarks/cross-language/native-runtime/phase5/README.md) before comparing platforms. A hosted runner is not a dedicated benchmark machine.

[Workflow 50506803275](https://github.com/kujolang/kujo/actions/runs/50506803275) retains the raw samples until artifact expiry. The reports below preserve distributions, source and executable hashes, build flags, identified hardware, timing intervals, memory traces and the archive digest. Each archive digest was verified and local recomputation from its samples reproduced the timing and latency summaries. Each differential and growth report was checked against the measured binary hashes.

## Warm automatic runtime divided by C

| Platform | Fib | Lucas | Tree | Fixed 8 | Stride 7 | Scatter | Calls | Short | Arithmetic | Invoice |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| macos x86_64 | 1.45 | 1.8 | 1.27 | 1.38 | 1.97 | 1.57 | 1.04 | 4.75 | 1.03 | 1.18 |
| macos aarch64 | 1.34 | 1.49 | 0.86 | 0.81 | 2.05 | 1.47 | 1.04 | 2.77 | 1.08 | 1.3 |
| linux aarch64 | 1.26 | 2.34 | 1.28 | 1.68 | 2.16 | 1.25 | 1.12 | 3.66 | 1.02 | 1.49 |
| linux x86_64 | 1.17 | 1.02 | 0.83 | 1.47 | 1.98 | 1.4 | 0.84 | 2.33 | 0.97 | 1.77 |
| windows x86_64 | 0.7 | 1.24 | 0.76 | 1.24 | 1.84 | 1.47 | 1.06 | 2.89 | 1.05 | 1 |

## First-use and memory

Times in ms, memory in MiB. Startup includes child launch. Check includes the CLI. Peak is the Fibonacci process. Live RSS uses a larger generated program with 160 distinct loops, then another 1,000 calls. RSS and Windows working set are different OS metrics. A stable median does not prove leak freedom.

| Platform | IV startup | V startup | IV check | V check | IV auto peak | V VM peak | V auto peak | V over VM | V live before | First site | 160 sites | +1,000 calls |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| macos x86_64 | 13.249 | 14.87 | 14.281 | 15.79 | 8.13 | 5.54 | 7.02 | 26.64% | 11.04 | 12.54 | 14.5 | 14.52 |
| macos aarch64 | 13.769 | 12.48 | 18.153 | 13.864 | 11.59 | 8.55 | 10.25 | 19.93% | 13.17 | 15.48 | 20.42 | 20.42 |
| linux aarch64 | 4.59 | 4.57 | 5.201 | 5.435 | 41.46 | 29.39 | 32.94 | 12.07% | 34.36 | 40.82 | 48.38 | 48.38 |
| linux x86_64 | 4.723 | 4.968 | 5.465 | 4.939 | 41.81 | 34.57 | 33.54 | -2.99% | 38.15 | 41.11 | 51.68 | 51.68 |
| windows x86_64 | 8.795 | 8.893 | 9.608 | 9.863 | 12.79 | 9.41 | 10.95 | 16.31% | 13.34 | 15.05 | 17.64 | 17.64 |

## macos x86_64

[Summary and memory](production/phase5-macos-15-intel.json) · [Raw archive](https://github.com/kujolang/kujo/actions/runs/50506803275/artifacts/17318414174) · Apple clang version 17.0.0 (clang-1700.0.13.5)

| Case | IV auto | V auto | C | IV/V | Signal | IV cold | V cold | V break-even | V VM peak | V auto peak |
|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| arithmetic | 3.729 | 3.716 | 3.592 | 1 | noise_or_mixed | 4.584 | 4.551 | 1 | 5.48 | 6.81 |
| calls | 0.305 | 0.302 | 0.29 | 1.01 | noise_or_mixed | 1.177 | 1.153 | 1 | 5.51 | 6.84 |
| dynamic | 0.058 | 0.025 | 0.016 | 2.3 | improvement | 0.15 | 0.165 | — | 7.76 | 7.73 |
| fib | 0.462 | 0.246 | 0.17 | 1.88 | improvement | 9.608 | 2.657 | 1 | 5.54 | 7.02 |
| fixed8 | 0.213 | 0.125 | 0.091 | 1.7 | improvement | 1.19 | 1.032 | 1 | 5.45 | 6.86 |
| invoice | 0.514 | 0.526 | 0.445 | 0.98 | noise_or_mixed | 0.571 | 0.579 | — | 7.24 | 7.25 |
| lucas | 0.422 | 0.316 | 0.176 | 1.34 | improvement | 10.732 | 3.312 | 1 | 5.56 | 7.17 |
| short | 0.01 | 0.01 | 0.002 | 1.01 | noise_or_mixed | 0.53 | 0.519 | 7 | 5.59 | 7.07 |
| strided7 | 0.485 | 0.365 | 0.185 | 1.33 | improvement | 1.667 | 1.408 | 1 | 5.48 | 6.89 |
| tree | 88.016 | 0.093 | 0.073 | 948.06 | improvement | 94.276 | 2.748 | 1 | 5.5 | 7.06 |

## macos aarch64

[Summary and memory](production/phase5-macos-15.json) · [Raw archive](https://github.com/kujolang/kujo/actions/runs/50506803275/artifacts/17318792325) · Apple clang version 17.0.0 (clang-1700.0.13.5)

| Case | IV auto | V auto | C | IV/V | Signal | IV cold | V cold | V break-even | V VM peak | V auto peak |
|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| arithmetic | 4.473 | 4.506 | 4.181 | 0.99 | noise_or_mixed | 4.88 | 4.868 | 1 | 8.47 | 10.09 |
| calls | 0.43 | 0.364 | 0.349 | 1.18 | noise_or_mixed | 0.977 | 0.831 | 1 | 8.5 | 10.08 |
| dynamic | 0.03 | 0.015 | 0.01 | 2.03 | improvement | 0.049 | 0.046 | 9 | 10.81 | 10.67 |
| fib | 0.301 | 0.339 | 0.253 | 0.89 | noise_or_mixed | 5.716 | 1.629 | 1 | 8.55 | 10.25 |
| fixed8 | 0.178 | 0.119 | 0.146 | 1.49 | improvement | 0.659 | 0.546 | 1 | 8.34 | 10.14 |
| invoice | 0.254 | 0.259 | 0.2 | 0.98 | noise_or_mixed | 0.28 | 0.259 | 6 | 10.27 | 10.27 |
| lucas | 0.404 | 0.253 | 0.17 | 1.6 | improvement | 7.11 | 1.952 | 1 | 8.63 | 10.38 |
| short | 0.006 | 0.006 | 0.002 | 1.02 | noise_or_mixed | 0.18 | 0.174 | 8 | 8.61 | 10.19 |
| strided7 | 0.389 | 0.316 | 0.154 | 1.23 | improvement | 0.951 | 0.93 | 1 | 8.47 | 10.17 |
| tree | 49.468 | 0.061 | 0.071 | 809.29 | improvement | 54.652 | 1.572 | 1 | 8.47 | 10.28 |

## linux aarch64

[Summary and memory](production/phase5-ubuntu-24.04-arm.json) · [Raw archive](https://github.com/kujolang/kujo/actions/runs/50506803275/artifacts/17317762774) · Ubuntu clang version 18.1.3 (1ubuntu1)

| Case | IV auto | V auto | C | IV/V | Signal | IV cold | V cold | V break-even | V VM peak | V auto peak |
|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| arithmetic | 3.567 | 3.607 | 3.546 | 0.99 | noise_or_mixed | 9.892 | 9.301 | 1 | 29.39 | 32.28 |
| calls | 0.287 | 0.291 | 0.259 | 0.98 | noise_or_mixed | 6.691 | 6.133 | 1 | 29.39 | 27.18 |
| dynamic | 0.055 | 0.016 | 0.013 | 3.52 | improvement | 0.076 | 0.08 | — | 33.65 | 33.66 |
| fib | 0.337 | 0.217 | 0.172 | 1.55 | improvement | 12.148 | 8.772 | 1 | 29.39 | 32.94 |
| fixed8 | 0.246 | 0.173 | 0.103 | 1.42 | improvement | 5.246 | 5.381 | 1 | 29.39 | 27.21 |
| invoice | 0.252 | 0.256 | 0.171 | 0.98 | noise_or_mixed | 0.266 | 0.272 | 5 | 31.78 | 31.78 |
| lucas | 0.422 | 0.274 | 0.117 | 1.54 | improvement | 14.879 | 8.88 | 1 | 29.42 | 32.97 |
| short | 0.006 | 0.006 | 0.002 | 0.99 | noise_or_mixed | 0.227 | 0.222 | 42 | 29.39 | 32.27 |
| strided7 | 0.531 | 0.46 | 0.212 | 1.15 | improvement | 6.332 | 5.97 | 1 | 29.38 | 27.22 |
| tree | 46.003 | 0.066 | 0.052 | 692.59 | improvement | 56.195 | 6.454 | 1 | 29.37 | 28.97 |

## linux x86_64

[Summary and memory](production/phase5-ubuntu-latest.json) · [Raw archive](https://github.com/kujolang/kujo/actions/runs/50506803275/artifacts/17317693058) · Ubuntu clang version 21.1.8 (6ubuntu1)

| Case | IV auto | V auto | C | IV/V | Signal | IV cold | V cold | V break-even | V VM peak | V auto peak |
|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| arithmetic | 4.37 | 4.308 | 4.43 | 1.01 | noise_or_mixed | 4.948 | 5.016 | 1 | 34.79 | 37.73 |
| calls | 0.365 | 0.348 | 0.415 | 1.05 | noise_or_mixed | 0.833 | 1.053 | 1 | 34.56 | 31.55 |
| dynamic | 0.026 | 0.014 | 0.01 | 1.9 | improvement | 0.103 | 0.106 | 67 | 37.45 | 37.58 |
| fib | 0.301 | 0.24 | 0.205 | 1.25 | improvement | 7.239 | 1.898 | 1 | 34.57 | 33.54 |
| fixed8 | 0.187 | 0.114 | 0.078 | 1.64 | improvement | 1.143 | 0.919 | 1 | 34.61 | 31.64 |
| invoice | 0.324 | 0.3 | 0.17 | 1.08 | noise_or_mixed | 0.328 | 0.315 | 1 | 35.87 | 35.75 |
| lucas | 0.304 | 0.193 | 0.189 | 1.58 | noise_or_mixed | 8.299 | 2.414 | 1 | 34.71 | 35.54 |
| short | 0.006 | 0.006 | 0.003 | 0.97 | noise_or_mixed | 0.251 | 0.246 | 9 | 34.63 | 37.62 |
| strided7 | 0.34 | 0.292 | 0.147 | 1.17 | noise_or_mixed | 1.38 | 1.261 | 1 | 34.52 | 31.55 |
| tree | 37.862 | 0.059 | 0.071 | 646.65 | improvement | 46.736 | 2.086 | 1 | 34.58 | 33.32 |

## windows x86_64

[Summary and memory](production/phase5-windows-latest.json) · [Raw archive](https://github.com/kujolang/kujo/actions/runs/50506803275/artifacts/17317479219) · clang version 20.1.8

| Case | IV auto | V auto | C | IV/V | Signal | IV cold | V cold | V break-even | V VM peak | V auto peak |
|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| arithmetic | 3.825 | 3.732 | 3.564 | 1.03 | noise_or_mixed | 4.609 | 4.563 | 1 | 9.37 | 10.84 |
| calls | 0.299 | 0.296 | 0.279 | 1.01 | noise_or_mixed | 1.191 | 1.188 | 1 | 9.39 | 10.93 |
| dynamic | 0.023 | 0.014 | 0.01 | 1.58 | improvement | 0.072 | 0.078 | — | 12.16 | 12.16 |
| fib | 0.212 | 0.108 | 0.155 | 1.96 | improvement | 6.126 | 1.892 | 1 | 9.41 | 10.95 |
| fixed8 | 0.142 | 0.1 | 0.08 | 1.42 | improvement | 1.13 | 1.026 | 1 | 9.4 | 10.93 |
| invoice | 0.168 | 0.162 | 0.162 | 1.04 | noise_or_mixed | 0.229 | 0.215 | 6 | 11.27 | 11.28 |
| lucas | 0.235 | 0.146 | 0.117 | 1.61 | improvement | 6.774 | 2.274 | 1 | 9.41 | 11.08 |
| short | 0.005 | 0.005 | 0.002 | 1 | noise_or_mixed | 0.177 | 0.201 | 12 | 9.48 | 11.02 |
| strided7 | 0.284 | 0.266 | 0.145 | 1.07 | improvement | 1.338 | 1.286 | 1 | 9.4 | 10.91 |
| tree | 45.173 | 0.036 | 0.047 | 1247.88 | improvement | 49.702 | 2.081 | 1 | 9.41 | 10.92 |
