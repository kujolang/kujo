| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 22/36 | 31/36 | 26/36 | 32/36 |
| Synthetic cold | 9/36 | 21/36 | 10/36 | 20/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 35/36 | 33/36 | 36/36 |
| Production cold | 15/36 | 28/36 | 19/36 | 21/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 6/8 | 5/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.622 | 1.571 | 1.597 | 1.528 | 1.512 | 5.024 | — |
| Synthetic warm | kujo-source | all | 1 | 1.327 | 1.233 | 1.326 | 1.225 | 1.301 | 2.930 | 1.534 |
| Synthetic warm | kujo-source | extension | 1 | 1.311 | 1.203 | 1.236 | 1.193 | 1.313 | 3.262 | 1.613 |
| Synthetic warm | kujo-source | regex | 1 | 1.437 | 1.258 | 1.262 | 1.239 | 1.435 | 3.207 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.560 | 1.550 | 1.540 | 1.436 | 1.643 | 3.997 | 1.781 |
| Synthetic warm | kujo-source | sorted | 1 | 3.105 | 3.031 | 3.085 | 2.961 | 3.149 | 4.743 | 3.126 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.229 | 1.192 | 1.246 | 1.174 | 1.468 | 2.849 | 1.539 |
| Synthetic warm | kujo-source | first | 1 | 1.118 | 1.077 | 1.059 | 1.019 | 1.080 | 2.347 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.006 | 0.948 | 0.986 | 0.945 | 1.018 | 1.751 | — |
| Synthetic warm | kujo-source | default | 8 | 2.307 | 2.226 | 2.322 | 2.170 | 2.157 | 6.965 | — |
| Synthetic warm | kujo-source | all | 8 | 1.935 | 1.879 | 1.837 | 1.867 | 1.761 | 4.582 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.950 | 1.973 | 1.945 | 1.850 | 1.781 | 5.055 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.927 | 1.885 | 1.915 | 1.867 | 1.874 | 4.830 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.086 | 2.064 | 2.083 | 2.025 | 2.074 | 6.370 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.815 | 3.745 | 3.939 | 3.759 | 3.808 | 7.701 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.879 | 1.818 | 1.906 | 1.812 | 1.871 | 4.640 | — |
| Synthetic warm | kujo-source | first | 8 | 1.095 | 1.054 | 1.097 | 1.011 | 1.119 | 3.787 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.978 | 0.913 | 0.963 | 0.919 | 1.009 | 1.730 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.318 | 5.222 | 5.322 | 5.237 | 5.696 | 11.186 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.663 | 17.634 | 17.601 | 17.642 | 19.256 | 32.338 | 24.937 |
| Synthetic warm | generated-30000 | extension | 1 | 16.792 | 16.792 | 17.056 | 16.869 | 17.792 | 29.787 | 31.368 |
| Synthetic warm | generated-30000 | regex | 1 | 16.911 | 17.066 | 17.091 | 17.019 | 19.411 | 30.641 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 61.264 | 61.476 | 60.915 | 61.268 | 66.621 | 142.098 | 70.056 |
| Synthetic warm | generated-30000 | sorted | 1 | 27.244 | 27.328 | 27.805 | 27.316 | 28.984 | 41.909 | 32.326 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 16.102 | 15.989 | 16.228 | 16.019 | 18.001 | 26.061 | 27.656 |
| Synthetic warm | generated-30000 | first | 1 | 1.055 | 1.004 | 1.030 | 0.960 | 1.046 | 2.504 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.954 | 0.918 | 0.961 | 0.910 | 0.963 | 1.669 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.999 | 3.494 | 3.548 | 3.369 | 3.758 | 9.902 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.177 | 8.954 | 8.642 | 8.566 | 9.434 | 17.260 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.847 | 8.185 | 8.316 | 8.210 | 8.352 | 16.152 | — |
| Synthetic warm | generated-30000 | regex | 8 | 8.351 | 7.886 | 7.856 | 7.682 | 9.145 | 17.756 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 21.951 | 22.658 | 22.238 | 22.086 | 24.782 | 48.778 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.920 | 19.058 | 19.116 | 19.248 | 20.287 | 26.494 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.497 | 7.396 | 7.352 | 7.096 | 8.153 | 13.695 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.091 | 1.005 | 1.046 | 0.989 | 1.096 | 5.197 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.967 | 0.909 | 0.968 | 0.904 | 0.961 | 1.682 | — |
| Synthetic cold | kujo-source | default | 1 | 19.204 | 16.623 | 21.641 | 16.369 | 16.055 | 30.649 | — |
| Synthetic cold | kujo-source | all | 1 | 17.892 | 13.854 | 14.792 | 12.632 | 13.146 | 21.526 | 11.713 |
| Synthetic cold | kujo-source | extension | 1 | 16.044 | 13.351 | 16.275 | 12.172 | 12.994 | 25.000 | 12.409 |
| Synthetic cold | kujo-source | regex | 1 | 16.666 | 14.665 | 19.136 | 14.294 | 12.841 | 24.948 | — |
| Synthetic cold | kujo-source | metadata | 1 | 17.239 | 13.795 | 16.257 | 13.619 | 14.546 | 25.475 | 13.486 |
| Synthetic cold | kujo-source | sorted | 1 | 22.089 | 19.919 | 28.682 | 22.380 | 20.660 | 33.076 | 19.683 |
| Synthetic cold | kujo-source | traversal-only | 1 | 16.462 | 13.261 | 16.362 | 13.987 | 13.987 | 27.799 | 13.033 |
| Synthetic cold | kujo-source | first | 1 | 12.304 | 9.822 | 12.079 | 11.846 | 10.440 | 19.421 | — |
| Synthetic cold | kujo-source | startup | 1 | 8.907 | 7.450 | 9.013 | 8.274 | 9.217 | 15.507 | — |
| Synthetic cold | kujo-source | default | 8 | 20.426 | 15.221 | 17.485 | 15.892 | 15.096 | 29.603 | — |
| Synthetic cold | kujo-source | all | 8 | 14.093 | 11.661 | 13.235 | 11.643 | 11.755 | 24.151 | — |
| Synthetic cold | kujo-source | extension | 8 | 13.789 | 11.849 | 14.526 | 11.567 | 11.047 | 24.405 | — |
| Synthetic cold | kujo-source | regex | 8 | 14.896 | 12.692 | 13.951 | 12.860 | 12.199 | 23.800 | — |
| Synthetic cold | kujo-source | metadata | 8 | 14.371 | 12.076 | 13.410 | 11.442 | 11.525 | 24.878 | — |
| Synthetic cold | kujo-source | sorted | 8 | 21.135 | 20.541 | 20.148 | 21.113 | 18.132 | 27.709 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 14.203 | 12.098 | 16.588 | 11.565 | 13.923 | 22.225 | — |
| Synthetic cold | kujo-source | first | 8 | 13.191 | 11.907 | 13.490 | 10.016 | 9.986 | 21.430 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.957 | 7.257 | 9.358 | 8.081 | 9.459 | 16.437 | — |
| Synthetic cold | generated-30000 | default | 1 | 72.220 | 62.852 | 63.124 | 61.551 | 64.738 | 82.657 | — |
| Synthetic cold | generated-30000 | all | 1 | 144.678 | 133.046 | 130.965 | 139.176 | 136.310 | 166.795 | 143.613 |
| Synthetic cold | generated-30000 | extension | 1 | 127.546 | 136.250 | 130.413 | 124.130 | 124.135 | 168.532 | 147.093 |
| Synthetic cold | generated-30000 | regex | 1 | 134.228 | 132.176 | 134.478 | 128.955 | 125.973 | 160.375 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 346.756 | 344.822 | 346.548 | 349.976 | 355.570 | 448.560 | 357.716 |
| Synthetic cold | generated-30000 | sorted | 1 | 149.789 | 147.271 | 143.930 | 151.622 | 147.923 | 174.485 | 146.715 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 125.498 | 124.795 | 128.493 | 129.413 | 136.739 | 154.637 | 146.617 |
| Synthetic cold | generated-30000 | first | 1 | 12.322 | 9.652 | 12.283 | 9.904 | 10.415 | 20.292 | — |
| Synthetic cold | generated-30000 | startup | 1 | 8.128 | 7.162 | 7.735 | 6.504 | 9.136 | 14.651 | — |
| Synthetic cold | generated-30000 | default | 8 | 29.322 | 27.193 | 28.404 | 26.676 | 26.641 | 46.133 | — |
| Synthetic cold | generated-30000 | all | 8 | 34.084 | 32.545 | 34.780 | 30.935 | 34.709 | 51.146 | — |
| Synthetic cold | generated-30000 | extension | 8 | 33.630 | 32.042 | 33.421 | 30.945 | 33.630 | 48.160 | — |
| Synthetic cold | generated-30000 | regex | 8 | 35.942 | 34.051 | 34.495 | 34.117 | 33.722 | 55.370 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 98.267 | 98.528 | 99.803 | 95.436 | 98.948 | 136.943 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 51.911 | 48.236 | 53.089 | 47.835 | 48.307 | 64.960 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 35.432 | 34.913 | 35.511 | 32.947 | 31.869 | 49.473 | — |
| Synthetic cold | generated-30000 | first | 8 | 11.556 | 9.087 | 11.689 | 9.647 | 9.611 | 21.550 | — |
| Synthetic cold | generated-30000 | startup | 8 | 9.212 | 6.656 | 7.660 | 6.675 | 9.456 | 14.446 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.156 | 110.722 | 110.523 | 110.138 | 122.224 | 217.850 | — |
| Million entries warm | generated-1000000 | all | 1 | 519.050 | 520.107 | 522.543 | 519.840 | 576.623 | 893.697 | 738.546 |
| Million entries warm | generated-1000000 | extension | 1 | 495.915 | 495.690 | 496.648 | 494.654 | 525.486 | 852.444 | 943.194 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 479.196 | 478.796 | 479.468 | 483.455 | 542.493 | 730.896 | 832.112 |
| Million entries warm | generated-1000000 | default | 8 | 43.193 | 42.739 | 43.360 | 43.078 | 49.130 | 100.778 | — |
| Million entries warm | generated-1000000 | all | 8 | 193.369 | 192.414 | 193.601 | 193.184 | 222.745 | 341.148 | — |
| Million entries warm | generated-1000000 | extension | 8 | 182.745 | 183.592 | 182.692 | 186.404 | 198.823 | 313.130 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 174.870 | 175.953 | 175.363 | 175.784 | 199.913 | 273.449 | — |
| Production warm | linux-6.12 | default | 1 | 80.273 | 79.859 | 79.944 | 79.837 | 84.058 | 146.726 | — |
| Production warm | linux-6.12 | all | 1 | 74.681 | 74.739 | 74.719 | 74.732 | 80.012 | 125.748 | 122.832 |
| Production warm | linux-6.12 | extension | 1 | 72.383 | 72.176 | 72.142 | 72.009 | 74.350 | 107.939 | 142.939 |
| Production warm | linux-6.12 | regex | 1 | 71.324 | 71.352 | 71.491 | 71.357 | 78.635 | 110.642 | — |
| Production warm | linux-6.12 | metadata | 1 | 201.626 | 201.322 | 200.951 | 204.597 | 218.437 | 447.028 | 260.651 |
| Production warm | linux-6.12 | sorted | 1 | 96.640 | 95.665 | 97.632 | 98.210 | 101.909 | 163.084 | 142.341 |
| Production warm | linux-6.12 | traversal-only | 1 | 71.223 | 71.132 | 71.672 | 71.393 | 77.416 | 105.736 | 134.429 |
| Production warm | linux-6.12 | first | 1 | 1.031 | 0.961 | 1.037 | 0.980 | 1.023 | 2.295 | — |
| Production warm | linux-6.12 | startup | 1 | 0.925 | 0.893 | 0.931 | 0.916 | 0.976 | 1.648 | — |
| Production warm | linux-6.12 | default | 8 | 30.197 | 30.758 | 30.158 | 30.275 | 33.852 | 55.405 | — |
| Production warm | linux-6.12 | all | 8 | 28.523 | 28.502 | 28.879 | 28.891 | 32.544 | 49.772 | — |
| Production warm | linux-6.12 | extension | 8 | 26.917 | 26.823 | 26.870 | 26.951 | 29.707 | 45.588 | — |
| Production warm | linux-6.12 | regex | 8 | 26.826 | 26.709 | 26.837 | 27.109 | 30.991 | 46.110 | — |
| Production warm | linux-6.12 | metadata | 8 | 69.990 | 70.304 | 69.498 | 71.169 | 78.942 | 152.920 | — |
| Production warm | linux-6.12 | sorted | 8 | 55.604 | 55.610 | 55.963 | 56.102 | 61.798 | 74.177 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.929 | 26.611 | 27.091 | 26.913 | 30.457 | 43.105 | — |
| Production warm | linux-6.12 | first | 8 | 1.059 | 1.010 | 1.045 | 0.997 | 1.069 | 3.461 | — |
| Production warm | linux-6.12 | startup | 8 | 0.933 | 0.908 | 0.930 | 0.898 | 0.987 | 1.667 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 61.814 | 61.605 | 61.557 | 61.472 | 61.544 | 106.455 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 47.381 | 47.325 | 47.741 | 47.406 | 48.049 | 74.603 | 84.659 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 46.202 | 46.134 | 46.137 | 46.129 | 46.319 | 63.964 | 92.908 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 46.481 | 46.430 | 46.430 | 46.062 | 48.258 | 65.771 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 86.723 | 86.300 | 86.951 | 87.443 | 91.443 | 184.133 | 127.409 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 57.016 | 56.784 | 56.605 | 56.457 | 57.488 | 105.120 | 92.304 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 46.047 | 45.776 | 46.113 | 45.904 | 47.650 | 63.503 | 90.205 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.025 | 0.954 | 1.042 | 0.983 | 1.025 | 2.266 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.933 | 0.915 | 0.938 | 0.890 | 0.965 | 1.653 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 24.992 | 24.874 | 25.232 | 25.120 | 26.268 | 41.855 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.436 | 18.344 | 18.507 | 18.233 | 20.048 | 29.603 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 17.389 | 17.251 | 17.381 | 17.232 | 19.013 | 27.474 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.666 | 17.837 | 17.964 | 17.933 | 19.993 | 29.119 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 32.172 | 31.894 | 32.073 | 32.651 | 36.204 | 65.139 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 29.085 | 28.769 | 28.829 | 29.138 | 30.595 | 39.098 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 16.974 | 17.204 | 17.233 | 17.247 | 18.941 | 27.070 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.023 | 0.957 | 1.024 | 0.965 | 1.049 | 3.691 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.946 | 0.909 | 0.938 | 0.899 | 0.994 | 1.691 | — |
| Production cold | linux-6.12 | default | 1 | 1122.602 | 1071.415 | 1083.812 | 1051.803 | 1087.947 | 1253.512 | — |
| Production cold | linux-6.12 | all | 1 | 1087.674 | 1054.842 | 1095.076 | 1098.804 | 1059.111 | 1220.885 | 1139.716 |
| Production cold | linux-6.12 | extension | 1 | 1118.804 | 1073.699 | 1059.658 | 1075.211 | 1113.340 | 1107.565 | 1192.776 |
| Production cold | linux-6.12 | regex | 1 | 1132.381 | 1096.666 | 1146.579 | 1122.094 | 1151.121 | 1209.390 | — |
| Production cold | linux-6.12 | metadata | 1 | 1633.455 | 1627.602 | 1676.914 | 1681.349 | 1694.321 | 2102.968 | 1768.370 |
| Production cold | linux-6.12 | sorted | 1 | 1139.437 | 1134.357 | 1201.515 | 1182.911 | 1141.142 | 1311.041 | 1280.245 |
| Production cold | linux-6.12 | traversal-only | 1 | 1096.230 | 1098.667 | 1121.667 | 1109.196 | 1086.916 | 1156.718 | 1185.633 |
| Production cold | linux-6.12 | first | 1 | 13.258 | 9.492 | 13.408 | 11.989 | 11.333 | 20.565 | — |
| Production cold | linux-6.12 | startup | 1 | 8.943 | 7.121 | 8.414 | 7.630 | 9.655 | 17.438 | — |
| Production cold | linux-6.12 | default | 8 | 312.278 | 313.217 | 313.610 | 304.093 | 328.650 | 359.545 | — |
| Production cold | linux-6.12 | all | 8 | 311.921 | 315.685 | 322.952 | 306.390 | 324.216 | 336.267 | — |
| Production cold | linux-6.12 | extension | 8 | 329.984 | 315.799 | 313.425 | 329.677 | 320.734 | 346.452 | — |
| Production cold | linux-6.12 | regex | 8 | 321.753 | 317.709 | 305.696 | 324.880 | 317.595 | 341.202 | — |
| Production cold | linux-6.12 | metadata | 8 | 362.140 | 354.903 | 359.592 | 346.338 | 365.509 | 447.997 | — |
| Production cold | linux-6.12 | sorted | 8 | 358.652 | 353.838 | 357.517 | 354.853 | 348.974 | 363.194 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 326.694 | 307.787 | 309.826 | 319.705 | 309.979 | 319.170 | — |
| Production cold | linux-6.12 | first | 8 | 11.796 | 11.145 | 13.074 | 10.040 | 10.653 | 19.861 | — |
| Production cold | linux-6.12 | startup | 8 | 10.116 | 7.022 | 8.995 | 7.979 | 9.695 | 16.515 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 993.623 | 958.007 | 979.786 | 967.318 | 979.466 | 1050.868 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 904.567 | 914.325 | 888.925 | 903.433 | 929.900 | 980.801 | 983.459 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 946.652 | 944.738 | 949.562 | 952.770 | 909.183 | 957.717 | 1039.763 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 934.880 | 930.487 | 943.615 | 925.516 | 896.218 | 964.474 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1104.893 | 1071.681 | 1093.108 | 1080.176 | 1124.661 | 1245.067 | 1130.606 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 956.413 | 955.202 | 934.146 | 958.702 | 974.809 | 1057.712 | 1025.271 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 920.095 | 928.943 | 930.556 | 929.094 | 909.852 | 994.428 | 983.324 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 12.449 | 10.407 | 11.921 | 10.599 | 10.502 | 21.377 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 9.056 | 7.828 | 9.380 | 6.945 | 9.940 | 15.827 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 270.851 | 278.014 | 290.323 | 287.379 | 286.605 | 301.419 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 278.210 | 257.810 | 259.125 | 263.280 | 270.878 | 284.063 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 260.060 | 270.210 | 270.540 | 265.248 | 272.365 | 293.339 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 268.359 | 265.177 | 283.273 | 260.709 | 266.898 | 279.471 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 273.716 | 282.673 | 287.888 | 283.773 | 282.740 | 302.622 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 282.007 | 287.201 | 286.558 | 292.001 | 280.346 | 302.943 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 269.838 | 261.488 | 265.369 | 261.451 | 264.887 | 290.729 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 12.574 | 9.890 | 11.934 | 10.006 | 10.160 | 22.437 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 8.563 | 7.110 | 7.986 | 7.141 | 9.100 | 15.005 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 32.892 | 32.717 | 32.826 | 32.474 | 35.260 | 53.253 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 31.378 | 31.762 | 31.899 | 31.471 | 33.567 | 51.752 | 60.747 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 32.028 | 32.079 | 32.146 | 31.910 | 33.986 | 53.485 | 65.617 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 31.325 | 30.928 | 31.463 | 31.473 | 33.777 | 44.203 | 63.605 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 14.124 | 13.991 | 14.167 | 13.774 | 19.389 | 23.038 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.915 | 13.712 | 13.778 | 13.810 | 18.495 | 22.875 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.800 | 13.781 | 13.816 | 13.686 | 18.593 | 23.994 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.598 | 12.933 | 12.609 | 12.782 | 18.347 | 21.239 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 693.758 | 716.041 | 717.483 | 711.658 | 708.107 | 790.894 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 707.852 | 703.190 | 722.256 | 699.723 | 724.809 | 772.591 | 759.521 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 706.810 | 700.227 | 719.527 | 732.724 | 717.073 | 782.608 | 758.701 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 697.999 | 697.409 | 720.667 | 725.101 | 716.106 | 736.926 | 768.724 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 221.855 | 220.901 | 224.296 | 223.308 | 224.478 | 227.191 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 193.184 | 215.936 | 218.053 | 200.607 | 223.794 | 225.858 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 212.759 | 220.348 | 209.059 | 191.947 | 216.368 | 220.101 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 217.012 | 210.647 | 212.378 | 190.565 | 217.852 | 224.387 | — |
