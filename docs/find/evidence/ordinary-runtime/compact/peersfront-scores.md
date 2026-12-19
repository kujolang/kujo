| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 32/36 | 35/36 | 31/36 | 34/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 36/36 | 34/36 |
| Production cold | 30/36 | 31/36 | 29/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 6/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.455 | 1.509 | 1.275 | 1.232 | 1.331 | 5.460 | — |
| Synthetic warm | kujo-source | all | 1 | 0.964 | 0.950 | 1.023 | 0.913 | 1.095 | 2.496 | 1.199 |
| Synthetic warm | kujo-source | extension | 1 | 1.002 | 0.963 | 0.972 | 0.939 | 1.081 | 2.795 | 1.275 |
| Synthetic warm | kujo-source | regex | 1 | 0.876 | 0.863 | 0.890 | 0.840 | 1.078 | 2.543 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.062 | 1.054 | 1.100 | 1.065 | 1.178 | 3.118 | 1.304 |
| Synthetic warm | kujo-source | sorted | 1 | 2.509 | 2.514 | 2.482 | 2.474 | 2.551 | 3.996 | 2.565 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.857 | 0.882 | 0.839 | 0.822 | 1.067 | 2.151 | 1.073 |
| Synthetic warm | kujo-source | first | 1 | 0.749 | 0.748 | 0.778 | 0.697 | 0.835 | 1.818 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.782 | 0.744 | 0.834 | 0.762 | 0.817 | 1.375 | — |
| Synthetic warm | kujo-source | default | 8 | 1.272 | 1.265 | 1.288 | 1.256 | 1.847 | 5.963 | — |
| Synthetic warm | kujo-source | all | 8 | 0.996 | 0.914 | 0.985 | 0.947 | 1.426 | 4.783 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.969 | 0.997 | 0.996 | 0.933 | 1.531 | 4.419 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.871 | 0.862 | 0.910 | 0.809 | 1.510 | 3.795 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.068 | 1.025 | 1.094 | 1.057 | 1.653 | 4.318 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.481 | 2.493 | 2.538 | 2.525 | 2.958 | 5.602 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.911 | 0.869 | 0.930 | 0.888 | 1.540 | 3.796 | — |
| Synthetic warm | kujo-source | first | 8 | 0.801 | 0.772 | 0.786 | 0.738 | 0.893 | 3.214 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.813 | 0.756 | 0.796 | 0.751 | 0.836 | 1.413 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.394 | 3.364 | 3.397 | 3.378 | 3.796 | 10.349 | — |
| Synthetic warm | generated-30000 | all | 1 | 11.238 | 11.058 | 11.042 | 10.988 | 12.221 | 24.274 | 15.423 |
| Synthetic warm | generated-30000 | extension | 1 | 10.416 | 10.576 | 10.474 | 10.308 | 11.325 | 23.413 | 22.578 |
| Synthetic warm | generated-30000 | regex | 1 | 10.407 | 10.450 | 10.369 | 10.580 | 12.384 | 24.136 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 39.781 | 39.222 | 39.292 | 39.813 | 42.864 | 82.601 | 43.966 |
| Synthetic warm | generated-30000 | sorted | 1 | 19.002 | 19.087 | 19.133 | 19.005 | 20.283 | 32.928 | 22.934 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 9.864 | 9.834 | 9.982 | 9.787 | 11.318 | 19.375 | 19.486 |
| Synthetic warm | generated-30000 | first | 1 | 0.769 | 0.723 | 0.778 | 0.695 | 0.814 | 2.021 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.787 | 0.738 | 0.811 | 0.763 | 0.854 | 1.392 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.758 | 2.846 | 2.878 | 2.766 | 2.908 | 8.650 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.186 | 5.787 | 6.399 | 6.025 | 6.691 | 14.204 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.470 | 5.451 | 5.660 | 5.555 | 5.804 | 13.138 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.456 | 5.374 | 5.365 | 5.319 | 6.653 | 13.967 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 13.958 | 14.029 | 14.197 | 14.079 | 16.239 | 30.621 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.494 | 14.975 | 15.349 | 15.274 | 15.903 | 21.646 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.950 | 4.960 | 4.891 | 4.860 | 5.734 | 12.378 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.749 | 0.703 | 0.774 | 0.724 | 0.842 | 4.058 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.761 | 0.738 | 0.758 | 0.772 | 0.862 | 1.305 | — |
| Synthetic cold | kujo-source | default | 1 | 17.221 | 15.998 | 17.333 | 16.836 | 18.538 | 32.066 | — |
| Synthetic cold | kujo-source | all | 1 | 12.917 | 11.344 | 13.036 | 12.004 | 14.667 | 23.896 | 14.249 |
| Synthetic cold | kujo-source | extension | 1 | 12.777 | 11.831 | 13.339 | 12.342 | 14.515 | 26.028 | 14.362 |
| Synthetic cold | kujo-source | regex | 1 | 12.099 | 11.069 | 12.918 | 11.587 | 13.991 | 26.136 | — |
| Synthetic cold | kujo-source | metadata | 1 | 13.184 | 12.506 | 13.766 | 12.624 | 14.279 | 26.533 | 14.297 |
| Synthetic cold | kujo-source | sorted | 1 | 21.266 | 21.147 | 20.660 | 21.111 | 21.758 | 31.657 | 20.450 |
| Synthetic cold | kujo-source | traversal-only | 1 | 13.686 | 12.191 | 13.946 | 12.662 | 14.717 | 24.546 | 14.066 |
| Synthetic cold | kujo-source | first | 1 | 9.349 | 8.181 | 9.531 | 8.357 | 10.882 | 19.950 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.451 | 6.842 | 8.319 | 7.590 | 9.731 | 16.234 | — |
| Synthetic cold | kujo-source | default | 8 | 16.689 | 15.567 | 17.505 | 16.303 | 16.451 | 30.439 | — |
| Synthetic cold | kujo-source | all | 8 | 12.445 | 11.028 | 12.662 | 11.915 | 12.702 | 23.420 | — |
| Synthetic cold | kujo-source | extension | 8 | 12.329 | 11.209 | 12.945 | 11.876 | 12.511 | 25.023 | — |
| Synthetic cold | kujo-source | regex | 8 | 11.993 | 10.835 | 12.440 | 11.297 | 12.815 | 25.732 | — |
| Synthetic cold | kujo-source | metadata | 8 | 13.206 | 12.234 | 13.307 | 12.045 | 12.727 | 24.896 | — |
| Synthetic cold | kujo-source | sorted | 8 | 20.210 | 20.099 | 20.089 | 19.819 | 19.800 | 31.080 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 12.660 | 11.457 | 13.499 | 12.374 | 12.276 | 22.889 | — |
| Synthetic cold | kujo-source | first | 8 | 9.022 | 7.819 | 9.306 | 8.117 | 10.599 | 20.855 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.475 | 6.944 | 8.148 | 7.457 | 9.649 | 16.187 | — |
| Synthetic cold | generated-30000 | default | 1 | 70.154 | 68.019 | 69.933 | 69.719 | 70.501 | 88.777 | — |
| Synthetic cold | generated-30000 | all | 1 | 138.344 | 138.164 | 140.417 | 138.827 | 141.511 | 163.715 | 146.334 |
| Synthetic cold | generated-30000 | extension | 1 | 135.396 | 135.444 | 136.323 | 133.479 | 137.409 | 163.913 | 147.927 |
| Synthetic cold | generated-30000 | regex | 1 | 136.409 | 131.607 | 136.734 | 136.289 | 139.949 | 166.812 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 238.256 | 237.940 | 242.140 | 238.284 | 244.983 | 298.363 | 246.312 |
| Synthetic cold | generated-30000 | sorted | 1 | 149.175 | 152.748 | 152.804 | 151.191 | 155.243 | 179.170 | 153.617 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 142.631 | 139.545 | 140.500 | 140.969 | 142.964 | 161.097 | 150.827 |
| Synthetic cold | generated-30000 | first | 1 | 9.193 | 8.387 | 9.645 | 8.618 | 11.524 | 22.905 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.823 | 6.898 | 8.256 | 8.133 | 10.098 | 17.023 | — |
| Synthetic cold | generated-30000 | default | 8 | 47.325 | 46.314 | 50.774 | 48.453 | 53.733 | 61.464 | — |
| Synthetic cold | generated-30000 | all | 8 | 55.892 | 53.983 | 57.948 | 55.581 | 64.286 | 72.668 | — |
| Synthetic cold | generated-30000 | extension | 8 | 57.976 | 55.648 | 58.700 | 57.161 | 62.329 | 76.586 | — |
| Synthetic cold | generated-30000 | regex | 8 | 55.906 | 53.964 | 58.647 | 58.059 | 62.366 | 76.438 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 74.268 | 72.321 | 76.009 | 73.056 | 86.519 | 108.250 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 70.570 | 70.169 | 71.219 | 71.027 | 77.474 | 88.468 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 59.151 | 54.946 | 57.869 | 55.682 | 62.844 | 79.361 | — |
| Synthetic cold | generated-30000 | first | 8 | 9.226 | 8.024 | 10.398 | 8.363 | 11.551 | 22.204 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.493 | 6.877 | 8.054 | 7.414 | 9.824 | 16.702 | — |
| Million entries warm | generated-1000000 | default | 1 | 72.181 | 72.279 | 72.000 | 72.771 | 80.262 | 232.613 | — |
| Million entries warm | generated-1000000 | all | 1 | 429.656 | 429.183 | 425.933 | 449.158 | 468.935 | 828.207 | 569.369 |
| Million entries warm | generated-1000000 | extension | 1 | 312.277 | 314.392 | 313.633 | 311.387 | 333.739 | 686.132 | 698.367 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 299.348 | 300.277 | 300.113 | 298.524 | 342.188 | 534.878 | 593.333 |
| Million entries warm | generated-1000000 | default | 8 | 31.028 | 31.684 | 31.097 | 31.326 | 35.366 | 102.945 | — |
| Million entries warm | generated-1000000 | all | 8 | 229.285 | 230.192 | 229.646 | 229.607 | 249.279 | 359.686 | — |
| Million entries warm | generated-1000000 | extension | 8 | 124.455 | 123.843 | 122.682 | 123.762 | 135.344 | 253.407 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 116.858 | 116.711 | 117.143 | 115.371 | 136.660 | 209.120 | — |
| Production warm | linux-6.12 | default | 1 | 60.236 | 59.798 | 60.102 | 59.829 | 60.184 | 137.786 | — |
| Production warm | linux-6.12 | all | 1 | 50.367 | 49.813 | 59.113 | 50.495 | 59.561 | 110.145 | 80.822 |
| Production warm | linux-6.12 | extension | 1 | 47.077 | 47.207 | 47.132 | 47.083 | 49.275 | 78.926 | 96.042 |
| Production warm | linux-6.12 | regex | 1 | 46.924 | 46.788 | 46.827 | 46.663 | 53.612 | 80.700 | — |
| Production warm | linux-6.12 | metadata | 1 | 131.230 | 130.355 | 130.695 | 130.959 | 140.106 | 283.598 | 161.558 |
| Production warm | linux-6.12 | sorted | 1 | 68.042 | 67.691 | 67.839 | 68.043 | 72.171 | 137.696 | 94.626 |
| Production warm | linux-6.12 | traversal-only | 1 | 46.344 | 46.483 | 46.456 | 46.456 | 51.507 | 76.679 | 88.293 |
| Production warm | linux-6.12 | first | 1 | 0.748 | 0.709 | 0.753 | 0.740 | 0.826 | 1.902 | — |
| Production warm | linux-6.12 | startup | 1 | 0.762 | 0.742 | 0.760 | 0.733 | 0.829 | 1.334 | — |
| Production warm | linux-6.12 | default | 8 | 21.308 | 21.997 | 21.256 | 21.424 | 24.425 | 45.247 | — |
| Production warm | linux-6.12 | all | 8 | 19.400 | 19.767 | 19.516 | 19.765 | 22.687 | 38.699 | — |
| Production warm | linux-6.12 | extension | 8 | 17.944 | 17.889 | 17.681 | 17.307 | 20.428 | 34.766 | — |
| Production warm | linux-6.12 | regex | 8 | 17.657 | 18.358 | 17.752 | 18.147 | 21.720 | 36.612 | — |
| Production warm | linux-6.12 | metadata | 8 | 46.304 | 46.325 | 46.312 | 45.907 | 52.743 | 97.825 | — |
| Production warm | linux-6.12 | sorted | 8 | 49.947 | 49.346 | 49.796 | 50.310 | 49.998 | 60.151 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 17.790 | 17.418 | 17.776 | 17.055 | 21.033 | 32.182 | — |
| Production warm | linux-6.12 | first | 8 | 0.734 | 0.755 | 0.755 | 0.722 | 0.864 | 2.754 | — |
| Production warm | linux-6.12 | startup | 8 | 0.753 | 0.764 | 0.781 | 0.741 | 0.796 | 1.290 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 40.933 | 41.089 | 41.453 | 41.339 | 41.944 | 77.810 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 29.604 | 29.617 | 29.900 | 29.822 | 31.480 | 56.155 | 48.674 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 29.238 | 29.040 | 29.122 | 29.046 | 29.770 | 44.209 | 57.021 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 28.712 | 28.902 | 28.746 | 28.825 | 31.227 | 44.558 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 54.920 | 54.777 | 54.821 | 55.039 | 57.869 | 115.018 | 74.407 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 38.204 | 38.060 | 38.139 | 38.173 | 39.325 | 63.376 | 55.931 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 28.461 | 28.935 | 28.993 | 28.645 | 30.744 | 42.871 | 53.694 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.759 | 0.713 | 0.822 | 0.757 | 0.856 | 1.979 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.775 | 0.777 | 0.809 | 0.904 | 0.852 | 1.491 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 18.314 | 18.552 | 18.285 | 18.187 | 19.149 | 33.997 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 12.203 | 12.378 | 12.243 | 12.312 | 13.622 | 22.491 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.236 | 11.164 | 11.248 | 11.285 | 12.339 | 20.115 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 10.823 | 10.779 | 10.972 | 10.894 | 12.610 | 20.171 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 20.326 | 20.216 | 20.376 | 20.322 | 22.828 | 40.548 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 20.630 | 20.700 | 20.457 | 21.079 | 22.476 | 28.733 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 10.945 | 10.884 | 10.959 | 11.133 | 12.417 | 18.795 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.723 | 0.760 | 0.753 | 0.721 | 0.844 | 2.449 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.764 | 0.752 | 0.782 | 0.743 | 0.832 | 1.291 | — |
| Production cold | linux-6.12 | default | 1 | 1183.087 | 1178.182 | 1179.361 | 1167.120 | 1193.141 | 1344.139 | — |
| Production cold | linux-6.12 | all | 1 | 1133.927 | 1121.371 | 1141.232 | 1116.908 | 1153.531 | 1223.819 | 1163.053 |
| Production cold | linux-6.12 | extension | 1 | 1130.842 | 1138.132 | 1128.632 | 1130.029 | 1157.696 | 1204.439 | 1192.426 |
| Production cold | linux-6.12 | regex | 1 | 1131.101 | 1116.642 | 1141.919 | 1148.468 | 1145.541 | 1162.606 | — |
| Production cold | linux-6.12 | metadata | 1 | 1449.397 | 1448.221 | 1411.058 | 1427.924 | 1437.425 | 1671.398 | 1456.829 |
| Production cold | linux-6.12 | sorted | 1 | 1212.413 | 1183.195 | 1197.108 | 1200.795 | 1192.791 | 1297.490 | 1232.289 |
| Production cold | linux-6.12 | traversal-only | 1 | 1163.095 | 1170.427 | 1124.175 | 1135.916 | 1158.362 | 1206.164 | 1182.735 |
| Production cold | linux-6.12 | first | 1 | 9.669 | 8.212 | 9.984 | 8.950 | 11.916 | 22.075 | — |
| Production cold | linux-6.12 | startup | 1 | 7.903 | 7.265 | 8.438 | 8.141 | 10.365 | 17.103 | — |
| Production cold | linux-6.12 | default | 8 | 375.677 | 375.923 | 379.442 | 371.806 | 379.484 | 413.891 | — |
| Production cold | linux-6.12 | all | 8 | 375.016 | 373.237 | 378.478 | 376.286 | 378.399 | 386.771 | — |
| Production cold | linux-6.12 | extension | 8 | 371.674 | 373.518 | 376.352 | 375.131 | 380.465 | 389.350 | — |
| Production cold | linux-6.12 | regex | 8 | 374.658 | 372.978 | 376.823 | 373.855 | 378.469 | 388.760 | — |
| Production cold | linux-6.12 | metadata | 8 | 381.379 | 381.312 | 381.821 | 378.216 | 387.008 | 398.623 | — |
| Production cold | linux-6.12 | sorted | 8 | 398.516 | 397.653 | 403.128 | 399.395 | 403.601 | 408.748 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 377.596 | 374.077 | 378.897 | 376.733 | 380.043 | 385.656 | — |
| Production cold | linux-6.12 | first | 8 | 9.161 | 8.040 | 9.742 | 8.457 | 11.152 | 21.427 | — |
| Production cold | linux-6.12 | startup | 8 | 7.491 | 6.739 | 7.928 | 7.517 | 9.823 | 16.624 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 990.605 | 1015.451 | 1030.905 | 1028.670 | 1014.181 | 1063.414 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 981.284 | 977.981 | 977.401 | 982.211 | 998.163 | 1052.820 | 1008.600 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1010.705 | 959.788 | 961.883 | 969.119 | 977.287 | 1014.917 | 993.658 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 986.805 | 1000.063 | 1038.391 | 1050.109 | 1061.259 | 1012.916 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1047.329 | 1056.043 | 1086.212 | 1079.073 | 1093.289 | 1184.774 | 1093.345 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 967.573 | 961.469 | 1002.530 | 997.727 | 1000.812 | 1036.201 | 1018.843 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1008.245 | 1014.301 | 1005.727 | 1007.023 | 1006.777 | 1045.610 | 1034.498 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 9.934 | 8.669 | 10.100 | 9.473 | 11.734 | 21.482 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 8.018 | 7.251 | 8.460 | 8.211 | 10.385 | 17.338 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 326.568 | 324.953 | 328.235 | 327.402 | 323.020 | 335.073 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 316.477 | 312.563 | 319.272 | 316.108 | 319.652 | 330.367 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 314.112 | 313.368 | 313.031 | 318.293 | 319.101 | 330.776 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 318.267 | 314.519 | 320.103 | 317.900 | 319.557 | 330.242 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 317.760 | 316.770 | 319.754 | 319.309 | 319.122 | 329.780 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 328.101 | 322.324 | 329.664 | 325.575 | 331.184 | 340.194 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 318.000 | 310.864 | 319.137 | 318.594 | 320.648 | 329.329 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 9.747 | 8.670 | 9.996 | 8.818 | 11.493 | 21.683 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.855 | 7.141 | 8.377 | 8.211 | 10.150 | 16.865 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 19.492 | 19.628 | 19.536 | 19.568 | 21.653 | 38.880 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 19.082 | 19.117 | 19.215 | 19.073 | 20.766 | 37.514 | 33.716 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 19.233 | 19.433 | 19.286 | 19.216 | 20.947 | 39.243 | 37.568 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 18.224 | 18.359 | 18.598 | 18.472 | 20.281 | 28.313 | 35.536 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 9.041 | 9.285 | 9.308 | 9.374 | 13.560 | 17.324 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 9.170 | 9.181 | 9.027 | 9.291 | 12.949 | 16.950 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.128 | 8.849 | 9.361 | 9.130 | 13.010 | 17.628 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 8.359 | 8.497 | 8.450 | 8.602 | 12.308 | 14.382 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 770.143 | 771.246 | 756.510 | 755.469 | 754.567 | 843.233 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 742.207 | 749.823 | 775.447 | 766.952 | 753.058 | 785.747 | 795.073 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 792.852 | 771.004 | 762.215 | 772.776 | 774.713 | 848.911 | 795.474 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 797.273 | 789.472 | 786.829 | 776.637 | 788.973 | 815.735 | 810.729 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 249.128 | 246.805 | 247.346 | 249.739 | 257.567 | 262.742 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 243.150 | 244.429 | 244.717 | 246.274 | 248.697 | 258.580 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 241.253 | 241.159 | 249.651 | 245.244 | 250.654 | 261.025 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 241.453 | 241.883 | 253.548 | 249.254 | 254.232 | 257.732 | — |
