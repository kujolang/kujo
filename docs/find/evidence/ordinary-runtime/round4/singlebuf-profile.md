Run 50487222068. All strict losses including ties. Lower CPU and fewer input blocks compare each losing command with Blood. Round wins compare elapsed times at the same repetition index and never affect scoring.

| Cache | Workers | Losses | Lower CPU | Fewer input blocks | Zero round wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold | 1 | 25 | 23 | 25 | 0 |
| cold | 8 | 27 | 27 | 25 | 6 |
| warm | 8 | 1 | 1 | 0 | 0 |

Deltas are Kujo minus Blood. CPU sums user and system time within each sample. Residual is elapsed minus CPU within each sample, shown only for serial commands outside pipelines. It includes scheduling and I/O waits. Independent medians need not add up. Context switches and input blocks come from process resource counters.

| Matrix | Corpus | Workload | Workers | Tool | Elapsed ms | CPU ms | Residual ms | Voluntary | Involuntary | Input blocks | Round wins |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 1 | kujo find | 133.024406 | 0.113000 | 132.591406 | -1 | 0 | -696 | 2/3 |
| Synthetic cold | kujo-source | all | 1 | Kujo fd | 3.368613 | -0.360000 | 3.937613 | -11 | 0 | -1592 | 1/3 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 2.519829 | -0.442000 | 3.146829 | -6 | 0 | -1488 | 1/3 |
| Synthetic cold | kujo-source | startup | 1 | kujo find | 2.867650 | -0.384000 | 3.167650 | -9 | 0 | -1872 | 2/3 |
| Synthetic cold | kujo-source | all | 8 | Kujo fd | 19.484086 | -0.752000 | — | -16 | -1 | -1544 | 2/3 |
| Synthetic cold | kujo-source | regex | 8 | kujo find | 88.731107 | -0.234000 | — | 2 | -1 | -1368 | 1/3 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 3.045528 | -0.065000 | — | 7 | -3 | -1088 | 0/3 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 0.380200 | -0.279000 | — | -7 | -3 | -1544 | 1/3 |
| Synthetic cold | kujo-source | traversal-only | 8 | Kujo fd | 3.625295 | -0.751000 | — | -12 | 0 | -1816 | 1/3 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 18.279070 | -2.369000 | 20.388070 | -5 | 0 | -1208 | 2/3 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 116.615144 | -1.111000 | — | -5 | -1 | -1232 | 1/3 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 191.088307 | -1.832000 | 192.546307 | -14 | 0 | -1872 | 1/3 |
| Synthetic cold | generated-30000 | first | 1 | kujo find | 19.477581 | -0.168000 | 19.275581 | -7 | 0 | -1504 | 1/3 |
| Synthetic cold | generated-30000 | all | 8 | Kujo fd | 81.465162 | -2.229000 | — | 7 | -7 | -1552 | 1/3 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 51.611388 | -2.150000 | — | -3 | 0 | -1080 | 0/3 |
| Synthetic cold | generated-30000 | extension | 8 | Kujo fd | 38.467348 | -2.531000 | — | 5 | -2 | -1544 | 0/3 |
| Synthetic cold | generated-30000 | metadata | 8 | kujo find | 27.395611 | -15.012000 | — | -1 | -23 | -872 | 0/3 |
| Synthetic cold | generated-30000 | metadata | 8 | Kujo fd | 23.726350 | -14.798000 | — | -10 | -17 | -1440 | 1/3 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 14.870875 | -2.718000 | — | 25 | 5 | -1552 | 1/3 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 116.112031 | -76.256000 | — | -91 | -49 | 0 | 1/3 |
| Production cold | linux-6.12 | default | 1 | kujo find | 312.353769 | -1.178000 | 311.348769 | -7 | 0 | -1304 | 2/5 |
| Production cold | linux-6.12 | all | 1 | kujo find | 85.940801 | -7.361000 | 92.743801 | -4 | 0 | -1224 | 1/5 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 327.680018 | -5.740000 | 332.992018 | -12 | 0 | -1600 | 2/5 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 405.995439 | -17.757000 | 430.639439 | 0 | 0 | -992 | 1/5 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 330.325356 | -14.605000 | 357.061356 | -7 | 0 | -1488 | 1/5 |
| Production cold | linux-6.12 | default | 8 | kujo find | 67.788772 | -11.249000 | — | -53 | -12 | -1328 | 1/5 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 74.741254 | -12.041000 | — | -54 | -6 | -1816 | 1/5 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 27.015062 | -12.800000 | — | -44 | -8 | -1552 | 3/5 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 154.697245 | -13.026000 | — | -37 | -14 | -1080 | 2/5 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 107.632068 | -12.165000 | — | -42 | -9 | -1544 | 2/5 |
| Production cold | linux-6.12 | metadata | 8 | kujo find | 91.447274 | -42.916000 | — | -41 | -86 | -872 | 2/5 |
| Production cold | linux-6.12 | metadata | 8 | Kujo fd | 58.719127 | -40.548000 | — | -56 | -28 | -1440 | 3/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 499.061417 | 0.413000 | 497.506417 | -2 | 0 | -1200 | 1/5 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 175.049499 | -0.647000 | 176.519499 | -12 | 0 | -1600 | 1/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 42.016077 | -3.612000 | 45.617077 | -6 | 0 | -1464 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 26.592485 | -3.960000 | 30.672485 | -14 | 0 | -1872 | 3/5 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 800.996092 | -5.696000 | 810.080092 | -4 | 1 | -992 | 2/5 |
| Production cold | kubernetes-v1.32.0 | first | 1 | Kujo fd | 0.677102 | -0.476000 | 0.830102 | -13 | 0 | -1856 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 9.523789 | -8.692000 | — | -23 | -14 | 1624 | 2/5 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 26.786232 | -9.181000 | — | -23 | -17 | 832 | 0/5 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 5.092320 | -6.555000 | — | -45 | -2 | -1552 | 3/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 47.785424 | -8.191000 | — | -22 | -5 | -1376 | 2/5 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 63.418102 | -9.393000 | — | -37 | -5 | -1824 | 2/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 90.568777 | -4.985000 | — | -31 | 2 | -1104 | 0/5 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 15.659519 | -7.192000 | — | -36 | -4 | -1552 | 1/5 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 188.058322 | -3.502000 | 191.043322 | -9 | 0 | -1304 | 2/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 524.732414 | -2.592000 | 525.064414 | -5 | 0 | -1224 | 1/5 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 165.634451 | -3.893000 | 170.347451 | -12 | 0 | -1600 | 1/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 687.762997 | -1.754000 | 688.877997 | -2 | 0 | -1184 | 2/5 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 247.117034 | -1.576000 | 248.054034 | -11 | 0 | -1592 | 1/5 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 205.489020 | -4.340000 | 207.604020 | -14 | 0 | -1872 | 3/5 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 62.117197 | -8.266000 | — | -15 | 0 | -1104 | 3/5 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 9.382124 | -8.410000 | — | -23 | -9 | -1080 | 2/5 |
