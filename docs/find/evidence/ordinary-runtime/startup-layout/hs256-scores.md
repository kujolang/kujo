| Matrix | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 5/36 | 30/36 | 4/36 | 29/36 |
| Synthetic cold | 0/36 | 14/36 | 0/36 | 14/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 23/36 | 34/36 | 25/36 | 33/36 |
| Production cold | 0/36 | 16/36 | 1/36 | 12/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 0/8 | 5/8 | 0/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 2.474 | 1.370 | 2.465 | 1.352 | 1.293 | 4.462 | — |
| Synthetic warm | kujo-source | all | 1 | 2.108 | 1.001 | 2.240 | 1.051 | 1.050 | 2.424 | 1.164 |
| Synthetic warm | kujo-source | extension | 1 | 2.350 | 1.075 | 2.373 | 1.062 | 1.143 | 3.018 | 1.333 |
| Synthetic warm | kujo-source | regex | 1 | 2.081 | 0.994 | 2.219 | 0.997 | 1.096 | 2.515 | — |
| Synthetic warm | kujo-source | metadata | 1 | 2.313 | 1.129 | 2.377 | 1.165 | 1.204 | 3.216 | 1.307 |
| Synthetic warm | kujo-source | sorted | 1 | 3.577 | 2.441 | 3.672 | 2.447 | 2.524 | 3.959 | 2.502 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.993 | 0.941 | 2.014 | 0.919 | 1.084 | 2.264 | 1.085 |
| Synthetic warm | kujo-source | first | 1 | 1.726 | 0.808 | 1.802 | 0.777 | 0.824 | 1.835 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.813 | 0.836 | 1.874 | 0.859 | 0.858 | 1.399 | — |
| Synthetic warm | kujo-source | default | 8 | 3.207 | 1.942 | 3.266 | 1.894 | 1.877 | 6.006 | — |
| Synthetic warm | kujo-source | all | 8 | 2.619 | 1.567 | 2.868 | 1.611 | 1.627 | 4.066 | — |
| Synthetic warm | kujo-source | extension | 8 | 2.702 | 1.606 | 2.824 | 1.569 | 1.566 | 4.252 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.722 | 1.486 | 2.721 | 1.574 | 1.430 | 4.643 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.929 | 1.801 | 2.946 | 1.697 | 1.675 | 4.779 | — |
| Synthetic warm | kujo-source | sorted | 8 | 4.105 | 2.996 | 4.417 | 3.053 | 3.119 | 6.522 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 2.713 | 1.557 | 2.605 | 1.541 | 1.544 | 4.624 | — |
| Synthetic warm | kujo-source | first | 8 | 1.969 | 0.871 | 2.126 | 0.881 | 0.916 | 3.418 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.903 | 0.861 | 1.985 | 0.851 | 0.864 | 1.604 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.752 | 3.561 | 4.982 | 3.631 | 3.881 | 10.543 | — |
| Synthetic warm | generated-30000 | all | 1 | 12.449 | 11.317 | 12.739 | 11.362 | 12.594 | 24.606 | 15.928 |
| Synthetic warm | generated-30000 | extension | 1 | 11.869 | 10.701 | 11.924 | 10.656 | 11.357 | 23.511 | 22.593 |
| Synthetic warm | generated-30000 | regex | 1 | 11.781 | 10.618 | 12.028 | 10.776 | 12.453 | 25.826 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 40.395 | 39.177 | 40.435 | 39.268 | 42.393 | 76.734 | 43.762 |
| Synthetic warm | generated-30000 | sorted | 1 | 21.273 | 19.911 | 20.698 | 18.870 | 20.614 | 32.981 | 22.782 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 11.055 | 9.865 | 11.020 | 9.782 | 11.299 | 19.000 | 19.116 |
| Synthetic warm | generated-30000 | first | 1 | 1.842 | 0.817 | 1.879 | 0.830 | 0.833 | 2.017 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.801 | 0.790 | 1.927 | 0.820 | 0.849 | 1.365 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.878 | 2.546 | 3.843 | 2.676 | 3.024 | 7.855 | — |
| Synthetic warm | generated-30000 | all | 8 | 7.223 | 5.822 | 7.171 | 6.040 | 6.521 | 13.963 | — |
| Synthetic warm | generated-30000 | extension | 8 | 6.703 | 5.647 | 6.926 | 5.397 | 5.967 | 13.551 | — |
| Synthetic warm | generated-30000 | regex | 8 | 6.828 | 5.515 | 7.094 | 5.791 | 6.609 | 13.981 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 15.633 | 14.463 | 15.931 | 14.314 | 16.440 | 31.130 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 15.827 | 14.046 | 15.776 | 14.337 | 15.355 | 22.250 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 6.646 | 5.283 | 6.377 | 5.188 | 5.724 | 10.809 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.932 | 0.815 | 1.932 | 0.823 | 0.845 | 3.826 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.720 | 0.795 | 1.758 | 0.795 | 0.835 | 1.365 | — |
| Synthetic cold | kujo-source | default | 1 | 46.245 | 22.131 | 47.851 | 22.423 | 20.233 | 34.376 | — |
| Synthetic cold | kujo-source | all | 1 | 38.410 | 16.718 | 40.468 | 17.106 | 15.680 | 25.560 | 14.870 |
| Synthetic cold | kujo-source | extension | 1 | 38.959 | 16.762 | 40.392 | 17.183 | 15.928 | 27.364 | 15.429 |
| Synthetic cold | kujo-source | regex | 1 | 39.781 | 18.197 | 42.009 | 18.533 | 16.195 | 27.669 | — |
| Synthetic cold | kujo-source | metadata | 1 | 37.037 | 17.181 | 42.365 | 17.456 | 15.829 | 27.842 | 15.507 |
| Synthetic cold | kujo-source | sorted | 1 | 46.008 | 25.108 | 49.128 | 26.157 | 24.318 | 33.461 | 23.220 |
| Synthetic cold | kujo-source | traversal-only | 1 | 39.974 | 18.087 | 41.074 | 17.702 | 16.350 | 26.529 | 15.242 |
| Synthetic cold | kujo-source | first | 1 | 35.198 | 13.867 | 36.301 | 14.102 | 12.557 | 22.063 | — |
| Synthetic cold | kujo-source | startup | 1 | 24.018 | 10.200 | 25.895 | 10.360 | 10.919 | 17.950 | — |
| Synthetic cold | kujo-source | default | 8 | 44.908 | 20.957 | 47.440 | 20.983 | 18.387 | 33.785 | — |
| Synthetic cold | kujo-source | all | 8 | 37.898 | 15.715 | 40.140 | 16.082 | 14.321 | 25.063 | — |
| Synthetic cold | kujo-source | extension | 8 | 37.195 | 16.071 | 39.034 | 15.845 | 14.067 | 27.426 | — |
| Synthetic cold | kujo-source | regex | 8 | 39.265 | 16.762 | 43.857 | 16.710 | 14.330 | 27.521 | — |
| Synthetic cold | kujo-source | metadata | 8 | 37.374 | 16.124 | 40.390 | 16.521 | 14.835 | 28.086 | — |
| Synthetic cold | kujo-source | sorted | 8 | 45.862 | 23.999 | 47.390 | 24.193 | 23.565 | 33.254 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 38.752 | 16.217 | 41.626 | 16.228 | 14.415 | 25.895 | — |
| Synthetic cold | kujo-source | first | 8 | 35.629 | 13.815 | 39.258 | 14.034 | 12.269 | 22.412 | — |
| Synthetic cold | kujo-source | startup | 8 | 23.847 | 10.052 | 27.918 | 10.580 | 11.167 | 18.088 | — |
| Synthetic cold | generated-30000 | default | 1 | 99.952 | 76.690 | 102.889 | 77.701 | 74.660 | 93.164 | — |
| Synthetic cold | generated-30000 | all | 1 | 166.186 | 144.161 | 168.116 | 144.369 | 142.364 | 164.050 | 147.304 |
| Synthetic cold | generated-30000 | extension | 1 | 162.394 | 140.071 | 164.861 | 138.886 | 139.517 | 161.410 | 153.294 |
| Synthetic cold | generated-30000 | regex | 1 | 159.974 | 137.590 | 165.362 | 139.796 | 138.508 | 161.245 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 258.018 | 239.854 | 262.949 | 241.184 | 242.211 | 294.459 | 241.882 |
| Synthetic cold | generated-30000 | sorted | 1 | 174.308 | 152.810 | 177.644 | 151.646 | 153.148 | 175.288 | 154.001 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 159.281 | 135.932 | 160.965 | 134.851 | 136.095 | 150.775 | 141.048 |
| Synthetic cold | generated-30000 | first | 1 | 33.298 | 12.467 | 34.742 | 12.414 | 11.551 | 22.132 | — |
| Synthetic cold | generated-30000 | startup | 1 | 22.793 | 9.633 | 24.826 | 9.069 | 10.009 | 16.959 | — |
| Synthetic cold | generated-30000 | default | 8 | 75.579 | 51.218 | 76.584 | 54.259 | 51.207 | 63.853 | — |
| Synthetic cold | generated-30000 | all | 8 | 83.427 | 60.067 | 85.015 | 60.111 | 63.007 | 71.693 | — |
| Synthetic cold | generated-30000 | extension | 8 | 82.446 | 59.967 | 86.093 | 60.069 | 65.261 | 68.521 | — |
| Synthetic cold | generated-30000 | regex | 8 | 86.165 | 61.142 | 90.180 | 61.705 | 61.980 | 77.924 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 99.318 | 76.756 | 101.010 | 75.367 | 86.248 | 101.419 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 96.941 | 72.000 | 101.657 | 73.214 | 78.998 | 82.949 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 84.540 | 59.616 | 88.956 | 58.070 | 61.319 | 75.112 | — |
| Synthetic cold | generated-30000 | first | 8 | 35.246 | 12.960 | 35.773 | 12.895 | 11.543 | 22.891 | — |
| Synthetic cold | generated-30000 | startup | 8 | 23.321 | 10.037 | 25.706 | 9.625 | 10.418 | 17.472 | — |
| Million entries warm | generated-1000000 | default | 1 | 74.335 | 73.550 | 74.547 | 73.897 | 81.267 | 233.342 | — |
| Million entries warm | generated-1000000 | all | 1 | 448.517 | 429.142 | 428.644 | 429.156 | 468.628 | 808.901 | 559.716 |
| Million entries warm | generated-1000000 | extension | 1 | 314.771 | 313.546 | 314.332 | 312.440 | 333.939 | 664.568 | 696.555 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 300.593 | 298.917 | 299.944 | 300.634 | 341.815 | 538.413 | 596.903 |
| Million entries warm | generated-1000000 | default | 8 | 31.891 | 31.019 | 31.779 | 30.162 | 35.556 | 101.374 | — |
| Million entries warm | generated-1000000 | all | 8 | 229.536 | 239.201 | 248.928 | 229.621 | 258.778 | 378.852 | — |
| Million entries warm | generated-1000000 | extension | 8 | 126.343 | 124.724 | 125.197 | 123.653 | 136.731 | 255.695 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 116.257 | 117.050 | 118.063 | 116.621 | 138.394 | 212.869 | — |
| Production warm | linux-6.12 | default | 1 | 60.213 | 59.831 | 59.900 | 59.828 | 61.788 | 120.033 | — |
| Production warm | linux-6.12 | all | 1 | 54.819 | 49.711 | 51.232 | 49.761 | 59.610 | 109.486 | 80.332 |
| Production warm | linux-6.12 | extension | 1 | 48.320 | 47.205 | 48.547 | 47.328 | 49.216 | 78.749 | 95.911 |
| Production warm | linux-6.12 | regex | 1 | 48.419 | 47.286 | 48.437 | 47.106 | 53.965 | 80.821 | — |
| Production warm | linux-6.12 | metadata | 1 | 134.212 | 131.924 | 133.793 | 132.033 | 140.953 | 284.918 | 162.386 |
| Production warm | linux-6.12 | sorted | 1 | 69.323 | 68.568 | 69.539 | 68.202 | 73.084 | 137.986 | 94.497 |
| Production warm | linux-6.12 | traversal-only | 1 | 47.997 | 46.722 | 47.998 | 46.728 | 51.817 | 76.807 | 88.615 |
| Production warm | linux-6.12 | first | 1 | 1.785 | 0.805 | 1.881 | 0.845 | 0.855 | 1.938 | — |
| Production warm | linux-6.12 | startup | 1 | 1.825 | 0.821 | 1.859 | 0.840 | 0.838 | 1.432 | — |
| Production warm | linux-6.12 | default | 8 | 23.317 | 21.961 | 23.264 | 21.787 | 24.811 | 45.513 | — |
| Production warm | linux-6.12 | all | 8 | 21.463 | 20.090 | 21.523 | 19.960 | 23.297 | 40.236 | — |
| Production warm | linux-6.12 | extension | 8 | 19.663 | 18.601 | 19.716 | 18.349 | 21.230 | 35.516 | — |
| Production warm | linux-6.12 | regex | 8 | 19.628 | 18.409 | 19.594 | 18.358 | 22.316 | 36.653 | — |
| Production warm | linux-6.12 | metadata | 8 | 48.273 | 47.008 | 48.793 | 47.230 | 53.947 | 96.319 | — |
| Production warm | linux-6.12 | sorted | 8 | 49.556 | 49.583 | 49.543 | 44.416 | 50.016 | 69.383 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 19.235 | 18.087 | 19.362 | 18.155 | 21.572 | 32.819 | — |
| Production warm | linux-6.12 | first | 8 | 1.856 | 0.814 | 1.912 | 0.842 | 0.852 | 3.163 | — |
| Production warm | linux-6.12 | startup | 8 | 1.768 | 0.803 | 1.819 | 0.821 | 0.832 | 1.375 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 43.645 | 42.233 | 43.781 | 42.563 | 42.944 | 77.615 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 32.116 | 30.991 | 31.962 | 30.804 | 32.111 | 57.752 | 49.298 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 30.814 | 29.505 | 31.393 | 29.892 | 29.652 | 44.093 | 57.101 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 30.490 | 29.265 | 30.534 | 29.227 | 31.323 | 44.698 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 57.547 | 55.477 | 57.092 | 55.994 | 58.799 | 116.002 | 75.141 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 39.837 | 38.489 | 39.351 | 38.583 | 39.456 | 63.903 | 56.037 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 30.255 | 29.271 | 30.551 | 29.342 | 30.948 | 43.070 | 54.071 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.795 | 0.823 | 1.867 | 0.831 | 0.855 | 1.921 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.738 | 0.818 | 1.818 | 0.825 | 0.797 | 1.342 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 19.153 | 18.143 | 19.801 | 18.563 | 19.585 | 34.214 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 13.803 | 12.704 | 13.851 | 12.700 | 14.198 | 22.284 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 12.873 | 11.840 | 13.094 | 11.785 | 13.140 | 20.654 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 12.495 | 11.433 | 12.622 | 11.382 | 12.968 | 20.708 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 22.151 | 20.806 | 22.090 | 21.096 | 23.569 | 41.589 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 23.609 | 23.001 | 22.993 | 22.537 | 23.438 | 30.527 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 12.485 | 11.383 | 12.758 | 11.464 | 13.001 | 19.583 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.832 | 0.810 | 1.925 | 0.842 | 0.843 | 3.322 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 2.152 | 0.956 | 1.908 | 0.826 | 0.834 | 1.392 | — |
| Production cold | linux-6.12 | default | 1 | 1145.949 | 1125.811 | 1146.744 | 1124.947 | 1131.039 | 1304.368 | — |
| Production cold | linux-6.12 | all | 1 | 1143.052 | 1113.984 | 1147.620 | 1115.032 | 1120.560 | 1218.905 | 1146.328 |
| Production cold | linux-6.12 | extension | 1 | 1126.108 | 1101.462 | 1129.417 | 1118.211 | 1094.202 | 1156.944 | 1158.129 |
| Production cold | linux-6.12 | regex | 1 | 1113.039 | 1094.212 | 1111.738 | 1096.033 | 1094.173 | 1145.606 | — |
| Production cold | linux-6.12 | metadata | 1 | 1371.071 | 1345.488 | 1339.632 | 1356.500 | 1355.559 | 1583.734 | 1362.539 |
| Production cold | linux-6.12 | sorted | 1 | 1099.868 | 1081.607 | 1103.465 | 1087.972 | 1082.151 | 1181.908 | 1111.501 |
| Production cold | linux-6.12 | traversal-only | 1 | 1079.741 | 1086.058 | 1104.752 | 1087.865 | 1064.407 | 1108.023 | 1133.936 |
| Production cold | linux-6.12 | first | 1 | 34.885 | 13.518 | 35.942 | 13.864 | 12.517 | 22.743 | — |
| Production cold | linux-6.12 | startup | 1 | 23.403 | 9.945 | 26.194 | 9.864 | 10.897 | 17.441 | — |
| Production cold | linux-6.12 | default | 8 | 404.695 | 379.156 | 404.450 | 380.865 | 380.402 | 411.704 | — |
| Production cold | linux-6.12 | all | 8 | 401.691 | 377.425 | 403.570 | 381.371 | 378.040 | 387.514 | — |
| Production cold | linux-6.12 | extension | 8 | 402.228 | 376.812 | 404.755 | 379.020 | 378.705 | 389.801 | — |
| Production cold | linux-6.12 | regex | 8 | 405.932 | 380.138 | 410.004 | 380.013 | 378.579 | 388.110 | — |
| Production cold | linux-6.12 | metadata | 8 | 404.660 | 385.713 | 406.600 | 386.609 | 385.644 | 397.434 | — |
| Production cold | linux-6.12 | sorted | 8 | 427.229 | 404.484 | 429.368 | 404.205 | 405.650 | 411.587 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 401.836 | 378.383 | 408.789 | 378.706 | 377.113 | 387.829 | — |
| Production cold | linux-6.12 | first | 8 | 35.777 | 13.750 | 36.540 | 13.981 | 12.623 | 23.398 | — |
| Production cold | linux-6.12 | startup | 8 | 23.797 | 10.133 | 25.560 | 10.434 | 11.665 | 18.150 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1021.724 | 993.073 | 1033.077 | 1024.288 | 980.677 | 1065.415 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 995.798 | 983.090 | 998.414 | 970.328 | 976.475 | 1024.455 | 997.984 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 987.523 | 973.234 | 982.673 | 970.615 | 961.626 | 995.278 | 1004.204 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 992.654 | 984.617 | 994.989 | 959.302 | 961.822 | 1000.789 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1064.029 | 1043.967 | 1070.205 | 1046.620 | 1048.766 | 1167.757 | 1067.072 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1000.672 | 979.745 | 1003.705 | 982.070 | 979.695 | 1033.199 | 995.200 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 985.864 | 960.670 | 983.691 | 963.563 | 963.542 | 985.721 | 985.955 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 33.992 | 13.926 | 36.971 | 13.947 | 12.945 | 22.720 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 23.967 | 10.155 | 25.466 | 10.375 | 11.391 | 18.327 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 355.469 | 329.386 | 355.951 | 326.844 | 324.243 | 336.305 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 344.970 | 320.669 | 346.028 | 320.871 | 320.131 | 329.063 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 345.925 | 317.526 | 345.259 | 319.718 | 318.437 | 331.651 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 344.138 | 322.686 | 347.385 | 324.676 | 317.906 | 330.010 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 344.254 | 321.879 | 348.374 | 321.394 | 322.370 | 331.771 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 356.923 | 332.475 | 359.366 | 331.433 | 331.601 | 341.981 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 345.300 | 321.538 | 347.105 | 314.741 | 311.904 | 329.263 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 33.396 | 13.187 | 36.350 | 13.477 | 12.351 | 22.926 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 23.947 | 10.016 | 26.475 | 10.151 | 11.236 | 18.085 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 22.196 | 21.042 | 22.334 | 21.016 | 22.855 | 41.022 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 19.718 | 18.066 | 19.449 | 18.307 | 19.769 | 37.942 | 32.573 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 19.683 | 18.504 | 20.275 | 18.091 | 20.607 | 39.314 | 37.122 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 19.060 | 17.879 | 18.688 | 17.358 | 19.295 | 28.018 | 34.276 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.634 | 9.792 | 10.812 | 9.510 | 13.597 | 17.728 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.518 | 9.462 | 10.807 | 9.438 | 13.096 | 17.068 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 11.369 | 10.319 | 11.585 | 10.078 | 13.985 | 18.935 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 10.399 | 9.345 | 10.367 | 9.138 | 13.350 | 16.289 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 780.824 | 774.408 | 785.623 | 771.398 | 771.624 | 830.887 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 773.099 | 755.430 | 775.144 | 747.940 | 752.294 | 805.794 | 769.938 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 775.332 | 751.341 | 772.980 | 755.663 | 758.998 | 816.855 | 775.393 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 769.166 | 753.838 | 775.765 | 754.540 | 745.623 | 773.995 | 769.805 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 272.626 | 244.371 | 280.279 | 253.982 | 255.293 | 262.507 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 275.465 | 254.233 | 271.421 | 247.365 | 258.161 | 261.897 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 271.503 | 249.599 | 273.344 | 252.165 | 251.080 | 260.604 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 271.592 | 245.481 | 276.335 | 252.601 | 248.773 | 259.248 | — |
