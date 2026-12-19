| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 3/36 | 25/36 | 5/36 | 27/36 |
| Synthetic cold | 2/36 | 10/36 | 1/36 | 5/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 21/36 | 31/36 | 25/36 | 32/36 |
| Production cold | 9/36 | 21/36 | 7/36 | 15/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 0/8 | 7/8 | 0/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.913 | 1.088 | 1.780 | 1.055 | 0.995 | 3.361 | — |
| Synthetic warm | kujo-source | all | 1 | 1.595 | 0.805 | 1.544 | 0.795 | 0.787 | 1.851 | 0.902 |
| Synthetic warm | kujo-source | extension | 1 | 1.566 | 0.783 | 1.554 | 0.779 | 0.821 | 2.057 | 0.939 |
| Synthetic warm | kujo-source | regex | 1 | 1.592 | 0.788 | 1.582 | 0.792 | 0.833 | 1.873 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.678 | 0.884 | 1.704 | 0.865 | 0.916 | 2.300 | 0.998 |
| Synthetic warm | kujo-source | sorted | 1 | 2.801 | 1.976 | 2.775 | 1.921 | 1.990 | 3.131 | 1.947 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.639 | 0.802 | 1.581 | 0.786 | 0.889 | 1.736 | 0.872 |
| Synthetic warm | kujo-source | first | 1 | 1.505 | 0.674 | 1.425 | 0.679 | 0.709 | 1.530 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.335 | 0.662 | 1.334 | 0.651 | 0.638 | 1.041 | — |
| Synthetic warm | kujo-source | default | 8 | 2.475 | 1.591 | 2.484 | 1.481 | 1.451 | 4.800 | — |
| Synthetic warm | kujo-source | all | 8 | 2.289 | 1.283 | 2.133 | 1.310 | 1.241 | 3.564 | — |
| Synthetic warm | kujo-source | extension | 8 | 2.278 | 1.286 | 2.163 | 1.282 | 1.185 | 3.599 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.232 | 1.246 | 2.151 | 1.208 | 1.276 | 4.350 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.310 | 1.240 | 2.250 | 1.212 | 1.316 | 3.860 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.326 | 2.418 | 3.328 | 2.292 | 2.394 | 4.568 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 2.176 | 1.189 | 2.279 | 1.259 | 1.295 | 3.554 | — |
| Synthetic warm | kujo-source | first | 8 | 1.524 | 0.727 | 1.450 | 0.678 | 0.688 | 2.722 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.449 | 0.659 | 1.392 | 0.667 | 0.659 | 1.107 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.630 | 2.641 | 3.532 | 2.599 | 2.854 | 8.180 | — |
| Synthetic warm | generated-30000 | all | 1 | 9.316 | 8.285 | 9.255 | 8.185 | 9.021 | 19.354 | 11.390 |
| Synthetic warm | generated-30000 | extension | 1 | 8.365 | 7.481 | 8.457 | 7.381 | 7.997 | 17.422 | 16.871 |
| Synthetic warm | generated-30000 | regex | 1 | 8.613 | 7.760 | 8.609 | 7.557 | 8.887 | 18.115 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 37.882 | 37.062 | 38.072 | 36.992 | 39.514 | 62.357 | 40.524 |
| Synthetic warm | generated-30000 | sorted | 1 | 15.862 | 14.974 | 15.497 | 14.520 | 15.806 | 24.546 | 16.797 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 8.472 | 7.433 | 8.485 | 7.280 | 8.545 | 14.872 | 14.554 |
| Synthetic warm | generated-30000 | first | 1 | 1.571 | 0.725 | 1.543 | 0.706 | 0.710 | 1.686 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.570 | 0.670 | 1.505 | 0.679 | 0.670 | 1.126 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.305 | 2.195 | 3.278 | 2.326 | 2.358 | 6.668 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.544 | 4.750 | 5.583 | 4.641 | 5.166 | 10.913 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.585 | 4.460 | 5.485 | 4.537 | 4.799 | 10.245 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.542 | 4.410 | 5.419 | 4.363 | 5.139 | 11.509 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 13.264 | 12.130 | 12.615 | 12.095 | 12.759 | 22.940 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 12.128 | 10.856 | 11.613 | 11.285 | 11.533 | 17.302 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.948 | 3.814 | 4.872 | 3.886 | 4.511 | 9.557 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.593 | 0.685 | 1.525 | 0.683 | 0.709 | 2.150 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.430 | 0.647 | 1.414 | 0.664 | 0.659 | 1.068 | — |
| Synthetic cold | kujo-source | default | 1 | 31.706 | 22.639 | 35.950 | 23.325 | 18.955 | 31.737 | — |
| Synthetic cold | kujo-source | all | 1 | 25.913 | 15.547 | 24.963 | 15.982 | 12.927 | 20.846 | 18.102 |
| Synthetic cold | kujo-source | extension | 1 | 16.867 | 10.661 | 17.116 | 11.050 | 9.805 | 15.872 | 16.375 |
| Synthetic cold | kujo-source | regex | 1 | 17.993 | 11.404 | 18.628 | 11.644 | 9.955 | 16.131 | — |
| Synthetic cold | kujo-source | metadata | 1 | 20.904 | 13.525 | 18.050 | 11.698 | 10.412 | 16.783 | 18.612 |
| Synthetic cold | kujo-source | sorted | 1 | 33.014 | 32.690 | 32.007 | 32.608 | 33.080 | 33.119 | 32.098 |
| Synthetic cold | kujo-source | traversal-only | 1 | 18.519 | 11.936 | 19.447 | 12.975 | 10.721 | 16.430 | 19.145 |
| Synthetic cold | kujo-source | first | 1 | 16.260 | 9.420 | 16.486 | 9.967 | 8.647 | 13.448 | — |
| Synthetic cold | kujo-source | startup | 1 | 12.398 | 7.910 | 13.061 | 9.268 | 7.897 | 11.954 | — |
| Synthetic cold | kujo-source | default | 8 | 23.527 | 15.493 | 25.036 | 15.767 | 13.563 | 28.190 | — |
| Synthetic cold | kujo-source | all | 8 | 16.598 | 10.544 | 17.065 | 10.612 | 9.502 | 15.609 | — |
| Synthetic cold | kujo-source | extension | 8 | 18.838 | 11.012 | 17.190 | 13.067 | 9.493 | 25.864 | — |
| Synthetic cold | kujo-source | regex | 8 | 22.722 | 11.526 | 21.021 | 11.517 | 9.980 | 24.278 | — |
| Synthetic cold | kujo-source | metadata | 8 | 18.843 | 12.497 | 22.119 | 12.010 | 10.790 | 21.227 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.734 | 32.757 | 33.658 | 33.077 | 32.558 | 31.900 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 17.585 | 10.901 | 20.221 | 11.566 | 9.583 | 16.811 | — |
| Synthetic cold | kujo-source | first | 8 | 19.994 | 10.079 | 18.409 | 9.886 | 12.088 | 15.743 | — |
| Synthetic cold | kujo-source | startup | 8 | 12.978 | 10.391 | 20.995 | 8.582 | 10.444 | 13.047 | — |
| Synthetic cold | generated-30000 | default | 1 | 49.942 | 37.183 | 46.101 | 44.781 | 38.494 | 53.367 | — |
| Synthetic cold | generated-30000 | all | 1 | 86.491 | 73.041 | 87.140 | 79.623 | 78.021 | 98.866 | 85.429 |
| Synthetic cold | generated-30000 | extension | 1 | 99.996 | 76.669 | 95.347 | 97.237 | 73.802 | 90.274 | 102.741 |
| Synthetic cold | generated-30000 | regex | 1 | 94.423 | 75.489 | 125.746 | 90.925 | 104.421 | 89.184 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 155.111 | 149.610 | 153.455 | 146.550 | 146.191 | 185.710 | 158.704 |
| Synthetic cold | generated-30000 | sorted | 1 | 97.383 | 91.495 | 103.781 | 110.215 | 89.924 | 102.220 | 95.705 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 82.396 | 73.674 | 93.321 | 76.692 | 72.982 | 86.344 | 87.452 |
| Synthetic cold | generated-30000 | first | 1 | 15.735 | 9.547 | 16.284 | 10.986 | 8.184 | 14.761 | — |
| Synthetic cold | generated-30000 | startup | 1 | 11.883 | 8.662 | 15.480 | 8.404 | 7.745 | 11.857 | — |
| Synthetic cold | generated-30000 | default | 8 | 27.558 | 20.872 | 27.756 | 27.270 | 23.486 | 28.314 | — |
| Synthetic cold | generated-30000 | all | 8 | 27.722 | 20.440 | 27.197 | 20.447 | 18.852 | 29.723 | — |
| Synthetic cold | generated-30000 | extension | 8 | 28.852 | 20.558 | 27.611 | 21.480 | 19.139 | 29.584 | — |
| Synthetic cold | generated-30000 | regex | 8 | 30.512 | 20.914 | 28.773 | 22.268 | 22.259 | 35.947 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 54.596 | 48.049 | 54.355 | 47.301 | 47.165 | 69.484 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 44.015 | 42.982 | 44.483 | 43.001 | 43.035 | 47.791 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 27.819 | 20.655 | 27.502 | 20.508 | 18.480 | 28.375 | — |
| Synthetic cold | generated-30000 | first | 8 | 16.146 | 9.279 | 15.750 | 9.551 | 8.155 | 14.841 | — |
| Synthetic cold | generated-30000 | startup | 8 | 11.884 | 7.796 | 11.956 | 8.383 | 8.045 | 11.723 | — |
| Million entries warm | generated-1000000 | default | 1 | 55.285 | 54.460 | 55.046 | 53.842 | 61.775 | 177.234 | — |
| Million entries warm | generated-1000000 | all | 1 | 242.265 | 243.195 | 241.860 | 242.363 | 268.899 | 542.163 | 336.332 |
| Million entries warm | generated-1000000 | extension | 1 | 229.722 | 228.393 | 229.420 | 228.635 | 244.212 | 488.919 | 531.140 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 219.150 | 217.660 | 216.777 | 215.515 | 245.756 | 398.870 | 440.694 |
| Million entries warm | generated-1000000 | default | 8 | 24.955 | 23.733 | 24.247 | 23.443 | 27.207 | 80.370 | — |
| Million entries warm | generated-1000000 | all | 8 | 226.607 | 211.496 | 105.100 | 106.512 | 118.403 | 207.332 | — |
| Million entries warm | generated-1000000 | extension | 8 | 96.471 | 93.674 | 94.606 | 94.513 | 104.711 | 191.126 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.290 | 88.511 | 90.665 | 88.291 | 105.610 | 161.621 | — |
| Production warm | linux-6.12 | default | 1 | 37.337 | 36.760 | 37.556 | 36.671 | 39.297 | 82.654 | — |
| Production warm | linux-6.12 | all | 1 | 31.468 | 30.626 | 31.416 | 30.519 | 34.130 | 73.231 | 51.000 |
| Production warm | linux-6.12 | extension | 1 | 31.965 | 29.880 | 30.646 | 29.147 | 31.475 | 54.137 | 67.609 |
| Production warm | linux-6.12 | regex | 1 | 30.244 | 28.409 | 29.493 | 28.721 | 34.121 | 55.219 | — |
| Production warm | linux-6.12 | metadata | 1 | 110.317 | 111.027 | 111.466 | 109.171 | 117.704 | 222.387 | 132.703 |
| Production warm | linux-6.12 | sorted | 1 | 47.485 | 46.270 | 46.625 | 45.267 | 49.527 | 88.040 | 63.653 |
| Production warm | linux-6.12 | traversal-only | 1 | 29.174 | 28.372 | 29.187 | 28.257 | 32.573 | 51.798 | 60.290 |
| Production warm | linux-6.12 | first | 1 | 1.292 | 0.676 | 1.311 | 0.673 | 0.676 | 1.462 | — |
| Production warm | linux-6.12 | startup | 1 | 1.206 | 0.654 | 1.241 | 0.649 | 0.645 | 1.011 | — |
| Production warm | linux-6.12 | default | 8 | 15.819 | 15.083 | 16.080 | 15.216 | 16.921 | 34.164 | — |
| Production warm | linux-6.12 | all | 8 | 14.572 | 13.653 | 14.412 | 13.498 | 15.618 | 28.794 | — |
| Production warm | linux-6.12 | extension | 8 | 13.063 | 12.312 | 13.114 | 12.277 | 14.107 | 26.028 | — |
| Production warm | linux-6.12 | regex | 8 | 13.070 | 12.257 | 13.059 | 12.298 | 14.882 | 27.248 | — |
| Production warm | linux-6.12 | metadata | 8 | 33.915 | 32.546 | 33.823 | 33.290 | 36.148 | 68.162 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.329 | 30.207 | 30.553 | 29.882 | 32.286 | 41.835 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.772 | 12.030 | 12.833 | 12.041 | 14.230 | 23.812 | — |
| Production warm | linux-6.12 | first | 8 | 1.370 | 0.687 | 1.373 | 0.663 | 0.678 | 2.746 | — |
| Production warm | linux-6.12 | startup | 8 | 1.229 | 0.620 | 1.244 | 0.632 | 0.642 | 1.016 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 29.207 | 27.448 | 27.457 | 26.410 | 27.619 | 53.071 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.870 | 18.152 | 19.022 | 18.070 | 19.301 | 37.263 | 32.157 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 18.816 | 17.274 | 18.507 | 18.099 | 18.097 | 29.440 | 40.061 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.652 | 16.824 | 17.805 | 16.891 | 18.596 | 28.652 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 32.883 | 30.953 | 34.774 | 31.982 | 37.173 | 76.266 | 48.538 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 24.322 | 23.508 | 24.379 | 23.606 | 24.590 | 42.393 | 35.722 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.495 | 16.763 | 17.480 | 16.758 | 18.157 | 26.877 | 35.253 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.275 | 0.650 | 1.252 | 0.660 | 0.674 | 1.427 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.204 | 0.639 | 1.221 | 0.644 | 0.655 | 0.971 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.629 | 12.767 | 13.600 | 13.070 | 13.234 | 26.814 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 12.414 | 11.967 | 13.655 | 9.834 | 11.263 | 18.736 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.541 | 7.832 | 8.590 | 8.039 | 8.855 | 15.037 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.448 | 7.658 | 8.576 | 7.808 | 9.015 | 15.392 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 14.158 | 13.366 | 13.953 | 13.100 | 14.640 | 26.981 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.773 | 14.620 | 15.526 | 14.497 | 15.626 | 20.951 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.625 | 7.657 | 8.504 | 7.742 | 8.600 | 14.715 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.273 | 0.659 | 1.346 | 0.663 | 0.656 | 2.438 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.204 | 0.633 | 1.208 | 0.631 | 0.628 | 0.996 | — |
| Production cold | linux-6.12 | default | 1 | 488.659 | 475.687 | 492.857 | 480.288 | 482.674 | 569.159 | — |
| Production cold | linux-6.12 | all | 1 | 485.443 | 484.544 | 496.201 | 490.995 | 484.783 | 531.359 | 518.585 |
| Production cold | linux-6.12 | extension | 1 | 491.320 | 475.338 | 484.577 | 489.534 | 508.249 | 513.692 | 567.910 |
| Production cold | linux-6.12 | regex | 1 | 494.811 | 486.165 | 479.932 | 478.594 | 490.822 | 517.616 | — |
| Production cold | linux-6.12 | metadata | 1 | 681.129 | 679.381 | 680.957 | 680.370 | 757.886 | 831.436 | 709.292 |
| Production cold | linux-6.12 | sorted | 1 | 543.957 | 539.437 | 541.635 | 523.269 | 618.058 | 594.510 | 580.718 |
| Production cold | linux-6.12 | traversal-only | 1 | 493.771 | 523.263 | 498.952 | 487.929 | 480.689 | 527.662 | 530.780 |
| Production cold | linux-6.12 | first | 1 | 16.407 | 9.601 | 15.908 | 9.945 | 8.709 | 13.856 | — |
| Production cold | linux-6.12 | startup | 1 | 11.892 | 8.031 | 12.060 | 8.383 | 8.303 | 12.491 | — |
| Production cold | linux-6.12 | default | 8 | 119.209 | 87.557 | 94.372 | 87.780 | 87.230 | 120.748 | — |
| Production cold | linux-6.12 | all | 8 | 92.159 | 85.689 | 92.351 | 85.847 | 95.300 | 102.591 | — |
| Production cold | linux-6.12 | extension | 8 | 90.855 | 84.223 | 91.398 | 85.805 | 82.369 | 98.249 | — |
| Production cold | linux-6.12 | regex | 8 | 92.751 | 85.576 | 92.433 | 85.967 | 84.081 | 99.741 | — |
| Production cold | linux-6.12 | metadata | 8 | 150.780 | 149.531 | 153.678 | 150.729 | 154.300 | 207.167 | — |
| Production cold | linux-6.12 | sorted | 8 | 118.158 | 114.139 | 122.021 | 111.261 | 109.634 | 127.758 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 93.759 | 85.382 | 96.255 | 90.221 | 90.681 | 98.227 | — |
| Production cold | linux-6.12 | first | 8 | 15.679 | 9.645 | 16.035 | 9.946 | 8.510 | 15.325 | — |
| Production cold | linux-6.12 | startup | 8 | 12.007 | 7.914 | 12.179 | 8.203 | 7.932 | 11.856 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 452.155 | 440.790 | 527.408 | 574.355 | 508.510 | 588.070 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 416.897 | 420.197 | 431.464 | 414.014 | 426.146 | 439.970 | 439.887 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 426.512 | 419.059 | 428.096 | 428.284 | 425.266 | 439.147 | 449.526 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 437.906 | 420.506 | 432.667 | 426.383 | 420.802 | 431.406 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 470.230 | 464.459 | 466.742 | 457.107 | 474.316 | 521.817 | 483.817 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 433.012 | 431.189 | 721.986 | 487.335 | 479.416 | 483.240 | 448.324 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 442.875 | 412.347 | 431.067 | 419.300 | 412.554 | 436.240 | 449.569 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 15.544 | 9.488 | 16.027 | 9.580 | 8.399 | 13.827 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 12.103 | 7.855 | 11.965 | 8.177 | 8.434 | 11.897 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 88.169 | 80.058 | 88.091 | 80.555 | 77.931 | 94.414 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 78.773 | 71.174 | 78.861 | 72.273 | 72.985 | 84.240 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 86.183 | 72.105 | 78.527 | 71.318 | 71.381 | 81.742 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 79.412 | 72.646 | 79.087 | 78.559 | 71.721 | 81.495 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 95.503 | 88.934 | 95.050 | 87.548 | 88.201 | 113.136 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 94.323 | 87.441 | 94.788 | 87.747 | 86.372 | 98.078 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 78.653 | 72.408 | 79.063 | 72.465 | 71.582 | 80.437 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 15.734 | 9.431 | 15.840 | 9.899 | 8.229 | 14.422 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 12.840 | 8.125 | 12.906 | 8.553 | 8.677 | 12.684 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.849 | 10.971 | 11.848 | 10.953 | 12.685 | 24.745 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.460 | 10.658 | 11.505 | 10.706 | 11.794 | 23.568 | 20.919 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.491 | 10.738 | 11.559 | 10.744 | 11.959 | 24.451 | 23.895 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 12.630 | 11.622 | 11.953 | 10.924 | 12.958 | 19.763 | 23.988 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.576 | 6.841 | 7.641 | 6.847 | 9.587 | 13.602 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.437 | 6.568 | 7.423 | 6.573 | 9.149 | 12.576 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.378 | 6.516 | 7.391 | 6.609 | 9.026 | 13.419 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.682 | 6.081 | 6.791 | 5.916 | 8.853 | 11.738 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 403.049 | 392.485 | 407.653 | 394.794 | 398.935 | 423.776 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 405.846 | 393.855 | 403.186 | 398.823 | 393.565 | 416.874 | 414.308 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 412.056 | 406.542 | 414.447 | 407.859 | 407.370 | 431.157 | 429.593 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 399.908 | 394.857 | 407.110 | 397.170 | 396.667 | 409.313 | 413.834 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 70.237 | 63.417 | 69.829 | 63.457 | 67.643 | 77.136 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 68.258 | 61.633 | 68.166 | 62.114 | 65.213 | 72.081 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 68.052 | 62.127 | 68.833 | 62.300 | 65.614 | 74.338 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 70.053 | 65.112 | 69.646 | 62.514 | 65.847 | 72.649 | — |
