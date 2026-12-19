| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 26/36 | 31/36 | 27/36 | 31/36 |
| Synthetic cold | 5/36 | 16/36 | 6/36 | 16/36 |
| Million entries warm | 7/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 36/36 | 33/36 | 35/36 |
| Production cold | 18/36 | 24/36 | 20/36 | 27/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 3/8 | 4/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.596 | 1.529 | 1.605 | 1.535 | 1.513 | 4.936 | — |
| Synthetic warm | kujo-source | all | 1 | 1.228 | 1.154 | 1.227 | 1.152 | 1.270 | 2.746 | 1.439 |
| Synthetic warm | kujo-source | extension | 1 | 1.227 | 1.177 | 1.228 | 1.187 | 1.268 | 3.077 | 1.528 |
| Synthetic warm | kujo-source | regex | 1 | 1.176 | 1.120 | 1.213 | 1.138 | 1.255 | 2.790 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.480 | 1.384 | 1.424 | 1.357 | 1.461 | 3.666 | 1.633 |
| Synthetic warm | kujo-source | sorted | 1 | 2.871 | 2.800 | 2.842 | 2.801 | 2.827 | 4.303 | 2.893 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.190 | 1.179 | 1.180 | 1.095 | 1.300 | 2.556 | 1.401 |
| Synthetic warm | kujo-source | first | 1 | 1.006 | 0.942 | 1.037 | 0.939 | 1.000 | 2.107 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.909 | 0.877 | 0.912 | 0.886 | 0.931 | 1.586 | — |
| Synthetic warm | kujo-source | default | 8 | 2.218 | 2.044 | 2.157 | 2.049 | 2.111 | 6.403 | — |
| Synthetic warm | kujo-source | all | 8 | 1.781 | 1.735 | 1.771 | 1.761 | 1.689 | 4.423 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.837 | 1.717 | 1.821 | 1.774 | 1.653 | 5.222 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.789 | 1.636 | 1.799 | 1.679 | 1.801 | 4.405 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.885 | 1.815 | 1.924 | 1.836 | 1.821 | 5.626 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.637 | 3.480 | 3.603 | 3.462 | 3.352 | 6.951 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.763 | 1.723 | 1.772 | 1.732 | 1.883 | 4.389 | — |
| Synthetic warm | kujo-source | first | 8 | 1.013 | 0.964 | 1.020 | 0.952 | 1.009 | 3.883 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.910 | 0.868 | 0.919 | 0.870 | 0.929 | 1.616 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.019 | 4.902 | 5.010 | 4.887 | 5.193 | 10.483 | — |
| Synthetic warm | generated-30000 | all | 1 | 16.671 | 16.810 | 16.974 | 16.860 | 18.089 | 28.995 | 23.222 |
| Synthetic warm | generated-30000 | extension | 1 | 16.339 | 16.157 | 16.231 | 16.160 | 16.999 | 29.504 | 30.179 |
| Synthetic warm | generated-30000 | regex | 1 | 16.123 | 16.063 | 16.141 | 15.901 | 18.313 | 29.605 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 57.146 | 56.689 | 55.493 | 56.632 | 62.820 | 129.853 | 65.362 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.149 | 26.036 | 26.217 | 25.819 | 27.184 | 38.029 | 31.435 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.909 | 15.764 | 15.708 | 15.637 | 17.415 | 25.280 | 27.087 |
| Synthetic warm | generated-30000 | first | 1 | 1.005 | 0.939 | 1.004 | 0.943 | 1.005 | 2.302 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.910 | 0.858 | 0.950 | 0.890 | 0.971 | 1.626 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.291 | 3.325 | 3.343 | 3.283 | 3.708 | 9.610 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.257 | 8.309 | 8.195 | 7.777 | 8.876 | 16.620 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.677 | 7.749 | 7.773 | 7.493 | 8.081 | 15.571 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.992 | 7.577 | 7.823 | 7.540 | 8.797 | 16.347 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 20.439 | 20.193 | 21.179 | 20.813 | 23.215 | 46.782 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.366 | 18.828 | 18.050 | 17.852 | 18.666 | 25.371 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.182 | 7.468 | 7.161 | 7.005 | 7.991 | 13.767 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.012 | 0.960 | 1.017 | 0.950 | 1.022 | 5.023 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.923 | 0.877 | 0.928 | 0.883 | 0.945 | 1.630 | — |
| Synthetic cold | kujo-source | default | 1 | 22.227 | 18.927 | 22.594 | 19.124 | 17.584 | 34.050 | — |
| Synthetic cold | kujo-source | all | 1 | 18.087 | 13.861 | 17.191 | 14.021 | 13.844 | 24.426 | 13.553 |
| Synthetic cold | kujo-source | extension | 1 | 17.311 | 14.202 | 16.597 | 13.822 | 14.964 | 27.247 | 14.907 |
| Synthetic cold | kujo-source | regex | 1 | 17.602 | 15.167 | 18.960 | 16.235 | 14.542 | 27.711 | — |
| Synthetic cold | kujo-source | metadata | 1 | 18.233 | 14.815 | 17.572 | 15.128 | 14.831 | 27.733 | 14.653 |
| Synthetic cold | kujo-source | sorted | 1 | 24.831 | 22.003 | 24.589 | 21.703 | 21.845 | 32.855 | 20.793 |
| Synthetic cold | kujo-source | traversal-only | 1 | 23.539 | 14.355 | 17.999 | 15.397 | 15.026 | 25.227 | 15.030 |
| Synthetic cold | kujo-source | first | 1 | 15.351 | 11.872 | 14.716 | 12.252 | 11.826 | 21.711 | — |
| Synthetic cold | kujo-source | startup | 1 | 9.061 | 7.971 | 9.300 | 7.764 | 10.279 | 18.457 | — |
| Synthetic cold | kujo-source | default | 8 | 21.719 | 17.886 | 21.273 | 18.429 | 17.514 | 33.940 | — |
| Synthetic cold | kujo-source | all | 8 | 17.627 | 13.900 | 16.161 | 13.618 | 13.092 | 25.429 | — |
| Synthetic cold | kujo-source | extension | 8 | 16.896 | 13.622 | 16.418 | 13.890 | 13.653 | 28.432 | — |
| Synthetic cold | kujo-source | regex | 8 | 17.443 | 13.782 | 17.805 | 14.935 | 13.339 | 28.259 | — |
| Synthetic cold | kujo-source | metadata | 8 | 16.989 | 13.676 | 16.904 | 13.697 | 13.591 | 27.511 | — |
| Synthetic cold | kujo-source | sorted | 8 | 25.033 | 21.547 | 24.652 | 21.991 | 22.373 | 32.065 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 17.945 | 13.995 | 17.250 | 14.223 | 13.879 | 27.249 | — |
| Synthetic cold | kujo-source | first | 8 | 15.170 | 11.628 | 14.547 | 12.031 | 11.549 | 23.287 | — |
| Synthetic cold | kujo-source | startup | 8 | 9.489 | 7.721 | 9.427 | 7.889 | 10.442 | 18.339 | — |
| Synthetic cold | generated-30000 | default | 1 | 70.144 | 66.642 | 71.493 | 65.047 | 66.363 | 89.043 | — |
| Synthetic cold | generated-30000 | all | 1 | 143.776 | 138.178 | 141.157 | 134.940 | 141.391 | 163.022 | 145.861 |
| Synthetic cold | generated-30000 | extension | 1 | 136.859 | 134.598 | 133.836 | 130.478 | 133.769 | 158.163 | 151.558 |
| Synthetic cold | generated-30000 | regex | 1 | 131.560 | 130.479 | 134.640 | 137.081 | 133.909 | 164.156 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 340.095 | 334.089 | 339.395 | 332.681 | 339.177 | 445.915 | 342.706 |
| Synthetic cold | generated-30000 | sorted | 1 | 150.569 | 146.804 | 152.675 | 145.947 | 146.524 | 169.636 | 148.179 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 131.758 | 130.786 | 136.673 | 129.790 | 131.708 | 153.964 | 144.705 |
| Synthetic cold | generated-30000 | first | 1 | 14.426 | 11.200 | 14.002 | 11.523 | 11.732 | 24.342 | — |
| Synthetic cold | generated-30000 | startup | 1 | 9.200 | 7.306 | 9.096 | 7.393 | 9.990 | 18.009 | — |
| Synthetic cold | generated-30000 | default | 8 | 31.778 | 29.571 | 32.580 | 29.437 | 28.290 | 45.474 | — |
| Synthetic cold | generated-30000 | all | 8 | 36.889 | 33.847 | 36.215 | 33.672 | 32.967 | 51.522 | — |
| Synthetic cold | generated-30000 | extension | 8 | 37.133 | 33.236 | 36.622 | 33.900 | 32.605 | 56.513 | — |
| Synthetic cold | generated-30000 | regex | 8 | 36.931 | 34.712 | 38.295 | 34.905 | 34.309 | 52.936 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 102.003 | 97.302 | 101.460 | 96.993 | 101.701 | 139.719 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 51.925 | 49.182 | 51.558 | 48.354 | 48.268 | 64.646 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 38.350 | 33.877 | 36.927 | 33.720 | 32.664 | 50.246 | — |
| Synthetic cold | generated-30000 | first | 8 | 15.499 | 11.258 | 14.475 | 11.559 | 11.582 | 23.715 | — |
| Synthetic cold | generated-30000 | startup | 8 | 9.086 | 7.493 | 8.655 | 7.837 | 10.364 | 17.933 | — |
| Million entries warm | generated-1000000 | default | 1 | 109.958 | 109.890 | 110.007 | 109.438 | 122.064 | 214.678 | — |
| Million entries warm | generated-1000000 | all | 1 | 660.927 | 517.132 | 517.825 | 517.107 | 560.571 | 868.345 | 723.167 |
| Million entries warm | generated-1000000 | extension | 1 | 491.732 | 494.404 | 491.970 | 491.714 | 519.314 | 829.571 | 941.819 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 476.206 | 474.856 | 475.656 | 475.250 | 537.053 | 732.190 | 832.974 |
| Million entries warm | generated-1000000 | default | 8 | 42.344 | 42.461 | 42.653 | 42.006 | 49.091 | 99.689 | — |
| Million entries warm | generated-1000000 | all | 8 | 191.017 | 193.824 | 191.646 | 193.204 | 217.970 | 338.944 | — |
| Million entries warm | generated-1000000 | extension | 8 | 181.340 | 181.431 | 181.258 | 181.064 | 199.882 | 309.955 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 174.447 | 173.584 | 176.153 | 175.605 | 198.867 | 274.764 | — |
| Production warm | linux-6.12 | default | 1 | 78.671 | 78.751 | 79.235 | 78.719 | 82.660 | 148.018 | — |
| Production warm | linux-6.12 | all | 1 | 73.275 | 73.634 | 73.732 | 73.399 | 77.840 | 136.097 | 121.207 |
| Production warm | linux-6.12 | extension | 1 | 70.402 | 70.337 | 70.836 | 70.599 | 73.321 | 106.634 | 140.956 |
| Production warm | linux-6.12 | regex | 1 | 69.797 | 69.745 | 70.374 | 70.390 | 78.096 | 109.025 | — |
| Production warm | linux-6.12 | metadata | 1 | 200.606 | 201.220 | 202.195 | 200.628 | 218.517 | 443.850 | 260.003 |
| Production warm | linux-6.12 | sorted | 1 | 96.470 | 96.129 | 96.130 | 97.289 | 100.429 | 190.962 | 148.263 |
| Production warm | linux-6.12 | traversal-only | 1 | 69.747 | 69.766 | 70.214 | 69.761 | 76.248 | 104.430 | 133.545 |
| Production warm | linux-6.12 | first | 1 | 1.025 | 0.943 | 1.018 | 0.947 | 1.012 | 2.272 | — |
| Production warm | linux-6.12 | startup | 1 | 0.931 | 0.881 | 0.937 | 0.884 | 0.949 | 1.603 | — |
| Production warm | linux-6.12 | default | 8 | 30.077 | 29.874 | 29.703 | 29.865 | 33.318 | 55.769 | — |
| Production warm | linux-6.12 | all | 8 | 28.042 | 28.307 | 28.131 | 27.890 | 31.511 | 49.534 | — |
| Production warm | linux-6.12 | extension | 8 | 26.130 | 25.993 | 26.250 | 26.078 | 29.142 | 45.124 | — |
| Production warm | linux-6.12 | regex | 8 | 26.048 | 25.978 | 26.235 | 25.934 | 30.369 | 45.573 | — |
| Production warm | linux-6.12 | metadata | 8 | 69.517 | 68.988 | 70.175 | 69.069 | 78.023 | 151.396 | — |
| Production warm | linux-6.12 | sorted | 8 | 53.985 | 53.591 | 54.491 | 54.519 | 59.568 | 72.700 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.308 | 26.076 | 26.038 | 25.852 | 29.378 | 42.396 | — |
| Production warm | linux-6.12 | first | 8 | 1.004 | 0.951 | 1.007 | 0.959 | 1.020 | 3.049 | — |
| Production warm | linux-6.12 | startup | 8 | 0.895 | 0.841 | 0.906 | 0.868 | 0.936 | 1.579 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 58.047 | 58.289 | 58.627 | 58.821 | 58.655 | 92.418 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 44.690 | 44.754 | 45.649 | 44.128 | 45.447 | 73.777 | 80.203 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 43.123 | 42.618 | 43.170 | 42.904 | 42.995 | 60.345 | 88.358 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 44.293 | 43.984 | 44.555 | 44.399 | 46.266 | 63.601 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 85.637 | 85.220 | 85.357 | 84.975 | 90.207 | 180.693 | 125.398 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 55.535 | 55.684 | 55.937 | 55.437 | 56.821 | 109.173 | 92.076 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 44.443 | 44.502 | 44.626 | 44.365 | 45.724 | 61.786 | 87.633 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.020 | 0.956 | 1.012 | 0.955 | 1.022 | 2.252 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.917 | 0.889 | 0.931 | 0.894 | 0.966 | 1.622 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 24.459 | 24.741 | 24.747 | 24.815 | 26.285 | 41.089 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 17.892 | 17.854 | 18.043 | 17.789 | 19.438 | 29.711 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.716 | 16.642 | 16.728 | 16.628 | 18.046 | 26.936 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 16.882 | 16.721 | 16.862 | 16.734 | 18.845 | 28.120 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 30.615 | 30.737 | 30.571 | 30.437 | 34.482 | 63.654 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.856 | 27.721 | 28.275 | 28.520 | 30.154 | 38.626 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 16.785 | 16.751 | 16.665 | 16.702 | 18.510 | 26.741 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.030 | 0.969 | 1.041 | 0.971 | 1.046 | 3.587 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.924 | 0.891 | 0.920 | 0.897 | 0.966 | 1.581 | — |
| Production cold | linux-6.12 | default | 1 | 1074.050 | 1035.444 | 1079.260 | 1063.464 | 1082.276 | 1224.422 | — |
| Production cold | linux-6.12 | all | 1 | 1052.854 | 1050.729 | 1045.966 | 1070.253 | 1053.642 | 1146.146 | 1103.488 |
| Production cold | linux-6.12 | extension | 1 | 1047.183 | 1026.287 | 1026.800 | 1026.219 | 1038.377 | 1090.749 | 1137.195 |
| Production cold | linux-6.12 | regex | 1 | 1029.270 | 1023.988 | 1037.016 | 1033.125 | 1043.482 | 1098.400 | — |
| Production cold | linux-6.12 | metadata | 1 | 1574.073 | 1560.911 | 1570.160 | 1571.430 | 1586.636 | 2010.690 | 1653.419 |
| Production cold | linux-6.12 | sorted | 1 | 1057.307 | 1071.865 | 1076.107 | 1055.523 | 1070.609 | 1209.486 | 1120.775 |
| Production cold | linux-6.12 | traversal-only | 1 | 1024.216 | 1036.847 | 1024.957 | 1025.827 | 1044.114 | 1101.644 | 1104.978 |
| Production cold | linux-6.12 | first | 1 | 14.700 | 11.431 | 14.278 | 11.725 | 11.702 | 22.731 | — |
| Production cold | linux-6.12 | startup | 1 | 9.275 | 7.588 | 8.986 | 7.593 | 10.262 | 18.531 | — |
| Production cold | linux-6.12 | default | 8 | 307.996 | 309.973 | 331.253 | 321.980 | 317.979 | 361.063 | — |
| Production cold | linux-6.12 | all | 8 | 319.647 | 325.078 | 330.920 | 315.760 | 315.704 | 342.427 | — |
| Production cold | linux-6.12 | extension | 8 | 321.167 | 301.695 | 306.676 | 326.509 | 311.929 | 320.579 | — |
| Production cold | linux-6.12 | regex | 8 | 329.153 | 312.595 | 312.473 | 314.800 | 320.615 | 322.924 | — |
| Production cold | linux-6.12 | metadata | 8 | 349.663 | 341.059 | 349.535 | 348.661 | 356.081 | 433.635 | — |
| Production cold | linux-6.12 | sorted | 8 | 348.451 | 356.409 | 356.539 | 334.052 | 334.511 | 360.123 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 307.833 | 322.980 | 308.419 | 304.716 | 317.551 | 341.807 | — |
| Production cold | linux-6.12 | first | 8 | 14.970 | 11.592 | 14.439 | 11.425 | 11.824 | 22.865 | — |
| Production cold | linux-6.12 | startup | 8 | 9.313 | 7.718 | 9.201 | 7.476 | 10.733 | 18.450 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 912.708 | 925.905 | 925.395 | 914.971 | 935.574 | 994.371 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 898.015 | 884.830 | 904.060 | 880.543 | 902.545 | 986.370 | 931.687 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 897.383 | 893.028 | 881.524 | 882.078 | 885.658 | 930.252 | 954.358 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 891.006 | 878.584 | 879.649 | 886.957 | 903.290 | 933.912 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1050.339 | 1033.199 | 1043.065 | 1024.824 | 1051.793 | 1213.249 | 1077.888 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 887.858 | 908.748 | 880.014 | 886.298 | 903.460 | 1002.291 | 945.048 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 886.443 | 865.984 | 891.756 | 868.810 | 875.115 | 918.661 | 941.296 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 15.407 | 11.842 | 15.064 | 11.880 | 12.334 | 22.622 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 9.518 | 8.119 | 9.419 | 7.921 | 10.841 | 18.768 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 281.164 | 273.165 | 289.449 | 274.424 | 275.475 | 295.024 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 272.143 | 264.879 | 263.314 | 257.989 | 264.766 | 278.219 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 263.013 | 266.867 | 261.267 | 263.879 | 260.627 | 281.128 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 261.113 | 273.858 | 262.186 | 266.789 | 259.198 | 276.272 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 290.820 | 289.385 | 288.516 | 284.700 | 283.690 | 294.747 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 299.338 | 273.625 | 285.875 | 280.852 | 281.821 | 297.774 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 285.508 | 275.706 | 285.976 | 259.041 | 271.849 | 279.015 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 15.427 | 11.863 | 14.619 | 12.010 | 11.756 | 23.088 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 9.390 | 8.050 | 9.298 | 7.956 | 10.507 | 18.555 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 30.700 | 30.637 | 30.775 | 30.585 | 32.835 | 51.174 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 29.803 | 29.790 | 29.710 | 29.768 | 31.626 | 49.892 | 58.430 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 30.035 | 30.126 | 30.053 | 30.064 | 31.899 | 51.631 | 63.642 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 29.271 | 29.467 | 29.368 | 29.300 | 31.421 | 42.291 | 60.798 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.395 | 13.462 | 13.487 | 13.343 | 18.567 | 22.651 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.072 | 13.143 | 13.065 | 12.929 | 17.647 | 21.727 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.338 | 13.099 | 13.295 | 13.102 | 17.761 | 22.984 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.365 | 12.397 | 12.212 | 12.274 | 17.381 | 20.668 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 690.969 | 696.938 | 686.715 | 689.739 | 707.781 | 758.524 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 694.411 | 696.913 | 684.429 | 677.755 | 680.524 | 758.061 | 723.451 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 688.294 | 688.786 | 707.028 | 683.768 | 683.965 | 761.358 | 741.834 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 679.338 | 682.344 | 683.424 | 684.407 | 689.524 | 710.819 | 728.343 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 217.222 | 217.387 | 218.843 | 215.099 | 213.492 | 222.315 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 214.663 | 213.662 | 212.865 | 214.058 | 215.321 | 218.817 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 214.526 | 221.463 | 210.748 | 211.120 | 214.789 | 219.786 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 216.288 | 217.118 | 218.680 | 217.455 | 211.965 | 220.118 | — |
