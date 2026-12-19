Of 24 previous losses, 15 now win. 9 still lose and 44 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.011497 | 0.061141 | 1.306000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.123185 | -0.032378 | 0.899000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -1.165310 | 133.024406 | 129.034047 | 3.193000 | -1 | 0 | -696 |
| Synthetic cold | kujo-source | all | Kujo fd | 1 | -1.915705 | 3.368613 | -2.316552 | 2.083000 | -11 | 0 | -1592 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | -2.484776 | -1.888018 | 6.476000 | -6 | 0 | -1216 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -1.193836 | 0.215713 | 6.392000 | -13 | 0 | -1592 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -1.218616 | 2.519829 | 3.839642 | 2.097000 | -6 | 0 | -1488 |
| Synthetic cold | kujo-source | startup | kujo find | 1 | -1.555610 | 2.867650 | 3.835344 | 1.556000 | -9 | 0 | -1872 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | -197.743728 | -73.356677 | 4.294000 | 2 | -4 | -712 |
| Synthetic cold | kujo-source | all | Kujo fd | 8 | -1.822723 | 19.484086 | 32.101588 | 3.603000 | -16 | -1 | -1544 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | -0.840661 | 88.731107 | 91.128510 | 3.784000 | 2 | -1 | -1368 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | 3.045528 | 3.360402 | 8.092000 | 7 | -3 | -1088 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.226530 | 0.380200 | -3.822868 | 7.878000 | -7 | -3 | -1544 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | -2.090075 | 3.625295 | 5.589562 | 3.206000 | -12 | 0 | -1816 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -2.515478 | 18.279070 | 32.645206 | 24.573000 | -5 | 0 | -1208 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -14.820461 | 116.615144 | -528.252872 | 38.004000 | -5 | -1 | -1232 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -103.371118 | -873.489372 | 37.499000 | -12 | -1 | -1600 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | 191.088307 | -706.732400 | 25.372000 | -14 | 0 | -1872 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | -2.202165 | 19.477581 | 12.450085 | 1.894000 | -7 | 0 | -1504 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | -3.961595 | 1.328988 | 36.017000 | 46 | 4 | -1104 |
| Synthetic cold | generated-30000 | all | Kujo fd | 8 | -1.162686 | 81.465162 | 86.831058 | 35.229000 | 7 | -7 | -1552 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | 51.611388 | 55.604741 | 33.557000 | -3 | 0 | -1080 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | -0.172046 | 38.467348 | 44.153095 | 33.176000 | 5 | -2 | -1544 |
| Synthetic cold | generated-30000 | metadata | kujo find | 8 | -2.391618 | 27.395611 | 2.255351 | 237.799000 | -1 | -23 | -872 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 8 | -1.986142 | 23.726350 | 6.407599 | 238.013000 | -10 | -17 | -1440 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 8 | -2.749690 | 14.870875 | 19.466182 | 46.966000 | 25 | 5 | -1552 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | 116.112031 | 199.997260 | 542.769000 | -91 | -49 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | -76.542020 | 5.368868 | 553.834000 | -84 | -53 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.097798 | -0.019821 | 0.742000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -29.778516 | 312.353769 | -283.336746 | 157.380000 | -7 | 0 | -1304 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | 85.940801 | -324.488113 | 146.424000 | -4 | 0 | -1224 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -6.187464 | 327.680018 | -23.190327 | 148.045000 | -12 | 0 | -1600 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -191.014438 | -78.673910 | 146.428000 | -13 | 1 | -1616 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -31.404893 | 405.995439 | 24.691902 | 581.090000 | 0 | 0 | -992 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -37.202758 | 330.325356 | 228.345355 | 584.242000 | -7 | 0 | -1488 |
| Production cold | linux-6.12 | default | kujo find | 8 | -3.678930 | 67.788772 | 7.968059 | 201.582000 | -53 | -12 | -1328 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | -4.674172 | 74.741254 | 1.788472 | 200.790000 | -54 | -6 | -1816 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -2.842178 | 27.015062 | -13.049313 | 193.079000 | -44 | -8 | -1552 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -1.843498 | 154.697245 | 231.498551 | 185.067000 | -37 | -14 | -1080 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -1.704468 | 107.632068 | 7.198201 | 185.928000 | -42 | -9 | -1544 |
| Production cold | linux-6.12 | metadata | kujo find | 8 | -6.128280 | 91.447274 | 56.656483 | 732.835000 | -41 | -86 | -872 |
| Production cold | linux-6.12 | metadata | Kujo fd | 8 | -4.700935 | 58.719127 | -42.163657 | 735.203000 | -56 | -28 | -1440 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | -455.552110 | -43.564424 | 109.132000 | -6 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | -50.356040 | 226.522968 | 109.549000 | -12 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -35.933268 | 499.061417 | 659.037806 | 107.958000 | -2 | 0 | -1200 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -0.463645 | 175.049499 | 282.799934 | 106.898000 | -12 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -14.089490 | 42.016077 | -104.216020 | 104.886000 | -6 | 0 | -1464 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -20.730551 | 26.592485 | -59.594238 | 104.538000 | -14 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -106.786839 | 800.996092 | 695.019179 | 230.779000 | -4 | 1 | -992 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | -608.654912 | 440.336591 | 122.730000 | -5 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | -348.192640 | 1580.705606 | 122.426000 | -11 | 1 | -1600 |
| Production cold | kubernetes-v1.32.0 | first | Kujo fd | 1 | -1.946218 | 0.677102 | 2.607814 | 1.706000 | -13 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | 9.523789 | 30.288314 | 153.037000 | -23 | -14 | 1624 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | 26.786232 | -1.099717 | 152.548000 | -23 | -17 | 832 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -0.405649 | 5.092320 | 24.227522 | 135.463000 | -45 | -2 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -0.786890 | 47.785424 | 43.441446 | 132.278000 | -22 | -5 | -1376 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | 63.418102 | -31.398272 | 131.076000 | -37 | -5 | -1824 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -1.801721 | 90.568777 | 19.098458 | 150.125000 | -31 | 2 | -1104 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | 15.659519 | -8.889975 | 147.918000 | -36 | -4 | -1552 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -85.471522 | 188.058322 | 229.292617 | 94.605000 | -9 | 0 | -1304 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -0.676855 | -200.097330 | 93.659000 | -17 | 0 | -1792 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -7.595426 | 524.732414 | 639.586953 | 95.541000 | -5 | 0 | -1224 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -3.560507 | 165.634451 | 450.890795 | 94.240000 | -12 | 0 | -1600 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -2.628010 | 687.762997 | 192.452508 | 94.376000 | -2 | 0 | -1184 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.967445 | 247.117034 | -505.282149 | 94.554000 | -11 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -3.692460 | 205.489020 | 480.348849 | 93.369000 | -14 | 0 | -1872 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -5.908641 | 62.117197 | 76.209174 | 116.811000 | -15 | 0 | -1104 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -5.378509 | 9.382124 | -9.362444 | 117.040000 | -23 | -9 | -1080 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 144.870 | 3.193 | 8.324 | 141.505 | 185.709 |
| kujo-source | default | Kujo fd | 11.385 | 2.646 | 7.098 | 8.728 | 11.315 |
| kujo-source | default | Paired kujo find | 15.836 | 3.056 | 8.101 | 12.740 | 28.819 |
| kujo-source | default | Paired Kujo fd | 48.496 | 2.894 | 6.955 | 45.602 | 114.758 |
| kujo-source | default | Blood bfd | 11.845 | 3.080 | 8.685 | 8.913 | 326.049 |
| kujo-source | all | kujo find | 7.621 | 2.164 | 5.441 | 5.462 | 26.007 |
| kujo-source | all | Kujo fd | 13.339 | 2.083 | 4.953 | 11.256 | 28.323 |
| kujo-source | all | Paired kujo find | 8.833 | 2.289 | 5.582 | 6.544 | 60.892 |
| kujo-source | all | Paired Kujo fd | 15.656 | 2.151 | 6.321 | 13.580 | 49.315 |
| kujo-source | all | Blood bfd | 9.971 | 2.443 | 7.176 | 7.319 | 9.814 |
| kujo-source | extension | kujo find | 7.775 | 2.188 | 5.534 | 5.587 | 7.022 |
| kujo-source | extension | Kujo fd | 6.850 | 1.986 | 4.818 | 4.888 | 5.477 |
| kujo-source | extension | Paired kujo find | 8.475 | 2.237 | 5.832 | 6.238 | 6.365 |
| kujo-source | extension | Paired Kujo fd | 7.133 | 2.089 | 4.878 | 5.044 | 5.339 |
| kujo-source | extension | Blood bfd | 26.084 | 2.678 | 7.775 | 23.383 | 194.857 |
| kujo-source | regex | kujo find | 7.491 | 2.113 | 5.215 | 5.470 | 5.492 |
| kujo-source | regex | Kujo fd | 6.469 | 1.887 | 4.506 | 4.613 | 18.474 |
| kujo-source | regex | Paired kujo find | 8.114 | 2.180 | 5.731 | 5.934 | 6.722 |
| kujo-source | regex | Paired Kujo fd | 6.990 | 2.026 | 4.752 | 4.958 | 12.421 |
| kujo-source | regex | Blood bfd | 9.615 | 2.557 | 6.508 | 7.103 | 7.704 |
| kujo-source | metadata | kujo find | 9.292 | 2.961 | 5.964 | 6.490 | 6.560 |
| kujo-source | metadata | Kujo fd | 8.192 | 2.850 | 5.158 | 5.342 | 32.396 |
| kujo-source | metadata | Paired kujo find | 10.964 | 2.992 | 6.725 | 7.972 | 8.583 |
| kujo-source | metadata | Paired Kujo fd | 8.847 | 2.841 | 5.978 | 6.006 | 6.466 |
| kujo-source | metadata | Blood bfd | 10.281 | 3.238 | 5.989 | 7.107 | 7.612 |
| kujo-source | sorted | kujo find | 12.823 | 6.476 | 6.347 | 6.427 | 17.699 |
| kujo-source | sorted | Kujo fd | 14.114 | 6.392 | 6.586 | 7.468 | 16.894 |
| kujo-source | sorted | Paired kujo find | 14.711 | 6.496 | 6.775 | 8.215 | 10.143 |
| kujo-source | sorted | Paired Kujo fd | 13.898 | 6.757 | 6.512 | 7.140 | 8.094 |
| kujo-source | sorted | Blood bfd | 15.307 | 7.016 | 7.587 | 8.291 | 12.862 |
| kujo-source | traversal-only | kujo find | 12.287 | 2.097 | 5.316 | 10.190 | 38.802 |
| kujo-source | traversal-only | Kujo fd | 8.578 | 1.943 | 4.846 | 6.691 | 110.539 |
| kujo-source | traversal-only | Paired kujo find | 8.447 | 2.157 | 5.632 | 6.305 | 10.251 |
| kujo-source | traversal-only | Paired Kujo fd | 7.530 | 2.070 | 4.770 | 5.496 | 9.977 |
| kujo-source | traversal-only | Blood bfd | 9.767 | 2.539 | 6.481 | 7.043 | 7.547 |
| kujo-source | first | kujo find | 6.024 | 1.826 | 3.693 | 4.198 | 5.163 |
| kujo-source | first | Kujo fd | 4.713 | 1.641 | 2.877 | 3.108 | 452.341 |
| kujo-source | first | Paired kujo find | 6.072 | 1.882 | 4.050 | 4.202 | 7.120 |
| kujo-source | first | Paired Kujo fd | 5.992 | 1.778 | 3.401 | 4.300 | 18.489 |
| kujo-source | first | Blood bfd | 7.087 | 2.066 | 4.764 | 5.021 | 8.184 |
| kujo-source | startup | kujo find | 9.404 | 1.556 | 4.133 | 7.848 | 70.108 |
| kujo-source | startup | Kujo fd | 4.441 | 1.457 | 2.564 | 2.984 | 13.843 |
| kujo-source | startup | Paired kujo find | 5.568 | 1.771 | 3.513 | 3.797 | 5.909 |
| kujo-source | startup | Paired Kujo fd | 4.415 | 1.519 | 2.696 | 2.896 | 3.591 |
| kujo-source | startup | Blood bfd | 6.536 | 1.940 | 4.444 | 4.680 | 69.740 |
| generated-30000 | default | kujo find | 52.219 | 11.954 | 34.686 | 40.265 | 221.958 |
| generated-30000 | default | Kujo fd | 55.687 | 11.546 | 32.461 | 43.957 | 46.149 |
| generated-30000 | default | Paired kujo find | 65.840 | 11.775 | 35.793 | 54.145 | 121.810 |
| generated-30000 | default | Paired Kujo fd | 72.902 | 11.665 | 35.496 | 61.399 | 76.722 |
| generated-30000 | default | Blood bfd | 59.977 | 12.223 | 39.039 | 47.754 | 129.615 |
| generated-30000 | all | kujo find | 231.300 | 25.732 | 79.019 | 205.568 | 347.290 |
| generated-30000 | all | Kujo fd | 142.863 | 25.506 | 90.155 | 117.641 | 995.542 |
| generated-30000 | all | Paired kujo find | 179.788 | 25.645 | 143.844 | 154.052 | 178.116 |
| generated-30000 | all | Paired Kujo fd | 156.339 | 25.747 | 90.964 | 130.592 | 176.763 |
| generated-30000 | all | Blood bfd | 240.116 | 27.430 | 101.650 | 212.686 | 774.151 |
| generated-30000 | extension | kujo find | 116.529 | 24.628 | 86.354 | 91.915 | 752.859 |
| generated-30000 | extension | Kujo fd | 105.246 | 24.663 | 79.468 | 81.001 | 167.374 |
| generated-30000 | extension | Paired kujo find | 186.431 | 24.974 | 101.861 | 161.457 | 878.958 |
| generated-30000 | extension | Paired Kujo fd | 126.878 | 24.544 | 82.466 | 102.355 | 191.650 |
| generated-30000 | extension | Blood bfd | 159.081 | 25.929 | 95.298 | 132.823 | 155.730 |
| generated-30000 | regex | kujo find | 173.422 | 24.573 | 75.948 | 148.615 | 159.749 |
| generated-30000 | regex | Kujo fd | 116.234 | 24.476 | 86.343 | 91.758 | 152.503 |
| generated-30000 | regex | Paired kujo find | 140.777 | 24.891 | 99.017 | 115.886 | 215.041 |
| generated-30000 | regex | Paired Kujo fd | 126.154 | 24.691 | 78.095 | 101.442 | 104.149 |
| generated-30000 | regex | Blood bfd | 155.143 | 26.942 | 88.456 | 128.227 | 160.232 |
| generated-30000 | metadata | kujo find | 430.977 | 197.117 | 229.605 | 231.735 | 688.149 |
| generated-30000 | metadata | Kujo fd | 837.984 | 196.043 | 531.926 | 641.941 | 1606.794 |
| generated-30000 | metadata | Paired kujo find | 837.853 | 195.753 | 184.243 | 641.920 | 1281.833 |
| generated-30000 | metadata | Paired Kujo fd | 828.186 | 195.433 | 288.847 | 631.740 | 1498.628 |
| generated-30000 | metadata | Blood bfd | 840.630 | 200.422 | 118.193 | 640.208 | 2173.926 |
| generated-30000 | sorted | kujo find | 406.173 | 38.004 | 197.401 | 368.578 | 989.985 |
| generated-30000 | sorted | Kujo fd | 186.187 | 37.499 | 92.961 | 148.688 | 153.094 |
| generated-30000 | sorted | Paired kujo find | 934.426 | 39.461 | 82.293 | 894.965 | 1256.306 |
| generated-30000 | sorted | Paired Kujo fd | 1059.676 | 39.341 | 425.809 | 1020.345 | 1662.259 |
| generated-30000 | sorted | Blood bfd | 289.558 | 39.115 | 227.331 | 250.630 | 2528.097 |
| generated-30000 | traversal-only | kujo find | 313.767 | 25.058 | 99.083 | 288.709 | 1074.976 |
| generated-30000 | traversal-only | Kujo fd | 682.221 | 25.372 | 96.203 | 656.475 | 1211.958 |
| generated-30000 | traversal-only | Paired kujo find | 679.267 | 25.267 | 496.687 | 654.000 | 2400.162 |
| generated-30000 | traversal-only | Paired Kujo fd | 1388.954 | 25.935 | 85.820 | 1363.019 | 1440.567 |
| generated-30000 | traversal-only | Blood bfd | 491.133 | 27.204 | 80.212 | 463.929 | 536.607 |
| generated-30000 | first | kujo find | 26.616 | 1.894 | 5.446 | 24.441 | 88.265 |
| generated-30000 | first | Kujo fd | 5.427 | 1.607 | 3.416 | 3.803 | 3.961 |
| generated-30000 | first | Paired kujo find | 14.166 | 1.890 | 5.009 | 12.286 | 202.261 |
| generated-30000 | first | Paired Kujo fd | 6.039 | 1.688 | 3.642 | 4.352 | 11.130 |
| generated-30000 | first | Blood bfd | 7.138 | 2.062 | 4.892 | 5.165 | 5.394 |
| generated-30000 | startup | kujo find | 6.389 | 1.568 | 2.824 | 4.821 | 31.330 |
| generated-30000 | startup | Kujo fd | 4.047 | 1.560 | 2.306 | 2.505 | 15.175 |
| generated-30000 | startup | Paired kujo find | 6.101 | 1.695 | 2.820 | 4.469 | 28.705 |
| generated-30000 | startup | Paired Kujo fd | 4.560 | 1.582 | 2.681 | 2.978 | 85.421 |
| generated-30000 | startup | Blood bfd | 299.654 | 2.173 | 4.410 | 297.150 | 354.950 |
| linux-6.12 | default | kujo find | 1930.677 | 157.380 | 1103.148 | 1770.808 | 2750.531 |
| linux-6.12 | default | Kujo fd | 1517.801 | 155.749 | 1052.593 | 1362.052 | 1571.554 |
| linux-6.12 | default | Paired kujo find | 2214.014 | 156.161 | 1342.448 | 2057.853 | 2371.128 |
| linux-6.12 | default | Paired Kujo fd | 1320.917 | 155.157 | 1095.933 | 1165.760 | 2147.546 |
| linux-6.12 | default | Blood bfd | 1618.323 | 158.558 | 1205.287 | 1459.459 | 1705.263 |
| linux-6.12 | all | kujo find | 1372.225 | 146.424 | 908.905 | 1226.044 | 2394.309 |
| linux-6.12 | all | Kujo fd | 1613.965 | 148.045 | 859.292 | 1466.293 | 1886.227 |
| linux-6.12 | all | Paired kujo find | 1696.713 | 148.251 | 835.820 | 1546.459 | 2425.142 |
| linux-6.12 | all | Paired Kujo fd | 1637.155 | 147.397 | 837.583 | 1490.617 | 1801.846 |
| linux-6.12 | all | Blood bfd | 1286.285 | 153.785 | 860.121 | 1133.301 | 1766.869 |
| linux-6.12 | extension | kujo find | 1448.578 | 144.735 | 902.058 | 1300.082 | 1770.778 |
| linux-6.12 | extension | Kujo fd | 1484.642 | 144.689 | 1089.944 | 1340.110 | 2599.488 |
| linux-6.12 | extension | Paired kujo find | 1471.253 | 145.324 | 985.826 | 1326.915 | 1837.419 |
| linux-6.12 | extension | Paired Kujo fd | 1104.984 | 145.397 | 838.258 | 953.535 | 1438.178 |
| linux-6.12 | extension | Blood bfd | 2022.770 | 151.113 | 1350.595 | 1873.129 | 2329.386 |
| linux-6.12 | regex | kujo find | 1311.733 | 146.395 | 780.630 | 1164.493 | 1840.664 |
| linux-6.12 | regex | Kujo fd | 1481.033 | 146.428 | 1097.035 | 1336.420 | 1784.788 |
| linux-6.12 | regex | Paired kujo find | 2043.958 | 149.905 | 997.514 | 1894.053 | 2179.791 |
| linux-6.12 | regex | Paired Kujo fd | 1559.707 | 148.132 | 1278.241 | 1411.575 | 3138.793 |
| linux-6.12 | regex | Blood bfd | 1672.048 | 155.596 | 1370.644 | 1516.543 | 2704.627 |
| linux-6.12 | metadata | kujo find | 2470.931 | 581.090 | 1255.402 | 1888.263 | 2712.247 |
| linux-6.12 | metadata | Kujo fd | 2395.261 | 584.242 | 1373.647 | 1814.685 | 2906.223 |
| linux-6.12 | metadata | Paired kujo find | 2446.239 | 583.404 | 1746.633 | 1856.321 | 3776.727 |
| linux-6.12 | metadata | Paired Kujo fd | 2166.916 | 582.034 | 1217.835 | 1586.967 | 2914.437 |
| linux-6.12 | metadata | Blood bfd | 2064.936 | 598.847 | 960.138 | 1457.624 | 2298.833 |
| linux-6.12 | sorted | kujo find | 1826.122 | 180.930 | 903.746 | 1643.812 | 4027.509 |
| linux-6.12 | sorted | Kujo fd | 1950.347 | 179.102 | 1007.436 | 1771.245 | 2315.454 |
| linux-6.12 | sorted | Paired kujo find | 2081.444 | 177.878 | 1645.734 | 1906.185 | 3017.176 |
| linux-6.12 | sorted | Paired Kujo fd | 1913.319 | 178.861 | 1208.110 | 1733.669 | 2402.079 |
| linux-6.12 | sorted | Blood bfd | 2163.782 | 185.446 | 953.416 | 1978.024 | 2178.575 |
| linux-6.12 | traversal-only | kujo find | 1937.697 | 150.287 | 1425.914 | 1790.983 | 2871.019 |
| linux-6.12 | traversal-only | Kujo fd | 1655.828 | 146.949 | 870.579 | 1507.707 | 2751.743 |
| linux-6.12 | traversal-only | Paired kujo find | 1575.491 | 146.513 | 987.163 | 1428.978 | 2323.218 |
| linux-6.12 | traversal-only | Paired Kujo fd | 2183.407 | 148.984 | 1057.331 | 2034.105 | 3589.264 |
| linux-6.12 | traversal-only | Blood bfd | 2266.839 | 154.771 | 1013.284 | 2113.607 | 3350.305 |
| linux-6.12 | first | kujo find | 6.522 | 2.036 | 4.075 | 4.560 | 106.322 |
| linux-6.12 | first | Kujo fd | 5.587 | 1.745 | 3.332 | 3.955 | 19.735 |
| linux-6.12 | first | Paired kujo find | 6.601 | 2.021 | 4.199 | 4.570 | 6.713 |
| linux-6.12 | first | Paired Kujo fd | 5.877 | 1.836 | 3.347 | 4.041 | 5.032 |
| linux-6.12 | first | Blood bfd | 8.459 | 2.262 | 5.621 | 6.339 | 24.707 |
| linux-6.12 | startup | kujo find | 5.585 | 1.640 | 2.919 | 3.945 | 5.308 |
| linux-6.12 | startup | Kujo fd | 4.317 | 1.541 | 2.568 | 2.797 | 3.898 |
| linux-6.12 | startup | Paired kujo find | 4.836 | 1.754 | 2.882 | 3.127 | 16.754 |
| linux-6.12 | startup | Paired Kujo fd | 4.455 | 1.636 | 2.620 | 2.785 | 3.015 |
| linux-6.12 | startup | Blood bfd | 6.622 | 2.034 | 4.163 | 4.541 | 9.667 |
| kubernetes-v1.32.0 | default | kujo find | 942.096 | 119.190 | 628.291 | 823.501 | 1477.928 |
| kubernetes-v1.32.0 | default | Kujo fd | 912.314 | 119.257 | 753.927 | 793.089 | 965.597 |
| kubernetes-v1.32.0 | default | Paired kujo find | 905.916 | 119.471 | 687.654 | 783.640 | 992.269 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1022.213 | 119.972 | 678.881 | 902.241 | 1230.538 |
| kubernetes-v1.32.0 | default | Blood bfd | 966.149 | 122.931 | 786.840 | 844.069 | 1112.585 |
| kubernetes-v1.32.0 | all | kujo find | 860.055 | 109.132 | 705.186 | 751.539 | 2068.251 |
| kubernetes-v1.32.0 | all | Kujo fd | 1265.251 | 109.549 | 681.141 | 1155.702 | 2603.028 |
| kubernetes-v1.32.0 | all | Paired kujo find | 903.620 | 109.682 | 712.614 | 795.219 | 1063.046 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 1038.728 | 109.958 | 747.134 | 928.770 | 1624.520 |
| kubernetes-v1.32.0 | all | Blood bfd | 1315.607 | 113.432 | 730.238 | 1201.592 | 1452.317 |
| kubernetes-v1.32.0 | extension | kujo find | 1625.422 | 107.958 | 820.411 | 1516.322 | 2046.558 |
| kubernetes-v1.32.0 | extension | Kujo fd | 1301.410 | 106.898 | 789.553 | 1195.335 | 2741.896 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 966.384 | 105.034 | 737.688 | 861.350 | 1894.267 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 1018.610 | 104.720 | 689.385 | 913.991 | 1460.513 |
| kubernetes-v1.32.0 | extension | Blood bfd | 1126.360 | 107.545 | 672.283 | 1018.815 | 1932.391 |
| kubernetes-v1.32.0 | regex | kujo find | 900.188 | 104.886 | 715.738 | 795.345 | 843.227 |
| kubernetes-v1.32.0 | regex | Kujo fd | 884.764 | 104.538 | 620.734 | 780.400 | 976.476 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 1004.404 | 105.939 | 633.896 | 899.261 | 1424.922 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 944.359 | 105.358 | 695.171 | 839.628 | 2520.571 |
| kubernetes-v1.32.0 | regex | Blood bfd | 858.172 | 108.498 | 664.590 | 749.728 | 914.408 |
| kubernetes-v1.32.0 | metadata | kujo find | 2425.530 | 230.779 | 662.426 | 2194.142 | 3001.205 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1294.340 | 230.007 | 678.020 | 1064.333 | 2944.155 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1730.511 | 230.915 | 1279.029 | 1499.596 | 1980.070 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1360.737 | 229.997 | 845.577 | 1130.740 | 1717.240 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1624.534 | 236.475 | 739.153 | 1384.062 | 2607.210 |
| kubernetes-v1.32.0 | sorted | kujo find | 2551.093 | 122.730 | 1063.705 | 2426.495 | 3060.511 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 2811.555 | 122.426 | 2326.431 | 2690.610 | 2769.575 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 2110.757 | 121.398 | 1088.559 | 1988.314 | 2575.509 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1230.850 | 119.934 | 727.340 | 1110.916 | 3639.136 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 3159.748 | 124.661 | 978.399 | 3035.670 | 4148.149 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 2122.614 | 108.827 | 1806.034 | 2013.802 | 4695.219 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 1123.604 | 107.235 | 914.684 | 1014.554 | 3639.590 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 2203.431 | 107.092 | 784.318 | 2095.184 | 2937.755 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 1870.063 | 106.434 | 1148.951 | 1764.098 | 3546.889 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 2315.826 | 112.315 | 1848.520 | 2205.099 | 3834.075 |
| kubernetes-v1.32.0 | first | kujo find | 6.462 | 1.878 | 3.834 | 4.594 | 8.598 |
| kubernetes-v1.32.0 | first | Kujo fd | 8.800 | 1.706 | 3.240 | 6.793 | 21.836 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.092 | 1.944 | 3.997 | 5.101 | 41.225 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.192 | 1.791 | 3.889 | 4.441 | 52.437 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.123 | 2.182 | 5.516 | 5.963 | 8.554 |
| kubernetes-v1.32.0 | startup | kujo find | 5.551 | 1.570 | 2.958 | 3.987 | 7.509 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.426 | 1.517 | 2.603 | 2.951 | 3.204 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 4.970 | 1.686 | 3.009 | 3.242 | 3.896 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 5.644 | 1.636 | 2.662 | 4.033 | 21.399 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.028 | 1.982 | 4.500 | 5.100 | 5.411 |
| generated-wide-16384 | default | kujo find | 1060.051 | 94.605 | 9.973 | 965.446 | 1405.324 |
| generated-wide-16384 | default | Kujo fd | 871.316 | 93.659 | 635.320 | 777.657 | 2425.538 |
| generated-wide-16384 | default | Paired kujo find | 830.758 | 94.392 | 575.481 | 736.987 | 1991.326 |
| generated-wide-16384 | default | Paired Kujo fd | 1071.413 | 94.057 | 616.540 | 977.356 | 1393.790 |
| generated-wide-16384 | default | Blood bfd | 871.993 | 98.107 | 578.979 | 774.403 | 2055.039 |
| generated-wide-16384 | all | kujo find | 1816.188 | 95.541 | 742.272 | 1718.387 | 2906.056 |
| generated-wide-16384 | all | Kujo fd | 1457.090 | 94.240 | 843.031 | 1363.670 | 3953.722 |
| generated-wide-16384 | all | Paired kujo find | 1176.601 | 94.748 | 732.004 | 1080.628 | 1413.404 |
| generated-wide-16384 | all | Paired Kujo fd | 1006.199 | 94.105 | 659.259 | 912.094 | 1569.613 |
| generated-wide-16384 | all | Blood bfd | 1291.456 | 98.133 | 625.266 | 1193.323 | 1813.419 |
| generated-wide-16384 | extension | kujo find | 1478.416 | 94.376 | 562.090 | 1384.040 | 2401.473 |
| generated-wide-16384 | extension | Kujo fd | 1037.770 | 94.554 | 747.959 | 943.216 | 2735.599 |
| generated-wide-16384 | extension | Paired kujo find | 1285.963 | 93.910 | 797.023 | 1192.330 | 1548.988 |
| generated-wide-16384 | extension | Paired Kujo fd | 1543.052 | 94.193 | 1005.986 | 1448.946 | 2256.916 |
| generated-wide-16384 | extension | Blood bfd | 790.653 | 96.130 | 616.111 | 695.162 | 1389.232 |
| generated-wide-16384 | traversal-only | kujo find | 1226.832 | 93.445 | 850.982 | 1133.387 | 1401.026 |
| generated-wide-16384 | traversal-only | Kujo fd | 1440.272 | 93.369 | 616.434 | 1345.983 | 1587.416 |
| generated-wide-16384 | traversal-only | Paired kujo find | 1089.831 | 92.875 | 663.559 | 996.059 | 1725.430 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 959.924 | 93.377 | 661.752 | 866.547 | 1726.826 |
| generated-wide-16384 | traversal-only | Blood bfd | 1234.783 | 97.709 | 668.929 | 1138.379 | 2859.311 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.611 | 0.705 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.359 | 0.629 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.289 | 0.608 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.676 | 0.651 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.543 | 0.606 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.576 | 0.348 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.552 | 0.355 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.551 | 0.325 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.585 | 0.344 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.587 | 0.327 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.064 | 1.009 | 4.736 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 2.984 | 1.052 | 2.655 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.127 | 1.102 | 5.140 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.547 | 1.035 | 2.293 |
| source | bfd | cold | 8 | 7 | 30 | 3.280 | 1.168 | 4.716 |
| source | kujo | warm | 8 | 7 | 30 | 1.198 | 0.636 | 4.417 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.216 | 0.573 | 3.263 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.234 | 0.691 | 5.021 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.162 | 0.675 | 3.317 |
| source | bfd | warm | 8 | 7 | 30 | 1.134 | 0.630 | 3.921 |
| wide | kujo | cold | 1 | 0 | 8210 | 2061.648 | 136.298 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 1794.307 | 118.022 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 1189.648 | 113.861 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 1665.378 | 177.751 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 1173.885 | 114.790 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 140.087 | 69.859 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 141.488 | 70.329 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 145.659 | 72.468 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 140.520 | 70.053 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 142.311 | 71.222 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 3814.151 | 204.194 | 6.838 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1927.037 | 207.523 | 4.057 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1859.266 | 203.773 | 5.661 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1592.868 | 204.789 | 3.692 |
| wide | bfd | cold | 8 | 7 | 8198 | 1632.374 | 195.196 | 5.828 |
| wide | kujo | warm | 8 | 7 | 8210 | 394.296 | 196.386 | 4.860 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 391.394 | 197.393 | 3.523 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 394.330 | 196.330 | 3.548 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 403.916 | 201.569 | 4.519 |
| wide | bfd | warm | 8 | 7 | 8198 | 400.823 | 201.032 | 5.573 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.386 | 2.241 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.261 | 2.157 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.487 | 2.177 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.345 | 2.298 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.648 | 2.359 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.531 | 0.614 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.527 | 0.598 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.551 | 0.613 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.537 | 0.656 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.665 | 0.667 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.166 | 2.526 | 4.426 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.060 | 2.480 | 2.734 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.039 | 2.607 | 4.330 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 19.817 | 2.500 | 111.907 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.073 | 2.654 | 5.261 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.164 | 0.971 | 4.600 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.281 | 0.951 | 3.210 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.068 | 0.933 | 4.449 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.327 | 1.053 | 5.143 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.164 | 0.920 | 4.258 |
| generated-default | kujo | cold | 1 | 0 | 314 | 30.323 | 22.424 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 30.728 | 17.752 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 30.194 | 16.506 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 30.162 | 29.889 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 45.799 | 17.884 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 6.785 | 3.168 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 7.361 | 3.472 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 7.127 | 3.266 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 12.934 | 6.767 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 6.721 | 2.977 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 85.869 | 71.422 | 160.255 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 54.773 | 33.714 | 113.372 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 55.680 | 36.984 | 139.306 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 75.653 | 35.467 | 256.033 |
| generated-default | bfd | cold | 8 | 7 | 314 | 60.574 | 42.804 | 116.934 |
| generated-default | kujo | warm | 8 | 7 | 314 | 13.283 | 6.431 | 61.171 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.353 | 6.253 | 65.846 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.834 | 6.546 | 57.170 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 13.932 | 6.780 | 64.809 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.757 | 6.677 | 56.881 |
