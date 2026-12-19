| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 35/36 | 35/36 |
| Synthetic cold | 25/36 | 34/36 | 31/36 | 36/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 26/36 | 25/36 | 28/36 | 24/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 3/8 | 2/8 | 4/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.534 | 1.437 | 1.500 | 1.446 | 1.539 | 5.099 | — |
| Synthetic warm | kujo-source | all | 1 | 1.227 | 1.128 | 1.220 | 1.136 | 1.422 | 2.961 | 1.542 |
| Synthetic warm | kujo-source | extension | 1 | 1.203 | 1.155 | 1.200 | 1.138 | 1.319 | 3.307 | 1.629 |
| Synthetic warm | kujo-source | regex | 1 | 1.131 | 1.101 | 1.133 | 1.086 | 1.360 | 3.067 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.450 | 1.364 | 1.416 | 1.381 | 1.623 | 3.901 | 1.729 |
| Synthetic warm | kujo-source | sorted | 1 | 2.907 | 2.854 | 2.878 | 2.892 | 3.029 | 4.633 | 2.997 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.098 | 1.067 | 1.084 | 1.055 | 1.378 | 2.629 | 1.453 |
| Synthetic warm | kujo-source | first | 1 | 0.971 | 0.959 | 0.952 | 0.913 | 1.054 | 2.228 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.909 | 0.903 | 0.901 | 0.872 | 0.971 | 1.653 | — |
| Synthetic warm | kujo-source | default | 8 | 1.493 | 1.462 | 1.492 | 1.433 | 1.977 | 6.904 | — |
| Synthetic warm | kujo-source | all | 8 | 1.189 | 1.163 | 1.219 | 1.133 | 1.887 | 4.432 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.195 | 1.181 | 1.238 | 1.166 | 1.774 | 4.954 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.132 | 1.075 | 1.133 | 1.082 | 1.803 | 4.716 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.008 | 1.883 | 2.035 | 1.908 | 1.887 | 5.972 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.858 | 2.804 | 2.827 | 2.793 | 3.439 | 6.266 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.129 | 1.076 | 1.107 | 1.062 | 1.860 | 4.269 | — |
| Synthetic warm | kujo-source | first | 8 | 0.984 | 0.932 | 0.970 | 0.920 | 1.032 | 2.918 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.887 | 0.852 | 0.891 | 0.881 | 0.968 | 1.607 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.038 | 4.981 | 5.005 | 4.945 | 5.337 | 10.823 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.188 | 17.175 | 17.307 | 17.217 | 18.663 | 30.126 | 23.848 |
| Synthetic warm | generated-30000 | extension | 1 | 16.098 | 16.262 | 16.241 | 16.170 | 17.446 | 32.727 | 30.728 |
| Synthetic warm | generated-30000 | regex | 1 | 16.320 | 16.346 | 16.159 | 16.212 | 18.756 | 30.221 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 59.256 | 60.365 | 60.367 | 60.116 | 66.375 | 134.786 | 69.385 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.411 | 26.564 | 26.425 | 26.488 | 27.492 | 38.159 | 31.570 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.586 | 15.755 | 15.770 | 15.635 | 17.764 | 26.095 | 27.420 |
| Synthetic warm | generated-30000 | first | 1 | 0.964 | 0.908 | 0.950 | 0.914 | 1.012 | 2.358 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.909 | 0.894 | 0.889 | 0.872 | 0.976 | 1.640 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.389 | 3.287 | 3.501 | 3.323 | 3.820 | 8.832 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.175 | 8.030 | 8.299 | 8.047 | 9.387 | 17.613 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.518 | 7.503 | 7.537 | 7.422 | 8.513 | 16.305 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.591 | 7.502 | 7.701 | 7.443 | 9.072 | 16.349 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 21.908 | 21.786 | 21.663 | 21.821 | 24.435 | 48.716 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.585 | 18.039 | 18.319 | 18.706 | 20.878 | 26.646 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 6.967 | 6.856 | 7.054 | 6.994 | 8.237 | 13.794 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.965 | 0.915 | 0.975 | 0.924 | 1.116 | 3.532 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.919 | 0.908 | 0.884 | 0.887 | 0.966 | 1.644 | — |
| Synthetic cold | kujo-source | default | 1 | 15.082 | 14.575 | 15.457 | 15.042 | 15.458 | 30.150 | — |
| Synthetic cold | kujo-source | all | 1 | 10.467 | 9.092 | 10.714 | 9.706 | 12.063 | 20.740 | 11.915 |
| Synthetic cold | kujo-source | extension | 1 | 11.111 | 9.231 | 10.164 | 9.113 | 11.077 | 23.855 | 12.008 |
| Synthetic cold | kujo-source | regex | 1 | 9.978 | 8.574 | 9.966 | 9.570 | 11.411 | 21.329 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.172 | 9.795 | 10.633 | 9.510 | 11.420 | 21.329 | 12.275 |
| Synthetic cold | kujo-source | sorted | 1 | 18.394 | 17.541 | 17.620 | 17.240 | 17.718 | 25.192 | 17.271 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.846 | 8.568 | 9.620 | 8.912 | 11.490 | 20.115 | 11.145 |
| Synthetic cold | kujo-source | first | 1 | 7.712 | 6.384 | 7.460 | 6.665 | 8.698 | 15.917 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.084 | 5.429 | 5.810 | 5.423 | 7.343 | 13.264 | — |
| Synthetic cold | kujo-source | default | 8 | 12.998 | 11.936 | 12.458 | 11.507 | 12.912 | 25.799 | — |
| Synthetic cold | kujo-source | all | 8 | 10.094 | 8.083 | 9.621 | 8.228 | 9.999 | 19.331 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.337 | 8.464 | 9.899 | 10.125 | 10.151 | 21.861 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.885 | 8.224 | 9.020 | 7.941 | 10.245 | 21.440 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.421 | 8.972 | 10.645 | 9.436 | 10.642 | 21.763 | — |
| Synthetic cold | kujo-source | sorted | 8 | 19.156 | 17.650 | 18.129 | 18.142 | 18.169 | 26.459 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.845 | 7.991 | 9.611 | 8.444 | 10.405 | 19.413 | — |
| Synthetic cold | kujo-source | first | 8 | 7.782 | 6.174 | 7.216 | 6.482 | 8.804 | 16.744 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.276 | 5.564 | 6.034 | 5.882 | 7.871 | 14.549 | — |
| Synthetic cold | generated-30000 | default | 1 | 55.043 | 53.566 | 55.121 | 55.240 | 57.021 | 72.307 | — |
| Synthetic cold | generated-30000 | all | 1 | 124.162 | 116.610 | 123.482 | 119.124 | 119.382 | 144.089 | 130.182 |
| Synthetic cold | generated-30000 | extension | 1 | 122.834 | 119.208 | 123.963 | 117.206 | 121.834 | 150.613 | 144.767 |
| Synthetic cold | generated-30000 | regex | 1 | 120.524 | 119.816 | 119.651 | 117.025 | 120.660 | 142.207 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 328.130 | 328.060 | 324.293 | 328.178 | 334.983 | 426.846 | 343.078 |
| Synthetic cold | generated-30000 | sorted | 1 | 133.818 | 133.752 | 131.816 | 136.904 | 138.607 | 158.638 | 150.335 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 114.859 | 118.102 | 117.506 | 113.201 | 119.899 | 139.694 | 132.829 |
| Synthetic cold | generated-30000 | first | 1 | 7.421 | 6.247 | 7.441 | 6.291 | 8.735 | 18.310 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.016 | 5.439 | 5.821 | 5.413 | 7.510 | 13.265 | — |
| Synthetic cold | generated-30000 | default | 8 | 24.571 | 24.202 | 24.949 | 22.806 | 24.044 | 41.015 | — |
| Synthetic cold | generated-30000 | all | 8 | 29.695 | 27.347 | 29.583 | 29.913 | 31.447 | 47.417 | — |
| Synthetic cold | generated-30000 | extension | 8 | 30.157 | 26.933 | 29.138 | 28.680 | 29.473 | 49.471 | — |
| Synthetic cold | generated-30000 | regex | 8 | 30.213 | 28.149 | 29.163 | 26.622 | 30.613 | 49.092 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 94.144 | 94.559 | 94.000 | 93.462 | 98.565 | 132.492 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 45.811 | 44.263 | 43.277 | 42.360 | 43.152 | 60.858 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 27.835 | 27.265 | 28.090 | 28.016 | 29.023 | 42.637 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.329 | 6.072 | 7.477 | 6.197 | 10.501 | 17.226 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.789 | 5.353 | 5.838 | 5.271 | 7.613 | 12.708 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.273 | 111.917 | 111.536 | 111.299 | 123.814 | 214.327 | — |
| Million entries warm | generated-1000000 | all | 1 | 517.707 | 518.724 | 516.819 | 514.905 | 559.212 | 887.303 | 723.084 |
| Million entries warm | generated-1000000 | extension | 1 | 487.114 | 487.343 | 487.929 | 486.899 | 522.708 | 850.413 | 942.896 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 474.167 | 475.743 | 474.571 | 474.819 | 536.224 | 728.867 | 838.729 |
| Million entries warm | generated-1000000 | default | 8 | 42.535 | 42.882 | 43.443 | 43.083 | 49.512 | 99.105 | — |
| Million entries warm | generated-1000000 | all | 8 | 192.519 | 192.092 | 194.092 | 191.350 | 221.222 | 338.933 | — |
| Million entries warm | generated-1000000 | extension | 8 | 178.092 | 179.502 | 178.942 | 178.126 | 198.507 | 312.033 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 172.618 | 172.662 | 172.884 | 171.977 | 200.405 | 274.261 | — |
| Production warm | linux-6.12 | default | 1 | 79.658 | 79.634 | 79.615 | 79.641 | 83.658 | 163.349 | — |
| Production warm | linux-6.12 | all | 1 | 74.027 | 74.345 | 74.518 | 74.275 | 78.835 | 126.517 | 121.683 |
| Production warm | linux-6.12 | extension | 1 | 70.781 | 71.250 | 71.049 | 71.230 | 74.276 | 107.724 | 142.209 |
| Production warm | linux-6.12 | regex | 1 | 71.012 | 71.053 | 71.153 | 71.053 | 79.038 | 110.612 | — |
| Production warm | linux-6.12 | metadata | 1 | 200.308 | 202.073 | 202.700 | 202.933 | 219.527 | 461.907 | 260.764 |
| Production warm | linux-6.12 | sorted | 1 | 97.632 | 97.234 | 96.844 | 96.452 | 101.574 | 190.185 | 141.926 |
| Production warm | linux-6.12 | traversal-only | 1 | 70.783 | 70.682 | 70.734 | 70.671 | 77.227 | 105.339 | 134.152 |
| Production warm | linux-6.12 | first | 1 | 0.986 | 0.950 | 0.992 | 0.962 | 1.088 | 2.399 | — |
| Production warm | linux-6.12 | startup | 1 | 0.920 | 0.877 | 0.903 | 0.893 | 0.981 | 1.689 | — |
| Production warm | linux-6.12 | default | 8 | 29.822 | 29.946 | 30.260 | 29.933 | 33.641 | 55.998 | — |
| Production warm | linux-6.12 | all | 8 | 28.193 | 28.307 | 28.384 | 28.324 | 32.243 | 50.432 | — |
| Production warm | linux-6.12 | extension | 8 | 26.257 | 26.352 | 26.198 | 25.950 | 29.688 | 45.418 | — |
| Production warm | linux-6.12 | regex | 8 | 26.235 | 26.406 | 26.437 | 26.381 | 31.441 | 45.380 | — |
| Production warm | linux-6.12 | metadata | 8 | 68.937 | 69.377 | 69.247 | 69.233 | 79.204 | 153.664 | — |
| Production warm | linux-6.12 | sorted | 8 | 54.464 | 55.022 | 56.030 | 54.005 | 58.605 | 73.152 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.409 | 26.333 | 26.225 | 26.153 | 30.600 | 43.302 | — |
| Production warm | linux-6.12 | first | 8 | 0.953 | 0.915 | 0.957 | 0.929 | 1.044 | 3.089 | — |
| Production warm | linux-6.12 | startup | 8 | 0.907 | 0.899 | 0.896 | 0.893 | 0.987 | 1.658 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 56.372 | 56.570 | 56.737 | 56.464 | 61.437 | 102.688 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 47.368 | 47.464 | 47.328 | 47.525 | 48.239 | 76.720 | 84.510 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 45.883 | 45.958 | 46.254 | 46.042 | 46.323 | 64.637 | 93.157 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 46.245 | 45.986 | 46.115 | 46.226 | 47.748 | 65.493 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 86.773 | 87.353 | 86.618 | 86.569 | 91.328 | 192.195 | 126.970 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 56.246 | 56.328 | 56.465 | 56.431 | 57.192 | 103.343 | 91.608 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 46.274 | 46.262 | 46.259 | 46.051 | 47.633 | 64.391 | 90.301 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.955 | 0.933 | 0.956 | 0.900 | 1.029 | 2.325 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.929 | 0.866 | 0.913 | 0.876 | 0.978 | 1.580 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 22.871 | 22.529 | 22.398 | 22.247 | 26.482 | 41.234 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.364 | 18.391 | 18.378 | 18.043 | 20.683 | 30.444 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 17.025 | 16.996 | 17.128 | 17.051 | 18.759 | 28.121 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.316 | 17.305 | 17.607 | 17.171 | 19.539 | 28.580 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.121 | 31.380 | 31.263 | 31.401 | 35.319 | 64.351 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.309 | 28.084 | 28.786 | 28.055 | 31.440 | 38.304 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.353 | 17.486 | 17.499 | 17.476 | 19.607 | 28.130 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.992 | 0.957 | 0.996 | 0.927 | 1.102 | 3.116 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.933 | 0.898 | 0.925 | 0.882 | 1.014 | 1.710 | — |
| Production cold | linux-6.12 | default | 1 | 1069.979 | 1088.950 | 1066.092 | 1082.386 | 1080.165 | 1257.164 | — |
| Production cold | linux-6.12 | all | 1 | 1071.445 | 1064.397 | 1079.102 | 1069.885 | 1103.453 | 1177.906 | 1123.872 |
| Production cold | linux-6.12 | extension | 1 | 1028.501 | 1054.259 | 1035.805 | 1056.806 | 1085.603 | 1134.941 | 1173.046 |
| Production cold | linux-6.12 | regex | 1 | 1022.955 | 1041.864 | 1035.796 | 1048.020 | 1036.897 | 1115.381 | — |
| Production cold | linux-6.12 | metadata | 1 | 1589.570 | 1618.704 | 1584.778 | 1584.150 | 1613.442 | 2032.124 | 1665.509 |
| Production cold | linux-6.12 | sorted | 1 | 1082.898 | 1084.500 | 1070.190 | 1075.409 | 1093.775 | 1236.788 | 1155.318 |
| Production cold | linux-6.12 | traversal-only | 1 | 1059.874 | 1048.725 | 1050.011 | 1059.110 | 1058.025 | 1106.495 | 1136.050 |
| Production cold | linux-6.12 | first | 1 | 8.504 | 7.092 | 8.440 | 7.628 | 10.038 | 20.093 | — |
| Production cold | linux-6.12 | startup | 1 | 6.126 | 5.709 | 5.980 | 5.496 | 8.054 | 14.452 | — |
| Production cold | linux-6.12 | default | 8 | 323.101 | 314.516 | 304.068 | 305.321 | 315.186 | 355.812 | — |
| Production cold | linux-6.12 | all | 8 | 313.268 | 315.321 | 308.824 | 305.635 | 304.351 | 316.629 | — |
| Production cold | linux-6.12 | extension | 8 | 310.906 | 306.111 | 309.572 | 315.618 | 311.446 | 317.660 | — |
| Production cold | linux-6.12 | regex | 8 | 311.572 | 305.900 | 319.246 | 312.003 | 305.410 | 317.720 | — |
| Production cold | linux-6.12 | metadata | 8 | 345.484 | 344.031 | 342.148 | 343.712 | 356.238 | 420.848 | — |
| Production cold | linux-6.12 | sorted | 8 | 338.072 | 347.126 | 350.030 | 329.696 | 343.650 | 357.167 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 314.841 | 308.725 | 323.533 | 309.489 | 308.833 | 321.958 | — |
| Production cold | linux-6.12 | first | 8 | 7.949 | 6.575 | 7.619 | 6.802 | 9.111 | 18.572 | — |
| Production cold | linux-6.12 | startup | 8 | 6.338 | 5.900 | 5.884 | 5.959 | 8.195 | 14.226 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 937.582 | 932.116 | 932.650 | 936.987 | 942.940 | 1026.515 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 903.061 | 915.193 | 918.033 | 895.909 | 913.528 | 999.240 | 968.978 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 896.476 | 907.736 | 914.329 | 916.990 | 916.484 | 949.433 | 983.631 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 892.994 | 892.602 | 903.200 | 892.395 | 909.023 | 944.829 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1077.072 | 1072.272 | 1069.797 | 1085.095 | 1086.788 | 1246.969 | 1118.222 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 923.448 | 926.410 | 921.758 | 925.278 | 918.521 | 1043.622 | 973.944 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 904.911 | 900.131 | 902.015 | 895.493 | 922.037 | 956.040 | 960.536 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.885 | 7.486 | 8.447 | 7.784 | 10.332 | 20.219 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.507 | 6.013 | 6.483 | 5.995 | 8.250 | 13.517 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 282.740 | 278.345 | 266.184 | 283.960 | 281.164 | 297.629 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 263.142 | 264.430 | 261.337 | 259.370 | 261.602 | 265.519 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 271.733 | 266.829 | 270.887 | 276.816 | 263.616 | 292.612 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 264.869 | 258.246 | 263.608 | 263.923 | 263.011 | 270.028 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 286.742 | 266.376 | 283.370 | 284.304 | 288.452 | 300.394 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 279.046 | 282.256 | 280.306 | 271.791 | 288.570 | 303.348 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 262.068 | 267.766 | 257.334 | 259.605 | 263.244 | 274.897 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.236 | 7.033 | 8.209 | 7.214 | 9.416 | 18.664 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.489 | 6.305 | 6.546 | 6.217 | 8.378 | 14.289 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 32.531 | 32.426 | 32.720 | 32.605 | 35.134 | 53.391 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 31.321 | 31.474 | 31.384 | 31.442 | 33.572 | 52.031 | 60.437 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 31.847 | 32.223 | 31.955 | 31.814 | 33.585 | 53.431 | 65.425 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 30.135 | 30.334 | 30.923 | 30.787 | 33.321 | 44.098 | 62.690 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.839 | 13.633 | 13.681 | 13.679 | 19.668 | 23.601 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.022 | 13.151 | 13.374 | 13.079 | 18.252 | 22.942 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.376 | 13.247 | 13.456 | 13.407 | 18.538 | 24.485 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.445 | 12.512 | 12.470 | 12.563 | 18.011 | 21.146 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 655.816 | 667.654 | 676.165 | 655.411 | 654.123 | 739.185 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 647.972 | 669.280 | 646.354 | 650.117 | 659.488 | 720.823 | 696.749 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 647.994 | 664.122 | 653.548 | 659.431 | 655.118 | 737.690 | 715.264 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 650.835 | 642.655 | 649.946 | 650.513 | 661.133 | 679.929 | 704.588 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 221.989 | 221.932 | 221.522 | 214.935 | 220.476 | 232.847 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 222.067 | 221.094 | 220.639 | 220.970 | 217.909 | 230.371 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 222.285 | 205.138 | 208.957 | 198.846 | 216.374 | 222.979 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 221.662 | 221.647 | 222.116 | 197.275 | 220.618 | 224.478 | — |
