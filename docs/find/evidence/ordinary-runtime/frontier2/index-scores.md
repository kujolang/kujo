| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 34/36 | 36/36 |
| Synthetic cold | 28/36 | 27/36 | 28/36 | 31/36 |
| Million entries warm | 8/8 | 8/8 | 7/8 | 8/8 |
| Production warm | 33/36 | 35/36 | 35/36 | 34/36 |
| Production cold | 26/36 | 24/36 | 24/36 | 25/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 3/8 | 4/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.341 | 1.255 | 1.328 | 1.318 | 1.383 | 4.398 | — |
| Synthetic warm | kujo-source | all | 1 | 1.016 | 0.987 | 1.055 | 0.976 | 1.182 | 2.524 | 1.324 |
| Synthetic warm | kujo-source | extension | 1 | 1.034 | 0.979 | 1.186 | 1.021 | 1.184 | 2.886 | 1.451 |
| Synthetic warm | kujo-source | regex | 1 | 0.982 | 0.953 | 0.991 | 0.931 | 1.184 | 2.609 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.230 | 1.213 | 1.247 | 1.176 | 1.412 | 3.414 | 1.631 |
| Synthetic warm | kujo-source | sorted | 1 | 2.711 | 2.706 | 2.611 | 2.599 | 2.796 | 4.276 | 2.752 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.035 | 0.987 | 1.030 | 0.977 | 1.244 | 2.465 | 1.348 |
| Synthetic warm | kujo-source | first | 1 | 0.904 | 0.840 | 0.871 | 0.851 | 1.021 | 2.112 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.790 | 0.777 | 0.810 | 0.809 | 0.897 | 1.558 | — |
| Synthetic warm | kujo-source | default | 8 | 1.317 | 1.297 | 1.368 | 1.279 | 1.811 | 5.908 | — |
| Synthetic warm | kujo-source | all | 8 | 1.068 | 0.965 | 1.040 | 0.963 | 1.617 | 3.968 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.059 | 1.016 | 1.123 | 1.038 | 1.545 | 5.140 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.001 | 0.931 | 1.023 | 0.951 | 1.629 | 4.118 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.773 | 1.707 | 1.707 | 1.635 | 1.687 | 5.587 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.508 | 2.473 | 2.508 | 2.490 | 3.105 | 5.838 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.992 | 0.965 | 1.009 | 0.955 | 1.528 | 3.895 | — |
| Synthetic warm | kujo-source | first | 8 | 0.855 | 0.801 | 0.833 | 0.815 | 0.934 | 3.184 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.814 | 0.752 | 0.780 | 0.772 | 0.884 | 1.492 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.368 | 4.371 | 4.375 | 4.326 | 4.712 | 10.312 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.975 | 14.100 | 14.035 | 14.004 | 15.364 | 26.011 | 20.692 |
| Synthetic warm | generated-30000 | extension | 1 | 13.223 | 13.316 | 13.450 | 13.328 | 14.197 | 24.677 | 25.738 |
| Synthetic warm | generated-30000 | regex | 1 | 13.349 | 13.363 | 13.166 | 13.246 | 15.146 | 26.387 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 57.221 | 57.438 | 57.212 | 57.075 | 62.102 | 124.141 | 68.138 |
| Synthetic warm | generated-30000 | sorted | 1 | 21.913 | 22.044 | 22.221 | 22.114 | 23.386 | 32.758 | 27.141 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.985 | 12.885 | 12.950 | 12.891 | 14.735 | 21.502 | 22.845 |
| Synthetic warm | generated-30000 | first | 1 | 0.896 | 0.856 | 0.895 | 0.847 | 1.003 | 2.381 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.784 | 0.764 | 0.778 | 0.764 | 0.867 | 1.509 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.947 | 2.980 | 2.968 | 2.841 | 3.076 | 8.533 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.578 | 6.463 | 6.532 | 6.857 | 7.351 | 14.545 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.960 | 5.858 | 5.917 | 5.728 | 6.557 | 12.979 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.973 | 5.908 | 6.164 | 5.895 | 7.161 | 14.225 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 18.624 | 18.587 | 18.849 | 18.725 | 22.061 | 42.254 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 15.478 | 15.539 | 15.432 | 15.438 | 16.153 | 22.205 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.580 | 5.505 | 5.564 | 5.498 | 6.535 | 11.905 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.862 | 0.825 | 0.856 | 0.831 | 0.967 | 4.143 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.789 | 0.784 | 0.782 | 0.762 | 0.854 | 1.511 | — |
| Synthetic cold | kujo-source | default | 1 | 18.742 | 13.735 | 11.845 | 20.374 | 13.297 | 30.482 | — |
| Synthetic cold | kujo-source | all | 1 | 8.983 | 10.582 | 110.707 | 8.072 | 17.565 | 20.466 | 10.697 |
| Synthetic cold | kujo-source | extension | 1 | 10.219 | 10.842 | 10.426 | 8.254 | 10.523 | 31.290 | 11.713 |
| Synthetic cold | kujo-source | regex | 1 | 12.968 | 7.154 | 8.885 | 8.073 | 13.896 | 19.680 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.800 | 8.852 | 22.394 | 15.397 | 276.321 | 40.515 | 10.655 |
| Synthetic cold | kujo-source | sorted | 1 | 21.857 | 14.895 | 16.305 | 15.595 | 15.624 | 28.925 | 15.202 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.441 | 9.353 | 10.144 | 8.827 | 10.273 | 22.007 | 9.682 |
| Synthetic cold | kujo-source | first | 1 | 6.996 | 5.026 | 6.185 | 5.604 | 9.155 | 14.065 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.898 | 5.331 | 4.856 | 4.804 | 9.783 | 250.772 | — |
| Synthetic cold | kujo-source | default | 8 | 11.833 | 15.605 | 12.160 | 15.460 | 11.808 | 22.695 | — |
| Synthetic cold | kujo-source | all | 8 | 7.930 | 6.199 | 7.726 | 6.954 | 10.101 | 18.670 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.089 | 7.643 | 10.867 | 6.782 | 14.704 | 29.895 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.850 | 9.075 | 8.410 | 6.614 | 9.668 | 23.143 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.701 | 7.218 | 84.467 | 7.289 | 9.486 | 26.624 | — |
| Synthetic cold | kujo-source | sorted | 8 | 13.818 | 15.341 | 14.214 | 18.503 | 33.972 | 32.809 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.222 | 7.530 | 8.442 | 7.337 | 16.335 | 24.336 | — |
| Synthetic cold | kujo-source | first | 8 | 6.716 | 4.986 | 5.834 | 5.415 | 7.671 | 20.533 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.627 | 5.118 | 4.688 | 4.507 | 6.518 | 57.674 | — |
| Synthetic cold | generated-30000 | default | 1 | 99.843 | 85.942 | 141.673 | 198.096 | 119.731 | 117.095 | — |
| Synthetic cold | generated-30000 | all | 1 | 111.452 | 210.826 | 148.474 | 179.522 | 151.852 | 253.153 | 301.007 |
| Synthetic cold | generated-30000 | extension | 1 | 185.810 | 238.601 | 109.136 | 392.997 | 255.015 | 233.048 | 298.959 |
| Synthetic cold | generated-30000 | regex | 1 | 141.045 | 198.738 | 104.823 | 110.367 | 174.652 | 177.019 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 300.482 | 310.167 | 285.737 | 496.559 | 503.156 | 482.238 | 521.906 |
| Synthetic cold | generated-30000 | sorted | 1 | 296.182 | 245.412 | 129.409 | 135.081 | 146.358 | 194.737 | 180.137 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 121.134 | 119.519 | 108.879 | 116.428 | 137.760 | 142.865 | 140.643 |
| Synthetic cold | generated-30000 | first | 1 | 6.347 | 5.006 | 9.556 | 5.009 | 7.744 | 17.076 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.654 | 3.996 | 4.822 | 4.849 | 6.547 | 12.756 | — |
| Synthetic cold | generated-30000 | default | 8 | 37.995 | 26.253 | 30.598 | 26.428 | 31.010 | 53.616 | — |
| Synthetic cold | generated-30000 | all | 8 | 31.936 | 35.885 | 29.840 | 30.129 | 30.988 | 53.544 | — |
| Synthetic cold | generated-30000 | extension | 8 | 28.448 | 26.199 | 33.042 | 27.205 | 39.265 | 78.008 | — |
| Synthetic cold | generated-30000 | regex | 8 | 31.259 | 28.923 | 27.663 | 29.052 | 35.335 | 160.407 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 102.107 | 128.891 | 76.283 | 83.632 | 100.552 | 125.487 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 55.528 | 39.927 | 125.201 | 37.832 | 83.227 | 65.086 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 29.620 | 95.052 | 28.188 | 28.330 | 39.612 | 49.060 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.408 | 5.242 | 8.015 | 6.738 | 8.119 | 17.912 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.813 | 4.253 | 13.004 | 5.396 | 7.329 | 11.825 | — |
| Million entries warm | generated-1000000 | default | 1 | 87.359 | 87.313 | 88.401 | 87.588 | 97.730 | 202.202 | — |
| Million entries warm | generated-1000000 | all | 1 | 566.055 | 587.025 | 582.135 | 577.584 | 729.031 | 868.796 | 775.175 |
| Million entries warm | generated-1000000 | extension | 1 | 387.209 | 387.996 | 388.072 | 389.960 | 412.875 | 691.586 | 794.035 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 373.779 | 372.483 | 372.864 | 376.376 | 425.291 | 590.966 | 676.821 |
| Million entries warm | generated-1000000 | default | 8 | 32.853 | 32.693 | 32.911 | 33.139 | 38.110 | 82.295 | — |
| Million entries warm | generated-1000000 | all | 8 | 313.894 | 313.149 | 367.722 | 317.551 | 337.270 | 422.131 | — |
| Million entries warm | generated-1000000 | extension | 8 | 134.102 | 133.937 | 134.744 | 134.522 | 150.949 | 238.306 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 127.841 | 128.150 | 128.948 | 128.702 | 149.618 | 210.483 | — |
| Production warm | linux-6.12 | default | 1 | 83.374 | 69.957 | 67.058 | 66.786 | 71.428 | 123.968 | — |
| Production warm | linux-6.12 | all | 1 | 62.540 | 62.393 | 62.458 | 62.560 | 68.081 | 108.935 | 113.447 |
| Production warm | linux-6.12 | extension | 1 | 59.673 | 59.773 | 60.053 | 59.814 | 63.602 | 93.732 | 127.850 |
| Production warm | linux-6.12 | regex | 1 | 59.527 | 59.222 | 59.516 | 59.430 | 67.532 | 95.156 | — |
| Production warm | linux-6.12 | metadata | 1 | 192.112 | 191.559 | 190.665 | 191.680 | 207.811 | 417.106 | 258.994 |
| Production warm | linux-6.12 | sorted | 1 | 106.261 | 87.358 | 91.464 | 126.040 | 115.124 | 178.797 | 142.559 |
| Production warm | linux-6.12 | traversal-only | 1 | 59.527 | 59.800 | 59.346 | 59.417 | 66.330 | 92.392 | 121.695 |
| Production warm | linux-6.12 | first | 1 | 0.827 | 0.829 | 0.845 | 0.823 | 0.984 | 2.208 | — |
| Production warm | linux-6.12 | startup | 1 | 0.766 | 0.765 | 0.773 | 0.760 | 0.863 | 1.500 | — |
| Production warm | linux-6.12 | default | 8 | 23.878 | 24.244 | 24.335 | 24.165 | 27.656 | 44.977 | — |
| Production warm | linux-6.12 | all | 8 | 22.763 | 22.841 | 22.800 | 22.874 | 26.166 | 41.540 | — |
| Production warm | linux-6.12 | extension | 8 | 21.141 | 21.326 | 21.107 | 21.157 | 24.345 | 36.328 | — |
| Production warm | linux-6.12 | regex | 8 | 21.292 | 21.089 | 21.478 | 21.108 | 25.870 | 37.330 | — |
| Production warm | linux-6.12 | metadata | 8 | 60.879 | 60.136 | 60.643 | 60.107 | 71.163 | 136.116 | — |
| Production warm | linux-6.12 | sorted | 8 | 47.583 | 46.118 | 46.519 | 45.129 | 50.727 | 61.604 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 20.980 | 21.012 | 21.145 | 21.057 | 24.682 | 35.438 | — |
| Production warm | linux-6.12 | first | 8 | 0.850 | 0.838 | 0.868 | 0.825 | 0.984 | 3.362 | — |
| Production warm | linux-6.12 | startup | 8 | 0.762 | 0.781 | 0.789 | 0.761 | 0.865 | 1.518 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 56.736 | 57.201 | 56.842 | 57.112 | 53.523 | 82.833 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 41.726 | 41.534 | 41.734 | 41.535 | 43.643 | 67.671 | 83.100 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 40.427 | 40.332 | 40.114 | 40.181 | 41.966 | 58.516 | 89.494 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 40.420 | 40.300 | 40.180 | 40.363 | 43.641 | 59.652 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 82.209 | 81.242 | 81.523 | 80.939 | 87.484 | 169.218 | 128.030 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 48.843 | 48.838 | 48.993 | 48.803 | 51.185 | 76.007 | 89.379 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 39.925 | 39.790 | 39.762 | 39.862 | 42.523 | 57.261 | 86.292 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.847 | 0.836 | 0.845 | 0.827 | 0.951 | 2.061 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.781 | 0.753 | 0.789 | 0.856 | 1.026 | 1.940 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 21.592 | 21.050 | 20.826 | 21.011 | 21.580 | 33.722 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 15.272 | 15.216 | 15.622 | 15.211 | 17.704 | 26.308 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 14.465 | 14.246 | 14.441 | 14.447 | 15.974 | 23.756 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 14.289 | 14.263 | 14.212 | 14.134 | 17.315 | 23.600 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 26.820 | 27.170 | 27.222 | 27.388 | 32.223 | 55.895 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 23.902 | 23.566 | 23.751 | 24.339 | 26.215 | 32.783 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 14.380 | 14.382 | 14.365 | 14.381 | 16.238 | 23.032 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.892 | 0.855 | 0.882 | 0.855 | 0.991 | 4.990 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.798 | 0.787 | 0.808 | 0.801 | 0.895 | 1.556 | — |
| Production cold | linux-6.12 | default | 1 | 2925.414 | 1746.918 | 1829.955 | 1623.492 | 1429.844 | 1735.734 | — |
| Production cold | linux-6.12 | all | 1 | 1416.520 | 1746.643 | 1616.747 | 1571.178 | 1566.175 | 1929.866 | 1305.248 |
| Production cold | linux-6.12 | extension | 1 | 2650.256 | 1192.317 | 1059.415 | 1031.337 | 1061.638 | 1302.687 | 1203.608 |
| Production cold | linux-6.12 | regex | 1 | 1490.595 | 1329.804 | 1410.653 | 1120.593 | 1365.973 | 1531.404 | — |
| Production cold | linux-6.12 | metadata | 1 | 2663.637 | 2074.997 | 2351.049 | 1713.531 | 1796.345 | 2687.683 | 2286.564 |
| Production cold | linux-6.12 | sorted | 1 | 2121.450 | 1887.873 | 1994.033 | 1671.223 | 1782.981 | 2146.395 | 1968.965 |
| Production cold | linux-6.12 | traversal-only | 1 | 2016.814 | 1395.498 | 1986.570 | 1540.779 | 1241.319 | 1952.872 | 1496.671 |
| Production cold | linux-6.12 | first | 1 | 5.929 | 4.936 | 5.888 | 5.077 | 7.341 | 14.573 | — |
| Production cold | linux-6.12 | startup | 1 | 4.803 | 4.798 | 4.594 | 4.538 | 6.358 | 10.903 | — |
| Production cold | linux-6.12 | default | 8 | 168.744 | 237.863 | 252.444 | 262.147 | 250.288 | 273.947 | — |
| Production cold | linux-6.12 | all | 8 | 169.879 | 249.488 | 265.533 | 252.931 | 261.438 | 288.055 | — |
| Production cold | linux-6.12 | extension | 8 | 248.966 | 273.848 | 273.953 | 299.450 | 252.328 | 239.745 | — |
| Production cold | linux-6.12 | regex | 8 | 267.056 | 221.875 | 242.110 | 246.938 | 274.365 | 214.683 | — |
| Production cold | linux-6.12 | metadata | 8 | 253.732 | 303.594 | 280.205 | 258.972 | 295.533 | 438.714 | — |
| Production cold | linux-6.12 | sorted | 8 | 272.236 | 247.744 | 302.873 | 258.657 | 283.207 | 279.686 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 467.969 | 201.091 | 146.584 | 360.631 | 288.481 | 305.489 | — |
| Production cold | linux-6.12 | first | 8 | 7.016 | 5.139 | 6.090 | 5.390 | 7.448 | 17.631 | — |
| Production cold | linux-6.12 | startup | 8 | 5.220 | 4.561 | 5.711 | 4.694 | 8.272 | 13.914 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1444.694 | 1399.894 | 1352.090 | 1393.767 | 1411.914 | 1812.902 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1334.211 | 1943.184 | 1965.040 | 1604.902 | 2292.569 | 1752.833 | 2097.439 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 2236.066 | 1531.564 | 1023.873 | 1865.295 | 1092.909 | 1113.868 | 1323.008 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1062.703 | 1358.203 | 1162.940 | 1307.967 | 1214.505 | 928.060 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 974.435 | 1000.348 | 1259.897 | 987.109 | 1587.552 | 1188.939 | 1728.562 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1127.038 | 1034.902 | 1250.150 | 1180.975 | 927.867 | 1045.579 | 989.852 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1681.383 | 1783.933 | 1809.754 | 1949.626 | 2570.165 | 2268.486 | 1297.931 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.976 | 6.021 | 6.068 | 5.332 | 9.037 | 15.343 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.032 | 4.772 | 5.137 | 10.869 | 6.894 | 18.881 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 182.038 | 355.066 | 387.131 | 284.858 | 286.383 | 286.544 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 190.619 | 154.148 | 230.266 | 246.142 | 237.533 | 244.846 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 200.425 | 187.374 | 210.056 | 199.559 | 212.658 | 292.584 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 201.226 | 234.210 | 208.342 | 214.449 | 290.522 | 281.951 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 216.308 | 177.152 | 262.539 | 247.117 | 275.901 | 317.415 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 240.767 | 215.576 | 246.958 | 266.875 | 336.447 | 317.690 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 213.808 | 225.783 | 198.736 | 229.043 | 229.663 | 220.203 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.367 | 4.878 | 6.100 | 5.227 | 7.386 | 14.886 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.385 | 4.876 | 4.910 | 4.737 | 7.619 | 14.998 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 27.736 | 27.891 | 28.030 | 28.001 | 31.464 | 47.528 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 27.686 | 27.661 | 27.579 | 27.790 | 30.514 | 46.574 | 60.084 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 27.544 | 27.555 | 27.923 | 27.869 | 30.595 | 47.954 | 63.743 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 27.002 | 27.067 | 27.174 | 26.946 | 30.399 | 40.183 | 61.930 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 11.126 | 11.517 | 11.419 | 11.247 | 16.779 | 20.338 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 11.027 | 11.115 | 10.981 | 10.829 | 16.083 | 19.499 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 11.296 | 11.184 | 11.240 | 11.200 | 16.418 | 20.752 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 10.496 | 10.695 | 10.586 | 10.412 | 16.016 | 18.462 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 933.905 | 1370.616 | 1359.085 | 999.557 | 1264.272 | 995.949 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 848.568 | 937.666 | 2509.666 | 1804.765 | 1302.961 | 1032.163 | 1251.262 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 1589.949 | 1125.166 | 921.190 | 992.317 | 1014.932 | 1006.344 | 921.932 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 947.736 | 931.097 | 821.374 | 1019.482 | 752.395 | 804.657 | 767.652 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 125.047 | 127.130 | 106.722 | 102.592 | 124.321 | 154.264 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 157.866 | 156.751 | 144.802 | 161.276 | 175.960 | 169.721 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 145.056 | 147.667 | 155.283 | 135.209 | 163.303 | 195.906 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 170.677 | 113.887 | 151.590 | 135.174 | 111.472 | 157.526 | — |
