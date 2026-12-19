| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 34/36 | 36/36 |
| Synthetic cold | 32/36 | 33/36 | 32/36 | 34/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 35/36 | 36/36 |
| Production cold | 23/36 | 26/36 | 24/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 6/8 | 4/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.284 | 1.271 | 1.259 | 1.218 | 1.301 | 4.655 | — |
| Synthetic warm | kujo-source | all | 1 | 0.956 | 0.933 | 0.984 | 0.930 | 1.057 | 2.468 | 1.145 |
| Synthetic warm | kujo-source | extension | 1 | 1.009 | 0.971 | 0.957 | 0.927 | 1.070 | 2.816 | 1.236 |
| Synthetic warm | kujo-source | regex | 1 | 0.909 | 0.840 | 0.850 | 0.834 | 1.026 | 2.413 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.076 | 1.057 | 1.069 | 1.024 | 1.153 | 2.994 | 1.265 |
| Synthetic warm | kujo-source | sorted | 1 | 2.428 | 2.370 | 2.463 | 2.366 | 2.445 | 3.832 | 2.476 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.932 | 0.849 | 0.856 | 0.822 | 1.061 | 2.192 | 1.114 |
| Synthetic warm | kujo-source | first | 1 | 0.770 | 0.732 | 0.763 | 0.727 | 0.815 | 1.802 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.787 | 0.786 | 0.751 | 0.743 | 0.830 | 1.401 | — |
| Synthetic warm | kujo-source | default | 8 | 1.257 | 1.262 | 1.253 | 1.217 | 1.774 | 5.699 | — |
| Synthetic warm | kujo-source | all | 8 | 1.032 | 0.931 | 0.958 | 0.922 | 1.463 | 4.901 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.994 | 0.945 | 1.009 | 0.997 | 1.501 | 5.078 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.831 | 0.841 | 0.847 | 0.837 | 1.472 | 3.869 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.096 | 1.093 | 1.086 | 1.039 | 1.664 | 4.611 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.406 | 2.473 | 2.464 | 2.540 | 2.919 | 5.517 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.905 | 0.860 | 0.881 | 0.862 | 1.541 | 3.730 | — |
| Synthetic warm | kujo-source | first | 8 | 0.775 | 0.741 | 0.753 | 0.721 | 0.831 | 3.239 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.750 | 0.757 | 0.770 | 0.757 | 0.840 | 1.387 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.263 | 3.262 | 3.342 | 3.344 | 3.755 | 10.036 | — |
| Synthetic warm | generated-30000 | all | 1 | 10.935 | 10.928 | 11.080 | 11.025 | 12.097 | 24.554 | 15.695 |
| Synthetic warm | generated-30000 | extension | 1 | 10.628 | 10.419 | 10.897 | 10.902 | 11.514 | 24.605 | 23.080 |
| Synthetic warm | generated-30000 | regex | 1 | 10.556 | 10.363 | 10.582 | 10.502 | 12.705 | 24.622 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 38.663 | 38.957 | 38.966 | 38.928 | 42.086 | 83.166 | 43.886 |
| Synthetic warm | generated-30000 | sorted | 1 | 18.924 | 19.030 | 18.728 | 18.618 | 19.783 | 32.143 | 22.848 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 9.663 | 9.647 | 10.028 | 9.889 | 11.405 | 19.300 | 19.324 |
| Synthetic warm | generated-30000 | first | 1 | 0.773 | 0.720 | 0.734 | 0.717 | 0.805 | 1.939 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.767 | 0.747 | 0.788 | 0.748 | 0.777 | 1.318 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.741 | 2.782 | 2.870 | 2.684 | 2.933 | 8.050 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.762 | 6.316 | 5.733 | 5.679 | 6.579 | 13.848 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.563 | 5.435 | 5.440 | 5.437 | 6.089 | 13.251 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.286 | 5.284 | 5.273 | 5.264 | 6.514 | 13.816 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 12.679 | 12.943 | 13.068 | 13.064 | 14.546 | 30.065 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.823 | 14.585 | 14.634 | 14.459 | 15.336 | 21.887 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.359 | 4.850 | 5.155 | 4.905 | 5.776 | 10.707 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.740 | 0.715 | 0.758 | 0.728 | 0.811 | 3.166 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.814 | 0.756 | 0.768 | 0.755 | 0.846 | 1.343 | — |
| Synthetic cold | kujo-source | default | 1 | 18.662 | 17.814 | 19.143 | 16.918 | 19.173 | 34.833 | — |
| Synthetic cold | kujo-source | all | 1 | 13.678 | 11.525 | 13.503 | 11.567 | 15.389 | 24.840 | 14.947 |
| Synthetic cold | kujo-source | extension | 1 | 14.007 | 12.208 | 13.374 | 11.776 | 15.046 | 27.769 | 15.146 |
| Synthetic cold | kujo-source | regex | 1 | 13.084 | 11.628 | 13.175 | 11.581 | 15.898 | 27.600 | — |
| Synthetic cold | kujo-source | metadata | 1 | 14.342 | 12.843 | 13.810 | 12.662 | 15.879 | 27.414 | 15.940 |
| Synthetic cold | kujo-source | sorted | 1 | 24.296 | 24.171 | 23.976 | 24.335 | 24.668 | 33.777 | 23.839 |
| Synthetic cold | kujo-source | traversal-only | 1 | 14.758 | 13.606 | 14.108 | 12.633 | 15.817 | 26.506 | 15.128 |
| Synthetic cold | kujo-source | first | 1 | 10.772 | 9.073 | 10.747 | 8.643 | 12.997 | 22.500 | — |
| Synthetic cold | kujo-source | startup | 1 | 9.067 | 8.211 | 8.636 | 8.008 | 11.306 | 18.813 | — |
| Synthetic cold | kujo-source | default | 8 | 18.004 | 17.473 | 18.089 | 17.809 | 18.677 | 33.805 | — |
| Synthetic cold | kujo-source | all | 8 | 13.771 | 11.865 | 12.868 | 11.495 | 14.417 | 25.398 | — |
| Synthetic cold | kujo-source | extension | 8 | 13.913 | 12.044 | 13.371 | 11.762 | 14.373 | 27.244 | — |
| Synthetic cold | kujo-source | regex | 8 | 12.828 | 11.796 | 13.004 | 11.315 | 14.503 | 28.338 | — |
| Synthetic cold | kujo-source | metadata | 8 | 14.466 | 12.573 | 13.847 | 12.744 | 13.644 | 27.869 | — |
| Synthetic cold | kujo-source | sorted | 8 | 23.998 | 23.914 | 23.973 | 23.873 | 24.277 | 33.010 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 15.165 | 13.148 | 14.404 | 13.287 | 14.846 | 26.538 | — |
| Synthetic cold | kujo-source | first | 8 | 11.217 | 9.448 | 10.596 | 9.233 | 13.446 | 24.150 | — |
| Synthetic cold | kujo-source | startup | 8 | 8.854 | 8.190 | 8.726 | 7.966 | 11.502 | 18.567 | — |
| Synthetic cold | generated-30000 | default | 1 | 72.592 | 76.018 | 75.252 | 73.478 | 75.251 | 94.358 | — |
| Synthetic cold | generated-30000 | all | 1 | 143.504 | 140.517 | 143.405 | 142.278 | 146.997 | 171.216 | 149.163 |
| Synthetic cold | generated-30000 | extension | 1 | 143.460 | 143.671 | 140.731 | 145.816 | 143.573 | 168.532 | 158.034 |
| Synthetic cold | generated-30000 | regex | 1 | 143.569 | 140.814 | 144.183 | 141.580 | 147.600 | 173.268 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 250.860 | 243.652 | 248.176 | 247.915 | 254.871 | 305.241 | 254.067 |
| Synthetic cold | generated-30000 | sorted | 1 | 160.915 | 156.391 | 164.287 | 157.158 | 160.541 | 184.814 | 167.073 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 142.092 | 143.477 | 144.266 | 142.249 | 147.342 | 164.093 | 153.800 |
| Synthetic cold | generated-30000 | first | 1 | 10.287 | 8.934 | 10.119 | 8.406 | 12.947 | 24.039 | — |
| Synthetic cold | generated-30000 | startup | 1 | 8.393 | 8.019 | 8.540 | 7.404 | 10.997 | 18.358 | — |
| Synthetic cold | generated-30000 | default | 8 | 50.327 | 52.325 | 51.742 | 51.504 | 49.351 | 66.087 | — |
| Synthetic cold | generated-30000 | all | 8 | 57.876 | 55.164 | 59.262 | 55.764 | 65.037 | 73.876 | — |
| Synthetic cold | generated-30000 | extension | 8 | 58.410 | 55.425 | 58.873 | 55.511 | 65.400 | 76.536 | — |
| Synthetic cold | generated-30000 | regex | 8 | 57.030 | 57.473 | 58.932 | 56.153 | 64.452 | 81.115 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 74.696 | 72.320 | 72.103 | 70.242 | 87.637 | 107.006 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 75.034 | 69.640 | 73.988 | 70.037 | 77.801 | 86.665 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 60.104 | 57.295 | 59.798 | 58.277 | 62.983 | 78.840 | — |
| Synthetic cold | generated-30000 | first | 8 | 10.596 | 8.674 | 10.300 | 8.765 | 12.474 | 25.115 | — |
| Synthetic cold | generated-30000 | startup | 8 | 8.438 | 7.776 | 8.410 | 7.656 | 10.980 | 18.329 | — |
| Million entries warm | generated-1000000 | default | 1 | 74.101 | 72.994 | 72.753 | 73.538 | 81.372 | 233.621 | — |
| Million entries warm | generated-1000000 | all | 1 | 427.047 | 430.846 | 421.420 | 421.398 | 460.046 | 813.207 | 563.688 |
| Million entries warm | generated-1000000 | extension | 1 | 315.811 | 312.687 | 316.050 | 316.895 | 337.310 | 684.709 | 706.667 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 302.898 | 300.639 | 301.203 | 303.055 | 341.433 | 538.349 | 603.169 |
| Million entries warm | generated-1000000 | default | 8 | 30.841 | 30.273 | 31.530 | 30.820 | 35.783 | 101.564 | — |
| Million entries warm | generated-1000000 | all | 8 | 230.366 | 229.527 | 239.016 | 230.353 | 248.937 | 361.555 | — |
| Million entries warm | generated-1000000 | extension | 8 | 124.514 | 124.133 | 123.664 | 122.764 | 134.664 | 251.137 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 117.675 | 118.001 | 117.472 | 116.861 | 138.106 | 214.849 | — |
| Production warm | linux-6.12 | default | 1 | 54.855 | 54.886 | 54.849 | 55.222 | 57.945 | 115.787 | — |
| Production warm | linux-6.12 | all | 1 | 49.191 | 49.292 | 49.045 | 49.043 | 53.730 | 102.748 | 75.882 |
| Production warm | linux-6.12 | extension | 1 | 46.551 | 46.675 | 47.066 | 46.960 | 49.123 | 78.575 | 96.671 |
| Production warm | linux-6.12 | regex | 1 | 47.359 | 47.246 | 47.233 | 47.136 | 54.358 | 81.242 | — |
| Production warm | linux-6.12 | metadata | 1 | 130.987 | 129.905 | 130.918 | 130.816 | 141.033 | 290.598 | 161.424 |
| Production warm | linux-6.12 | sorted | 1 | 73.470 | 73.306 | 79.151 | 70.317 | 80.023 | 140.159 | 100.766 |
| Production warm | linux-6.12 | traversal-only | 1 | 46.889 | 46.511 | 46.455 | 46.731 | 51.798 | 77.328 | 88.043 |
| Production warm | linux-6.12 | first | 1 | 0.720 | 0.721 | 0.775 | 0.704 | 0.824 | 1.838 | — |
| Production warm | linux-6.12 | startup | 1 | 0.795 | 0.800 | 0.786 | 0.767 | 0.823 | 1.391 | — |
| Production warm | linux-6.12 | default | 8 | 21.671 | 21.437 | 21.492 | 21.555 | 24.646 | 45.515 | — |
| Production warm | linux-6.12 | all | 8 | 19.836 | 19.796 | 19.851 | 19.522 | 22.325 | 38.890 | — |
| Production warm | linux-6.12 | extension | 8 | 18.318 | 18.260 | 17.982 | 17.892 | 20.413 | 35.525 | — |
| Production warm | linux-6.12 | regex | 8 | 20.124 | 20.051 | 19.962 | 19.157 | 29.445 | 39.834 | — |
| Production warm | linux-6.12 | metadata | 8 | 53.144 | 50.188 | 49.970 | 50.281 | 57.303 | 107.946 | — |
| Production warm | linux-6.12 | sorted | 8 | 42.360 | 42.521 | 42.212 | 42.317 | 46.479 | 58.643 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 17.896 | 17.912 | 18.121 | 17.795 | 21.537 | 32.861 | — |
| Production warm | linux-6.12 | first | 8 | 0.761 | 0.748 | 0.784 | 0.742 | 0.862 | 3.153 | — |
| Production warm | linux-6.12 | startup | 8 | 0.762 | 0.743 | 0.742 | 0.757 | 0.825 | 1.306 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 41.722 | 42.067 | 41.786 | 41.256 | 42.417 | 77.495 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 29.705 | 29.807 | 29.532 | 29.582 | 31.240 | 57.171 | 48.734 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 27.205 | 27.214 | 28.683 | 28.409 | 28.667 | 42.394 | 56.740 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 27.329 | 27.281 | 28.108 | 28.210 | 30.591 | 44.282 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 54.547 | 54.514 | 54.474 | 54.697 | 57.938 | 116.614 | 74.482 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 38.047 | 37.482 | 37.526 | 38.192 | 39.503 | 74.248 | 55.889 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 27.350 | 27.453 | 28.072 | 28.005 | 30.031 | 41.874 | 53.292 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.753 | 0.729 | 0.752 | 0.735 | 0.857 | 1.900 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.763 | 0.759 | 0.762 | 0.769 | 0.805 | 1.308 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 18.390 | 18.605 | 18.125 | 18.102 | 19.800 | 34.123 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 12.337 | 12.373 | 12.690 | 12.902 | 14.108 | 22.593 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.203 | 10.958 | 11.048 | 11.117 | 12.181 | 20.340 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 11.039 | 10.907 | 11.408 | 10.913 | 12.722 | 20.285 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 20.314 | 20.430 | 19.470 | 19.578 | 22.896 | 40.664 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 20.599 | 20.670 | 21.208 | 20.356 | 22.771 | 29.617 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 10.991 | 10.957 | 10.820 | 11.231 | 12.394 | 19.535 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.759 | 0.771 | 0.767 | 0.732 | 0.850 | 3.166 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.788 | 0.777 | 0.779 | 0.755 | 0.837 | 1.419 | — |
| Production cold | linux-6.12 | default | 1 | 1203.776 | 1218.452 | 1216.969 | 1209.595 | 1212.343 | 1393.478 | — |
| Production cold | linux-6.12 | all | 1 | 1212.241 | 1208.860 | 1206.171 | 1208.041 | 1234.858 | 1311.347 | 1240.492 |
| Production cold | linux-6.12 | extension | 1 | 1198.525 | 1196.174 | 1201.163 | 1212.930 | 1219.188 | 1249.811 | 1258.347 |
| Production cold | linux-6.12 | regex | 1 | 1195.041 | 1181.373 | 1199.694 | 1214.295 | 1204.507 | 1254.738 | — |
| Production cold | linux-6.12 | metadata | 1 | 1466.391 | 1452.141 | 1470.317 | 1469.313 | 1476.948 | 1734.197 | 1513.970 |
| Production cold | linux-6.12 | sorted | 1 | 1248.113 | 1251.550 | 1252.142 | 1246.440 | 1256.320 | 1382.950 | 1293.334 |
| Production cold | linux-6.12 | traversal-only | 1 | 1226.106 | 1224.072 | 1224.191 | 1226.774 | 1211.882 | 1278.932 | 1273.793 |
| Production cold | linux-6.12 | first | 1 | 10.706 | 9.076 | 10.405 | 8.647 | 13.161 | 23.728 | — |
| Production cold | linux-6.12 | startup | 1 | 9.058 | 8.309 | 8.908 | 7.993 | 11.408 | 19.097 | — |
| Production cold | linux-6.12 | default | 8 | 380.686 | 378.523 | 380.442 | 377.332 | 381.282 | 413.889 | — |
| Production cold | linux-6.12 | all | 8 | 379.115 | 376.891 | 379.861 | 377.410 | 381.259 | 388.061 | — |
| Production cold | linux-6.12 | extension | 8 | 380.517 | 375.300 | 379.426 | 378.117 | 378.611 | 386.985 | — |
| Production cold | linux-6.12 | regex | 8 | 377.750 | 377.740 | 378.859 | 376.087 | 380.339 | 391.821 | — |
| Production cold | linux-6.12 | metadata | 8 | 386.026 | 381.398 | 384.598 | 382.746 | 385.317 | 398.449 | — |
| Production cold | linux-6.12 | sorted | 8 | 404.928 | 402.034 | 403.750 | 403.266 | 401.570 | 413.457 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 378.913 | 378.498 | 382.113 | 378.658 | 378.661 | 387.278 | — |
| Production cold | linux-6.12 | first | 8 | 11.072 | 9.061 | 10.537 | 8.986 | 13.061 | 24.152 | — |
| Production cold | linux-6.12 | startup | 8 | 9.059 | 8.245 | 8.910 | 7.981 | 12.051 | 18.853 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1070.413 | 1047.340 | 1051.767 | 1043.407 | 1042.467 | 1117.523 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1020.617 | 1011.442 | 1008.086 | 1011.594 | 1006.111 | 1081.833 | 1034.570 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1005.950 | 999.789 | 1009.495 | 1008.119 | 1015.429 | 1033.804 | 1042.459 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1005.839 | 1000.449 | 1004.125 | 1001.501 | 1017.146 | 1043.962 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1073.988 | 1078.106 | 1090.695 | 1085.787 | 1096.162 | 1190.916 | 1107.871 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1019.844 | 1020.217 | 1044.186 | 1020.416 | 1029.152 | 1081.988 | 1046.150 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1020.220 | 1019.426 | 1009.226 | 1015.139 | 1018.010 | 1045.547 | 1049.863 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 11.643 | 9.671 | 11.132 | 9.293 | 13.645 | 23.135 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 9.771 | 8.724 | 9.626 | 8.389 | 12.017 | 19.215 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 330.386 | 329.469 | 330.878 | 326.888 | 326.796 | 338.168 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 322.570 | 318.498 | 321.440 | 316.920 | 317.947 | 331.014 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 321.677 | 318.006 | 319.951 | 318.995 | 320.195 | 329.504 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 319.432 | 317.758 | 318.367 | 319.126 | 321.838 | 331.952 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 323.642 | 321.879 | 323.892 | 318.521 | 321.659 | 329.047 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 336.240 | 330.191 | 333.578 | 333.813 | 334.803 | 346.063 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 318.168 | 321.650 | 322.122 | 320.011 | 320.791 | 331.242 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 11.098 | 9.529 | 10.918 | 9.016 | 13.446 | 24.076 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 8.978 | 8.466 | 9.212 | 8.251 | 12.009 | 18.978 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 18.009 | 18.112 | 17.789 | 17.157 | 19.580 | 38.429 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 17.893 | 18.138 | 16.891 | 16.568 | 19.170 | 37.438 | 31.642 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 16.684 | 16.708 | 17.813 | 17.015 | 19.402 | 37.953 | 36.453 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 16.305 | 16.234 | 16.422 | 16.137 | 17.957 | 26.577 | 33.287 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 9.070 | 9.041 | 9.017 | 8.943 | 12.948 | 17.409 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 8.756 | 8.784 | 8.795 | 8.705 | 12.471 | 16.727 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.193 | 8.912 | 9.016 | 8.862 | 12.802 | 17.879 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 8.440 | 8.275 | 8.316 | 8.474 | 12.244 | 14.872 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 777.488 | 780.622 | 782.684 | 778.847 | 784.266 | 836.649 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 785.107 | 770.672 | 786.062 | 776.210 | 776.590 | 846.896 | 801.312 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 783.978 | 783.524 | 783.882 | 786.970 | 779.548 | 847.036 | 805.345 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 788.605 | 776.464 | 785.829 | 777.339 | 787.539 | 811.068 | 806.046 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 248.370 | 248.427 | 252.479 | 253.060 | 254.599 | 263.447 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 248.971 | 243.715 | 254.035 | 251.286 | 251.280 | 260.240 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 256.215 | 251.965 | 245.457 | 243.172 | 251.883 | 265.569 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 246.968 | 243.979 | 255.921 | 252.203 | 253.343 | 262.883 | — |
