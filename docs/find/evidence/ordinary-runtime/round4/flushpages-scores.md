| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 27/36 | 27/36 | 26/36 | 32/36 |
| Million entries warm | 7/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 23/36 | 26/36 | 27/36 | 21/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 3/8 | 4/8 | 1/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.316 | 1.257 | 1.273 | 1.249 | 1.324 | 4.968 | — |
| Synthetic warm | kujo-source | all | 1 | 0.959 | 0.944 | 0.983 | 0.944 | 1.069 | 2.458 | 1.237 |
| Synthetic warm | kujo-source | extension | 1 | 0.973 | 0.933 | 0.978 | 0.933 | 1.098 | 2.782 | 1.353 |
| Synthetic warm | kujo-source | regex | 1 | 0.928 | 0.892 | 0.921 | 0.866 | 1.096 | 2.392 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.146 | 1.114 | 1.176 | 1.165 | 1.285 | 3.228 | 1.453 |
| Synthetic warm | kujo-source | sorted | 1 | 2.370 | 2.342 | 2.386 | 2.362 | 2.512 | 3.780 | 2.548 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.920 | 0.907 | 0.916 | 0.876 | 1.137 | 2.168 | 1.218 |
| Synthetic warm | kujo-source | first | 1 | 0.811 | 0.780 | 0.818 | 0.795 | 0.894 | 1.841 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.777 | 0.727 | 0.762 | 0.719 | 0.829 | 1.409 | — |
| Synthetic warm | kujo-source | default | 8 | 1.279 | 1.239 | 1.263 | 1.217 | 1.595 | 5.452 | — |
| Synthetic warm | kujo-source | all | 8 | 0.965 | 0.962 | 0.994 | 0.945 | 1.423 | 3.917 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.992 | 0.961 | 1.006 | 0.932 | 1.418 | 4.294 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.945 | 0.906 | 0.935 | 0.886 | 1.406 | 4.744 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.592 | 1.562 | 1.590 | 1.536 | 1.556 | 5.112 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.389 | 2.363 | 2.402 | 2.380 | 2.830 | 6.044 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.925 | 0.911 | 0.924 | 0.906 | 1.464 | 3.666 | — |
| Synthetic warm | kujo-source | first | 8 | 0.784 | 0.786 | 0.811 | 0.781 | 0.876 | 3.081 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.746 | 0.725 | 0.768 | 0.743 | 0.800 | 1.351 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.949 | 3.912 | 3.990 | 3.955 | 4.308 | 9.513 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.139 | 13.124 | 13.218 | 13.169 | 14.571 | 24.776 | 19.914 |
| Synthetic warm | generated-30000 | extension | 1 | 12.560 | 12.549 | 12.570 | 12.568 | 13.621 | 23.625 | 25.155 |
| Synthetic warm | generated-30000 | regex | 1 | 12.554 | 12.649 | 12.539 | 12.504 | 14.734 | 24.414 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 52.282 | 53.292 | 54.044 | 53.170 | 58.163 | 120.993 | 64.523 |
| Synthetic warm | generated-30000 | sorted | 1 | 20.529 | 20.406 | 20.601 | 20.515 | 22.011 | 32.711 | 25.905 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.033 | 12.057 | 12.033 | 11.986 | 13.896 | 20.804 | 21.983 |
| Synthetic warm | generated-30000 | first | 1 | 0.814 | 0.763 | 0.780 | 0.768 | 0.873 | 2.037 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.760 | 0.724 | 0.744 | 0.715 | 0.790 | 1.370 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.632 | 2.543 | 2.688 | 2.635 | 2.910 | 7.223 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.881 | 5.783 | 5.908 | 5.835 | 6.934 | 13.298 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.502 | 5.345 | 5.468 | 5.373 | 6.192 | 12.915 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.525 | 5.412 | 5.428 | 5.354 | 6.617 | 13.174 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 16.812 | 17.515 | 17.289 | 16.959 | 20.554 | 41.252 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.295 | 14.897 | 14.414 | 14.427 | 15.603 | 20.771 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.122 | 5.103 | 5.132 | 5.069 | 5.995 | 11.768 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.812 | 0.769 | 0.794 | 0.767 | 0.855 | 3.020 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.742 | 0.709 | 0.743 | 0.712 | 0.807 | 1.345 | — |
| Synthetic cold | kujo-source | default | 1 | 12.057 | 10.892 | 13.442 | 11.392 | 13.322 | 25.382 | — |
| Synthetic cold | kujo-source | all | 1 | 9.745 | 7.941 | 9.516 | 8.444 | 10.985 | 19.210 | 10.199 |
| Synthetic cold | kujo-source | extension | 1 | 9.327 | 8.159 | 10.434 | 8.846 | 13.476 | 22.195 | 10.448 |
| Synthetic cold | kujo-source | regex | 1 | 9.137 | 7.968 | 9.628 | 8.212 | 11.022 | 22.738 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.919 | 9.364 | 10.833 | 9.385 | 11.280 | 22.695 | 10.991 |
| Synthetic cold | kujo-source | sorted | 1 | 15.351 | 15.129 | 15.884 | 15.505 | 17.006 | 25.376 | 14.711 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.267 | 8.946 | 9.626 | 8.259 | 11.240 | 20.131 | 11.952 |
| Synthetic cold | kujo-source | first | 1 | 7.299 | 6.095 | 7.484 | 6.705 | 11.528 | 17.157 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.252 | 5.008 | 6.221 | 5.090 | 7.523 | 13.790 | — |
| Synthetic cold | kujo-source | default | 8 | 11.361 | 16.898 | 13.042 | 10.719 | 12.745 | 29.429 | — |
| Synthetic cold | kujo-source | all | 8 | 8.734 | 7.567 | 9.719 | 7.989 | 10.273 | 27.352 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.134 | 7.447 | 10.623 | 8.767 | 10.165 | 21.983 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.039 | 7.527 | 10.014 | 7.880 | 10.341 | 32.227 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.634 | 15.163 | 11.001 | 8.509 | 10.451 | 23.624 | — |
| Synthetic cold | kujo-source | sorted | 8 | 17.947 | 15.823 | 15.373 | 15.574 | 15.772 | 25.482 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.765 | 7.198 | 9.257 | 7.964 | 11.008 | 22.841 | — |
| Synthetic cold | kujo-source | first | 8 | 7.249 | 6.221 | 7.758 | 6.464 | 8.842 | 18.065 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.297 | 5.249 | 5.921 | 5.161 | 7.910 | 14.593 | — |
| Synthetic cold | generated-30000 | default | 1 | 52.950 | 123.356 | 51.189 | 58.040 | 50.821 | 111.225 | — |
| Synthetic cold | generated-30000 | all | 1 | 204.009 | 108.834 | 124.747 | 131.070 | 330.435 | 131.833 | 148.922 |
| Synthetic cold | generated-30000 | extension | 1 | 112.990 | 182.749 | 143.461 | 174.790 | 127.118 | 159.932 | 192.483 |
| Synthetic cold | generated-30000 | regex | 1 | 131.070 | 151.452 | 129.373 | 142.465 | 145.672 | 215.682 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 441.474 | 309.638 | 321.215 | 516.214 | 331.973 | 425.471 | 445.863 |
| Synthetic cold | generated-30000 | sorted | 1 | 134.954 | 116.108 | 145.352 | 126.457 | 120.038 | 177.533 | 140.561 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 117.437 | 156.538 | 127.336 | 128.896 | 130.382 | 132.557 | 136.685 |
| Synthetic cold | generated-30000 | first | 1 | 7.226 | 5.723 | 7.158 | 6.037 | 8.981 | 18.628 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.540 | 4.645 | 5.336 | 4.865 | 8.362 | 14.006 | — |
| Synthetic cold | generated-30000 | default | 8 | 24.326 | 22.063 | 30.254 | 26.202 | 49.520 | 40.449 | — |
| Synthetic cold | generated-30000 | all | 8 | 33.470 | 26.014 | 36.410 | 28.968 | 33.244 | 69.034 | — |
| Synthetic cold | generated-30000 | extension | 8 | 33.290 | 25.658 | 28.011 | 27.253 | 27.756 | 56.806 | — |
| Synthetic cold | generated-30000 | regex | 8 | 49.392 | 36.980 | 49.616 | 27.382 | 30.471 | 76.421 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 81.104 | 73.417 | 74.314 | 76.513 | 83.125 | 135.768 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.149 | 37.394 | 41.133 | 44.647 | 47.239 | 73.636 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 46.124 | 53.004 | 26.703 | 26.209 | 39.452 | 44.451 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.110 | 5.724 | 7.721 | 6.273 | 9.370 | 19.580 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.105 | 4.655 | 5.454 | 5.947 | 24.302 | 18.758 | — |
| Million entries warm | generated-1000000 | default | 1 | 86.140 | 86.185 | 86.227 | 87.277 | 96.762 | 198.865 | — |
| Million entries warm | generated-1000000 | all | 1 | 657.879 | 563.280 | 572.192 | 504.659 | 615.322 | 911.818 | 719.992 |
| Million entries warm | generated-1000000 | extension | 1 | 376.128 | 377.898 | 374.283 | 378.649 | 411.616 | 710.360 | 791.842 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 364.343 | 365.468 | 365.239 | 362.646 | 420.621 | 585.181 | 668.284 |
| Million entries warm | generated-1000000 | default | 8 | 31.843 | 31.903 | 31.691 | 31.785 | 36.857 | 80.826 | — |
| Million entries warm | generated-1000000 | all | 8 | 313.599 | 304.125 | 299.112 | 289.224 | 338.158 | 428.180 | — |
| Million entries warm | generated-1000000 | extension | 8 | 129.935 | 130.561 | 130.787 | 130.341 | 148.092 | 237.565 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 125.677 | 127.249 | 125.470 | 125.537 | 149.872 | 209.427 | — |
| Production warm | linux-6.12 | default | 1 | 65.301 | 64.992 | 65.281 | 65.377 | 70.001 | 126.903 | — |
| Production warm | linux-6.12 | all | 1 | 61.146 | 60.633 | 60.698 | 60.506 | 66.566 | 107.363 | 112.196 |
| Production warm | linux-6.12 | extension | 1 | 57.183 | 57.325 | 57.495 | 57.438 | 62.466 | 92.565 | 127.531 |
| Production warm | linux-6.12 | regex | 1 | 57.228 | 56.792 | 57.218 | 57.110 | 65.743 | 93.004 | — |
| Production warm | linux-6.12 | metadata | 1 | 192.458 | 188.759 | 188.479 | 187.713 | 204.858 | 419.266 | 255.608 |
| Production warm | linux-6.12 | sorted | 1 | 78.547 | 78.661 | 78.421 | 78.775 | 84.381 | 137.681 | 128.223 |
| Production warm | linux-6.12 | traversal-only | 1 | 58.295 | 57.782 | 58.591 | 58.262 | 67.772 | 92.657 | 122.164 |
| Production warm | linux-6.12 | first | 1 | 0.813 | 0.782 | 0.799 | 0.759 | 0.890 | 2.056 | — |
| Production warm | linux-6.12 | startup | 1 | 1.705 | 0.762 | 0.830 | 0.743 | 0.900 | 2.659 | — |
| Production warm | linux-6.12 | default | 8 | 23.273 | 23.104 | 23.017 | 22.948 | 27.165 | 45.349 | — |
| Production warm | linux-6.12 | all | 8 | 21.339 | 21.417 | 21.441 | 21.392 | 25.153 | 40.153 | — |
| Production warm | linux-6.12 | extension | 8 | 19.455 | 19.783 | 19.493 | 19.551 | 22.969 | 35.830 | — |
| Production warm | linux-6.12 | regex | 8 | 19.540 | 19.928 | 19.574 | 19.521 | 23.611 | 36.320 | — |
| Production warm | linux-6.12 | metadata | 8 | 59.096 | 58.833 | 59.016 | 59.390 | 70.394 | 133.727 | — |
| Production warm | linux-6.12 | sorted | 8 | 43.612 | 42.835 | 42.309 | 42.582 | 47.420 | 57.786 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 19.324 | 19.477 | 19.553 | 19.420 | 23.045 | 33.349 | — |
| Production warm | linux-6.12 | first | 8 | 0.793 | 0.794 | 0.798 | 0.751 | 0.887 | 3.132 | — |
| Production warm | linux-6.12 | startup | 8 | 0.735 | 0.730 | 0.747 | 0.720 | 0.797 | 1.347 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 47.928 | 47.518 | 47.576 | 47.313 | 51.437 | 83.432 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 39.933 | 40.230 | 39.888 | 39.423 | 41.698 | 65.330 | 81.555 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 37.161 | 37.409 | 38.375 | 38.609 | 39.994 | 56.183 | 87.647 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 38.463 | 38.967 | 38.482 | 38.157 | 41.161 | 56.930 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 78.395 | 78.498 | 79.169 | 79.167 | 84.808 | 164.587 | 125.348 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 46.327 | 46.611 | 46.953 | 46.701 | 49.698 | 83.969 | 87.270 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 36.921 | 36.918 | 37.852 | 37.244 | 40.644 | 55.124 | 84.785 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.812 | 0.778 | 0.793 | 0.759 | 0.888 | 1.915 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.737 | 0.734 | 0.742 | 0.735 | 0.813 | 1.371 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 17.355 | 17.673 | 17.430 | 17.316 | 20.363 | 32.847 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 14.078 | 14.276 | 13.969 | 14.339 | 16.280 | 24.731 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 12.661 | 12.779 | 12.824 | 12.815 | 15.076 | 22.048 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 12.811 | 12.889 | 12.875 | 12.665 | 15.565 | 22.752 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 25.324 | 25.892 | 26.446 | 25.459 | 30.067 | 54.155 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 22.123 | 23.101 | 21.984 | 22.294 | 24.973 | 31.502 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 12.681 | 12.809 | 12.687 | 12.643 | 14.794 | 21.011 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.801 | 0.768 | 0.802 | 0.763 | 0.894 | 5.204 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.738 | 0.737 | 0.741 | 0.721 | 0.813 | 1.413 | — |
| Production cold | linux-6.12 | default | 1 | 1024.799 | 942.652 | 1097.179 | 1380.563 | 1331.524 | 1122.324 | — |
| Production cold | linux-6.12 | all | 1 | 1099.641 | 1158.709 | 1040.219 | 1077.591 | 1199.064 | 1230.018 | 1045.112 |
| Production cold | linux-6.12 | extension | 1 | 1019.821 | 1349.987 | 1053.002 | 973.452 | 926.235 | 1049.328 | 1065.261 |
| Production cold | linux-6.12 | regex | 1 | 1050.816 | 935.869 | 1023.215 | 1023.856 | 1057.603 | 1034.570 | — |
| Production cold | linux-6.12 | metadata | 1 | 1439.617 | 1549.366 | 1560.322 | 1448.610 | 1462.025 | 1954.806 | 1495.248 |
| Production cold | linux-6.12 | sorted | 1 | 1058.506 | 987.543 | 1072.891 | 1056.069 | 1425.982 | 1074.922 | 1156.920 |
| Production cold | linux-6.12 | traversal-only | 1 | 1187.502 | 998.431 | 952.247 | 1044.745 | 1006.642 | 1172.183 | 1049.737 |
| Production cold | linux-6.12 | first | 1 | 6.987 | 6.032 | 7.738 | 6.261 | 9.117 | 17.373 | — |
| Production cold | linux-6.12 | startup | 1 | 4.929 | 4.789 | 5.460 | 4.961 | 7.799 | 13.851 | — |
| Production cold | linux-6.12 | default | 8 | 243.675 | 207.060 | 265.658 | 219.299 | 266.939 | 273.016 | — |
| Production cold | linux-6.12 | all | 8 | 260.737 | 265.335 | 254.720 | 282.165 | 249.953 | 287.748 | — |
| Production cold | linux-6.12 | extension | 8 | 274.898 | 276.164 | 259.851 | 285.812 | 276.697 | 272.781 | — |
| Production cold | linux-6.12 | regex | 8 | 259.701 | 257.001 | 189.978 | 340.209 | 213.447 | 280.057 | — |
| Production cold | linux-6.12 | metadata | 8 | 302.193 | 397.037 | 263.534 | 534.389 | 273.973 | 396.264 | — |
| Production cold | linux-6.12 | sorted | 8 | 278.551 | 206.144 | 269.459 | 260.624 | 275.669 | 285.178 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 259.656 | 263.889 | 309.796 | 228.082 | 268.365 | 276.257 | — |
| Production cold | linux-6.12 | first | 8 | 10.250 | 6.115 | 7.723 | 6.327 | 9.445 | 21.869 | — |
| Production cold | linux-6.12 | startup | 8 | 4.966 | 4.685 | 5.717 | 5.014 | 7.595 | 14.039 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 800.183 | 797.137 | 836.378 | 900.680 | 831.961 | 905.796 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 825.499 | 891.881 | 801.144 | 884.605 | 804.321 | 897.221 | 833.444 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 794.306 | 829.208 | 782.596 | 822.566 | 832.555 | 874.338 | 887.110 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 779.240 | 794.508 | 774.706 | 851.780 | 772.806 | 879.786 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1207.864 | 1327.939 | 1016.202 | 1125.442 | 1019.314 | 1320.992 | 1130.837 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 827.656 | 946.775 | 836.557 | 885.176 | 1029.315 | 1001.703 | 916.710 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 933.982 | 1136.953 | 995.753 | 914.371 | 892.411 | 1038.321 | 993.282 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.264 | 6.325 | 7.874 | 6.556 | 9.274 | 17.868 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.210 | 5.022 | 5.803 | 5.503 | 7.915 | 13.726 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 244.767 | 185.366 | 222.107 | 228.639 | 222.900 | 219.548 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 171.468 | 263.250 | 245.882 | 215.598 | 274.067 | 276.766 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 238.171 | 220.503 | 201.441 | 283.225 | 237.364 | 183.583 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 214.478 | 231.945 | 232.265 | 233.241 | 220.661 | 232.494 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 154.100 | 146.218 | 154.763 | 139.283 | 158.144 | 191.651 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 243.648 | 198.839 | 216.540 | 244.331 | 263.677 | 231.153 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 183.695 | 208.439 | 232.995 | 216.716 | 219.302 | 229.300 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.590 | 6.285 | 8.592 | 6.838 | 9.903 | 19.324 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.305 | 5.056 | 5.950 | 5.393 | 8.016 | 15.011 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 25.887 | 25.815 | 25.779 | 25.623 | 29.394 | 43.927 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 25.367 | 25.415 | 25.461 | 25.248 | 28.560 | 42.805 | 57.920 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 25.304 | 25.617 | 25.525 | 25.459 | 28.647 | 44.279 | 61.482 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 24.677 | 24.850 | 24.865 | 24.661 | 28.544 | 38.117 | 59.622 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.244 | 10.241 | 10.061 | 10.211 | 15.388 | 19.252 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 9.987 | 10.008 | 10.224 | 10.073 | 14.952 | 18.458 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.978 | 9.939 | 10.034 | 10.013 | 14.782 | 19.400 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.621 | 9.493 | 9.553 | 9.521 | 14.478 | 17.433 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 940.276 | 763.846 | 884.891 | 702.821 | 655.402 | 825.560 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 729.557 | 690.182 | 633.918 | 652.957 | 640.054 | 691.295 | 713.282 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 643.521 | 649.878 | 693.384 | 617.229 | 664.363 | 716.783 | 697.671 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 632.724 | 607.978 | 669.075 | 793.985 | 672.755 | 749.029 | 692.509 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 113.252 | 152.826 | 138.376 | 158.875 | 156.758 | 140.379 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 152.227 | 178.936 | 156.034 | 162.526 | 138.294 | 173.086 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 115.143 | 181.194 | 120.970 | 185.678 | 153.764 | 179.616 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 169.912 | 151.890 | 159.456 | 152.043 | 142.335 | 154.796 | — |
