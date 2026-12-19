Of 27 previous losses, 21 now win. 6 still lose and 27 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | kujo find | 1 | 0.015852 | -0.070837 | 0.001724 | 0.716000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.178993 | -0.725184 | 0.286603 | 3.205000 | -4 | 0 | -944 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.021021 | -2.147297 | 0.226732 | 6.790000 | -11 | 0 | -1816 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.444748 | -0.888236 | -49.768819 | 4.580000 | -20 | 1 | -960 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.054786 | -0.186942 | 0.276052 | 8.423000 | -24 | -5 | -1768 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.266510 | -0.158129 | -1.910992 | 3.931000 | 0 | -2 | -768 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.282329 | -51.418159 | 1.682751 | 12.565000 | -5 | 0 | -952 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -1.880062 | 0.564714 | 10.951074 | 25.145000 | -9 | 0 | -1568 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | -1.825274 | 3.034737 | -4.922925 | 195.945000 | -5 | 0 | -1288 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -1.211932 | 0.473075 | 7.269116 | 24.756000 | -3 | 0 | -848 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.501371 | -0.625551 | -6.954621 | 17.584000 | 20 | -4 | -976 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.278634 | 0.462359 | -0.531056 | 35.207000 | 73 | 7 | -1088 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.260588 | -4.282346 | -0.520831 | 34.070000 | 70 | 6 | -776 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 0.202015 | -20.250876 | 3.249528 | 542.703000 | -87 | -17 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 1 | -0.047650 | 0.034041 | 0.200572 | 0.802000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.741678 | 3.650383 | 0.024107 | 56.326000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.629903 | 3.866339 | -0.142575 | 56.554000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.871696 | -2.459898 | -0.525333 | 64.292000 | -46 | -3 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -5.456428 | 160.986869 | 217.655173 | 156.308000 | -10 | -1 | -1544 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.877154 | -78.212689 | 19.419189 | 156.448000 | -15 | -1 | -2024 |
| Production cold | linux-6.12 | all | kujo find | 1 | 3.293697 | -63.299329 | 11.684713 | 147.701000 | -10 | 0 | -1568 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 3.216668 | -45.752673 | 7.015392 | 148.368000 | -10 | 0 | -1824 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -1.787259 | 22.538798 | 24.125381 | 146.743000 | -8 | 0 | -1288 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -7.476833 | 8.917248 | -40.838095 | 146.881000 | -12 | 0 | -1568 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -11.651589 | 128.940371 | 66.253660 | 583.688000 | -8 | 0 | -1288 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -15.015362 | 24.331266 | -62.770018 | 581.902000 | -13 | -1 | -1544 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 1.727104 | -125.688169 | -103.232740 | 174.034000 | -11 | 0 | -1568 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -5.397852 | 238.408571 | 234.679926 | 147.596000 | -4 | 0 | -848 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -6.616843 | 308.722177 | 289.064686 | 145.615000 | -8 | 0 | -1176 |
| Production cold | linux-6.12 | all | kujo find | 8 | -0.585490 | 18.045757 | 25.641554 | 192.689000 | -33 | -5 | -1352 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.135545 | -19.123959 | -15.207334 | 187.071000 | -46 | -14 | -1088 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -1.535701 | 23.091303 | 23.177470 | 187.151000 | -45 | -11 | -1792 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -0.847531 | 15.752575 | -2.832801 | 187.677000 | -45 | 0 | -776 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -0.703903 | 21.700093 | 42.987568 | 188.431000 | -51 | -6 | -1128 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | -1.932445 | 41.025064 | 117.113935 | 108.689000 | -6 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.708425 | 47.579780 | 82.304204 | 107.778000 | -10 | 0 | -1824 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 1.928244 | -32.858375 | -93.877668 | 108.381000 | -9 | 0 | -1456 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.226545 | 68.371450 | 47.880347 | 233.942000 | -3 | 0 | -1288 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -6.230652 | 28.992118 | -53.352347 | 233.689000 | -8 | 0 | -1544 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 6.153514 | 91.769537 | 127.634543 | 107.820000 | -1 | 0 | -848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 3.632279 | 45.944534 | 35.815447 | 106.733000 | -5 | 0 | -1176 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -0.455351 | 70.593938 | 17.552942 | 165.602000 | -23 | -4 | 1384 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -1.145818 | 45.580905 | 33.162165 | 165.964000 | -39 | 0 | 472 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -2.344432 | 29.917694 | 54.926762 | 136.803000 | -31 | 3 | -1368 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | -3.396902 | 73.478792 | 11.695176 | 134.799000 | -43 | -4 | -1792 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 6.471078 | 197.648684 | 257.478723 | 96.214000 | -12 | 0 | -1544 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 0.799775 | -69.589788 | 14.240989 | 95.749000 | -17 | 0 | -2024 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 9.942311 | -79.347785 | -213.944518 | 94.828000 | -7 | 0 | -1568 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.833713 | 3.239019 | -116.343865 | 94.645000 | -11 | 0 | -1824 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 0.339569 | -143.667934 | -33.140278 | 94.748000 | -4 | 0 | -1288 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.398973 | -110.801267 | -53.797084 | 93.344000 | -6 | 0 | -1176 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -5.894423 | 27.883053 | 20.637742 | 119.723000 | -28 | -7 | -1776 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -5.737827 | 14.115497 | 3.014203 | 119.923000 | -23 | -10 | -1520 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -5.368812 | 1.875993 | -12.333770 | 117.385000 | -24 | -8 | -1128 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 13.568 | 3.205 | 10.260 | 10.363 | 10.505 |
| kujo-source | default | Kujo fd | 12.073 | 2.941 | 8.882 | 9.132 | 9.179 |
| kujo-source | default | Paired kujo find | 13.282 | 3.152 | 9.835 | 10.047 | 10.130 |
| kujo-source | default | Paired Kujo fd | 11.562 | 3.025 | 8.476 | 8.510 | 9.147 |
| kujo-source | default | Blood bfd | 14.294 | 3.300 | 10.801 | 10.960 | 10.994 |
| kujo-source | all | kujo find | 9.754 | 2.390 | 7.273 | 7.364 | 7.826 |
| kujo-source | all | Kujo fd | 8.705 | 2.253 | 6.373 | 6.383 | 6.748 |
| kujo-source | all | Paired kujo find | 9.701 | 2.441 | 7.207 | 7.236 | 7.557 |
| kujo-source | all | Paired Kujo fd | 7.979 | 2.185 | 5.625 | 5.638 | 5.794 |
| kujo-source | all | Blood bfd | 12.429 | 2.670 | 9.102 | 9.777 | 14.257 |
| kujo-source | extension | kujo find | 10.432 | 2.450 | 7.841 | 7.982 | 24.050 |
| kujo-source | extension | Kujo fd | 8.866 | 2.215 | 6.402 | 6.651 | 8.137 |
| kujo-source | extension | Paired kujo find | 10.346 | 2.516 | 7.739 | 7.830 | 20.999 |
| kujo-source | extension | Paired Kujo fd | 8.978 | 2.205 | 6.322 | 6.769 | 6.952 |
| kujo-source | extension | Blood bfd | 11.196 | 2.646 | 8.476 | 8.483 | 9.896 |
| kujo-source | regex | kujo find | 9.988 | 2.293 | 7.414 | 7.720 | 17.458 |
| kujo-source | regex | Kujo fd | 8.363 | 2.148 | 6.087 | 6.161 | 6.570 |
| kujo-source | regex | Paired kujo find | 9.817 | 2.389 | 6.943 | 7.354 | 8.339 |
| kujo-source | regex | Paired Kujo fd | 8.042 | 2.055 | 5.791 | 6.012 | 6.566 |
| kujo-source | regex | Blood bfd | 11.774 | 2.864 | 8.823 | 9.032 | 10.001 |
| kujo-source | metadata | kujo find | 11.020 | 3.237 | 7.719 | 7.769 | 8.033 |
| kujo-source | metadata | Kujo fd | 9.737 | 3.147 | 6.386 | 6.590 | 7.139 |
| kujo-source | metadata | Paired kujo find | 12.310 | 3.171 | 7.267 | 9.167 | 9.380 |
| kujo-source | metadata | Paired Kujo fd | 9.433 | 3.010 | 6.239 | 6.423 | 6.587 |
| kujo-source | metadata | Blood bfd | 12.468 | 3.496 | 8.972 | 8.986 | 9.010 |
| kujo-source | sorted | kujo find | 15.495 | 6.615 | 8.543 | 8.677 | 9.833 |
| kujo-source | sorted | Kujo fd | 15.691 | 6.790 | 8.742 | 8.901 | 35.369 |
| kujo-source | sorted | Paired kujo find | 15.511 | 6.793 | 8.424 | 8.821 | 9.400 |
| kujo-source | sorted | Paired Kujo fd | 15.464 | 6.532 | 8.645 | 8.797 | 9.039 |
| kujo-source | sorted | Blood bfd | 17.838 | 6.958 | 9.922 | 10.872 | 10.955 |
| kujo-source | traversal-only | kujo find | 10.931 | 2.464 | 8.275 | 8.467 | 9.303 |
| kujo-source | traversal-only | Kujo fd | 9.514 | 2.351 | 6.977 | 7.163 | 7.382 |
| kujo-source | traversal-only | Paired kujo find | 11.378 | 2.464 | 7.999 | 8.815 | 9.097 |
| kujo-source | traversal-only | Paired Kujo fd | 9.791 | 2.356 | 6.866 | 7.435 | 10.215 |
| kujo-source | traversal-only | Blood bfd | 11.696 | 2.826 | 8.677 | 8.893 | 9.079 |
| kujo-source | first | kujo find | 7.277 | 1.969 | 5.204 | 5.309 | 10.490 |
| kujo-source | first | Kujo fd | 6.164 | 1.774 | 4.236 | 4.382 | 4.393 |
| kujo-source | first | Paired kujo find | 7.075 | 1.906 | 5.046 | 5.123 | 5.981 |
| kujo-source | first | Paired Kujo fd | 5.682 | 1.774 | 3.824 | 3.921 | 4.134 |
| kujo-source | first | Blood bfd | 9.276 | 2.334 | 6.852 | 6.852 | 7.756 |
| kujo-source | startup | kujo find | 5.756 | 1.631 | 4.006 | 4.125 | 4.179 |
| kujo-source | startup | Kujo fd | 4.878 | 1.675 | 3.185 | 3.282 | 9.352 |
| kujo-source | startup | Paired kujo find | 5.449 | 1.676 | 3.720 | 3.769 | 23.413 |
| kujo-source | startup | Paired Kujo fd | 4.690 | 1.569 | 3.040 | 3.145 | 3.183 |
| kujo-source | startup | Blood bfd | 8.032 | 2.005 | 5.964 | 6.020 | 6.959 |
| generated-30000 | default | kujo find | 52.230 | 12.565 | 37.278 | 40.073 | 48.923 |
| generated-30000 | default | Kujo fd | 48.377 | 11.831 | 36.377 | 36.490 | 38.541 |
| generated-30000 | default | Paired kujo find | 50.547 | 12.043 | 38.226 | 38.251 | 47.896 |
| generated-30000 | default | Paired Kujo fd | 59.739 | 12.307 | 36.249 | 47.432 | 107.430 |
| generated-30000 | default | Blood bfd | 103.648 | 12.814 | 42.460 | 90.589 | 138.600 |
| generated-30000 | all | kujo find | 108.416 | 25.810 | 78.298 | 82.529 | 98.195 |
| generated-30000 | all | Kujo fd | 107.203 | 25.867 | 77.596 | 81.391 | 85.102 |
| generated-30000 | all | Paired kujo find | 108.163 | 25.861 | 77.178 | 82.302 | 86.569 |
| generated-30000 | all | Paired Kujo fd | 110.123 | 25.692 | 75.650 | 84.431 | 90.942 |
| generated-30000 | all | Blood bfd | 132.789 | 27.456 | 84.704 | 105.321 | 177.068 |
| generated-30000 | extension | kujo find | 113.640 | 25.160 | 85.930 | 88.560 | 93.857 |
| generated-30000 | extension | Kujo fd | 115.861 | 25.145 | 78.754 | 90.733 | 92.966 |
| generated-30000 | extension | Paired kujo find | 129.148 | 25.330 | 88.945 | 103.519 | 108.543 |
| generated-30000 | extension | Paired Kujo fd | 104.910 | 25.456 | 79.239 | 79.454 | 81.498 |
| generated-30000 | extension | Blood bfd | 115.296 | 26.198 | 84.433 | 88.786 | 93.708 |
| generated-30000 | regex | kujo find | 112.372 | 25.166 | 81.768 | 87.330 | 113.460 |
| generated-30000 | regex | Kujo fd | 110.268 | 24.980 | 80.326 | 85.100 | 86.378 |
| generated-30000 | regex | Paired kujo find | 110.863 | 25.315 | 78.101 | 85.382 | 90.525 |
| generated-30000 | regex | Paired Kujo fd | 120.601 | 25.105 | 91.769 | 95.712 | 99.643 |
| generated-30000 | regex | Blood bfd | 116.185 | 27.411 | 83.394 | 88.787 | 90.716 |
| generated-30000 | metadata | kujo find | 290.376 | 195.945 | 87.719 | 95.548 | 96.499 |
| generated-30000 | metadata | Kujo fd | 285.353 | 195.722 | 82.191 | 89.631 | 95.827 |
| generated-30000 | metadata | Paired kujo find | 295.299 | 196.426 | 84.653 | 98.643 | 220.046 |
| generated-30000 | metadata | Paired Kujo fd | 309.410 | 195.542 | 83.160 | 113.868 | 162.488 |
| generated-30000 | metadata | Blood bfd | 287.342 | 200.182 | 83.935 | 87.526 | 131.357 |
| generated-30000 | sorted | kujo find | 120.458 | 37.726 | 79.832 | 82.732 | 96.754 |
| generated-30000 | sorted | Kujo fd | 113.662 | 37.229 | 75.767 | 76.433 | 91.399 |
| generated-30000 | sorted | Paired kujo find | 122.882 | 38.388 | 81.619 | 84.281 | 84.690 |
| generated-30000 | sorted | Paired Kujo fd | 117.760 | 37.325 | 77.376 | 80.435 | 99.020 |
| generated-30000 | sorted | Blood bfd | 122.521 | 39.215 | 78.968 | 83.642 | 93.429 |
| generated-30000 | traversal-only | kujo find | 110.144 | 24.756 | 79.638 | 85.730 | 91.953 |
| generated-30000 | traversal-only | Kujo fd | 99.842 | 24.161 | 74.949 | 75.802 | 80.489 |
| generated-30000 | traversal-only | Paired kujo find | 102.875 | 24.722 | 76.797 | 78.192 | 80.188 |
| generated-30000 | traversal-only | Paired Kujo fd | 105.120 | 24.560 | 76.540 | 80.383 | 82.267 |
| generated-30000 | traversal-only | Blood bfd | 109.671 | 26.552 | 80.089 | 83.119 | 87.087 |
| generated-30000 | first | kujo find | 7.120 | 1.800 | 5.224 | 5.330 | 5.663 |
| generated-30000 | first | Kujo fd | 5.896 | 1.723 | 3.994 | 4.081 | 4.438 |
| generated-30000 | first | Paired kujo find | 7.483 | 1.874 | 5.537 | 5.609 | 5.679 |
| generated-30000 | first | Paired Kujo fd | 5.642 | 1.710 | 3.904 | 3.977 | 4.552 |
| generated-30000 | first | Blood bfd | 9.879 | 2.190 | 7.059 | 7.689 | 9.860 |
| generated-30000 | startup | kujo find | 6.250 | 1.715 | 4.212 | 4.535 | 4.931 |
| generated-30000 | startup | Kujo fd | 4.800 | 1.588 | 3.143 | 3.212 | 3.481 |
| generated-30000 | startup | Paired kujo find | 5.697 | 1.662 | 3.763 | 4.098 | 4.131 |
| generated-30000 | startup | Paired Kujo fd | 4.681 | 1.581 | 3.049 | 3.100 | 3.284 |
| generated-30000 | startup | Blood bfd | 8.596 | 2.084 | 6.246 | 6.654 | 8.047 |
| linux-6.12 | default | kujo find | 1210.500 | 156.308 | 815.566 | 1052.945 | 1292.060 |
| linux-6.12 | default | Kujo fd | 971.301 | 156.448 | 768.875 | 817.250 | 1059.388 |
| linux-6.12 | default | Paired kujo find | 992.845 | 155.758 | 728.378 | 838.027 | 1069.937 |
| linux-6.12 | default | Paired Kujo fd | 951.881 | 155.237 | 751.094 | 798.090 | 1142.283 |
| linux-6.12 | default | Blood bfd | 1049.513 | 158.579 | 763.026 | 890.310 | 964.389 |
| linux-6.12 | all | kujo find | 910.822 | 147.701 | 729.760 | 761.891 | 831.832 |
| linux-6.12 | all | Kujo fd | 928.369 | 148.368 | 754.805 | 778.850 | 1258.802 |
| linux-6.12 | all | Paired kujo find | 899.138 | 148.492 | 729.541 | 751.788 | 1020.619 |
| linux-6.12 | all | Paired Kujo fd | 921.354 | 147.977 | 723.852 | 773.677 | 816.923 |
| linux-6.12 | all | Blood bfd | 974.122 | 154.630 | 747.614 | 819.492 | 910.923 |
| linux-6.12 | extension | kujo find | 914.626 | 146.743 | 737.977 | 767.909 | 1070.485 |
| linux-6.12 | extension | Kujo fd | 901.004 | 146.881 | 713.393 | 755.809 | 1024.016 |
| linux-6.12 | extension | Paired kujo find | 890.500 | 146.893 | 728.499 | 743.607 | 1043.189 |
| linux-6.12 | extension | Paired Kujo fd | 941.842 | 147.045 | 789.266 | 793.969 | 984.641 |
| linux-6.12 | extension | Blood bfd | 892.087 | 150.575 | 725.359 | 741.512 | 760.366 |
| linux-6.12 | regex | kujo find | 923.886 | 145.664 | 715.583 | 777.882 | 965.645 |
| linux-6.12 | regex | Kujo fd | 923.040 | 146.130 | 727.304 | 778.494 | 868.410 |
| linux-6.12 | regex | Paired kujo find | 920.532 | 146.126 | 759.181 | 774.406 | 893.990 |
| linux-6.12 | regex | Paired Kujo fd | 913.274 | 146.834 | 735.233 | 767.229 | 921.820 |
| linux-6.12 | regex | Blood bfd | 944.203 | 153.831 | 717.270 | 791.894 | 950.430 |
| linux-6.12 | metadata | kujo find | 1565.407 | 583.688 | 861.227 | 976.411 | 1038.358 |
| linux-6.12 | metadata | Kujo fd | 1460.798 | 581.902 | 797.321 | 876.718 | 1317.790 |
| linux-6.12 | metadata | Paired kujo find | 1499.153 | 583.697 | 781.381 | 913.273 | 1471.957 |
| linux-6.12 | metadata | Paired Kujo fd | 1523.568 | 582.791 | 779.793 | 938.315 | 1096.720 |
| linux-6.12 | metadata | Blood bfd | 1436.467 | 599.086 | 763.586 | 835.052 | 1188.829 |
| linux-6.12 | sorted | kujo find | 984.772 | 174.034 | 732.445 | 810.738 | 1004.950 |
| linux-6.12 | sorted | Kujo fd | 1000.620 | 172.915 | 762.930 | 825.380 | 1146.428 |
| linux-6.12 | sorted | Paired kujo find | 1088.005 | 174.107 | 784.427 | 914.156 | 1190.034 |
| linux-6.12 | sorted | Paired Kujo fd | 1236.984 | 174.823 | 784.867 | 1059.914 | 1173.446 |
| linux-6.12 | sorted | Blood bfd | 1110.460 | 181.102 | 756.367 | 923.156 | 1229.196 |
| linux-6.12 | traversal-only | kujo find | 1201.305 | 147.596 | 827.905 | 1054.530 | 1328.824 |
| linux-6.12 | traversal-only | Kujo fd | 1271.619 | 145.615 | 776.740 | 1124.260 | 1341.014 |
| linux-6.12 | traversal-only | Paired kujo find | 966.625 | 145.795 | 747.286 | 820.178 | 1077.625 |
| linux-6.12 | traversal-only | Paired Kujo fd | 982.554 | 145.016 | 778.045 | 837.851 | 993.148 |
| linux-6.12 | traversal-only | Blood bfd | 962.897 | 152.068 | 726.394 | 810.967 | 1163.248 |
| linux-6.12 | first | kujo find | 7.577 | 1.877 | 5.409 | 5.700 | 6.922 |
| linux-6.12 | first | Kujo fd | 5.971 | 1.662 | 4.269 | 4.279 | 4.462 |
| linux-6.12 | first | Paired kujo find | 7.270 | 1.903 | 5.246 | 5.367 | 5.675 |
| linux-6.12 | first | Paired Kujo fd | 5.784 | 1.692 | 3.808 | 4.092 | 15.536 |
| linux-6.12 | first | Blood bfd | 9.347 | 2.188 | 6.989 | 7.104 | 7.320 |
| linux-6.12 | startup | kujo find | 5.730 | 1.682 | 3.915 | 4.093 | 6.070 |
| linux-6.12 | startup | Kujo fd | 4.722 | 1.534 | 3.079 | 3.188 | 3.339 |
| linux-6.12 | startup | Paired kujo find | 5.070 | 1.666 | 3.313 | 3.434 | 15.665 |
| linux-6.12 | startup | Paired Kujo fd | 4.759 | 1.546 | 3.066 | 3.200 | 3.270 |
| linux-6.12 | startup | Blood bfd | 8.276 | 1.955 | 5.937 | 6.344 | 6.944 |
| kubernetes-v1.32.0 | default | kujo find | 846.391 | 128.438 | 672.437 | 717.988 | 846.406 |
| kubernetes-v1.32.0 | default | Kujo fd | 850.156 | 128.428 | 666.325 | 722.835 | 847.136 |
| kubernetes-v1.32.0 | default | Paired kujo find | 923.246 | 129.994 | 657.736 | 794.228 | 1064.048 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 839.725 | 128.426 | 658.037 | 711.623 | 1101.443 |
| kubernetes-v1.32.0 | default | Blood bfd | 930.126 | 123.885 | 711.777 | 808.131 | 927.732 |
| kubernetes-v1.32.0 | all | kujo find | 898.717 | 108.689 | 640.595 | 788.800 | 1081.053 |
| kubernetes-v1.32.0 | all | Kujo fd | 905.272 | 107.778 | 665.596 | 796.343 | 957.120 |
| kubernetes-v1.32.0 | all | Paired kujo find | 781.603 | 108.874 | 659.660 | 673.993 | 1590.613 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 822.967 | 107.893 | 640.951 | 715.329 | 2265.845 |
| kubernetes-v1.32.0 | all | Blood bfd | 857.692 | 110.105 | 645.468 | 747.587 | 834.833 |
| kubernetes-v1.32.0 | extension | kujo find | 860.511 | 108.733 | 655.214 | 753.738 | 1027.747 |
| kubernetes-v1.32.0 | extension | Kujo fd | 782.185 | 107.629 | 656.644 | 674.573 | 1117.890 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 827.581 | 106.764 | 649.836 | 721.182 | 949.599 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 773.599 | 106.647 | 633.922 | 667.089 | 880.764 |
| kubernetes-v1.32.0 | extension | Blood bfd | 989.199 | 108.876 | 704.199 | 880.232 | 1376.547 |
| kubernetes-v1.32.0 | regex | kujo find | 832.556 | 108.381 | 664.348 | 724.033 | 1375.523 |
| kubernetes-v1.32.0 | regex | Kujo fd | 800.850 | 107.988 | 638.723 | 693.190 | 1215.068 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 926.434 | 107.247 | 632.530 | 818.231 | 1377.218 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 953.226 | 107.023 | 656.776 | 845.349 | 942.025 |
| kubernetes-v1.32.0 | regex | Blood bfd | 865.415 | 111.465 | 645.478 | 753.440 | 851.414 |
| kubernetes-v1.32.0 | metadata | kujo find | 1036.826 | 233.942 | 743.147 | 805.092 | 962.794 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 997.447 | 233.689 | 699.943 | 763.631 | 987.139 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 988.946 | 232.845 | 667.592 | 756.101 | 925.380 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1050.799 | 232.258 | 766.103 | 819.798 | 962.305 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 968.455 | 238.841 | 668.105 | 728.699 | 1138.424 |
| kubernetes-v1.32.0 | sorted | kujo find | 840.244 | 120.644 | 637.331 | 720.853 | 1012.570 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 869.773 | 120.492 | 713.585 | 750.511 | 947.785 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 992.456 | 120.899 | 687.102 | 868.531 | 1825.666 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1226.551 | 120.780 | 670.066 | 1104.821 | 1315.914 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 889.307 | 123.294 | 700.581 | 767.145 | 1114.964 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 936.998 | 107.820 | 704.620 | 827.772 | 1264.630 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 891.173 | 106.733 | 699.257 | 784.440 | 1595.997 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 809.363 | 107.019 | 640.283 | 700.795 | 875.847 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 855.358 | 106.811 | 666.994 | 745.887 | 1098.285 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 845.228 | 110.009 | 655.809 | 733.519 | 1634.480 |
| kubernetes-v1.32.0 | first | kujo find | 7.706 | 2.033 | 5.551 | 5.673 | 6.804 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.618 | 1.895 | 4.183 | 4.723 | 21.988 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.770 | 2.034 | 5.239 | 5.657 | 8.132 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.229 | 1.913 | 4.001 | 4.406 | 19.528 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.852 | 2.333 | 6.998 | 7.467 | 8.014 |
| kubernetes-v1.32.0 | startup | kujo find | 6.023 | 1.730 | 4.042 | 4.299 | 4.527 |
| kubernetes-v1.32.0 | startup | Kujo fd | 5.097 | 1.645 | 3.366 | 3.402 | 3.687 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.690 | 1.725 | 3.777 | 3.964 | 18.149 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.100 | 1.639 | 3.333 | 5.522 | 28.686 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.467 | 2.133 | 6.023 | 6.452 | 32.435 |
| generated-wide-16384 | default | kujo find | 942.332 | 96.214 | 6.552 | 845.033 | 1077.037 |
| generated-wide-16384 | default | Kujo fd | 675.094 | 95.749 | 537.027 | 579.404 | 1322.755 |
| generated-wide-16384 | default | Paired kujo find | 684.854 | 95.399 | 528.401 | 588.953 | 738.886 |
| generated-wide-16384 | default | Paired Kujo fd | 660.853 | 94.782 | 555.717 | 566.071 | 634.905 |
| generated-wide-16384 | default | Blood bfd | 744.684 | 99.297 | 515.067 | 645.105 | 829.563 |
| generated-wide-16384 | all | kujo find | 604.671 | 94.828 | 502.714 | 509.693 | 698.899 |
| generated-wide-16384 | all | Kujo fd | 687.258 | 94.645 | 524.735 | 592.775 | 838.176 |
| generated-wide-16384 | all | Paired kujo find | 818.616 | 95.117 | 595.031 | 723.528 | 803.360 |
| generated-wide-16384 | all | Paired Kujo fd | 803.602 | 94.973 | 566.325 | 709.094 | 906.113 |
| generated-wide-16384 | all | Blood bfd | 684.019 | 97.413 | 534.676 | 587.045 | 872.777 |
| generated-wide-16384 | extension | kujo find | 703.640 | 94.748 | 515.378 | 608.892 | 679.530 |
| generated-wide-16384 | extension | Kujo fd | 800.093 | 95.133 | 562.877 | 704.960 | 909.226 |
| generated-wide-16384 | extension | Paired kujo find | 736.780 | 95.098 | 525.106 | 641.090 | 843.118 |
| generated-wide-16384 | extension | Paired Kujo fd | 822.149 | 96.538 | 607.239 | 727.079 | 862.610 |
| generated-wide-16384 | extension | Blood bfd | 847.308 | 99.140 | 619.880 | 748.838 | 1110.637 |
| generated-wide-16384 | traversal-only | kujo find | 613.919 | 94.091 | 505.859 | 519.821 | 1465.922 |
| generated-wide-16384 | traversal-only | Kujo fd | 610.285 | 93.344 | 490.374 | 516.324 | 755.488 |
| generated-wide-16384 | traversal-only | Paired kujo find | 776.527 | 94.653 | 591.609 | 681.233 | 2193.329 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 664.082 | 93.626 | 502.342 | 570.456 | 1510.796 |
| generated-wide-16384 | traversal-only | Blood bfd | 721.087 | 96.810 | 502.805 | 623.628 | 839.847 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.744 | 0.851 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.491 | 0.842 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.007 | 0.878 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.534 | 0.885 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.630 | 0.964 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.556 | 0.344 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.556 | 0.368 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.705 | 0.419 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.557 | 0.352 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.573 | 0.324 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.004 | 1.494 | 2.485 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.244 | 1.420 | 2.304 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.143 | 1.381 | 2.078 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.415 | 1.247 | 2.115 |
| source | bfd | cold | 8 | 7 | 30 | 3.223 | 1.798 | 5.386 |
| source | kujo | warm | 8 | 7 | 30 | 1.240 | 0.624 | 3.789 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.120 | 0.687 | 2.981 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.133 | 0.685 | 3.253 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.200 | 0.705 | 2.563 |
| source | bfd | warm | 8 | 7 | 30 | 1.151 | 0.704 | 4.314 |
| wide | kujo | cold | 1 | 0 | 8210 | 748.254 | 125.324 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 841.455 | 123.622 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 892.006 | 130.048 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 702.533 | 119.811 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 849.669 | 125.323 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 153.307 | 76.048 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 152.079 | 75.418 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 153.844 | 76.311 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 162.611 | 80.461 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 148.302 | 73.703 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1074.005 | 208.102 | 4.382 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 866.217 | 202.765 | 3.460 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 899.583 | 201.982 | 15.103 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 941.937 | 202.567 | 4.940 |
| wide | bfd | cold | 8 | 7 | 8198 | 1030.119 | 203.190 | 7.994 |
| wide | kujo | warm | 8 | 7 | 8210 | 400.429 | 199.374 | 3.562 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 405.084 | 201.363 | 3.338 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 396.007 | 197.172 | 4.753 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 400.433 | 199.479 | 4.112 |
| wide | bfd | warm | 8 | 7 | 8198 | 411.110 | 203.780 | 6.818 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.819 | 2.707 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.898 | 2.710 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.780 | 2.513 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.946 | 2.887 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 8.809 | 4.993 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.570 | 0.676 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.584 | 0.616 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.545 | 0.643 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.684 | 0.746 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.690 | 0.687 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.486 | 3.238 | 3.445 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.319 | 3.269 | 2.754 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.355 | 3.013 | 2.394 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.383 | 3.057 | 3.113 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.882 | 5.010 | 8.731 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.191 | 0.962 | 3.015 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.121 | 0.988 | 3.853 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.115 | 0.947 | 3.739 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.175 | 0.950 | 3.474 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.121 | 1.018 | 3.977 |
| generated-default | kujo | cold | 1 | 0 | 314 | 35.893 | 23.098 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 27.107 | 21.585 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 27.082 | 21.299 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 33.208 | 23.883 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 25.722 | 21.835 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 7.039 | 3.288 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 7.163 | 3.372 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 6.874 | 3.201 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.625 | 4.508 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 6.996 | 3.206 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 35.337 | 28.253 | 100.326 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 46.537 | 35.083 | 104.325 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 48.647 | 32.678 | 96.573 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 51.443 | 29.976 | 189.350 |
| generated-default | bfd | cold | 8 | 7 | 314 | 48.955 | 30.221 | 85.046 |
| generated-default | kujo | warm | 8 | 7 | 314 | 13.614 | 6.720 | 61.120 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.647 | 6.509 | 65.875 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.506 | 6.193 | 63.209 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 13.738 | 6.565 | 59.985 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.659 | 6.217 | 63.450 |
