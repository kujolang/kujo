Of 59 previous losses, 48 now win. 11 still lose and 16 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.014725 | 0.046314 | 0.021011 | 0.984000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | default | Kujo fd | 1 | 0.011369 | 0.011954 | 0.030489 | 0.954000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 1 | 0.000310 | -0.027170 | -0.024962 | 0.563000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | 0.076234 | -0.257561 | 0.077273 | 4.266000 | -27 | -5 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -0.047022 | 0.983662 | 0.162444 | 2.310000 | 1 | 0 | 544 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | -2.478021 | 0.166394 | 0.272505 | 4.733000 | -12 | 0 | -1800 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 2.017296 | 1.151338 | -0.514212 | 3.622000 | -5 | -3 | 528 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.389875 | -0.488763 | -0.837398 | 3.214000 | 7 | -1 | -440 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.486570 | -0.487980 | -1.023299 | 3.114000 | 1 | -2 | -184 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 1.126589 | -0.451654 | -0.824866 | 2.994000 | 6 | -1 | -224 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 1.218686 | -0.606521 | -0.794085 | 3.300000 | 4 | 0 | -168 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.742225 | -0.094922 | 0.840770 | 6.180000 | 10 | -3 | -440 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.788447 | -0.193417 | -0.570465 | 3.047000 | 9 | -4 | 456 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | 0.029243 | -0.431531 | -0.443226 | 3.021000 | 12 | -4 | -480 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 1.287848 | 1.137968 | 0.326389 | 8.344000 | -2 | 0 | 264 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | 1.398140 | -3.690162 | 1.535351 | 85.375000 | -3 | 0 | -944 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | 2.863250 | -5.859294 | -1.015439 | 84.305000 | -10 | 0 | -1528 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -14.139807 | 0.564767 | 0.587686 | 24.941000 | -6 | 0 | -1224 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -5.924909 | 0.158927 | 1.149366 | 14.329000 | -1 | 0 | -328 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | -6.910175 | 0.007117 | -0.679279 | 14.440000 | -8 | 0 | -976 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 3.504511 | 0.411736 | -0.487690 | 13.075000 | 23 | -3 | 256 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 2.551290 | -0.626016 | -0.520222 | 12.564000 | 21 | -4 | -336 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 1.586597 | 0.108546 | 0.172365 | 25.875000 | 31 | -7 | -448 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | -1.060347 | 0.103932 | 0.452404 | 25.008000 | 46 | -3 | -232 |
| Synthetic cold | generated-30000 | metadata | kujo find | 8 | 2.224927 | -2.060355 | -0.432147 | 133.532000 | 22 | 1 | -168 |
| Million entries warm | generated-1000000 | default | Kujo fd | 1 | 0.616324 | -6.835325 | -0.713854 | 49.763000 | 0 | 0 | 0 |
| Million entries warm | generated-1000000 | extension | kujo find | 8 | 1.398821 | -11.073312 | -0.368831 | 360.766000 | -107 | -93 | 0 |
| Million entries warm | generated-1000000 | extension | Kujo fd | 8 | 1.405271 | -10.524854 | -0.734292 | 362.980000 | -120 | -74 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 8 | 6.005838 | -0.030317 | -0.002434 | 0.570000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | 0.823674 | -0.795769 | -0.088141 | 25.711000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | 22.112930 | -0.393633 | 0.327870 | 26.196000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 1 | 0.220056 | -0.218258 | 1.118209 | 26.452000 | 1 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | -1.088894 | 1.987189 | 1.765855 | 36.341000 | -66 | -10 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | -2.774744 | 0.098283 | -4.878259 | 90.440000 | -4 | 0 | -968 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -24.778125 | 7.077858 | 9.941457 | 89.004000 | -11 | 0 | -1552 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -4.954185 | 2.715331 | 7.205614 | 86.383000 | -4 | 0 | -712 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 2.648213 | -0.821058 | -3.347170 | 87.580000 | -11 | 0 | -1296 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 15.793724 | 6.816199 | 5.987459 | 88.930000 | -5 | 0 | -752 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.256070 | -5.358940 | -2.362319 | 84.860000 | -12 | 0 | -1312 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 5.594160 | -10.989475 | -2.422750 | 268.069000 | -13 | -1 | -1528 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 2.675009 | -25.025795 | 21.066753 | 108.852000 | -13 | 1 | -1552 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 8.766764 | 70.027254 | 76.118230 | 88.665000 | -7 | 0 | -720 |
| Production cold | linux-6.12 | default | kujo find | 8 | 3.409528 | -1.395593 | 0.929560 | 150.160000 | -40 | -33 | -544 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 3.104694 | -2.469325 | -0.495239 | 149.941000 | -46 | -22 | -1144 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -9.438029 | 0.837288 | -8.459525 | 140.468000 | -42 | -30 | -192 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 3.325073 | -4.577272 | -2.348598 | 140.074000 | -36 | -17 | -1080 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 6.764643 | -1.956618 | -5.380665 | 166.379000 | -43 | -20 | -448 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | 3.203231 | -2.033425 | -0.288329 | 166.407000 | -32 | -18 | -1320 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -13.816392 | 3.553157 | 3.461695 | 140.245000 | -35 | -35 | 448 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -21.754391 | 11.283694 | 6.962664 | 77.302000 | 8 | -1 | 1864 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -19.736654 | 24.673739 | 36.016236 | 77.166000 | -1 | -1 | 1104 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 27.878886 | 10.121555 | -0.676168 | 62.561000 | -5 | 0 | -968 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 9.840553 | -5.952985 | 0.448364 | 62.607000 | -12 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 31.257782 | 0.026097 | 17.000227 | 61.052000 | -6 | 0 | -1008 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 53.180053 | -1.572376 | 12.199311 | 63.420000 | -13 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 28.917516 | -3.552641 | -0.962125 | 116.290000 | -2 | -1 | -944 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 24.940438 | -2.866983 | 2.370901 | 115.054000 | -9 | -1 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 20.129670 | -7.375598 | -17.407985 | 77.608000 | -5 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 3.406427 | -8.855881 | -13.146817 | 76.050000 | -14 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 1.272302 | 16.339793 | 6.388119 | 67.063000 | -1 | 0 | -328 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -4.278737 | 6.975178 | 4.866606 | 66.654000 | -8 | 0 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -0.365396 | 2.033047 | 0.581066 | 130.521000 | -13 | 13 | 1856 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 3.220133 | -1.816984 | -0.567136 | 109.885000 | -18 | -7 | -1064 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 5.120286 | -1.357657 | 0.272671 | 108.824000 | -20 | -11 | -232 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 9.196865 | -1.696427 | -0.842014 | 186.889000 | 11 | -12 | -168 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 2.604949 | -1.978094 | -0.974082 | 120.067000 | -21 | -18 | -448 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.196576 | -2.428254 | -0.300727 | 120.419000 | -21 | -15 | -1320 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 2.211989 | -6.014798 | 9.856932 | 55.561000 | -11 | 0 | -1328 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 1.805169 | -18.752850 | -6.697405 | 53.240000 | -6 | 0 | -1224 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 11.855624 | -21.389871 | -17.814600 | 53.190000 | -13 | 0 | -1808 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | 1.901261 | -9.749503 | 10.661781 | 54.281000 | -1 | 0 | -328 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 5.646249 | -13.346167 | 10.749665 | 53.814000 | -8 | 0 | -976 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | 23.654133 | -6.632986 | 0.302405 | 88.127000 | -11 | 3 | -1144 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 12.767949 | -6.058797 | 1.079320 | 87.647000 | -11 | -6 | -1064 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | 11.888107 | -5.174652 | -0.056445 | 86.762000 | 19 | 0 | -488 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.546 | 0.517 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.343 | 0.457 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.950 | 0.721 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.472 | 0.534 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.733 | 0.612 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.155 | 0.087 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.261 | 0.184 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.184 | 0.164 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.308 | 0.219 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.219 | 0.112 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.581 | 1.053 | 1.314 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 1.878 | 0.746 | 0.000 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.726 | 0.725 | 1.619 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.913 | 0.771 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.456 | 0.627 | 2.642 |
| source | kujo | warm | 8 | 7 | 30 | 0.525 | 0.321 | 1.340 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.201 | 0.132 | 0.000 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.539 | 0.323 | 1.112 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.327 | 0.280 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.478 | 0.234 | 1.180 |
| wide | kujo | cold | 1 | 0 | 8210 | 430.091 | 88.660 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 427.589 | 89.116 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 421.353 | 84.793 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 400.352 | 75.203 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 472.257 | 87.020 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 36.252 | 17.872 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 41.786 | 20.750 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 37.096 | 18.295 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 40.785 | 20.115 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 43.702 | 21.718 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 485.018 | 96.900 | 2.766 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 437.072 | 90.547 | 3.564 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 435.244 | 92.864 | 3.310 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 447.091 | 91.642 | 2.490 |
| wide | bfd | cold | 8 | 7 | 8198 | 463.819 | 92.783 | 4.717 |
| wide | kujo | warm | 8 | 7 | 8210 | 151.007 | 78.248 | 2.587 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 150.282 | 74.497 | 2.114 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 150.996 | 75.586 | 2.437 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 153.816 | 76.545 | 2.130 |
| wide | bfd | warm | 8 | 7 | 8198 | 152.390 | 76.598 | 3.388 |
