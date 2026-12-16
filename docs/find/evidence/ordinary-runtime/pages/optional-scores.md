| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 25/36 | 32/36 | 29/36 | 34/36 |
| Synthetic cold | 8/36 | 11/36 | 6/36 | 13/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 33/36 | 33/36 | 35/36 |
| Production cold | 13/36 | 18/36 | 13/36 | 22/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 7/8 | 6/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.038 | 1.013 | 1.058 | 1.009 | 0.977 | 3.275 | — |
| Synthetic warm | kujo-source | all | 1 | 0.775 | 0.756 | 0.778 | 0.752 | 0.800 | 1.761 | 0.895 |
| Synthetic warm | kujo-source | extension | 1 | 0.755 | 0.759 | 0.788 | 0.751 | 0.804 | 2.019 | 0.942 |
| Synthetic warm | kujo-source | regex | 1 | 0.737 | 0.704 | 0.722 | 0.685 | 0.832 | 1.768 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.860 | 0.842 | 0.867 | 0.833 | 0.889 | 2.165 | 0.972 |
| Synthetic warm | kujo-source | sorted | 1 | 1.921 | 1.903 | 1.909 | 1.895 | 1.939 | 2.890 | 1.910 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.754 | 0.699 | 0.730 | 0.697 | 0.840 | 1.632 | 0.853 |
| Synthetic warm | kujo-source | first | 1 | 0.684 | 0.619 | 0.641 | 0.614 | 0.677 | 1.407 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.627 | 0.632 | 0.631 | 0.593 | 0.633 | 1.025 | — |
| Synthetic warm | kujo-source | default | 8 | 1.397 | 1.373 | 1.424 | 1.331 | 1.299 | 4.557 | — |
| Synthetic warm | kujo-source | all | 8 | 1.196 | 1.123 | 1.180 | 1.079 | 1.140 | 3.259 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.173 | 1.179 | 1.224 | 1.165 | 1.168 | 3.393 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.091 | 1.115 | 1.143 | 1.126 | 1.208 | 3.300 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.162 | 1.248 | 1.221 | 1.153 | 1.192 | 4.492 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.319 | 2.258 | 2.258 | 2.238 | 2.284 | 5.303 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.138 | 1.154 | 1.196 | 1.102 | 1.257 | 3.017 | — |
| Synthetic warm | kujo-source | first | 8 | 0.690 | 0.641 | 0.668 | 0.611 | 0.676 | 2.940 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.644 | 0.596 | 0.625 | 0.583 | 0.625 | 0.981 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.470 | 2.425 | 2.447 | 2.400 | 2.610 | 7.483 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.476 | 7.404 | 7.509 | 7.394 | 8.213 | 17.531 | 10.653 |
| Synthetic warm | generated-30000 | extension | 1 | 7.096 | 7.057 | 7.074 | 7.027 | 7.548 | 16.405 | 16.539 |
| Synthetic warm | generated-30000 | regex | 1 | 7.170 | 7.096 | 7.121 | 7.089 | 8.458 | 16.989 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 20.267 | 20.185 | 20.195 | 20.132 | 21.706 | 47.578 | 22.902 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.423 | 13.485 | 13.253 | 13.181 | 14.154 | 22.954 | 15.342 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.681 | 6.662 | 6.697 | 6.665 | 7.725 | 13.479 | 13.864 |
| Synthetic warm | generated-30000 | first | 1 | 0.665 | 0.629 | 0.659 | 0.624 | 0.659 | 1.467 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.642 | 0.592 | 0.630 | 0.598 | 0.644 | 0.978 | — |
| Synthetic warm | generated-30000 | default | 8 | 1.983 | 1.961 | 1.977 | 1.902 | 2.218 | 5.941 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.302 | 4.348 | 4.745 | 4.247 | 4.685 | 10.801 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.085 | 3.993 | 4.071 | 4.021 | 4.645 | 10.261 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.022 | 3.978 | 4.019 | 4.099 | 4.842 | 10.716 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.380 | 8.322 | 8.494 | 8.428 | 9.526 | 19.504 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.403 | 10.416 | 10.251 | 10.332 | 10.746 | 15.883 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.787 | 3.765 | 3.770 | 3.714 | 4.259 | 8.849 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.679 | 0.638 | 0.662 | 0.617 | 0.670 | 2.984 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.626 | 0.587 | 0.599 | 0.589 | 0.608 | 0.972 | — |
| Synthetic cold | kujo-source | default | 1 | 12.414 | 11.792 | 13.274 | 11.721 | 10.568 | 17.706 | — |
| Synthetic cold | kujo-source | all | 1 | 10.575 | 9.754 | 10.906 | 9.397 | 9.139 | 14.530 | 17.222 |
| Synthetic cold | kujo-source | extension | 1 | 10.629 | 9.617 | 10.992 | 9.601 | 9.268 | 15.537 | 18.057 |
| Synthetic cold | kujo-source | regex | 1 | 10.811 | 9.707 | 11.181 | 9.675 | 9.196 | 15.422 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.083 | 10.172 | 11.323 | 10.105 | 9.437 | 16.079 | 17.679 |
| Synthetic cold | kujo-source | sorted | 1 | 31.751 | 31.599 | 31.767 | 32.008 | 31.963 | 30.845 | 30.803 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.143 | 10.108 | 11.034 | 9.682 | 9.125 | 14.745 | 17.727 |
| Synthetic cold | kujo-source | first | 1 | 9.483 | 8.503 | 9.599 | 8.082 | 8.041 | 12.958 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.386 | 7.116 | 7.679 | 6.846 | 7.335 | 11.596 | — |
| Synthetic cold | kujo-source | default | 8 | 14.264 | 13.137 | 14.856 | 13.519 | 12.010 | 22.215 | — |
| Synthetic cold | kujo-source | all | 8 | 10.453 | 9.259 | 10.250 | 8.947 | 8.902 | 14.820 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.408 | 9.329 | 10.379 | 9.093 | 8.798 | 15.969 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.290 | 9.106 | 10.572 | 9.116 | 8.932 | 16.161 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.396 | 9.467 | 10.341 | 9.134 | 8.996 | 16.417 | — |
| Synthetic cold | kujo-source | sorted | 8 | 31.724 | 31.809 | 32.058 | 31.909 | 31.895 | 32.023 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.790 | 9.789 | 10.626 | 8.993 | 9.011 | 15.452 | — |
| Synthetic cold | kujo-source | first | 8 | 9.343 | 8.498 | 9.550 | 8.368 | 8.128 | 14.226 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.334 | 7.003 | 7.676 | 6.796 | 7.537 | 11.749 | — |
| Synthetic cold | generated-30000 | default | 1 | 33.521 | 32.191 | 32.492 | 32.072 | 31.467 | 41.775 | — |
| Synthetic cold | generated-30000 | all | 1 | 57.607 | 58.049 | 59.341 | 57.042 | 57.603 | 69.754 | 69.404 |
| Synthetic cold | generated-30000 | extension | 1 | 58.334 | 57.163 | 58.486 | 57.174 | 55.930 | 70.066 | 75.912 |
| Synthetic cold | generated-30000 | regex | 1 | 57.633 | 56.691 | 57.571 | 56.591 | 57.995 | 71.520 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 123.437 | 121.549 | 121.666 | 119.790 | 123.015 | 154.725 | 132.095 |
| Synthetic cold | generated-30000 | sorted | 1 | 78.996 | 78.991 | 77.751 | 82.594 | 80.022 | 87.253 | 78.375 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 58.492 | 57.304 | 57.841 | 55.440 | 57.015 | 66.430 | 73.055 |
| Synthetic cold | generated-30000 | first | 1 | 9.214 | 8.357 | 9.291 | 7.851 | 7.893 | 13.458 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.069 | 6.561 | 7.333 | 6.702 | 7.566 | 11.357 | — |
| Synthetic cold | generated-30000 | default | 8 | 20.175 | 19.081 | 20.079 | 18.657 | 17.286 | 28.534 | — |
| Synthetic cold | generated-30000 | all | 8 | 19.246 | 18.088 | 19.071 | 17.283 | 17.494 | 26.868 | — |
| Synthetic cold | generated-30000 | extension | 8 | 19.148 | 18.099 | 18.789 | 17.505 | 16.928 | 27.923 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.760 | 18.074 | 18.961 | 17.878 | 16.992 | 28.953 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.780 | 42.892 | 44.007 | 43.003 | 43.140 | 59.164 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.640 | 40.167 | 39.500 | 39.770 | 41.308 | 47.484 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 19.378 | 17.557 | 18.572 | 17.539 | 16.819 | 26.134 | — |
| Synthetic cold | generated-30000 | first | 8 | 9.244 | 8.262 | 9.189 | 7.918 | 7.865 | 14.099 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.166 | 6.826 | 7.382 | 6.777 | 7.291 | 11.760 | — |
| Million entries warm | generated-1000000 | default | 1 | 49.414 | 49.288 | 49.426 | 49.152 | 55.619 | 165.593 | — |
| Million entries warm | generated-1000000 | all | 1 | 222.173 | 223.968 | 225.681 | 227.108 | 249.126 | 512.340 | 325.002 |
| Million entries warm | generated-1000000 | extension | 1 | 205.737 | 207.387 | 206.932 | 207.134 | 223.698 | 468.995 | 515.412 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 194.854 | 194.827 | 195.368 | 194.701 | 228.573 | 378.474 | 424.379 |
| Million entries warm | generated-1000000 | default | 8 | 22.271 | 22.492 | 22.686 | 22.477 | 25.851 | 77.346 | — |
| Million entries warm | generated-1000000 | all | 8 | 221.458 | 221.767 | 220.016 | 197.068 | 221.110 | 225.924 | — |
| Million entries warm | generated-1000000 | extension | 8 | 90.103 | 90.241 | 90.101 | 89.303 | 99.412 | 190.420 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 83.411 | 84.477 | 84.312 | 83.548 | 99.317 | 156.825 | — |
| Production warm | linux-6.12 | default | 1 | 54.365 | 57.151 | 52.408 | 53.059 | 56.458 | 101.374 | — |
| Production warm | linux-6.12 | all | 1 | 31.570 | 44.603 | 30.483 | 30.553 | 34.103 | 72.545 | 49.958 |
| Production warm | linux-6.12 | extension | 1 | 28.286 | 28.233 | 28.266 | 28.221 | 30.064 | 51.936 | 65.582 |
| Production warm | linux-6.12 | regex | 1 | 28.099 | 28.054 | 28.132 | 28.028 | 33.542 | 53.975 | — |
| Production warm | linux-6.12 | metadata | 1 | 73.875 | 73.447 | 73.338 | 73.290 | 80.569 | 180.979 | 94.102 |
| Production warm | linux-6.12 | sorted | 1 | 44.999 | 44.888 | 45.130 | 44.935 | 48.337 | 85.307 | 62.360 |
| Production warm | linux-6.12 | traversal-only | 1 | 28.025 | 27.937 | 27.959 | 27.871 | 32.216 | 50.992 | 59.077 |
| Production warm | linux-6.12 | first | 1 | 0.641 | 0.619 | 0.657 | 0.637 | 0.646 | 1.358 | — |
| Production warm | linux-6.12 | startup | 1 | 0.618 | 0.597 | 0.622 | 0.602 | 0.628 | 0.974 | — |
| Production warm | linux-6.12 | default | 8 | 14.947 | 14.857 | 15.121 | 14.913 | 16.407 | 33.413 | — |
| Production warm | linux-6.12 | all | 8 | 13.377 | 13.274 | 13.379 | 13.552 | 15.207 | 27.518 | — |
| Production warm | linux-6.12 | extension | 8 | 11.841 | 12.013 | 11.860 | 11.783 | 13.658 | 25.239 | — |
| Production warm | linux-6.12 | regex | 8 | 11.719 | 11.887 | 11.862 | 11.812 | 14.706 | 26.541 | — |
| Production warm | linux-6.12 | metadata | 8 | 28.787 | 28.374 | 28.746 | 28.383 | 32.284 | 64.791 | — |
| Production warm | linux-6.12 | sorted | 8 | 29.054 | 29.032 | 28.885 | 28.561 | 31.123 | 41.268 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.805 | 11.745 | 11.735 | 11.654 | 14.111 | 22.863 | — |
| Production warm | linux-6.12 | first | 8 | 0.633 | 0.605 | 0.643 | 0.603 | 0.657 | 2.662 | — |
| Production warm | linux-6.12 | startup | 8 | 0.626 | 0.614 | 0.618 | 0.613 | 0.627 | 0.980 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 25.839 | 25.801 | 25.944 | 25.874 | 26.792 | 50.178 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.736 | 17.569 | 17.654 | 17.714 | 18.706 | 36.379 | 30.775 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.733 | 16.751 | 16.722 | 16.713 | 17.114 | 27.078 | 37.461 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.714 | 16.574 | 16.658 | 16.675 | 18.297 | 27.860 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 29.574 | 29.503 | 29.562 | 29.619 | 31.635 | 71.020 | 43.064 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.251 | 23.304 | 23.351 | 23.326 | 24.267 | 40.293 | 35.459 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.631 | 16.535 | 16.649 | 16.561 | 17.850 | 26.654 | 34.725 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.642 | 0.625 | 0.660 | 0.628 | 0.659 | 1.384 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.629 | 0.614 | 0.616 | 0.601 | 0.629 | 0.994 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.131 | 13.055 | 12.889 | 13.811 | 12.887 | 25.868 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.111 | 9.143 | 9.331 | 9.334 | 10.521 | 17.851 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.237 | 8.392 | 8.154 | 8.075 | 9.714 | 15.544 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.934 | 7.736 | 7.927 | 7.728 | 8.971 | 15.693 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.800 | 12.738 | 12.650 | 12.801 | 13.850 | 26.427 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.985 | 13.951 | 14.355 | 13.880 | 15.385 | 21.056 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.668 | 7.711 | 7.860 | 7.625 | 8.585 | 13.994 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.651 | 0.651 | 0.666 | 0.624 | 0.684 | 2.617 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.616 | 0.601 | 0.610 | 0.594 | 0.636 | 0.981 | — |
| Production cold | linux-6.12 | default | 1 | 483.525 | 484.193 | 488.243 | 480.419 | 479.750 | 572.378 | — |
| Production cold | linux-6.12 | all | 1 | 475.079 | 471.333 | 472.260 | 470.717 | 474.980 | 527.970 | 500.557 |
| Production cold | linux-6.12 | extension | 1 | 487.999 | 484.338 | 483.593 | 484.537 | 478.707 | 508.044 | 526.089 |
| Production cold | linux-6.12 | regex | 1 | 480.437 | 484.659 | 480.060 | 470.146 | 482.989 | 515.921 | — |
| Production cold | linux-6.12 | metadata | 1 | 649.007 | 644.916 | 645.106 | 646.749 | 651.392 | 784.025 | 676.095 |
| Production cold | linux-6.12 | sorted | 1 | 519.943 | 520.496 | 515.547 | 519.505 | 509.072 | 543.401 | 525.683 |
| Production cold | linux-6.12 | traversal-only | 1 | 490.735 | 488.382 | 490.895 | 487.746 | 495.732 | 515.737 | 534.576 |
| Production cold | linux-6.12 | first | 1 | 9.395 | 8.483 | 9.679 | 8.168 | 8.062 | 13.368 | — |
| Production cold | linux-6.12 | startup | 1 | 7.242 | 7.009 | 7.477 | 6.779 | 7.483 | 11.674 | — |
| Production cold | linux-6.12 | default | 8 | 87.186 | 86.206 | 87.274 | 84.931 | 86.408 | 111.589 | — |
| Production cold | linux-6.12 | all | 8 | 85.035 | 84.746 | 85.014 | 83.299 | 82.740 | 99.691 | — |
| Production cold | linux-6.12 | extension | 8 | 84.082 | 83.259 | 84.114 | 82.367 | 82.315 | 97.254 | — |
| Production cold | linux-6.12 | regex | 8 | 84.326 | 83.572 | 84.280 | 82.238 | 82.354 | 98.749 | — |
| Production cold | linux-6.12 | metadata | 8 | 139.671 | 137.620 | 139.602 | 137.292 | 140.938 | 188.509 | — |
| Production cold | linux-6.12 | sorted | 8 | 108.104 | 107.710 | 107.329 | 106.264 | 106.823 | 123.015 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 85.039 | 83.250 | 84.237 | 82.777 | 82.717 | 95.423 | — |
| Production cold | linux-6.12 | first | 8 | 9.524 | 8.578 | 9.597 | 8.134 | 8.248 | 14.571 | — |
| Production cold | linux-6.12 | startup | 8 | 7.293 | 6.898 | 7.529 | 6.889 | 7.468 | 11.737 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 412.256 | 419.991 | 411.101 | 406.391 | 405.309 | 442.796 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 396.871 | 399.718 | 396.024 | 392.796 | 389.382 | 421.225 | 420.299 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 388.408 | 386.406 | 395.874 | 388.541 | 397.647 | 406.691 | 418.619 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 389.050 | 386.943 | 388.962 | 387.125 | 387.070 | 409.712 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 439.090 | 433.560 | 434.527 | 432.425 | 436.694 | 492.756 | 459.390 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 409.474 | 409.427 | 406.992 | 403.467 | 403.430 | 428.437 | 418.965 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 388.499 | 389.515 | 388.540 | 388.464 | 386.899 | 407.696 | 414.419 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 9.629 | 8.718 | 9.685 | 8.352 | 8.330 | 13.360 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.606 | 7.193 | 7.825 | 7.038 | 7.755 | 11.877 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 79.316 | 78.095 | 79.120 | 75.752 | 76.052 | 90.063 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 71.213 | 70.083 | 71.690 | 68.881 | 70.695 | 79.574 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 69.727 | 69.166 | 70.021 | 68.748 | 70.120 | 78.990 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 70.061 | 69.883 | 70.240 | 69.621 | 70.401 | 79.925 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 81.322 | 79.456 | 82.258 | 80.771 | 82.205 | 103.235 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 84.224 | 83.841 | 84.573 | 83.718 | 84.735 | 93.619 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 71.379 | 69.364 | 69.937 | 68.563 | 70.502 | 79.581 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 9.638 | 8.709 | 9.636 | 8.352 | 8.166 | 14.524 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.532 | 7.230 | 7.684 | 7.031 | 7.753 | 11.791 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.993 | 10.958 | 11.026 | 10.982 | 12.581 | 24.285 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.599 | 10.546 | 10.617 | 10.573 | 11.746 | 23.135 | 20.552 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.773 | 10.736 | 10.810 | 10.757 | 11.859 | 24.427 | 23.757 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.367 | 10.341 | 10.372 | 10.310 | 11.591 | 17.251 | 22.460 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.700 | 6.633 | 6.712 | 6.588 | 9.201 | 13.061 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.332 | 6.370 | 6.391 | 6.374 | 8.662 | 11.684 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.482 | 6.552 | 6.445 | 6.455 | 8.772 | 13.009 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.850 | 6.005 | 5.929 | 5.882 | 8.405 | 11.400 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 390.356 | 388.183 | 387.279 | 385.463 | 395.578 | 413.758 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 386.558 | 385.918 | 385.091 | 382.935 | 388.212 | 408.288 | 407.080 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 388.853 | 385.166 | 394.538 | 385.235 | 392.156 | 411.172 | 420.219 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 395.989 | 392.172 | 400.379 | 389.594 | 386.792 | 398.663 | 419.466 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 62.881 | 62.110 | 63.537 | 61.789 | 67.318 | 75.715 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 61.893 | 60.926 | 61.904 | 60.500 | 64.628 | 72.520 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 61.965 | 60.938 | 61.980 | 60.536 | 65.030 | 73.795 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.962 | 61.002 | 61.856 | 60.406 | 64.594 | 70.361 | — |
