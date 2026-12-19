| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 32/36 | 35/36 | 32/36 | 33/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 35/36 | 36/36 |
| Production cold | 32/36 | 30/36 | 28/36 | 27/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 7/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.982 | 0.989 | 0.991 | 0.975 | 0.992 | 3.325 | — |
| Synthetic warm | kujo-source | all | 1 | 0.751 | 0.717 | 0.741 | 0.737 | 0.820 | 1.764 | 0.918 |
| Synthetic warm | kujo-source | extension | 1 | 0.764 | 0.723 | 0.753 | 0.733 | 0.817 | 2.012 | 0.949 |
| Synthetic warm | kujo-source | regex | 1 | 0.739 | 0.704 | 0.691 | 0.699 | 0.832 | 1.849 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.829 | 0.847 | 0.816 | 0.814 | 0.914 | 2.216 | 1.014 |
| Synthetic warm | kujo-source | sorted | 1 | 1.922 | 1.929 | 1.922 | 1.905 | 1.949 | 2.920 | 1.930 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.703 | 0.682 | 0.726 | 0.718 | 0.842 | 1.608 | 0.859 |
| Synthetic warm | kujo-source | first | 1 | 0.634 | 0.618 | 0.644 | 0.608 | 0.686 | 1.447 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.614 | 0.614 | 0.620 | 0.589 | 0.626 | 1.010 | — |
| Synthetic warm | kujo-source | default | 8 | 0.998 | 0.952 | 1.011 | 0.961 | 1.302 | 4.569 | — |
| Synthetic warm | kujo-source | all | 8 | 0.780 | 0.773 | 0.783 | 0.721 | 1.208 | 4.174 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.767 | 0.759 | 0.787 | 0.722 | 1.178 | 4.287 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.713 | 0.685 | 0.726 | 0.668 | 1.147 | 4.054 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.828 | 0.838 | 0.830 | 0.849 | 1.220 | 3.698 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.934 | 1.933 | 1.916 | 1.926 | 2.231 | 4.330 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.715 | 0.706 | 0.740 | 0.671 | 1.318 | 3.090 | — |
| Synthetic warm | kujo-source | first | 8 | 0.614 | 0.625 | 0.659 | 0.619 | 0.700 | 2.861 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.656 | 0.606 | 0.629 | 0.594 | 0.646 | 0.995 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.467 | 2.453 | 2.429 | 2.393 | 2.694 | 7.701 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.598 | 7.674 | 7.614 | 7.563 | 8.535 | 18.505 | 10.941 |
| Synthetic warm | generated-30000 | extension | 1 | 7.181 | 7.186 | 7.235 | 7.138 | 7.829 | 17.029 | 16.808 |
| Synthetic warm | generated-30000 | regex | 1 | 7.134 | 7.138 | 7.152 | 7.099 | 8.646 | 17.405 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 30.331 | 30.575 | 25.422 | 24.881 | 31.199 | 54.370 | 31.564 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.769 | 13.803 | 13.725 | 13.886 | 14.744 | 23.598 | 15.875 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.820 | 6.795 | 6.791 | 6.746 | 7.923 | 13.995 | 14.083 |
| Synthetic warm | generated-30000 | first | 1 | 0.640 | 0.609 | 0.627 | 0.605 | 0.676 | 1.588 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.630 | 0.617 | 0.627 | 0.599 | 0.630 | 1.002 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.183 | 2.176 | 2.163 | 2.076 | 2.106 | 7.213 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.693 | 4.454 | 4.422 | 4.540 | 4.963 | 11.111 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.411 | 4.103 | 4.097 | 4.204 | 4.456 | 11.913 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.116 | 4.104 | 4.109 | 4.205 | 4.880 | 11.200 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.838 | 8.900 | 8.808 | 8.695 | 9.836 | 20.560 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.770 | 10.758 | 10.867 | 10.843 | 11.233 | 16.169 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.871 | 3.848 | 3.808 | 3.695 | 4.322 | 9.533 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.639 | 0.613 | 0.649 | 0.602 | 0.696 | 2.813 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.629 | 0.596 | 0.621 | 0.603 | 0.630 | 1.078 | — |
| Synthetic cold | kujo-source | default | 1 | 11.703 | 11.622 | 11.602 | 11.131 | 12.093 | 20.393 | — |
| Synthetic cold | kujo-source | all | 1 | 8.174 | 7.839 | 7.737 | 7.562 | 8.636 | 14.184 | 16.389 |
| Synthetic cold | kujo-source | extension | 1 | 8.282 | 7.895 | 9.183 | 8.083 | 9.068 | 15.443 | 17.442 |
| Synthetic cold | kujo-source | regex | 1 | 7.678 | 7.831 | 7.739 | 7.327 | 8.676 | 14.632 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.288 | 8.187 | 9.262 | 8.249 | 9.469 | 15.526 | 16.720 |
| Synthetic cold | kujo-source | sorted | 1 | 29.906 | 29.071 | 29.719 | 29.155 | 30.255 | 30.849 | 28.910 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.331 | 8.088 | 8.596 | 8.122 | 9.090 | 14.351 | 17.166 |
| Synthetic cold | kujo-source | first | 1 | 6.553 | 6.306 | 7.249 | 6.444 | 8.296 | 12.873 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.186 | 5.942 | 6.485 | 6.038 | 7.343 | 11.454 | — |
| Synthetic cold | kujo-source | default | 8 | 11.739 | 10.968 | 11.207 | 11.137 | 11.102 | 21.290 | — |
| Synthetic cold | kujo-source | all | 8 | 7.585 | 7.605 | 7.610 | 7.512 | 8.488 | 14.708 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.006 | 7.834 | 7.832 | 7.668 | 8.864 | 15.651 | — |
| Synthetic cold | kujo-source | regex | 8 | 7.876 | 7.932 | 7.580 | 7.264 | 8.621 | 15.295 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.469 | 7.896 | 8.151 | 7.811 | 8.350 | 16.157 | — |
| Synthetic cold | kujo-source | sorted | 8 | 31.270 | 31.629 | 30.392 | 30.655 | 30.607 | 32.004 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.552 | 8.786 | 8.322 | 8.464 | 8.802 | 15.156 | — |
| Synthetic cold | kujo-source | first | 8 | 7.013 | 6.666 | 7.469 | 6.460 | 7.762 | 13.958 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.625 | 6.122 | 6.532 | 5.947 | 7.187 | 11.031 | — |
| Synthetic cold | generated-30000 | default | 1 | 31.696 | 30.270 | 31.234 | 31.231 | 32.178 | 43.761 | — |
| Synthetic cold | generated-30000 | all | 1 | 61.865 | 62.542 | 60.757 | 62.680 | 63.641 | 76.440 | 73.823 |
| Synthetic cold | generated-30000 | extension | 1 | 60.661 | 60.617 | 61.179 | 60.706 | 62.089 | 77.833 | 83.130 |
| Synthetic cold | generated-30000 | regex | 1 | 59.422 | 59.572 | 61.888 | 60.681 | 61.696 | 76.941 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 131.598 | 131.213 | 131.354 | 133.856 | 133.761 | 170.913 | 144.136 |
| Synthetic cold | generated-30000 | sorted | 1 | 86.063 | 84.563 | 84.012 | 83.578 | 86.506 | 95.845 | 84.716 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 60.641 | 59.519 | 59.583 | 61.663 | 62.639 | 74.771 | 80.238 |
| Synthetic cold | generated-30000 | first | 1 | 6.924 | 6.442 | 6.578 | 6.206 | 7.820 | 13.539 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.205 | 5.931 | 5.986 | 6.232 | 8.286 | 11.419 | — |
| Synthetic cold | generated-30000 | default | 8 | 17.195 | 17.073 | 17.202 | 16.462 | 17.839 | 28.140 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.457 | 16.933 | 17.055 | 16.808 | 17.723 | 27.111 | — |
| Synthetic cold | generated-30000 | extension | 8 | 17.624 | 17.110 | 17.071 | 16.874 | 17.531 | 28.572 | — |
| Synthetic cold | generated-30000 | regex | 8 | 17.085 | 16.710 | 17.830 | 16.642 | 17.442 | 29.101 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 42.727 | 43.213 | 42.822 | 43.742 | 45.086 | 60.990 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.111 | 40.893 | 40.987 | 40.585 | 42.112 | 48.357 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.170 | 17.134 | 17.259 | 16.732 | 17.565 | 27.464 | — |
| Synthetic cold | generated-30000 | first | 8 | 6.924 | 6.450 | 6.776 | 5.972 | 7.431 | 14.116 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.158 | 5.979 | 6.537 | 6.166 | 7.046 | 11.380 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.761 | 53.919 | 53.371 | 53.098 | 60.966 | 175.482 | — |
| Million entries warm | generated-1000000 | all | 1 | 239.053 | 241.163 | 239.590 | 239.566 | 269.439 | 535.330 | 340.286 |
| Million entries warm | generated-1000000 | extension | 1 | 226.125 | 226.205 | 225.218 | 225.265 | 244.493 | 488.314 | 528.891 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 215.827 | 215.976 | 215.004 | 213.782 | 243.300 | 398.064 | 439.827 |
| Million entries warm | generated-1000000 | default | 8 | 23.372 | 23.643 | 23.037 | 23.216 | 26.633 | 78.071 | — |
| Million entries warm | generated-1000000 | all | 8 | 224.178 | 220.578 | 105.564 | 104.515 | 118.817 | 207.224 | — |
| Million entries warm | generated-1000000 | extension | 8 | 96.044 | 95.365 | 95.248 | 95.329 | 104.698 | 195.207 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 90.609 | 89.101 | 89.078 | 89.541 | 103.650 | 161.495 | — |
| Production warm | linux-6.12 | default | 1 | 39.638 | 39.462 | 39.346 | 39.484 | 42.008 | 86.531 | — |
| Production warm | linux-6.12 | all | 1 | 34.751 | 34.658 | 34.835 | 34.564 | 39.151 | 78.629 | 54.680 |
| Production warm | linux-6.12 | extension | 1 | 31.696 | 31.820 | 33.031 | 32.524 | 34.071 | 56.802 | 71.540 |
| Production warm | linux-6.12 | regex | 1 | 31.187 | 31.264 | 32.601 | 34.132 | 38.149 | 59.425 | — |
| Production warm | linux-6.12 | metadata | 1 | 116.704 | 116.987 | 116.446 | 115.974 | 123.384 | 223.409 | 137.382 |
| Production warm | linux-6.12 | sorted | 1 | 50.024 | 50.176 | 50.641 | 50.266 | 55.005 | 94.286 | 68.381 |
| Production warm | linux-6.12 | traversal-only | 1 | 31.099 | 30.858 | 30.562 | 30.826 | 35.175 | 54.786 | 62.430 |
| Production warm | linux-6.12 | first | 1 | 0.619 | 0.613 | 0.626 | 0.639 | 0.668 | 1.440 | — |
| Production warm | linux-6.12 | startup | 1 | 0.623 | 0.622 | 0.622 | 0.608 | 0.632 | 0.996 | — |
| Production warm | linux-6.12 | default | 8 | 15.325 | 15.670 | 15.518 | 15.459 | 17.438 | 35.202 | — |
| Production warm | linux-6.12 | all | 8 | 13.640 | 13.905 | 13.625 | 13.745 | 15.359 | 28.307 | — |
| Production warm | linux-6.12 | extension | 8 | 12.003 | 11.885 | 12.012 | 11.942 | 13.835 | 25.875 | — |
| Production warm | linux-6.12 | regex | 8 | 12.292 | 12.215 | 12.246 | 12.027 | 14.962 | 28.048 | — |
| Production warm | linux-6.12 | metadata | 8 | 36.505 | 36.763 | 35.545 | 35.608 | 39.746 | 72.690 | — |
| Production warm | linux-6.12 | sorted | 8 | 53.897 | 50.498 | 53.444 | 53.693 | 54.400 | 65.254 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 13.273 | 13.502 | 13.391 | 13.180 | 15.542 | 25.505 | — |
| Production warm | linux-6.12 | first | 8 | 0.644 | 0.650 | 0.684 | 0.654 | 0.723 | 2.852 | — |
| Production warm | linux-6.12 | startup | 8 | 0.639 | 0.638 | 0.665 | 0.624 | 0.663 | 1.070 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 31.747 | 32.008 | 32.626 | 32.508 | 32.914 | 57.702 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 22.833 | 23.078 | 23.361 | 23.078 | 24.526 | 43.003 | 36.893 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 21.914 | 21.778 | 21.866 | 21.136 | 22.199 | 32.937 | 42.846 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 19.147 | 19.461 | 20.323 | 20.039 | 21.600 | 32.392 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 48.433 | 48.431 | 48.372 | 48.356 | 50.478 | 90.317 | 62.096 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 29.063 | 28.946 | 28.813 | 28.679 | 29.863 | 49.127 | 41.088 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 20.967 | 20.970 | 21.286 | 21.194 | 22.613 | 31.976 | 40.407 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.608 | 0.613 | 0.643 | 0.617 | 0.674 | 1.489 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.620 | 0.613 | 0.625 | 0.611 | 0.651 | 1.023 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.310 | 13.520 | 13.465 | 13.733 | 13.895 | 27.234 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.293 | 9.190 | 8.894 | 8.831 | 10.548 | 17.356 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.921 | 7.923 | 7.973 | 7.848 | 9.398 | 15.789 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.905 | 7.809 | 7.929 | 8.063 | 9.375 | 16.280 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 15.150 | 15.297 | 15.611 | 15.396 | 17.265 | 30.999 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.641 | 15.609 | 16.146 | 15.937 | 16.694 | 23.214 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.936 | 7.878 | 7.847 | 7.772 | 9.163 | 15.047 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.636 | 0.635 | 0.636 | 0.630 | 0.706 | 1.981 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.620 | 0.603 | 0.613 | 0.611 | 0.643 | 1.029 | — |
| Production cold | linux-6.12 | default | 1 | 488.021 | 490.073 | 489.883 | 496.912 | 496.507 | 589.287 | — |
| Production cold | linux-6.12 | all | 1 | 499.876 | 503.455 | 499.255 | 493.267 | 503.886 | 564.495 | 525.532 |
| Production cold | linux-6.12 | extension | 1 | 496.296 | 484.313 | 514.507 | 488.362 | 498.156 | 521.450 | 552.474 |
| Production cold | linux-6.12 | regex | 1 | 473.492 | 482.623 | 483.099 | 483.165 | 485.216 | 518.577 | — |
| Production cold | linux-6.12 | metadata | 1 | 663.327 | 671.192 | 720.380 | 749.974 | 719.820 | 882.920 | 762.611 |
| Production cold | linux-6.12 | sorted | 1 | 516.419 | 521.575 | 532.334 | 525.653 | 592.908 | 566.288 | 570.927 |
| Production cold | linux-6.12 | traversal-only | 1 | 486.589 | 474.597 | 483.850 | 477.693 | 489.029 | 527.084 | 521.439 |
| Production cold | linux-6.12 | first | 1 | 7.481 | 7.020 | 6.817 | 6.839 | 8.134 | 13.448 | — |
| Production cold | linux-6.12 | startup | 1 | 7.085 | 6.978 | 6.473 | 6.358 | 7.470 | 11.840 | — |
| Production cold | linux-6.12 | default | 8 | 85.580 | 85.572 | 87.426 | 86.462 | 89.123 | 113.577 | — |
| Production cold | linux-6.12 | all | 8 | 84.254 | 84.133 | 84.089 | 83.620 | 85.726 | 101.210 | — |
| Production cold | linux-6.12 | extension | 8 | 83.004 | 83.061 | 83.616 | 82.888 | 84.406 | 98.469 | — |
| Production cold | linux-6.12 | regex | 8 | 83.194 | 83.194 | 82.871 | 82.537 | 85.321 | 100.298 | — |
| Production cold | linux-6.12 | metadata | 8 | 141.826 | 142.048 | 141.759 | 141.607 | 145.100 | 194.826 | — |
| Production cold | linux-6.12 | sorted | 8 | 107.192 | 106.716 | 107.704 | 106.888 | 111.860 | 125.673 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 84.847 | 83.835 | 84.340 | 82.949 | 84.058 | 98.518 | — |
| Production cold | linux-6.12 | first | 8 | 7.356 | 6.921 | 7.098 | 7.360 | 8.234 | 15.471 | — |
| Production cold | linux-6.12 | startup | 8 | 6.965 | 6.971 | 6.760 | 7.013 | 8.029 | 11.793 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 442.334 | 459.524 | 443.004 | 446.563 | 442.852 | 466.145 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 409.532 | 412.163 | 407.983 | 416.524 | 411.417 | 436.789 | 440.647 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 413.607 | 418.239 | 420.894 | 430.207 | 413.461 | 433.583 | 454.832 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 424.773 | 427.631 | 431.118 | 436.813 | 433.987 | 449.465 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 467.122 | 475.080 | 495.948 | 496.375 | 490.317 | 564.696 | 520.382 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 422.264 | 432.770 | 468.621 | 430.980 | 452.960 | 474.549 | 474.927 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 429.300 | 427.258 | 421.870 | 427.918 | 422.724 | 439.215 | 456.182 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.283 | 7.212 | 7.257 | 7.292 | 8.268 | 13.227 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.038 | 7.680 | 6.751 | 6.476 | 7.636 | 11.639 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 80.387 | 79.858 | 80.505 | 79.613 | 78.606 | 95.172 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 73.375 | 71.613 | 71.771 | 71.152 | 74.856 | 85.413 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 71.292 | 70.434 | 72.621 | 70.766 | 73.828 | 83.231 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 72.376 | 72.291 | 71.149 | 70.811 | 74.370 | 84.207 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 83.368 | 83.870 | 82.853 | 83.010 | 86.322 | 107.652 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 87.557 | 88.005 | 86.514 | 86.359 | 88.402 | 98.926 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 72.945 | 72.396 | 72.465 | 72.331 | 74.587 | 82.394 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.376 | 7.417 | 7.040 | 7.502 | 8.273 | 14.613 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.617 | 6.514 | 7.047 | 6.918 | 7.443 | 11.668 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.984 | 10.993 | 11.011 | 10.974 | 12.688 | 24.683 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.673 | 10.686 | 10.665 | 10.600 | 11.876 | 24.114 | 21.116 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.759 | 10.716 | 10.704 | 10.720 | 11.974 | 24.769 | 24.131 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.353 | 10.353 | 10.328 | 10.314 | 11.845 | 17.846 | 22.888 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.574 | 6.515 | 6.518 | 6.467 | 9.645 | 13.555 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.158 | 6.258 | 6.303 | 6.365 | 9.090 | 12.048 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.359 | 6.260 | 6.333 | 6.339 | 9.091 | 13.444 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.950 | 6.020 | 6.094 | 5.987 | 8.864 | 11.715 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 402.642 | 406.093 | 411.982 | 400.662 | 412.538 | 421.028 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 418.840 | 411.824 | 407.238 | 406.824 | 415.754 | 426.218 | 437.143 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 394.060 | 411.487 | 409.390 | 405.084 | 398.777 | 423.416 | 436.935 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 392.198 | 395.406 | 389.185 | 389.719 | 399.932 | 407.628 | 420.461 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.052 | 61.126 | 61.134 | 61.083 | 68.100 | 77.346 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 60.123 | 59.680 | 60.890 | 59.880 | 65.427 | 71.573 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 60.252 | 60.010 | 60.497 | 59.855 | 65.422 | 74.410 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 60.688 | 60.282 | 60.883 | 60.590 | 64.817 | 71.348 | — |
