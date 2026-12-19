| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 34/36 | 34/36 |
| Synthetic cold | 22/36 | 25/36 | 23/36 | 30/36 |
| Million entries warm | 6/8 | 8/8 | 6/8 | 8/8 |
| Production warm | 35/36 | 35/36 | 34/36 | 35/36 |
| Production cold | 23/36 | 24/36 | 21/36 | 21/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 5/8 | 4/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.307 | 1.273 | 1.831 | 1.808 | 1.569 | 4.387 | — |
| Synthetic warm | kujo-source | all | 1 | 0.956 | 0.914 | 0.955 | 0.927 | 1.072 | 2.295 | 1.252 |
| Synthetic warm | kujo-source | extension | 1 | 0.967 | 0.955 | 1.004 | 0.957 | 1.077 | 2.614 | 1.303 |
| Synthetic warm | kujo-source | regex | 1 | 0.928 | 0.901 | 0.925 | 0.913 | 1.096 | 2.437 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.147 | 1.138 | 1.152 | 1.135 | 1.264 | 3.111 | 1.445 |
| Synthetic warm | kujo-source | sorted | 1 | 2.753 | 2.389 | 2.426 | 2.418 | 2.488 | 3.797 | 2.564 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.938 | 0.910 | 0.953 | 0.925 | 1.130 | 2.213 | 1.220 |
| Synthetic warm | kujo-source | first | 1 | 0.797 | 0.770 | 0.798 | 0.779 | 0.861 | 1.832 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.755 | 0.722 | 0.735 | 0.735 | 0.796 | 1.381 | — |
| Synthetic warm | kujo-source | default | 8 | 1.289 | 1.261 | 1.287 | 1.241 | 1.631 | 5.452 | — |
| Synthetic warm | kujo-source | all | 8 | 0.977 | 0.973 | 0.985 | 0.949 | 1.384 | 4.774 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.009 | 0.979 | 0.990 | 0.962 | 1.366 | 4.165 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.925 | 0.923 | 0.943 | 0.914 | 1.498 | 4.811 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.640 | 1.556 | 1.579 | 1.596 | 1.554 | 5.244 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.367 | 2.370 | 2.390 | 2.330 | 2.861 | 5.191 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.946 | 0.938 | 0.945 | 0.946 | 1.423 | 3.743 | — |
| Synthetic warm | kujo-source | first | 8 | 0.791 | 0.792 | 0.808 | 0.756 | 0.894 | 3.127 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.748 | 0.757 | 0.737 | 0.733 | 0.821 | 1.372 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.997 | 3.961 | 3.974 | 3.973 | 4.348 | 9.619 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.288 | 13.336 | 13.352 | 13.316 | 14.685 | 25.048 | 20.033 |
| Synthetic warm | generated-30000 | extension | 1 | 12.796 | 12.716 | 12.874 | 12.635 | 13.571 | 23.859 | 24.991 |
| Synthetic warm | generated-30000 | regex | 1 | 12.842 | 12.743 | 12.815 | 12.722 | 14.804 | 24.819 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 55.630 | 56.169 | 55.477 | 55.291 | 60.574 | 126.214 | 66.782 |
| Synthetic warm | generated-30000 | sorted | 1 | 21.095 | 21.132 | 21.241 | 21.154 | 22.649 | 32.310 | 26.401 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.328 | 12.261 | 12.416 | 12.397 | 14.208 | 21.068 | 22.133 |
| Synthetic warm | generated-30000 | first | 1 | 0.803 | 0.786 | 0.804 | 0.790 | 0.919 | 2.054 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.777 | 0.738 | 0.778 | 0.745 | 0.816 | 1.404 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.853 | 2.694 | 2.721 | 2.789 | 3.022 | 7.962 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.135 | 6.497 | 6.114 | 5.937 | 6.698 | 14.920 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.588 | 5.523 | 5.599 | 5.549 | 6.239 | 12.211 | — |
| Synthetic warm | generated-30000 | regex | 8 | 6.043 | 5.790 | 5.677 | 5.536 | 6.792 | 13.489 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 17.552 | 18.887 | 17.523 | 17.511 | 20.975 | 41.831 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.770 | 14.999 | 14.733 | 14.402 | 15.763 | 20.761 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.210 | 5.222 | 5.306 | 5.147 | 6.055 | 10.473 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.803 | 0.773 | 0.800 | 0.760 | 0.905 | 2.542 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.749 | 0.737 | 0.752 | 0.732 | 0.799 | 1.365 | — |
| Synthetic cold | kujo-source | default | 1 | 14.519 | 11.384 | 11.122 | 10.124 | 15.645 | 22.434 | — |
| Synthetic cold | kujo-source | all | 1 | 11.742 | 7.650 | 8.996 | 7.665 | 10.460 | 27.295 | 9.346 |
| Synthetic cold | kujo-source | extension | 1 | 9.829 | 10.559 | 8.742 | 7.682 | 9.875 | 18.727 | 10.019 |
| Synthetic cold | kujo-source | regex | 1 | 8.675 | 7.784 | 8.626 | 7.247 | 11.261 | 39.736 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.069 | 8.244 | 10.039 | 8.191 | 12.245 | 20.790 | 9.933 |
| Synthetic cold | kujo-source | sorted | 1 | 15.299 | 16.078 | 13.718 | 12.490 | 21.028 | 21.366 | 12.387 |
| Synthetic cold | kujo-source | traversal-only | 1 | 13.381 | 10.178 | 14.078 | 10.136 | 11.150 | 19.678 | 11.246 |
| Synthetic cold | kujo-source | first | 1 | 6.661 | 4.816 | 23.162 | 5.379 | 8.366 | 14.258 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.702 | 4.240 | 5.692 | 4.589 | 21.556 | 11.744 | — |
| Synthetic cold | kujo-source | default | 8 | 12.439 | 9.347 | 10.538 | 8.715 | 11.659 | 24.018 | — |
| Synthetic cold | kujo-source | all | 8 | 7.659 | 7.771 | 7.741 | 6.148 | 8.217 | 24.249 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.172 | 6.547 | 7.953 | 7.552 | 9.462 | 54.802 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.447 | 19.706 | 9.841 | 7.155 | 8.693 | 21.033 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.603 | 7.350 | 12.562 | 21.934 | 9.026 | 24.855 | — |
| Synthetic cold | kujo-source | sorted | 8 | 14.011 | 15.317 | 12.982 | 14.084 | 14.449 | 22.265 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.031 | 17.207 | 11.982 | 7.143 | 8.997 | 17.202 | — |
| Synthetic cold | kujo-source | first | 8 | 9.006 | 5.135 | 8.428 | 5.217 | 10.091 | 16.211 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.799 | 4.379 | 5.938 | 4.835 | 8.379 | 18.444 | — |
| Synthetic cold | generated-30000 | default | 1 | 97.255 | 281.538 | 62.469 | 101.518 | 55.452 | 105.039 | — |
| Synthetic cold | generated-30000 | all | 1 | 160.137 | 259.513 | 132.493 | 173.866 | 114.597 | 257.763 | 149.676 |
| Synthetic cold | generated-30000 | extension | 1 | 108.295 | 131.108 | 111.627 | 122.245 | 136.691 | 227.490 | 808.696 |
| Synthetic cold | generated-30000 | regex | 1 | 299.394 | 150.509 | 392.288 | 203.193 | 413.858 | 266.477 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 423.496 | 383.305 | 400.991 | 343.421 | 407.840 | 545.472 | 392.492 |
| Synthetic cold | generated-30000 | sorted | 1 | 151.918 | 186.317 | 135.202 | 130.629 | 142.136 | 176.790 | 127.974 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 151.646 | 166.166 | 131.303 | 137.296 | 114.027 | 139.697 | 218.636 |
| Synthetic cold | generated-30000 | first | 1 | 6.035 | 4.574 | 5.750 | 4.928 | 7.364 | 15.917 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.067 | 4.267 | 4.500 | 4.253 | 6.387 | 11.501 | — |
| Synthetic cold | generated-30000 | default | 8 | 32.243 | 28.689 | 48.077 | 30.409 | 30.101 | 50.966 | — |
| Synthetic cold | generated-30000 | all | 8 | 31.546 | 30.412 | 61.370 | 28.403 | 33.876 | 56.289 | — |
| Synthetic cold | generated-30000 | extension | 8 | 61.625 | 33.867 | 39.094 | 28.224 | 32.348 | 84.886 | — |
| Synthetic cold | generated-30000 | regex | 8 | 45.077 | 44.360 | 26.380 | 26.254 | 31.910 | 46.384 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 84.047 | 96.090 | 114.716 | 72.984 | 257.909 | 230.725 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 38.925 | 123.826 | 75.666 | 45.957 | 48.253 | 57.435 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 45.594 | 27.002 | 102.973 | 42.857 | 70.933 | 91.607 | — |
| Synthetic cold | generated-30000 | first | 8 | 11.617 | 5.235 | 5.922 | 10.518 | 8.192 | 18.022 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.452 | 4.213 | 4.608 | 4.401 | 6.693 | 13.413 | — |
| Million entries warm | generated-1000000 | default | 1 | 87.150 | 87.428 | 87.439 | 87.312 | 97.697 | 210.236 | — |
| Million entries warm | generated-1000000 | all | 1 | 873.527 | 575.264 | 873.374 | 575.844 | 629.337 | 977.078 | 750.262 |
| Million entries warm | generated-1000000 | extension | 1 | 386.188 | 386.678 | 386.346 | 385.955 | 409.945 | 690.615 | 802.013 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 369.839 | 369.790 | 370.845 | 373.099 | 423.449 | 584.898 | 673.044 |
| Million entries warm | generated-1000000 | default | 8 | 31.929 | 31.623 | 32.000 | 31.886 | 36.932 | 80.768 | — |
| Million entries warm | generated-1000000 | all | 8 | 457.531 | 313.792 | 389.859 | 314.534 | 335.984 | 429.933 | — |
| Million entries warm | generated-1000000 | extension | 8 | 133.262 | 133.122 | 134.265 | 133.090 | 147.343 | 236.166 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 127.418 | 128.196 | 127.769 | 127.858 | 151.904 | 211.642 | — |
| Production warm | linux-6.12 | default | 1 | 66.625 | 66.150 | 65.878 | 66.245 | 70.303 | 117.294 | — |
| Production warm | linux-6.12 | all | 1 | 62.169 | 62.352 | 68.228 | 64.914 | 67.925 | 118.120 | 139.863 |
| Production warm | linux-6.12 | extension | 1 | 66.655 | 62.792 | 61.262 | 61.154 | 66.986 | 96.901 | 136.753 |
| Production warm | linux-6.12 | regex | 1 | 59.340 | 59.124 | 59.467 | 59.612 | 67.304 | 94.475 | — |
| Production warm | linux-6.12 | metadata | 1 | 189.770 | 190.056 | 189.419 | 189.355 | 206.139 | 418.696 | 257.552 |
| Production warm | linux-6.12 | sorted | 1 | 79.995 | 79.786 | 80.759 | 79.542 | 86.215 | 146.479 | 133.474 |
| Production warm | linux-6.12 | traversal-only | 1 | 59.026 | 59.079 | 59.306 | 59.297 | 65.855 | 90.630 | 121.602 |
| Production warm | linux-6.12 | first | 1 | 0.799 | 0.803 | 0.819 | 0.775 | 0.892 | 1.983 | — |
| Production warm | linux-6.12 | startup | 1 | 0.750 | 0.737 | 0.755 | 0.749 | 0.834 | 1.385 | — |
| Production warm | linux-6.12 | default | 8 | 24.121 | 23.858 | 24.182 | 24.068 | 27.448 | 45.025 | — |
| Production warm | linux-6.12 | all | 8 | 22.619 | 22.454 | 22.996 | 22.553 | 25.968 | 40.192 | — |
| Production warm | linux-6.12 | extension | 8 | 21.125 | 20.912 | 21.170 | 21.009 | 23.945 | 36.287 | — |
| Production warm | linux-6.12 | regex | 8 | 21.133 | 21.004 | 21.387 | 21.079 | 25.341 | 37.060 | — |
| Production warm | linux-6.12 | metadata | 8 | 60.694 | 60.426 | 59.407 | 60.057 | 71.621 | 134.086 | — |
| Production warm | linux-6.12 | sorted | 8 | 44.363 | 44.115 | 44.400 | 44.834 | 49.208 | 58.602 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 19.851 | 19.706 | 19.902 | 19.549 | 23.220 | 33.755 | — |
| Production warm | linux-6.12 | first | 8 | 0.792 | 0.785 | 0.811 | 0.770 | 0.883 | 2.950 | — |
| Production warm | linux-6.12 | startup | 8 | 0.724 | 0.735 | 0.762 | 0.738 | 0.809 | 1.376 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 53.681 | 53.777 | 55.164 | 55.260 | 51.731 | 80.831 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 39.471 | 39.402 | 40.277 | 41.100 | 41.566 | 63.650 | 80.987 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 37.450 | 37.670 | 38.382 | 38.049 | 39.713 | 55.809 | 87.495 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 37.586 | 37.354 | 37.234 | 37.038 | 40.644 | 55.936 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 78.363 | 77.492 | 78.445 | 78.979 | 84.150 | 163.563 | 125.334 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 47.460 | 47.399 | 46.855 | 46.483 | 49.258 | 73.045 | 87.532 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 37.853 | 38.111 | 38.084 | 38.066 | 40.425 | 55.120 | 84.493 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.783 | 0.764 | 0.787 | 0.778 | 0.872 | 1.830 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.756 | 0.743 | 0.756 | 0.731 | 0.826 | 1.392 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 20.066 | 20.126 | 20.543 | 20.457 | 21.328 | 32.755 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 14.252 | 14.130 | 14.365 | 14.164 | 16.011 | 25.203 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 13.016 | 13.645 | 13.093 | 13.618 | 14.799 | 22.216 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 13.774 | 13.620 | 13.949 | 13.762 | 15.977 | 23.947 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 26.201 | 26.264 | 25.618 | 25.628 | 30.016 | 54.730 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 22.673 | 22.442 | 23.178 | 22.834 | 26.937 | 31.639 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 13.124 | 13.180 | 13.159 | 12.851 | 14.961 | 21.561 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.792 | 0.786 | 0.808 | 0.767 | 0.890 | 3.030 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.740 | 0.765 | 0.761 | 0.743 | 0.810 | 1.371 | — |
| Production cold | linux-6.12 | default | 1 | 1731.089 | 1393.139 | 1039.959 | 1696.756 | 1470.906 | 1631.300 | — |
| Production cold | linux-6.12 | all | 1 | 1545.812 | 1603.435 | 1540.810 | 2185.091 | 2303.513 | 2876.726 | 1401.593 |
| Production cold | linux-6.12 | extension | 1 | 3390.572 | 2759.976 | 1462.104 | 2158.415 | 2282.193 | 2588.391 | 2384.217 |
| Production cold | linux-6.12 | regex | 1 | 1887.097 | 1960.727 | 2879.153 | 2199.492 | 2691.768 | 1808.323 | — |
| Production cold | linux-6.12 | metadata | 1 | 2615.175 | 1873.485 | 2794.355 | 3311.588 | 2666.442 | 2892.178 | 2949.795 |
| Production cold | linux-6.12 | sorted | 1 | 3163.122 | 2912.399 | 2082.431 | 2959.631 | 2283.983 | 2389.500 | 2177.619 |
| Production cold | linux-6.12 | traversal-only | 1 | 1889.839 | 1664.689 | 2605.618 | 2318.473 | 2323.997 | 1965.915 | 2414.486 |
| Production cold | linux-6.12 | first | 1 | 7.139 | 5.943 | 6.363 | 5.115 | 8.382 | 14.782 | — |
| Production cold | linux-6.12 | startup | 1 | 4.763 | 4.830 | 4.711 | 4.438 | 19.849 | 13.222 | — |
| Production cold | linux-6.12 | default | 8 | 401.510 | 452.130 | 387.134 | 294.545 | 459.486 | 577.073 | — |
| Production cold | linux-6.12 | all | 8 | 233.927 | 199.346 | 446.247 | 564.745 | 235.605 | 226.016 | — |
| Production cold | linux-6.12 | extension | 8 | 258.504 | 256.662 | 410.188 | 594.487 | 578.789 | 396.983 | — |
| Production cold | linux-6.12 | regex | 8 | 315.720 | 246.944 | 277.762 | 224.768 | 783.216 | 248.587 | — |
| Production cold | linux-6.12 | metadata | 8 | 385.262 | 356.830 | 682.857 | 534.056 | 510.494 | 616.305 | — |
| Production cold | linux-6.12 | sorted | 8 | 187.873 | 292.953 | 384.144 | 278.307 | 251.896 | 449.033 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 258.721 | 315.921 | 382.057 | 352.455 | 235.556 | 213.789 | — |
| Production cold | linux-6.12 | first | 8 | 6.198 | 5.087 | 5.927 | 4.950 | 11.990 | 14.488 | — |
| Production cold | linux-6.12 | startup | 8 | 5.404 | 4.236 | 4.685 | 4.276 | 6.752 | 13.484 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1231.759 | 1996.522 | 1671.966 | 1742.864 | 1830.350 | 1342.691 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1281.227 | 1508.714 | 1316.182 | 1391.279 | 1057.554 | 1568.829 | 1184.132 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1058.128 | 1499.894 | 1164.882 | 1778.987 | 1337.267 | 1712.318 | 1510.999 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1663.336 | 1686.988 | 1172.255 | 1289.668 | 1082.336 | 907.186 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1638.319 | 1595.861 | 1578.750 | 1702.109 | 2316.507 | 1655.961 | 1906.037 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 966.168 | 797.913 | 1333.395 | 1009.373 | 1503.948 | 1520.206 | 1076.553 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1244.582 | 1593.759 | 1947.521 | 980.516 | 1101.916 | 1122.467 | 1776.134 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.578 | 7.924 | 6.230 | 5.809 | 7.779 | 14.757 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.029 | 4.459 | 5.070 | 4.541 | 7.104 | 15.685 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 226.997 | 244.458 | 226.014 | 215.105 | 217.480 | 205.591 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 234.501 | 146.773 | 234.431 | 214.214 | 250.906 | 317.561 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 352.960 | 271.594 | 259.265 | 181.461 | 295.185 | 202.250 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 227.975 | 146.419 | 186.400 | 305.965 | 221.861 | 177.763 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 162.751 | 213.613 | 164.170 | 174.424 | 147.525 | 187.670 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 265.760 | 213.668 | 259.926 | 187.966 | 219.697 | 261.446 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 218.658 | 216.843 | 458.118 | 390.199 | 233.991 | 464.413 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.612 | 5.197 | 6.317 | 5.512 | 7.561 | 15.078 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.071 | 4.755 | 37.803 | 10.232 | 6.726 | 16.924 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 25.852 | 25.963 | 25.886 | 25.861 | 29.622 | 43.938 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 25.535 | 25.718 | 25.468 | 25.197 | 28.860 | 43.340 | 58.049 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 25.473 | 25.680 | 25.725 | 25.541 | 28.717 | 44.966 | 61.617 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 24.862 | 24.810 | 25.137 | 24.714 | 28.403 | 38.010 | 59.658 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.168 | 10.409 | 10.339 | 10.343 | 15.577 | 18.874 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.115 | 10.176 | 9.948 | 9.782 | 14.696 | 18.391 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 10.150 | 10.104 | 10.059 | 10.109 | 14.700 | 19.053 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.667 | 9.904 | 9.662 | 9.592 | 14.647 | 17.290 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 1633.596 | 1774.466 | 2328.160 | 1266.210 | 1984.024 | 2298.882 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 2351.754 | 1908.254 | 1699.558 | 986.784 | 1124.267 | 1151.637 | 1171.182 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 941.971 | 1168.045 | 1397.948 | 1117.299 | 1772.913 | 1352.090 | 997.007 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 853.852 | 919.539 | 1142.650 | 1410.651 | 1150.442 | 1070.427 | 974.107 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 138.050 | 170.656 | 197.226 | 120.352 | 179.566 | 141.979 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 159.659 | 135.714 | 131.601 | 163.059 | 159.077 | 161.341 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 185.218 | 179.121 | 115.121 | 154.601 | 161.105 | 254.197 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 308.020 | 293.222 | 191.409 | 175.690 | 138.989 | 175.946 | — |
