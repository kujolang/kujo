Of 24 previous losses, 19 now win. 5 still lose and 21 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.048574 | -0.000040 | 0.011031 | 1.424000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.020381 | -0.103563 | -0.000461 | 3.994000 | -1 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.542405 | 0.090297 | 0.032550 | 2.801000 | 1 | 1 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.569447 | 0.066333 | 0.040364 | 2.774000 | 8 | 1 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | -0.169841 | 0.137115 | 0.476270 | 8.316000 | -13 | 0 | 0 |
| Synthetic cold | kujo-source | extension | kujo find | 1 | -0.737995 | 0.222124 | 1.497580 | 3.096000 | -2 | 0 | -1152 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.380981 | -0.926364 | 0.226843 | 3.092000 | -1 | 0 | -640 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | -0.996970 | 0.337217 | 1.653618 | 4.972000 | -8 | 1 | -1360 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.504371 | -6.079214 | -0.317147 | 10.101000 | -17 | -1 | -1344 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | 3.690669 | -10.560978 | 2.699245 | 38.905000 | -6 | 0 | -1448 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | 2.040053 | -15.431115 | 1.510707 | 38.484000 | -14 | 0 | -1864 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | -1.172877 | 0.807012 | 2.417730 | 53.021000 | 57 | 16 | -1360 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -3.519268 | 0.717432 | 0.326845 | 51.079000 | 72 | -2 | -584 |
| Production warm | linux-6.12 | startup | kujo find | 1 | 4.370594 | -0.059140 | -0.001552 | 0.832000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 1 | 0.202702 | -0.083415 | -0.018023 | 0.809000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 28.530943 | -1.390701 | 32.705725 | 261.883000 | -11 | 0 | -1576 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 30.817882 | -28.544023 | -7.612215 | 245.343000 | -19 | 0 | -2048 |
| Production cold | linux-6.12 | all | kujo find | 1 | 8.624190 | -21.825350 | -19.743095 | 246.550000 | -6 | 0 | -1440 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 0.300939 | -22.408836 | -22.265435 | 244.566000 | -13 | 0 | -1600 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 1.849340 | -5.049498 | 15.836153 | 235.119000 | -7 | 0 | -1456 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | -6.969715 | 5.904064 | 21.724418 | 236.226000 | -15 | 0 | -1872 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 18.809175 | 12.823320 | 31.097725 | 269.135000 | -6 | 1 | -1440 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -38.729459 | 13.111494 | 21.890840 | 277.158000 | -14 | 0 | -1856 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -11.939536 | 13.072857 | 33.913676 | 240.819000 | -2 | 1 | -648 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | 5.454705 | -10.946091 | -5.259845 | 308.565000 | -34 | -3 | -1808 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 2.810282 | 7.963174 | 2.326304 | 300.826000 | -31 | -22 | -1088 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -0.315420 | 0.231095 | -12.900546 | 301.764000 | -55 | -18 | -1552 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 2.761505 | 3.423359 | 2.857737 | 301.503000 | -39 | -40 | -1368 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | -0.465264 | 30.052032 | 14.523419 | 198.439000 | -6 | 0 | -1440 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 3.628084 | 15.899729 | -5.230366 | 191.809000 | -14 | 1 | -1856 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 3.163046 | 24.621798 | 36.829300 | 189.766000 | -3 | 0 | -1160 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -1.840120 | 1.578585 | 11.438256 | 190.699000 | -13 | 1 | -1600 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 2.456096 | -12.985895 | -8.524039 | 196.472000 | -6 | 0 | -1440 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -17.188463 | 10.035886 | 16.103893 | 193.587000 | -11 | -1 | -1088 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -5.345359 | 15.891894 | 14.190953 | 232.948000 | -20 | -5 | -1352 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -11.155888 | 0.592080 | 1.820490 | 230.767000 | -20 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -6.902763 | 7.633568 | 3.255000 | 227.123000 | -23 | -3 | -1368 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | -6.871436 | 7.153538 | 1.282815 | 227.786000 | -39 | -11 | -1824 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -15.395494 | 1.156174 | 1.516245 | 159.514000 | -11 | 0 | -1576 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | 0.569505 | -0.113552 | 0.824586 | 195.662000 | -31 | -4 | -1600 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | 20.416300 | -26.712236 | -24.183631 | 195.076000 | -36 | -9 | -2072 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | 6.517906 | -16.046755 | -1.418199 | 192.839000 | -9 | 6 | -1352 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 0.287949 | -6.532976 | -1.675017 | 193.846000 | -25 | -1 | -1088 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -17.836512 | 10.379526 | 3.982041 | 193.072000 | -12 | -18 | -576 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -18.348904 | 6.786302 | -1.928797 | 192.409000 | -24 | -22 | -1040 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 14.916 | 4.169 | 10.586 | 10.842 | 10.975 |
| kujo-source | default | Kujo fd | 13.022 | 3.718 | 8.861 | 9.304 | 10.491 |
| kujo-source | default | Paired kujo find | 14.512 | 3.950 | 9.900 | 10.665 | 14.828 |
| kujo-source | default | Paired Kujo fd | 12.726 | 3.847 | 8.315 | 8.799 | 9.557 |
| kujo-source | default | Blood bfd | 15.082 | 4.096 | 10.746 | 10.813 | 11.209 |
| kujo-source | all | kujo find | 10.748 | 2.982 | 7.598 | 7.765 | 7.770 |
| kujo-source | all | Kujo fd | 9.470 | 2.886 | 6.102 | 6.629 | 6.768 |
| kujo-source | all | Paired kujo find | 10.481 | 2.976 | 7.311 | 7.537 | 7.552 |
| kujo-source | all | Paired Kujo fd | 9.174 | 2.616 | 6.003 | 6.558 | 7.196 |
| kujo-source | all | Blood bfd | 12.250 | 3.356 | 8.400 | 8.894 | 9.031 |
| kujo-source | extension | kujo find | 12.260 | 3.096 | 7.828 | 8.697 | 10.078 |
| kujo-source | extension | Kujo fd | 9.443 | 2.792 | 6.040 | 6.576 | 11.504 |
| kujo-source | extension | Paired kujo find | 10.762 | 3.055 | 7.691 | 7.697 | 8.056 |
| kujo-source | extension | Paired Kujo fd | 9.619 | 2.762 | 6.661 | 6.857 | 9.076 |
| kujo-source | extension | Blood bfd | 12.037 | 3.386 | 8.606 | 8.712 | 8.758 |
| kujo-source | regex | kujo find | 10.248 | 2.825 | 7.019 | 7.429 | 8.651 |
| kujo-source | regex | Kujo fd | 9.145 | 2.583 | 6.216 | 6.562 | 6.596 |
| kujo-source | regex | Paired kujo find | 10.850 | 3.068 | 6.963 | 7.714 | 12.594 |
| kujo-source | regex | Paired Kujo fd | 8.676 | 2.591 | 5.936 | 6.085 | 6.251 |
| kujo-source | regex | Blood bfd | 11.980 | 3.317 | 8.539 | 8.606 | 8.733 |
| kujo-source | metadata | kujo find | 12.214 | 3.932 | 8.023 | 8.278 | 8.282 |
| kujo-source | metadata | Kujo fd | 11.457 | 3.664 | 6.899 | 7.793 | 8.135 |
| kujo-source | metadata | Paired kujo find | 11.413 | 3.924 | 7.236 | 7.486 | 7.769 |
| kujo-source | metadata | Paired Kujo fd | 12.264 | 3.764 | 6.003 | 8.610 | 10.326 |
| kujo-source | metadata | Blood bfd | 12.239 | 4.201 | 7.919 | 8.038 | 9.214 |
| kujo-source | sorted | kujo find | 17.580 | 8.254 | 9.262 | 9.300 | 11.520 |
| kujo-source | sorted | Kujo fd | 17.561 | 7.992 | 9.402 | 9.461 | 9.569 |
| kujo-source | sorted | Paired kujo find | 18.284 | 8.541 | 9.150 | 9.380 | 13.007 |
| kujo-source | sorted | Paired Kujo fd | 17.668 | 8.099 | 9.569 | 9.622 | 9.636 |
| kujo-source | sorted | Blood bfd | 21.712 | 8.782 | 9.895 | 13.151 | 13.867 |
| kujo-source | traversal-only | kujo find | 11.202 | 3.092 | 7.985 | 8.111 | 9.956 |
| kujo-source | traversal-only | Kujo fd | 10.013 | 2.925 | 6.813 | 7.203 | 8.673 |
| kujo-source | traversal-only | Paired kujo find | 10.975 | 3.085 | 7.860 | 7.885 | 9.091 |
| kujo-source | traversal-only | Paired Kujo fd | 10.413 | 2.882 | 7.470 | 7.525 | 7.762 |
| kujo-source | traversal-only | Blood bfd | 12.128 | 3.446 | 8.657 | 8.688 | 11.067 |
| kujo-source | first | kujo find | 7.536 | 2.261 | 5.065 | 5.275 | 5.647 |
| kujo-source | first | Kujo fd | 6.553 | 2.078 | 4.296 | 4.475 | 4.479 |
| kujo-source | first | Paired kujo find | 7.750 | 2.290 | 5.403 | 5.484 | 5.792 |
| kujo-source | first | Paired Kujo fd | 6.465 | 2.060 | 4.378 | 4.451 | 4.919 |
| kujo-source | first | Blood bfd | 9.624 | 2.633 | 6.633 | 6.991 | 7.236 |
| kujo-source | startup | kujo find | 5.750 | 1.957 | 3.697 | 3.791 | 3.793 |
| kujo-source | startup | Kujo fd | 5.293 | 1.826 | 3.327 | 3.424 | 3.513 |
| kujo-source | startup | Paired kujo find | 6.313 | 1.981 | 3.679 | 4.230 | 4.833 |
| kujo-source | startup | Paired Kujo fd | 5.391 | 1.806 | 3.370 | 3.596 | 4.417 |
| kujo-source | startup | Blood bfd | 8.143 | 2.409 | 5.670 | 5.711 | 6.045 |
| generated-30000 | default | kujo find | 55.860 | 17.757 | 37.887 | 38.192 | 44.546 |
| generated-30000 | default | Kujo fd | 54.554 | 17.493 | 37.024 | 37.061 | 38.077 |
| generated-30000 | default | Paired kujo find | 61.173 | 17.832 | 43.341 | 43.725 | 45.553 |
| generated-30000 | default | Paired Kujo fd | 57.836 | 17.380 | 39.126 | 40.411 | 40.456 |
| generated-30000 | default | Blood bfd | 60.559 | 18.333 | 40.408 | 42.375 | 44.198 |
| generated-30000 | all | kujo find | 125.081 | 38.905 | 81.808 | 85.979 | 86.176 |
| generated-30000 | all | Kujo fd | 120.211 | 38.484 | 81.118 | 81.842 | 82.984 |
| generated-30000 | all | Paired kujo find | 122.382 | 39.300 | 82.075 | 82.429 | 83.488 |
| generated-30000 | all | Paired Kujo fd | 118.700 | 37.428 | 81.272 | 81.394 | 81.787 |
| generated-30000 | all | Blood bfd | 135.642 | 40.724 | 79.383 | 93.574 | 94.918 |
| generated-30000 | extension | kujo find | 123.681 | 39.148 | 84.514 | 84.533 | 85.500 |
| generated-30000 | extension | Kujo fd | 118.827 | 37.596 | 80.504 | 81.231 | 84.855 |
| generated-30000 | extension | Paired kujo find | 118.491 | 37.577 | 80.914 | 81.464 | 83.432 |
| generated-30000 | extension | Paired Kujo fd | 119.055 | 39.050 | 77.949 | 83.116 | 83.910 |
| generated-30000 | extension | Blood bfd | 124.044 | 38.071 | 84.083 | 84.175 | 85.973 |
| generated-30000 | regex | kujo find | 119.935 | 35.906 | 80.337 | 84.137 | 84.216 |
| generated-30000 | regex | Kujo fd | 118.265 | 36.861 | 78.733 | 82.220 | 82.670 |
| generated-30000 | regex | Paired kujo find | 116.563 | 37.817 | 77.821 | 78.746 | 80.861 |
| generated-30000 | regex | Paired Kujo fd | 115.316 | 35.790 | 78.974 | 79.674 | 94.568 |
| generated-30000 | regex | Blood bfd | 122.127 | 40.971 | 81.084 | 82.505 | 84.156 |
| generated-30000 | metadata | kujo find | 330.103 | 238.179 | 90.598 | 91.924 | 108.175 |
| generated-30000 | metadata | Kujo fd | 325.260 | 237.519 | 85.726 | 88.018 | 88.287 |
| generated-30000 | metadata | Paired kujo find | 329.233 | 239.578 | 88.230 | 92.725 | 107.484 |
| generated-30000 | metadata | Paired Kujo fd | 326.782 | 241.438 | 85.109 | 86.464 | 88.723 |
| generated-30000 | metadata | Blood bfd | 330.994 | 242.713 | 86.673 | 87.431 | 92.749 |
| generated-30000 | sorted | kujo find | 137.608 | 52.628 | 81.993 | 84.980 | 100.051 |
| generated-30000 | sorted | Kujo fd | 134.441 | 51.516 | 80.616 | 81.301 | 86.831 |
| generated-30000 | sorted | Paired kujo find | 141.839 | 51.144 | 81.040 | 90.572 | 92.333 |
| generated-30000 | sorted | Paired Kujo fd | 130.824 | 50.071 | 79.207 | 80.753 | 87.516 |
| generated-30000 | sorted | Blood bfd | 139.961 | 53.026 | 83.445 | 87.983 | 91.111 |
| generated-30000 | traversal-only | kujo find | 124.257 | 37.151 | 85.504 | 85.528 | 109.298 |
| generated-30000 | traversal-only | Kujo fd | 122.203 | 37.213 | 78.727 | 84.990 | 91.424 |
| generated-30000 | traversal-only | Paired kujo find | 123.904 | 37.655 | 80.642 | 85.336 | 96.874 |
| generated-30000 | traversal-only | Paired Kujo fd | 115.955 | 37.366 | 78.228 | 78.620 | 80.980 |
| generated-30000 | traversal-only | Blood bfd | 133.472 | 41.029 | 84.477 | 92.443 | 95.735 |
| generated-30000 | first | kujo find | 7.868 | 2.368 | 5.246 | 5.466 | 6.935 |
| generated-30000 | first | Kujo fd | 6.160 | 2.074 | 4.059 | 4.065 | 4.259 |
| generated-30000 | first | Paired kujo find | 7.906 | 2.326 | 5.076 | 5.555 | 5.977 |
| generated-30000 | first | Paired Kujo fd | 6.200 | 2.068 | 4.048 | 4.112 | 4.136 |
| generated-30000 | first | Blood bfd | 9.540 | 2.754 | 6.752 | 6.786 | 6.855 |
| generated-30000 | startup | kujo find | 5.677 | 2.036 | 3.533 | 3.641 | 3.683 |
| generated-30000 | startup | Kujo fd | 5.204 | 1.889 | 3.281 | 3.301 | 3.735 |
| generated-30000 | startup | Paired kujo find | 5.805 | 1.975 | 3.666 | 3.830 | 4.369 |
| generated-30000 | startup | Paired Kujo fd | 5.224 | 1.910 | 3.197 | 3.314 | 3.615 |
| generated-30000 | startup | Blood bfd | 8.106 | 2.439 | 5.575 | 5.580 | 5.709 |
| linux-6.12 | default | kujo find | 1053.817 | 261.883 | 753.172 | 799.227 | 816.211 |
| linux-6.12 | default | Kujo fd | 1026.663 | 245.343 | 758.618 | 781.320 | 796.260 |
| linux-6.12 | default | Paired kujo find | 1021.111 | 249.640 | 744.351 | 771.471 | 811.359 |
| linux-6.12 | default | Paired Kujo fd | 1034.275 | 247.355 | 764.409 | 788.011 | 830.965 |
| linux-6.12 | default | Blood bfd | 1055.207 | 267.421 | 748.359 | 792.043 | 818.128 |
| linux-6.12 | all | kujo find | 1011.223 | 246.550 | 756.635 | 761.722 | 778.563 |
| linux-6.12 | all | Kujo fd | 1017.219 | 254.132 | 731.935 | 762.103 | 792.572 |
| linux-6.12 | all | Paired kujo find | 1030.966 | 245.329 | 752.984 | 787.151 | 807.267 |
| linux-6.12 | all | Paired Kujo fd | 999.122 | 245.797 | 747.956 | 759.434 | 790.091 |
| linux-6.12 | all | Blood bfd | 1033.049 | 254.256 | 748.996 | 772.056 | 824.272 |
| linux-6.12 | extension | kujo find | 997.561 | 238.875 | 753.719 | 755.565 | 808.193 |
| linux-6.12 | extension | Kujo fd | 989.063 | 244.566 | 728.064 | 753.908 | 792.793 |
| linux-6.12 | extension | Paired kujo find | 1044.447 | 252.946 | 743.914 | 789.021 | 800.745 |
| linux-6.12 | extension | Paired Kujo fd | 1011.328 | 237.211 | 765.224 | 781.406 | 783.142 |
| linux-6.12 | extension | Blood bfd | 1011.472 | 247.206 | 742.680 | 766.436 | 817.673 |
| linux-6.12 | regex | kujo find | 1009.526 | 235.119 | 759.805 | 768.253 | 778.617 |
| linux-6.12 | regex | Kujo fd | 1020.479 | 236.226 | 759.740 | 776.177 | 789.364 |
| linux-6.12 | regex | Paired kujo find | 993.689 | 242.433 | 742.407 | 758.183 | 788.270 |
| linux-6.12 | regex | Paired Kujo fd | 998.755 | 242.317 | 735.223 | 759.316 | 768.532 |
| linux-6.12 | regex | Blood bfd | 1014.575 | 245.947 | 747.807 | 756.142 | 794.601 |
| linux-6.12 | metadata | kujo find | 1564.433 | 764.248 | 779.992 | 802.486 | 808.138 |
| linux-6.12 | metadata | Kujo fd | 1561.392 | 758.311 | 768.839 | 801.325 | 823.770 |
| linux-6.12 | metadata | Paired kujo find | 1544.601 | 756.049 | 768.707 | 790.520 | 809.466 |
| linux-6.12 | metadata | Paired Kujo fd | 1545.916 | 772.462 | 764.987 | 794.626 | 871.741 |
| linux-6.12 | metadata | Blood bfd | 1574.977 | 774.925 | 772.231 | 806.329 | 833.522 |
| linux-6.12 | sorted | kujo find | 1055.809 | 269.135 | 749.405 | 764.170 | 790.147 |
| linux-6.12 | sorted | Kujo fd | 1056.098 | 277.158 | 765.663 | 778.725 | 799.027 |
| linux-6.12 | sorted | Paired kujo find | 1024.712 | 275.012 | 736.714 | 757.335 | 808.703 |
| linux-6.12 | sorted | Paired Kujo fd | 1034.207 | 264.263 | 760.895 | 762.782 | 784.453 |
| linux-6.12 | sorted | Blood bfd | 1042.986 | 271.871 | 748.631 | 777.604 | 826.439 |
| linux-6.12 | traversal-only | kujo find | 1034.836 | 240.819 | 756.118 | 783.775 | 814.195 |
| linux-6.12 | traversal-only | Kujo fd | 989.516 | 242.043 | 736.144 | 747.473 | 794.688 |
| linux-6.12 | traversal-only | Paired kujo find | 1000.923 | 237.064 | 728.331 | 764.846 | 804.893 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1018.181 | 252.660 | 741.231 | 765.521 | 806.781 |
| linux-6.12 | traversal-only | Blood bfd | 1021.764 | 247.430 | 755.542 | 772.244 | 825.335 |
| linux-6.12 | first | kujo find | 8.026 | 2.359 | 5.341 | 5.611 | 5.983 |
| linux-6.12 | first | Kujo fd | 6.663 | 2.097 | 4.092 | 4.500 | 5.889 |
| linux-6.12 | first | Paired kujo find | 7.707 | 2.420 | 5.194 | 5.285 | 5.952 |
| linux-6.12 | first | Paired Kujo fd | 6.708 | 2.159 | 4.277 | 4.507 | 5.254 |
| linux-6.12 | first | Blood bfd | 10.122 | 2.804 | 6.932 | 7.306 | 7.586 |
| linux-6.12 | startup | kujo find | 6.258 | 2.025 | 3.997 | 4.224 | 7.665 |
| linux-6.12 | startup | Kujo fd | 5.871 | 1.971 | 3.230 | 3.830 | 11.496 |
| linux-6.12 | startup | Paired kujo find | 6.075 | 2.047 | 3.643 | 4.005 | 4.113 |
| linux-6.12 | startup | Paired Kujo fd | 5.531 | 1.948 | 3.455 | 3.581 | 3.746 |
| linux-6.12 | startup | Blood bfd | 8.776 | 2.488 | 6.023 | 6.284 | 6.801 |
| kubernetes-v1.32.0 | default | kujo find | 888.529 | 211.579 | 663.790 | 676.950 | 702.805 |
| kubernetes-v1.32.0 | default | Kujo fd | 884.290 | 200.161 | 678.604 | 682.327 | 712.653 |
| kubernetes-v1.32.0 | default | Paired kujo find | 884.784 | 209.389 | 663.767 | 683.457 | 717.320 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 892.587 | 208.211 | 664.654 | 688.925 | 696.155 |
| kubernetes-v1.32.0 | default | Blood bfd | 908.811 | 219.108 | 684.368 | 692.180 | 728.168 |
| kubernetes-v1.32.0 | all | kujo find | 899.025 | 198.439 | 669.660 | 700.586 | 719.646 |
| kubernetes-v1.32.0 | all | Kujo fd | 884.873 | 191.809 | 675.208 | 686.174 | 715.099 |
| kubernetes-v1.32.0 | all | Paired kujo find | 884.501 | 190.714 | 679.874 | 706.034 | 730.156 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 890.103 | 193.369 | 666.350 | 684.250 | 779.277 |
| kubernetes-v1.32.0 | all | Blood bfd | 868.973 | 190.672 | 652.085 | 679.530 | 690.268 |
| kubernetes-v1.32.0 | extension | kujo find | 898.924 | 189.766 | 687.116 | 699.441 | 763.808 |
| kubernetes-v1.32.0 | extension | Kujo fd | 875.881 | 190.699 | 679.173 | 692.654 | 734.764 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 862.095 | 181.852 | 661.242 | 680.243 | 739.807 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 864.442 | 181.043 | 663.977 | 681.407 | 694.798 |
| kubernetes-v1.32.0 | extension | Blood bfd | 874.302 | 189.793 | 661.205 | 685.605 | 720.990 |
| kubernetes-v1.32.0 | regex | kujo find | 875.381 | 195.291 | 661.053 | 680.090 | 691.543 |
| kubernetes-v1.32.0 | regex | Kujo fd | 854.472 | 192.873 | 652.513 | 665.329 | 677.329 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 867.959 | 186.335 | 666.439 | 682.648 | 731.764 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 855.248 | 184.394 | 668.229 | 677.327 | 725.448 |
| kubernetes-v1.32.0 | regex | Blood bfd | 889.457 | 195.566 | 656.698 | 695.417 | 710.127 |
| kubernetes-v1.32.0 | metadata | kujo find | 1031.535 | 342.459 | 668.990 | 694.900 | 719.498 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1028.197 | 333.886 | 663.930 | 694.311 | 696.664 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1050.429 | 349.356 | 682.251 | 711.025 | 732.626 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1025.338 | 340.796 | 663.567 | 677.487 | 732.489 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1045.870 | 347.845 | 691.727 | 697.224 | 705.662 |
| kubernetes-v1.32.0 | sorted | kujo find | 880.825 | 196.472 | 665.422 | 681.980 | 727.325 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 878.609 | 203.857 | 655.905 | 676.915 | 687.693 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 889.349 | 201.543 | 673.217 | 689.886 | 691.900 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 890.925 | 198.180 | 656.531 | 690.360 | 698.779 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 893.811 | 200.641 | 664.169 | 687.080 | 698.388 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 856.650 | 189.577 | 659.861 | 667.467 | 705.189 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 870.720 | 193.587 | 659.073 | 675.031 | 757.933 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 874.528 | 178.649 | 661.797 | 699.101 | 732.894 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 854.616 | 175.267 | 670.096 | 674.015 | 736.044 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 860.684 | 181.756 | 662.123 | 672.314 | 700.850 |
| kubernetes-v1.32.0 | first | kujo find | 8.299 | 2.396 | 5.426 | 5.901 | 6.396 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.519 | 2.133 | 4.203 | 4.398 | 4.745 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.868 | 2.376 | 5.358 | 5.564 | 6.887 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.865 | 2.146 | 4.324 | 4.719 | 5.841 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.658 | 2.808 | 6.670 | 6.850 | 7.428 |
| kubernetes-v1.32.0 | startup | kujo find | 6.121 | 1.979 | 3.960 | 4.094 | 4.382 |
| kubernetes-v1.32.0 | startup | Kujo fd | 5.731 | 1.971 | 3.534 | 3.705 | 3.958 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.071 | 2.053 | 3.961 | 3.997 | 4.032 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 5.648 | 1.946 | 3.609 | 3.683 | 4.406 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.668 | 2.505 | 5.712 | 6.269 | 12.137 |
| generated-wide-16384 | default | kujo find | 689.736 | 159.514 | 5.512 | 530.222 | 557.793 |
| generated-wide-16384 | default | Kujo fd | 679.602 | 158.841 | 501.643 | 522.185 | 589.520 |
| generated-wide-16384 | default | Paired kujo find | 688.220 | 164.650 | 514.193 | 532.281 | 536.292 |
| generated-wide-16384 | default | Paired Kujo fd | 681.846 | 155.985 | 505.638 | 518.831 | 572.665 |
| generated-wide-16384 | default | Blood bfd | 688.580 | 164.102 | 504.648 | 522.743 | 557.450 |
| generated-wide-16384 | all | kujo find | 692.845 | 157.392 | 513.132 | 528.587 | 578.280 |
| generated-wide-16384 | all | Kujo fd | 677.180 | 154.561 | 505.859 | 524.381 | 674.680 |
| generated-wide-16384 | all | Paired kujo find | 745.360 | 155.910 | 522.442 | 589.437 | 892.229 |
| generated-wide-16384 | all | Paired Kujo fd | 719.105 | 153.721 | 493.175 | 557.913 | 1220.055 |
| generated-wide-16384 | all | Blood bfd | 711.815 | 164.264 | 521.309 | 547.551 | 1134.343 |
| generated-wide-16384 | extension | kujo find | 671.240 | 165.195 | 502.503 | 506.045 | 524.308 |
| generated-wide-16384 | extension | Kujo fd | 672.010 | 162.337 | 502.673 | 510.203 | 536.781 |
| generated-wide-16384 | extension | Paired kujo find | 676.050 | 154.806 | 511.615 | 521.509 | 574.971 |
| generated-wide-16384 | extension | Paired Kujo fd | 677.317 | 158.206 | 501.424 | 519.111 | 536.173 |
| generated-wide-16384 | extension | Blood bfd | 697.906 | 158.864 | 526.453 | 539.042 | 567.579 |
| generated-wide-16384 | traversal-only | kujo find | 663.008 | 157.449 | 505.349 | 514.608 | 524.414 |
| generated-wide-16384 | traversal-only | Kujo fd | 675.194 | 157.170 | 506.403 | 520.894 | 535.032 |
| generated-wide-16384 | traversal-only | Paired kujo find | 677.497 | 163.076 | 509.513 | 516.497 | 522.090 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 669.459 | 161.293 | 493.667 | 511.728 | 524.656 |
| generated-wide-16384 | traversal-only | Blood bfd | 688.027 | 161.404 | 500.140 | 526.623 | 537.154 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.688 | 0.987 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.586 | 0.953 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.773 | 1.081 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.891 | 0.981 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.825 | 1.011 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.644 | 0.408 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.687 | 0.386 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.636 | 0.412 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.633 | 0.416 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.647 | 0.376 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.942 | 1.545 | 3.413 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.709 | 1.487 | 2.710 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.800 | 1.787 | 3.487 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 4.304 | 1.626 | 2.876 |
| source | bfd | cold | 8 | 7 | 30 | 3.654 | 1.546 | 7.776 |
| source | kujo | warm | 8 | 7 | 30 | 2.919 | 0.936 | 7.900 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.548 | 0.895 | 3.786 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.563 | 0.819 | 4.511 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.553 | 0.880 | 3.103 |
| source | bfd | warm | 8 | 7 | 30 | 1.435 | 0.888 | 4.630 |
| wide | kujo | cold | 1 | 0 | 8210 | 819.937 | 158.628 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 858.523 | 150.322 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 822.266 | 152.288 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 902.805 | 147.515 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 837.549 | 150.960 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 174.185 | 87.680 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 175.452 | 87.904 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 167.536 | 84.159 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 175.168 | 90.013 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 176.324 | 88.835 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1062.337 | 263.975 | 5.084 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1044.219 | 271.994 | 6.121 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1049.066 | 285.780 | 5.334 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1066.980 | 262.142 | 5.376 |
| wide | bfd | cold | 8 | 7 | 8198 | 1025.283 | 260.024 | 8.796 |
| wide | kujo | warm | 8 | 7 | 8210 | 496.007 | 246.047 | 4.238 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 489.334 | 244.179 | 4.221 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 487.062 | 242.887 | 4.761 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 489.294 | 243.069 | 4.142 |
| wide | bfd | warm | 8 | 7 | 8198 | 484.570 | 241.053 | 7.186 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.805 | 2.817 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.769 | 3.072 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.987 | 3.015 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.941 | 3.108 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.810 | 2.996 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.641 | 0.730 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.626 | 0.717 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.636 | 0.773 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.623 | 0.778 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.659 | 0.683 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.706 | 3.520 | 2.648 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.619 | 3.456 | 3.179 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 4.250 | 3.727 | 3.432 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.837 | 3.527 | 2.932 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.641 | 3.210 | 5.825 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.509 | 1.159 | 5.129 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.373 | 1.143 | 4.106 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.716 | 1.215 | 3.400 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.616 | 1.187 | 3.900 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.203 | 1.244 | 4.911 |
| generated-default | kujo | cold | 1 | 0 | 314 | 30.434 | 24.355 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 31.583 | 24.893 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 31.650 | 25.529 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 33.739 | 38.224 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 31.559 | 24.951 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 9.177 | 4.365 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.265 | 3.825 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.438 | 3.876 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.132 | 3.711 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 9.956 | 4.460 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 44.536 | 34.467 | 117.898 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 49.420 | 36.827 | 122.645 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 77.305 | 53.266 | 113.927 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 44.810 | 33.937 | 111.787 |
| generated-default | bfd | cold | 8 | 7 | 314 | 42.851 | 34.368 | 109.909 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.846 | 8.003 | 77.048 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 16.829 | 8.089 | 75.995 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.721 | 7.780 | 72.305 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 16.572 | 7.281 | 72.752 |
| generated-default | bfd | warm | 8 | 7 | 314 | 16.210 | 7.195 | 78.470 |
