Of 29 previous losses, 21 now win. 8 still lose and 35 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.006841 | 0.056606 | 0.032399 | 1.126000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.022000 | -0.097518 | 0.014552 | 2.914000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.042500 | -0.110347 | 0.016325 | 2.881000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.015125 | -0.034042 | 0.000110 | 0.628000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | extension | kujo find | 1 | -0.626094 | 0.157598 | -0.012208 | 11.700000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | extension | Kujo fd | 1 | -0.609508 | 0.095905 | 0.001994 | 11.643000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.568648 | -0.872534 | -0.014863 | 4.895000 | -15 | 0 | -1840 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.056081 | -0.291141 | -0.172462 | 2.771000 | -12 | -2 | -1112 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.009829 | 0.127903 | -0.023731 | 6.000000 | -9 | -2 | -1368 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.360112 | 0.427931 | 0.068177 | 2.722000 | -1 | -1 | -584 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.226070 | -2.267965 | -0.982563 | 9.657000 | -5 | 0 | -984 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.534573 | 2.936556 | 0.580247 | 12.852000 | 10 | -3 | -1008 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | -1.770953 | 2.050147 | -0.591803 | 12.626000 | 6 | -4 | -1496 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.079181 | 0.488449 | 0.794549 | 26.358000 | 61 | 7 | -1112 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.863664 | -1.561611 | 0.079437 | 26.215000 | 51 | 4 | -592 |
| Million entries warm | generated-1000000 | default | kujo find | 1 | -6.195300 | 70.235621 | -49.278354 | 77.817000 | -1 | 2 | 0 |
| Million entries warm | generated-1000000 | default | Kujo fd | 1 | -7.188045 | 113.104204 | 67.103077 | 78.786000 | -1 | 0 | 0 |
| Million entries warm | generated-1000000 | extension | kujo find | 1 | -19.160918 | 5.960452 | 21.464568 | 343.951000 | 2 | 1 | 0 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 5.251013 | -12.139888 | 4.793130 | 463.965000 | -93 | -19 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 5.039045 | -11.351727 | 5.286245 | 463.686000 | -99 | -26 | 0 |
| Production warm | linux-6.12 | default | kujo find | 1 | -2.159386 | 0.162370 | -0.255396 | 54.740000 | 1 | 0 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | 0.118708 | -1.971208 | -0.015975 | 49.484000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 1 | -0.037907 | 6.470064 | 0.996926 | 0.631000 | 1 | 0 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 1 | -0.049337 | 0.043797 | 0.107337 | 0.627000 | 1 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -3.639711 | 0.496209 | -0.460987 | 40.204000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -4.106399 | 0.713528 | -0.088934 | 40.386000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 1 | -1.142305 | 0.210578 | 0.073170 | 33.279000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.427819 | 0.363670 | 0.204670 | 33.411000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | kujo find | 1 | -1.071187 | 0.303779 | 0.070456 | 31.855000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -0.824444 | 0.706247 | 0.497151 | 32.266000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 9.923195 | -6.272271 | -1.080423 | 128.711000 | -17 | 0 | -2040 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.349713 | -3.521970 | 3.485592 | 123.960000 | -15 | 0 | -1848 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 25.168547 | -3.618976 | -0.353290 | 121.224000 | -2 | 0 | -1208 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 8.396076 | -6.550605 | -0.791486 | 119.620000 | -3 | 0 | -1472 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.819544 | -6.913312 | 3.138212 | 119.283000 | -12 | 0 | -1864 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 10.332249 | -7.972532 | 5.832278 | 526.451000 | -5 | 0 | -1208 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 0.554505 | -0.980296 | 2.824716 | 141.879000 | -5 | 0 | -1488 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 11.576497 | -6.680881 | -5.468284 | 140.785000 | -15 | 0 | -1848 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 3.361906 | 3.268320 | 9.529510 | 122.276000 | -8 | 0 | -1072 |
| Production cold | linux-6.12 | default | kujo find | 8 | -5.649981 | 3.645942 | 1.934562 | 151.467000 | -47 | -15 | -1600 |
| Production cold | linux-6.12 | all | kujo find | 8 | -2.465735 | 0.838235 | 6.639264 | 146.137000 | -38 | -6 | -1376 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -3.140736 | 1.042954 | 9.982365 | 147.023000 | -43 | -7 | -1800 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -2.497258 | 5.626717 | 4.312552 | 143.095000 | -37 | -1 | -1392 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -3.706750 | 2.284831 | 1.074924 | 143.630000 | -42 | -10 | -1816 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -4.015665 | 0.102714 | 2.575518 | 166.079000 | -68 | -6 | -1800 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -2.233038 | 3.355158 | 3.226033 | 142.855000 | -32 | -1 | -592 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -10.799774 | 5.633841 | -0.213047 | 96.643000 | 8 | 0 | 1368 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -1.836810 | 3.942991 | 1.951410 | 98.157000 | -1 | 0 | 600 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 5.095188 | -1.348901 | 1.165835 | 87.888000 | -8 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 19.261131 | 5.590774 | 8.746806 | 88.949000 | -4 | 0 | -1208 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.247229 | -5.319871 | -0.499305 | 96.989000 | -15 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 3.574320 | -1.739963 | -3.190651 | 88.277000 | -2 | 0 | -688 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.348473 | 3.910517 | -0.021033 | 117.402000 | -23 | -2 | 1344 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.356177 | 0.498603 | -2.640194 | 116.694000 | -44 | -4 | 576 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -3.031120 | 1.579576 | 0.658287 | 103.024000 | -44 | 0 | -1800 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -2.359857 | 1.684872 | -0.618658 | 99.456000 | -28 | -1 | -1544 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.049426 | 1.702424 | -16.173912 | 101.266000 | -20 | -1 | -1392 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | -2.631420 | 14.478312 | -1.628251 | 101.213000 | -42 | 1 | -1816 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -1.313923 | 8.336468 | 0.855618 | 239.664000 | -36 | -18 | -1096 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -1.574676 | 3.648052 | 2.672679 | 114.285000 | -33 | 0 | -1376 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -1.764738 | 2.297910 | -0.810622 | 103.392000 | -37 | -4 | -1024 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -6.092750 | 13.366151 | 3.609757 | 89.423000 | -33 | -1 | -1800 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -5.453054 | 0.326980 | -10.816669 | 89.520000 | -24 | -4 | -1112 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -6.489938 | 31.398426 | -0.284479 | 89.857000 | -34 | -2 | -1544 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 12.285 | 2.540 | 9.634 | 9.702 | 9.745 |
| kujo-source | default | Kujo fd | 10.363 | 2.225 | 8.037 | 8.216 | 8.561 |
| kujo-source | default | Paired kujo find | 12.078 | 2.321 | 9.726 | 9.766 | 10.172 |
| kujo-source | default | Paired Kujo fd | 10.630 | 2.218 | 8.396 | 8.412 | 8.620 |
| kujo-source | default | Blood bfd | 12.930 | 2.483 | 10.200 | 10.497 | 10.625 |
| kujo-source | all | kujo find | 8.865 | 1.734 | 7.047 | 7.131 | 7.823 |
| kujo-source | all | Kujo fd | 7.376 | 1.589 | 5.710 | 5.789 | 6.027 |
| kujo-source | all | Paired kujo find | 9.012 | 1.721 | 7.251 | 7.300 | 7.372 |
| kujo-source | all | Paired Kujo fd | 7.534 | 1.587 | 5.865 | 5.973 | 5.976 |
| kujo-source | all | Blood bfd | 10.217 | 1.975 | 8.142 | 8.242 | 8.250 |
| kujo-source | extension | kujo find | 9.284 | 1.799 | 7.435 | 7.485 | 7.487 |
| kujo-source | extension | Kujo fd | 7.506 | 1.656 | 5.796 | 5.847 | 5.919 |
| kujo-source | extension | Paired kujo find | 9.559 | 1.794 | 7.684 | 7.765 | 7.886 |
| kujo-source | extension | Paired Kujo fd | 7.782 | 1.637 | 6.094 | 6.145 | 6.230 |
| kujo-source | extension | Blood bfd | 10.071 | 1.949 | 8.116 | 8.142 | 8.197 |
| kujo-source | regex | kujo find | 8.911 | 1.748 | 7.159 | 7.171 | 7.189 |
| kujo-source | regex | Kujo fd | 7.204 | 1.558 | 5.596 | 5.628 | 5.783 |
| kujo-source | regex | Paired kujo find | 9.226 | 1.725 | 7.336 | 7.470 | 7.505 |
| kujo-source | regex | Paired Kujo fd | 7.427 | 1.557 | 5.835 | 5.882 | 6.278 |
| kujo-source | regex | Blood bfd | 10.385 | 2.145 | 8.211 | 8.278 | 8.320 |
| kujo-source | metadata | kujo find | 9.697 | 2.401 | 7.213 | 7.313 | 7.355 |
| kujo-source | metadata | Kujo fd | 8.247 | 2.343 | 5.890 | 5.904 | 5.925 |
| kujo-source | metadata | Paired kujo find | 9.937 | 2.374 | 7.447 | 7.512 | 8.594 |
| kujo-source | metadata | Paired Kujo fd | 8.460 | 2.250 | 6.169 | 6.199 | 6.224 |
| kujo-source | metadata | Blood bfd | 10.503 | 2.704 | 7.789 | 7.923 | 7.931 |
| kujo-source | sorted | kujo find | 14.652 | 5.022 | 9.621 | 9.628 | 9.860 |
| kujo-source | sorted | Kujo fd | 14.661 | 4.895 | 9.657 | 9.735 | 10.186 |
| kujo-source | sorted | Paired kujo find | 14.716 | 5.015 | 9.478 | 9.701 | 9.789 |
| kujo-source | sorted | Paired Kujo fd | 14.675 | 4.944 | 9.709 | 9.740 | 9.818 |
| kujo-source | sorted | Blood bfd | 15.533 | 5.320 | 10.129 | 10.161 | 10.422 |
| kujo-source | traversal-only | kujo find | 10.057 | 1.803 | 8.197 | 8.289 | 8.321 |
| kujo-source | traversal-only | Kujo fd | 8.441 | 1.698 | 6.555 | 6.743 | 6.867 |
| kujo-source | traversal-only | Paired kujo find | 10.065 | 1.831 | 8.180 | 8.245 | 8.358 |
| kujo-source | traversal-only | Paired Kujo fd | 8.593 | 1.692 | 6.887 | 6.915 | 6.944 |
| kujo-source | traversal-only | Blood bfd | 10.423 | 2.115 | 8.201 | 8.308 | 8.697 |
| kujo-source | first | kujo find | 6.700 | 1.431 | 5.122 | 5.269 | 6.091 |
| kujo-source | first | Kujo fd | 5.305 | 1.347 | 3.908 | 3.958 | 4.079 |
| kujo-source | first | Paired kujo find | 6.784 | 1.434 | 5.316 | 5.364 | 5.414 |
| kujo-source | first | Paired Kujo fd | 5.538 | 1.333 | 3.888 | 4.175 | 4.210 |
| kujo-source | first | Blood bfd | 8.192 | 1.746 | 6.446 | 6.447 | 6.543 |
| kujo-source | startup | kujo find | 4.866 | 1.221 | 3.621 | 3.659 | 3.729 |
| kujo-source | startup | Kujo fd | 4.457 | 1.179 | 3.200 | 3.278 | 3.345 |
| kujo-source | startup | Paired kujo find | 4.839 | 1.210 | 3.591 | 3.630 | 3.741 |
| kujo-source | startup | Paired Kujo fd | 4.627 | 1.190 | 3.336 | 3.437 | 3.485 |
| kujo-source | startup | Blood bfd | 6.936 | 1.523 | 5.384 | 5.398 | 5.512 |
| generated-30000 | default | kujo find | 47.361 | 9.657 | 37.010 | 37.662 | 38.555 |
| generated-30000 | default | Kujo fd | 46.040 | 9.571 | 35.925 | 36.469 | 36.950 |
| generated-30000 | default | Paired kujo find | 48.344 | 9.673 | 38.042 | 38.469 | 38.812 |
| generated-30000 | default | Paired Kujo fd | 46.737 | 9.483 | 36.769 | 37.147 | 37.263 |
| generated-30000 | default | Blood bfd | 49.629 | 9.928 | 39.011 | 39.687 | 39.701 |
| generated-30000 | all | kujo find | 99.826 | 21.364 | 77.584 | 78.470 | 79.267 |
| generated-30000 | all | Kujo fd | 98.187 | 21.421 | 76.380 | 76.743 | 76.894 |
| generated-30000 | all | Paired kujo find | 99.433 | 21.355 | 77.744 | 78.570 | 79.024 |
| generated-30000 | all | Paired Kujo fd | 98.455 | 21.021 | 77.221 | 77.434 | 79.282 |
| generated-30000 | all | Blood bfd | 103.060 | 22.113 | 80.100 | 80.700 | 81.745 |
| generated-30000 | extension | kujo find | 100.626 | 21.022 | 78.120 | 79.604 | 81.175 |
| generated-30000 | extension | Kujo fd | 97.787 | 21.072 | 76.715 | 76.931 | 78.432 |
| generated-30000 | extension | Paired kujo find | 99.977 | 21.169 | 78.685 | 79.310 | 81.557 |
| generated-30000 | extension | Paired Kujo fd | 98.987 | 21.186 | 77.685 | 77.849 | 79.523 |
| generated-30000 | extension | Blood bfd | 100.938 | 21.549 | 79.221 | 79.326 | 79.927 |
| generated-30000 | regex | kujo find | 100.558 | 21.162 | 79.308 | 79.343 | 79.557 |
| generated-30000 | regex | Kujo fd | 98.917 | 21.006 | 76.935 | 77.670 | 77.937 |
| generated-30000 | regex | Paired kujo find | 99.583 | 20.985 | 77.914 | 78.125 | 78.871 |
| generated-30000 | regex | Paired Kujo fd | 97.786 | 20.605 | 77.181 | 77.284 | 78.093 |
| generated-30000 | regex | Blood bfd | 103.667 | 22.384 | 79.080 | 81.283 | 81.342 |
| generated-30000 | metadata | kujo find | 260.588 | 180.426 | 79.587 | 80.064 | 80.162 |
| generated-30000 | metadata | Kujo fd | 259.502 | 179.874 | 79.166 | 79.523 | 80.216 |
| generated-30000 | metadata | Paired kujo find | 260.559 | 180.714 | 79.680 | 79.825 | 81.987 |
| generated-30000 | metadata | Paired Kujo fd | 260.132 | 179.675 | 79.197 | 79.993 | 80.457 |
| generated-30000 | metadata | Blood bfd | 262.900 | 180.969 | 79.947 | 80.976 | 81.931 |
| generated-30000 | sorted | kujo find | 111.820 | 30.592 | 80.288 | 82.114 | 83.100 |
| generated-30000 | sorted | Kujo fd | 110.610 | 29.937 | 79.613 | 80.579 | 82.215 |
| generated-30000 | sorted | Paired kujo find | 111.790 | 30.139 | 80.541 | 81.535 | 82.037 |
| generated-30000 | sorted | Paired Kujo fd | 110.337 | 29.907 | 80.148 | 80.382 | 82.317 |
| generated-30000 | sorted | Blood bfd | 114.098 | 31.131 | 82.678 | 82.797 | 84.501 |
| generated-30000 | traversal-only | kujo find | 103.638 | 20.969 | 81.589 | 82.669 | 83.316 |
| generated-30000 | traversal-only | Kujo fd | 101.244 | 20.649 | 79.895 | 80.527 | 83.221 |
| generated-30000 | traversal-only | Paired kujo find | 102.356 | 21.086 | 80.609 | 81.080 | 82.262 |
| generated-30000 | traversal-only | Paired Kujo fd | 101.811 | 20.686 | 78.509 | 81.125 | 81.267 |
| generated-30000 | traversal-only | Blood bfd | 104.424 | 21.875 | 82.248 | 82.408 | 82.553 |
| generated-30000 | first | kujo find | 6.600 | 1.446 | 5.079 | 5.154 | 5.368 |
| generated-30000 | first | Kujo fd | 5.180 | 1.297 | 3.823 | 3.883 | 3.887 |
| generated-30000 | first | Paired kujo find | 6.708 | 1.430 | 5.167 | 5.278 | 5.316 |
| generated-30000 | first | Paired Kujo fd | 5.296 | 1.272 | 3.997 | 4.034 | 4.067 |
| generated-30000 | first | Blood bfd | 8.238 | 1.695 | 6.495 | 6.587 | 6.644 |
| generated-30000 | startup | kujo find | 4.899 | 1.234 | 3.523 | 3.668 | 3.723 |
| generated-30000 | startup | Kujo fd | 4.329 | 1.164 | 3.163 | 3.173 | 3.404 |
| generated-30000 | startup | Paired kujo find | 4.950 | 1.217 | 3.650 | 3.702 | 3.752 |
| generated-30000 | startup | Paired Kujo fd | 4.517 | 1.160 | 3.292 | 3.353 | 3.443 |
| generated-30000 | startup | Blood bfd | 6.897 | 1.495 | 5.372 | 5.399 | 5.402 |
| linux-6.12 | default | kujo find | 863.143 | 129.449 | 727.937 | 734.135 | 738.147 |
| linux-6.12 | default | Kujo fd | 861.178 | 128.711 | 724.537 | 731.994 | 736.053 |
| linux-6.12 | default | Paired kujo find | 867.172 | 129.266 | 732.589 | 737.795 | 740.121 |
| linux-6.12 | default | Paired Kujo fd | 862.258 | 128.774 | 732.008 | 732.922 | 742.363 |
| linux-6.12 | default | Blood bfd | 867.450 | 130.506 | 734.432 | 736.892 | 746.214 |
| linux-6.12 | all | kujo find | 856.325 | 123.324 | 724.732 | 733.001 | 734.123 |
| linux-6.12 | all | Kujo fd | 856.208 | 123.960 | 725.501 | 731.757 | 748.439 |
| linux-6.12 | all | Paired kujo find | 860.909 | 122.671 | 724.963 | 739.375 | 747.961 |
| linux-6.12 | all | Paired Kujo fd | 852.722 | 122.308 | 722.470 | 732.922 | 736.607 |
| linux-6.12 | all | Blood bfd | 859.730 | 126.986 | 721.784 | 733.535 | 778.962 |
| linux-6.12 | extension | kujo find | 847.984 | 121.224 | 724.976 | 726.760 | 731.208 |
| linux-6.12 | extension | Kujo fd | 846.349 | 119.640 | 725.265 | 726.151 | 726.709 |
| linux-6.12 | extension | Paired kujo find | 848.337 | 120.989 | 726.678 | 727.348 | 729.460 |
| linux-6.12 | extension | Paired Kujo fd | 846.771 | 120.440 | 719.968 | 728.204 | 729.234 |
| linux-6.12 | extension | Blood bfd | 851.603 | 122.541 | 725.443 | 728.724 | 734.836 |
| linux-6.12 | regex | kujo find | 845.237 | 119.620 | 725.505 | 725.899 | 728.232 |
| linux-6.12 | regex | Kujo fd | 844.875 | 119.283 | 724.676 | 725.409 | 728.645 |
| linux-6.12 | regex | Paired kujo find | 846.029 | 117.738 | 725.024 | 727.785 | 729.865 |
| linux-6.12 | regex | Paired Kujo fd | 841.736 | 117.392 | 723.415 | 724.351 | 725.474 |
| linux-6.12 | regex | Blood bfd | 851.788 | 124.499 | 723.364 | 726.801 | 731.410 |
| linux-6.12 | metadata | kujo find | 1266.900 | 526.451 | 727.789 | 734.356 | 742.982 |
| linux-6.12 | metadata | Kujo fd | 1268.232 | 535.755 | 725.704 | 732.406 | 757.956 |
| linux-6.12 | metadata | Paired kujo find | 1261.067 | 533.503 | 727.435 | 727.751 | 728.912 |
| linux-6.12 | metadata | Paired Kujo fd | 1255.694 | 529.494 | 726.200 | 728.420 | 731.101 |
| linux-6.12 | metadata | Blood bfd | 1274.872 | 538.721 | 728.234 | 736.151 | 740.972 |
| linux-6.12 | sorted | kujo find | 869.825 | 141.879 | 726.411 | 727.479 | 739.289 |
| linux-6.12 | sorted | Kujo fd | 864.125 | 140.785 | 719.819 | 723.515 | 775.122 |
| linux-6.12 | sorted | Paired kujo find | 867.001 | 141.508 | 721.292 | 725.910 | 798.995 |
| linux-6.12 | sorted | Paired Kujo fd | 869.593 | 140.989 | 720.485 | 730.055 | 755.432 |
| linux-6.12 | sorted | Blood bfd | 870.806 | 144.194 | 725.317 | 726.533 | 778.669 |
| linux-6.12 | traversal-only | kujo find | 851.258 | 122.693 | 724.197 | 728.565 | 745.862 |
| linux-6.12 | traversal-only | Kujo fd | 857.679 | 122.276 | 725.010 | 734.710 | 747.577 |
| linux-6.12 | traversal-only | Paired kujo find | 851.726 | 120.997 | 725.213 | 730.729 | 787.214 |
| linux-6.12 | traversal-only | Paired Kujo fd | 848.149 | 121.390 | 721.833 | 727.565 | 755.718 |
| linux-6.12 | traversal-only | Blood bfd | 854.410 | 125.216 | 722.965 | 729.896 | 765.938 |
| linux-6.12 | first | kujo find | 6.716 | 1.461 | 5.160 | 5.224 | 5.318 |
| linux-6.12 | first | Kujo fd | 5.351 | 1.353 | 3.925 | 3.966 | 4.026 |
| linux-6.12 | first | Paired kujo find | 6.906 | 1.470 | 5.322 | 5.413 | 5.464 |
| linux-6.12 | first | Paired Kujo fd | 5.531 | 1.357 | 4.126 | 4.174 | 4.241 |
| linux-6.12 | first | Blood bfd | 8.394 | 1.762 | 6.561 | 6.632 | 6.742 |
| linux-6.12 | startup | kujo find | 4.920 | 1.247 | 3.616 | 3.673 | 3.689 |
| linux-6.12 | startup | Kujo fd | 4.485 | 1.219 | 3.216 | 3.244 | 3.391 |
| linux-6.12 | startup | Paired kujo find | 4.927 | 1.243 | 3.632 | 3.643 | 3.724 |
| linux-6.12 | startup | Paired Kujo fd | 4.655 | 1.174 | 3.413 | 3.465 | 3.531 |
| linux-6.12 | startup | Blood bfd | 7.079 | 1.560 | 5.481 | 5.502 | 5.673 |
| kubernetes-v1.32.0 | default | kujo find | 745.598 | 96.643 | 646.495 | 648.966 | 650.173 |
| kubernetes-v1.32.0 | default | Kujo fd | 743.907 | 98.157 | 644.541 | 646.119 | 651.860 |
| kubernetes-v1.32.0 | default | Paired kujo find | 745.811 | 98.535 | 640.865 | 648.684 | 649.199 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 741.955 | 97.694 | 642.008 | 644.412 | 650.102 |
| kubernetes-v1.32.0 | default | Blood bfd | 739.964 | 95.949 | 642.023 | 644.855 | 646.903 |
| kubernetes-v1.32.0 | all | kujo find | 733.136 | 87.888 | 637.959 | 645.248 | 646.231 |
| kubernetes-v1.32.0 | all | Kujo fd | 728.855 | 87.035 | 638.777 | 642.373 | 645.590 |
| kubernetes-v1.32.0 | all | Paired kujo find | 731.970 | 87.743 | 639.293 | 643.239 | 652.837 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 729.808 | 88.184 | 640.569 | 641.806 | 695.587 |
| kubernetes-v1.32.0 | all | Blood bfd | 734.485 | 88.790 | 640.597 | 647.386 | 648.338 |
| kubernetes-v1.32.0 | extension | kujo find | 739.395 | 88.949 | 646.097 | 650.446 | 660.762 |
| kubernetes-v1.32.0 | extension | Kujo fd | 732.852 | 88.590 | 640.448 | 644.374 | 650.606 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 730.649 | 88.797 | 640.549 | 641.852 | 644.103 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 729.551 | 88.635 | 640.471 | 640.853 | 644.266 |
| kubernetes-v1.32.0 | extension | Blood bfd | 733.805 | 88.120 | 642.876 | 645.488 | 658.034 |
| kubernetes-v1.32.0 | regex | kujo find | 724.254 | 87.647 | 636.056 | 637.238 | 640.839 |
| kubernetes-v1.32.0 | regex | Kujo fd | 723.657 | 87.301 | 633.554 | 635.084 | 637.800 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 725.997 | 88.668 | 637.067 | 639.244 | 646.758 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 727.709 | 88.354 | 634.094 | 639.940 | 640.871 |
| kubernetes-v1.32.0 | regex | Blood bfd | 730.506 | 89.364 | 635.141 | 641.142 | 648.684 |
| kubernetes-v1.32.0 | metadata | kujo find | 834.328 | 199.364 | 630.663 | 634.426 | 642.961 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 833.233 | 201.310 | 630.185 | 631.759 | 638.185 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 837.478 | 201.200 | 631.154 | 634.526 | 644.126 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 841.981 | 207.079 | 629.075 | 636.646 | 652.896 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 839.506 | 202.592 | 633.218 | 635.529 | 644.676 |
| kubernetes-v1.32.0 | sorted | kujo find | 736.970 | 99.095 | 636.995 | 638.722 | 639.474 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 733.248 | 96.989 | 635.309 | 636.583 | 638.150 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 734.284 | 96.337 | 636.686 | 637.487 | 639.783 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 733.747 | 97.227 | 635.494 | 637.140 | 639.260 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 738.568 | 98.099 | 639.452 | 639.933 | 645.038 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 725.797 | 88.277 | 636.622 | 637.275 | 639.835 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 723.510 | 87.872 | 633.989 | 636.414 | 637.997 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 728.987 | 88.665 | 638.995 | 640.074 | 645.294 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 724.910 | 88.118 | 634.649 | 636.792 | 646.081 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 727.537 | 89.214 | 638.323 | 638.835 | 639.763 |
| kubernetes-v1.32.0 | first | kujo find | 6.845 | 1.497 | 5.219 | 5.325 | 5.509 |
| kubernetes-v1.32.0 | first | Kujo fd | 5.485 | 1.423 | 4.025 | 4.097 | 4.218 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.079 | 1.519 | 5.465 | 5.562 | 5.576 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.743 | 1.412 | 4.279 | 4.317 | 4.408 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.538 | 1.783 | 6.596 | 6.715 | 6.935 |
| kubernetes-v1.32.0 | startup | kujo find | 5.239 | 1.330 | 3.765 | 3.905 | 4.010 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.753 | 1.277 | 3.346 | 3.485 | 3.652 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.085 | 1.310 | 3.722 | 3.792 | 3.940 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 4.938 | 1.282 | 3.576 | 3.662 | 3.701 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.248 | 1.643 | 5.592 | 5.619 | 5.696 |
| generated-wide-16384 | default | kujo find | 565.510 | 77.067 | 6.046 | 487.492 | 488.896 |
| generated-wide-16384 | default | Kujo fd | 563.068 | 77.195 | 484.536 | 485.873 | 487.079 |
| generated-wide-16384 | default | Paired kujo find | 566.207 | 77.372 | 486.390 | 486.770 | 489.991 |
| generated-wide-16384 | default | Paired Kujo fd | 563.983 | 77.096 | 486.113 | 487.173 | 488.635 |
| generated-wide-16384 | default | Blood bfd | 569.245 | 79.592 | 487.697 | 488.543 | 493.675 |
| generated-wide-16384 | all | kujo find | 564.775 | 77.207 | 485.860 | 487.568 | 490.181 |
| generated-wide-16384 | all | Kujo fd | 565.032 | 77.521 | 485.613 | 486.810 | 495.627 |
| generated-wide-16384 | all | Paired kujo find | 564.391 | 77.444 | 486.947 | 487.486 | 491.432 |
| generated-wide-16384 | all | Paired Kujo fd | 563.737 | 77.492 | 484.125 | 486.096 | 493.231 |
| generated-wide-16384 | all | Blood bfd | 569.892 | 79.985 | 488.042 | 489.811 | 498.283 |
| generated-wide-16384 | extension | kujo find | 565.703 | 77.222 | 485.484 | 488.713 | 490.122 |
| generated-wide-16384 | extension | Kujo fd | 562.465 | 76.396 | 482.423 | 485.738 | 487.363 |
| generated-wide-16384 | extension | Paired kujo find | 564.424 | 76.711 | 485.389 | 488.932 | 489.373 |
| generated-wide-16384 | extension | Paired Kujo fd | 562.404 | 76.553 | 483.371 | 486.686 | 487.138 |
| generated-wide-16384 | extension | Blood bfd | 566.723 | 78.654 | 484.192 | 487.611 | 491.020 |
| generated-wide-16384 | traversal-only | kujo find | 566.410 | 76.154 | 487.699 | 490.322 | 492.258 |
| generated-wide-16384 | traversal-only | Kujo fd | 564.570 | 76.288 | 486.649 | 488.861 | 491.073 |
| generated-wide-16384 | traversal-only | Paired kujo find | 567.200 | 76.209 | 488.860 | 491.100 | 492.239 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 566.216 | 75.679 | 487.850 | 490.361 | 497.107 |
| generated-wide-16384 | traversal-only | Blood bfd | 566.937 | 78.052 | 486.268 | 488.885 | 492.210 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.451 | 0.573 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.355 | 0.560 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.349 | 0.569 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.349 | 0.587 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.422 | 0.586 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.472 | 0.286 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.483 | 0.288 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.470 | 0.286 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.471 | 0.291 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.478 | 0.288 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 2.764 | 0.884 | 1.832 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 2.768 | 0.824 | 1.744 |
| source | kujo-fd | cold | 8 | 7 | 30 | 2.934 | 0.846 | 1.635 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.820 | 0.873 | 1.984 |
| source | bfd | cold | 8 | 7 | 30 | 2.665 | 0.960 | 5.075 |
| source | kujo | warm | 8 | 7 | 30 | 0.929 | 0.496 | 2.788 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.917 | 0.495 | 3.206 |
| source | kujo-fd | warm | 8 | 7 | 30 | 2.310 | 1.271 | 2.702 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.912 | 0.550 | 2.561 |
| source | bfd | warm | 8 | 7 | 30 | 0.856 | 0.527 | 4.001 |
| wide | kujo | cold | 1 | 0 | 8210 | 636.712 | 104.129 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 625.692 | 101.196 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 644.109 | 103.558 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 619.604 | 101.005 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 624.241 | 102.213 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 122.201 | 61.076 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 126.469 | 63.506 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 120.841 | 60.202 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 120.259 | 60.081 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 122.164 | 61.019 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 745.583 | 149.731 | 3.237 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 747.842 | 152.839 | 3.966 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 747.352 | 151.297 | 3.581 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 734.936 | 156.097 | 3.214 |
| wide | bfd | cold | 8 | 7 | 8198 | 725.712 | 150.308 | 5.723 |
| wide | kujo | warm | 8 | 7 | 8210 | 311.293 | 155.356 | 3.756 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 317.952 | 158.249 | 3.170 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 316.931 | 158.066 | 3.147 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 308.599 | 154.153 | 2.262 |
| wide | bfd | warm | 8 | 7 | 8198 | 312.499 | 155.755 | 4.729 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.326 | 2.390 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.306 | 2.052 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.478 | 2.201 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.426 | 2.091 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.342 | 2.095 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.472 | 0.537 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.482 | 0.543 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.484 | 0.540 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.552 | 0.602 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.499 | 0.507 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 2.808 | 2.720 | 1.905 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 2.803 | 2.436 | 1.533 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 2.735 | 2.376 | 1.998 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.715 | 2.443 | 2.331 |
| source-default | bfd | cold | 8 | 7 | 30 | 2.683 | 2.505 | 5.506 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.923 | 0.801 | 2.767 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.897 | 0.799 | 2.854 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.949 | 0.761 | 2.401 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.912 | 0.774 | 2.580 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.959 | 0.767 | 3.330 |
| generated-default | kujo | cold | 1 | 0 | 314 | 27.433 | 21.263 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 24.770 | 20.630 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 24.651 | 21.803 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 24.616 | 20.866 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 24.364 | 21.512 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 6.454 | 3.040 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 6.612 | 3.094 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 6.614 | 3.099 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 6.502 | 3.007 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 6.595 | 2.900 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 37.313 | 50.757 | 76.672 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 30.590 | 25.016 | 85.425 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 29.587 | 25.759 | 78.809 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 52.297 | 33.461 | 75.515 |
| generated-default | bfd | cold | 8 | 7 | 314 | 42.447 | 39.205 | 79.222 |
| generated-default | kujo | warm | 8 | 7 | 314 | 10.714 | 5.105 | 56.235 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 11.134 | 5.319 | 57.345 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 11.012 | 5.121 | 53.142 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 11.067 | 5.308 | 56.783 |
| generated-default | bfd | warm | 8 | 7 | 314 | 10.814 | 4.776 | 43.355 |
