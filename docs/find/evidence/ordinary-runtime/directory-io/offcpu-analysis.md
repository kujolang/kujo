Of 59 previous losses, 43 now win. 16 still lose and 27 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.014725 | 0.028125 | 0.019170 | 1.001000 | 1 | 0 | 0 |
| Synthetic warm | kujo-source | default | Kujo fd | 1 | 0.011369 | 0.016225 | 0.005280 | 0.986000 | 1 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 1 | 0.000310 | -0.024115 | -0.011553 | 0.579000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | 0.076234 | -0.036737 | -0.028025 | 4.841000 | 4 | 0 | 0 |
| Synthetic warm | generated-30000 | default | Kujo fd | 8 | -0.173547 | 0.031878 | 0.076520 | 4.761000 | 10 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | Kujo fd | 8 | -0.060553 | 0.043122 | 0.082005 | 0.606000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -0.047022 | 0.367364 | -1.057412 | 2.302000 | -3 | 0 | -488 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 2.017296 | 1.082367 | -0.933102 | 4.025000 | 9 | 0 | 816 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | -0.564633 | 1.026043 | -0.112769 | 4.046000 | 9 | 2 | 176 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.389875 | 0.226265 | 0.155089 | 3.326000 | 17 | -2 | 336 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.486570 | 0.378170 | -0.364991 | 3.546000 | 12 | 0 | 584 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 1.126589 | 0.470907 | 0.095133 | 3.441000 | 14 | -2 | 552 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 1.218686 | 0.628423 | -0.033460 | 3.975000 | 13 | 4 | 624 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.742225 | -1.060962 | -1.440236 | 7.426000 | 19 | -3 | 336 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.788447 | 0.372925 | -0.532044 | 3.618000 | 26 | -2 | 976 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | 0.029243 | -0.125013 | -0.274626 | 3.278000 | 15 | -1 | 24 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 1.287848 | 0.234790 | -1.150026 | 8.199000 | -4 | 0 | -496 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -9.165541 | 0.879605 | -1.109646 | 16.146000 | -4 | 0 | -968 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -5.264157 | 1.384964 | 3.072051 | 15.750000 | -5 | 0 | -1008 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | -2.534621 | 3.741670 | 6.119885 | 15.947000 | -11 | 0 | -1568 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | 1.398140 | -3.986069 | -2.504777 | 87.413000 | -2 | 0 | -944 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | 2.863250 | -1.208061 | -1.690732 | 88.126000 | -8 | 0 | -1528 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -13.889688 | 1.566336 | 1.037031 | 26.584000 | -12 | 0 | -1808 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 3.504511 | 1.256569 | 0.576720 | 13.645000 | 61 | -4 | 808 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 2.551290 | -0.021387 | -1.036452 | 13.712000 | 50 | 0 | 168 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 1.586597 | 0.220040 | -0.353258 | 27.100000 | 46 | -15 | 328 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -2.767357 | 0.943557 | 0.279581 | 25.438000 | 39 | -6 | 584 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | -4.046782 | 0.196585 | -0.158850 | 25.644000 | 36 | -14 | -304 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | -1.060347 | 0.014784 | 0.410605 | 26.272000 | 49 | 2 | 544 |
| Synthetic cold | generated-30000 | metadata | kujo find | 8 | 2.224927 | -0.375483 | -0.715271 | 139.043000 | 24 | 36 | 608 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -1.266545 | 1.800126 | 0.845623 | 24.943000 | 46 | -19 | 968 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | -1.537773 | 1.295851 | 1.208486 | 25.019000 | 45 | -17 | 16 |
| Million entries warm | generated-1000000 | default | Kujo fd | 1 | 0.616324 | -7.811923 | -0.571595 | 52.994000 | 0 | 1 | 0 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -13.470944 | 79.968138 | 113.801024 | 390.787000 | -148 | -43 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -13.692107 | 80.988474 | 115.167499 | 389.936000 | -145 | -33 | 0 |
| Million entries warm | generated-1000000 | extension | kujo find | 8 | 1.398821 | -10.264954 | -1.048590 | 372.265000 | -28 | -27 | 0 |
| Million entries warm | generated-1000000 | extension | Kujo fd | 8 | 1.405271 | -9.648219 | -0.050561 | 372.851000 | -33 | -26 | 0 |
| Production warm | linux-6.12 | default | Kujo fd | 1 | -0.814449 | 0.342341 | -6.614021 | 42.512000 | 1 | 1 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 1 | -0.052101 | 0.012613 | 0.039455 | 0.621000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 8 | 6.005838 | -0.005534 | 0.001557 | 0.597000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | 0.823674 | -1.011721 | -0.077685 | 31.872000 | 1 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | 22.112930 | -1.018883 | -0.281881 | 31.738000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 1 | 0.220056 | -1.033982 | -0.175907 | 32.189000 | 1 | -1 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | -2.774744 | 7.849538 | 3.126276 | 98.389000 | -3 | 0 | -968 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 2.648213 | -7.367493 | -0.885863 | 95.962000 | -8 | 0 | -1296 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 15.793724 | 6.753038 | 25.218256 | 93.801000 | -4 | 0 | -752 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.256070 | -8.479032 | 33.073992 | 97.249000 | -9 | 0 | -1312 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 5.594160 | -15.913523 | 6.716118 | 280.212000 | -11 | -2 | -1528 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 2.675009 | -8.166396 | -11.004710 | 116.821000 | -9 | 0 | -1552 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 8.766764 | -20.746479 | -15.925290 | 90.587000 | -5 | 0 | -720 |
| Production cold | linux-6.12 | default | kujo find | 8 | 3.409528 | -2.228201 | -2.081504 | 158.134000 | -37 | -16 | -280 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 3.104694 | -2.063332 | 0.292979 | 158.073000 | -51 | -9 | -640 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -9.288390 | 0.955740 | -3.316049 | 148.999000 | -35 | -21 | -560 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -9.438029 | 0.935176 | 3.157128 | 145.225000 | -22 | -3 | 584 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 3.325073 | -1.624821 | 0.932372 | 147.861000 | -40 | -13 | -584 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 6.764643 | -1.841162 | -1.538064 | 171.479000 | -30 | -21 | 328 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | 3.203231 | -1.335046 | 1.591220 | 173.230000 | -40 | -32 | -560 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -19.736654 | 0.770645 | -10.640193 | 78.370000 | 2 | 0 | 992 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -10.045153 | 0.636081 | 2.439565 | 65.750000 | -11 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 27.878886 | 0.071103 | 0.720767 | 65.300000 | -4 | 0 | -968 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 9.840553 | -1.598594 | 3.045058 | 67.040000 | -10 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 31.257782 | 5.605305 | 11.994036 | 64.777000 | -5 | 0 | -1008 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 53.180053 | -3.377859 | -9.535240 | 64.291000 | -11 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 28.917516 | -1.736727 | 0.733686 | 114.664000 | -2 | 1 | -944 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 24.940438 | -5.261022 | -1.715035 | 115.428000 | -8 | 0 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 20.129670 | -0.904209 | -9.032865 | 76.675000 | -3 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 3.406427 | 7.750117 | -6.837290 | 76.073000 | -9 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 1.272302 | -7.404646 | -9.098548 | 65.225000 | -1 | 0 | -328 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -4.278737 | 1.368289 | -0.502376 | 66.113000 | -7 | 0 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -0.365396 | 1.410799 | -0.987386 | 131.132000 | -5 | 5 | 1912 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -0.965606 | 0.371155 | -0.679603 | 130.724000 | -11 | 20 | 1288 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 3.220133 | -2.688720 | 0.528895 | 110.320000 | -13 | 2 | -304 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 5.120286 | -2.646909 | -0.688254 | 111.159000 | -18 | 1 | 544 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 9.196865 | -2.051000 | -0.349130 | 191.778000 | 3 | 11 | 608 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 2.604949 | -3.472355 | -1.534103 | 121.059000 | -9 | -7 | 328 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.196576 | -3.011190 | 0.784162 | 122.822000 | -14 | -20 | -560 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 2.211989 | 1.321799 | 8.375428 | 60.078000 | -10 | 0 | -1328 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -9.360852 | 2.263492 | 9.009782 | 61.516000 | -16 | 0 | -1640 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 1.805169 | -21.296454 | -7.361567 | 59.583000 | -5 | 0 | -1224 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 11.855624 | -41.117295 | -37.955068 | 59.930000 | -11 | 0 | -1808 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -26.419045 | 4.139825 | -3.521198 | 60.057000 | -5 | 0 | -968 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | 1.901261 | -5.630599 | -16.224463 | 58.683000 | -1 | 0 | -328 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 5.646249 | -10.938294 | -11.736845 | 58.950000 | -7 | 0 | -976 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | 23.654133 | -6.537866 | 0.055828 | 93.628000 | -8 | 2 | -640 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 12.767949 | -5.317054 | 0.607981 | 93.597000 | -1 | -8 | -304 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | 11.888107 | -5.523674 | -1.033061 | 92.633000 | 8 | -1 | 16 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.698 | 0.555 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.844 | 0.566 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.969 | 0.521 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.825 | 0.534 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.807 | 0.486 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.202 | 0.177 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.157 | 0.174 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.412 | 0.278 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.424 | 0.319 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.225 | 0.159 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.705 | 0.729 | 2.163 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 1.405 | 0.304 | 0.000 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.805 | 0.683 | 2.038 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.343 | 0.383 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.760 | 0.579 | 2.717 |
| source | kujo | warm | 8 | 7 | 30 | 0.333 | 0.172 | 2.030 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.198 | 0.188 | 0.000 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.492 | 0.329 | 1.448 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.366 | 0.288 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.534 | 0.259 | 1.175 |
| wide | kujo | cold | 1 | 0 | 8210 | 410.681 | 77.663 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 422.513 | 68.423 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 449.652 | 75.540 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 409.326 | 76.153 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 442.681 | 93.283 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 45.002 | 22.088 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 39.649 | 19.383 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 42.476 | 20.977 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 39.775 | 19.708 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 43.983 | 21.400 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 445.753 | 93.647 | 2.595 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 445.213 | 94.019 | 4.668 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 466.384 | 91.489 | 2.501 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 452.167 | 95.268 | 2.870 |
| wide | bfd | cold | 8 | 7 | 8198 | 449.743 | 96.638 | 4.082 |
| wide | kujo | warm | 8 | 7 | 8210 | 154.614 | 76.056 | 2.536 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 151.927 | 75.401 | 4.229 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 151.326 | 75.534 | 2.127 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 151.057 | 74.954 | 5.098 |
| wide | bfd | warm | 8 | 7 | 8198 | 155.508 | 77.100 | 2.730 |
