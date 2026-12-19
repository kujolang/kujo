Of 24 previous losses, 14 now win. 10 still lose and 36 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.005431 | 0.033592 | 1.474000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.195614 | 0.006363 | 1.156000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.433278 | 0.120525 | -0.026559 | 2.754000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | extension | kujo find | 1 | -1.111808 | 0.034033 | 0.947416 | 3.284000 | -1 | 0 | -1192 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | 0.676291 | 0.774254 | 8.297000 | -5 | 0 | -1480 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -0.177141 | 0.300451 | 8.214000 | -12 | 0 | -1832 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | 0.085448 | 0.539499 | 5.856000 | -7 | -1 | -968 |
| Synthetic cold | kujo-source | all | kujo find | 8 | -0.664025 | 0.095102 | 0.473218 | 4.975000 | -6 | -1 | -1336 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | -0.345193 | 0.186579 | 0.438618 | 5.188000 | -2 | -2 | -1056 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | 0.986833 | 1.026284 | 10.514000 | 9 | 3 | -1336 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -1.774392 | 4.779798 | 0.680319 | 39.867000 | -6 | 0 | -1488 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -1.053254 | 1.000651 | -1.129189 | 38.578000 | -3 | -1 | -1208 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -4.854432 | -3.151673 | 53.062000 | -13 | 0 | -1840 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -1.796644 | 4.900798 | 37.278000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.127492 | 0.527474 | -0.377345 | 23.567000 | 9 | -10 | -736 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | -0.946030 | 0.158228 | 1.396108 | 23.312000 | 9 | -2 | -1248 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | -1.751968 | 0.112033 | 53.137000 | 41 | 2 | -1336 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | 0.683139 | 1.018414 | 51.452000 | 38 | -18 | -1072 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | -2.632811 | 2.659821 | 2.534885 | 69.166000 | 32 | 19 | -1336 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 8 | -2.749690 | 1.111853 | 1.903358 | 67.202000 | -8 | -3 | -1792 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | -28.703327 | -1.572678 | 740.323000 | -130 | -84 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | -29.130911 | 0.741456 | 740.163000 | -143 | -113 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.091109 | -0.003676 | 0.889000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -13.193998 | 8.784892 | 6.563991 | 264.397000 | -19 | 1 | -2040 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | -32.008640 | -7.657494 | 256.567000 | -7 | 0 | -1488 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | 4.967549 | -6.155459 | 238.313000 | -14 | -1 | -1856 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -37.202758 | 5.262622 | 34.554783 | 773.854000 | -13 | -2 | -1560 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -24.363628 | 1.848910 | 9.863304 | 247.304000 | -8 | 0 | -1504 |
| Production cold | linux-6.12 | default | kujo find | 8 | -3.678930 | 7.915466 | 19.033364 | 326.278000 | -24 | -6 | -1584 |
| Production cold | linux-6.12 | all | kujo find | 8 | -2.701226 | 8.917719 | 4.444559 | 312.575000 | -28 | -2 | -1336 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -2.842178 | 10.970167 | 9.685715 | 312.528000 | -39 | -23 | -1792 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -3.192611 | 6.162185 | -7.673815 | 304.287000 | -24 | -11 | -1352 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -3.670941 | 0.490343 | -6.102586 | 302.411000 | -34 | -25 | -1808 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -4.142767 | 3.475689 | 17.429905 | 341.665000 | -41 | -26 | -1792 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -1.716727 | 6.007826 | -8.691796 | 307.327000 | -38 | -14 | -1352 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | -10.467003 | -14.972164 | 185.471000 | -6 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | 1.665009 | 19.284503 | 197.943000 | -13 | 1 | -1840 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | 4.926866 | 1.690187 | 198.964000 | -7 | -1 | -1488 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | 7.889190 | 1.132280 | 197.364000 | -14 | -1 | -1840 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | 1.576755 | 16.555986 | 262.546000 | -30 | -7 | 1368 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -2.818823 | -5.614918 | 261.668000 | -37 | -11 | 584 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -0.747677 | 1.540316 | 1.805532 | 233.679000 | -23 | 18 | -1336 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -0.405649 | 2.828419 | 5.060129 | 235.953000 | -44 | 3 | -1792 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -1.240948 | 8.117389 | 0.845560 | 229.867000 | -23 | -7 | -1072 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -2.383899 | 3.213363 | -9.987499 | 229.542000 | -43 | 11 | -1536 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -0.786890 | 1.857493 | 1.260762 | 232.220000 | -21 | -5 | -1352 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -4.765588 | -5.677624 | 231.439000 | -40 | -13 | -1808 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -6.313685 | 10.464967 | 249.461000 | -35 | -27 | -1792 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -2.868808 | 4.522045 | 8.161181 | 230.014000 | -27 | -14 | -1808 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -85.471522 | 1.692757 | -20.348941 | 153.399000 | -10 | 1 | -1560 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | 13.531073 | 12.243078 | 162.770000 | -18 | 0 | -2040 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -3.560507 | 9.791872 | 19.162966 | 160.651000 | -13 | 0 | -1840 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.967445 | 9.004342 | 4.691460 | 162.881000 | -12 | 0 | -1584 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | -7.242901 | 1.512661 | 0.466719 | 198.771000 | -26 | 12 | -1584 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | -8.104313 | 1.455776 | 6.996812 | 196.692000 | -38 | 1 | -2064 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -5.908641 | 4.158175 | 1.428137 | 195.155000 | -13 | -14 | -1336 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -7.058469 | 3.185318 | 0.124051 | 197.317000 | -32 | -6 | -1792 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -5.378509 | 5.910694 | 13.327988 | 198.238000 | -16 | -13 | -1072 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -5.721555 | 1.044650 | -0.453989 | 195.257000 | -14 | -4 | -1352 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -6.716864 | 1.029371 | 24.371896 | 194.574000 | -31 | 7 | -1808 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 15.082 | 4.245 | 10.528 | 11.026 | 11.452 |
| kujo-source | default | Kujo fd | 14.575 | 3.845 | 9.692 | 11.011 | 12.630 |
| kujo-source | default | Paired kujo find | 15.457 | 4.077 | 10.242 | 11.420 | 11.886 |
| kujo-source | default | Paired Kujo fd | 15.042 | 3.695 | 9.771 | 11.100 | 12.206 |
| kujo-source | default | Blood bfd | 15.458 | 4.286 | 11.172 | 11.271 | 11.951 |
| kujo-source | all | kujo find | 10.467 | 2.959 | 7.330 | 7.387 | 7.522 |
| kujo-source | all | Kujo fd | 9.092 | 2.676 | 6.306 | 6.446 | 6.458 |
| kujo-source | all | Paired kujo find | 10.714 | 2.926 | 7.288 | 7.882 | 8.268 |
| kujo-source | all | Paired Kujo fd | 9.706 | 2.637 | 6.582 | 6.725 | 8.602 |
| kujo-source | all | Blood bfd | 12.063 | 3.279 | 7.985 | 8.744 | 9.265 |
| kujo-source | extension | kujo find | 11.111 | 3.284 | 7.827 | 7.827 | 8.009 |
| kujo-source | extension | Kujo fd | 9.231 | 2.982 | 5.961 | 6.249 | 6.654 |
| kujo-source | extension | Paired kujo find | 10.164 | 3.088 | 6.821 | 6.959 | 7.284 |
| kujo-source | extension | Paired Kujo fd | 9.113 | 2.833 | 5.996 | 6.227 | 6.280 |
| kujo-source | extension | Blood bfd | 11.077 | 3.268 | 7.736 | 7.826 | 7.892 |
| kujo-source | regex | kujo find | 9.978 | 2.791 | 7.130 | 7.195 | 9.012 |
| kujo-source | regex | Kujo fd | 8.574 | 2.674 | 5.891 | 5.982 | 6.075 |
| kujo-source | regex | Paired kujo find | 9.966 | 3.029 | 6.731 | 6.937 | 7.207 |
| kujo-source | regex | Paired Kujo fd | 9.570 | 2.649 | 6.239 | 6.852 | 8.264 |
| kujo-source | regex | Blood bfd | 11.411 | 3.417 | 7.462 | 8.074 | 8.088 |
| kujo-source | metadata | kujo find | 11.172 | 3.869 | 6.686 | 7.312 | 7.488 |
| kujo-source | metadata | Kujo fd | 9.795 | 3.737 | 6.038 | 6.138 | 6.265 |
| kujo-source | metadata | Paired kujo find | 10.633 | 3.892 | 6.724 | 6.801 | 6.836 |
| kujo-source | metadata | Paired Kujo fd | 9.510 | 3.637 | 5.854 | 5.873 | 9.429 |
| kujo-source | metadata | Blood bfd | 11.420 | 4.138 | 7.059 | 7.187 | 8.600 |
| kujo-source | sorted | kujo find | 18.394 | 8.297 | 9.074 | 9.531 | 11.429 |
| kujo-source | sorted | Kujo fd | 17.541 | 8.214 | 9.327 | 9.503 | 10.291 |
| kujo-source | sorted | Paired kujo find | 17.620 | 8.158 | 8.557 | 9.032 | 9.764 |
| kujo-source | sorted | Paired Kujo fd | 17.240 | 8.250 | 8.990 | 9.015 | 9.619 |
| kujo-source | sorted | Blood bfd | 17.718 | 8.650 | 8.545 | 8.694 | 11.862 |
| kujo-source | traversal-only | kujo find | 9.846 | 2.947 | 6.612 | 6.953 | 7.071 |
| kujo-source | traversal-only | Kujo fd | 8.568 | 2.656 | 5.850 | 6.013 | 6.261 |
| kujo-source | traversal-only | Paired kujo find | 9.620 | 2.844 | 6.584 | 6.776 | 7.109 |
| kujo-source | traversal-only | Paired Kujo fd | 8.912 | 2.726 | 5.721 | 6.299 | 6.348 |
| kujo-source | traversal-only | Blood bfd | 11.490 | 3.496 | 7.445 | 7.961 | 8.132 |
| kujo-source | first | kujo find | 7.712 | 2.412 | 5.074 | 5.300 | 5.446 |
| kujo-source | first | Kujo fd | 6.384 | 2.101 | 4.233 | 4.358 | 4.505 |
| kujo-source | first | Paired kujo find | 7.460 | 2.363 | 5.007 | 5.077 | 5.097 |
| kujo-source | first | Paired Kujo fd | 6.665 | 2.166 | 4.306 | 4.385 | 4.595 |
| kujo-source | first | Blood bfd | 8.698 | 2.683 | 5.723 | 6.015 | 7.602 |
| kujo-source | startup | kujo find | 6.084 | 2.092 | 3.963 | 4.065 | 4.141 |
| kujo-source | startup | Kujo fd | 5.429 | 1.973 | 3.452 | 3.456 | 3.526 |
| kujo-source | startup | Paired kujo find | 5.810 | 2.006 | 3.800 | 3.804 | 4.149 |
| kujo-source | startup | Paired Kujo fd | 5.423 | 1.871 | 3.532 | 3.554 | 3.629 |
| kujo-source | startup | Blood bfd | 7.343 | 2.496 | 4.847 | 4.881 | 5.194 |
| generated-30000 | default | kujo find | 55.043 | 17.245 | 35.977 | 37.430 | 38.733 |
| generated-30000 | default | Kujo fd | 53.566 | 17.489 | 36.059 | 36.071 | 39.766 |
| generated-30000 | default | Paired kujo find | 55.121 | 17.393 | 36.384 | 37.407 | 39.529 |
| generated-30000 | default | Paired Kujo fd | 55.240 | 17.501 | 37.066 | 37.739 | 38.279 |
| generated-30000 | default | Blood bfd | 57.021 | 18.079 | 38.787 | 38.942 | 43.084 |
| generated-30000 | all | kujo find | 124.162 | 39.867 | 78.502 | 83.847 | 85.373 |
| generated-30000 | all | Kujo fd | 116.610 | 37.735 | 76.711 | 79.409 | 81.478 |
| generated-30000 | all | Paired kujo find | 123.482 | 40.400 | 81.826 | 83.082 | 84.629 |
| generated-30000 | all | Paired Kujo fd | 119.124 | 38.716 | 77.807 | 80.321 | 87.798 |
| generated-30000 | all | Blood bfd | 119.382 | 40.899 | 77.565 | 78.483 | 81.889 |
| generated-30000 | extension | kujo find | 122.834 | 38.578 | 79.540 | 84.256 | 89.534 |
| generated-30000 | extension | Kujo fd | 119.208 | 38.784 | 80.424 | 81.716 | 84.460 |
| generated-30000 | extension | Paired kujo find | 123.963 | 38.617 | 83.228 | 84.914 | 85.346 |
| generated-30000 | extension | Paired Kujo fd | 117.206 | 37.657 | 77.667 | 80.021 | 92.043 |
| generated-30000 | extension | Blood bfd | 121.834 | 39.005 | 78.561 | 82.829 | 85.235 |
| generated-30000 | regex | kujo find | 120.524 | 35.948 | 77.590 | 84.987 | 86.829 |
| generated-30000 | regex | Kujo fd | 119.816 | 38.292 | 75.251 | 81.524 | 83.436 |
| generated-30000 | regex | Paired kujo find | 119.651 | 38.228 | 77.909 | 81.423 | 86.570 |
| generated-30000 | regex | Paired Kujo fd | 117.025 | 37.874 | 77.876 | 79.151 | 81.933 |
| generated-30000 | regex | Blood bfd | 120.660 | 41.085 | 76.011 | 79.575 | 83.485 |
| generated-30000 | metadata | kujo find | 328.130 | 239.966 | 85.725 | 88.181 | 90.510 |
| generated-30000 | metadata | Kujo fd | 328.060 | 238.333 | 86.866 | 90.084 | 90.833 |
| generated-30000 | metadata | Paired kujo find | 324.293 | 237.815 | 84.508 | 86.179 | 92.914 |
| generated-30000 | metadata | Paired Kujo fd | 328.178 | 238.086 | 84.431 | 90.580 | 90.616 |
| generated-30000 | metadata | Blood bfd | 334.983 | 244.915 | 87.891 | 89.351 | 90.068 |
| generated-30000 | sorted | kujo find | 133.818 | 51.377 | 81.604 | 82.290 | 82.441 |
| generated-30000 | sorted | Kujo fd | 133.752 | 53.062 | 80.690 | 80.918 | 84.376 |
| generated-30000 | sorted | Paired kujo find | 131.816 | 52.550 | 78.461 | 79.266 | 80.321 |
| generated-30000 | sorted | Paired Kujo fd | 136.904 | 53.376 | 77.631 | 83.144 | 87.960 |
| generated-30000 | sorted | Blood bfd | 138.607 | 55.649 | 80.520 | 82.117 | 86.907 |
| generated-30000 | traversal-only | kujo find | 114.859 | 37.041 | 75.520 | 79.135 | 80.761 |
| generated-30000 | traversal-only | Kujo fd | 118.102 | 37.278 | 78.458 | 80.991 | 85.367 |
| generated-30000 | traversal-only | Paired kujo find | 117.506 | 37.508 | 76.073 | 82.507 | 83.482 |
| generated-30000 | traversal-only | Paired Kujo fd | 113.201 | 36.114 | 75.642 | 77.888 | 82.882 |
| generated-30000 | traversal-only | Blood bfd | 119.899 | 38.461 | 78.456 | 79.969 | 81.724 |
| generated-30000 | first | kujo find | 7.421 | 2.396 | 4.787 | 5.161 | 5.205 |
| generated-30000 | first | Kujo fd | 6.247 | 2.108 | 3.977 | 4.139 | 4.868 |
| generated-30000 | first | Paired kujo find | 7.441 | 2.220 | 4.740 | 5.243 | 7.417 |
| generated-30000 | first | Paired Kujo fd | 6.291 | 2.089 | 4.055 | 4.085 | 4.266 |
| generated-30000 | first | Blood bfd | 8.735 | 2.622 | 5.815 | 6.113 | 7.921 |
| generated-30000 | startup | kujo find | 6.016 | 2.012 | 3.867 | 4.004 | 4.719 |
| generated-30000 | startup | Kujo fd | 5.439 | 1.857 | 3.366 | 3.423 | 3.795 |
| generated-30000 | startup | Paired kujo find | 5.821 | 1.958 | 3.729 | 3.863 | 4.038 |
| generated-30000 | startup | Paired Kujo fd | 5.413 | 1.892 | 3.455 | 3.521 | 3.998 |
| generated-30000 | startup | Blood bfd | 7.510 | 2.504 | 4.918 | 5.095 | 5.815 |
| linux-6.12 | default | kujo find | 1069.979 | 246.991 | 808.599 | 818.779 | 825.607 |
| linux-6.12 | default | Kujo fd | 1088.950 | 264.397 | 812.504 | 822.597 | 843.627 |
| linux-6.12 | default | Paired kujo find | 1066.092 | 256.319 | 784.533 | 817.197 | 831.193 |
| linux-6.12 | default | Paired Kujo fd | 1082.386 | 248.007 | 791.208 | 828.550 | 846.428 |
| linux-6.12 | default | Blood bfd | 1080.165 | 259.441 | 800.351 | 822.712 | 838.483 |
| linux-6.12 | all | kujo find | 1071.445 | 256.567 | 802.725 | 814.878 | 830.463 |
| linux-6.12 | all | Kujo fd | 1064.397 | 247.712 | 794.668 | 828.158 | 859.874 |
| linux-6.12 | all | Paired kujo find | 1079.102 | 249.302 | 824.646 | 829.800 | 840.800 |
| linux-6.12 | all | Paired Kujo fd | 1069.885 | 246.716 | 809.546 | 825.665 | 841.052 |
| linux-6.12 | all | Blood bfd | 1103.453 | 260.640 | 818.167 | 833.372 | 846.773 |
| linux-6.12 | extension | kujo find | 1028.501 | 235.275 | 782.836 | 801.856 | 820.366 |
| linux-6.12 | extension | Kujo fd | 1054.259 | 242.057 | 796.436 | 804.373 | 832.702 |
| linux-6.12 | extension | Paired kujo find | 1035.805 | 238.489 | 789.049 | 806.815 | 837.789 |
| linux-6.12 | extension | Paired Kujo fd | 1056.806 | 248.414 | 793.205 | 808.392 | 837.243 |
| linux-6.12 | extension | Blood bfd | 1085.603 | 253.483 | 763.136 | 828.970 | 848.901 |
| linux-6.12 | regex | kujo find | 1022.955 | 244.641 | 766.257 | 787.255 | 788.959 |
| linux-6.12 | regex | Kujo fd | 1041.864 | 238.313 | 784.545 | 805.333 | 829.252 |
| linux-6.12 | regex | Paired kujo find | 1035.796 | 235.113 | 770.652 | 806.230 | 844.693 |
| linux-6.12 | regex | Paired Kujo fd | 1048.020 | 236.555 | 782.621 | 810.805 | 840.766 |
| linux-6.12 | regex | Blood bfd | 1036.897 | 247.617 | 776.954 | 788.452 | 835.090 |
| linux-6.12 | metadata | kujo find | 1589.570 | 753.844 | 813.174 | 837.141 | 853.456 |
| linux-6.12 | metadata | Kujo fd | 1618.704 | 773.854 | 820.629 | 841.182 | 852.772 |
| linux-6.12 | metadata | Paired kujo find | 1584.778 | 769.620 | 809.263 | 823.520 | 841.509 |
| linux-6.12 | metadata | Paired Kujo fd | 1584.150 | 765.123 | 808.371 | 834.116 | 841.423 |
| linux-6.12 | metadata | Blood bfd | 1613.442 | 794.238 | 806.223 | 819.204 | 874.024 |
| linux-6.12 | sorted | kujo find | 1082.898 | 273.696 | 795.710 | 809.202 | 822.426 |
| linux-6.12 | sorted | Kujo fd | 1084.500 | 273.866 | 785.554 | 812.400 | 832.174 |
| linux-6.12 | sorted | Paired kujo find | 1070.190 | 268.638 | 777.221 | 802.751 | 815.206 |
| linux-6.12 | sorted | Paired Kujo fd | 1075.409 | 274.769 | 774.210 | 800.640 | 812.985 |
| linux-6.12 | sorted | Blood bfd | 1093.775 | 280.937 | 789.038 | 809.472 | 818.306 |
| linux-6.12 | traversal-only | kujo find | 1059.874 | 247.304 | 804.205 | 813.277 | 832.625 |
| linux-6.12 | traversal-only | Kujo fd | 1048.725 | 235.891 | 800.025 | 810.590 | 819.503 |
| linux-6.12 | traversal-only | Paired kujo find | 1050.011 | 244.245 | 787.634 | 798.535 | 820.537 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1059.110 | 234.800 | 800.565 | 811.768 | 828.720 |
| linux-6.12 | traversal-only | Blood bfd | 1058.025 | 242.855 | 782.639 | 813.134 | 834.654 |
| linux-6.12 | first | kujo find | 8.504 | 2.420 | 5.259 | 5.923 | 7.416 |
| linux-6.12 | first | Kujo fd | 7.092 | 2.182 | 4.386 | 4.815 | 5.679 |
| linux-6.12 | first | Paired kujo find | 8.440 | 2.357 | 5.300 | 6.079 | 6.682 |
| linux-6.12 | first | Paired Kujo fd | 7.628 | 2.196 | 4.742 | 5.450 | 8.351 |
| linux-6.12 | first | Blood bfd | 10.038 | 2.918 | 6.630 | 7.155 | 8.087 |
| linux-6.12 | startup | kujo find | 6.126 | 2.056 | 3.917 | 4.070 | 4.311 |
| linux-6.12 | startup | Kujo fd | 5.709 | 1.980 | 3.444 | 3.691 | 3.818 |
| linux-6.12 | startup | Paired kujo find | 5.980 | 2.116 | 3.841 | 4.010 | 4.354 |
| linux-6.12 | startup | Paired Kujo fd | 5.496 | 1.965 | 3.475 | 3.518 | 3.843 |
| linux-6.12 | startup | Blood bfd | 8.054 | 2.559 | 5.264 | 5.469 | 5.716 |
| kubernetes-v1.32.0 | default | kujo find | 937.582 | 208.253 | 717.568 | 725.438 | 745.040 |
| kubernetes-v1.32.0 | default | Kujo fd | 932.116 | 210.436 | 712.201 | 723.768 | 746.779 |
| kubernetes-v1.32.0 | default | Paired kujo find | 932.650 | 208.948 | 710.321 | 727.882 | 738.179 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 936.987 | 209.946 | 710.210 | 735.749 | 740.717 |
| kubernetes-v1.32.0 | default | Blood bfd | 942.940 | 214.135 | 710.325 | 731.918 | 755.678 |
| kubernetes-v1.32.0 | all | kujo find | 903.061 | 185.471 | 702.224 | 718.054 | 735.572 |
| kubernetes-v1.32.0 | all | Kujo fd | 915.193 | 197.943 | 703.208 | 714.743 | 763.243 |
| kubernetes-v1.32.0 | all | Paired kujo find | 918.033 | 186.111 | 705.555 | 730.523 | 746.828 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 895.909 | 189.697 | 694.287 | 718.464 | 759.864 |
| kubernetes-v1.32.0 | all | Blood bfd | 913.528 | 190.776 | 711.082 | 722.752 | 745.584 |
| kubernetes-v1.32.0 | extension | kujo find | 896.476 | 183.392 | 703.616 | 706.874 | 742.595 |
| kubernetes-v1.32.0 | extension | Kujo fd | 907.736 | 191.132 | 706.566 | 716.604 | 728.483 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 914.329 | 185.133 | 719.929 | 735.232 | 746.861 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 916.990 | 187.098 | 721.996 | 727.672 | 736.277 |
| kubernetes-v1.32.0 | extension | Blood bfd | 916.484 | 186.369 | 711.573 | 717.295 | 746.884 |
| kubernetes-v1.32.0 | regex | kujo find | 892.994 | 186.549 | 702.935 | 709.411 | 721.836 |
| kubernetes-v1.32.0 | regex | Kujo fd | 892.602 | 178.176 | 709.823 | 716.645 | 739.997 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 903.200 | 182.820 | 703.341 | 715.674 | 722.606 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 892.395 | 183.913 | 698.180 | 713.030 | 755.296 |
| kubernetes-v1.32.0 | regex | Blood bfd | 909.023 | 190.217 | 698.622 | 709.357 | 729.298 |
| kubernetes-v1.32.0 | metadata | kujo find | 1077.072 | 344.160 | 730.202 | 731.675 | 769.781 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1072.272 | 338.109 | 721.909 | 734.163 | 742.040 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1069.797 | 340.963 | 710.040 | 732.662 | 737.860 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1085.095 | 351.795 | 726.931 | 733.300 | 741.768 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1086.788 | 343.179 | 721.407 | 742.751 | 750.513 |
| kubernetes-v1.32.0 | sorted | kujo find | 923.448 | 198.964 | 716.582 | 728.538 | 744.193 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 926.410 | 197.364 | 720.968 | 725.359 | 751.373 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 921.758 | 205.023 | 715.959 | 720.897 | 746.140 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 925.278 | 194.009 | 717.799 | 728.949 | 735.438 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 918.521 | 198.237 | 711.870 | 717.984 | 750.649 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 904.911 | 187.151 | 701.998 | 724.522 | 758.018 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 900.131 | 187.605 | 684.188 | 717.126 | 743.963 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 902.015 | 178.396 | 722.491 | 724.907 | 734.076 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 895.493 | 183.404 | 692.238 | 718.912 | 740.789 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 922.037 | 184.032 | 708.474 | 724.826 | 754.198 |
| kubernetes-v1.32.0 | first | kujo find | 8.885 | 2.492 | 5.437 | 6.440 | 10.338 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.486 | 2.223 | 4.474 | 5.314 | 5.682 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.447 | 2.416 | 5.228 | 6.066 | 6.182 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.784 | 2.242 | 4.849 | 5.512 | 7.554 |
| kubernetes-v1.32.0 | first | Blood bfd | 10.332 | 2.864 | 7.088 | 7.528 | 8.334 |
| kubernetes-v1.32.0 | startup | kujo find | 6.507 | 2.073 | 4.177 | 4.292 | 6.692 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.013 | 2.177 | 3.674 | 3.836 | 4.000 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.483 | 2.092 | 3.978 | 4.391 | 6.300 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 5.995 | 2.070 | 3.746 | 3.885 | 4.057 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.250 | 2.703 | 5.261 | 5.630 | 5.949 |
| generated-wide-16384 | default | kujo find | 655.816 | 153.399 | 5.871 | 499.246 | 523.824 |
| generated-wide-16384 | default | Kujo fd | 667.654 | 162.770 | 489.537 | 504.884 | 509.777 |
| generated-wide-16384 | default | Paired kujo find | 676.165 | 163.321 | 496.848 | 510.575 | 513.145 |
| generated-wide-16384 | default | Paired Kujo fd | 655.411 | 160.540 | 492.572 | 499.871 | 509.700 |
| generated-wide-16384 | default | Blood bfd | 654.123 | 167.338 | 486.785 | 497.713 | 515.755 |
| generated-wide-16384 | all | kujo find | 647.972 | 157.784 | 481.288 | 496.633 | 512.540 |
| generated-wide-16384 | all | Kujo fd | 669.280 | 160.651 | 487.408 | 501.758 | 520.235 |
| generated-wide-16384 | all | Paired kujo find | 646.354 | 160.572 | 480.632 | 492.253 | 512.787 |
| generated-wide-16384 | all | Paired Kujo fd | 650.117 | 160.838 | 485.051 | 489.279 | 530.745 |
| generated-wide-16384 | all | Blood bfd | 659.488 | 160.996 | 490.850 | 495.755 | 515.391 |
| generated-wide-16384 | extension | kujo find | 647.994 | 152.675 | 488.328 | 496.783 | 553.581 |
| generated-wide-16384 | extension | Kujo fd | 664.122 | 162.881 | 479.787 | 497.697 | 547.439 |
| generated-wide-16384 | extension | Paired kujo find | 653.548 | 162.107 | 479.284 | 504.894 | 551.429 |
| generated-wide-16384 | extension | Paired Kujo fd | 659.431 | 153.958 | 487.281 | 505.473 | 555.791 |
| generated-wide-16384 | extension | Blood bfd | 655.118 | 156.859 | 493.478 | 498.259 | 558.781 |
| generated-wide-16384 | traversal-only | kujo find | 650.835 | 153.845 | 478.837 | 495.786 | 501.599 |
| generated-wide-16384 | traversal-only | Kujo fd | 642.655 | 153.854 | 487.353 | 495.876 | 518.406 |
| generated-wide-16384 | traversal-only | Paired kujo find | 649.946 | 153.825 | 475.571 | 495.957 | 519.024 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 650.513 | 155.009 | 479.935 | 495.504 | 518.252 |
| generated-wide-16384 | traversal-only | Blood bfd | 661.133 | 154.288 | 485.200 | 501.404 | 510.030 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.803 | 0.910 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.491 | 0.818 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.589 | 0.902 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.664 | 0.845 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.513 | 0.911 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.881 | 0.526 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.672 | 0.460 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.650 | 0.454 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.787 | 0.457 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.775 | 0.456 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.912 | 1.359 | 7.095 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.596 | 1.287 | 3.093 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.644 | 1.279 | 3.127 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.694 | 1.286 | 3.288 |
| source | bfd | cold | 8 | 7 | 30 | 3.324 | 1.465 | 7.389 |
| source | kujo | warm | 8 | 7 | 30 | 1.474 | 0.865 | 3.879 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.546 | 0.818 | 3.393 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.607 | 0.893 | 3.843 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.731 | 0.886 | 3.448 |
| source | bfd | warm | 8 | 7 | 30 | 1.387 | 0.810 | 5.055 |
| wide | kujo | cold | 1 | 0 | 8210 | 788.536 | 159.558 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 774.858 | 155.976 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 765.371 | 155.848 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 796.557 | 153.772 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 802.825 | 163.296 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 180.486 | 90.845 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 164.232 | 82.127 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 168.547 | 84.444 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 175.351 | 87.884 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 187.458 | 94.659 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1040.938 | 280.170 | 3.824 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1033.138 | 270.592 | 5.040 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1048.633 | 274.394 | 5.646 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1033.599 | 269.644 | 4.666 |
| wide | bfd | cold | 8 | 7 | 8198 | 1020.961 | 279.440 | 10.332 |
| wide | kujo | warm | 8 | 7 | 8210 | 487.924 | 244.575 | 4.715 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 490.950 | 244.808 | 5.201 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 494.949 | 245.477 | 5.119 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 493.045 | 246.086 | 5.597 |
| wide | bfd | warm | 8 | 7 | 8198 | 484.576 | 243.784 | 6.078 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.785 | 2.810 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.587 | 2.834 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.972 | 2.786 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.580 | 2.779 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.763 | 2.856 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.672 | 0.800 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.814 | 0.980 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.709 | 0.826 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.658 | 0.734 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.805 | 0.866 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.637 | 3.264 | 3.041 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.633 | 3.055 | 5.050 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.292 | 3.030 | 3.132 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.440 | 3.502 | 4.365 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.521 | 3.549 | 6.274 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.471 | 1.244 | 2.974 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.533 | 1.209 | 2.625 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.485 | 1.263 | 3.107 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.504 | 1.155 | 4.263 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.382 | 1.252 | 5.793 |
| generated-default | kujo | cold | 1 | 0 | 314 | 33.138 | 27.511 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 29.570 | 25.899 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 31.120 | 26.719 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 30.297 | 26.229 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 28.789 | 25.983 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.263 | 3.785 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.472 | 3.964 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.354 | 3.782 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.325 | 3.918 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.310 | 3.627 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 41.048 | 33.235 | 113.535 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 42.441 | 34.903 | 125.476 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 44.751 | 34.748 | 114.246 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 40.771 | 33.876 | 122.049 |
| generated-default | bfd | cold | 8 | 7 | 314 | 41.463 | 32.571 | 121.675 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.306 | 7.346 | 77.315 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 17.342 | 8.039 | 76.447 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.513 | 7.854 | 72.418 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 16.895 | 8.301 | 72.902 |
| generated-default | bfd | warm | 8 | 7 | 314 | 16.259 | 7.498 | 61.132 |
