| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 25/36 | 32/36 | 25/36 | 31/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 35/36 | 36/36 | 36/36 |
| Production cold | 28/36 | 31/36 | 28/36 | 26/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 5/8 | 4/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.309 | 1.232 | 1.233 | 1.204 | 1.287 | 4.539 | — |
| Synthetic warm | kujo-source | all | 1 | 0.917 | 0.905 | 0.919 | 0.900 | 1.060 | 2.509 | 1.116 |
| Synthetic warm | kujo-source | extension | 1 | 0.951 | 0.902 | 0.924 | 0.881 | 1.036 | 2.715 | 1.175 |
| Synthetic warm | kujo-source | regex | 1 | 0.900 | 0.837 | 0.877 | 0.871 | 1.025 | 2.366 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.067 | 1.001 | 1.050 | 1.002 | 1.139 | 3.037 | 1.251 |
| Synthetic warm | kujo-source | sorted | 1 | 2.358 | 2.433 | 2.372 | 2.369 | 2.466 | 3.831 | 2.376 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.862 | 0.841 | 0.896 | 0.823 | 1.109 | 2.210 | 1.072 |
| Synthetic warm | kujo-source | first | 1 | 0.768 | 0.708 | 0.771 | 0.719 | 0.860 | 1.898 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.699 | 0.708 | 0.741 | 0.740 | 0.780 | 1.333 | — |
| Synthetic warm | kujo-source | default | 8 | 1.287 | 1.222 | 1.277 | 1.187 | 1.876 | 5.963 | — |
| Synthetic warm | kujo-source | all | 8 | 0.947 | 0.856 | 0.919 | 0.902 | 1.469 | 4.762 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.960 | 0.922 | 0.975 | 0.934 | 1.418 | 4.917 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.865 | 0.845 | 0.930 | 0.865 | 1.451 | 3.978 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.036 | 0.992 | 1.052 | 1.021 | 1.490 | 5.256 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.396 | 2.473 | 2.457 | 2.494 | 2.954 | 5.597 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.886 | 0.861 | 0.931 | 0.847 | 1.486 | 4.062 | — |
| Synthetic warm | kujo-source | first | 8 | 0.766 | 0.769 | 0.758 | 0.694 | 0.882 | 3.773 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.787 | 0.723 | 0.678 | 0.719 | 0.780 | 1.312 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.496 | 3.433 | 3.366 | 3.330 | 3.882 | 10.811 | — |
| Synthetic warm | generated-30000 | all | 1 | 11.239 | 11.228 | 11.138 | 11.302 | 12.330 | 28.378 | 15.512 |
| Synthetic warm | generated-30000 | extension | 1 | 10.652 | 10.688 | 10.785 | 10.481 | 11.267 | 24.092 | 22.944 |
| Synthetic warm | generated-30000 | regex | 1 | 10.412 | 10.488 | 10.684 | 10.424 | 12.727 | 24.512 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 39.491 | 39.493 | 39.187 | 39.141 | 42.562 | 78.847 | 43.523 |
| Synthetic warm | generated-30000 | sorted | 1 | 19.064 | 19.037 | 19.042 | 19.191 | 20.499 | 32.446 | 23.139 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 10.032 | 9.962 | 9.957 | 9.993 | 11.363 | 19.664 | 19.355 |
| Synthetic warm | generated-30000 | first | 1 | 0.750 | 0.741 | 0.717 | 0.691 | 0.821 | 2.011 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.728 | 0.692 | 0.725 | 0.697 | 0.804 | 1.329 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.867 | 2.712 | 2.741 | 2.594 | 2.916 | 8.944 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.952 | 5.944 | 6.164 | 6.272 | 6.720 | 14.164 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.352 | 5.411 | 5.425 | 5.286 | 6.128 | 13.753 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.332 | 5.332 | 5.696 | 5.505 | 6.913 | 13.833 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 14.474 | 14.403 | 14.532 | 14.274 | 16.164 | 31.180 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.314 | 14.506 | 15.231 | 14.804 | 15.821 | 21.850 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.033 | 4.829 | 5.128 | 5.026 | 5.728 | 11.545 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.770 | 0.729 | 0.762 | 0.743 | 0.856 | 4.182 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.728 | 0.711 | 0.701 | 0.716 | 0.819 | 1.284 | — |
| Synthetic cold | kujo-source | default | 1 | 24.165 | 18.411 | 40.755 | 54.351 | 19.184 | 39.072 | — |
| Synthetic cold | kujo-source | all | 1 | 10.988 | 8.895 | 10.315 | 8.927 | 11.551 | 19.823 | 10.864 |
| Synthetic cold | kujo-source | extension | 1 | 10.944 | 9.037 | 10.642 | 9.544 | 11.064 | 21.254 | 11.117 |
| Synthetic cold | kujo-source | regex | 1 | 10.830 | 8.995 | 10.645 | 9.232 | 11.685 | 21.468 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.429 | 9.679 | 11.465 | 9.685 | 11.485 | 22.712 | 11.078 |
| Synthetic cold | kujo-source | sorted | 1 | 15.645 | 15.102 | 15.607 | 15.362 | 16.450 | 24.341 | 15.137 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.566 | 9.799 | 11.641 | 10.009 | 11.447 | 19.505 | 10.953 |
| Synthetic cold | kujo-source | first | 1 | 7.594 | 5.953 | 7.834 | 6.458 | 8.264 | 16.775 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.626 | 5.163 | 6.288 | 5.284 | 7.609 | 13.300 | — |
| Synthetic cold | kujo-source | default | 8 | 14.487 | 12.965 | 14.250 | 12.558 | 12.782 | 26.862 | — |
| Synthetic cold | kujo-source | all | 8 | 10.851 | 9.230 | 10.772 | 9.144 | 10.319 | 19.685 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.817 | 9.611 | 10.855 | 9.791 | 9.844 | 21.505 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.908 | 9.214 | 11.123 | 9.774 | 10.189 | 21.643 | — |
| Synthetic cold | kujo-source | metadata | 8 | 12.203 | 10.131 | 11.255 | 10.312 | 9.784 | 21.179 | — |
| Synthetic cold | kujo-source | sorted | 8 | 16.716 | 15.427 | 17.240 | 16.169 | 16.287 | 25.313 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 12.353 | 10.513 | 11.631 | 10.571 | 10.156 | 20.246 | — |
| Synthetic cold | kujo-source | first | 8 | 7.980 | 5.966 | 7.614 | 6.397 | 8.458 | 18.110 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.107 | 4.967 | 4.804 | 5.351 | 7.554 | 13.256 | — |
| Synthetic cold | generated-30000 | default | 1 | 53.304 | 51.638 | 53.478 | 52.090 | 52.991 | 68.588 | — |
| Synthetic cold | generated-30000 | all | 1 | 111.428 | 113.673 | 115.850 | 113.308 | 117.770 | 137.681 | 121.410 |
| Synthetic cold | generated-30000 | extension | 1 | 112.612 | 109.989 | 114.732 | 111.838 | 116.887 | 134.984 | 127.290 |
| Synthetic cold | generated-30000 | regex | 1 | 116.186 | 112.965 | 114.139 | 115.054 | 118.616 | 141.652 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 219.442 | 217.799 | 216.787 | 219.656 | 222.412 | 276.764 | 224.757 |
| Synthetic cold | generated-30000 | sorted | 1 | 127.182 | 127.970 | 129.531 | 131.906 | 130.551 | 150.672 | 131.318 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 118.878 | 114.679 | 120.704 | 114.879 | 121.396 | 134.178 | 127.572 |
| Synthetic cold | generated-30000 | first | 1 | 7.431 | 5.769 | 7.842 | 6.304 | 8.989 | 17.463 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.815 | 5.132 | 5.911 | 5.175 | 7.499 | 13.124 | — |
| Synthetic cold | generated-30000 | default | 8 | 37.754 | 36.037 | 38.680 | 37.213 | 35.822 | 47.228 | — |
| Synthetic cold | generated-30000 | all | 8 | 36.027 | 34.326 | 34.875 | 34.848 | 42.160 | 47.492 | — |
| Synthetic cold | generated-30000 | extension | 8 | 35.923 | 33.501 | 36.418 | 35.217 | 38.169 | 50.219 | — |
| Synthetic cold | generated-30000 | regex | 8 | 33.550 | 31.552 | 33.465 | 32.103 | 36.298 | 53.954 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 66.405 | 62.702 | 65.166 | 63.549 | 67.820 | 92.235 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 48.921 | 47.126 | 47.551 | 46.621 | 50.945 | 60.584 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 35.364 | 33.735 | 36.396 | 34.796 | 36.859 | 46.594 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.596 | 5.986 | 7.767 | 6.620 | 8.395 | 19.575 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.276 | 4.786 | 6.430 | 5.306 | 7.746 | 13.236 | — |
| Million entries warm | generated-1000000 | default | 1 | 73.315 | 73.530 | 73.465 | 74.200 | 81.786 | 239.335 | — |
| Million entries warm | generated-1000000 | all | 1 | 445.646 | 505.405 | 504.099 | 502.948 | 534.300 | 864.353 | 601.958 |
| Million entries warm | generated-1000000 | extension | 1 | 313.231 | 316.129 | 313.573 | 316.469 | 334.630 | 697.403 | 715.255 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 303.678 | 307.135 | 304.225 | 306.963 | 346.854 | 552.504 | 609.978 |
| Million entries warm | generated-1000000 | default | 8 | 31.703 | 31.300 | 31.326 | 31.354 | 36.144 | 104.793 | — |
| Million entries warm | generated-1000000 | all | 8 | 305.328 | 306.778 | 306.694 | 308.046 | 324.582 | 434.063 | — |
| Million entries warm | generated-1000000 | extension | 8 | 125.934 | 125.609 | 127.446 | 126.924 | 140.763 | 257.928 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 120.751 | 119.374 | 120.777 | 121.487 | 139.430 | 213.929 | — |
| Production warm | linux-6.12 | default | 1 | 54.683 | 54.385 | 54.054 | 54.207 | 57.142 | 114.248 | — |
| Production warm | linux-6.12 | all | 1 | 48.946 | 48.438 | 48.696 | 49.096 | 52.663 | 105.057 | 75.091 |
| Production warm | linux-6.12 | extension | 1 | 47.017 | 46.786 | 46.853 | 46.988 | 49.096 | 78.786 | 94.455 |
| Production warm | linux-6.12 | regex | 1 | 46.830 | 47.267 | 46.953 | 46.853 | 53.502 | 81.049 | — |
| Production warm | linux-6.12 | metadata | 1 | 130.880 | 130.436 | 130.869 | 130.271 | 140.049 | 282.756 | 160.008 |
| Production warm | linux-6.12 | sorted | 1 | 71.718 | 72.491 | 73.343 | 72.457 | 77.616 | 146.533 | 98.889 |
| Production warm | linux-6.12 | traversal-only | 1 | 46.290 | 46.285 | 45.835 | 46.176 | 50.744 | 76.329 | 86.353 |
| Production warm | linux-6.12 | first | 1 | 0.748 | 0.750 | 0.776 | 0.754 | 0.847 | 1.987 | — |
| Production warm | linux-6.12 | startup | 1 | 0.692 | 0.668 | 0.713 | 0.676 | 0.756 | 1.264 | — |
| Production warm | linux-6.12 | default | 8 | 21.883 | 21.985 | 21.550 | 21.686 | 24.756 | 45.183 | — |
| Production warm | linux-6.12 | all | 8 | 22.322 | 20.825 | 21.009 | 21.812 | 25.591 | 46.308 | — |
| Production warm | linux-6.12 | extension | 8 | 23.960 | 20.697 | 20.115 | 20.966 | 22.303 | 38.849 | — |
| Production warm | linux-6.12 | regex | 8 | 20.868 | 20.049 | 20.832 | 23.066 | 32.900 | 40.850 | — |
| Production warm | linux-6.12 | metadata | 8 | 46.459 | 45.973 | 46.179 | 46.740 | 53.174 | 94.905 | — |
| Production warm | linux-6.12 | sorted | 8 | 42.637 | 43.106 | 42.942 | 42.691 | 46.101 | 58.465 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 18.048 | 18.033 | 17.837 | 17.861 | 21.551 | 32.077 | — |
| Production warm | linux-6.12 | first | 8 | 0.774 | 0.743 | 0.742 | 0.713 | 0.868 | 3.146 | — |
| Production warm | linux-6.12 | startup | 8 | 0.701 | 0.694 | 0.736 | 0.697 | 0.786 | 1.279 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 41.009 | 41.226 | 41.152 | 41.113 | 41.284 | 77.919 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 29.684 | 29.654 | 29.475 | 29.343 | 30.850 | 57.675 | 47.480 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 28.928 | 29.184 | 28.730 | 28.921 | 29.151 | 43.142 | 56.450 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 28.750 | 28.666 | 28.778 | 28.893 | 31.008 | 44.067 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 54.367 | 54.338 | 54.784 | 54.610 | 57.726 | 115.578 | 72.957 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 37.418 | 37.393 | 37.225 | 37.128 | 38.855 | 80.528 | 54.579 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 28.775 | 28.737 | 28.704 | 28.969 | 30.245 | 42.423 | 52.369 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.747 | 0.704 | 0.768 | 0.729 | 0.894 | 1.945 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.706 | 0.672 | 0.690 | 0.702 | 0.747 | 1.248 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 18.143 | 18.502 | 18.371 | 18.454 | 18.885 | 34.107 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 12.701 | 12.378 | 12.359 | 12.416 | 13.776 | 22.523 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.415 | 11.239 | 11.465 | 11.199 | 12.498 | 20.715 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 11.226 | 11.193 | 11.122 | 11.611 | 13.069 | 20.842 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 20.798 | 20.470 | 20.739 | 20.559 | 23.040 | 40.642 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 21.236 | 20.540 | 20.832 | 21.086 | 22.674 | 30.202 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 11.408 | 11.605 | 11.490 | 11.362 | 12.878 | 20.482 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.766 | 0.735 | 0.742 | 0.721 | 0.834 | 3.052 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.755 | 0.689 | 0.736 | 0.723 | 0.779 | 1.324 | — |
| Production cold | linux-6.12 | default | 1 | 1112.949 | 1098.526 | 1081.936 | 1093.395 | 1093.150 | 1259.626 | — |
| Production cold | linux-6.12 | all | 1 | 1102.445 | 1091.945 | 1097.815 | 1086.314 | 1107.441 | 1218.431 | 1127.131 |
| Production cold | linux-6.12 | extension | 1 | 1059.276 | 1056.267 | 1094.090 | 1072.963 | 1081.787 | 1112.858 | 1144.003 |
| Production cold | linux-6.12 | regex | 1 | 1093.313 | 1107.396 | 1101.858 | 1095.090 | 1104.866 | 1157.004 | — |
| Production cold | linux-6.12 | metadata | 1 | 1369.769 | 1367.297 | 1376.055 | 1361.836 | 1381.744 | 1704.145 | 1386.501 |
| Production cold | linux-6.12 | sorted | 1 | 1154.654 | 1120.166 | 1127.943 | 1132.552 | 1151.793 | 1215.011 | 1157.616 |
| Production cold | linux-6.12 | traversal-only | 1 | 1160.974 | 1111.939 | 1096.780 | 1112.159 | 1142.882 | 1164.970 | 1153.515 |
| Production cold | linux-6.12 | first | 1 | 8.236 | 6.590 | 8.655 | 6.896 | 9.591 | 18.911 | — |
| Production cold | linux-6.12 | startup | 1 | 6.493 | 5.553 | 6.756 | 5.919 | 8.442 | 14.022 | — |
| Production cold | linux-6.12 | default | 8 | 199.518 | 198.749 | 227.635 | 215.670 | 202.577 | 247.548 | — |
| Production cold | linux-6.12 | all | 8 | 204.004 | 202.315 | 212.714 | 204.956 | 216.840 | 206.371 | — |
| Production cold | linux-6.12 | extension | 8 | 256.274 | 256.079 | 263.938 | 266.070 | 268.508 | 275.382 | — |
| Production cold | linux-6.12 | regex | 8 | 266.760 | 267.033 | 258.755 | 251.596 | 274.871 | 276.838 | — |
| Production cold | linux-6.12 | metadata | 8 | 225.794 | 226.102 | 228.655 | 225.256 | 233.637 | 291.921 | — |
| Production cold | linux-6.12 | sorted | 8 | 188.890 | 185.838 | 207.381 | 205.892 | 216.774 | 210.034 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 246.011 | 243.168 | 269.176 | 261.344 | 258.174 | 270.593 | — |
| Production cold | linux-6.12 | first | 8 | 7.905 | 6.166 | 7.952 | 6.576 | 8.693 | 17.966 | — |
| Production cold | linux-6.12 | startup | 8 | 6.143 | 5.265 | 6.313 | 5.656 | 7.667 | 13.571 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 993.692 | 985.813 | 995.287 | 982.121 | 988.523 | 1027.856 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 915.362 | 935.973 | 949.671 | 959.262 | 938.034 | 1001.232 | 953.877 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 960.563 | 951.915 | 964.876 | 958.216 | 968.531 | 997.275 | 1017.219 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 948.232 | 924.174 | 944.593 | 934.378 | 950.774 | 960.546 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1030.490 | 1029.101 | 993.970 | 985.717 | 1009.847 | 1124.293 | 1015.010 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 959.389 | 961.413 | 961.451 | 966.882 | 963.020 | 1023.586 | 985.774 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 961.545 | 953.814 | 913.379 | 922.801 | 943.309 | 952.692 | 949.417 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.367 | 6.275 | 8.112 | 6.898 | 8.856 | 16.787 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.120 | 5.398 | 6.470 | 5.802 | 7.809 | 13.110 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 182.566 | 183.994 | 186.171 | 201.384 | 188.479 | 188.617 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 182.785 | 179.988 | 195.687 | 201.098 | 193.010 | 192.225 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 213.347 | 219.049 | 213.075 | 218.409 | 214.996 | 227.099 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 228.374 | 208.970 | 230.592 | 221.231 | 217.202 | 237.023 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 143.693 | 143.653 | 145.386 | 142.983 | 144.507 | 176.423 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 185.676 | 174.632 | 191.810 | 186.273 | 206.371 | 190.073 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 228.370 | 204.923 | 214.894 | 234.499 | 217.220 | 233.215 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.000 | 6.269 | 8.206 | 6.824 | 8.799 | 17.514 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.063 | 5.442 | 6.631 | 5.679 | 7.867 | 13.542 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 20.505 | 20.310 | 20.432 | 20.308 | 22.493 | 40.928 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 19.839 | 19.739 | 19.977 | 19.926 | 21.720 | 39.180 | 34.209 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 20.170 | 20.075 | 20.199 | 20.062 | 21.816 | 40.759 | 38.439 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 19.456 | 19.428 | 19.333 | 19.406 | 21.397 | 29.525 | 36.312 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 9.771 | 9.866 | 9.783 | 9.701 | 13.840 | 17.933 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 9.465 | 9.689 | 9.507 | 9.506 | 13.151 | 17.077 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.489 | 9.796 | 9.589 | 9.610 | 13.315 | 18.697 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 8.771 | 8.894 | 8.848 | 8.673 | 12.882 | 15.954 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 767.180 | 777.791 | 781.985 | 767.958 | 786.979 | 835.402 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 780.522 | 787.704 | 786.808 | 774.396 | 775.858 | 836.474 | 795.099 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 757.862 | 782.261 | 780.881 | 775.005 | 786.005 | 835.380 | 812.440 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 758.033 | 762.087 | 776.413 | 788.753 | 776.924 | 794.658 | 799.052 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 153.279 | 137.960 | 156.043 | 136.144 | 144.070 | 135.209 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 140.151 | 155.005 | 130.744 | 146.180 | 148.388 | 160.003 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 152.495 | 151.332 | 148.692 | 154.250 | 146.656 | 143.935 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 136.293 | 124.305 | 165.016 | 160.531 | 160.605 | 161.513 | — |
