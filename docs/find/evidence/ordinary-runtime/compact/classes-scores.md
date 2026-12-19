| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 35/36 | 34/36 | 33/36 | 35/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 30/36 | 31/36 | 28/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.335 | 1.274 | 1.290 | 1.255 | 1.359 | 4.816 | — |
| Synthetic warm | kujo-source | all | 1 | 1.004 | 0.966 | 0.977 | 0.938 | 1.131 | 2.611 | 1.190 |
| Synthetic warm | kujo-source | extension | 1 | 1.001 | 0.987 | 1.020 | 0.989 | 1.120 | 2.849 | 1.263 |
| Synthetic warm | kujo-source | regex | 1 | 0.935 | 0.844 | 0.877 | 0.894 | 1.071 | 2.457 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.091 | 1.093 | 1.117 | 1.042 | 1.216 | 3.116 | 1.351 |
| Synthetic warm | kujo-source | sorted | 1 | 2.531 | 2.545 | 2.504 | 2.479 | 2.600 | 4.007 | 2.523 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.992 | 0.902 | 0.953 | 0.900 | 1.193 | 2.447 | 1.173 |
| Synthetic warm | kujo-source | first | 1 | 0.816 | 0.797 | 0.777 | 0.750 | 0.908 | 1.955 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.792 | 0.779 | 0.814 | 0.787 | 0.836 | 1.421 | — |
| Synthetic warm | kujo-source | default | 8 | 1.301 | 1.302 | 1.350 | 1.312 | 1.905 | 5.455 | — |
| Synthetic warm | kujo-source | all | 8 | 1.006 | 0.989 | 1.065 | 1.046 | 1.622 | 4.928 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.053 | 1.030 | 1.048 | 1.000 | 1.720 | 5.316 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.972 | 0.917 | 0.929 | 0.913 | 1.606 | 4.331 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.138 | 1.127 | 1.219 | 1.089 | 1.703 | 5.569 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.563 | 2.550 | 2.636 | 2.575 | 3.099 | 6.448 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.962 | 0.938 | 0.951 | 0.887 | 1.681 | 4.770 | — |
| Synthetic warm | kujo-source | first | 8 | 0.789 | 0.806 | 0.836 | 0.739 | 0.904 | 2.623 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.796 | 0.777 | 0.793 | 0.783 | 0.842 | 1.453 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.457 | 3.472 | 3.501 | 3.426 | 3.852 | 10.528 | — |
| Synthetic warm | generated-30000 | all | 1 | 11.603 | 11.820 | 11.627 | 11.678 | 12.824 | 27.402 | 16.367 |
| Synthetic warm | generated-30000 | extension | 1 | 10.936 | 11.045 | 11.135 | 11.047 | 11.982 | 24.631 | 23.636 |
| Synthetic warm | generated-30000 | regex | 1 | 11.045 | 10.995 | 11.112 | 11.194 | 13.084 | 25.076 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 39.822 | 39.607 | 40.335 | 39.718 | 43.119 | 85.688 | 44.629 |
| Synthetic warm | generated-30000 | sorted | 1 | 19.904 | 19.689 | 19.742 | 19.602 | 21.008 | 33.787 | 23.780 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 10.510 | 10.388 | 10.454 | 10.432 | 12.178 | 20.189 | 20.410 |
| Synthetic warm | generated-30000 | first | 1 | 0.833 | 0.768 | 0.801 | 0.761 | 0.880 | 2.209 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.803 | 0.785 | 0.791 | 0.804 | 0.872 | 1.563 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.951 | 2.969 | 2.952 | 2.917 | 3.040 | 9.100 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.528 | 5.917 | 6.114 | 5.977 | 7.057 | 14.812 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.802 | 5.611 | 5.770 | 5.535 | 6.383 | 14.516 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.663 | 5.617 | 5.641 | 5.551 | 7.051 | 13.844 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 15.085 | 15.771 | 14.952 | 14.779 | 17.179 | 32.262 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 15.571 | 14.726 | 14.999 | 15.085 | 16.007 | 22.193 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.176 | 5.460 | 5.077 | 5.223 | 5.976 | 11.265 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.798 | 0.792 | 0.785 | 0.761 | 0.908 | 4.259 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.791 | 0.788 | 0.800 | 0.783 | 0.870 | 1.448 | — |
| Synthetic cold | kujo-source | default | 1 | 18.190 | 17.059 | 18.135 | 17.223 | 19.670 | 33.637 | — |
| Synthetic cold | kujo-source | all | 1 | 13.569 | 12.392 | 13.659 | 12.659 | 15.714 | 25.286 | 15.391 |
| Synthetic cold | kujo-source | extension | 1 | 13.700 | 12.489 | 13.755 | 12.693 | 15.327 | 27.557 | 15.367 |
| Synthetic cold | kujo-source | regex | 1 | 12.974 | 11.914 | 13.399 | 12.349 | 15.493 | 27.350 | — |
| Synthetic cold | kujo-source | metadata | 1 | 14.815 | 13.053 | 15.120 | 14.546 | 15.751 | 28.729 | 15.123 |
| Synthetic cold | kujo-source | sorted | 1 | 22.947 | 22.774 | 21.931 | 22.756 | 24.104 | 33.373 | 22.614 |
| Synthetic cold | kujo-source | traversal-only | 1 | 14.830 | 13.217 | 15.721 | 13.600 | 15.742 | 26.234 | 15.689 |
| Synthetic cold | kujo-source | first | 1 | 10.010 | 8.934 | 10.471 | 9.582 | 12.158 | 22.831 | — |
| Synthetic cold | kujo-source | startup | 1 | 8.284 | 8.010 | 8.364 | 7.920 | 10.614 | 18.381 | — |
| Synthetic cold | kujo-source | default | 8 | 17.251 | 15.732 | 16.984 | 16.155 | 18.393 | 33.112 | — |
| Synthetic cold | kujo-source | all | 8 | 12.594 | 11.304 | 12.700 | 11.511 | 14.397 | 25.504 | — |
| Synthetic cold | kujo-source | extension | 8 | 12.816 | 11.683 | 13.225 | 11.580 | 14.859 | 28.183 | — |
| Synthetic cold | kujo-source | regex | 8 | 12.198 | 10.979 | 12.500 | 11.369 | 14.106 | 28.626 | — |
| Synthetic cold | kujo-source | metadata | 8 | 13.886 | 12.646 | 13.751 | 12.563 | 15.393 | 28.126 | — |
| Synthetic cold | kujo-source | sorted | 8 | 22.891 | 23.406 | 22.820 | 23.140 | 22.469 | 32.822 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 13.464 | 12.383 | 14.934 | 12.721 | 14.586 | 26.669 | — |
| Synthetic cold | kujo-source | first | 8 | 10.025 | 9.125 | 10.922 | 9.435 | 12.309 | 22.966 | — |
| Synthetic cold | kujo-source | startup | 8 | 8.519 | 8.006 | 8.723 | 8.253 | 10.968 | 19.397 | — |
| Synthetic cold | generated-30000 | default | 1 | 80.128 | 75.881 | 78.001 | 77.663 | 81.391 | 99.842 | — |
| Synthetic cold | generated-30000 | all | 1 | 150.748 | 147.917 | 154.771 | 149.390 | 156.132 | 177.647 | 154.106 |
| Synthetic cold | generated-30000 | extension | 1 | 149.397 | 151.542 | 151.569 | 150.446 | 151.611 | 184.801 | 163.210 |
| Synthetic cold | generated-30000 | regex | 1 | 145.839 | 143.924 | 147.123 | 149.020 | 150.618 | 176.132 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 254.504 | 249.694 | 254.098 | 251.616 | 256.630 | 318.946 | 261.403 |
| Synthetic cold | generated-30000 | sorted | 1 | 159.866 | 160.240 | 161.886 | 158.483 | 166.935 | 188.444 | 163.656 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 145.363 | 143.257 | 149.302 | 141.485 | 149.633 | 165.443 | 153.067 |
| Synthetic cold | generated-30000 | first | 1 | 9.416 | 8.498 | 9.675 | 8.549 | 11.433 | 22.504 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.790 | 7.140 | 8.207 | 7.803 | 10.442 | 17.896 | — |
| Synthetic cold | generated-30000 | default | 8 | 51.517 | 52.738 | 52.051 | 51.812 | 51.886 | 66.088 | — |
| Synthetic cold | generated-30000 | all | 8 | 57.613 | 55.493 | 58.445 | 56.551 | 64.318 | 77.473 | — |
| Synthetic cold | generated-30000 | extension | 8 | 57.473 | 55.322 | 59.120 | 55.681 | 64.296 | 77.895 | — |
| Synthetic cold | generated-30000 | regex | 8 | 55.758 | 54.647 | 57.110 | 54.774 | 62.322 | 74.317 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 73.782 | 71.622 | 74.699 | 72.322 | 85.961 | 106.772 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 71.558 | 68.911 | 70.862 | 69.774 | 77.656 | 87.618 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 59.045 | 55.569 | 59.849 | 56.472 | 62.993 | 79.100 | — |
| Synthetic cold | generated-30000 | first | 8 | 9.508 | 8.225 | 9.977 | 8.614 | 11.817 | 22.493 | — |
| Synthetic cold | generated-30000 | startup | 8 | 8.222 | 8.067 | 8.336 | 8.126 | 10.932 | 18.716 | — |
| Million entries warm | generated-1000000 | default | 1 | 74.412 | 74.096 | 74.801 | 74.433 | 83.364 | 233.940 | — |
| Million entries warm | generated-1000000 | all | 1 | 434.726 | 452.937 | 444.156 | 453.059 | 469.354 | 841.871 | 592.576 |
| Million entries warm | generated-1000000 | extension | 1 | 322.459 | 321.191 | 321.898 | 324.476 | 341.329 | 700.404 | 717.671 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 309.924 | 308.772 | 310.239 | 309.791 | 351.984 | 551.238 | 613.561 |
| Million entries warm | generated-1000000 | default | 8 | 32.026 | 31.405 | 31.770 | 32.265 | 36.493 | 105.658 | — |
| Million entries warm | generated-1000000 | all | 8 | 251.278 | 249.140 | 242.058 | 251.340 | 252.765 | 372.030 | — |
| Million entries warm | generated-1000000 | extension | 8 | 127.390 | 126.587 | 126.969 | 126.458 | 140.578 | 260.317 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 120.506 | 120.278 | 120.222 | 120.496 | 140.166 | 218.640 | — |
| Production warm | linux-6.12 | default | 1 | 55.711 | 55.575 | 55.302 | 55.693 | 58.246 | 118.045 | — |
| Production warm | linux-6.12 | all | 1 | 50.056 | 50.158 | 50.125 | 50.433 | 54.409 | 104.459 | 77.626 |
| Production warm | linux-6.12 | extension | 1 | 48.069 | 47.857 | 48.181 | 48.165 | 50.088 | 80.483 | 97.914 |
| Production warm | linux-6.12 | regex | 1 | 48.101 | 48.060 | 48.105 | 48.242 | 55.152 | 83.148 | — |
| Production warm | linux-6.12 | metadata | 1 | 132.252 | 132.883 | 132.758 | 133.296 | 144.031 | 288.707 | 164.444 |
| Production warm | linux-6.12 | sorted | 1 | 79.966 | 79.918 | 79.715 | 79.859 | 80.355 | 140.462 | 108.116 |
| Production warm | linux-6.12 | traversal-only | 1 | 47.955 | 47.989 | 47.859 | 47.758 | 53.113 | 79.044 | 90.966 |
| Production warm | linux-6.12 | first | 1 | 0.769 | 0.759 | 0.802 | 0.775 | 0.880 | 2.077 | — |
| Production warm | linux-6.12 | startup | 1 | 0.772 | 0.756 | 0.801 | 0.753 | 0.851 | 1.383 | — |
| Production warm | linux-6.12 | default | 8 | 22.731 | 22.253 | 22.312 | 22.733 | 25.274 | 46.953 | — |
| Production warm | linux-6.12 | all | 8 | 20.247 | 20.430 | 20.350 | 20.408 | 23.644 | 40.082 | — |
| Production warm | linux-6.12 | extension | 8 | 20.129 | 20.122 | 19.597 | 20.875 | 25.611 | 38.317 | — |
| Production warm | linux-6.12 | regex | 8 | 20.023 | 20.561 | 20.170 | 20.607 | 25.712 | 40.443 | — |
| Production warm | linux-6.12 | metadata | 8 | 50.237 | 50.285 | 49.932 | 50.207 | 59.758 | 110.281 | — |
| Production warm | linux-6.12 | sorted | 8 | 44.017 | 44.210 | 43.749 | 43.505 | 48.674 | 60.843 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 18.810 | 18.698 | 18.949 | 18.836 | 22.590 | 33.743 | — |
| Production warm | linux-6.12 | first | 8 | 0.751 | 0.777 | 0.775 | 0.755 | 0.849 | 3.301 | — |
| Production warm | linux-6.12 | startup | 8 | 0.792 | 0.767 | 0.786 | 0.803 | 0.831 | 1.402 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 43.675 | 43.604 | 42.937 | 42.939 | 43.791 | 78.537 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 31.298 | 31.335 | 31.344 | 31.424 | 33.002 | 60.912 | 50.860 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 30.275 | 30.190 | 30.369 | 30.268 | 30.953 | 45.438 | 59.157 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 30.002 | 30.020 | 30.008 | 30.239 | 32.563 | 46.256 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 56.471 | 56.645 | 56.702 | 56.649 | 59.980 | 120.537 | 76.490 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 39.013 | 38.806 | 39.177 | 39.131 | 40.317 | 62.426 | 57.370 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 28.969 | 28.846 | 29.337 | 29.341 | 30.909 | 43.546 | 54.743 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.773 | 0.771 | 0.771 | 0.788 | 0.874 | 1.962 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.762 | 0.773 | 0.793 | 0.753 | 0.819 | 1.410 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 19.213 | 18.981 | 19.092 | 18.833 | 20.332 | 35.591 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 12.458 | 12.694 | 12.342 | 12.509 | 14.250 | 22.359 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.529 | 11.465 | 11.644 | 11.552 | 12.826 | 21.155 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 11.993 | 11.782 | 12.204 | 11.959 | 14.177 | 23.150 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 21.022 | 21.295 | 21.274 | 21.204 | 24.331 | 42.202 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 20.982 | 21.352 | 21.364 | 21.106 | 23.482 | 30.107 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 11.285 | 11.251 | 11.377 | 11.611 | 13.080 | 19.232 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.794 | 0.754 | 0.793 | 0.784 | 0.874 | 3.046 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.790 | 0.779 | 0.798 | 0.759 | 0.857 | 1.381 | — |
| Production cold | linux-6.12 | default | 1 | 1252.746 | 1280.146 | 1291.753 | 1292.724 | 1288.506 | 1476.162 | — |
| Production cold | linux-6.12 | all | 1 | 1253.353 | 1266.303 | 1272.300 | 1252.659 | 1282.693 | 1363.024 | 1312.398 |
| Production cold | linux-6.12 | extension | 1 | 1259.181 | 1237.692 | 1258.128 | 1248.981 | 1257.173 | 1314.011 | 1304.158 |
| Production cold | linux-6.12 | regex | 1 | 1194.712 | 1189.344 | 1183.453 | 1183.851 | 1204.958 | 1265.507 | — |
| Production cold | linux-6.12 | metadata | 1 | 1439.707 | 1434.097 | 1431.538 | 1430.229 | 1432.613 | 1721.092 | 1484.388 |
| Production cold | linux-6.12 | sorted | 1 | 1302.654 | 1292.911 | 1299.128 | 1308.588 | 1318.542 | 1412.924 | 1349.535 |
| Production cold | linux-6.12 | traversal-only | 1 | 1280.079 | 1268.222 | 1267.995 | 1258.607 | 1287.572 | 1325.629 | 1322.058 |
| Production cold | linux-6.12 | first | 1 | 10.074 | 8.608 | 10.318 | 9.250 | 12.590 | 22.684 | — |
| Production cold | linux-6.12 | startup | 1 | 8.031 | 7.620 | 8.438 | 7.904 | 10.938 | 18.020 | — |
| Production cold | linux-6.12 | default | 8 | 377.193 | 375.304 | 376.805 | 376.862 | 380.783 | 409.785 | — |
| Production cold | linux-6.12 | all | 8 | 376.064 | 373.689 | 376.030 | 374.815 | 380.619 | 386.977 | — |
| Production cold | linux-6.12 | extension | 8 | 376.954 | 375.592 | 376.658 | 374.638 | 379.321 | 389.133 | — |
| Production cold | linux-6.12 | regex | 8 | 374.973 | 376.482 | 376.228 | 374.286 | 377.473 | 389.905 | — |
| Production cold | linux-6.12 | metadata | 8 | 378.239 | 378.345 | 379.330 | 377.299 | 387.226 | 399.211 | — |
| Production cold | linux-6.12 | sorted | 8 | 403.202 | 400.730 | 401.659 | 401.617 | 405.556 | 413.438 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 377.957 | 376.552 | 378.022 | 374.086 | 377.917 | 389.476 | — |
| Production cold | linux-6.12 | first | 8 | 9.505 | 8.434 | 10.009 | 8.859 | 12.188 | 22.721 | — |
| Production cold | linux-6.12 | startup | 8 | 7.718 | 7.237 | 8.198 | 7.677 | 10.868 | 17.494 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1009.038 | 1006.939 | 1014.707 | 1025.680 | 1017.458 | 1086.085 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1017.886 | 1019.837 | 1018.488 | 1001.144 | 1000.720 | 1079.914 | 1029.663 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1155.218 | 1149.697 | 1169.341 | 1153.926 | 1159.091 | 1195.025 | 1195.801 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1100.236 | 1085.718 | 1099.411 | 1102.101 | 1103.148 | 1122.279 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1152.008 | 1169.111 | 1181.945 | 1198.950 | 1153.034 | 1286.115 | 1179.364 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1137.509 | 1114.523 | 1117.066 | 1116.786 | 1101.950 | 1184.037 | 1133.640 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1112.395 | 1098.603 | 1113.005 | 1111.982 | 1134.758 | 1180.109 | 1122.489 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 10.523 | 9.500 | 10.592 | 9.733 | 13.034 | 23.047 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 8.731 | 8.176 | 9.038 | 8.602 | 12.837 | 19.273 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 328.742 | 326.526 | 329.136 | 327.213 | 324.045 | 337.575 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 317.729 | 315.649 | 317.462 | 316.057 | 319.180 | 330.414 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 317.990 | 314.488 | 316.603 | 317.406 | 318.260 | 331.103 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 315.977 | 313.970 | 316.915 | 313.160 | 319.222 | 329.159 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 318.417 | 317.442 | 318.735 | 318.778 | 320.632 | 332.993 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 331.745 | 329.806 | 324.611 | 330.120 | 334.104 | 342.811 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 317.287 | 316.678 | 317.328 | 316.917 | 318.317 | 327.246 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 9.954 | 8.599 | 9.900 | 8.881 | 11.896 | 22.113 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.847 | 7.591 | 8.328 | 7.881 | 10.485 | 17.335 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 19.495 | 19.583 | 19.706 | 19.633 | 21.628 | 39.550 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 19.413 | 19.648 | 19.625 | 19.540 | 21.448 | 38.522 | 34.570 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 19.418 | 19.094 | 19.442 | 19.010 | 20.939 | 39.444 | 38.102 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 17.979 | 17.934 | 18.023 | 17.666 | 20.305 | 28.285 | 35.421 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 9.390 | 9.332 | 9.458 | 9.309 | 13.659 | 18.435 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 9.354 | 9.056 | 9.096 | 8.877 | 12.888 | 16.980 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.413 | 9.159 | 9.465 | 9.285 | 13.184 | 17.766 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 8.932 | 8.944 | 8.784 | 8.616 | 12.814 | 15.548 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 822.928 | 813.736 | 822.503 | 817.509 | 832.195 | 892.649 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 815.186 | 822.320 | 835.691 | 846.176 | 817.715 | 874.909 | 855.371 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 847.794 | 843.043 | 834.951 | 841.690 | 861.072 | 912.755 | 851.248 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 801.828 | 814.964 | 806.284 | 809.341 | 816.144 | 846.760 | 829.313 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 241.184 | 244.028 | 243.540 | 241.374 | 256.150 | 267.293 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 246.679 | 245.408 | 244.432 | 241.446 | 254.260 | 257.428 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 250.892 | 248.192 | 249.355 | 249.081 | 246.486 | 264.979 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 249.704 | 245.616 | 250.703 | 248.949 | 256.746 | 257.763 | — |
