| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 5/36 | 34/36 | 5/36 | 30/36 |
| Synthetic cold | 4/36 | 14/36 | 4/36 | 14/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 28/36 | 35/36 | 26/36 | 36/36 |
| Production cold | 13/36 | 22/36 | 10/36 | 15/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 3/8 | 3/8 | 3/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 2.842 | 1.562 | 2.985 | 1.654 | 1.620 | 4.985 | — |
| Synthetic warm | kujo-source | all | 1 | 2.519 | 1.249 | 2.441 | 1.225 | 1.316 | 2.887 | 1.474 |
| Synthetic warm | kujo-source | extension | 1 | 2.546 | 1.245 | 2.533 | 1.219 | 1.291 | 3.234 | 1.568 |
| Synthetic warm | kujo-source | regex | 1 | 2.474 | 1.279 | 2.511 | 1.191 | 1.335 | 2.983 | — |
| Synthetic warm | kujo-source | metadata | 1 | 2.653 | 1.469 | 2.764 | 1.486 | 1.577 | 3.789 | 1.789 |
| Synthetic warm | kujo-source | sorted | 1 | 4.109 | 2.841 | 4.097 | 2.808 | 2.932 | 4.520 | 2.911 |
| Synthetic warm | kujo-source | traversal-only | 1 | 2.447 | 1.180 | 2.466 | 1.188 | 1.386 | 2.800 | 1.484 |
| Synthetic warm | kujo-source | first | 1 | 2.218 | 1.008 | 2.311 | 0.999 | 1.061 | 2.272 | — |
| Synthetic warm | kujo-source | startup | 1 | 2.031 | 0.946 | 2.120 | 0.923 | 0.980 | 1.704 | — |
| Synthetic warm | kujo-source | default | 8 | 3.419 | 2.137 | 3.446 | 2.117 | 1.994 | 6.262 | — |
| Synthetic warm | kujo-source | all | 8 | 2.987 | 1.740 | 3.132 | 1.801 | 1.693 | 4.475 | — |
| Synthetic warm | kujo-source | extension | 8 | 3.100 | 1.771 | 3.141 | 1.769 | 1.777 | 5.677 | — |
| Synthetic warm | kujo-source | regex | 8 | 3.048 | 1.784 | 3.134 | 1.749 | 1.794 | 4.812 | — |
| Synthetic warm | kujo-source | metadata | 8 | 3.237 | 1.899 | 3.219 | 2.004 | 1.951 | 5.970 | — |
| Synthetic warm | kujo-source | sorted | 8 | 4.641 | 3.429 | 4.697 | 3.440 | 3.518 | 6.152 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 3.052 | 1.738 | 2.993 | 1.666 | 1.822 | 4.432 | — |
| Synthetic warm | kujo-source | first | 8 | 2.253 | 1.019 | 2.286 | 1.036 | 1.077 | 4.058 | — |
| Synthetic warm | kujo-source | startup | 8 | 2.069 | 0.962 | 2.153 | 1.001 | 1.000 | 1.804 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.958 | 4.658 | 5.950 | 4.531 | 4.970 | 10.637 | — |
| Synthetic warm | generated-30000 | all | 1 | 15.465 | 14.162 | 15.441 | 14.137 | 15.427 | 26.025 | 20.948 |
| Synthetic warm | generated-30000 | extension | 1 | 15.078 | 13.893 | 15.119 | 13.761 | 14.582 | 25.128 | 26.141 |
| Synthetic warm | generated-30000 | regex | 1 | 15.015 | 13.767 | 15.094 | 13.841 | 15.835 | 25.896 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 60.165 | 59.202 | 60.327 | 59.132 | 63.736 | 130.506 | 69.814 |
| Synthetic warm | generated-30000 | sorted | 1 | 23.493 | 22.330 | 23.685 | 22.474 | 23.578 | 33.663 | 27.503 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 14.367 | 13.056 | 14.327 | 12.974 | 14.761 | 21.921 | 22.833 |
| Synthetic warm | generated-30000 | first | 1 | 2.166 | 0.996 | 2.270 | 0.995 | 1.074 | 2.458 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.921 | 0.893 | 2.022 | 1.221 | 0.919 | 1.584 | — |
| Synthetic warm | generated-30000 | default | 8 | 4.512 | 3.077 | 4.491 | 3.017 | 3.393 | 9.081 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.019 | 6.611 | 8.541 | 6.716 | 7.420 | 14.406 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.786 | 6.662 | 7.787 | 6.229 | 6.804 | 14.073 | — |
| Synthetic warm | generated-30000 | regex | 8 | 8.047 | 6.626 | 7.663 | 6.324 | 7.322 | 14.467 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 20.592 | 19.550 | 20.982 | 19.607 | 22.740 | 43.102 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 17.183 | 15.395 | 16.621 | 15.816 | 16.704 | 22.341 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.353 | 5.954 | 7.291 | 6.021 | 6.612 | 12.393 | — |
| Synthetic warm | generated-30000 | first | 8 | 2.229 | 1.023 | 2.297 | 1.000 | 1.076 | 3.351 | — |
| Synthetic warm | generated-30000 | startup | 8 | 2.000 | 0.916 | 2.075 | 0.926 | 0.968 | 1.717 | — |
| Synthetic cold | kujo-source | default | 1 | 33.289 | 18.040 | 42.289 | 18.042 | 19.851 | 27.070 | — |
| Synthetic cold | kujo-source | all | 1 | 26.371 | 12.820 | 25.466 | 14.015 | 12.613 | 29.200 | 11.544 |
| Synthetic cold | kujo-source | extension | 1 | 41.564 | 20.196 | 29.628 | 23.716 | 22.157 | 50.474 | 16.051 |
| Synthetic cold | kujo-source | regex | 1 | 28.947 | 20.522 | 28.962 | 14.558 | 20.163 | 23.798 | — |
| Synthetic cold | kujo-source | metadata | 1 | 30.864 | 15.100 | 37.331 | 14.408 | 13.364 | 55.877 | 21.723 |
| Synthetic cold | kujo-source | sorted | 1 | 63.427 | 23.557 | 35.752 | 42.370 | 21.443 | 27.646 | 18.388 |
| Synthetic cold | kujo-source | traversal-only | 1 | 28.382 | 32.834 | 106.465 | 20.385 | 13.319 | 40.906 | 16.256 |
| Synthetic cold | kujo-source | first | 1 | 25.134 | 10.404 | 31.527 | 12.626 | 18.453 | 61.287 | — |
| Synthetic cold | kujo-source | startup | 1 | 17.865 | 7.934 | 16.591 | 12.542 | 8.406 | 14.947 | — |
| Synthetic cold | kujo-source | default | 8 | 30.457 | 16.984 | 36.511 | 36.258 | 15.198 | 28.510 | — |
| Synthetic cold | kujo-source | all | 8 | 39.363 | 12.409 | 24.756 | 12.370 | 16.968 | 20.838 | — |
| Synthetic cold | kujo-source | extension | 8 | 32.306 | 12.266 | 26.641 | 13.009 | 12.392 | 23.196 | — |
| Synthetic cold | kujo-source | regex | 8 | 28.468 | 13.524 | 27.129 | 13.926 | 11.369 | 24.457 | — |
| Synthetic cold | kujo-source | metadata | 8 | 26.246 | 14.138 | 25.954 | 13.336 | 11.501 | 24.566 | — |
| Synthetic cold | kujo-source | sorted | 8 | 36.511 | 18.185 | 35.951 | 18.607 | 17.681 | 27.933 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 26.357 | 15.281 | 27.777 | 15.911 | 11.303 | 23.088 | — |
| Synthetic cold | kujo-source | first | 8 | 23.877 | 10.580 | 45.557 | 25.243 | 11.343 | 20.731 | — |
| Synthetic cold | kujo-source | startup | 8 | 17.292 | 10.770 | 18.364 | 8.133 | 9.516 | 15.782 | — |
| Synthetic cold | generated-30000 | default | 1 | 93.916 | 66.070 | 77.310 | 55.685 | 95.595 | 92.758 | — |
| Synthetic cold | generated-30000 | all | 1 | 145.983 | 151.295 | 159.063 | 139.685 | 137.395 | 146.120 | 133.904 |
| Synthetic cold | generated-30000 | extension | 1 | 152.365 | 182.755 | 124.788 | 116.241 | 135.241 | 187.567 | 128.537 |
| Synthetic cold | generated-30000 | regex | 1 | 144.165 | 160.909 | 193.548 | 163.616 | 119.168 | 174.207 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 455.073 | 386.497 | 451.912 | 385.361 | 378.339 | 612.114 | 383.837 |
| Synthetic cold | generated-30000 | sorted | 1 | 176.198 | 218.149 | 210.978 | 144.394 | 216.364 | 246.271 | 165.328 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 167.958 | 159.070 | 142.723 | 135.753 | 173.166 | 137.061 | 158.549 |
| Synthetic cold | generated-30000 | first | 1 | 26.057 | 10.701 | 41.033 | 11.220 | 10.359 | 20.413 | — |
| Synthetic cold | generated-30000 | startup | 1 | 16.504 | 8.196 | 16.517 | 7.843 | 11.720 | 15.756 | — |
| Synthetic cold | generated-30000 | default | 8 | 57.579 | 30.328 | 54.373 | 31.870 | 27.220 | 64.330 | — |
| Synthetic cold | generated-30000 | all | 8 | 51.173 | 32.243 | 44.637 | 34.286 | 31.287 | 45.638 | — |
| Synthetic cold | generated-30000 | extension | 8 | 47.081 | 39.037 | 43.592 | 30.132 | 31.389 | 45.963 | — |
| Synthetic cold | generated-30000 | regex | 8 | 46.892 | 34.010 | 61.610 | 41.871 | 57.636 | 80.077 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 91.582 | 78.423 | 101.365 | 85.098 | 81.071 | 157.582 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 89.763 | 41.621 | 56.094 | 65.917 | 52.327 | 60.443 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 47.620 | 31.651 | 51.254 | 30.864 | 30.901 | 50.852 | — |
| Synthetic cold | generated-30000 | first | 8 | 33.084 | 13.804 | 25.834 | 17.346 | 9.258 | 21.112 | — |
| Synthetic cold | generated-30000 | startup | 8 | 16.416 | 7.629 | 15.377 | 7.462 | 8.396 | 14.558 | — |
| Million entries warm | generated-1000000 | default | 1 | 89.224 | 88.270 | 89.395 | 87.919 | 98.547 | 202.933 | — |
| Million entries warm | generated-1000000 | all | 1 | 528.469 | 574.645 | 578.438 | 578.676 | 631.976 | 894.903 | 756.998 |
| Million entries warm | generated-1000000 | extension | 1 | 391.446 | 391.836 | 389.747 | 387.146 | 417.073 | 727.219 | 771.330 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 374.335 | 371.930 | 376.372 | 372.402 | 426.614 | 592.224 | 674.319 |
| Million entries warm | generated-1000000 | default | 8 | 33.798 | 32.392 | 33.615 | 32.864 | 37.713 | 82.580 | — |
| Million entries warm | generated-1000000 | all | 8 | 317.712 | 317.561 | 317.540 | 317.340 | 337.387 | 435.079 | — |
| Million entries warm | generated-1000000 | extension | 8 | 137.754 | 133.426 | 135.286 | 134.460 | 148.459 | 240.630 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 130.148 | 127.893 | 129.206 | 128.720 | 150.037 | 210.370 | — |
| Production warm | linux-6.12 | default | 1 | 68.831 | 67.774 | 68.661 | 67.651 | 73.406 | 123.249 | — |
| Production warm | linux-6.12 | all | 1 | 63.603 | 62.673 | 64.204 | 62.782 | 69.271 | 110.785 | 114.853 |
| Production warm | linux-6.12 | extension | 1 | 61.536 | 60.611 | 61.591 | 60.380 | 64.784 | 94.878 | 129.199 |
| Production warm | linux-6.12 | regex | 1 | 61.106 | 60.005 | 61.050 | 59.911 | 68.550 | 97.106 | — |
| Production warm | linux-6.12 | metadata | 1 | 199.114 | 208.932 | 198.878 | 197.568 | 218.204 | 447.622 | 278.637 |
| Production warm | linux-6.12 | sorted | 1 | 84.090 | 84.469 | 83.800 | 82.130 | 90.407 | 135.220 | 134.236 |
| Production warm | linux-6.12 | traversal-only | 1 | 61.026 | 60.265 | 61.204 | 59.987 | 67.556 | 93.175 | 123.017 |
| Production warm | linux-6.12 | first | 1 | 2.191 | 1.020 | 2.196 | 1.036 | 1.059 | 2.366 | — |
| Production warm | linux-6.12 | startup | 1 | 1.986 | 0.907 | 2.051 | 0.914 | 0.968 | 1.702 | — |
| Production warm | linux-6.12 | default | 8 | 26.021 | 24.859 | 25.946 | 25.066 | 28.328 | 48.280 | — |
| Production warm | linux-6.12 | all | 8 | 24.668 | 23.347 | 24.508 | 23.293 | 26.848 | 43.704 | — |
| Production warm | linux-6.12 | extension | 8 | 22.796 | 21.545 | 22.623 | 21.317 | 24.635 | 37.505 | — |
| Production warm | linux-6.12 | regex | 8 | 22.817 | 21.664 | 22.550 | 21.553 | 26.233 | 38.652 | — |
| Production warm | linux-6.12 | metadata | 8 | 64.141 | 64.271 | 65.869 | 65.019 | 75.144 | 140.751 | — |
| Production warm | linux-6.12 | sorted | 8 | 51.152 | 50.594 | 50.393 | 48.449 | 51.322 | 63.072 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 22.701 | 21.192 | 22.685 | 21.267 | 25.332 | 35.360 | — |
| Production warm | linux-6.12 | first | 8 | 2.126 | 1.022 | 2.188 | 1.036 | 1.093 | 3.666 | — |
| Production warm | linux-6.12 | startup | 8 | 2.033 | 0.975 | 2.039 | 0.912 | 0.960 | 1.667 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 54.006 | 53.040 | 54.352 | 53.355 | 54.323 | 90.811 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 40.747 | 39.628 | 41.392 | 40.258 | 42.710 | 65.587 | 82.206 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 39.899 | 38.752 | 39.885 | 38.593 | 40.713 | 57.370 | 88.065 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 39.732 | 38.725 | 39.602 | 38.577 | 42.464 | 58.435 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 80.645 | 81.104 | 80.555 | 79.732 | 86.063 | 165.297 | 126.119 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 47.690 | 46.741 | 48.088 | 46.704 | 50.063 | 72.257 | 88.035 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 38.364 | 36.997 | 38.399 | 37.491 | 40.485 | 54.370 | 79.311 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.753 | 0.854 | 1.795 | 0.862 | 0.879 | 1.918 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.665 | 0.802 | 1.650 | 0.793 | 0.813 | 1.425 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 20.281 | 19.334 | 20.572 | 19.058 | 20.910 | 32.587 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 15.698 | 14.661 | 15.487 | 14.416 | 16.965 | 25.165 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 14.089 | 12.979 | 14.587 | 13.215 | 15.210 | 22.771 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 14.090 | 12.880 | 14.379 | 13.196 | 15.839 | 22.071 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 26.696 | 25.544 | 26.689 | 25.061 | 29.730 | 53.672 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 24.082 | 22.993 | 25.363 | 22.581 | 25.166 | 32.148 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 14.224 | 13.376 | 14.144 | 13.004 | 15.014 | 21.524 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.766 | 0.869 | 1.822 | 0.868 | 0.884 | 3.001 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.616 | 0.778 | 1.667 | 0.769 | 0.827 | 1.361 | — |
| Production cold | linux-6.12 | default | 1 | 1535.869 | 1282.743 | 1242.715 | 1204.397 | 1372.230 | 1342.968 | — |
| Production cold | linux-6.12 | all | 1 | 1440.705 | 1353.363 | 1191.275 | 1118.973 | 1367.120 | 1592.103 | 1247.021 |
| Production cold | linux-6.12 | extension | 1 | 1180.102 | 1376.017 | 1122.243 | 1088.921 | 1379.601 | 1440.099 | 1513.385 |
| Production cold | linux-6.12 | regex | 1 | 1487.974 | 1399.395 | 1861.935 | 1590.170 | 1392.807 | 1588.948 | — |
| Production cold | linux-6.12 | metadata | 1 | 1614.883 | 1659.543 | 1954.612 | 1845.267 | 2112.829 | 2271.163 | 1738.025 |
| Production cold | linux-6.12 | sorted | 1 | 1083.399 | 995.545 | 1016.512 | 1009.882 | 1102.962 | 1422.880 | 1227.294 |
| Production cold | linux-6.12 | traversal-only | 1 | 1361.115 | 1525.509 | 1302.424 | 1797.541 | 1016.426 | 1605.131 | 1225.926 |
| Production cold | linux-6.12 | first | 1 | 25.749 | 10.688 | 25.621 | 11.760 | 10.153 | 19.219 | — |
| Production cold | linux-6.12 | startup | 1 | 17.706 | 7.793 | 16.760 | 8.178 | 8.705 | 14.608 | — |
| Production cold | linux-6.12 | default | 8 | 189.723 | 228.184 | 279.273 | 285.177 | 267.701 | 299.225 | — |
| Production cold | linux-6.12 | all | 8 | 266.476 | 237.151 | 262.732 | 240.198 | 258.079 | 263.830 | — |
| Production cold | linux-6.12 | extension | 8 | 262.311 | 270.133 | 269.926 | 267.361 | 266.672 | 269.654 | — |
| Production cold | linux-6.12 | regex | 8 | 245.068 | 268.888 | 262.055 | 262.507 | 265.421 | 273.852 | — |
| Production cold | linux-6.12 | metadata | 8 | 302.088 | 263.210 | 293.231 | 269.597 | 275.186 | 377.023 | — |
| Production cold | linux-6.12 | sorted | 8 | 276.999 | 270.536 | 272.297 | 270.467 | 262.704 | 277.463 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 257.692 | 267.847 | 262.101 | 258.760 | 257.161 | 267.729 | — |
| Production cold | linux-6.12 | first | 8 | 23.667 | 11.284 | 23.958 | 12.349 | 9.635 | 19.294 | — |
| Production cold | linux-6.12 | startup | 8 | 16.849 | 8.546 | 16.685 | 8.748 | 8.658 | 15.551 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 902.076 | 873.763 | 1130.957 | 944.477 | 976.347 | 1193.016 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1097.606 | 1178.599 | 885.576 | 877.047 | 860.908 | 1046.380 | 1126.443 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1185.144 | 1288.845 | 1049.392 | 986.798 | 1302.185 | 1171.152 | 1120.047 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1280.537 | 1242.163 | 1264.873 | 982.921 | 1331.824 | 1258.952 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 968.264 | 1026.969 | 1204.936 | 1259.200 | 1070.138 | 1156.711 | 1148.371 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 937.147 | 954.482 | 1070.253 | 1107.664 | 898.600 | 924.617 | 927.588 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1136.061 | 1007.320 | 1108.551 | 1000.184 | 890.812 | 1028.802 | 948.916 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 23.686 | 11.969 | 26.975 | 15.623 | 10.070 | 19.245 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 24.757 | 9.810 | 17.451 | 9.185 | 10.780 | 18.137 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 219.768 | 213.017 | 230.495 | 224.570 | 229.491 | 214.186 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 203.601 | 186.609 | 222.477 | 213.592 | 222.514 | 231.298 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 222.881 | 221.012 | 214.023 | 225.887 | 212.827 | 228.808 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 195.855 | 193.478 | 231.710 | 217.590 | 203.779 | 229.085 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 268.845 | 197.515 | 223.432 | 296.050 | 245.713 | 321.872 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 225.602 | 200.970 | 250.753 | 408.372 | 225.430 | 207.191 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 256.555 | 132.903 | 233.699 | 203.180 | 193.731 | 258.371 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 24.693 | 10.939 | 25.288 | 17.837 | 10.345 | 21.658 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 34.639 | 8.075 | 16.339 | 9.410 | 8.838 | 21.326 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 29.750 | 28.723 | 29.935 | 28.709 | 32.733 | 49.125 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 29.485 | 28.224 | 29.433 | 28.182 | 31.712 | 48.734 | 61.276 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 29.620 | 28.250 | 29.572 | 28.209 | 31.786 | 49.944 | 64.878 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 28.879 | 27.486 | 28.906 | 27.499 | 31.492 | 41.671 | 63.000 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 12.884 | 11.842 | 13.050 | 11.547 | 17.361 | 20.845 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 12.821 | 11.590 | 12.893 | 11.579 | 16.665 | 20.299 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 12.614 | 11.456 | 12.913 | 11.428 | 16.607 | 20.574 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.202 | 10.904 | 12.193 | 11.013 | 16.350 | 19.139 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 788.961 | 1174.364 | 859.986 | 792.122 | 956.648 | 849.124 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 853.118 | 739.074 | 675.024 | 833.813 | 703.554 | 911.879 | 753.823 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 1128.779 | 1319.892 | 838.654 | 866.603 | 821.042 | 1004.511 | 923.966 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 915.034 | 926.090 | 986.442 | 760.043 | 1104.738 | 1088.770 | 1055.814 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 125.044 | 107.248 | 155.415 | 108.395 | 137.617 | 156.797 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 119.016 | 144.271 | 138.633 | 103.821 | 118.362 | 143.422 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 119.885 | 105.510 | 178.741 | 129.661 | 119.254 | 187.358 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 144.227 | 165.788 | 159.696 | 108.848 | 124.489 | 166.320 | — |
