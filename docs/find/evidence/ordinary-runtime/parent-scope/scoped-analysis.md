Of 43 previous losses, 20 now win. 23 still lose and 21 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.028125 | 0.011533 | -0.013339 | 0.942000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | default | Kujo fd | 1 | 0.016225 | -0.030919 | -0.014220 | 0.905000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | -0.051923 | 0.010676 | 0.023282 | 2.562000 | -1 | 0 | 0 |
| Synthetic warm | generated-30000 | default | Kujo fd | 8 | 0.031878 | -0.172527 | 0.051903 | 4.601000 | -15 | -6 | 0 |
| Synthetic warm | generated-30000 | startup | Kujo fd | 8 | 0.043122 | -0.038847 | -0.018316 | 0.556000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.367364 | -0.184313 | -0.787361 | 2.097000 | -3 | 0 | -240 |
| Synthetic cold | kujo-source | all | kujo find | 1 | -0.731015 | 0.552522 | 1.029416 | 1.554000 | -3 | 0 | -960 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -0.317544 | 0.063197 | 0.239883 | 4.706000 | -3 | 0 | -960 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 1.082367 | 1.324063 | -0.459582 | 3.753000 | 5 | -3 | 1056 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | 1.026043 | 0.463724 | -0.298428 | 3.674000 | 8 | -2 | 448 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.226265 | 0.112612 | -0.545940 | 3.095000 | 7 | -1 | 576 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.378170 | 0.862279 | -0.338087 | 3.307000 | 29 | -4 | 840 |
| Synthetic cold | kujo-source | extension | Kujo fd | 8 | -0.088707 | 0.179855 | 0.028911 | 3.145000 | 18 | 0 | -24 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 0.470907 | 0.465858 | -0.255812 | 3.357000 | 25 | 0 | 792 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.628423 | 0.084091 | -0.670093 | 3.669000 | 11 | -1 | 848 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -1.060962 | 1.001699 | -0.314796 | 6.612000 | 15 | -1 | 592 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.559619 | 0.824296 | 0.388221 | 6.308000 | 9 | -1 | -264 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.372925 | 0.665735 | -0.482869 | 3.187000 | 15 | 0 | 1216 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | -0.125013 | 0.161495 | 0.028335 | 3.126000 | 24 | 0 | 296 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.234790 | 0.699677 | 0.230752 | 8.224000 | -3 | 0 | -240 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | 0.879605 | -1.150017 | 0.726194 | 15.934000 | -3 | 0 | -712 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | 1.384964 | -1.301033 | -0.668089 | 15.484000 | -4 | 0 | -752 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | 3.741670 | -1.328793 | 1.679098 | 15.564000 | -10 | 0 | -1304 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 1.566336 | -0.108017 | -2.080645 | 25.930000 | -11 | 0 | -1544 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.256569 | 1.384905 | 0.668504 | 13.383000 | 49 | -7 | 1048 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | -0.021387 | 0.703247 | 0.466042 | 12.975000 | 45 | -7 | 440 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.220040 | 0.876130 | -0.085360 | 26.402000 | 84 | -1 | 568 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.943557 | 0.644563 | -0.542695 | 24.340000 | 36 | 14 | 816 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | 0.196585 | -0.176525 | -0.598121 | 24.754000 | 40 | -5 | -32 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | 0.014784 | 0.324839 | -0.320566 | 24.947000 | 52 | -2 | 784 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 1.800126 | 1.528455 | -0.185135 | 24.663000 | 95 | 1 | 1208 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 1.295851 | 0.484467 | -0.418749 | 23.535000 | 55 | 0 | 288 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 79.968138 | 0.619370 | 0.048601 | 378.777000 | -109 | -47 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 80.988474 | -1.426776 | 8.690825 | 377.097000 | -109 | -55 | 0 |
| Production warm | linux-6.12 | default | Kujo fd | 1 | 0.342341 | -3.223739 | -0.776203 | 37.814000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 1 | 0.012613 | -0.008473 | -0.002452 | 0.563000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 8 | -0.005534 | 0.000834 | 0.010214 | 0.575000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | 7.849538 | -3.389525 | -3.381960 | 92.266000 | -4 | 0 | -1224 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -2.810365 | 8.071758 | -0.335318 | 93.929000 | -10 | 1 | -1800 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -0.745854 | 16.835145 | 12.251618 | 93.609000 | -2 | 1 | -968 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -7.367493 | 13.683997 | 20.413552 | 90.629000 | -8 | 0 | -1544 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 6.753038 | 47.469295 | 29.324247 | 89.147000 | -5 | 0 | -1008 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | -8.479032 | 20.560502 | 2.340517 | 90.088000 | -10 | 0 | -1560 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | 0.955740 | -2.736837 | -0.971519 | 140.965000 | -25 | -8 | -544 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.935176 | -0.473812 | -0.058526 | 139.225000 | -19 | -17 | 568 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 0.770645 | 1.735986 | 8.339124 | 83.570000 | -1 | 1 | 984 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | -2.378549 | 0.302244 | -67.997471 | 69.094000 | -5 | 1 | -1224 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 0.636081 | -5.978112 | -4.540454 | 68.054000 | -11 | 1 | -1800 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 0.071103 | -21.124709 | -55.267998 | 67.518000 | -4 | 0 | -968 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 5.605305 | 3.015584 | -3.995466 | 67.356000 | -5 | 0 | -1008 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -3.377859 | 2.771097 | 0.608770 | 69.329000 | -11 | 0 | -1560 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -1.736727 | 1.791422 | 21.053310 | 119.286000 | -4 | 1 | -944 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -0.904209 | 2.580893 | -14.953826 | 78.215000 | -4 | -1 | -1224 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 7.750117 | 0.933335 | -25.965536 | 77.955000 | -11 | 0 | -1800 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -7.404646 | 11.435646 | 22.377720 | 67.416000 | -1 | 0 | -328 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 1.368289 | 5.504394 | -3.143831 | 69.471000 | -8 | 0 | -968 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.410799 | 1.206835 | 0.456905 | 128.535000 | -4 | -13 | 1904 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.371155 | -0.061462 | 0.039148 | 128.040000 | -16 | -22 | 1296 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -1.049012 | 0.611190 | 0.071885 | 106.568000 | 0 | -9 | 568 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 1.321799 | -3.340665 | 0.017588 | 53.450000 | -10 | 0 | -1320 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 2.263492 | 2.836695 | 7.567996 | 54.030000 | -16 | 0 | -1632 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 4.139825 | -5.394547 | -2.059559 | 52.018000 | -4 | 0 | -968 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -5.630599 | 2.823554 | 6.209293 | 50.735000 | -1 | -1 | -328 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -10.938294 | 0.066375 | 1.504535 | 49.610000 | -7 | -1 | -968 |

Optional directory trace comparison omitted.
