Run 50443679861. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 27 | 18 | 25 | 4 |
| cold | 8 | 17 | 15 | 17 | 0 |
| warm | 1 | 5 | 0 | 0 | 2 |
| warm | 8 | 2 | 2 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.017157 | 0.016000 | 0.001157 | 0 | 0 | 0 | 1/3 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 0.030486 | -0.148000 | — | -1 | -5 | 0 | 2/3 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 0.014292 | -0.100000 | — | 4 | -1 | 0 | 1/3 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 0.447509 | -0.240000 | 0.652509 | -1 | 0 | -440 | 1/3 |
| Synthetic cold | kujo-source | all | 8 | kujo find | 0.000531 | -0.292000 | — | -4 | 1 | -1328 | 2/3 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.009234 | -0.235000 | 0.488234 | -3 | 0 | -712 | 2/3 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 0.346264 | -0.484000 | 1.311555 | -6 | 0 | -1240 | 2/3 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 0.750296 | -0.277000 | 2.012587 | -13 | 0 | -1600 | 2/3 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 12.888508 | 3.178000 | 9.055508 | -6 | 0 | -1224 | 0/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 0.518965 | -0.875000 | — | -7 | 0 | -1240 | 0/3 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 0.927904 | -0.876000 | — | 12 | -3 | -992 | 2/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.144260 | 0.410000 | — | 52 | 17 | -1080 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 1.145864 | -1.321000 | — | 70 | 24 | -568 | 1/3 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1.069378 | 1.033000 | 0.022798 | 0 | 1 | 0 | 1/5 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1.007705 | 0.999000 | 0.015722 | 0 | 1 | 0 | 0/5 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | kujo find | 1.836087 | 1.775000 | 0.001170 | 0 | -1 | 0 | 0/5 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1.529534 | 1.547000 | -0.008957 | 0 | -1 | 0 | 1/5 |
| Production cold | linux-6.12 | all | 1 | kujo find | 32.862238 | -0.465000 | 31.268147 | -7 | 0 | -1240 | 2/5 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 15.645083 | -2.286000 | 17.931083 | -11 | 0 | -1600 | 1/5 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 3.129018 | -3.060000 | 2.903018 | -5 | 0 | -960 | 3/5 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 2.758274 | -5.600000 | 7.076274 | -14 | 0 | -1616 | 1/5 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 13.789149 | -12.843000 | 20.571149 | -8 | 0 | -960 | 2/5 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 20.649863 | -8.245000 | 21.371863 | -12 | 0 | -1320 | 1/5 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 29.840254 | -0.808000 | — | -12 | 0 | -1600 | 2/5 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 0.621782 | -2.340000 | — | -45 | -7 | -2080 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1.995006 | -7.569000 | — | -44 | -5 | -568 | 2/5 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 0.401551 | -5.993000 | — | -48 | 3 | -1040 | 1/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 2.223376 | 2.396000 | -3.148624 | 8 | 0 | 1384 | 4/5 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 12.149969 | 3.310000 | 5.917969 | -2 | 0 | 592 | 2/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 2.490198 | 0.264000 | -0.653458 | -2 | 0 | -960 | 3/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 2.765464 | -0.537000 | 1.777808 | -12 | 0 | -1344 | 3/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 36.149344 | -0.290000 | 36.562344 | -6 | 0 | -1224 | 1/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 32.831744 | 0.301000 | 32.159744 | -14 | 0 | -1616 | 2/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 23.023603 | 0.340000 | 20.349603 | 0 | -1 | -960 | 1/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 15.713023 | 1.279000 | 13.855023 | -2 | 0 | -448 | 3/5 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 13.101078 | 0.836000 | 13.077078 | -10 | 0 | -832 | 0/5 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 0.025149 | -3.593000 | — | -28 | -3 | -1344 | 3/5 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 9.670920 | 0.013000 | — | -35 | -1 | -1552 | 1/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 4.873670 | -2.386000 | — | -22 | 0 | -1360 | 2/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 14.675961 | -5.617000 | — | -22 | -8 | -1064 | 1/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 7.079419 | -6.488000 | — | -47 | -8 | -1528 | 2/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 8.302616 | -0.284000 | 7.890064 | -18 | 0 | -1800 | 0/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 6.126525 | -0.869000 | 8.529525 | -6 | 0 | -1240 | 2/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 19.654183 | 0.854000 | 19.179551 | -12 | 0 | -1344 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 8.225813 | -0.456000 | 9.550813 | -2 | 0 | -448 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 13.127046 | -2.107000 | 17.682046 | -10 | 0 | -832 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 8.352234 | -6.448000 | — | -27 | -7 | -1344 | 3/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 34.010398 | -5.730000 | — | -43 | -7 | -1808 | 1/5 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 24.304064 | -5.026000 | — | -43 | -14 | -1552 | 2/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 0.108059 | -6.119000 | — | -27 | -4 | -568 | 4/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 25.518494 | -7.043000 | — | -46 | -7 | -1040 | 1/5 |
