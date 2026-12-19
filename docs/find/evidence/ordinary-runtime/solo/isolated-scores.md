| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 30/36 | 35/36 | 30/36 | 35/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 23/36 | 20/36 | 23/36 | 23/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 8/8 | 8/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.686 | 1.683 | 1.713 | 1.634 | 1.843 | 5.905 | — |
| Synthetic warm | kujo-source | all | 1 | 1.355 | 1.293 | 1.412 | 1.305 | 1.575 | 3.416 | 1.781 |
| Synthetic warm | kujo-source | extension | 1 | 1.393 | 1.303 | 1.382 | 1.278 | 1.508 | 3.658 | 1.842 |
| Synthetic warm | kujo-source | regex | 1 | 1.223 | 1.183 | 1.253 | 1.163 | 1.483 | 3.261 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.557 | 1.505 | 1.570 | 1.476 | 1.718 | 4.196 | 1.956 |
| Synthetic warm | kujo-source | sorted | 1 | 3.047 | 3.056 | 3.027 | 3.019 | 3.198 | 4.952 | 3.267 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.223 | 1.191 | 1.222 | 1.179 | 1.485 | 2.880 | 1.612 |
| Synthetic warm | kujo-source | first | 1 | 1.034 | 0.991 | 1.028 | 0.982 | 1.149 | 2.402 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.974 | 0.942 | 0.954 | 0.931 | 1.038 | 1.781 | — |
| Synthetic warm | kujo-source | default | 8 | 1.640 | 1.605 | 1.627 | 1.599 | 2.107 | 6.975 | — |
| Synthetic warm | kujo-source | all | 8 | 1.290 | 1.225 | 1.271 | 1.236 | 1.861 | 4.604 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.280 | 1.273 | 1.284 | 1.247 | 1.841 | 4.896 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.200 | 1.139 | 1.196 | 1.131 | 1.914 | 4.691 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.568 | 1.476 | 1.510 | 1.468 | 2.090 | 6.294 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.082 | 3.067 | 3.119 | 3.057 | 3.672 | 6.869 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.246 | 1.182 | 1.239 | 1.205 | 2.006 | 4.615 | — |
| Synthetic warm | kujo-source | first | 8 | 1.036 | 0.982 | 1.040 | 0.980 | 1.168 | 3.666 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.983 | 0.953 | 0.965 | 0.940 | 1.022 | 1.773 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.179 | 5.086 | 5.134 | 5.045 | 5.658 | 11.614 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.205 | 17.155 | 17.044 | 16.993 | 19.000 | 32.246 | 25.905 |
| Synthetic warm | generated-30000 | extension | 1 | 16.591 | 16.496 | 16.446 | 16.396 | 17.851 | 31.744 | 32.646 |
| Synthetic warm | generated-30000 | regex | 1 | 16.570 | 16.574 | 16.513 | 16.411 | 19.253 | 33.068 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 68.436 | 67.985 | 68.039 | 67.933 | 74.177 | 154.303 | 82.542 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.803 | 26.706 | 26.696 | 26.325 | 28.476 | 43.132 | 33.940 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.801 | 15.686 | 15.605 | 15.471 | 18.101 | 26.641 | 28.648 |
| Synthetic warm | generated-30000 | first | 1 | 1.036 | 0.963 | 1.009 | 0.983 | 1.115 | 2.545 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.983 | 0.937 | 0.984 | 0.944 | 1.065 | 1.806 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.581 | 3.580 | 3.611 | 3.439 | 3.742 | 8.929 | — |
| Synthetic warm | generated-30000 | all | 8 | 7.700 | 7.615 | 7.646 | 7.446 | 9.060 | 17.007 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.122 | 7.034 | 7.169 | 7.034 | 7.886 | 15.964 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.303 | 7.276 | 7.293 | 7.177 | 8.701 | 16.563 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 22.791 | 22.092 | 22.142 | 22.205 | 26.689 | 50.986 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.314 | 19.094 | 18.595 | 18.870 | 19.991 | 26.731 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 6.759 | 7.199 | 6.782 | 6.590 | 7.857 | 13.936 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.035 | 0.962 | 0.998 | 0.973 | 1.142 | 3.372 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.987 | 0.937 | 0.980 | 0.943 | 1.027 | 1.810 | — |
| Synthetic cold | kujo-source | default | 1 | 13.324 | 11.404 | 12.002 | 11.379 | 13.161 | 25.171 | — |
| Synthetic cold | kujo-source | all | 1 | 10.544 | 7.974 | 10.199 | 8.297 | 10.498 | 19.004 | 11.294 |
| Synthetic cold | kujo-source | extension | 1 | 9.443 | 8.579 | 10.082 | 8.856 | 10.914 | 20.190 | 11.216 |
| Synthetic cold | kujo-source | regex | 1 | 9.081 | 7.809 | 9.147 | 8.164 | 10.985 | 19.811 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.124 | 9.287 | 11.051 | 9.476 | 11.465 | 21.844 | 11.903 |
| Synthetic cold | kujo-source | sorted | 1 | 17.288 | 16.719 | 17.825 | 18.894 | 18.951 | 25.436 | 18.031 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.070 | 8.770 | 10.147 | 9.041 | 10.567 | 18.712 | 10.737 |
| Synthetic cold | kujo-source | first | 1 | 7.465 | 6.296 | 7.589 | 6.620 | 8.795 | 16.464 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.368 | 5.585 | 6.354 | 5.645 | 7.857 | 13.489 | — |
| Synthetic cold | kujo-source | default | 8 | 12.395 | 11.246 | 12.241 | 11.925 | 12.322 | 25.662 | — |
| Synthetic cold | kujo-source | all | 8 | 9.414 | 8.041 | 9.613 | 9.225 | 10.640 | 20.050 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.300 | 8.674 | 10.512 | 9.400 | 10.751 | 22.692 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.746 | 7.789 | 9.103 | 8.194 | 10.694 | 21.634 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.355 | 10.027 | 10.779 | 9.316 | 10.441 | 22.297 | — |
| Synthetic cold | kujo-source | sorted | 8 | 16.219 | 15.908 | 16.373 | 16.195 | 16.258 | 25.485 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.764 | 8.772 | 10.000 | 9.028 | 10.313 | 19.596 | — |
| Synthetic cold | kujo-source | first | 8 | 7.623 | 6.249 | 7.309 | 6.386 | 8.611 | 17.853 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.496 | 5.449 | 6.184 | 5.723 | 7.861 | 13.981 | — |
| Synthetic cold | generated-30000 | default | 1 | 50.185 | 50.101 | 49.176 | 47.781 | 50.613 | 68.986 | — |
| Synthetic cold | generated-30000 | all | 1 | 96.032 | 98.367 | 99.473 | 100.011 | 100.620 | 126.659 | 109.217 |
| Synthetic cold | generated-30000 | extension | 1 | 99.820 | 95.862 | 96.522 | 95.278 | 99.859 | 125.642 | 115.019 |
| Synthetic cold | generated-30000 | regex | 1 | 105.780 | 99.396 | 95.935 | 98.613 | 101.143 | 121.865 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 319.383 | 316.566 | 316.628 | 311.828 | 323.901 | 422.362 | 330.971 |
| Synthetic cold | generated-30000 | sorted | 1 | 114.140 | 110.342 | 110.659 | 112.262 | 116.430 | 138.344 | 121.203 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 101.043 | 98.054 | 96.081 | 94.845 | 102.056 | 120.836 | 112.441 |
| Synthetic cold | generated-30000 | first | 1 | 8.013 | 6.440 | 7.411 | 6.199 | 8.708 | 17.844 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.119 | 5.538 | 6.219 | 5.776 | 7.810 | 13.236 | — |
| Synthetic cold | generated-30000 | default | 8 | 22.019 | 20.800 | 21.999 | 21.518 | 21.935 | 37.202 | — |
| Synthetic cold | generated-30000 | all | 8 | 26.578 | 25.762 | 26.644 | 25.686 | 26.861 | 43.442 | — |
| Synthetic cold | generated-30000 | extension | 8 | 26.367 | 27.018 | 26.926 | 26.150 | 26.403 | 44.156 | — |
| Synthetic cold | generated-30000 | regex | 8 | 27.362 | 26.559 | 27.509 | 26.517 | 27.494 | 45.727 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 91.753 | 89.581 | 91.730 | 89.916 | 94.873 | 130.080 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.476 | 39.707 | 40.811 | 40.287 | 41.242 | 55.478 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 26.968 | 25.499 | 26.691 | 26.463 | 25.727 | 41.252 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.220 | 5.988 | 7.380 | 6.166 | 8.626 | 17.539 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.293 | 5.551 | 6.088 | 5.620 | 7.626 | 13.342 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.077 | 111.186 | 109.818 | 109.988 | 124.456 | 222.356 | — |
| Million entries warm | generated-1000000 | all | 1 | 512.047 | 507.228 | 510.356 | 508.288 | 571.754 | 911.994 | 767.144 |
| Million entries warm | generated-1000000 | extension | 1 | 490.795 | 491.584 | 489.934 | 489.478 | 525.347 | 879.060 | 985.074 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 473.172 | 472.370 | 471.976 | 470.578 | 543.463 | 745.861 | 867.914 |
| Million entries warm | generated-1000000 | default | 8 | 41.025 | 40.702 | 40.459 | 41.175 | 47.811 | 95.415 | — |
| Million entries warm | generated-1000000 | all | 8 | 179.739 | 181.511 | 179.684 | 179.692 | 206.863 | 331.191 | — |
| Million entries warm | generated-1000000 | extension | 8 | 171.253 | 170.050 | 170.243 | 169.566 | 190.511 | 307.310 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 164.757 | 163.641 | 162.574 | 164.674 | 191.464 | 267.643 | — |
| Production warm | linux-6.12 | default | 1 | 83.365 | 83.273 | 82.180 | 82.091 | 89.655 | 151.387 | — |
| Production warm | linux-6.12 | all | 1 | 77.474 | 77.167 | 76.071 | 75.669 | 84.783 | 136.464 | 143.407 |
| Production warm | linux-6.12 | extension | 1 | 74.826 | 74.913 | 73.511 | 73.367 | 79.722 | 117.064 | 163.276 |
| Production warm | linux-6.12 | regex | 1 | 74.511 | 74.462 | 73.332 | 73.110 | 84.753 | 119.617 | — |
| Production warm | linux-6.12 | metadata | 1 | 229.526 | 230.517 | 227.989 | 229.025 | 250.391 | 512.104 | 315.908 |
| Production warm | linux-6.12 | sorted | 1 | 101.395 | 101.332 | 99.963 | 99.811 | 108.615 | 172.490 | 165.324 |
| Production warm | linux-6.12 | traversal-only | 1 | 74.657 | 74.477 | 73.217 | 72.948 | 83.324 | 114.787 | 156.264 |
| Production warm | linux-6.12 | first | 1 | 1.038 | 1.003 | 1.057 | 1.024 | 1.170 | 2.593 | — |
| Production warm | linux-6.12 | startup | 1 | 1.015 | 0.961 | 0.996 | 0.979 | 1.075 | 1.876 | — |
| Production warm | linux-6.12 | default | 8 | 29.783 | 29.954 | 30.042 | 29.608 | 34.539 | 56.288 | — |
| Production warm | linux-6.12 | all | 8 | 28.073 | 28.011 | 28.006 | 27.661 | 32.636 | 50.119 | — |
| Production warm | linux-6.12 | extension | 8 | 26.547 | 26.325 | 26.088 | 26.200 | 29.693 | 45.804 | — |
| Production warm | linux-6.12 | regex | 8 | 26.372 | 26.171 | 26.241 | 26.151 | 31.273 | 46.868 | — |
| Production warm | linux-6.12 | metadata | 8 | 73.009 | 73.332 | 73.608 | 73.011 | 88.304 | 170.038 | — |
| Production warm | linux-6.12 | sorted | 8 | 56.738 | 57.011 | 55.712 | 55.433 | 60.794 | 75.160 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.230 | 25.929 | 25.845 | 25.797 | 30.692 | 43.730 | — |
| Production warm | linux-6.12 | first | 8 | 1.038 | 0.990 | 1.047 | 1.009 | 1.177 | 3.987 | — |
| Production warm | linux-6.12 | startup | 8 | 1.010 | 1.000 | 1.031 | 0.985 | 1.088 | 1.903 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 64.334 | 63.701 | 62.507 | 62.261 | 66.334 | 104.253 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 50.714 | 50.433 | 49.419 | 49.154 | 53.435 | 92.168 | 104.511 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 49.400 | 49.374 | 48.072 | 48.022 | 51.014 | 71.409 | 112.214 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 49.040 | 49.006 | 47.987 | 47.763 | 53.110 | 72.901 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 97.323 | 97.386 | 95.662 | 95.778 | 104.694 | 209.457 | 157.156 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 60.458 | 60.327 | 59.062 | 58.901 | 63.533 | 90.793 | 112.719 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 49.109 | 48.796 | 47.780 | 47.629 | 52.554 | 70.493 | 108.939 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.052 | 0.991 | 1.037 | 0.985 | 1.120 | 2.476 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.007 | 0.949 | 0.982 | 0.951 | 1.085 | 1.794 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 24.918 | 24.523 | 24.533 | 24.476 | 26.633 | 40.820 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.572 | 18.499 | 18.295 | 18.194 | 20.934 | 30.892 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 17.427 | 17.420 | 17.227 | 17.265 | 19.499 | 29.182 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.332 | 17.198 | 17.151 | 16.868 | 20.068 | 29.170 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 32.626 | 32.673 | 32.736 | 32.647 | 38.403 | 68.962 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 29.176 | 29.942 | 29.217 | 29.374 | 31.185 | 41.507 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.428 | 17.409 | 17.186 | 16.968 | 19.979 | 27.541 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.042 | 0.984 | 1.011 | 0.982 | 1.127 | 3.184 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.997 | 0.967 | 1.001 | 0.966 | 1.086 | 1.883 | — |
| Production cold | linux-6.12 | default | 1 | 799.906 | 793.029 | 782.792 | 793.272 | 790.366 | 935.265 | — |
| Production cold | linux-6.12 | all | 1 | 790.617 | 779.986 | 810.928 | 808.059 | 819.031 | 903.760 | 878.222 |
| Production cold | linux-6.12 | extension | 1 | 767.293 | 793.252 | 807.006 | 804.820 | 790.054 | 844.996 | 890.453 |
| Production cold | linux-6.12 | regex | 1 | 797.832 | 805.275 | 774.185 | 787.157 | 785.307 | 830.081 | — |
| Production cold | linux-6.12 | metadata | 1 | 1356.202 | 1347.624 | 1340.722 | 1333.038 | 1374.314 | 1769.862 | 1435.125 |
| Production cold | linux-6.12 | sorted | 1 | 824.973 | 825.495 | 818.556 | 839.257 | 829.012 | 919.947 | 892.702 |
| Production cold | linux-6.12 | traversal-only | 1 | 839.037 | 829.327 | 851.069 | 844.766 | 831.640 | 882.004 | 935.141 |
| Production cold | linux-6.12 | first | 1 | 8.128 | 6.948 | 7.823 | 6.884 | 9.414 | 18.090 | — |
| Production cold | linux-6.12 | startup | 1 | 6.723 | 5.880 | 6.711 | 6.130 | 8.422 | 14.227 | — |
| Production cold | linux-6.12 | default | 8 | 300.654 | 311.701 | 308.428 | 301.881 | 304.674 | 350.711 | — |
| Production cold | linux-6.12 | all | 8 | 304.908 | 301.104 | 302.580 | 301.314 | 302.730 | 324.934 | — |
| Production cold | linux-6.12 | extension | 8 | 306.567 | 317.475 | 301.513 | 304.908 | 297.233 | 308.140 | — |
| Production cold | linux-6.12 | regex | 8 | 304.083 | 302.933 | 306.914 | 302.586 | 307.903 | 316.599 | — |
| Production cold | linux-6.12 | metadata | 8 | 347.906 | 344.847 | 349.115 | 351.338 | 360.819 | 448.217 | — |
| Production cold | linux-6.12 | sorted | 8 | 335.504 | 354.317 | 327.023 | 352.672 | 356.866 | 365.787 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 300.635 | 306.842 | 306.166 | 307.028 | 306.415 | 321.323 | — |
| Production cold | linux-6.12 | first | 8 | 8.093 | 6.649 | 7.781 | 6.655 | 9.181 | 19.218 | — |
| Production cold | linux-6.12 | startup | 8 | 6.658 | 5.803 | 6.679 | 6.181 | 8.154 | 14.284 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 709.967 | 694.727 | 706.564 | 711.562 | 707.422 | 775.361 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 672.680 | 686.636 | 693.379 | 659.068 | 669.985 | 747.289 | 745.352 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 666.444 | 679.429 | 664.455 | 672.343 | 670.276 | 728.875 | 752.553 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 660.651 | 660.608 | 681.546 | 674.053 | 680.933 | 714.883 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 875.754 | 872.474 | 875.294 | 860.512 | 878.339 | 1055.734 | 933.125 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 689.344 | 714.144 | 715.102 | 682.324 | 695.081 | 763.329 | 772.637 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 662.664 | 695.061 | 699.412 | 669.129 | 673.741 | 727.338 | 760.017 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.932 | 6.535 | 7.726 | 6.671 | 9.022 | 17.570 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.677 | 5.789 | 7.247 | 6.128 | 8.106 | 14.430 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 280.354 | 271.793 | 252.012 | 279.410 | 254.264 | 293.103 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 251.932 | 249.652 | 254.418 | 252.420 | 253.155 | 261.012 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 252.624 | 251.165 | 251.226 | 255.359 | 248.903 | 259.936 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 262.041 | 254.562 | 259.536 | 252.783 | 254.559 | 258.806 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 272.963 | 281.301 | 265.701 | 266.705 | 266.085 | 283.489 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 260.967 | 264.653 | 265.782 | 265.196 | 260.753 | 280.558 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 254.744 | 255.353 | 255.513 | 251.432 | 253.807 | 258.926 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.551 | 6.306 | 7.600 | 6.719 | 8.925 | 18.065 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.685 | 5.705 | 6.470 | 5.959 | 8.123 | 13.747 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 34.432 | 34.363 | 33.372 | 33.090 | 38.726 | 56.926 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 33.512 | 33.434 | 32.303 | 32.287 | 37.257 | 55.725 | 75.067 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 33.180 | 33.318 | 32.207 | 32.361 | 37.332 | 56.870 | 79.649 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 33.012 | 32.882 | 31.904 | 32.005 | 37.219 | 49.187 | 77.763 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.582 | 13.798 | 13.259 | 13.613 | 20.522 | 24.028 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.263 | 13.236 | 13.328 | 13.047 | 19.516 | 23.158 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.268 | 13.213 | 13.225 | 13.327 | 19.541 | 24.467 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.768 | 12.770 | 12.894 | 12.464 | 19.165 | 21.352 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 528.122 | 537.353 | 537.053 | 535.790 | 543.779 | 615.698 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 516.179 | 537.854 | 526.123 | 534.303 | 543.734 | 591.415 | 569.124 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 518.108 | 511.524 | 525.199 | 529.903 | 526.169 | 562.385 | 568.621 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 512.537 | 515.913 | 507.726 | 511.510 | 517.993 | 542.826 | 552.222 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 203.404 | 217.465 | 222.564 | 221.042 | 224.298 | 229.610 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 194.588 | 191.012 | 190.896 | 201.203 | 225.282 | 232.237 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 199.003 | 218.278 | 222.526 | 191.840 | 227.395 | 231.549 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 191.569 | 220.553 | 222.006 | 215.740 | 225.054 | 230.236 | — |
