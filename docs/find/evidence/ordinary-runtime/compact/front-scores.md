| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 25/36 | 32/36 | 30/36 | 31/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 35/36 | 34/36 | 35/36 |
| Production cold | 25/36 | 28/36 | 27/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 5/8 | 4/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.477 | 1.433 | 1.481 | 1.424 | 1.577 | 4.985 | — |
| Synthetic warm | kujo-source | all | 1 | 1.185 | 1.117 | 1.138 | 1.096 | 1.239 | 2.717 | 1.402 |
| Synthetic warm | kujo-source | extension | 1 | 1.152 | 1.125 | 1.163 | 1.100 | 1.238 | 3.106 | 1.520 |
| Synthetic warm | kujo-source | regex | 1 | 1.100 | 1.064 | 1.099 | 1.064 | 1.288 | 2.842 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.387 | 1.332 | 1.345 | 1.339 | 1.465 | 3.583 | 1.659 |
| Synthetic warm | kujo-source | sorted | 1 | 2.827 | 2.829 | 2.873 | 2.796 | 3.046 | 4.529 | 2.960 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.103 | 1.073 | 1.135 | 1.083 | 1.317 | 2.580 | 1.414 |
| Synthetic warm | kujo-source | first | 1 | 0.969 | 0.917 | 0.951 | 0.901 | 1.011 | 2.169 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.887 | 0.888 | 0.911 | 0.866 | 0.981 | 1.629 | — |
| Synthetic warm | kujo-source | default | 8 | 1.522 | 1.468 | 1.523 | 1.491 | 1.976 | 6.819 | — |
| Synthetic warm | kujo-source | all | 8 | 1.180 | 1.172 | 1.183 | 1.135 | 1.680 | 4.684 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.169 | 1.153 | 1.205 | 1.129 | 1.742 | 5.640 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.116 | 1.076 | 1.140 | 1.088 | 1.738 | 4.544 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.349 | 1.341 | 1.409 | 1.340 | 1.911 | 5.917 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.892 | 2.884 | 2.886 | 2.821 | 3.427 | 6.425 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.137 | 1.102 | 1.167 | 1.101 | 1.751 | 4.511 | — |
| Synthetic warm | kujo-source | first | 8 | 0.943 | 0.946 | 0.954 | 0.909 | 1.037 | 3.951 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.914 | 0.889 | 0.904 | 0.890 | 0.946 | 1.652 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.013 | 4.980 | 5.029 | 4.987 | 5.381 | 10.896 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.041 | 17.219 | 17.043 | 17.050 | 18.427 | 30.148 | 24.111 |
| Synthetic warm | generated-30000 | extension | 1 | 16.454 | 16.353 | 16.380 | 16.481 | 17.392 | 29.677 | 30.448 |
| Synthetic warm | generated-30000 | regex | 1 | 16.247 | 16.297 | 16.488 | 16.243 | 18.708 | 30.148 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 59.989 | 59.366 | 58.741 | 59.904 | 65.330 | 143.953 | 68.587 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.036 | 26.473 | 25.987 | 26.236 | 27.547 | 38.287 | 31.223 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.828 | 15.732 | 15.944 | 15.824 | 17.643 | 25.879 | 27.225 |
| Synthetic warm | generated-30000 | first | 1 | 0.929 | 0.902 | 0.933 | 0.913 | 0.998 | 2.356 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.896 | 0.874 | 0.897 | 0.860 | 0.969 | 1.643 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.508 | 3.540 | 3.615 | 3.509 | 3.681 | 9.419 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.041 | 8.433 | 8.006 | 7.933 | 9.601 | 16.855 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.317 | 7.381 | 7.460 | 7.395 | 8.161 | 15.965 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.374 | 7.305 | 7.384 | 7.432 | 8.842 | 17.171 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 20.521 | 20.833 | 20.998 | 20.933 | 23.337 | 47.153 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.843 | 18.180 | 18.033 | 17.964 | 19.750 | 26.297 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.000 | 6.940 | 6.982 | 6.962 | 8.075 | 13.340 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.933 | 0.904 | 0.932 | 0.875 | 1.028 | 3.512 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.887 | 0.906 | 0.891 | 0.873 | 0.931 | 1.622 | — |
| Synthetic cold | kujo-source | default | 1 | 14.825 | 13.048 | 13.961 | 13.396 | 15.229 | 28.633 | — |
| Synthetic cold | kujo-source | all | 1 | 10.788 | 10.467 | 10.782 | 10.148 | 12.440 | 22.222 | 13.724 |
| Synthetic cold | kujo-source | extension | 1 | 11.880 | 9.832 | 13.078 | 10.166 | 12.606 | 27.432 | 12.734 |
| Synthetic cold | kujo-source | regex | 1 | 13.006 | 12.962 | 11.461 | 10.523 | 14.358 | 28.417 | — |
| Synthetic cold | kujo-source | metadata | 1 | 12.706 | 11.632 | 12.184 | 11.543 | 13.959 | 24.602 | 14.153 |
| Synthetic cold | kujo-source | sorted | 1 | 18.826 | 18.598 | 19.065 | 18.114 | 19.471 | 29.240 | 17.845 |
| Synthetic cold | kujo-source | traversal-only | 1 | 13.209 | 10.357 | 11.726 | 10.310 | 12.629 | 22.396 | 12.357 |
| Synthetic cold | kujo-source | first | 1 | 8.160 | 6.783 | 8.747 | 7.029 | 9.879 | 17.856 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.949 | 6.235 | 7.084 | 6.461 | 8.484 | 16.532 | — |
| Synthetic cold | kujo-source | default | 8 | 14.184 | 12.590 | 18.003 | 15.967 | 13.790 | 28.220 | — |
| Synthetic cold | kujo-source | all | 8 | 11.150 | 10.010 | 11.255 | 9.741 | 12.357 | 20.320 | — |
| Synthetic cold | kujo-source | extension | 8 | 12.682 | 12.881 | 11.159 | 10.684 | 12.102 | 24.787 | — |
| Synthetic cold | kujo-source | regex | 8 | 11.662 | 9.720 | 10.448 | 11.025 | 12.690 | 23.765 | — |
| Synthetic cold | kujo-source | metadata | 8 | 12.026 | 12.193 | 12.125 | 11.782 | 12.627 | 22.645 | — |
| Synthetic cold | kujo-source | sorted | 8 | 19.127 | 19.549 | 18.117 | 18.676 | 18.541 | 27.791 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 11.766 | 10.653 | 11.703 | 11.753 | 11.736 | 23.415 | — |
| Synthetic cold | kujo-source | first | 8 | 8.593 | 7.284 | 8.010 | 7.248 | 9.918 | 19.846 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.954 | 6.146 | 7.058 | 6.412 | 8.104 | 15.073 | — |
| Synthetic cold | generated-30000 | default | 1 | 57.487 | 61.081 | 62.202 | 60.019 | 65.448 | 76.416 | — |
| Synthetic cold | generated-30000 | all | 1 | 145.339 | 125.362 | 126.050 | 126.035 | 130.123 | 154.235 | 135.821 |
| Synthetic cold | generated-30000 | extension | 1 | 122.625 | 129.543 | 125.544 | 128.225 | 133.987 | 156.262 | 153.622 |
| Synthetic cold | generated-30000 | regex | 1 | 128.093 | 132.528 | 126.434 | 134.882 | 133.601 | 161.961 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 343.993 | 338.219 | 344.855 | 335.881 | 357.248 | 447.310 | 358.175 |
| Synthetic cold | generated-30000 | sorted | 1 | 141.585 | 144.715 | 145.043 | 139.946 | 149.817 | 173.278 | 146.821 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 138.972 | 127.763 | 120.741 | 131.410 | 133.573 | 148.700 | 139.661 |
| Synthetic cold | generated-30000 | first | 1 | 8.405 | 7.028 | 8.486 | 7.338 | 9.843 | 19.497 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.188 | 6.650 | 7.005 | 6.524 | 11.607 | 16.599 | — |
| Synthetic cold | generated-30000 | default | 8 | 31.280 | 26.711 | 29.842 | 28.522 | 29.369 | 48.185 | — |
| Synthetic cold | generated-30000 | all | 8 | 31.782 | 32.141 | 31.901 | 33.800 | 31.719 | 50.944 | — |
| Synthetic cold | generated-30000 | extension | 8 | 35.212 | 31.389 | 31.235 | 29.790 | 30.764 | 50.069 | — |
| Synthetic cold | generated-30000 | regex | 8 | 31.208 | 31.735 | 36.120 | 31.723 | 34.502 | 51.113 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 98.147 | 96.012 | 96.793 | 95.713 | 99.094 | 135.264 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.157 | 46.034 | 46.655 | 45.123 | 47.477 | 59.506 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 33.762 | 31.266 | 32.571 | 30.757 | 33.560 | 48.370 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.584 | 6.733 | 8.015 | 6.931 | 9.702 | 20.146 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.693 | 5.858 | 6.764 | 6.326 | 8.577 | 14.823 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.239 | 110.424 | 110.855 | 110.634 | 123.036 | 211.985 | — |
| Million entries warm | generated-1000000 | all | 1 | 518.241 | 517.273 | 516.893 | 515.549 | 561.850 | 873.543 | 724.676 |
| Million entries warm | generated-1000000 | extension | 1 | 494.681 | 495.391 | 494.345 | 493.298 | 523.847 | 849.882 | 945.778 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 476.714 | 478.575 | 480.572 | 481.005 | 533.637 | 728.590 | 842.362 |
| Million entries warm | generated-1000000 | default | 8 | 42.895 | 42.816 | 42.944 | 43.073 | 49.557 | 99.741 | — |
| Million entries warm | generated-1000000 | all | 8 | 191.139 | 191.850 | 191.900 | 191.438 | 217.107 | 339.257 | — |
| Million entries warm | generated-1000000 | extension | 8 | 181.859 | 181.417 | 182.183 | 180.275 | 198.355 | 309.989 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 175.068 | 175.112 | 175.018 | 174.253 | 199.795 | 274.096 | — |
| Production warm | linux-6.12 | default | 1 | 79.827 | 79.835 | 80.075 | 79.473 | 84.042 | 149.532 | — |
| Production warm | linux-6.12 | all | 1 | 74.252 | 73.966 | 74.778 | 74.489 | 79.567 | 126.436 | 121.938 |
| Production warm | linux-6.12 | extension | 1 | 71.661 | 71.419 | 71.806 | 71.248 | 74.279 | 107.752 | 142.405 |
| Production warm | linux-6.12 | regex | 1 | 71.153 | 71.302 | 71.341 | 71.124 | 78.866 | 110.777 | — |
| Production warm | linux-6.12 | metadata | 1 | 200.948 | 201.649 | 203.034 | 203.472 | 219.265 | 444.812 | 262.673 |
| Production warm | linux-6.12 | sorted | 1 | 96.500 | 96.518 | 96.369 | 96.524 | 101.294 | 142.817 | 141.420 |
| Production warm | linux-6.12 | traversal-only | 1 | 71.149 | 71.239 | 70.982 | 71.077 | 77.010 | 105.421 | 133.780 |
| Production warm | linux-6.12 | first | 1 | 0.954 | 0.934 | 0.968 | 0.904 | 1.019 | 2.290 | — |
| Production warm | linux-6.12 | startup | 1 | 0.894 | 0.895 | 0.904 | 0.885 | 0.935 | 1.615 | — |
| Production warm | linux-6.12 | default | 8 | 30.255 | 29.925 | 30.340 | 29.974 | 33.806 | 56.228 | — |
| Production warm | linux-6.12 | all | 8 | 28.262 | 28.124 | 28.324 | 28.257 | 32.167 | 50.103 | — |
| Production warm | linux-6.12 | extension | 8 | 26.244 | 26.422 | 26.937 | 26.311 | 29.037 | 44.685 | — |
| Production warm | linux-6.12 | regex | 8 | 26.394 | 26.505 | 26.341 | 26.171 | 31.102 | 46.551 | — |
| Production warm | linux-6.12 | metadata | 8 | 69.667 | 70.060 | 69.664 | 70.378 | 78.778 | 153.302 | — |
| Production warm | linux-6.12 | sorted | 8 | 54.464 | 54.363 | 54.248 | 53.340 | 59.008 | 73.295 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.233 | 26.335 | 26.460 | 26.127 | 30.309 | 42.712 | — |
| Production warm | linux-6.12 | first | 8 | 0.956 | 0.939 | 0.951 | 0.923 | 1.024 | 5.084 | — |
| Production warm | linux-6.12 | startup | 8 | 0.899 | 0.883 | 0.915 | 0.864 | 0.955 | 1.615 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 60.760 | 60.632 | 61.117 | 60.539 | 60.976 | 94.637 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 46.913 | 46.941 | 47.288 | 47.063 | 47.856 | 75.741 | 83.891 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 45.871 | 45.913 | 45.821 | 45.918 | 45.496 | 63.620 | 92.447 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 45.170 | 45.150 | 45.556 | 45.275 | 47.266 | 65.679 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 83.604 | 83.712 | 83.916 | 83.973 | 88.397 | 177.341 | 122.751 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 56.083 | 56.023 | 56.056 | 55.839 | 56.643 | 100.828 | 90.802 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 45.223 | 45.104 | 45.430 | 45.893 | 46.674 | 62.391 | 88.746 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.936 | 0.927 | 0.950 | 0.907 | 1.020 | 2.303 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.902 | 0.897 | 0.921 | 0.887 | 0.979 | 1.614 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 24.910 | 24.895 | 24.901 | 24.639 | 26.326 | 40.887 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.195 | 18.427 | 18.096 | 18.255 | 20.310 | 30.231 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.816 | 16.846 | 17.112 | 17.143 | 18.504 | 27.874 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.202 | 17.271 | 17.033 | 17.043 | 19.132 | 28.353 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.016 | 31.200 | 31.353 | 31.177 | 34.707 | 63.686 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 27.747 | 28.599 | 28.125 | 28.155 | 30.650 | 38.593 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.277 | 17.224 | 17.019 | 17.080 | 19.006 | 26.504 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.931 | 0.932 | 0.951 | 0.905 | 1.008 | 3.781 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.930 | 0.911 | 0.912 | 0.874 | 0.963 | 1.654 | — |
| Production cold | linux-6.12 | default | 1 | 1081.050 | 1078.039 | 1048.084 | 1086.933 | 1084.549 | 1256.198 | — |
| Production cold | linux-6.12 | all | 1 | 1073.002 | 1070.334 | 1077.383 | 1093.557 | 1079.956 | 1203.024 | 1137.085 |
| Production cold | linux-6.12 | extension | 1 | 1094.690 | 1057.417 | 1072.680 | 1076.676 | 1062.578 | 1141.660 | 1165.473 |
| Production cold | linux-6.12 | regex | 1 | 1021.227 | 1040.114 | 1035.956 | 1047.456 | 1049.659 | 1099.572 | — |
| Production cold | linux-6.12 | metadata | 1 | 1610.450 | 1619.339 | 1616.863 | 1635.463 | 1646.507 | 2120.820 | 1703.691 |
| Production cold | linux-6.12 | sorted | 1 | 1075.448 | 1065.375 | 1072.012 | 1055.804 | 1103.727 | 1232.193 | 1165.270 |
| Production cold | linux-6.12 | traversal-only | 1 | 1047.997 | 1089.108 | 1064.416 | 1056.051 | 1084.007 | 1130.881 | 1167.874 |
| Production cold | linux-6.12 | first | 1 | 8.511 | 7.020 | 8.702 | 7.234 | 11.066 | 20.425 | — |
| Production cold | linux-6.12 | startup | 1 | 6.887 | 6.386 | 7.050 | 6.356 | 8.886 | 14.763 | — |
| Production cold | linux-6.12 | default | 8 | 319.103 | 309.495 | 306.412 | 310.505 | 316.253 | 356.997 | — |
| Production cold | linux-6.12 | all | 8 | 313.620 | 309.970 | 306.355 | 309.939 | 317.089 | 317.111 | — |
| Production cold | linux-6.12 | extension | 8 | 318.153 | 313.608 | 312.876 | 312.866 | 321.243 | 319.334 | — |
| Production cold | linux-6.12 | regex | 8 | 313.464 | 307.178 | 310.647 | 311.663 | 318.969 | 331.743 | — |
| Production cold | linux-6.12 | metadata | 8 | 348.392 | 343.040 | 342.492 | 343.595 | 357.971 | 428.330 | — |
| Production cold | linux-6.12 | sorted | 8 | 350.838 | 334.978 | 351.748 | 338.606 | 344.032 | 359.202 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 308.820 | 317.665 | 305.011 | 311.838 | 315.542 | 335.900 | — |
| Production cold | linux-6.12 | first | 8 | 8.600 | 7.102 | 8.103 | 7.618 | 9.519 | 19.465 | — |
| Production cold | linux-6.12 | startup | 8 | 6.811 | 6.396 | 7.234 | 6.529 | 8.647 | 14.995 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 972.379 | 950.185 | 931.596 | 987.859 | 933.110 | 1045.265 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 905.943 | 882.213 | 919.722 | 899.034 | 919.420 | 995.861 | 992.345 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 909.202 | 888.046 | 896.332 | 882.437 | 887.977 | 954.303 | 983.029 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 888.043 | 928.296 | 916.975 | 916.835 | 924.861 | 995.015 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1078.044 | 1074.728 | 1094.798 | 1093.915 | 1095.015 | 1256.628 | 1146.646 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 955.274 | 934.493 | 960.434 | 909.425 | 968.645 | 1020.759 | 1047.964 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 929.555 | 923.483 | 955.342 | 929.380 | 930.604 | 954.900 | 965.946 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.906 | 8.778 | 9.043 | 10.023 | 12.178 | 21.810 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.063 | 6.595 | 7.326 | 6.732 | 8.814 | 15.537 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 279.073 | 275.558 | 287.386 | 263.882 | 278.592 | 301.521 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 264.831 | 273.897 | 261.728 | 261.576 | 279.907 | 289.907 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 279.030 | 273.398 | 265.056 | 257.297 | 265.209 | 274.213 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 269.839 | 264.989 | 265.547 | 267.773 | 264.742 | 297.236 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 291.352 | 282.033 | 287.211 | 286.229 | 286.769 | 303.637 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 282.693 | 289.397 | 287.058 | 294.257 | 274.770 | 284.520 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 269.960 | 267.202 | 260.954 | 263.663 | 268.367 | 293.879 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.546 | 7.544 | 8.626 | 7.973 | 10.644 | 21.407 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 8.118 | 6.834 | 7.365 | 7.728 | 9.957 | 15.968 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 30.301 | 30.045 | 30.010 | 29.760 | 32.553 | 50.552 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 30.818 | 30.713 | 30.874 | 30.730 | 32.230 | 50.439 | 59.260 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 30.890 | 30.888 | 30.983 | 31.158 | 32.924 | 52.136 | 64.317 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 30.553 | 30.131 | 30.345 | 29.967 | 32.193 | 42.776 | 61.225 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.398 | 13.455 | 13.519 | 13.106 | 19.072 | 22.870 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.124 | 12.847 | 13.188 | 13.133 | 18.086 | 22.011 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.185 | 13.060 | 13.200 | 13.250 | 18.189 | 23.489 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.925 | 12.691 | 12.941 | 12.671 | 17.933 | 20.288 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 702.531 | 704.625 | 717.593 | 714.964 | 723.899 | 785.025 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 712.074 | 728.756 | 737.716 | 703.868 | 725.566 | 802.005 | 764.670 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 696.146 | 750.717 | 737.694 | 706.554 | 700.563 | 780.020 | 760.435 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 710.910 | 700.395 | 732.500 | 707.588 | 720.632 | 745.119 | 775.867 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 209.745 | 203.219 | 224.373 | 203.518 | 224.802 | 226.362 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 223.984 | 220.218 | 224.984 | 221.242 | 223.833 | 228.439 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 222.237 | 220.370 | 223.709 | 222.590 | 223.993 | 226.039 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 224.773 | 223.847 | 220.140 | 223.913 | 222.200 | 229.758 | — |
