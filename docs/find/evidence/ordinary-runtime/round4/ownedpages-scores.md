| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 35/36 | 35/36 |
| Synthetic cold | 33/36 | 35/36 | 32/36 | 34/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 25/36 | 29/36 | 28/36 | 24/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.563 | 1.453 | 1.487 | 1.443 | 1.556 | 5.077 | — |
| Synthetic warm | kujo-source | all | 1 | 1.130 | 1.095 | 1.143 | 1.094 | 1.247 | 2.745 | 1.405 |
| Synthetic warm | kujo-source | extension | 1 | 1.145 | 1.119 | 1.161 | 1.132 | 1.273 | 3.118 | 1.522 |
| Synthetic warm | kujo-source | regex | 1 | 1.087 | 1.048 | 1.091 | 1.050 | 1.257 | 2.765 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.378 | 1.329 | 1.396 | 1.338 | 1.511 | 3.674 | 1.678 |
| Synthetic warm | kujo-source | sorted | 1 | 2.773 | 2.791 | 2.767 | 2.784 | 2.890 | 4.435 | 2.905 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.089 | 1.051 | 1.082 | 1.050 | 1.310 | 2.552 | 1.408 |
| Synthetic warm | kujo-source | first | 1 | 0.948 | 0.928 | 0.944 | 0.923 | 1.032 | 2.173 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.902 | 0.892 | 0.906 | 0.851 | 0.997 | 1.709 | — |
| Synthetic warm | kujo-source | default | 8 | 1.509 | 1.440 | 1.493 | 1.445 | 1.983 | 6.374 | — |
| Synthetic warm | kujo-source | all | 8 | 1.151 | 1.123 | 1.173 | 1.133 | 1.664 | 4.418 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.169 | 1.128 | 1.165 | 1.142 | 1.711 | 4.679 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.109 | 1.053 | 1.096 | 1.077 | 1.756 | 4.405 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.007 | 1.942 | 1.973 | 1.897 | 1.883 | 5.791 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.826 | 2.795 | 2.814 | 2.786 | 3.436 | 6.246 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.089 | 1.049 | 1.094 | 1.066 | 1.740 | 4.531 | — |
| Synthetic warm | kujo-source | first | 8 | 0.958 | 0.902 | 0.952 | 0.926 | 1.022 | 4.009 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.893 | 0.884 | 0.880 | 0.866 | 0.969 | 1.598 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.897 | 4.844 | 4.950 | 4.924 | 5.275 | 10.544 | — |
| Synthetic warm | generated-30000 | all | 1 | 16.985 | 16.912 | 17.088 | 16.822 | 18.397 | 29.801 | 23.978 |
| Synthetic warm | generated-30000 | extension | 1 | 16.050 | 16.066 | 16.074 | 15.990 | 17.196 | 28.857 | 30.474 |
| Synthetic warm | generated-30000 | regex | 1 | 16.191 | 16.187 | 16.089 | 15.936 | 18.476 | 29.892 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 55.674 | 57.077 | 56.398 | 56.580 | 62.448 | 137.682 | 65.938 |
| Synthetic warm | generated-30000 | sorted | 1 | 25.783 | 25.891 | 25.933 | 25.655 | 27.539 | 37.825 | 31.378 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.676 | 15.498 | 15.742 | 15.601 | 17.802 | 25.733 | 27.471 |
| Synthetic warm | generated-30000 | first | 1 | 0.939 | 0.913 | 0.945 | 0.889 | 0.997 | 2.330 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.867 | 0.890 | 0.871 | 0.876 | 0.945 | 1.561 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.249 | 3.278 | 3.477 | 3.369 | 3.931 | 9.374 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.288 | 7.892 | 7.740 | 7.857 | 8.876 | 17.185 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.167 | 7.154 | 7.214 | 7.231 | 8.111 | 15.866 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.287 | 7.335 | 7.285 | 7.177 | 8.784 | 16.790 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 20.285 | 19.927 | 19.835 | 19.830 | 22.640 | 47.245 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.357 | 17.975 | 17.339 | 17.922 | 19.252 | 24.786 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 6.835 | 6.873 | 6.885 | 6.804 | 8.002 | 14.219 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.964 | 0.911 | 0.941 | 0.921 | 1.025 | 4.919 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.900 | 0.896 | 0.897 | 0.899 | 0.973 | 1.627 | — |
| Synthetic cold | kujo-source | default | 1 | 16.851 | 15.615 | 16.911 | 15.810 | 19.878 | 34.887 | — |
| Synthetic cold | kujo-source | all | 1 | 13.199 | 11.183 | 12.183 | 10.749 | 15.094 | 25.408 | 14.250 |
| Synthetic cold | kujo-source | extension | 1 | 13.203 | 10.690 | 13.111 | 12.708 | 15.237 | 29.004 | 14.480 |
| Synthetic cold | kujo-source | regex | 1 | 12.877 | 11.325 | 12.021 | 10.813 | 14.796 | 28.182 | — |
| Synthetic cold | kujo-source | metadata | 1 | 13.922 | 12.121 | 13.479 | 12.127 | 15.780 | 29.352 | 15.817 |
| Synthetic cold | kujo-source | sorted | 1 | 21.600 | 21.455 | 22.531 | 21.404 | 23.233 | 33.682 | 20.406 |
| Synthetic cold | kujo-source | traversal-only | 1 | 12.589 | 11.196 | 12.267 | 10.336 | 15.620 | 27.734 | 14.525 |
| Synthetic cold | kujo-source | first | 1 | 9.847 | 8.001 | 9.109 | 8.538 | 12.497 | 22.765 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.439 | 7.046 | 7.202 | 6.834 | 10.617 | 19.178 | — |
| Synthetic cold | kujo-source | default | 8 | 16.288 | 14.718 | 15.846 | 14.446 | 17.021 | 35.453 | — |
| Synthetic cold | kujo-source | all | 8 | 12.501 | 9.772 | 11.732 | 9.973 | 13.750 | 25.986 | — |
| Synthetic cold | kujo-source | extension | 8 | 12.039 | 9.727 | 12.802 | 11.371 | 13.063 | 29.599 | — |
| Synthetic cold | kujo-source | regex | 8 | 12.257 | 9.928 | 11.619 | 9.992 | 14.016 | 29.169 | — |
| Synthetic cold | kujo-source | metadata | 8 | 13.852 | 11.066 | 13.362 | 11.213 | 13.903 | 29.755 | — |
| Synthetic cold | kujo-source | sorted | 8 | 21.266 | 21.451 | 21.659 | 21.768 | 21.744 | 33.607 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 12.023 | 10.206 | 11.651 | 10.026 | 13.719 | 26.343 | — |
| Synthetic cold | kujo-source | first | 8 | 9.519 | 8.295 | 9.153 | 8.192 | 11.943 | 24.209 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.468 | 6.987 | 7.053 | 6.915 | 10.353 | 19.293 | — |
| Synthetic cold | generated-30000 | default | 1 | 67.585 | 65.015 | 68.552 | 66.546 | 71.199 | 87.093 | — |
| Synthetic cold | generated-30000 | all | 1 | 134.025 | 128.857 | 132.077 | 128.638 | 139.625 | 165.779 | 143.908 |
| Synthetic cold | generated-30000 | extension | 1 | 136.689 | 135.166 | 135.533 | 132.667 | 134.064 | 165.800 | 167.264 |
| Synthetic cold | generated-30000 | regex | 1 | 133.920 | 135.923 | 134.419 | 131.871 | 136.166 | 163.076 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 340.854 | 338.335 | 342.757 | 338.271 | 349.648 | 450.378 | 351.657 |
| Synthetic cold | generated-30000 | sorted | 1 | 151.618 | 149.441 | 148.792 | 144.742 | 151.724 | 185.398 | 155.601 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 137.198 | 129.984 | 135.814 | 133.819 | 140.026 | 157.802 | 150.337 |
| Synthetic cold | generated-30000 | first | 1 | 9.353 | 7.853 | 9.035 | 8.245 | 12.295 | 24.168 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.116 | 6.509 | 6.786 | 7.110 | 10.476 | 19.568 | — |
| Synthetic cold | generated-30000 | default | 8 | 28.331 | 26.911 | 29.257 | 26.818 | 31.943 | 47.798 | — |
| Synthetic cold | generated-30000 | all | 8 | 34.988 | 31.508 | 35.159 | 32.216 | 34.485 | 53.097 | — |
| Synthetic cold | generated-30000 | extension | 8 | 32.990 | 31.887 | 35.960 | 31.605 | 33.563 | 55.280 | — |
| Synthetic cold | generated-30000 | regex | 8 | 33.525 | 31.136 | 32.209 | 31.397 | 33.915 | 55.617 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 98.027 | 94.899 | 99.072 | 96.342 | 102.659 | 139.220 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.987 | 48.478 | 48.312 | 49.732 | 49.494 | 67.127 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 33.214 | 31.817 | 33.140 | 30.677 | 32.832 | 53.959 | — |
| Synthetic cold | generated-30000 | first | 8 | 9.646 | 8.202 | 9.273 | 8.415 | 12.394 | 24.391 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.841 | 7.373 | 6.840 | 6.871 | 11.659 | 18.972 | — |
| Million entries warm | generated-1000000 | default | 1 | 109.032 | 109.134 | 110.326 | 110.507 | 121.537 | 214.851 | — |
| Million entries warm | generated-1000000 | all | 1 | 518.021 | 516.322 | 518.948 | 515.193 | 565.351 | 899.257 | 737.212 |
| Million entries warm | generated-1000000 | extension | 1 | 485.784 | 486.743 | 486.801 | 486.491 | 528.810 | 849.209 | 946.485 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 473.592 | 474.317 | 473.838 | 473.950 | 537.420 | 733.966 | 844.223 |
| Million entries warm | generated-1000000 | default | 8 | 42.731 | 43.329 | 42.507 | 42.513 | 49.203 | 101.472 | — |
| Million entries warm | generated-1000000 | all | 8 | 191.590 | 190.762 | 191.806 | 190.457 | 217.338 | 338.970 | — |
| Million entries warm | generated-1000000 | extension | 8 | 178.925 | 178.050 | 178.678 | 177.712 | 198.222 | 312.698 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 172.768 | 172.303 | 172.449 | 172.309 | 200.123 | 273.486 | — |
| Production warm | linux-6.12 | default | 1 | 78.497 | 78.138 | 78.328 | 78.123 | 82.634 | 137.112 | — |
| Production warm | linux-6.12 | all | 1 | 72.520 | 72.774 | 72.726 | 72.890 | 77.708 | 125.387 | 121.214 |
| Production warm | linux-6.12 | extension | 1 | 69.673 | 69.348 | 69.416 | 69.096 | 72.296 | 105.997 | 141.222 |
| Production warm | linux-6.12 | regex | 1 | 69.579 | 69.654 | 69.353 | 69.254 | 77.327 | 108.431 | — |
| Production warm | linux-6.12 | metadata | 1 | 198.952 | 198.331 | 198.652 | 199.661 | 217.513 | 444.166 | 258.543 |
| Production warm | linux-6.12 | sorted | 1 | 95.500 | 95.200 | 96.617 | 95.732 | 100.631 | 152.254 | 141.580 |
| Production warm | linux-6.12 | traversal-only | 1 | 69.764 | 69.897 | 69.937 | 70.081 | 76.921 | 105.089 | 134.544 |
| Production warm | linux-6.12 | first | 1 | 0.980 | 0.937 | 0.993 | 0.961 | 1.054 | 2.370 | — |
| Production warm | linux-6.12 | startup | 1 | 0.889 | 0.867 | 0.879 | 0.865 | 0.952 | 1.579 | — |
| Production warm | linux-6.12 | default | 8 | 29.469 | 29.430 | 29.303 | 29.167 | 33.556 | 55.167 | — |
| Production warm | linux-6.12 | all | 8 | 27.667 | 27.409 | 27.478 | 27.270 | 31.222 | 50.087 | — |
| Production warm | linux-6.12 | extension | 8 | 25.443 | 25.507 | 25.400 | 25.215 | 28.617 | 44.250 | — |
| Production warm | linux-6.12 | regex | 8 | 25.959 | 25.601 | 25.792 | 25.812 | 30.241 | 46.157 | — |
| Production warm | linux-6.12 | metadata | 8 | 68.719 | 68.991 | 68.601 | 68.693 | 78.543 | 152.171 | — |
| Production warm | linux-6.12 | sorted | 8 | 53.275 | 52.757 | 54.351 | 53.573 | 61.267 | 72.003 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.036 | 25.708 | 25.411 | 25.203 | 29.631 | 42.274 | — |
| Production warm | linux-6.12 | first | 8 | 0.941 | 0.921 | 0.959 | 0.917 | 1.023 | 3.262 | — |
| Production warm | linux-6.12 | startup | 8 | 0.893 | 0.873 | 0.901 | 0.897 | 0.969 | 1.647 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 54.060 | 54.125 | 54.714 | 54.668 | 60.172 | 93.208 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 45.971 | 45.428 | 45.365 | 44.405 | 45.851 | 73.036 | 81.024 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 42.800 | 43.485 | 43.528 | 43.640 | 43.999 | 60.446 | 92.045 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 41.736 | 41.666 | 41.875 | 41.795 | 44.210 | 60.980 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 84.737 | 84.819 | 83.860 | 84.027 | 89.122 | 181.014 | 124.845 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 55.689 | 55.389 | 55.467 | 55.275 | 56.735 | 95.472 | 90.875 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 43.583 | 43.708 | 44.399 | 43.674 | 45.470 | 61.724 | 88.551 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.956 | 0.905 | 0.947 | 0.913 | 1.015 | 2.252 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.890 | 0.860 | 0.885 | 0.865 | 0.940 | 1.584 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 22.355 | 22.066 | 21.858 | 21.612 | 25.670 | 40.576 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 17.651 | 17.536 | 17.421 | 17.478 | 19.535 | 30.113 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.401 | 16.113 | 16.335 | 16.200 | 18.431 | 27.642 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.001 | 16.569 | 16.579 | 16.660 | 19.096 | 28.220 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 30.185 | 30.374 | 30.015 | 30.104 | 34.357 | 63.875 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 27.644 | 27.502 | 27.595 | 27.504 | 29.915 | 38.334 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 16.410 | 16.282 | 16.280 | 16.180 | 18.454 | 26.334 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.951 | 0.930 | 0.937 | 0.912 | 1.015 | 3.413 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.893 | 0.873 | 0.906 | 0.873 | 0.945 | 1.588 | — |
| Production cold | linux-6.12 | default | 1 | 1103.945 | 1127.704 | 1086.252 | 1124.474 | 1112.574 | 1312.176 | — |
| Production cold | linux-6.12 | all | 1 | 1110.316 | 1105.093 | 1088.933 | 1058.222 | 1100.935 | 1193.740 | 1161.922 |
| Production cold | linux-6.12 | extension | 1 | 1084.101 | 1085.943 | 1073.093 | 1073.665 | 1070.001 | 1139.056 | 1177.001 |
| Production cold | linux-6.12 | regex | 1 | 1092.222 | 1066.456 | 1065.898 | 1082.183 | 1075.499 | 1141.304 | — |
| Production cold | linux-6.12 | metadata | 1 | 1626.287 | 1615.760 | 1638.321 | 1611.038 | 1666.375 | 2051.082 | 1705.590 |
| Production cold | linux-6.12 | sorted | 1 | 1118.650 | 1107.993 | 1130.929 | 1109.786 | 1131.396 | 1282.856 | 1202.037 |
| Production cold | linux-6.12 | traversal-only | 1 | 1092.711 | 1085.867 | 1085.368 | 1100.372 | 1130.388 | 1175.809 | 1200.793 |
| Production cold | linux-6.12 | first | 1 | 9.920 | 8.242 | 9.388 | 8.646 | 12.538 | 23.310 | — |
| Production cold | linux-6.12 | startup | 1 | 7.659 | 7.309 | 7.167 | 7.337 | 10.816 | 19.032 | — |
| Production cold | linux-6.12 | default | 8 | 307.377 | 325.605 | 329.052 | 323.654 | 316.096 | 362.961 | — |
| Production cold | linux-6.12 | all | 8 | 306.283 | 317.659 | 305.807 | 314.302 | 330.030 | 343.718 | — |
| Production cold | linux-6.12 | extension | 8 | 311.603 | 316.473 | 321.420 | 311.691 | 330.116 | 347.877 | — |
| Production cold | linux-6.12 | regex | 8 | 315.206 | 309.278 | 323.841 | 323.160 | 313.706 | 342.041 | — |
| Production cold | linux-6.12 | metadata | 8 | 355.124 | 349.701 | 349.130 | 347.526 | 358.623 | 445.983 | — |
| Production cold | linux-6.12 | sorted | 8 | 358.818 | 351.946 | 353.198 | 351.558 | 358.960 | 369.349 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 315.895 | 313.551 | 304.861 | 303.996 | 317.117 | 344.399 | — |
| Production cold | linux-6.12 | first | 8 | 9.847 | 8.145 | 9.440 | 9.117 | 12.423 | 24.671 | — |
| Production cold | linux-6.12 | startup | 8 | 7.921 | 8.346 | 7.464 | 7.081 | 10.985 | 18.909 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 957.185 | 975.279 | 990.545 | 1010.702 | 990.734 | 1078.454 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 910.794 | 927.159 | 904.637 | 908.813 | 925.224 | 978.566 | 976.771 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 907.354 | 903.150 | 900.826 | 924.523 | 907.142 | 945.498 | 998.337 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 905.445 | 895.250 | 904.094 | 916.667 | 907.034 | 962.488 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1083.736 | 1078.752 | 1098.973 | 1088.997 | 1078.626 | 1277.297 | 1130.784 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 923.885 | 907.950 | 914.450 | 920.879 | 917.037 | 999.572 | 968.798 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 922.585 | 928.275 | 926.813 | 921.712 | 921.675 | 954.363 | 978.898 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 10.381 | 8.758 | 10.115 | 9.805 | 13.031 | 25.239 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.832 | 9.164 | 8.039 | 7.532 | 11.327 | 20.904 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 288.150 | 274.744 | 283.091 | 286.933 | 288.570 | 306.629 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 260.437 | 259.644 | 273.053 | 257.026 | 283.756 | 279.009 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 262.979 | 263.911 | 265.806 | 258.740 | 284.789 | 278.230 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 268.728 | 254.502 | 263.737 | 262.389 | 261.131 | 296.396 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 287.323 | 283.010 | 287.924 | 278.183 | 286.433 | 307.435 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 290.951 | 276.870 | 295.361 | 284.763 | 285.369 | 296.977 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 259.814 | 258.174 | 258.919 | 255.944 | 260.426 | 283.914 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 10.303 | 8.630 | 9.577 | 8.732 | 12.725 | 25.801 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 8.270 | 7.402 | 7.671 | 7.487 | 10.917 | 19.664 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 30.642 | 30.783 | 30.408 | 30.328 | 33.200 | 51.308 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 29.545 | 29.504 | 29.597 | 28.942 | 30.640 | 49.844 | 57.599 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 29.569 | 29.706 | 29.917 | 29.931 | 31.963 | 51.906 | 64.118 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 28.815 | 29.064 | 29.176 | 29.024 | 31.705 | 42.461 | 60.993 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.510 | 13.604 | 13.195 | 13.007 | 18.561 | 22.518 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.510 | 13.512 | 12.709 | 12.659 | 17.692 | 21.913 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.532 | 13.574 | 13.004 | 13.142 | 17.924 | 23.252 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.987 | 12.987 | 12.272 | 12.294 | 17.347 | 20.740 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 703.878 | 706.417 | 726.311 | 731.730 | 722.269 | 799.417 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 706.983 | 709.132 | 717.291 | 715.197 | 720.362 | 778.337 | 750.677 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 735.410 | 716.619 | 716.219 | 709.494 | 714.785 | 814.308 | 789.998 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 708.087 | 738.056 | 715.047 | 707.376 | 718.313 | 749.613 | 752.222 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 216.121 | 203.764 | 207.156 | 217.504 | 218.178 | 231.093 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 211.571 | 212.252 | 216.584 | 208.845 | 219.064 | 221.237 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 204.387 | 205.073 | 215.359 | 209.701 | 218.854 | 225.157 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 203.643 | 208.485 | 214.709 | 218.408 | 217.239 | 220.838 | — |
