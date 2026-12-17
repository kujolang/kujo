| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 35/36 | 36/36 |
| Synthetic cold | 26/36 | 34/36 | 26/36 | 33/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 35/36 | 33/36 | 35/36 |
| Production cold | 24/36 | 27/36 | 30/36 | 28/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 7/8 | 5/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.540 | 1.520 | 1.567 | 1.479 | 1.639 | 5.251 | — |
| Synthetic warm | kujo-source | all | 1 | 1.223 | 1.171 | 1.213 | 1.148 | 1.359 | 3.071 | 1.537 |
| Synthetic warm | kujo-source | extension | 1 | 1.227 | 1.180 | 1.251 | 1.163 | 1.326 | 3.463 | 1.613 |
| Synthetic warm | kujo-source | regex | 1 | 1.150 | 1.100 | 1.165 | 1.138 | 1.372 | 3.050 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.431 | 1.364 | 1.464 | 1.407 | 1.592 | 3.911 | 1.789 |
| Synthetic warm | kujo-source | sorted | 1 | 2.988 | 2.995 | 3.235 | 3.007 | 3.136 | 4.871 | 3.276 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.231 | 1.122 | 1.294 | 1.163 | 1.479 | 2.831 | 1.612 |
| Synthetic warm | kujo-source | first | 1 | 1.044 | 0.951 | 1.035 | 0.944 | 1.092 | 2.468 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.965 | 0.896 | 0.933 | 0.911 | 1.016 | 1.741 | — |
| Synthetic warm | kujo-source | default | 8 | 1.550 | 1.472 | 1.589 | 1.523 | 2.092 | 6.950 | — |
| Synthetic warm | kujo-source | all | 8 | 1.262 | 1.217 | 1.247 | 1.192 | 1.930 | 4.793 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.221 | 1.219 | 1.263 | 1.201 | 1.824 | 5.025 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.192 | 1.155 | 1.188 | 1.108 | 1.933 | 4.763 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.423 | 1.440 | 1.503 | 1.412 | 2.195 | 6.086 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.978 | 2.967 | 3.016 | 2.938 | 3.677 | 6.463 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.184 | 1.148 | 1.213 | 1.139 | 1.949 | 4.477 | — |
| Synthetic warm | kujo-source | first | 8 | 1.018 | 0.962 | 1.033 | 0.963 | 1.103 | 3.635 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.928 | 0.932 | 0.938 | 0.913 | 1.021 | 1.780 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.263 | 5.148 | 5.224 | 5.226 | 5.647 | 11.348 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.871 | 17.780 | 17.588 | 17.654 | 19.222 | 30.849 | 24.827 |
| Synthetic warm | generated-30000 | extension | 1 | 17.033 | 16.975 | 16.941 | 16.847 | 17.812 | 30.208 | 31.493 |
| Synthetic warm | generated-30000 | regex | 1 | 16.792 | 16.944 | 16.732 | 16.956 | 19.066 | 31.372 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 61.562 | 61.332 | 61.750 | 61.364 | 67.198 | 137.165 | 70.659 |
| Synthetic warm | generated-30000 | sorted | 1 | 27.077 | 27.027 | 27.381 | 27.281 | 28.693 | 43.250 | 32.454 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 16.352 | 16.286 | 16.200 | 16.101 | 18.244 | 26.355 | 27.756 |
| Synthetic warm | generated-30000 | first | 1 | 0.987 | 0.951 | 1.011 | 0.949 | 1.099 | 2.604 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.958 | 0.906 | 0.955 | 0.906 | 1.007 | 1.767 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.554 | 3.495 | 3.641 | 3.670 | 4.208 | 9.340 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.871 | 8.130 | 8.176 | 8.137 | 9.362 | 17.304 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.839 | 7.742 | 7.778 | 7.545 | 8.505 | 17.198 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.765 | 7.738 | 7.788 | 7.685 | 9.226 | 17.535 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 22.152 | 22.123 | 22.136 | 22.084 | 25.118 | 49.218 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 19.043 | 19.191 | 18.744 | 18.710 | 20.241 | 26.700 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.192 | 7.275 | 7.146 | 7.086 | 8.274 | 14.623 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.016 | 0.945 | 1.000 | 0.933 | 1.111 | 3.806 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.957 | 0.897 | 0.939 | 0.916 | 1.024 | 1.729 | — |
| Synthetic cold | kujo-source | default | 1 | 14.471 | 13.721 | 15.803 | 13.383 | 15.289 | 28.737 | — |
| Synthetic cold | kujo-source | all | 1 | 10.754 | 9.234 | 10.849 | 9.278 | 11.930 | 21.123 | 12.575 |
| Synthetic cold | kujo-source | extension | 1 | 11.679 | 9.391 | 10.666 | 10.029 | 12.118 | 22.268 | 14.245 |
| Synthetic cold | kujo-source | regex | 1 | 10.677 | 10.269 | 10.322 | 8.868 | 12.579 | 21.831 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.682 | 10.063 | 12.065 | 9.910 | 12.569 | 25.235 | 12.667 |
| Synthetic cold | kujo-source | sorted | 1 | 19.227 | 18.170 | 17.840 | 17.750 | 20.411 | 28.674 | 17.470 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.484 | 10.187 | 11.559 | 10.024 | 11.929 | 21.268 | 11.612 |
| Synthetic cold | kujo-source | first | 1 | 8.604 | 6.667 | 8.391 | 6.582 | 9.916 | 20.567 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.469 | 6.053 | 6.558 | 5.853 | 9.547 | 14.327 | — |
| Synthetic cold | kujo-source | default | 8 | 13.901 | 13.303 | 16.261 | 14.012 | 13.385 | 26.884 | — |
| Synthetic cold | kujo-source | all | 8 | 10.480 | 8.882 | 11.524 | 9.029 | 10.679 | 20.646 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.660 | 9.739 | 10.761 | 9.156 | 10.776 | 21.626 | — |
| Synthetic cold | kujo-source | regex | 8 | 11.705 | 9.261 | 11.336 | 9.132 | 11.406 | 24.090 | — |
| Synthetic cold | kujo-source | metadata | 8 | 12.020 | 10.006 | 12.324 | 10.424 | 11.523 | 24.927 | — |
| Synthetic cold | kujo-source | sorted | 8 | 17.992 | 18.038 | 18.824 | 18.959 | 19.115 | 27.675 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 12.167 | 9.825 | 11.602 | 10.001 | 10.811 | 20.704 | — |
| Synthetic cold | kujo-source | first | 8 | 8.232 | 6.476 | 8.413 | 6.703 | 9.223 | 18.777 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.556 | 5.892 | 6.309 | 5.545 | 8.354 | 14.085 | — |
| Synthetic cold | generated-30000 | default | 1 | 57.291 | 53.604 | 56.585 | 55.440 | 59.651 | 73.238 | — |
| Synthetic cold | generated-30000 | all | 1 | 115.107 | 118.220 | 115.340 | 114.900 | 121.723 | 144.592 | 130.348 |
| Synthetic cold | generated-30000 | extension | 1 | 119.190 | 114.671 | 119.822 | 115.297 | 120.219 | 145.683 | 135.029 |
| Synthetic cold | generated-30000 | regex | 1 | 115.161 | 117.020 | 118.630 | 112.997 | 122.623 | 144.962 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 329.799 | 323.302 | 328.631 | 325.542 | 331.626 | 423.967 | 339.526 |
| Synthetic cold | generated-30000 | sorted | 1 | 135.182 | 137.263 | 132.598 | 130.225 | 134.868 | 159.482 | 144.794 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 119.063 | 115.610 | 117.051 | 114.114 | 125.200 | 138.365 | 134.768 |
| Synthetic cold | generated-30000 | first | 1 | 8.130 | 6.766 | 8.024 | 6.796 | 10.115 | 18.312 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.502 | 5.772 | 6.665 | 5.518 | 8.313 | 14.482 | — |
| Synthetic cold | generated-30000 | default | 8 | 26.204 | 25.064 | 26.845 | 24.899 | 27.337 | 42.501 | — |
| Synthetic cold | generated-30000 | all | 8 | 33.219 | 30.131 | 31.945 | 29.656 | 30.645 | 45.391 | — |
| Synthetic cold | generated-30000 | extension | 8 | 32.666 | 29.572 | 31.918 | 29.649 | 30.401 | 52.067 | — |
| Synthetic cold | generated-30000 | regex | 8 | 32.897 | 30.571 | 31.761 | 29.698 | 30.980 | 48.096 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 98.177 | 95.501 | 97.613 | 95.844 | 99.749 | 136.056 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.174 | 44.035 | 45.691 | 45.050 | 44.853 | 59.143 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 31.854 | 30.560 | 31.087 | 30.321 | 29.424 | 44.480 | — |
| Synthetic cold | generated-30000 | first | 8 | 8.121 | 6.514 | 7.813 | 6.366 | 9.227 | 19.585 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.470 | 5.793 | 6.228 | 5.468 | 8.434 | 15.352 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.524 | 111.608 | 111.895 | 111.795 | 124.656 | 219.072 | — |
| Million entries warm | generated-1000000 | all | 1 | 523.551 | 521.259 | 524.251 | 523.769 | 569.727 | 903.075 | 732.451 |
| Million entries warm | generated-1000000 | extension | 1 | 496.137 | 496.766 | 498.220 | 497.061 | 523.579 | 851.254 | 950.073 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 476.802 | 478.888 | 480.360 | 481.043 | 534.264 | 729.303 | 849.810 |
| Million entries warm | generated-1000000 | default | 8 | 43.588 | 43.485 | 43.441 | 43.658 | 50.050 | 102.671 | — |
| Million entries warm | generated-1000000 | all | 8 | 193.811 | 192.707 | 193.723 | 193.320 | 219.886 | 342.078 | — |
| Million entries warm | generated-1000000 | extension | 8 | 181.914 | 183.208 | 181.610 | 182.153 | 201.734 | 313.811 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 175.235 | 175.671 | 175.663 | 174.893 | 201.183 | 275.789 | — |
| Production warm | linux-6.12 | default | 1 | 80.275 | 80.359 | 80.521 | 80.413 | 84.275 | 140.308 | — |
| Production warm | linux-6.12 | all | 1 | 74.911 | 74.899 | 75.216 | 74.978 | 79.711 | 131.654 | 123.389 |
| Production warm | linux-6.12 | extension | 1 | 72.100 | 72.302 | 72.211 | 72.051 | 74.514 | 108.120 | 142.758 |
| Production warm | linux-6.12 | regex | 1 | 71.822 | 71.797 | 71.992 | 71.781 | 79.395 | 110.792 | — |
| Production warm | linux-6.12 | metadata | 1 | 205.665 | 205.677 | 206.181 | 207.594 | 222.622 | 453.709 | 267.255 |
| Production warm | linux-6.12 | sorted | 1 | 98.032 | 98.404 | 97.522 | 97.537 | 102.260 | 149.521 | 143.488 |
| Production warm | linux-6.12 | traversal-only | 1 | 71.551 | 71.668 | 71.669 | 71.658 | 77.816 | 106.418 | 135.091 |
| Production warm | linux-6.12 | first | 1 | 1.010 | 0.947 | 0.980 | 0.951 | 1.070 | 2.442 | — |
| Production warm | linux-6.12 | startup | 1 | 0.940 | 0.940 | 1.063 | 0.915 | 1.028 | 1.718 | — |
| Production warm | linux-6.12 | default | 8 | 30.698 | 30.783 | 30.837 | 30.492 | 34.209 | 56.422 | — |
| Production warm | linux-6.12 | all | 8 | 28.735 | 28.813 | 28.928 | 28.757 | 32.970 | 50.607 | — |
| Production warm | linux-6.12 | extension | 8 | 27.046 | 27.010 | 27.102 | 26.836 | 29.557 | 44.962 | — |
| Production warm | linux-6.12 | regex | 8 | 27.333 | 26.941 | 26.972 | 26.970 | 31.197 | 46.999 | — |
| Production warm | linux-6.12 | metadata | 8 | 71.597 | 71.533 | 71.521 | 71.033 | 81.181 | 154.999 | — |
| Production warm | linux-6.12 | sorted | 8 | 55.193 | 55.880 | 55.242 | 55.966 | 59.902 | 73.854 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.820 | 26.798 | 26.793 | 26.790 | 30.119 | 43.991 | — |
| Production warm | linux-6.12 | first | 8 | 1.009 | 0.952 | 1.016 | 0.960 | 1.138 | 4.001 | — |
| Production warm | linux-6.12 | startup | 8 | 0.998 | 0.910 | 0.947 | 0.913 | 1.025 | 1.715 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 61.977 | 62.221 | 61.891 | 61.959 | 61.796 | 99.327 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 48.287 | 48.219 | 48.320 | 48.423 | 49.220 | 75.601 | 85.796 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 46.459 | 46.700 | 46.752 | 46.659 | 46.719 | 64.847 | 93.710 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 46.781 | 46.396 | 46.572 | 46.573 | 48.491 | 65.863 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 88.168 | 88.594 | 88.960 | 88.941 | 93.087 | 192.704 | 129.199 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 57.570 | 57.520 | 57.371 | 57.284 | 58.252 | 92.055 | 93.223 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 46.306 | 46.362 | 46.661 | 46.148 | 47.847 | 64.041 | 90.085 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.013 | 0.967 | 1.014 | 0.944 | 1.098 | 2.428 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.947 | 0.909 | 0.948 | 0.934 | 1.039 | 1.784 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 25.560 | 25.789 | 25.590 | 25.609 | 27.632 | 41.935 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.927 | 18.901 | 18.931 | 18.855 | 20.617 | 30.832 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 17.932 | 17.779 | 18.006 | 17.815 | 19.935 | 28.861 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.829 | 17.968 | 17.769 | 17.920 | 20.426 | 29.866 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 32.516 | 32.357 | 32.448 | 32.907 | 36.188 | 65.754 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 29.016 | 29.150 | 29.039 | 28.927 | 31.206 | 39.308 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.797 | 17.737 | 17.823 | 17.718 | 19.553 | 27.616 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.992 | 0.946 | 0.981 | 0.924 | 1.084 | 3.557 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.932 | 0.911 | 0.946 | 0.894 | 0.993 | 1.709 | — |
| Production cold | linux-6.12 | default | 1 | 982.060 | 969.072 | 996.038 | 988.327 | 1005.058 | 1204.853 | — |
| Production cold | linux-6.12 | all | 1 | 987.026 | 975.737 | 961.611 | 956.040 | 965.626 | 1091.090 | 1059.266 |
| Production cold | linux-6.12 | extension | 1 | 980.231 | 961.016 | 948.195 | 967.606 | 973.685 | 1042.928 | 1080.236 |
| Production cold | linux-6.12 | regex | 1 | 963.281 | 952.776 | 955.125 | 947.074 | 974.912 | 1053.148 | — |
| Production cold | linux-6.12 | metadata | 1 | 1528.092 | 1505.697 | 1501.143 | 1510.050 | 1523.192 | 1970.834 | 1579.528 |
| Production cold | linux-6.12 | sorted | 1 | 1002.646 | 1026.527 | 1022.622 | 1016.532 | 1038.386 | 1155.507 | 1070.187 |
| Production cold | linux-6.12 | traversal-only | 1 | 978.080 | 973.684 | 963.767 | 964.094 | 990.534 | 1031.152 | 1059.453 |
| Production cold | linux-6.12 | first | 1 | 8.405 | 6.579 | 8.272 | 6.612 | 9.592 | 18.391 | — |
| Production cold | linux-6.12 | startup | 1 | 6.371 | 5.978 | 6.801 | 6.059 | 8.692 | 14.943 | — |
| Production cold | linux-6.12 | default | 8 | 310.877 | 311.474 | 322.252 | 311.802 | 311.627 | 355.936 | — |
| Production cold | linux-6.12 | all | 8 | 324.412 | 305.129 | 311.120 | 310.795 | 312.944 | 323.660 | — |
| Production cold | linux-6.12 | extension | 8 | 312.452 | 306.848 | 308.040 | 307.750 | 310.089 | 316.862 | — |
| Production cold | linux-6.12 | regex | 8 | 321.233 | 322.944 | 310.809 | 312.607 | 314.813 | 326.587 | — |
| Production cold | linux-6.12 | metadata | 8 | 341.445 | 343.441 | 345.462 | 341.299 | 353.471 | 429.547 | — |
| Production cold | linux-6.12 | sorted | 8 | 330.821 | 331.162 | 336.898 | 349.095 | 335.226 | 365.043 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 320.188 | 318.865 | 306.740 | 310.087 | 315.209 | 315.249 | — |
| Production cold | linux-6.12 | first | 8 | 8.379 | 6.796 | 8.350 | 6.758 | 9.465 | 19.218 | — |
| Production cold | linux-6.12 | startup | 8 | 6.726 | 6.032 | 6.471 | 5.929 | 8.978 | 14.418 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 875.759 | 882.995 | 875.467 | 878.065 | 876.030 | 967.034 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 837.408 | 835.786 | 826.874 | 830.215 | 834.718 | 933.159 | 885.354 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 829.981 | 820.441 | 832.573 | 823.616 | 837.584 | 877.833 | 886.172 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 827.690 | 819.432 | 858.174 | 817.122 | 820.863 | 862.834 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 991.846 | 982.514 | 985.981 | 1005.616 | 998.395 | 1197.647 | 1081.388 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 866.511 | 863.306 | 855.128 | 845.750 | 870.035 | 972.346 | 896.642 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 850.501 | 846.403 | 834.552 | 848.908 | 824.896 | 894.152 | 912.128 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.800 | 6.876 | 8.826 | 7.366 | 10.421 | 18.567 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.881 | 6.093 | 7.046 | 6.347 | 8.665 | 15.677 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 273.603 | 285.785 | 256.634 | 267.904 | 266.492 | 283.481 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 261.382 | 257.268 | 257.988 | 260.500 | 277.356 | 289.865 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 268.702 | 255.952 | 260.198 | 254.385 | 270.440 | 264.369 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 256.830 | 256.274 | 256.149 | 259.806 | 257.253 | 289.934 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 288.979 | 281.563 | 286.935 | 268.078 | 281.002 | 303.777 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 273.666 | 282.949 | 287.498 | 289.934 | 281.211 | 307.600 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 257.904 | 260.190 | 267.867 | 258.956 | 270.388 | 291.322 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.633 | 7.065 | 8.676 | 7.090 | 9.768 | 18.974 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.611 | 6.036 | 6.806 | 6.312 | 8.455 | 14.815 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 32.874 | 32.688 | 32.814 | 32.636 | 35.135 | 53.184 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 32.066 | 32.137 | 32.383 | 32.293 | 34.141 | 52.485 | 61.307 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 32.345 | 32.417 | 32.378 | 32.217 | 34.521 | 53.725 | 66.631 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 31.500 | 31.600 | 31.667 | 31.587 | 33.903 | 44.900 | 63.736 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 14.392 | 14.292 | 14.533 | 14.238 | 19.910 | 24.244 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.943 | 14.125 | 14.143 | 13.840 | 19.019 | 23.521 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 14.433 | 14.180 | 14.139 | 14.099 | 19.272 | 24.490 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 13.319 | 13.286 | 13.412 | 13.168 | 18.697 | 21.226 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 643.619 | 644.938 | 643.862 | 638.782 | 656.093 | 730.721 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 641.538 | 629.876 | 641.535 | 640.417 | 649.564 | 743.238 | 683.190 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 644.295 | 642.307 | 651.795 | 660.033 | 665.959 | 732.631 | 707.511 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 646.931 | 638.615 | 655.877 | 643.408 | 653.653 | 674.856 | 682.639 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 218.822 | 221.554 | 221.617 | 187.078 | 223.400 | 228.618 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 220.497 | 220.746 | 220.975 | 220.605 | 223.010 | 225.565 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 220.788 | 219.889 | 219.615 | 222.692 | 217.916 | 221.771 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 223.862 | 221.668 | 224.628 | 222.136 | 223.761 | 226.828 | — |
