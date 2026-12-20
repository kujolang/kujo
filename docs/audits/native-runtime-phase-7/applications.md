# Linux x64 application recheck

The first run used 11 processes and three warm passes. The independent recheck rotated four modes over 32 rounds, with a first pass and 11 warm passes per child. Each child ran all six kernels on the same dataset. C did not run in the recheck. Ratios use earlier divided by later elapsed time. The paired range uses order statistics 10 and 23 of 32. A range spanning one leaves direction uncertain.

## compact

Automatic wall ms 9.132 → 9.322. Automatic peak MiB 32.461 → 32.357. Candidate VM peak 37.896 MiB. Automatic overhead -14.616%.

| Kernel | Initial gain | VI → VII automatic µs | Recheck gain | Paired range | VI → VII VM µs |
|---|---:|---:|---:|---:|---:|
| nested_calls | 0.963 | 50.665 → 50.735 | 0.999 | 0.985–1.004 | 2495.577 → 2550.37 |
| bucket_array | 0.791 | 4.946 → 5.128 | 0.964 | 0.78–1.041 | 6.031 → 5.825 |
| keyed_counts | 0.707 | 20.747 → 21.295 | 0.974 | 0.893–0.994 | 21.959 → 22.141 |
| utf8_scan | 0.695 | 13.143 → 13.887 | 0.946 | 0.884–0.976 | 13.746 → 14.761 |
| dynamic_logs | 1.038 | 53.486 → 49.576 | 1.079 | 0.995–1.1 | 54.118 → 49.573 |
| json_decode | 0.827 | 107.999 → 109.161 | 0.989 | 0.96–1.015 | 107.526 → 106.842 |

## wide

Automatic wall ms 34.457 → 34.177. Automatic peak MiB 52.459 → 52.316. Candidate VM peak 51.85 MiB. Automatic overhead 0.9%.

| Kernel | Initial gain | VI → VII automatic µs | Recheck gain | Paired range | VI → VII VM µs |
|---|---:|---:|---:|---:|---:|
| nested_calls | 1 | 394.35 → 388.983 | 1.014 | 0.988–1.021 | 19703.506 → 20124.297 |
| bucket_array | 1.335 | 11.331 → 10.414 | 1.088 | 1–1.13 | 9.88 → 9.316 |
| keyed_counts | 0.984 | 151.129 → 154.957 | 0.975 | 0.96–1.022 | 147.959 → 150.494 |
| utf8_scan | 1.032 | 85.914 → 89.216 | 0.963 | 0.937–0.997 | 83.33 → 88.53 |
| dynamic_logs | 1.079 | 430.47 → 387.91 | 1.11 | 1.074–1.127 | 423.63 → 380.111 |
| json_decode | 0.936 | 837.832 → 839.073 | 0.999 | 0.987–1.006 | 828.225 → 832.97 |

## sparse

Automatic wall ms 21.14 → 20.642. Automatic peak MiB 46.016 → 45.809. Candidate VM peak 45.842 MiB. Automatic overhead -0.072%.

| Kernel | Initial gain | VI → VII automatic µs | Recheck gain | Paired range | VI → VII VM µs |
|---|---:|---:|---:|---:|---:|
| nested_calls | 0.993 | 193.776 → 194.904 | 0.994 | 0.974–1 | 9872.284 → 10105.423 |
| bucket_array | 1.012 | 8.611 → 8.811 | 0.977 | 0.937–1.144 | 8.599 → 8.326 |
| keyed_counts | 1.037 | 117.754 → 113.474 | 1.038 | 0.977–1.064 | 110.628 → 110.28 |
| utf8_scan | 0.967 | 42.202 → 44.198 | 0.955 | 0.917–1.004 | 41.669 → 43.957 |
| dynamic_logs | 1.07 | 215.703 → 191.985 | 1.124 | 1.101–1.171 | 211.922 → 190.316 |
| json_decode | 0.942 | 426.719 → 422.994 | 1.009 | 0.988–1.024 | 414.989 → 419.529 |

## Separate paired controls

Strict AI replay, 15 measured launches per executable, end-to-end ms 4.064 → 3.822.

Invoice VM recheck, 42 pairs, warm µs 146.301 → 133.447.

10,000-file static-site build, 11 launches per executable, pipeline ms 301.171 → 301.131. Reported async read stage ms 103.213 → 102.064. Overlapping stages are not additive.

## linux-x86_64 call sweep

Control is Phase VI. Instrumented frontend medians in µs from 31 launches per executable.

- parse_ns 328.524 → 335.617
- compile_ns 179.335 → 175.227
- setup_ns 34.695 → 38.502

Warm ns per invocation of the whole function, 11 independent processes, 15 warm samples each. Timer quantization affects tiny C values. The composed algorithm executes a different number of host operations.

| Steps | VI → VII ns | VII ns / guest step | Serial C ns |
|---:|---:|---:|---:|
| 1 | 7765 → 4699 | 4699 | 30 |
| 2 | 8906 → 5410 | 2705 | 30 |
| 4 | 9348 → 4709 | 1177.25 | 40 |
| 8 | 12133 → 4849 | 606.125 | 60 |
| 16 | 17212 → 4969 | 310.563 | 100 |
| 32 | 28343 → 4809 | 150.281 | 180 |
| 64 | 48911 → 4869 | 76.078 | 331 |
| 128 | 91281 → 4869 | 38.039 | 651 |
| 256 | 161031 → 4678 | 18.273 | 1282 |
| 512 | 8055 → 4769 | 9.314 | 2545 |
| 1024 | 10299 → 4989 | 4.872 | 5069 |
| 2048 | 14327 → 5140 | 2.51 | 10119 |
| 4096 | 24465 → 5050 | 1.233 | 20218 |
| 8192 | 42840 → 5871 | 0.717 | 40425 |
| 16384 | 84468 → 5851 | 0.357 | 80831 |
| 32768 | 158496 → 6843 | 0.209 | 161643 |
| 80000 | 388406 → 9908 | 0.124 | 400399 |

## macos-x86_64 call sweep

Control is Phase V. Instrumented frontend medians in µs from 31 launches per executable.

- parse_ns 358.977 → 348.735
- compile_ns 239.571 → 237.793
- setup_ns 69.338 → 61.351

Warm ns per invocation of the whole function, 11 independent processes, 15 warm samples each. Timer quantization affects tiny C values. The composed algorithm executes a different number of host operations.

| Steps | V → VII ns | VII ns / guest step | Serial C ns |
|---:|---:|---:|---:|
| 1 | 11060 → 7308 | 7308 | 0 |
| 2 | 11877 → 7021 | 3510.5 | 0 |
| 4 | 13783 → 7000 | 1750 | 0 |
| 8 | 17401 → 7069 | 883.625 | 0 |
| 16 | 24394 → 7053 | 440.813 | 0 |
| 32 | 38271 → 7142 | 223.188 | 0 |
| 64 | 67613 → 7096 | 110.875 | 0 |
| 128 | 124986 → 7028 | 54.906 | 0 |
| 256 | 233347 → 7083 | 27.668 | 1000 |
| 512 | 9760 → 7219 | 14.1 | 2000 |
| 1024 | 11577 → 7283 | 7.112 | 4000 |
| 2048 | 15403 → 7104 | 3.469 | 8000 |
| 4096 | 22918 → 7274 | 1.776 | 15000 |
| 8192 | 37859 → 7687 | 0.938 | 30000 |
| 16384 | 68103 → 7951 | 0.485 | 60000 |
| 32768 | 128081 → 9001 | 0.275 | 119000 |
| 80000 | 301167 → 11586 | 0.145 | 290000 |
