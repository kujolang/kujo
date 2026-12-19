Of 38 previous losses, 24 now win. 14 still lose and 28 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.022043 | 0.016241 | 0.036028 | 1.038000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.007008 | -0.017313 | -0.000856 | 0.569000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 4.980433 | 1.056167 | 0.958543 | 2.681000 | -4 | 0 | -488 |
| Synthetic cold | kujo-source | extension | kujo find | 1 | -0.119442 | 0.093105 | 0.230847 | 2.220000 | -3 | 0 | -960 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.118840 | -0.590683 | -0.063548 | 2.084000 | 0 | 0 | -320 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 1.704508 | 1.402754 | -0.361377 | 2.759000 | -44 | -3 | -264 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | 0.182227 | 0.473270 | -0.290402 | 2.561000 | -51 | -3 | -736 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.531749 | -0.125936 | -0.014367 | 2.049000 | -36 | -4 | -1000 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.972997 | 0.087079 | 0.080668 | 2.144000 | -38 | -5 | -736 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 0.718339 | 0.092872 | -0.297187 | 1.970000 | -33 | -4 | -776 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 2.418619 | 0.002079 | -0.212454 | 2.512000 | -34 | -5 | -712 |
| Synthetic cold | kujo-source | metadata | Kujo fd | 8 | 0.346445 | -0.678069 | -0.293627 | 2.310000 | -42 | -5 | -1440 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.429341 | 1.152801 | 1.737341 | 6.651000 | -34 | -7 | -992 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.859740 | 0.369082 | -0.106884 | 6.631000 | -42 | -7 | -1720 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 2.196554 | 0.121315 | -1.437437 | 2.106000 | -38 | -6 | -96 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | 0.356325 | -0.486035 | -0.460094 | 1.976000 | -46 | -6 | -888 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.313319 | 1.514507 | 1.217120 | 9.411000 | -5 | 0 | -496 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -6.342211 | 2.396282 | 3.303653 | 17.829000 | -5 | 0 | -1224 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -4.096743 | 0.313306 | 2.844856 | 17.449000 | -13 | 0 | -1808 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | -2.969859 | 6.831911 | 5.396018 | 90.919000 | -2 | 0 | -944 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | -4.613451 | 2.297904 | 4.178112 | 91.135000 | -10 | 1 | -1528 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -2.581216 | 1.883609 | 3.431953 | 28.181000 | -13 | 0 | -1808 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.932298 | 0.833630 | -0.350900 | 14.432000 | 24 | -10 | 24 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.215197 | -0.049571 | -1.273181 | 14.083000 | 20 | -8 | -584 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | -6.132713 | 0.077146 | -0.067966 | 27.938000 | 47 | -13 | -208 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -2.245159 | 0.531681 | 0.009695 | 27.030000 | 70 | 1 | 48 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | -4.667142 | 0.156378 | -0.068475 | 26.780000 | 52 | 0 | -816 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -1.495396 | 0.237669 | -0.188109 | 25.958000 | 59 | 3 | 688 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | -3.123800 | 0.149122 | -0.008061 | 26.353000 | 50 | -8 | -240 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -17.803831 | 1.562514 | 116.955140 | 383.448000 | -128 | -32 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 8 | 1.657076 | -1.800261 | 0.016996 | 43.463000 | -53 | -22 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 0.032728 | -0.381774 | -0.084552 | 16.586000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 19.799582 | -4.508287 | -7.052880 | 95.489000 | -12 | 0 | -1328 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 5.375980 | -18.268727 | -9.186331 | 93.303000 | -20 | 1 | -1640 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 2.529199 | -2.287765 | -1.244185 | 84.545000 | -15 | 0 | -1568 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 2.860538 | -0.319877 | -18.823517 | 110.889000 | -5 | -1 | -1224 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -31.627589 | 19.513985 | 18.858929 | 111.869000 | -14 | 0 | -1808 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 18.092039 | -15.826551 | -0.791288 | 89.508000 | -2 | 0 | -328 |
| Production cold | linux-6.12 | all | kujo find | 8 | -12.836235 | 0.507307 | 0.712120 | 143.168000 | -24 | -20 | -208 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -12.233989 | 1.004910 | 0.732890 | 140.771000 | -43 | -19 | 56 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -12.428353 | 1.635027 | 0.280457 | 139.394000 | -54 | -13 | -816 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -8.111369 | 0.731695 | 1.523810 | 138.346000 | -21 | -24 | 256 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -7.838452 | 0.965234 | 2.011575 | 138.377000 | -46 | -30 | -832 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 5.169268 | 0.278056 | -8.404414 | 79.736000 | 7 | -1 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -2.710014 | 0.748063 | -5.571226 | 78.929000 | -1 | -1 | 984 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | -22.671844 | 6.661056 | -2.345313 | 69.552000 | -4 | -1 | -1224 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -2.060975 | 9.383710 | 4.314492 | 67.944000 | -12 | -1 | -1808 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -7.967825 | 3.618380 | 0.032659 | 67.867000 | -4 | 0 | -968 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -16.616069 | 3.332248 | 3.617806 | 67.875000 | -11 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 20.643716 | -2.337278 | 0.714641 | 114.810000 | -4 | 0 | -944 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 19.254406 | -2.824849 | 13.408196 | 113.925000 | -12 | 0 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -1.607347 | 1.434339 | -10.750907 | 78.187000 | -14 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 18.236156 | 20.171325 | 20.497698 | 67.181000 | -1 | 0 | -328 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 10.505711 | 25.810516 | 34.875081 | 68.931000 | -9 | 0 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -5.912942 | 1.593728 | 0.727523 | 127.255000 | -14 | 4 | 1720 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -4.484638 | 0.402449 | 0.408657 | 127.751000 | -15 | 9 | 1104 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 4.052976 | -3.041474 | -1.505170 | 108.641000 | 4 | -2 | -816 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 11.171696 | -1.189477 | -0.148834 | 107.603000 | 2 | -1 | 8 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 11.149817 | -1.052547 | -1.139463 | 106.847000 | -12 | 1 | 688 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 4.663829 | -11.514894 | -7.136839 | 56.911000 | -5 | 0 | -1224 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 11.845610 | -5.570137 | 8.477035 | 59.050000 | -13 | 0 | -1808 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -28.142701 | 12.048560 | 19.060403 | 59.444000 | -4 | 0 | -968 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | 9.208766 | -5.292504 | 0.885384 | 91.319000 | -12 | -6 | -560 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | 6.617412 | -4.989733 | 0.194930 | 89.717000 | -9 | 2 | -1072 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 5.839023 | -3.797127 | 0.752318 | 89.749000 | 0 | -5 | 48 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 4.676189 | -5.184157 | 0.246215 | 89.776000 | -6 | -5 | -816 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.992 | 0.834 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.892 | 0.708 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.459 | 0.518 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.052 | 0.737 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.822 | 0.685 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.217 | 0.167 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.205 | 0.161 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.152 | 0.155 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.189 | 0.182 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.379 | 0.258 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 1.947 | 0.725 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 1.748 | 0.644 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 1.635 | 0.702 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.064 | 0.725 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.664 | 0.724 | 2.501 |
| source | kujo | warm | 8 | 0 | 30 | 0.255 | 0.207 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.316 | 0.231 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.206 | 0.164 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.274 | 0.236 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.476 | 0.280 | 1.171 |
| wide | kujo | cold | 1 | 0 | 8210 | 399.403 | 72.824 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 449.546 | 100.643 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 394.588 | 74.667 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 416.289 | 81.592 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 376.058 | 61.184 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 42.746 | 21.441 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 34.716 | 17.366 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 34.053 | 16.918 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 42.699 | 21.056 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 42.957 | 21.623 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 439.036 | 90.222 | 3.290 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 430.311 | 86.063 | 3.375 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 430.358 | 86.705 | 3.534 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 433.469 | 89.527 | 2.482 |
| wide | bfd | cold | 8 | 7 | 8198 | 431.663 | 87.727 | 3.143 |
| wide | kujo | warm | 8 | 7 | 8210 | 148.340 | 74.469 | 5.066 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 151.197 | 74.335 | 4.906 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 147.595 | 73.231 | 1.656 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 150.226 | 74.359 | 4.678 |
| wide | bfd | warm | 8 | 7 | 8198 | 143.589 | 72.403 | 3.235 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.911 | 3.602 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.327 | 2.832 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.976 | 3.491 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.043 | 3.398 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.962 | 3.318 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.174 | 0.219 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.251 | 0.299 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.248 | 0.295 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.294 | 0.296 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.190 | 0.238 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 1.974 | 3.608 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 1.842 | 3.206 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 1.633 | 3.624 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.536 | 2.865 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.691 | 3.197 | 2.379 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.280 | 0.413 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.234 | 0.267 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.262 | 0.306 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.157 | 0.168 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.493 | 0.366 | 1.580 |
| generated-default | kujo | cold | 1 | 0 | 314 | 15.306 | 10.256 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 16.952 | 11.123 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 18.881 | 12.369 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 14.908 | 9.658 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 18.184 | 12.656 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.393 | 0.953 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 3.110 | 1.289 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.407 | 0.994 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.306 | 0.959 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 3.625 | 1.544 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.547 | 14.424 | 39.275 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 18.325 | 13.698 | 41.631 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 18.501 | 13.903 | 38.284 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 18.604 | 14.136 | 43.923 |
| generated-default | bfd | cold | 8 | 7 | 314 | 18.905 | 15.163 | 32.196 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.789 | 2.675 | 17.479 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.798 | 2.772 | 18.135 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.716 | 2.663 | 17.248 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.779 | 2.718 | 19.579 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.943 | 2.536 | 13.787 |
