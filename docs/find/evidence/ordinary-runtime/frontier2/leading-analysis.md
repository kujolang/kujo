Of 27 previous losses, 23 now win. 4 still lose and 20 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.022898 | 0.048574 | 0.047228 | 1.227000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | -0.021549 | 0.020381 | -0.021815 | 3.235000 | 0 | 1 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 1 | 0.015852 | -0.008952 | 0.048101 | 0.701000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.178993 | -17.670078 | -13.948717 | 2.643000 | -3 | 0 | -968 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.021021 | -1.825943 | 1.102850 | 5.631000 | -15 | 0 | -1840 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.122260 | 0.380981 | 0.260454 | 2.010000 | 0 | 0 | -648 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.444748 | -0.682720 | 0.196261 | 4.097000 | -9 | 0 | -992 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -1.239641 | 0.504371 | -0.599348 | 7.659000 | -2 | 2 | -1352 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.054786 | -0.668712 | -1.063076 | 7.269000 | -13 | -2 | -1800 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.266510 | -0.068720 | -0.087801 | 3.733000 | 12 | -3 | -576 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.282329 | -2.742421 | -1.832572 | 9.555000 | -4 | 0 | -976 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -0.882375 | 3.690669 | 2.422087 | 19.894000 | -5 | 0 | -1448 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -1.836839 | 2.040053 | 1.107201 | 19.210000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.501371 | -2.262757 | -1.438643 | 14.655000 | 29 | -5 | -1000 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.278634 | -2.806191 | -0.465544 | 29.971000 | 69 | -2 | -1104 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.260588 | -3.519268 | 0.042080 | 29.047000 | 64 | 9 | -584 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 0.202015 | -15.408826 | 1.103382 | 467.927000 | -87 | -45 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 1 | -0.038447 | 4.370594 | 3.081380 | 0.727000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 1 | -0.047650 | 0.202702 | -0.977034 | 0.689000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.871696 | -1.444266 | -0.376432 | 53.374000 | -40 | -7 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -5.456428 | 28.530943 | 23.614577 | 114.361000 | -9 | 0 | -1568 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.877154 | 30.817882 | 3.676190 | 114.310000 | -19 | 0 | -2048 |
| Production cold | linux-6.12 | all | kujo find | 1 | 3.293697 | 8.624190 | 23.298085 | 109.963000 | -5 | 0 | -1448 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 3.216668 | -2.095825 | 19.567767 | 106.385000 | -14 | 0 | -1856 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -7.476833 | 0.300939 | -1.023976 | 103.693000 | -13 | 0 | -1600 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -5.936673 | 1.849340 | -2.383029 | 106.224000 | -5 | 0 | -1464 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 1.727104 | 18.809175 | 52.856093 | 135.426000 | -3 | 0 | -1448 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -1.326356 | 5.454705 | -11.658688 | 164.324000 | -58 | -10 | -1808 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.135545 | 2.810282 | 2.227405 | 158.677000 | -50 | -10 | -1096 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -0.415066 | 2.761505 | 3.202238 | 158.401000 | -60 | -1 | -1376 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.708425 | 3.628084 | 26.817832 | 74.627000 | -14 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -2.367082 | 3.163046 | 7.716956 | 74.313000 | -2 | 0 | -1168 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 1.928244 | -9.668809 | 4.165973 | 75.841000 | -6 | 0 | -1464 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.226545 | -19.493382 | 21.426901 | 145.382000 | -2 | 1 | -1168 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -4.783620 | 2.456096 | -7.986620 | 87.429000 | -4 | 0 | -1448 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 6.153514 | -43.152431 | -27.615046 | 73.325000 | -1 | 0 | -656 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 3.632279 | -17.188463 | 80.790042 | 73.509000 | -11 | 0 | -1088 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 6.471078 | -15.395494 | -17.560535 | 61.656000 | -10 | 0 | -1568 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 0.799775 | -3.648684 | -0.103438 | 61.469000 | -19 | 0 | -2048 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 9.942311 | -13.310179 | -4.131541 | 60.451000 | -5 | 0 | -1448 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.833713 | -8.811322 | 0.964128 | 59.580000 | -14 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 0.339569 | -10.955314 | -5.422489 | 63.246000 | -2 | 0 | -1168 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.398973 | -9.822491 | 21.256684 | 63.085000 | -11 | 0 | -1088 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | -7.008065 | 0.569505 | 0.237590 | 95.015000 | -31 | -3 | -1592 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | -7.489100 | 20.416300 | 7.813698 | 93.486000 | -39 | -5 | -2072 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -5.472343 | 6.517906 | -4.092361 | 92.546000 | -13 | 0 | -1360 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -4.589064 | 0.287949 | -2.726398 | 93.142000 | -22 | -4 | -1096 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 21.780 | 2.643 | 12.145 | 19.270 | 19.318 |
| kujo-source | default | Kujo fd | 15.239 | 2.388 | 10.560 | 12.803 | 17.128 |
| kujo-source | default | Paired kujo find | 35.729 | 2.676 | 12.554 | 33.053 | 56.899 |
| kujo-source | default | Paired Kujo fd | 38.928 | 2.559 | 11.476 | 36.226 | 36.602 |
| kujo-source | default | Blood bfd | 39.450 | 2.739 | 14.379 | 36.711 | 98.753 |
| kujo-source | all | kujo find | 10.936 | 1.999 | 7.979 | 8.994 | 9.507 |
| kujo-source | all | Kujo fd | 9.167 | 1.696 | 7.406 | 7.473 | 7.541 |
| kujo-source | all | Paired kujo find | 10.429 | 1.880 | 8.079 | 8.493 | 8.762 |
| kujo-source | all | Paired Kujo fd | 8.909 | 1.753 | 6.617 | 7.103 | 7.181 |
| kujo-source | all | Blood bfd | 12.204 | 2.179 | 9.190 | 9.916 | 10.136 |
| kujo-source | extension | kujo find | 11.223 | 2.062 | 9.056 | 9.161 | 9.385 |
| kujo-source | extension | Kujo fd | 9.302 | 1.864 | 7.438 | 7.535 | 7.932 |
| kujo-source | extension | Paired kujo find | 10.849 | 2.086 | 8.339 | 8.763 | 9.095 |
| kujo-source | extension | Paired Kujo fd | 9.208 | 1.826 | 7.153 | 7.402 | 7.593 |
| kujo-source | extension | Blood bfd | 11.961 | 2.320 | 9.255 | 9.641 | 9.641 |
| kujo-source | regex | kujo find | 10.189 | 1.858 | 8.230 | 8.262 | 8.403 |
| kujo-source | regex | Kujo fd | 8.797 | 1.722 | 6.795 | 7.134 | 7.251 |
| kujo-source | regex | Paired kujo find | 9.950 | 1.923 | 7.448 | 8.027 | 8.272 |
| kujo-source | regex | Paired Kujo fd | 8.788 | 1.694 | 7.054 | 7.094 | 7.301 |
| kujo-source | regex | Blood bfd | 11.714 | 2.357 | 8.872 | 9.400 | 9.511 |
| kujo-source | metadata | kujo find | 11.384 | 2.469 | 8.674 | 8.994 | 9.050 |
| kujo-source | metadata | Kujo fd | 9.945 | 2.339 | 7.212 | 7.606 | 8.024 |
| kujo-source | metadata | Paired kujo find | 11.069 | 2.401 | 8.426 | 8.725 | 8.810 |
| kujo-source | metadata | Paired Kujo fd | 9.721 | 2.259 | 7.297 | 7.462 | 7.567 |
| kujo-source | metadata | Blood bfd | 11.862 | 2.711 | 8.685 | 9.151 | 9.281 |
| kujo-source | sorted | kujo find | 15.667 | 5.717 | 9.711 | 9.993 | 10.404 |
| kujo-source | sorted | Kujo fd | 15.862 | 5.631 | 9.118 | 10.076 | 10.265 |
| kujo-source | sorted | Paired kujo find | 15.527 | 5.879 | 8.970 | 9.797 | 9.896 |
| kujo-source | sorted | Paired Kujo fd | 14.759 | 5.333 | 8.974 | 9.248 | 9.463 |
| kujo-source | sorted | Blood bfd | 17.688 | 6.386 | 10.617 | 11.307 | 11.863 |
| kujo-source | traversal-only | kujo find | 11.612 | 2.010 | 9.502 | 9.572 | 9.654 |
| kujo-source | traversal-only | Kujo fd | 9.744 | 1.737 | 7.860 | 8.007 | 8.059 |
| kujo-source | traversal-only | Paired kujo find | 11.352 | 1.937 | 9.202 | 9.434 | 9.811 |
| kujo-source | traversal-only | Paired Kujo fd | 9.910 | 1.782 | 7.924 | 8.141 | 8.594 |
| kujo-source | traversal-only | Blood bfd | 11.231 | 2.202 | 8.814 | 8.933 | 9.446 |
| kujo-source | first | kujo find | 6.822 | 1.524 | 5.198 | 5.306 | 5.602 |
| kujo-source | first | Kujo fd | 5.502 | 1.313 | 3.981 | 4.189 | 4.262 |
| kujo-source | first | Paired kujo find | 6.882 | 1.523 | 5.264 | 5.359 | 5.586 |
| kujo-source | first | Paired Kujo fd | 5.819 | 1.463 | 4.356 | 4.370 | 4.387 |
| kujo-source | first | Blood bfd | 8.522 | 1.842 | 6.515 | 6.666 | 7.052 |
| kujo-source | startup | kujo find | 5.201 | 1.267 | 3.881 | 3.908 | 3.990 |
| kujo-source | startup | Kujo fd | 4.794 | 1.212 | 3.494 | 3.591 | 3.715 |
| kujo-source | startup | Paired kujo find | 5.114 | 1.310 | 3.759 | 3.845 | 4.167 |
| kujo-source | startup | Paired Kujo fd | 5.056 | 1.241 | 3.729 | 3.812 | 3.886 |
| kujo-source | startup | Blood bfd | 7.626 | 1.691 | 5.825 | 5.993 | 6.251 |
| generated-30000 | default | kujo find | 52.993 | 9.555 | 42.606 | 43.546 | 45.200 |
| generated-30000 | default | Kujo fd | 51.652 | 9.405 | 39.990 | 42.410 | 45.792 |
| generated-30000 | default | Paired kujo find | 54.825 | 9.613 | 44.250 | 45.212 | 46.012 |
| generated-30000 | default | Paired Kujo fd | 53.532 | 9.475 | 43.277 | 43.982 | 45.036 |
| generated-30000 | default | Blood bfd | 55.735 | 10.171 | 43.505 | 45.564 | 46.505 |
| generated-30000 | all | kujo find | 123.875 | 19.894 | 102.876 | 103.953 | 106.443 |
| generated-30000 | all | Kujo fd | 122.225 | 19.210 | 97.906 | 102.848 | 104.271 |
| generated-30000 | all | Paired kujo find | 121.453 | 19.663 | 98.563 | 101.887 | 103.949 |
| generated-30000 | all | Paired Kujo fd | 121.118 | 19.601 | 100.955 | 101.517 | 103.913 |
| generated-30000 | all | Blood bfd | 120.185 | 20.779 | 99.030 | 99.191 | 106.371 |
| generated-30000 | extension | kujo find | 115.609 | 18.793 | 91.832 | 97.212 | 103.507 |
| generated-30000 | extension | Kujo fd | 119.065 | 18.584 | 95.820 | 100.481 | 101.269 |
| generated-30000 | extension | Paired kujo find | 118.470 | 18.826 | 97.816 | 99.329 | 101.501 |
| generated-30000 | extension | Paired Kujo fd | 116.359 | 18.773 | 97.181 | 97.586 | 101.352 |
| generated-30000 | extension | Blood bfd | 120.226 | 19.841 | 95.905 | 100.556 | 102.576 |
| generated-30000 | regex | kujo find | 121.432 | 18.736 | 95.760 | 102.335 | 104.354 |
| generated-30000 | regex | Kujo fd | 115.463 | 18.555 | 94.781 | 96.908 | 98.864 |
| generated-30000 | regex | Paired kujo find | 118.937 | 18.945 | 99.762 | 99.992 | 100.887 |
| generated-30000 | regex | Paired Kujo fd | 115.559 | 19.052 | 93.570 | 96.679 | 97.603 |
| generated-30000 | regex | Blood bfd | 122.430 | 20.895 | 97.921 | 101.336 | 101.535 |
| generated-30000 | metadata | kujo find | 219.054 | 118.002 | 98.112 | 100.842 | 103.395 |
| generated-30000 | metadata | Kujo fd | 217.528 | 117.513 | 99.817 | 101.012 | 102.624 |
| generated-30000 | metadata | Paired kujo find | 222.857 | 116.584 | 103.927 | 106.273 | 107.331 |
| generated-30000 | metadata | Paired Kujo fd | 219.375 | 117.750 | 99.925 | 100.154 | 101.625 |
| generated-30000 | metadata | Blood bfd | 222.553 | 121.270 | 100.640 | 101.283 | 109.969 |
| generated-30000 | sorted | kujo find | 127.070 | 30.706 | 94.449 | 96.593 | 102.119 |
| generated-30000 | sorted | Kujo fd | 129.003 | 30.549 | 96.321 | 97.922 | 101.588 |
| generated-30000 | sorted | Paired kujo find | 128.444 | 30.915 | 97.529 | 97.877 | 97.886 |
| generated-30000 | sorted | Paired Kujo fd | 127.175 | 30.801 | 94.460 | 96.374 | 100.880 |
| generated-30000 | sorted | Blood bfd | 132.181 | 32.085 | 98.730 | 100.645 | 102.789 |
| generated-30000 | traversal-only | kujo find | 116.336 | 18.186 | 97.092 | 98.215 | 103.312 |
| generated-30000 | traversal-only | Kujo fd | 115.284 | 18.282 | 96.333 | 96.855 | 98.350 |
| generated-30000 | traversal-only | Paired kujo find | 119.610 | 18.326 | 93.067 | 101.284 | 101.861 |
| generated-30000 | traversal-only | Paired Kujo fd | 114.723 | 18.109 | 96.476 | 96.614 | 97.805 |
| generated-30000 | traversal-only | Blood bfd | 118.821 | 19.803 | 98.732 | 99.329 | 101.338 |
| generated-30000 | first | kujo find | 6.900 | 1.497 | 5.161 | 5.466 | 5.676 |
| generated-30000 | first | Kujo fd | 5.828 | 1.376 | 4.259 | 4.425 | 4.466 |
| generated-30000 | first | Paired kujo find | 6.710 | 1.502 | 5.122 | 5.208 | 5.664 |
| generated-30000 | first | Paired Kujo fd | 5.501 | 1.349 | 4.112 | 4.152 | 4.272 |
| generated-30000 | first | Blood bfd | 8.770 | 1.884 | 6.720 | 6.973 | 7.562 |
| generated-30000 | startup | kujo find | 5.224 | 1.319 | 3.473 | 3.930 | 4.469 |
| generated-30000 | startup | Kujo fd | 4.968 | 1.277 | 3.642 | 3.691 | 3.733 |
| generated-30000 | startup | Paired kujo find | 5.223 | 1.283 | 3.812 | 3.912 | 4.088 |
| generated-30000 | startup | Paired Kujo fd | 4.800 | 1.227 | 3.309 | 3.573 | 3.829 |
| generated-30000 | startup | Blood bfd | 7.548 | 1.612 | 5.590 | 5.816 | 5.954 |
| linux-6.12 | default | kujo find | 1107.812 | 114.361 | 947.971 | 992.908 | 1220.300 |
| linux-6.12 | default | Kujo fd | 1110.099 | 114.310 | 949.898 | 992.530 | 1026.201 |
| linux-6.12 | default | Paired kujo find | 1084.198 | 114.793 | 935.081 | 969.405 | 995.546 |
| linux-6.12 | default | Paired Kujo fd | 1106.423 | 114.148 | 961.879 | 992.510 | 1031.161 |
| linux-6.12 | default | Blood bfd | 1079.281 | 114.496 | 936.504 | 965.068 | 986.811 |
| linux-6.12 | all | kujo find | 1094.558 | 109.963 | 973.748 | 984.595 | 1025.430 |
| linux-6.12 | all | Kujo fd | 1083.838 | 106.385 | 942.540 | 977.620 | 989.183 |
| linux-6.12 | all | Paired kujo find | 1071.260 | 108.256 | 955.118 | 962.406 | 993.112 |
| linux-6.12 | all | Paired Kujo fd | 1064.270 | 106.538 | 949.734 | 956.433 | 965.491 |
| linux-6.12 | all | Blood bfd | 1085.934 | 113.337 | 951.352 | 972.597 | 1000.814 |
| linux-6.12 | extension | kujo find | 1053.146 | 103.780 | 928.400 | 949.366 | 1017.178 |
| linux-6.12 | extension | Kujo fd | 1073.047 | 103.693 | 930.326 | 967.806 | 1032.669 |
| linux-6.12 | extension | Paired kujo find | 1102.636 | 104.202 | 962.631 | 995.760 | 1014.348 |
| linux-6.12 | extension | Paired Kujo fd | 1074.071 | 102.856 | 945.213 | 971.215 | 1025.229 |
| linux-6.12 | extension | Blood bfd | 1072.746 | 105.964 | 966.091 | 969.631 | 1009.400 |
| linux-6.12 | regex | kujo find | 1072.051 | 106.224 | 944.656 | 966.492 | 1008.788 |
| linux-6.12 | regex | Kujo fd | 1063.232 | 104.897 | 946.786 | 958.914 | 990.010 |
| linux-6.12 | regex | Paired kujo find | 1074.434 | 103.389 | 872.757 | 968.873 | 995.806 |
| linux-6.12 | regex | Paired Kujo fd | 1069.824 | 102.744 | 892.104 | 964.464 | 975.031 |
| linux-6.12 | regex | Blood bfd | 1070.201 | 112.191 | 889.756 | 958.762 | 995.666 |
| linux-6.12 | metadata | kujo find | 1298.177 | 354.942 | 864.088 | 944.014 | 1046.531 |
| linux-6.12 | metadata | Kujo fd | 1290.543 | 353.950 | 856.266 | 939.234 | 1003.410 |
| linux-6.12 | metadata | Paired kujo find | 1314.224 | 357.479 | 932.140 | 956.346 | 976.883 |
| linux-6.12 | metadata | Paired Kujo fd | 1328.416 | 356.669 | 947.236 | 971.747 | 996.910 |
| linux-6.12 | metadata | Blood bfd | 1319.790 | 367.284 | 805.956 | 945.118 | 1018.600 |
| linux-6.12 | sorted | kujo find | 1149.331 | 135.426 | 947.547 | 1013.797 | 1103.805 |
| linux-6.12 | sorted | Kujo fd | 1091.792 | 132.544 | 904.198 | 958.194 | 1006.794 |
| linux-6.12 | sorted | Paired kujo find | 1096.475 | 136.419 | 952.123 | 963.880 | 1018.774 |
| linux-6.12 | sorted | Paired Kujo fd | 1090.246 | 134.308 | 924.429 | 956.414 | 1020.971 |
| linux-6.12 | sorted | Blood bfd | 1130.522 | 138.130 | 942.536 | 994.251 | 998.584 |
| linux-6.12 | traversal-only | kujo find | 1085.963 | 105.704 | 978.186 | 980.450 | 1013.328 |
| linux-6.12 | traversal-only | Kujo fd | 1080.898 | 104.497 | 944.503 | 975.341 | 1032.974 |
| linux-6.12 | traversal-only | Paired kujo find | 1112.104 | 106.818 | 971.092 | 1003.188 | 1073.805 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1129.070 | 105.007 | 968.743 | 1025.001 | 1036.390 |
| linux-6.12 | traversal-only | Blood bfd | 1097.902 | 109.877 | 939.895 | 988.025 | 1026.053 |
| linux-6.12 | first | kujo find | 7.326 | 1.654 | 5.513 | 5.786 | 5.956 |
| linux-6.12 | first | Kujo fd | 5.875 | 1.506 | 4.278 | 4.340 | 4.436 |
| linux-6.12 | first | Paired kujo find | 7.134 | 1.614 | 5.141 | 5.520 | 5.878 |
| linux-6.12 | first | Paired Kujo fd | 6.112 | 1.500 | 4.194 | 4.612 | 4.722 |
| linux-6.12 | first | Blood bfd | 8.651 | 1.909 | 6.615 | 6.732 | 7.302 |
| linux-6.12 | startup | kujo find | 5.399 | 1.417 | 3.848 | 4.021 | 4.236 |
| linux-6.12 | startup | Kujo fd | 4.882 | 1.384 | 3.349 | 3.463 | 4.240 |
| linux-6.12 | startup | Paired kujo find | 5.197 | 1.418 | 3.729 | 3.779 | 4.017 |
| linux-6.12 | startup | Paired Kujo fd | 4.976 | 1.378 | 3.579 | 3.601 | 3.669 |
| linux-6.12 | startup | Blood bfd | 7.755 | 1.749 | 5.742 | 6.006 | 6.457 |
| kubernetes-v1.32.0 | default | kujo find | 923.249 | 87.871 | 811.634 | 835.353 | 897.825 |
| kubernetes-v1.32.0 | default | Kujo fd | 932.387 | 87.285 | 797.678 | 844.072 | 876.826 |
| kubernetes-v1.32.0 | default | Paired kujo find | 954.543 | 91.164 | 813.767 | 863.986 | 951.820 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 929.166 | 89.856 | 819.504 | 839.310 | 854.154 |
| kubernetes-v1.32.0 | default | Blood bfd | 947.549 | 89.634 | 796.042 | 859.882 | 907.812 |
| kubernetes-v1.32.0 | all | kujo find | 935.870 | 75.152 | 847.651 | 860.674 | 891.471 |
| kubernetes-v1.32.0 | all | Kujo fd | 939.964 | 74.627 | 843.768 | 863.563 | 893.384 |
| kubernetes-v1.32.0 | all | Paired kujo find | 928.588 | 74.380 | 819.730 | 854.208 | 899.765 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 913.146 | 73.872 | 819.378 | 839.274 | 868.462 |
| kubernetes-v1.32.0 | all | Blood bfd | 936.336 | 76.943 | 835.291 | 861.239 | 918.172 |
| kubernetes-v1.32.0 | extension | kujo find | 929.449 | 74.313 | 816.448 | 856.439 | 877.810 |
| kubernetes-v1.32.0 | extension | Kujo fd | 924.446 | 73.591 | 807.267 | 850.992 | 871.665 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 921.732 | 75.819 | 764.019 | 845.322 | 859.683 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 913.405 | 74.728 | 757.587 | 838.677 | 851.845 |
| kubernetes-v1.32.0 | extension | Blood bfd | 926.286 | 74.378 | 759.007 | 851.911 | 880.630 |
| kubernetes-v1.32.0 | regex | kujo find | 909.966 | 75.841 | 771.619 | 833.996 | 882.688 |
| kubernetes-v1.32.0 | regex | Kujo fd | 914.967 | 73.975 | 716.919 | 840.992 | 873.056 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 905.800 | 74.141 | 812.272 | 829.336 | 846.621 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 931.213 | 73.242 | 839.138 | 857.971 | 871.339 |
| kubernetes-v1.32.0 | regex | Blood bfd | 919.635 | 77.618 | 726.538 | 843.910 | 854.227 |
| kubernetes-v1.32.0 | metadata | kujo find | 1023.305 | 145.382 | 792.824 | 881.859 | 896.523 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 998.653 | 145.221 | 844.852 | 853.432 | 892.940 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1001.878 | 145.525 | 849.769 | 855.152 | 900.870 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 994.643 | 144.803 | 836.455 | 848.218 | 935.231 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1042.799 | 149.363 | 832.358 | 896.292 | 1009.634 |
| kubernetes-v1.32.0 | sorted | kujo find | 956.935 | 87.429 | 819.035 | 869.506 | 907.813 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 932.830 | 87.825 | 842.380 | 845.139 | 872.034 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 964.922 | 86.869 | 852.105 | 880.790 | 917.637 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 956.242 | 86.409 | 831.327 | 870.072 | 889.751 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 954.479 | 88.759 | 852.485 | 865.236 | 1055.828 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 892.492 | 73.325 | 763.814 | 819.695 | 912.018 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 918.456 | 73.509 | 808.618 | 844.065 | 941.254 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 920.107 | 73.759 | 707.344 | 847.092 | 875.138 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 837.666 | 73.232 | 752.253 | 764.434 | 869.182 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 935.644 | 75.374 | 776.313 | 859.807 | 914.974 |
| kubernetes-v1.32.0 | first | kujo find | 7.341 | 1.628 | 5.599 | 5.729 | 6.049 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.068 | 1.491 | 4.377 | 4.536 | 4.725 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.433 | 1.717 | 5.302 | 5.716 | 5.783 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.884 | 1.510 | 4.235 | 4.454 | 4.910 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.022 | 1.935 | 6.506 | 7.087 | 7.628 |
| kubernetes-v1.32.0 | startup | kujo find | 5.770 | 1.548 | 3.769 | 4.238 | 4.420 |
| kubernetes-v1.32.0 | startup | Kujo fd | 5.297 | 1.427 | 3.768 | 3.870 | 4.224 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.437 | 1.534 | 3.753 | 3.960 | 4.326 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 5.273 | 1.448 | 3.686 | 3.886 | 3.985 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.769 | 1.762 | 5.577 | 6.007 | 6.726 |
| generated-wide-16384 | default | kujo find | 752.057 | 61.656 | 6.085 | 690.372 | 710.557 |
| generated-wide-16384 | default | Kujo fd | 763.803 | 61.469 | 685.632 | 702.272 | 729.678 |
| generated-wide-16384 | default | Paired kujo find | 769.617 | 60.570 | 685.733 | 710.137 | 730.297 |
| generated-wide-16384 | default | Paired Kujo fd | 763.907 | 60.983 | 672.402 | 702.929 | 729.807 |
| generated-wide-16384 | default | Blood bfd | 767.452 | 62.799 | 679.933 | 704.729 | 714.840 |
| generated-wide-16384 | all | kujo find | 747.921 | 60.451 | 675.811 | 687.470 | 712.488 |
| generated-wide-16384 | all | Kujo fd | 752.420 | 59.580 | 681.868 | 689.947 | 707.155 |
| generated-wide-16384 | all | Paired kujo find | 752.052 | 60.630 | 681.702 | 691.518 | 723.363 |
| generated-wide-16384 | all | Paired Kujo fd | 751.456 | 60.517 | 683.561 | 690.939 | 697.431 |
| generated-wide-16384 | all | Blood bfd | 761.231 | 62.063 | 691.956 | 699.267 | 748.627 |
| generated-wide-16384 | extension | kujo find | 758.395 | 63.246 | 669.849 | 697.555 | 706.415 |
| generated-wide-16384 | extension | Kujo fd | 765.901 | 63.871 | 677.413 | 705.004 | 746.311 |
| generated-wide-16384 | extension | Paired kujo find | 763.818 | 67.389 | 681.903 | 702.308 | 762.551 |
| generated-wide-16384 | extension | Paired Kujo fd | 767.272 | 65.274 | 673.693 | 704.982 | 725.025 |
| generated-wide-16384 | extension | Blood bfd | 769.351 | 66.116 | 687.455 | 702.733 | 725.483 |
| generated-wide-16384 | traversal-only | kujo find | 752.004 | 63.153 | 681.919 | 689.028 | 697.365 |
| generated-wide-16384 | traversal-only | Kujo fd | 753.480 | 63.085 | 684.874 | 689.294 | 702.830 |
| generated-wide-16384 | traversal-only | Paired kujo find | 735.140 | 62.964 | 657.107 | 672.337 | 700.247 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 732.223 | 62.518 | 667.768 | 670.059 | 707.783 |
| generated-wide-16384 | traversal-only | Blood bfd | 763.302 | 64.506 | 668.013 | 697.712 | 714.269 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.930 | 0.998 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.407 | 1.000 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.494 | 1.039 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.621 | 1.064 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 3.588 | 1.143 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.830 | 0.531 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.795 | 0.490 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.817 | 0.509 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.873 | 0.495 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.799 | 0.461 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 4.081 | 1.399 | 3.389 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 4.172 | 1.553 | 1.973 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.909 | 1.311 | 3.022 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 4.118 | 1.380 | 2.681 |
| source | bfd | cold | 8 | 7 | 30 | 4.029 | 1.750 | 8.740 |
| source | kujo | warm | 8 | 7 | 30 | 1.262 | 0.770 | 4.549 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.531 | 0.829 | 3.132 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.392 | 0.843 | 3.827 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.316 | 0.751 | 5.005 |
| source | bfd | warm | 8 | 7 | 30 | 1.343 | 2.081 | 6.416 |
| wide | kujo | cold | 1 | 0 | 8210 | 963.462 | 137.483 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 958.826 | 141.504 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 986.546 | 147.977 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 997.056 | 155.829 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 971.559 | 150.791 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 227.806 | 113.410 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 211.829 | 104.854 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 210.818 | 103.861 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 228.115 | 112.534 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 219.849 | 108.899 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 969.948 | 195.454 | 4.739 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 998.283 | 195.194 | 3.892 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 967.468 | 176.972 | 5.153 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1014.370 | 192.487 | 5.553 |
| wide | bfd | cold | 8 | 7 | 8198 | 998.486 | 200.368 | 6.440 |
| wide | kujo | warm | 8 | 7 | 8210 | 357.349 | 178.643 | 4.826 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 370.804 | 184.561 | 3.472 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 362.097 | 180.344 | 5.010 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 357.942 | 178.540 | 2.711 |
| wide | bfd | warm | 8 | 7 | 8198 | 361.870 | 180.935 | 6.393 |
| source-default | kujo | cold | 1 | 0 | 30 | 3.677 | 3.196 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 3.748 | 3.134 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 3.593 | 3.377 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.695 | 3.153 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 3.769 | 3.635 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.846 | 0.894 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 1.033 | 1.223 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 1.093 | 1.230 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.837 | 0.930 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.849 | 0.858 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 4.022 | 3.756 | 2.730 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.925 | 3.882 | 3.158 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 4.068 | 3.432 | 3.201 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 4.149 | 3.608 | 3.302 |
| source-default | bfd | cold | 8 | 7 | 30 | 4.214 | 4.210 | 5.863 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.340 | 1.156 | 2.529 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.234 | 1.095 | 3.676 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.317 | 1.191 | 4.641 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.242 | 1.157 | 3.192 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.249 | 1.126 | 6.002 |
| generated-default | kujo | cold | 1 | 0 | 314 | 37.619 | 20.071 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 36.978 | 20.420 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 39.215 | 21.777 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 39.590 | 21.470 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 39.164 | 22.097 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 10.766 | 5.792 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 9.298 | 4.665 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 9.232 | 4.631 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 11.873 | 6.069 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 10.165 | 4.882 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 74.484 | 38.510 | 138.854 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 73.597 | 42.522 | 139.822 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 75.794 | 36.606 | 140.670 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 86.923 | 40.570 | 144.490 |
| generated-default | bfd | cold | 8 | 7 | 314 | 78.664 | 40.172 | 129.986 |
| generated-default | kujo | warm | 8 | 7 | 314 | 14.420 | 6.890 | 91.187 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 14.571 | 7.025 | 93.341 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 14.535 | 7.445 | 93.204 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 14.950 | 7.800 | 97.126 |
| generated-default | bfd | warm | 8 | 7 | 314 | 14.573 | 6.832 | 120.665 |
