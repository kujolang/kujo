| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 27/36 | 29/36 | 24/36 | 28/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 24/36 | 27/36 | 24/36 | 25/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 2/8 | 4/8 | 4/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.329 | 1.299 | 1.300 | 1.267 | 1.349 | 4.319 | — |
| Synthetic warm | kujo-source | all | 1 | 0.994 | 0.951 | 0.995 | 0.976 | 1.102 | 2.448 | 1.281 |
| Synthetic warm | kujo-source | extension | 1 | 0.991 | 0.977 | 0.987 | 0.948 | 1.121 | 2.710 | 1.337 |
| Synthetic warm | kujo-source | regex | 1 | 0.957 | 0.906 | 0.941 | 0.940 | 1.138 | 2.516 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.173 | 1.151 | 1.203 | 1.153 | 1.325 | 3.247 | 1.495 |
| Synthetic warm | kujo-source | sorted | 1 | 2.422 | 2.443 | 2.443 | 2.425 | 2.535 | 3.958 | 2.548 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.937 | 0.951 | 0.968 | 0.904 | 1.172 | 2.221 | 1.237 |
| Synthetic warm | kujo-source | first | 1 | 0.819 | 0.802 | 0.826 | 0.776 | 0.886 | 1.871 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.744 | 0.742 | 0.734 | 0.733 | 0.813 | 1.389 | — |
| Synthetic warm | kujo-source | default | 8 | 1.297 | 1.297 | 1.299 | 1.226 | 1.703 | 6.577 | — |
| Synthetic warm | kujo-source | all | 8 | 1.016 | 0.982 | 1.043 | 0.963 | 1.496 | 3.969 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.025 | 0.983 | 1.026 | 0.992 | 1.441 | 4.371 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.947 | 0.918 | 0.985 | 0.893 | 1.446 | 4.008 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.652 | 1.611 | 1.604 | 1.600 | 1.603 | 4.611 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.437 | 2.407 | 2.470 | 2.407 | 2.870 | 5.293 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.960 | 0.944 | 0.977 | 0.953 | 1.537 | 3.819 | — |
| Synthetic warm | kujo-source | first | 8 | 0.822 | 0.781 | 0.813 | 0.789 | 0.926 | 3.376 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.753 | 0.733 | 0.749 | 0.732 | 0.821 | 1.406 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.053 | 3.989 | 4.063 | 4.039 | 4.445 | 9.870 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.970 | 13.833 | 13.922 | 13.728 | 15.376 | 26.916 | 20.595 |
| Synthetic warm | generated-30000 | extension | 1 | 13.373 | 13.271 | 13.056 | 12.957 | 14.087 | 24.652 | 25.262 |
| Synthetic warm | generated-30000 | regex | 1 | 13.487 | 13.499 | 13.404 | 13.329 | 15.579 | 25.547 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 55.258 | 55.841 | 56.665 | 56.690 | 63.938 | 125.823 | 68.641 |
| Synthetic warm | generated-30000 | sorted | 1 | 21.706 | 22.344 | 21.670 | 21.793 | 22.895 | 33.395 | 26.677 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.509 | 12.701 | 12.736 | 12.562 | 14.358 | 21.354 | 22.190 |
| Synthetic warm | generated-30000 | first | 1 | 0.886 | 0.826 | 0.864 | 0.822 | 0.973 | 2.336 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.791 | 0.747 | 0.757 | 0.747 | 0.838 | 1.540 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.920 | 2.760 | 2.988 | 2.937 | 3.101 | 8.679 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.370 | 6.416 | 6.437 | 6.735 | 7.204 | 14.252 | — |
| Synthetic warm | generated-30000 | extension | 8 | 6.064 | 5.968 | 5.858 | 5.830 | 6.892 | 13.672 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.859 | 5.850 | 6.207 | 6.160 | 7.233 | 14.377 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 18.640 | 18.490 | 18.706 | 19.027 | 22.481 | 42.239 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 15.426 | 15.127 | 15.764 | 15.245 | 16.612 | 21.730 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.696 | 5.721 | 5.560 | 5.481 | 6.567 | 11.701 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.961 | 0.903 | 0.948 | 0.858 | 1.050 | 5.129 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.801 | 0.812 | 0.792 | 0.743 | 0.853 | 1.510 | — |
| Synthetic cold | kujo-source | default | 1 | 11.521 | 10.493 | 11.463 | 10.365 | 14.245 | 23.886 | — |
| Synthetic cold | kujo-source | all | 1 | 9.144 | 7.433 | 9.940 | 7.495 | 10.101 | 16.259 | 9.186 |
| Synthetic cold | kujo-source | extension | 1 | 8.917 | 19.961 | 9.357 | 8.161 | 11.419 | 19.304 | 9.253 |
| Synthetic cold | kujo-source | regex | 1 | 8.604 | 7.630 | 9.244 | 7.890 | 10.734 | 19.835 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.718 | 8.219 | 9.904 | 9.142 | 10.362 | 19.636 | 10.076 |
| Synthetic cold | kujo-source | sorted | 1 | 13.133 | 12.936 | 65.117 | 14.328 | 14.838 | 20.733 | 12.835 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.932 | 8.057 | 11.665 | 8.036 | 10.375 | 29.309 | 9.476 |
| Synthetic cold | kujo-source | first | 1 | 5.872 | 4.903 | 6.513 | 7.667 | 7.610 | 14.872 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.627 | 4.148 | 4.851 | 4.432 | 6.902 | 11.994 | — |
| Synthetic cold | kujo-source | default | 8 | 9.986 | 9.591 | 12.022 | 8.824 | 11.807 | 22.401 | — |
| Synthetic cold | kujo-source | all | 8 | 8.153 | 6.505 | 8.165 | 6.570 | 10.110 | 18.162 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.215 | 8.959 | 9.009 | 7.155 | 8.654 | 21.081 | — |
| Synthetic cold | kujo-source | regex | 8 | 7.776 | 6.301 | 8.289 | 7.010 | 9.003 | 17.199 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.461 | 7.489 | 13.583 | 7.540 | 9.763 | 19.887 | — |
| Synthetic cold | kujo-source | sorted | 8 | 18.743 | 18.188 | 15.678 | 13.707 | 18.508 | 36.220 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.983 | 8.398 | 10.424 | 8.954 | 9.226 | 23.697 | — |
| Synthetic cold | kujo-source | first | 8 | 6.298 | 16.265 | 6.618 | 5.518 | 7.574 | 15.725 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.987 | 4.483 | 5.358 | 4.723 | 6.659 | 11.326 | — |
| Synthetic cold | generated-30000 | default | 1 | 62.011 | 54.116 | 46.363 | 45.484 | 53.715 | 66.142 | — |
| Synthetic cold | generated-30000 | all | 1 | 95.583 | 100.753 | 117.882 | 101.126 | 107.282 | 127.167 | 108.167 |
| Synthetic cold | generated-30000 | extension | 1 | 103.369 | 106.352 | 102.660 | 114.126 | 97.391 | 118.231 | 109.962 |
| Synthetic cold | generated-30000 | regex | 1 | 97.843 | 98.332 | 97.765 | 98.909 | 117.358 | 131.862 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 314.979 | 284.794 | 273.261 | 302.223 | 283.604 | 385.352 | 304.321 |
| Synthetic cold | generated-30000 | sorted | 1 | 123.931 | 122.697 | 141.216 | 121.667 | 121.484 | 140.508 | 138.541 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 114.513 | 95.992 | 111.470 | 122.679 | 110.150 | 124.366 | 124.548 |
| Synthetic cold | generated-30000 | first | 1 | 6.320 | 5.711 | 6.633 | 5.138 | 7.659 | 15.959 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.784 | 4.504 | 5.091 | 4.766 | 7.559 | 11.958 | — |
| Synthetic cold | generated-30000 | default | 8 | 33.664 | 29.758 | 31.401 | 32.847 | 30.084 | 44.342 | — |
| Synthetic cold | generated-30000 | all | 8 | 27.245 | 26.299 | 34.544 | 25.991 | 30.526 | 39.045 | — |
| Synthetic cold | generated-30000 | extension | 8 | 27.359 | 25.073 | 27.005 | 26.023 | 36.332 | 41.297 | — |
| Synthetic cold | generated-30000 | regex | 8 | 27.979 | 25.439 | 27.164 | 25.666 | 29.857 | 43.091 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 72.685 | 74.978 | 73.987 | 86.914 | 82.423 | 109.136 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 37.454 | 40.553 | 39.566 | 44.522 | 43.485 | 52.929 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 31.940 | 26.019 | 34.373 | 29.199 | 35.029 | 60.639 | — |
| Synthetic cold | generated-30000 | first | 8 | 6.329 | 5.077 | 6.749 | 5.778 | 7.470 | 17.010 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.451 | 3.978 | 4.625 | 4.434 | 6.384 | 10.860 | — |
| Million entries warm | generated-1000000 | default | 1 | 86.920 | 86.934 | 87.361 | 87.169 | 97.284 | 201.651 | — |
| Million entries warm | generated-1000000 | all | 1 | 564.370 | 571.582 | 559.902 | 550.877 | 621.131 | 883.980 | 773.878 |
| Million entries warm | generated-1000000 | extension | 1 | 385.123 | 388.215 | 387.841 | 387.178 | 413.454 | 701.673 | 767.171 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 370.705 | 370.505 | 371.132 | 370.792 | 423.014 | 586.668 | 673.161 |
| Million entries warm | generated-1000000 | default | 8 | 32.948 | 32.601 | 32.670 | 32.776 | 37.588 | 82.150 | — |
| Million entries warm | generated-1000000 | all | 8 | 313.875 | 313.792 | 313.845 | 313.874 | 333.030 | 414.340 | — |
| Million entries warm | generated-1000000 | extension | 8 | 133.886 | 133.839 | 134.047 | 136.265 | 148.045 | 240.784 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 127.951 | 127.709 | 128.263 | 128.079 | 149.731 | 210.359 | — |
| Production warm | linux-6.12 | default | 1 | 66.588 | 66.499 | 66.847 | 66.402 | 71.232 | 120.165 | — |
| Production warm | linux-6.12 | all | 1 | 61.942 | 61.977 | 62.016 | 62.138 | 67.568 | 112.086 | 112.906 |
| Production warm | linux-6.12 | extension | 1 | 59.662 | 59.811 | 60.063 | 59.747 | 63.782 | 92.991 | 128.386 |
| Production warm | linux-6.12 | regex | 1 | 59.622 | 59.633 | 59.773 | 59.401 | 67.555 | 95.272 | — |
| Production warm | linux-6.12 | metadata | 1 | 189.339 | 190.540 | 190.394 | 190.964 | 207.235 | 411.856 | 258.439 |
| Production warm | linux-6.12 | sorted | 1 | 85.178 | 85.539 | 83.628 | 85.237 | 92.330 | 144.540 | 137.439 |
| Production warm | linux-6.12 | traversal-only | 1 | 59.121 | 59.275 | 60.692 | 59.678 | 68.120 | 92.256 | 122.653 |
| Production warm | linux-6.12 | first | 1 | 0.822 | 0.801 | 0.856 | 0.824 | 0.935 | 2.034 | — |
| Production warm | linux-6.12 | startup | 1 | 0.791 | 0.776 | 0.818 | 0.779 | 0.870 | 1.523 | — |
| Production warm | linux-6.12 | default | 8 | 23.756 | 23.910 | 23.679 | 23.822 | 27.243 | 44.496 | — |
| Production warm | linux-6.12 | all | 8 | 22.919 | 22.482 | 22.460 | 22.555 | 26.271 | 40.681 | — |
| Production warm | linux-6.12 | extension | 8 | 20.850 | 21.115 | 20.910 | 20.966 | 24.162 | 36.348 | — |
| Production warm | linux-6.12 | regex | 8 | 20.764 | 20.894 | 20.993 | 21.038 | 24.465 | 37.120 | — |
| Production warm | linux-6.12 | metadata | 8 | 59.416 | 60.264 | 60.272 | 60.403 | 71.313 | 134.322 | — |
| Production warm | linux-6.12 | sorted | 8 | 45.881 | 44.213 | 43.942 | 45.601 | 49.864 | 60.369 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 20.995 | 21.016 | 20.854 | 20.842 | 24.753 | 34.963 | — |
| Production warm | linux-6.12 | first | 8 | 0.822 | 0.819 | 0.857 | 0.789 | 0.952 | 3.316 | — |
| Production warm | linux-6.12 | startup | 8 | 0.771 | 0.754 | 0.777 | 0.754 | 0.877 | 1.445 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 49.309 | 49.396 | 49.520 | 49.361 | 53.333 | 83.605 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 41.094 | 40.819 | 41.138 | 41.086 | 43.110 | 65.569 | 82.526 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 39.956 | 40.003 | 40.215 | 39.964 | 41.565 | 57.822 | 89.220 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 39.788 | 39.867 | 39.791 | 39.866 | 43.144 | 58.957 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 80.631 | 80.754 | 80.596 | 81.308 | 86.662 | 167.525 | 126.924 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 48.903 | 48.815 | 49.074 | 49.216 | 51.292 | 72.091 | 89.078 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 39.913 | 39.849 | 40.298 | 39.804 | 42.522 | 57.229 | 86.603 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.812 | 0.819 | 0.837 | 0.819 | 0.972 | 2.123 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.792 | 0.779 | 0.813 | 0.796 | 0.900 | 1.547 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 18.651 | 18.639 | 18.916 | 18.594 | 21.645 | 33.868 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 15.203 | 15.336 | 15.279 | 15.150 | 16.654 | 25.767 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 14.049 | 14.154 | 14.122 | 14.193 | 15.768 | 23.915 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 14.162 | 14.268 | 14.207 | 14.270 | 16.618 | 23.914 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 27.047 | 28.135 | 27.417 | 27.208 | 31.422 | 56.365 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 23.359 | 23.955 | 23.618 | 24.365 | 26.576 | 33.487 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 14.045 | 14.203 | 14.418 | 14.191 | 16.027 | 22.714 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.846 | 0.813 | 0.850 | 0.804 | 0.943 | 3.255 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.783 | 0.782 | 0.793 | 0.760 | 0.878 | 1.531 | — |
| Production cold | linux-6.12 | default | 1 | 964.863 | 924.179 | 1081.252 | 916.342 | 1032.073 | 1099.388 | — |
| Production cold | linux-6.12 | all | 1 | 1188.546 | 1363.509 | 1178.882 | 975.865 | 1028.176 | 1267.977 | 1135.951 |
| Production cold | linux-6.12 | extension | 1 | 937.579 | 950.002 | 919.256 | 895.087 | 1009.756 | 1010.938 | 990.049 |
| Production cold | linux-6.12 | regex | 1 | 1028.376 | 929.215 | 908.831 | 958.153 | 935.193 | 1020.556 | — |
| Production cold | linux-6.12 | metadata | 1 | 1517.155 | 1456.782 | 1382.477 | 1506.386 | 1446.878 | 1821.663 | 1544.310 |
| Production cold | linux-6.12 | sorted | 1 | 985.444 | 1027.383 | 992.270 | 1047.433 | 963.369 | 1154.490 | 985.064 |
| Production cold | linux-6.12 | traversal-only | 1 | 952.146 | 931.888 | 943.331 | 949.241 | 902.229 | 995.882 | 1044.220 |
| Production cold | linux-6.12 | first | 1 | 5.966 | 4.964 | 6.493 | 5.163 | 7.543 | 15.029 | — |
| Production cold | linux-6.12 | startup | 1 | 4.729 | 4.410 | 4.999 | 4.634 | 6.670 | 11.743 | — |
| Production cold | linux-6.12 | default | 8 | 257.409 | 266.308 | 262.615 | 270.456 | 266.568 | 288.625 | — |
| Production cold | linux-6.12 | all | 8 | 268.636 | 255.118 | 263.179 | 257.718 | 265.900 | 270.423 | — |
| Production cold | linux-6.12 | extension | 8 | 271.838 | 271.101 | 272.230 | 271.424 | 275.736 | 265.202 | — |
| Production cold | linux-6.12 | regex | 8 | 274.315 | 264.468 | 275.001 | 274.237 | 278.958 | 279.931 | — |
| Production cold | linux-6.12 | metadata | 8 | 262.838 | 253.092 | 241.778 | 247.523 | 265.966 | 334.542 | — |
| Production cold | linux-6.12 | sorted | 8 | 270.052 | 266.348 | 274.886 | 270.634 | 276.256 | 278.822 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 276.396 | 250.184 | 280.004 | 280.366 | 275.326 | 279.414 | — |
| Production cold | linux-6.12 | first | 8 | 5.968 | 4.853 | 6.487 | 5.137 | 7.154 | 14.539 | — |
| Production cold | linux-6.12 | startup | 8 | 4.518 | 4.104 | 4.801 | 4.456 | 6.280 | 10.781 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 775.146 | 777.200 | 776.017 | 769.780 | 830.929 | 859.616 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 745.104 | 753.092 | 774.167 | 745.315 | 750.541 | 835.385 | 796.000 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 853.460 | 816.011 | 800.162 | 852.683 | 910.351 | 847.396 | 846.669 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 798.715 | 837.790 | 795.516 | 791.531 | 776.888 | 775.827 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 994.784 | 949.080 | 920.814 | 948.871 | 993.511 | 1084.673 | 994.037 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 767.157 | 774.066 | 804.945 | 794.570 | 791.574 | 866.284 | 834.820 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 779.815 | 758.958 | 810.451 | 761.478 | 797.364 | 799.580 | 883.323 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.209 | 5.298 | 6.890 | 5.340 | 7.773 | 14.975 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 4.948 | 4.909 | 5.306 | 4.719 | 7.062 | 11.209 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 224.645 | 229.531 | 234.134 | 235.594 | 223.254 | 230.349 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 231.404 | 226.130 | 229.864 | 228.725 | 231.475 | 234.760 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 235.870 | 232.129 | 228.226 | 234.012 | 232.528 | 237.189 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 216.427 | 232.989 | 230.364 | 225.497 | 233.960 | 239.791 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 154.640 | 151.689 | 147.946 | 136.116 | 144.729 | 188.263 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 234.050 | 233.479 | 238.197 | 237.165 | 242.167 | 244.665 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 222.083 | 236.304 | 233.826 | 234.235 | 229.847 | 237.831 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.232 | 5.232 | 6.660 | 5.299 | 7.411 | 14.791 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 4.783 | 4.369 | 4.980 | 4.561 | 7.269 | 11.239 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 28.123 | 28.158 | 28.084 | 27.854 | 31.550 | 47.519 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 27.291 | 27.483 | 27.131 | 26.969 | 30.414 | 46.845 | 59.843 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 27.007 | 27.481 | 27.390 | 27.429 | 30.160 | 47.730 | 63.357 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 26.215 | 26.307 | 26.446 | 26.302 | 29.691 | 39.209 | 60.898 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.679 | 11.067 | 11.015 | 10.575 | 16.264 | 19.805 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 11.055 | 11.022 | 10.852 | 10.756 | 15.957 | 19.607 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 11.048 | 11.305 | 10.728 | 10.713 | 15.671 | 19.931 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 10.392 | 10.544 | 10.557 | 10.375 | 16.136 | 18.433 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 693.744 | 1039.026 | 744.371 | 732.004 | 833.730 | 1081.823 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 677.823 | 695.960 | 657.733 | 714.188 | 633.876 | 675.672 | 769.572 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 664.184 | 669.290 | 659.328 | 666.912 | 705.629 | 766.825 | 752.814 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 686.686 | 754.316 | 676.776 | 743.127 | 731.358 | 764.179 | 751.999 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 155.170 | 163.750 | 157.601 | 169.933 | 179.774 | 190.791 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 167.546 | 168.445 | 154.312 | 177.440 | 130.492 | 117.532 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 162.590 | 169.762 | 165.724 | 124.683 | 162.325 | 124.809 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 142.726 | 169.552 | 159.799 | 170.471 | 159.790 | 175.928 | — |
