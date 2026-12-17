| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 35/36 | 36/36 | 36/36 |
| Synthetic cold | 28/36 | 30/36 | 28/36 | 28/36 |
| Million entries warm | 7/8 | 8/8 | 8/8 | 7/8 |
| Production warm | 35/36 | 35/36 | 36/36 | 34/36 |
| Production cold | 23/36 | 26/36 | 22/36 | 20/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 4/8 | 4/8 | 4/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.248 | 1.227 | 1.266 | 1.211 | 1.279 | 4.142 | — |
| Synthetic warm | kujo-source | all | 1 | 0.962 | 0.940 | 1.004 | 0.921 | 1.089 | 2.370 | 1.264 |
| Synthetic warm | kujo-source | extension | 1 | 0.980 | 0.946 | 0.978 | 0.940 | 1.086 | 2.667 | 1.310 |
| Synthetic warm | kujo-source | regex | 1 | 0.896 | 0.853 | 0.884 | 0.850 | 1.097 | 2.257 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.105 | 1.111 | 1.116 | 1.070 | 1.265 | 3.030 | 1.415 |
| Synthetic warm | kujo-source | sorted | 1 | 2.329 | 2.321 | 2.362 | 2.296 | 2.455 | 3.773 | 2.497 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.911 | 0.889 | 0.905 | 0.860 | 1.135 | 2.147 | 1.182 |
| Synthetic warm | kujo-source | first | 1 | 0.797 | 0.761 | 0.781 | 0.771 | 0.875 | 1.834 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.746 | 0.736 | 0.744 | 0.721 | 0.786 | 1.358 | — |
| Synthetic warm | kujo-source | default | 8 | 1.273 | 1.243 | 1.262 | 1.236 | 1.657 | 5.438 | — |
| Synthetic warm | kujo-source | all | 8 | 0.952 | 0.939 | 0.968 | 0.955 | 1.446 | 3.925 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.018 | 0.961 | 0.983 | 0.936 | 1.401 | 4.896 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.928 | 0.911 | 0.934 | 0.888 | 1.384 | 4.687 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.138 | 1.119 | 1.141 | 1.113 | 1.523 | 5.185 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.350 | 2.357 | 2.370 | 2.379 | 2.792 | 6.085 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.933 | 0.906 | 0.943 | 0.888 | 1.461 | 3.663 | — |
| Synthetic warm | kujo-source | first | 8 | 0.781 | 0.771 | 0.790 | 0.770 | 0.879 | 3.336 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.774 | 0.715 | 0.759 | 0.759 | 0.817 | 1.384 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.923 | 3.975 | 3.991 | 3.928 | 4.322 | 9.584 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.363 | 13.199 | 13.141 | 13.117 | 14.619 | 25.739 | 19.887 |
| Synthetic warm | generated-30000 | extension | 1 | 12.721 | 12.784 | 12.759 | 12.714 | 13.646 | 23.875 | 24.996 |
| Synthetic warm | generated-30000 | regex | 1 | 12.638 | 12.614 | 12.640 | 12.514 | 15.317 | 24.985 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 55.929 | 53.908 | 53.885 | 52.640 | 59.139 | 122.600 | 64.518 |
| Synthetic warm | generated-30000 | sorted | 1 | 20.526 | 20.679 | 20.623 | 20.698 | 22.825 | 33.742 | 26.644 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.064 | 12.070 | 12.045 | 11.999 | 13.854 | 20.635 | 22.010 |
| Synthetic warm | generated-30000 | first | 1 | 0.778 | 0.761 | 0.772 | 0.767 | 0.877 | 1.981 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.770 | 0.727 | 0.759 | 0.743 | 0.833 | 1.388 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.804 | 2.754 | 2.858 | 2.581 | 3.252 | 7.817 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.530 | 6.905 | 5.933 | 5.916 | 6.875 | 14.411 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.599 | 5.480 | 5.594 | 5.505 | 6.100 | 13.569 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.550 | 5.554 | 5.524 | 5.469 | 6.639 | 12.512 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 17.025 | 17.263 | 17.722 | 17.013 | 20.803 | 41.231 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.902 | 14.570 | 14.739 | 14.625 | 15.437 | 20.545 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.198 | 5.193 | 5.219 | 5.117 | 6.072 | 11.407 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.769 | 0.762 | 0.789 | 0.738 | 0.858 | 2.336 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.750 | 0.735 | 0.754 | 0.739 | 0.813 | 1.371 | — |
| Synthetic cold | kujo-source | default | 1 | 10.614 | 10.131 | 10.812 | 9.773 | 13.031 | 22.990 | — |
| Synthetic cold | kujo-source | all | 1 | 8.126 | 6.754 | 7.661 | 7.078 | 9.507 | 16.531 | 9.384 |
| Synthetic cold | kujo-source | extension | 1 | 9.296 | 7.395 | 7.937 | 6.816 | 9.845 | 19.020 | 9.285 |
| Synthetic cold | kujo-source | regex | 1 | 9.050 | 6.598 | 7.909 | 7.049 | 9.335 | 17.627 | — |
| Synthetic cold | kujo-source | metadata | 1 | 8.803 | 7.780 | 8.973 | 7.729 | 9.869 | 18.390 | 9.424 |
| Synthetic cold | kujo-source | sorted | 1 | 14.456 | 12.907 | 12.801 | 13.074 | 14.869 | 20.811 | 12.281 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.498 | 7.472 | 8.283 | 7.720 | 9.969 | 18.227 | 10.308 |
| Synthetic cold | kujo-source | first | 1 | 6.006 | 4.658 | 5.536 | 4.736 | 6.954 | 14.516 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.293 | 4.286 | 4.769 | 4.700 | 6.396 | 12.252 | — |
| Synthetic cold | kujo-source | default | 8 | 10.693 | 9.918 | 10.136 | 11.313 | 10.455 | 22.383 | — |
| Synthetic cold | kujo-source | all | 8 | 8.850 | 6.708 | 8.048 | 8.313 | 8.577 | 16.899 | — |
| Synthetic cold | kujo-source | extension | 8 | 7.899 | 7.103 | 19.390 | 7.786 | 8.374 | 30.715 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.033 | 7.010 | 20.171 | 6.809 | 9.453 | 22.440 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.159 | 9.335 | 9.355 | 9.053 | 8.855 | 19.290 | — |
| Synthetic cold | kujo-source | sorted | 8 | 13.349 | 13.118 | 12.689 | 14.731 | 13.736 | 23.268 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.628 | 7.209 | 8.240 | 8.943 | 9.865 | 17.295 | — |
| Synthetic cold | kujo-source | first | 8 | 6.202 | 4.864 | 5.941 | 5.089 | 7.655 | 15.590 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.514 | 4.416 | 5.765 | 4.930 | 6.600 | 11.056 | — |
| Synthetic cold | generated-30000 | default | 1 | 66.822 | 45.925 | 54.446 | 55.035 | 48.887 | 69.435 | — |
| Synthetic cold | generated-30000 | all | 1 | 137.829 | 189.904 | 139.794 | 113.265 | 176.574 | 300.331 | 110.352 |
| Synthetic cold | generated-30000 | extension | 1 | 102.103 | 105.006 | 104.087 | 101.880 | 100.837 | 249.233 | 146.863 |
| Synthetic cold | generated-30000 | regex | 1 | 128.341 | 105.857 | 279.178 | 254.237 | 200.155 | 171.804 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 521.921 | 492.005 | 318.225 | 288.899 | 910.878 | 587.047 | 536.807 |
| Synthetic cold | generated-30000 | sorted | 1 | 151.782 | 192.381 | 201.031 | 240.498 | 153.174 | 221.493 | 127.613 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 305.565 | 139.097 | 159.638 | 277.171 | 285.768 | 147.464 | 274.840 |
| Synthetic cold | generated-30000 | first | 1 | 5.723 | 4.548 | 5.476 | 4.568 | 7.295 | 15.468 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.064 | 4.225 | 5.013 | 4.293 | 6.276 | 11.343 | — |
| Synthetic cold | generated-30000 | default | 8 | 29.247 | 27.567 | 30.501 | 55.902 | 37.074 | 53.731 | — |
| Synthetic cold | generated-30000 | all | 8 | 27.642 | 26.236 | 31.572 | 29.621 | 76.053 | 241.279 | — |
| Synthetic cold | generated-30000 | extension | 8 | 32.243 | 26.547 | 29.370 | 29.550 | 31.210 | 50.449 | — |
| Synthetic cold | generated-30000 | regex | 8 | 28.908 | 88.186 | 29.405 | 26.132 | 42.109 | 50.327 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 92.341 | 157.792 | 72.851 | 71.803 | 87.533 | 106.750 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 37.299 | 36.105 | 37.582 | 37.986 | 43.740 | 49.656 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 26.934 | 25.950 | 30.447 | 25.779 | 29.670 | 39.528 | — |
| Synthetic cold | generated-30000 | first | 8 | 5.797 | 4.747 | 5.593 | 4.737 | 6.994 | 16.163 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.260 | 4.384 | 4.865 | 4.905 | 10.591 | 12.040 | — |
| Million entries warm | generated-1000000 | default | 1 | 84.317 | 84.745 | 85.529 | 85.615 | 96.459 | 203.745 | — |
| Million entries warm | generated-1000000 | all | 1 | 547.173 | 567.891 | 524.444 | 571.921 | 619.308 | 878.226 | 878.607 |
| Million entries warm | generated-1000000 | extension | 1 | 382.726 | 381.693 | 385.405 | 381.910 | 410.209 | 677.528 | 770.890 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 366.034 | 365.410 | 366.431 | 369.718 | 421.193 | 598.375 | 670.908 |
| Million entries warm | generated-1000000 | default | 8 | 31.800 | 32.353 | 31.805 | 31.644 | 37.151 | 81.309 | — |
| Million entries warm | generated-1000000 | all | 8 | 335.844 | 311.548 | 311.911 | 390.928 | 333.023 | 429.940 | — |
| Million entries warm | generated-1000000 | extension | 8 | 131.909 | 132.837 | 132.716 | 132.468 | 146.785 | 239.441 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 126.870 | 126.947 | 126.505 | 126.820 | 151.097 | 209.239 | — |
| Production warm | linux-6.12 | default | 1 | 64.665 | 63.883 | 65.246 | 65.039 | 70.808 | 117.327 | — |
| Production warm | linux-6.12 | all | 1 | 59.697 | 60.153 | 60.937 | 61.075 | 67.408 | 107.689 | 117.054 |
| Production warm | linux-6.12 | extension | 1 | 58.506 | 58.175 | 59.152 | 58.546 | 63.502 | 92.903 | 127.978 |
| Production warm | linux-6.12 | regex | 1 | 57.396 | 57.819 | 57.553 | 57.129 | 66.796 | 94.302 | — |
| Production warm | linux-6.12 | metadata | 1 | 202.120 | 207.658 | 189.044 | 214.201 | 214.200 | 416.933 | 259.610 |
| Production warm | linux-6.12 | sorted | 1 | 83.811 | 104.558 | 83.824 | 99.163 | 90.838 | 159.812 | 141.171 |
| Production warm | linux-6.12 | traversal-only | 1 | 55.849 | 56.031 | 57.028 | 57.046 | 63.977 | 89.081 | 120.607 |
| Production warm | linux-6.12 | first | 1 | 0.788 | 0.768 | 0.789 | 0.764 | 0.868 | 1.918 | — |
| Production warm | linux-6.12 | startup | 1 | 0.767 | 0.736 | 0.781 | 0.754 | 0.857 | 1.460 | — |
| Production warm | linux-6.12 | default | 8 | 23.341 | 23.795 | 23.342 | 23.307 | 27.217 | 44.637 | — |
| Production warm | linux-6.12 | all | 8 | 21.966 | 22.243 | 22.694 | 21.877 | 25.776 | 40.256 | — |
| Production warm | linux-6.12 | extension | 8 | 20.580 | 20.508 | 20.707 | 20.644 | 23.743 | 36.233 | — |
| Production warm | linux-6.12 | regex | 8 | 20.594 | 20.542 | 20.695 | 20.740 | 25.145 | 38.193 | — |
| Production warm | linux-6.12 | metadata | 8 | 59.859 | 60.076 | 59.884 | 59.729 | 70.522 | 134.251 | — |
| Production warm | linux-6.12 | sorted | 8 | 43.831 | 44.966 | 44.468 | 44.595 | 48.778 | 59.791 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 20.587 | 20.609 | 20.631 | 20.643 | 24.273 | 34.950 | — |
| Production warm | linux-6.12 | first | 8 | 0.793 | 0.798 | 0.830 | 0.787 | 0.925 | 3.162 | — |
| Production warm | linux-6.12 | startup | 8 | 0.767 | 0.736 | 0.759 | 0.742 | 0.822 | 1.400 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 51.284 | 51.219 | 51.593 | 50.998 | 53.208 | 86.499 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 40.078 | 40.166 | 40.153 | 40.139 | 43.275 | 67.802 | 82.604 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 38.880 | 38.918 | 39.431 | 38.783 | 41.449 | 57.744 | 88.853 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 39.165 | 38.926 | 38.691 | 38.821 | 42.909 | 58.585 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 79.241 | 79.292 | 79.126 | 79.205 | 85.955 | 166.263 | 126.099 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 47.175 | 47.306 | 47.613 | 47.761 | 50.205 | 82.426 | 88.540 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 38.448 | 38.390 | 38.552 | 38.473 | 42.094 | 56.613 | 86.000 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.804 | 0.770 | 0.783 | 0.772 | 0.890 | 1.932 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.751 | 0.744 | 0.746 | 0.742 | 0.836 | 1.430 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 19.369 | 19.499 | 19.648 | 19.210 | 21.099 | 33.633 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 14.716 | 14.967 | 15.190 | 15.410 | 17.073 | 25.971 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.006 | 13.589 | 13.981 | 13.984 | 15.491 | 23.032 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 13.788 | 13.643 | 13.773 | 14.548 | 16.413 | 23.258 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 26.569 | 26.770 | 26.589 | 26.594 | 31.253 | 55.378 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 23.168 | 23.002 | 23.248 | 23.188 | 25.083 | 32.597 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 13.884 | 13.965 | 13.581 | 13.436 | 15.570 | 22.329 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.796 | 0.777 | 0.807 | 0.755 | 0.894 | 2.468 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.757 | 0.742 | 0.762 | 0.739 | 0.821 | 1.431 | — |
| Production cold | linux-6.12 | default | 1 | 1852.428 | 1908.576 | 1602.285 | 1653.349 | 1552.535 | 1459.895 | — |
| Production cold | linux-6.12 | all | 1 | 1645.004 | 1743.680 | 2033.211 | 1767.629 | 1897.927 | 1865.326 | 2209.343 |
| Production cold | linux-6.12 | extension | 1 | 1395.301 | 1203.932 | 1377.349 | 1138.590 | 1936.118 | 1446.502 | 1968.930 |
| Production cold | linux-6.12 | regex | 1 | 1658.157 | 1377.154 | 1889.978 | 2361.975 | 1360.599 | 1568.480 | — |
| Production cold | linux-6.12 | metadata | 1 | 1822.416 | 2048.348 | 3484.571 | 2223.706 | 3074.166 | 2807.796 | 3368.231 |
| Production cold | linux-6.12 | sorted | 1 | 1787.231 | 1331.230 | 1630.768 | 1596.452 | 1855.438 | 1458.787 | 1266.971 |
| Production cold | linux-6.12 | traversal-only | 1 | 1542.049 | 1120.296 | 1344.291 | 2523.764 | 1141.459 | 1479.237 | 1264.201 |
| Production cold | linux-6.12 | first | 1 | 7.285 | 8.300 | 6.037 | 4.963 | 8.650 | 16.017 | — |
| Production cold | linux-6.12 | startup | 1 | 5.936 | 4.491 | 5.093 | 4.600 | 6.493 | 11.636 | — |
| Production cold | linux-6.12 | default | 8 | 206.581 | 250.665 | 194.747 | 267.982 | 287.095 | 255.952 | — |
| Production cold | linux-6.12 | all | 8 | 280.052 | 195.426 | 440.278 | 291.616 | 162.370 | 468.012 | — |
| Production cold | linux-6.12 | extension | 8 | 265.389 | 363.258 | 331.293 | 470.536 | 685.666 | 472.759 | — |
| Production cold | linux-6.12 | regex | 8 | 269.649 | 487.727 | 213.317 | 273.239 | 146.111 | 353.909 | — |
| Production cold | linux-6.12 | metadata | 8 | 274.288 | 272.518 | 265.406 | 343.582 | 278.401 | 396.409 | — |
| Production cold | linux-6.12 | sorted | 8 | 196.793 | 270.519 | 208.741 | 276.864 | 216.875 | 300.456 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 198.496 | 283.965 | 291.784 | 279.465 | 264.280 | 301.757 | — |
| Production cold | linux-6.12 | first | 8 | 6.501 | 5.651 | 6.470 | 5.441 | 8.586 | 16.740 | — |
| Production cold | linux-6.12 | startup | 8 | 5.212 | 4.763 | 5.537 | 5.163 | 7.263 | 12.035 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1197.033 | 1396.198 | 971.563 | 1298.582 | 898.846 | 976.401 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1889.270 | 1484.125 | 1481.450 | 1437.328 | 3042.250 | 1725.777 | 1682.783 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1978.468 | 1292.705 | 1053.208 | 1205.681 | 1988.701 | 1152.686 | 1670.211 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1130.630 | 1490.305 | 1074.354 | 1204.998 | 1956.740 | 1278.247 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1729.408 | 1758.899 | 1110.171 | 1405.544 | 1809.519 | 2003.409 | 1294.454 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1644.413 | 1099.407 | 1792.247 | 1340.498 | 1161.287 | 3199.473 | 1295.000 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1274.914 | 999.093 | 1242.610 | 1230.678 | 1071.551 | 1345.277 | 1238.221 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.533 | 5.353 | 6.771 | 5.359 | 7.891 | 16.197 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.093 | 4.594 | 6.208 | 4.832 | 6.827 | 12.053 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 179.540 | 173.180 | 154.513 | 215.757 | 161.960 | 230.906 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 196.211 | 156.830 | 233.602 | 167.657 | 183.073 | 249.372 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 295.688 | 200.684 | 156.222 | 245.252 | 150.637 | 252.862 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 135.679 | 166.627 | 227.431 | 206.304 | 229.836 | 257.353 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 199.048 | 151.184 | 154.191 | 209.253 | 156.918 | 220.047 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 192.842 | 161.795 | 243.053 | 213.651 | 208.675 | 156.406 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 234.862 | 235.774 | 195.760 | 222.388 | 217.295 | 236.572 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.741 | 5.240 | 6.007 | 5.424 | 7.554 | 16.032 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.237 | 4.965 | 6.456 | 4.923 | 7.428 | 16.312 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 24.891 | 25.152 | 24.961 | 24.816 | 29.292 | 43.403 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 24.372 | 24.509 | 24.834 | 24.434 | 28.186 | 42.449 | 57.592 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 24.551 | 24.617 | 24.971 | 24.550 | 28.602 | 43.349 | 61.193 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 23.883 | 23.846 | 24.127 | 23.940 | 28.046 | 37.663 | 59.329 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.221 | 10.130 | 10.209 | 10.097 | 15.352 | 18.743 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.019 | 10.011 | 10.074 | 9.824 | 14.542 | 18.558 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 10.170 | 10.207 | 10.004 | 10.093 | 14.882 | 19.162 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.511 | 9.488 | 9.321 | 9.585 | 14.497 | 16.674 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 781.585 | 836.278 | 1213.294 | 1324.641 | 908.702 | 1026.986 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 1474.585 | 1991.294 | 2249.681 | 1897.219 | 1606.699 | 1392.065 | 781.117 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 1643.843 | 1379.618 | 1246.114 | 1211.410 | 1279.047 | 1122.378 | 927.336 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 1450.304 | 994.873 | 1841.148 | 1264.479 | 1424.421 | 1395.802 | 1607.983 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 201.740 | 135.410 | 113.587 | 152.608 | 118.562 | 208.492 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 188.686 | 94.766 | 152.629 | 175.381 | 157.448 | 139.761 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 243.669 | 102.914 | 147.962 | 108.919 | 490.441 | 171.039 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 107.999 | 176.710 | 188.581 | 110.182 | 174.905 | 145.535 | — |
