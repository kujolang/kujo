Of 45 previous losses, 25 now win. 20 still lose and 18 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039231 | 0.022043 | 0.075271 | 1.263000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | default | Kujo fd | 1 | 0.007264 | -0.054429 | 0.027906 | 1.181000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | -0.078527 | 0.007008 | 0.108993 | 0.739000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 4.960745 | 4.980433 | -16.590098 | 2.980000 | -2 | 0 | -464 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.108545 | 0.118840 | -0.075653 | 2.091000 | 1 | 0 | -312 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 1.489200 | 1.704508 | 0.236805 | 2.766000 | -38 | -4 | -232 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | -0.227017 | 0.182227 | 0.406384 | 2.566000 | -46 | -4 | -736 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.689746 | 0.531749 | 0.078941 | 1.970000 | -40 | -5 | -976 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.345857 | 0.972997 | -0.038228 | 2.060000 | -38 | -4 | -720 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 0.899259 | 0.718339 | -0.215373 | 1.944000 | -28 | -5 | -752 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 1.264043 | 2.418619 | 0.947946 | 2.712000 | -36 | -5 | -696 |
| Synthetic cold | kujo-source | metadata | Kujo fd | 8 | -0.450034 | 0.346445 | -0.181223 | 2.332000 | -45 | -5 | -1448 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.344797 | 0.429341 | -0.523821 | 6.325000 | -26 | -6 | -968 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.482261 | 2.196554 | 0.721551 | 2.224000 | -24 | -6 | -72 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | 0.304645 | 0.356325 | -0.058367 | 1.945000 | -32 | -6 | -888 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.888681 | 0.313319 | -0.173100 | 10.062000 | -3 | -1 | -480 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | 0.596935 | -2.969859 | 2.654962 | 118.703000 | -1 | 1 | -936 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.023798 | 1.932298 | -0.925396 | 16.472000 | 52 | -6 | 312 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | -0.922020 | 0.215197 | -1.176108 | 16.257000 | 34 | -6 | -344 |
| Production warm | linux-6.12 | extension | kujo find | 8 | -0.016344 | 1.657076 | 3.845134 | 69.831000 | -49 | -5 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -0.322516 | 0.032728 | 0.262491 | 29.104000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 13.675777 | 19.799582 | 31.013671 | 114.502000 | -10 | 0 | -1320 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 6.184999 | 5.375980 | 5.130940 | 115.905000 | -18 | 0 | -1640 |
| Production cold | linux-6.12 | all | kujo find | 1 | 57.547274 | -4.996141 | 4.630016 | 107.281000 | -4 | 0 | -1216 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 55.878500 | -15.495555 | 5.631513 | 106.607000 | -14 | 0 | -1808 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 27.935173 | -22.510936 | -34.814001 | 106.037000 | -3 | 0 | -960 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 0.093312 | -25.520848 | -16.696198 | 103.986000 | -12 | 0 | -1552 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | -5.140782 | 2.529199 | 12.305765 | 104.706000 | -12 | 0 | -1568 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 77.593592 | -11.974920 | -6.285694 | 360.086000 | -7 | 0 | -936 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 19.258126 | -14.446774 | 5.461482 | 359.792000 | -21 | 0 | -1528 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | -39.803747 | 2.860538 | 26.711342 | 135.747000 | -4 | -1 | -1216 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -8.088822 | 18.092039 | 64.194569 | 105.840000 | 0 | 0 | -320 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 3.259790 | -7.838452 | 15.436567 | 163.404000 | -14 | -2 | -840 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 7.887731 | -27.884082 | -18.491046 | 193.232000 | -2 | -9 | -176 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | 8.945761 | -12.162950 | -23.164208 | 159.046000 | 4 | -4 | 720 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | 6.982351 | -15.006426 | -18.176476 | 159.252000 | -15 | -5 | -248 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -23.655488 | 5.169268 | -1.595004 | 90.774000 | 7 | 0 | 1368 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 12.844372 | -7.967825 | -4.312696 | 74.514000 | -3 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 4.783810 | -16.616069 | -6.300844 | 74.151000 | -12 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 21.866645 | -2.541888 | 3.639429 | 73.713000 | -4 | 0 | -1000 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 11.588616 | -26.600032 | -10.203980 | 74.158000 | -13 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -4.719667 | 20.643716 | 36.520841 | 148.202000 | 0 | 0 | -936 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -15.928032 | 19.254406 | 43.383924 | 145.776000 | -10 | 0 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 35.060150 | -3.631189 | -2.062126 | 89.530000 | -4 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 34.978647 | -1.607347 | -5.468825 | 88.422000 | -13 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -5.324151 | 18.236156 | 48.165942 | 75.583000 | 0 | 0 | -320 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 14.199148 | 10.505711 | 31.013802 | 74.292000 | -8 | 0 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 4.115365 | -5.912942 | -3.604831 | 144.088000 | -13 | -6 | 1752 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 1.925614 | 4.052976 | 0.639989 | 111.601000 | 3 | -2 | -824 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -4.389219 | 11.171696 | -2.218097 | 112.925000 | -10 | 1 | 40 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.187019 | -20.694880 | -6.134269 | 127.430000 | -10 | -6 | -176 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 3.008151 | 11.149817 | 13.475531 | 113.434000 | 8 | -3 | 720 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 7.005066 | -12.297330 | -29.576029 | 112.434000 | -8 | -7 | -248 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 33.531780 | 4.663829 | -6.285304 | 65.067000 | -4 | 0 | -1216 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 13.417206 | 11.845610 | 13.307771 | 65.169000 | -13 | 0 | -1808 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 25.547017 | -28.142701 | -23.018793 | 65.404000 | -3 | 0 | -960 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | 19.829048 | -3.743463 | 7.256169 | 64.861000 | -12 | 0 | -1552 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | 0.345626 | -18.890953 | -18.379969 | 64.852000 | 0 | 0 | -320 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 13.275616 | -14.836454 | -26.666140 | 64.651000 | -8 | 0 | -976 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | -25.835152 | 9.208766 | -2.764227 | 97.518000 | -2 | -6 | -528 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -4.698103 | 6.617412 | 8.824980 | 98.064000 | 1 | -3 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -10.939410 | 5.839023 | 3.803057 | 96.410000 | 17 | -4 | 80 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -19.170927 | 4.676189 | -2.917558 | 96.779000 | 2 | -3 | -824 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 4.019 | 0.824 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.599 | 0.843 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.450 | 0.808 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.492 | 0.839 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 3.403 | 0.785 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.775 | 0.479 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.777 | 0.464 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.791 | 0.492 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.950 | 0.532 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.821 | 0.509 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 3.712 | 0.911 | 0.000 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.940 | 1.888 | 6.012 |
| source | kujo-fd | cold | 8 | 0 | 30 | 3.452 | 0.838 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 4.073 | 1.716 | 5.844 |
| source | bfd | cold | 8 | 7 | 30 | 3.891 | 1.159 | 7.336 |
| source | kujo | warm | 8 | 0 | 30 | 0.822 | 0.479 | 0.000 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.353 | 0.751 | 3.972 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.870 | 0.470 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.436 | 0.829 | 2.923 |
| source | bfd | warm | 8 | 7 | 30 | 1.078 | 0.660 | 4.518 |
| wide | kujo | cold | 1 | 0 | 8210 | 986.976 | 149.594 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 950.358 | 144.851 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 970.358 | 140.144 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 943.429 | 141.720 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 967.801 | 145.720 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 227.564 | 112.857 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 218.224 | 108.488 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 210.933 | 103.625 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 175.602 | 86.654 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 218.345 | 108.606 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 987.763 | 197.912 | 8.224 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 999.139 | 196.861 | 6.562 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1002.986 | 200.338 | 6.869 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 947.503 | 172.273 | 6.413 |
| wide | bfd | cold | 8 | 7 | 8198 | 993.091 | 207.755 | 6.772 |
| wide | kujo | warm | 8 | 7 | 8210 | 362.599 | 180.393 | 3.742 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 366.543 | 183.294 | 5.459 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 370.926 | 184.916 | 5.688 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 363.458 | 179.490 | 4.629 |
| wide | bfd | warm | 8 | 7 | 8198 | 358.452 | 179.700 | 5.625 |
| source-default | kujo | cold | 1 | 0 | 30 | 3.470 | 2.995 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 3.410 | 3.177 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 3.546 | 2.927 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.286 | 2.770 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 3.444 | 2.685 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.766 | 0.922 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.793 | 0.935 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.827 | 0.913 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.842 | 0.977 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 1.208 | 1.191 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 3.590 | 2.882 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.656 | 4.621 | 5.334 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 3.477 | 2.850 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.662 | 3.707 | 6.787 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.897 | 3.430 | 7.132 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.779 | 0.900 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.424 | 1.420 | 3.486 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.810 | 0.921 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.464 | 1.093 | 3.473 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.452 | 1.057 | 5.564 |
| generated-default | kujo | cold | 1 | 0 | 314 | 41.036 | 21.054 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 36.552 | 21.270 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 37.519 | 21.014 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 33.642 | 19.936 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 36.816 | 21.790 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 10.395 | 5.235 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 9.160 | 4.563 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 9.005 | 4.680 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 9.023 | 4.572 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 9.297 | 4.448 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 117.542 | 63.414 | 140.478 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 103.389 | 58.452 | 133.987 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 108.231 | 53.476 | 158.019 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 65.904 | 37.632 | 143.316 |
| generated-default | bfd | cold | 8 | 7 | 314 | 106.626 | 65.219 | 122.299 |
| generated-default | kujo | warm | 8 | 7 | 314 | 14.149 | 6.827 | 84.757 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 14.503 | 7.168 | 94.568 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 14.574 | 7.295 | 104.552 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 15.896 | 8.792 | 83.953 |
| generated-default | bfd | warm | 8 | 7 | 314 | 16.304 | 7.025 | 118.587 |
