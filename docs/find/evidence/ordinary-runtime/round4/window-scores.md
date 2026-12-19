| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 35/36 | 35/36 |
| Synthetic cold | 28/36 | 34/36 | 28/36 | 32/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 25/36 | 26/36 | 21/36 | 21/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 5/8 | 7/8 | 4/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.522 | 1.483 | 1.503 | 1.457 | 1.559 | 5.078 | — |
| Synthetic warm | kujo-source | all | 1 | 1.192 | 1.158 | 1.160 | 1.148 | 1.271 | 2.841 | 1.441 |
| Synthetic warm | kujo-source | extension | 1 | 1.196 | 1.143 | 1.193 | 1.132 | 1.312 | 3.215 | 1.556 |
| Synthetic warm | kujo-source | regex | 1 | 1.123 | 1.095 | 1.131 | 1.062 | 1.301 | 2.894 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.396 | 1.380 | 1.357 | 1.323 | 1.516 | 3.730 | 1.693 |
| Synthetic warm | kujo-source | sorted | 1 | 2.860 | 2.855 | 2.901 | 2.848 | 3.009 | 4.731 | 3.010 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.112 | 1.067 | 1.109 | 1.069 | 1.353 | 2.632 | 1.454 |
| Synthetic warm | kujo-source | first | 1 | 0.972 | 0.937 | 0.970 | 0.953 | 1.041 | 2.208 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.918 | 0.882 | 0.894 | 0.867 | 0.980 | 1.660 | — |
| Synthetic warm | kujo-source | default | 8 | 1.506 | 1.476 | 1.538 | 1.467 | 2.067 | 6.777 | — |
| Synthetic warm | kujo-source | all | 8 | 1.243 | 1.166 | 1.223 | 1.161 | 1.802 | 4.972 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.193 | 1.159 | 1.186 | 1.140 | 1.785 | 4.782 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.119 | 1.067 | 1.105 | 1.053 | 1.747 | 4.601 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.397 | 1.351 | 1.892 | 1.925 | 1.853 | 5.720 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.848 | 2.774 | 2.833 | 2.825 | 3.460 | 6.512 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.124 | 1.091 | 1.102 | 1.069 | 1.757 | 4.359 | — |
| Synthetic warm | kujo-source | first | 8 | 0.965 | 0.937 | 0.965 | 0.918 | 1.021 | 3.941 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.877 | 0.890 | 0.895 | 0.879 | 0.966 | 1.623 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.954 | 4.898 | 4.997 | 4.936 | 5.330 | 10.734 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.086 | 16.967 | 17.181 | 16.950 | 18.512 | 30.217 | 24.005 |
| Synthetic warm | generated-30000 | extension | 1 | 16.152 | 16.188 | 16.237 | 16.179 | 17.393 | 29.220 | 30.821 |
| Synthetic warm | generated-30000 | regex | 1 | 16.447 | 16.410 | 16.276 | 16.249 | 18.782 | 30.422 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 59.546 | 59.828 | 59.395 | 59.442 | 65.111 | 134.555 | 68.775 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.083 | 25.982 | 26.262 | 26.234 | 27.535 | 38.247 | 31.441 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.920 | 15.685 | 15.842 | 15.678 | 17.680 | 25.841 | 27.229 |
| Synthetic warm | generated-30000 | first | 1 | 0.987 | 0.917 | 0.946 | 0.892 | 1.011 | 2.397 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.895 | 0.866 | 0.867 | 0.860 | 0.939 | 1.590 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.515 | 3.289 | 3.384 | 3.285 | 3.667 | 9.281 | — |
| Synthetic warm | generated-30000 | all | 8 | 7.887 | 8.035 | 7.955 | 7.717 | 8.864 | 16.794 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.298 | 7.335 | 7.421 | 7.339 | 8.242 | 16.552 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.451 | 7.307 | 7.407 | 7.283 | 8.872 | 16.662 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 21.088 | 21.518 | 20.964 | 21.426 | 24.154 | 48.014 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.910 | 18.001 | 17.930 | 18.878 | 19.932 | 26.497 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.059 | 6.961 | 6.924 | 6.958 | 8.246 | 14.362 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.991 | 0.958 | 0.968 | 0.927 | 1.116 | 5.193 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.966 | 0.902 | 0.941 | 0.908 | 1.022 | 1.807 | — |
| Synthetic cold | kujo-source | default | 1 | 13.741 | 13.397 | 14.074 | 12.714 | 14.337 | 27.837 | — |
| Synthetic cold | kujo-source | all | 1 | 9.899 | 9.404 | 9.452 | 8.965 | 11.680 | 19.745 | 11.768 |
| Synthetic cold | kujo-source | extension | 1 | 10.074 | 9.963 | 10.526 | 8.743 | 11.184 | 22.010 | 12.131 |
| Synthetic cold | kujo-source | regex | 1 | 10.431 | 8.174 | 10.620 | 8.629 | 12.097 | 24.192 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.757 | 9.998 | 11.242 | 9.800 | 12.086 | 24.038 | 13.034 |
| Synthetic cold | kujo-source | sorted | 1 | 18.190 | 18.633 | 17.991 | 17.749 | 21.315 | 26.722 | 19.749 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.921 | 8.619 | 9.671 | 8.478 | 12.435 | 21.009 | 11.979 |
| Synthetic cold | kujo-source | first | 1 | 7.655 | 6.465 | 7.263 | 6.224 | 9.459 | 16.883 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.643 | 5.374 | 6.048 | 5.502 | 8.028 | 14.441 | — |
| Synthetic cold | kujo-source | default | 8 | 15.341 | 11.674 | 13.420 | 12.040 | 13.114 | 27.048 | — |
| Synthetic cold | kujo-source | all | 8 | 9.681 | 8.352 | 11.936 | 8.629 | 11.797 | 21.970 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.091 | 9.534 | 10.991 | 8.550 | 10.564 | 22.878 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.443 | 8.116 | 9.489 | 9.580 | 10.655 | 22.586 | — |
| Synthetic cold | kujo-source | metadata | 8 | 11.601 | 10.207 | 10.471 | 8.712 | 11.011 | 22.801 | — |
| Synthetic cold | kujo-source | sorted | 8 | 18.533 | 17.843 | 18.427 | 18.160 | 17.877 | 27.198 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.461 | 8.056 | 9.539 | 8.125 | 11.204 | 22.336 | — |
| Synthetic cold | kujo-source | first | 8 | 8.382 | 6.513 | 7.529 | 6.475 | 9.692 | 19.005 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.809 | 5.547 | 5.939 | 5.644 | 8.015 | 15.488 | — |
| Synthetic cold | generated-30000 | default | 1 | 58.709 | 56.413 | 57.204 | 54.414 | 57.755 | 71.548 | — |
| Synthetic cold | generated-30000 | all | 1 | 120.400 | 122.174 | 125.510 | 112.949 | 124.461 | 147.141 | 129.795 |
| Synthetic cold | generated-30000 | extension | 1 | 122.360 | 127.483 | 122.474 | 123.627 | 122.599 | 143.870 | 150.377 |
| Synthetic cold | generated-30000 | regex | 1 | 127.919 | 121.696 | 121.386 | 117.841 | 123.487 | 147.002 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 334.421 | 331.591 | 338.216 | 343.934 | 338.791 | 437.841 | 352.300 |
| Synthetic cold | generated-30000 | sorted | 1 | 145.255 | 131.761 | 145.809 | 137.628 | 138.511 | 161.474 | 147.337 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 118.615 | 117.300 | 117.409 | 119.414 | 123.740 | 145.925 | 140.182 |
| Synthetic cold | generated-30000 | first | 1 | 7.570 | 6.524 | 7.892 | 6.873 | 9.716 | 19.303 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.132 | 6.295 | 5.666 | 5.516 | 8.281 | 14.361 | — |
| Synthetic cold | generated-30000 | default | 8 | 28.122 | 23.152 | 27.382 | 25.972 | 27.331 | 39.409 | — |
| Synthetic cold | generated-30000 | all | 8 | 31.029 | 29.689 | 30.284 | 29.227 | 34.241 | 54.261 | — |
| Synthetic cold | generated-30000 | extension | 8 | 29.928 | 28.018 | 32.443 | 28.910 | 33.310 | 51.827 | — |
| Synthetic cold | generated-30000 | regex | 8 | 28.925 | 27.722 | 30.284 | 27.691 | 31.385 | 48.760 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 93.331 | 96.769 | 96.711 | 94.176 | 100.318 | 134.246 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 43.718 | 47.731 | 48.771 | 48.193 | 45.981 | 63.322 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 29.920 | 28.883 | 28.998 | 27.428 | 29.540 | 46.871 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.630 | 6.341 | 8.008 | 6.629 | 9.179 | 19.756 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.409 | 5.487 | 5.815 | 5.462 | 8.202 | 15.144 | — |
| Million entries warm | generated-1000000 | default | 1 | 110.682 | 110.752 | 110.941 | 110.724 | 122.638 | 216.046 | — |
| Million entries warm | generated-1000000 | all | 1 | 519.383 | 513.746 | 517.393 | 514.373 | 560.500 | 859.624 | 719.475 |
| Million entries warm | generated-1000000 | extension | 1 | 487.086 | 487.298 | 487.211 | 485.698 | 524.726 | 886.824 | 948.923 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 472.872 | 472.618 | 470.902 | 474.475 | 530.310 | 729.564 | 832.209 |
| Million entries warm | generated-1000000 | default | 8 | 44.545 | 42.995 | 43.993 | 44.798 | 49.999 | 102.078 | — |
| Million entries warm | generated-1000000 | all | 8 | 193.765 | 194.815 | 193.967 | 194.235 | 221.140 | 344.975 | — |
| Million entries warm | generated-1000000 | extension | 8 | 178.817 | 178.694 | 178.083 | 178.650 | 198.147 | 314.870 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 173.048 | 172.940 | 172.730 | 172.585 | 201.153 | 275.290 | — |
| Production warm | linux-6.12 | default | 1 | 79.009 | 79.013 | 79.118 | 79.472 | 83.583 | 138.816 | — |
| Production warm | linux-6.12 | all | 1 | 73.302 | 72.849 | 73.902 | 73.759 | 78.519 | 123.610 | 121.392 |
| Production warm | linux-6.12 | extension | 1 | 70.621 | 70.522 | 70.639 | 70.741 | 74.033 | 107.341 | 142.131 |
| Production warm | linux-6.12 | regex | 1 | 70.780 | 70.821 | 71.062 | 70.767 | 78.743 | 109.775 | — |
| Production warm | linux-6.12 | metadata | 1 | 199.188 | 199.990 | 199.071 | 199.842 | 217.141 | 446.829 | 259.477 |
| Production warm | linux-6.12 | sorted | 1 | 95.859 | 96.271 | 95.936 | 96.017 | 100.596 | 149.146 | 143.836 |
| Production warm | linux-6.12 | traversal-only | 1 | 70.407 | 70.408 | 70.743 | 70.719 | 77.057 | 105.478 | 134.214 |
| Production warm | linux-6.12 | first | 1 | 1.015 | 1.050 | 1.017 | 0.979 | 1.142 | 2.494 | — |
| Production warm | linux-6.12 | startup | 1 | 0.945 | 0.939 | 1.091 | 0.901 | 1.276 | 2.160 | — |
| Production warm | linux-6.12 | default | 8 | 29.998 | 30.183 | 29.929 | 30.421 | 33.969 | 57.031 | — |
| Production warm | linux-6.12 | all | 8 | 28.259 | 27.828 | 27.986 | 27.703 | 31.977 | 49.408 | — |
| Production warm | linux-6.12 | extension | 8 | 26.022 | 25.952 | 25.952 | 26.064 | 29.567 | 44.900 | — |
| Production warm | linux-6.12 | regex | 8 | 26.208 | 26.002 | 26.232 | 25.972 | 30.863 | 46.055 | — |
| Production warm | linux-6.12 | metadata | 8 | 68.524 | 68.596 | 68.001 | 68.286 | 78.348 | 151.441 | — |
| Production warm | linux-6.12 | sorted | 8 | 54.078 | 53.544 | 54.443 | 55.339 | 59.538 | 71.611 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 25.955 | 25.870 | 25.846 | 25.584 | 29.656 | 42.236 | — |
| Production warm | linux-6.12 | first | 8 | 0.948 | 0.919 | 0.940 | 0.892 | 1.036 | 3.498 | — |
| Production warm | linux-6.12 | startup | 8 | 0.878 | 0.857 | 0.882 | 0.853 | 0.966 | 1.582 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 55.458 | 55.527 | 55.533 | 55.706 | 60.730 | 99.635 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 46.867 | 46.961 | 47.164 | 47.149 | 47.930 | 73.924 | 84.150 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 45.310 | 45.268 | 45.531 | 45.432 | 45.808 | 64.277 | 93.047 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 45.334 | 45.546 | 45.707 | 45.359 | 47.524 | 65.061 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 86.029 | 86.655 | 85.455 | 85.405 | 90.605 | 180.939 | 125.499 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 55.977 | 55.907 | 56.609 | 56.019 | 57.024 | 80.463 | 91.536 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 45.594 | 45.447 | 45.523 | 45.679 | 46.876 | 63.493 | 89.376 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.945 | 0.911 | 0.951 | 0.932 | 1.020 | 2.246 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.916 | 0.898 | 0.891 | 0.887 | 1.009 | 1.655 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 22.430 | 22.381 | 22.476 | 22.226 | 26.222 | 42.017 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.064 | 18.203 | 17.935 | 17.925 | 19.734 | 30.184 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.885 | 17.143 | 16.947 | 16.785 | 18.580 | 27.766 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.187 | 17.052 | 17.117 | 17.137 | 19.155 | 28.734 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 30.878 | 30.900 | 30.939 | 30.853 | 35.389 | 64.042 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.309 | 28.557 | 28.251 | 27.910 | 29.904 | 38.593 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.138 | 17.213 | 17.084 | 16.960 | 19.014 | 26.739 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.970 | 0.954 | 0.975 | 0.931 | 1.070 | 3.227 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.903 | 0.892 | 0.912 | 0.879 | 0.960 | 1.657 | — |
| Production cold | linux-6.12 | default | 1 | 1056.796 | 1076.088 | 1085.795 | 1060.241 | 1062.836 | 1272.759 | — |
| Production cold | linux-6.12 | all | 1 | 1044.742 | 1030.940 | 1028.831 | 1055.765 | 1054.273 | 1168.768 | 1108.873 |
| Production cold | linux-6.12 | extension | 1 | 1000.693 | 1008.719 | 1018.061 | 1022.041 | 1018.058 | 1080.831 | 1125.407 |
| Production cold | linux-6.12 | regex | 1 | 1025.813 | 1002.663 | 1029.385 | 1035.294 | 1030.231 | 1095.042 | — |
| Production cold | linux-6.12 | metadata | 1 | 1569.854 | 1575.474 | 1591.329 | 1573.897 | 1599.912 | 2026.850 | 1683.365 |
| Production cold | linux-6.12 | sorted | 1 | 1054.353 | 1030.007 | 1067.303 | 1048.584 | 1057.279 | 1221.781 | 1109.261 |
| Production cold | linux-6.12 | traversal-only | 1 | 1036.236 | 1049.381 | 1030.453 | 1035.733 | 1053.515 | 1086.386 | 1110.578 |
| Production cold | linux-6.12 | first | 1 | 7.921 | 6.997 | 8.333 | 6.742 | 9.992 | 19.222 | — |
| Production cold | linux-6.12 | startup | 1 | 6.010 | 5.704 | 5.855 | 6.094 | 8.166 | 15.071 | — |
| Production cold | linux-6.12 | default | 8 | 305.625 | 319.918 | 308.838 | 304.311 | 326.855 | 355.201 | — |
| Production cold | linux-6.12 | all | 8 | 313.055 | 311.733 | 322.848 | 308.405 | 323.930 | 329.658 | — |
| Production cold | linux-6.12 | extension | 8 | 323.806 | 310.279 | 311.205 | 310.991 | 307.730 | 320.186 | — |
| Production cold | linux-6.12 | regex | 8 | 309.633 | 310.510 | 310.215 | 309.851 | 305.250 | 318.238 | — |
| Production cold | linux-6.12 | metadata | 8 | 352.085 | 341.477 | 344.126 | 345.600 | 358.223 | 433.564 | — |
| Production cold | linux-6.12 | sorted | 8 | 352.472 | 340.544 | 349.478 | 343.793 | 336.514 | 361.335 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 316.912 | 310.807 | 312.555 | 310.431 | 305.917 | 323.417 | — |
| Production cold | linux-6.12 | first | 8 | 8.025 | 6.677 | 7.568 | 7.036 | 9.625 | 19.389 | — |
| Production cold | linux-6.12 | startup | 8 | 6.097 | 5.707 | 5.989 | 5.807 | 8.496 | 14.470 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 909.251 | 914.843 | 897.490 | 899.838 | 902.919 | 990.294 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 888.534 | 877.162 | 892.106 | 878.951 | 873.723 | 972.978 | 938.540 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 874.161 | 860.529 | 891.880 | 887.950 | 874.797 | 915.757 | 966.295 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 902.249 | 861.201 | 887.045 | 895.117 | 869.951 | 922.133 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1030.005 | 1039.637 | 1041.449 | 1044.558 | 1035.708 | 1232.723 | 1099.386 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 918.903 | 897.085 | 896.820 | 914.197 | 895.213 | 989.691 | 970.816 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 873.962 | 853.313 | 872.815 | 868.289 | 884.616 | 919.042 | 936.878 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.265 | 7.197 | 7.894 | 7.403 | 10.300 | 19.423 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.078 | 7.350 | 6.369 | 12.791 | 8.618 | 15.107 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 286.297 | 278.822 | 276.350 | 278.362 | 282.948 | 298.919 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 259.068 | 261.137 | 261.351 | 268.643 | 265.301 | 273.734 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 244.313 | 262.018 | 269.126 | 261.808 | 268.230 | 284.665 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 263.881 | 252.715 | 263.810 | 264.755 | 271.265 | 280.765 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 286.994 | 280.665 | 273.996 | 286.102 | 272.887 | 303.170 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 265.189 | 268.899 | 283.140 | 271.543 | 282.534 | 306.786 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 266.499 | 260.290 | 263.638 | 260.295 | 265.576 | 270.617 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.178 | 7.042 | 7.804 | 6.922 | 10.374 | 19.167 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.605 | 5.844 | 6.407 | 6.041 | 8.929 | 16.010 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 31.464 | 31.420 | 31.700 | 31.559 | 34.292 | 52.055 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 30.759 | 30.733 | 30.747 | 30.548 | 32.626 | 51.479 | 59.790 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 31.255 | 31.591 | 31.446 | 31.238 | 33.366 | 53.130 | 65.388 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 30.478 | 30.524 | 30.786 | 30.595 | 33.097 | 43.710 | 62.875 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 14.116 | 14.110 | 13.543 | 13.558 | 19.304 | 23.277 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 14.102 | 13.974 | 13.464 | 13.175 | 18.665 | 22.954 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.833 | 13.916 | 13.224 | 13.090 | 18.450 | 24.062 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 13.246 | 13.060 | 12.474 | 12.816 | 17.953 | 20.516 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 677.999 | 694.847 | 682.367 | 682.398 | 711.913 | 749.504 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 686.139 | 695.709 | 686.815 | 667.406 | 708.295 | 773.893 | 718.551 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 681.933 | 691.950 | 686.090 | 692.486 | 687.053 | 782.056 | 745.110 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 700.089 | 683.981 | 684.382 | 678.867 | 680.255 | 740.012 | 732.433 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 220.086 | 204.366 | 218.393 | 218.903 | 221.696 | 227.242 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 223.347 | 219.397 | 219.755 | 223.302 | 221.270 | 228.516 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 220.262 | 214.430 | 206.150 | 219.915 | 218.064 | 224.918 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 222.128 | 219.229 | 216.211 | 222.616 | 218.559 | 230.602 | — |
