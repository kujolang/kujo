| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 35/36 | 36/36 |
| Synthetic cold | 22/36 | 23/36 | 23/36 | 27/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 35/36 | 36/36 |
| Production cold | 21/36 | 19/36 | 20/36 | 20/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 5/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.270 | 1.226 | 1.255 | 1.229 | 1.295 | 4.124 | — |
| Synthetic warm | kujo-source | all | 1 | 0.965 | 0.946 | 0.969 | 0.929 | 1.058 | 2.303 | 1.252 |
| Synthetic warm | kujo-source | extension | 1 | 0.961 | 0.936 | 0.980 | 0.929 | 1.060 | 2.596 | 1.290 |
| Synthetic warm | kujo-source | regex | 1 | 0.922 | 0.898 | 0.923 | 0.883 | 1.069 | 2.359 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.147 | 1.126 | 1.146 | 1.110 | 1.270 | 3.093 | 1.446 |
| Synthetic warm | kujo-source | sorted | 1 | 2.345 | 2.386 | 2.362 | 2.322 | 2.475 | 3.747 | 2.491 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.934 | 0.898 | 0.944 | 0.906 | 1.122 | 2.177 | 1.245 |
| Synthetic warm | kujo-source | first | 1 | 0.799 | 0.774 | 0.808 | 0.765 | 0.887 | 1.824 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.744 | 0.732 | 0.748 | 0.710 | 0.802 | 1.355 | — |
| Synthetic warm | kujo-source | default | 8 | 1.296 | 1.253 | 1.319 | 1.261 | 1.575 | 6.388 | — |
| Synthetic warm | kujo-source | all | 8 | 0.993 | 0.945 | 1.006 | 0.949 | 1.399 | 4.755 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.004 | 0.962 | 0.999 | 0.958 | 1.414 | 4.807 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.959 | 0.908 | 0.955 | 0.938 | 1.375 | 3.869 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.211 | 1.181 | 1.230 | 1.189 | 1.618 | 5.417 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.411 | 2.385 | 2.412 | 2.385 | 2.811 | 5.444 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.939 | 0.921 | 0.962 | 0.931 | 1.484 | 3.640 | — |
| Synthetic warm | kujo-source | first | 8 | 0.816 | 0.753 | 0.786 | 0.765 | 0.868 | 3.058 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.734 | 0.711 | 0.758 | 0.716 | 0.788 | 1.331 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.953 | 3.969 | 4.518 | 4.341 | 4.424 | 9.709 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.128 | 13.180 | 13.236 | 13.215 | 14.611 | 24.815 | 19.985 |
| Synthetic warm | generated-30000 | extension | 1 | 12.714 | 12.602 | 12.803 | 12.575 | 13.685 | 23.662 | 25.103 |
| Synthetic warm | generated-30000 | regex | 1 | 12.735 | 13.077 | 12.669 | 12.604 | 14.822 | 24.706 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 51.005 | 52.122 | 53.733 | 53.765 | 60.429 | 123.606 | 63.831 |
| Synthetic warm | generated-30000 | sorted | 1 | 20.296 | 20.883 | 21.183 | 20.985 | 22.342 | 32.217 | 26.628 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.022 | 11.938 | 12.014 | 11.956 | 13.737 | 20.428 | 21.320 |
| Synthetic warm | generated-30000 | first | 1 | 0.763 | 0.746 | 0.780 | 0.750 | 0.853 | 1.980 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.731 | 0.716 | 0.731 | 0.699 | 0.785 | 1.346 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.593 | 2.637 | 2.617 | 2.602 | 2.879 | 7.422 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.893 | 6.026 | 6.000 | 5.982 | 7.165 | 14.793 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.631 | 5.483 | 5.652 | 5.513 | 6.222 | 13.892 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.525 | 5.482 | 5.559 | 5.485 | 6.692 | 13.266 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 17.055 | 16.998 | 16.675 | 16.893 | 20.555 | 40.733 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 16.641 | 14.970 | 14.936 | 14.533 | 15.201 | 20.841 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.142 | 5.121 | 5.154 | 5.120 | 6.010 | 10.423 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.807 | 0.760 | 0.797 | 0.776 | 0.883 | 4.015 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.747 | 0.742 | 0.750 | 0.738 | 0.810 | 1.354 | — |
| Synthetic cold | kujo-source | default | 1 | 11.449 | 10.271 | 11.719 | 10.837 | 12.296 | 21.340 | — |
| Synthetic cold | kujo-source | all | 1 | 8.765 | 7.888 | 10.460 | 7.718 | 19.698 | 21.259 | 8.953 |
| Synthetic cold | kujo-source | extension | 1 | 9.258 | 8.394 | 8.751 | 7.804 | 9.000 | 24.138 | 9.854 |
| Synthetic cold | kujo-source | regex | 1 | 8.673 | 10.205 | 8.722 | 7.397 | 9.318 | 18.243 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.804 | 8.706 | 9.394 | 8.782 | 9.672 | 18.131 | 9.613 |
| Synthetic cold | kujo-source | sorted | 1 | 12.869 | 13.900 | 13.863 | 12.371 | 13.716 | 21.324 | 12.208 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.140 | 7.918 | 9.194 | 12.065 | 9.778 | 17.243 | 9.066 |
| Synthetic cold | kujo-source | first | 1 | 6.273 | 5.027 | 6.177 | 6.383 | 6.744 | 13.081 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.882 | 4.391 | 5.078 | 4.418 | 6.319 | 10.542 | — |
| Synthetic cold | kujo-source | default | 8 | 11.444 | 18.517 | 11.762 | 10.806 | 11.261 | 22.129 | — |
| Synthetic cold | kujo-source | all | 8 | 8.544 | 7.624 | 10.179 | 8.694 | 9.420 | 17.286 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.687 | 8.939 | 9.316 | 9.167 | 8.133 | 18.602 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.436 | 7.508 | 9.140 | 17.939 | 8.113 | 17.598 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.099 | 9.236 | 9.687 | 8.581 | 8.668 | 25.773 | — |
| Synthetic cold | kujo-source | sorted | 8 | 14.500 | 13.451 | 13.198 | 12.493 | 13.256 | 21.181 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.000 | 8.396 | 9.524 | 8.668 | 8.786 | 17.284 | — |
| Synthetic cold | kujo-source | first | 8 | 6.078 | 5.234 | 6.443 | 5.605 | 6.908 | 13.914 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.867 | 4.281 | 4.999 | 4.601 | 6.073 | 10.416 | — |
| Synthetic cold | generated-30000 | default | 1 | 49.004 | 51.788 | 45.758 | 44.888 | 62.133 | 58.537 | — |
| Synthetic cold | generated-30000 | all | 1 | 103.656 | 141.566 | 106.340 | 144.917 | 106.364 | 126.775 | 125.780 |
| Synthetic cold | generated-30000 | extension | 1 | 130.103 | 110.349 | 105.916 | 115.112 | 99.937 | 169.547 | 122.497 |
| Synthetic cold | generated-30000 | regex | 1 | 197.914 | 207.364 | 188.886 | 139.472 | 196.219 | 233.885 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 319.440 | 570.328 | 382.635 | 392.721 | 354.291 | 660.488 | 336.704 |
| Synthetic cold | generated-30000 | sorted | 1 | 145.829 | 180.840 | 200.455 | 160.229 | 195.997 | 161.806 | 176.813 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 199.957 | 207.198 | 145.680 | 172.699 | 167.392 | 160.428 | 380.458 |
| Synthetic cold | generated-30000 | first | 1 | 6.105 | 5.281 | 6.665 | 5.745 | 8.877 | 16.911 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.410 | 4.406 | 10.259 | 4.894 | 6.283 | 13.997 | — |
| Synthetic cold | generated-30000 | default | 8 | 31.077 | 29.334 | 38.165 | 37.661 | 29.181 | 42.349 | — |
| Synthetic cold | generated-30000 | all | 8 | 36.389 | 29.017 | 28.123 | 26.781 | 36.872 | 41.965 | — |
| Synthetic cold | generated-30000 | extension | 8 | 41.077 | 31.734 | 29.630 | 26.939 | 38.326 | 50.369 | — |
| Synthetic cold | generated-30000 | regex | 8 | 31.312 | 27.862 | 30.648 | 26.840 | 31.080 | 45.316 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 75.755 | 75.331 | 81.506 | 75.578 | 76.825 | 109.366 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 38.328 | 38.109 | 40.489 | 38.697 | 42.016 | 53.660 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 29.117 | 35.035 | 29.239 | 32.404 | 29.277 | 41.486 | — |
| Synthetic cold | generated-30000 | first | 8 | 6.380 | 5.270 | 6.302 | 5.415 | 6.806 | 16.168 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.818 | 4.262 | 4.965 | 4.547 | 6.311 | 11.574 | — |
| Million entries warm | generated-1000000 | default | 1 | 86.516 | 86.834 | 86.805 | 86.916 | 97.450 | 200.911 | — |
| Million entries warm | generated-1000000 | all | 1 | 569.905 | 587.345 | 575.176 | 575.730 | 628.143 | 894.290 | 776.434 |
| Million entries warm | generated-1000000 | extension | 1 | 383.967 | 384.176 | 386.638 | 384.886 | 414.734 | 720.924 | 770.013 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 366.095 | 368.543 | 368.823 | 368.432 | 425.666 | 590.543 | 672.507 |
| Million entries warm | generated-1000000 | default | 8 | 32.110 | 32.103 | 32.413 | 32.268 | 37.319 | 81.678 | — |
| Million entries warm | generated-1000000 | all | 8 | 311.871 | 309.766 | 309.805 | 313.743 | 333.122 | 428.391 | — |
| Million entries warm | generated-1000000 | extension | 8 | 131.932 | 132.185 | 132.541 | 132.810 | 148.098 | 236.560 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 127.573 | 126.916 | 127.488 | 127.551 | 149.076 | 211.616 | — |
| Production warm | linux-6.12 | default | 1 | 66.184 | 69.843 | 69.150 | 72.406 | 75.885 | 135.821 | — |
| Production warm | linux-6.12 | all | 1 | 60.408 | 60.674 | 60.567 | 60.352 | 66.947 | 107.348 | 112.482 |
| Production warm | linux-6.12 | extension | 1 | 59.009 | 58.842 | 58.572 | 58.491 | 63.375 | 93.739 | 128.267 |
| Production warm | linux-6.12 | regex | 1 | 58.295 | 58.358 | 58.739 | 58.406 | 67.248 | 95.198 | — |
| Production warm | linux-6.12 | metadata | 1 | 188.517 | 188.031 | 189.427 | 188.852 | 206.096 | 409.540 | 258.119 |
| Production warm | linux-6.12 | sorted | 1 | 86.186 | 81.022 | 95.215 | 84.212 | 90.232 | 129.894 | 140.919 |
| Production warm | linux-6.12 | traversal-only | 1 | 56.993 | 57.082 | 57.072 | 56.767 | 65.553 | 89.874 | 121.323 |
| Production warm | linux-6.12 | first | 1 | 0.793 | 0.754 | 0.794 | 0.738 | 0.874 | 1.940 | — |
| Production warm | linux-6.12 | startup | 1 | 0.782 | 0.743 | 0.742 | 0.760 | 0.829 | 1.407 | — |
| Production warm | linux-6.12 | default | 8 | 22.801 | 23.064 | 23.416 | 23.586 | 27.029 | 45.285 | — |
| Production warm | linux-6.12 | all | 8 | 21.212 | 21.315 | 21.427 | 21.467 | 25.409 | 39.704 | — |
| Production warm | linux-6.12 | extension | 8 | 19.937 | 20.742 | 19.835 | 19.741 | 22.577 | 35.719 | — |
| Production warm | linux-6.12 | regex | 8 | 19.933 | 20.153 | 19.949 | 19.866 | 24.480 | 36.423 | — |
| Production warm | linux-6.12 | metadata | 8 | 59.884 | 59.763 | 59.013 | 59.488 | 70.029 | 133.089 | — |
| Production warm | linux-6.12 | sorted | 8 | 44.762 | 44.265 | 45.117 | 44.663 | 49.899 | 58.282 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 20.164 | 20.353 | 20.319 | 20.325 | 24.210 | 34.695 | — |
| Production warm | linux-6.12 | first | 8 | 0.796 | 0.772 | 0.800 | 0.783 | 0.887 | 3.021 | — |
| Production warm | linux-6.12 | startup | 8 | 0.780 | 0.740 | 0.741 | 0.747 | 0.815 | 1.413 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 50.548 | 50.448 | 50.784 | 50.903 | 52.018 | 83.848 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 39.557 | 39.480 | 39.971 | 39.708 | 42.942 | 65.599 | 82.257 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 38.209 | 38.315 | 38.523 | 38.536 | 40.648 | 57.352 | 88.343 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 37.920 | 37.988 | 38.296 | 38.290 | 42.168 | 58.253 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 77.866 | 77.789 | 78.276 | 78.414 | 83.627 | 165.965 | 124.998 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 45.374 | 45.774 | 46.567 | 46.354 | 49.766 | 73.977 | 87.978 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 37.097 | 36.877 | 37.412 | 37.433 | 41.382 | 55.348 | 84.914 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.798 | 0.764 | 0.808 | 0.764 | 0.868 | 1.918 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.754 | 0.723 | 0.754 | 0.716 | 0.810 | 1.377 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 19.510 | 19.445 | 19.650 | 19.333 | 21.246 | 33.779 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 14.248 | 14.053 | 14.538 | 14.487 | 16.161 | 24.927 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 13.650 | 13.337 | 13.097 | 13.345 | 15.237 | 22.444 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 13.584 | 13.054 | 13.347 | 13.336 | 15.420 | 23.737 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 26.589 | 26.322 | 26.145 | 26.141 | 30.779 | 54.342 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 22.404 | 22.775 | 22.927 | 23.207 | 24.396 | 32.295 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 13.370 | 13.513 | 13.493 | 13.408 | 15.297 | 21.778 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.795 | 0.798 | 0.815 | 0.776 | 0.889 | 3.064 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.760 | 0.737 | 0.764 | 0.746 | 0.828 | 1.421 | — |
| Production cold | linux-6.12 | default | 1 | 1557.404 | 1964.781 | 1185.131 | 1566.760 | 1587.308 | 2093.557 | — |
| Production cold | linux-6.12 | all | 1 | 1101.129 | 1272.092 | 1867.941 | 1558.016 | 1383.593 | 1471.193 | 1487.442 |
| Production cold | linux-6.12 | extension | 1 | 1404.986 | 1155.727 | 1511.739 | 1223.977 | 1119.903 | 1214.422 | 1548.334 |
| Production cold | linux-6.12 | regex | 1 | 1263.126 | 1255.365 | 1092.738 | 1133.812 | 1052.130 | 1121.972 | — |
| Production cold | linux-6.12 | metadata | 1 | 2105.792 | 2386.205 | 2601.407 | 2963.125 | 2088.627 | 3114.409 | 1925.568 |
| Production cold | linux-6.12 | sorted | 1 | 959.791 | 993.734 | 993.016 | 1116.534 | 1389.044 | 1102.140 | 1196.065 |
| Production cold | linux-6.12 | traversal-only | 1 | 2397.573 | 1493.338 | 1046.229 | 915.685 | 1027.130 | 1287.309 | 1141.702 |
| Production cold | linux-6.12 | first | 1 | 6.427 | 5.052 | 6.662 | 5.473 | 7.186 | 14.331 | — |
| Production cold | linux-6.12 | startup | 1 | 5.282 | 4.298 | 5.049 | 4.682 | 6.257 | 10.613 | — |
| Production cold | linux-6.12 | default | 8 | 271.187 | 267.104 | 266.615 | 257.347 | 269.456 | 308.638 | — |
| Production cold | linux-6.12 | all | 8 | 314.059 | 203.175 | 200.619 | 286.549 | 199.905 | 326.312 | — |
| Production cold | linux-6.12 | extension | 8 | 246.576 | 285.349 | 252.870 | 267.634 | 263.581 | 274.675 | — |
| Production cold | linux-6.12 | regex | 8 | 258.773 | 274.661 | 276.430 | 278.436 | 181.184 | 278.414 | — |
| Production cold | linux-6.12 | metadata | 8 | 469.456 | 480.788 | 380.789 | 374.577 | 350.229 | 613.866 | — |
| Production cold | linux-6.12 | sorted | 8 | 275.333 | 268.757 | 257.652 | 277.291 | 275.283 | 279.076 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 248.254 | 276.470 | 260.214 | 269.255 | 271.916 | 274.379 | — |
| Production cold | linux-6.12 | first | 8 | 6.415 | 5.331 | 9.433 | 5.816 | 7.702 | 15.212 | — |
| Production cold | linux-6.12 | startup | 8 | 5.266 | 4.984 | 5.570 | 4.916 | 6.438 | 11.573 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 771.613 | 831.274 | 835.817 | 828.608 | 911.146 | 942.943 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1661.931 | 1322.390 | 1199.027 | 799.475 | 910.180 | 1083.361 | 1106.985 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 980.093 | 913.770 | 1644.722 | 1419.307 | 836.449 | 1003.022 | 1037.717 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 859.005 | 1013.533 | 1085.099 | 885.484 | 1384.368 | 1152.470 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1250.976 | 1731.639 | 1245.883 | 1455.081 | 1099.453 | 1496.182 | 1242.599 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 902.975 | 1006.301 | 1011.250 | 1405.647 | 1100.547 | 1001.221 | 1197.533 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1025.724 | 1288.515 | 1115.605 | 928.332 | 1181.710 | 1380.682 | 1030.302 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.151 | 5.155 | 6.459 | 5.751 | 7.880 | 16.175 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.554 | 4.528 | 5.633 | 4.659 | 6.524 | 11.072 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 239.554 | 226.278 | 240.857 | 185.970 | 237.271 | 240.982 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 199.235 | 176.373 | 239.362 | 221.779 | 234.158 | 226.571 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 235.587 | 238.789 | 232.100 | 220.562 | 224.077 | 234.977 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 223.754 | 219.915 | 235.314 | 238.984 | 238.754 | 233.342 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 156.258 | 143.290 | 182.878 | 202.456 | 187.270 | 200.816 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 252.738 | 237.322 | 245.210 | 232.658 | 221.213 | 240.914 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 224.054 | 236.118 | 227.012 | 238.013 | 233.615 | 240.406 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.587 | 5.254 | 6.725 | 5.478 | 7.083 | 14.322 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.517 | 5.031 | 5.423 | 5.167 | 6.799 | 11.277 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 25.078 | 25.217 | 25.126 | 25.029 | 29.312 | 43.304 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 24.589 | 24.604 | 24.758 | 24.417 | 28.418 | 42.803 | 57.532 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 24.750 | 24.753 | 25.084 | 24.625 | 28.713 | 44.586 | 61.636 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 25.222 | 25.044 | 24.540 | 24.350 | 28.556 | 38.883 | 59.958 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.260 | 10.394 | 10.459 | 10.309 | 15.446 | 19.348 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 9.876 | 10.079 | 10.051 | 9.910 | 14.634 | 18.663 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 10.352 | 10.201 | 10.219 | 10.241 | 14.895 | 19.009 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.314 | 9.362 | 9.505 | 9.308 | 14.341 | 17.238 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 839.792 | 846.016 | 823.422 | 739.213 | 902.945 | 1066.448 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 761.730 | 964.974 | 788.599 | 799.920 | 778.188 | 842.611 | 808.489 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 722.411 | 743.779 | 745.921 | 709.740 | 859.050 | 907.089 | 872.597 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 724.063 | 712.853 | 774.080 | 688.071 | 837.393 | 878.183 | 760.480 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 110.945 | 130.928 | 129.584 | 151.498 | 166.042 | 145.465 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 96.951 | 177.361 | 122.723 | 150.799 | 170.048 | 162.414 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 136.984 | 152.406 | 103.190 | 102.244 | 158.629 | 169.884 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 138.305 | 191.703 | 150.105 | 153.218 | 174.495 | 192.865 | — |
