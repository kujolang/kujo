| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 23/36 | 33/36 | 29/36 | 34/36 |
| Synthetic cold | 12/36 | 20/36 | 11/36 | 21/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 33/36 | 34/36 |
| Production cold | 15/36 | 28/36 | 15/36 | 26/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 5/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.068 | 1.045 | 1.123 | 1.009 | 1.010 | 3.415 | — |
| Synthetic warm | kujo-source | all | 1 | 0.795 | 0.768 | 0.785 | 0.749 | 0.788 | 1.834 | 0.915 |
| Synthetic warm | kujo-source | extension | 1 | 0.777 | 0.766 | 0.769 | 0.765 | 0.785 | 1.993 | 0.945 |
| Synthetic warm | kujo-source | regex | 1 | 0.747 | 0.709 | 0.779 | 0.735 | 0.810 | 1.832 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.868 | 0.842 | 0.870 | 0.859 | 0.914 | 2.228 | 0.994 |
| Synthetic warm | kujo-source | sorted | 1 | 1.905 | 1.908 | 1.965 | 1.938 | 1.967 | 3.023 | 1.962 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.833 | 0.777 | 0.808 | 0.722 | 0.891 | 1.838 | 0.919 |
| Synthetic warm | kujo-source | first | 1 | 0.681 | 0.643 | 0.669 | 0.634 | 0.678 | 1.520 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.652 | 0.591 | 0.624 | 0.593 | 0.678 | 0.986 | — |
| Synthetic warm | kujo-source | default | 8 | 1.449 | 1.401 | 1.414 | 1.364 | 1.357 | 4.857 | — |
| Synthetic warm | kujo-source | all | 8 | 1.236 | 1.185 | 1.238 | 1.183 | 1.253 | 4.232 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.277 | 1.153 | 1.171 | 1.077 | 1.171 | 3.533 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.224 | 1.147 | 1.197 | 1.157 | 1.164 | 3.248 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.263 | 1.170 | 1.232 | 1.179 | 1.233 | 4.459 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.306 | 2.276 | 2.311 | 2.280 | 2.259 | 4.199 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.247 | 1.141 | 1.169 | 1.113 | 1.184 | 3.237 | — |
| Synthetic warm | kujo-source | first | 8 | 0.698 | 0.644 | 0.684 | 0.639 | 0.688 | 1.812 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.601 | 0.587 | 0.634 | 0.601 | 0.622 | 1.024 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.519 | 2.469 | 2.515 | 2.441 | 2.708 | 7.815 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.009 | 7.900 | 7.956 | 7.895 | 8.873 | 18.977 | 11.419 |
| Synthetic warm | generated-30000 | extension | 1 | 7.387 | 7.382 | 7.460 | 7.303 | 7.970 | 17.311 | 16.865 |
| Synthetic warm | generated-30000 | regex | 1 | 7.329 | 7.277 | 7.408 | 7.280 | 8.791 | 17.816 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 36.010 | 35.460 | 35.426 | 35.581 | 37.460 | 60.129 | 38.410 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.303 | 14.298 | 14.224 | 14.343 | 15.287 | 23.661 | 16.108 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.991 | 6.821 | 6.934 | 6.869 | 8.053 | 14.238 | 14.182 |
| Synthetic warm | generated-30000 | first | 1 | 0.688 | 0.660 | 0.704 | 0.637 | 0.683 | 1.635 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.627 | 0.599 | 0.633 | 0.602 | 0.649 | 1.064 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.248 | 2.106 | 2.173 | 2.093 | 2.563 | 6.453 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.741 | 4.409 | 4.621 | 4.592 | 4.991 | 11.570 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.302 | 4.155 | 4.098 | 4.061 | 4.672 | 10.250 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.300 | 4.158 | 4.311 | 4.091 | 5.048 | 11.570 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 11.132 | 11.105 | 11.262 | 11.257 | 12.237 | 22.694 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.134 | 10.954 | 10.865 | 10.735 | 11.189 | 16.151 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.866 | 3.830 | 3.825 | 3.749 | 4.361 | 9.405 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.703 | 0.622 | 0.683 | 0.621 | 0.690 | 3.369 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.644 | 0.608 | 0.652 | 0.596 | 0.613 | 1.024 | — |
| Synthetic cold | kujo-source | default | 1 | 14.559 | 12.966 | 14.732 | 12.851 | 11.692 | 20.950 | — |
| Synthetic cold | kujo-source | all | 1 | 12.191 | 10.544 | 11.470 | 9.419 | 10.364 | 16.674 | 18.287 |
| Synthetic cold | kujo-source | extension | 1 | 11.953 | 10.650 | 12.157 | 10.802 | 10.654 | 18.005 | 19.430 |
| Synthetic cold | kujo-source | regex | 1 | 11.999 | 10.673 | 12.610 | 11.382 | 10.560 | 18.388 | — |
| Synthetic cold | kujo-source | metadata | 1 | 12.863 | 11.413 | 12.730 | 11.042 | 11.336 | 20.018 | 19.286 |
| Synthetic cold | kujo-source | sorted | 1 | 34.166 | 33.347 | 33.033 | 33.511 | 34.171 | 33.801 | 31.951 |
| Synthetic cold | kujo-source | traversal-only | 1 | 12.383 | 11.602 | 12.364 | 11.355 | 10.766 | 18.122 | 19.067 |
| Synthetic cold | kujo-source | first | 1 | 10.462 | 9.032 | 10.743 | 9.186 | 9.206 | 15.816 | — |
| Synthetic cold | kujo-source | startup | 1 | 8.004 | 7.528 | 8.010 | 7.199 | 9.793 | 13.846 | — |
| Synthetic cold | kujo-source | default | 8 | 16.423 | 14.657 | 16.124 | 14.857 | 13.533 | 26.406 | — |
| Synthetic cold | kujo-source | all | 8 | 11.663 | 10.189 | 11.918 | 9.920 | 11.112 | 19.596 | — |
| Synthetic cold | kujo-source | extension | 8 | 12.070 | 10.239 | 12.427 | 10.082 | 10.331 | 21.206 | — |
| Synthetic cold | kujo-source | regex | 8 | 12.019 | 10.300 | 12.607 | 11.159 | 10.190 | 20.761 | — |
| Synthetic cold | kujo-source | metadata | 8 | 12.085 | 10.362 | 12.054 | 10.223 | 10.946 | 20.408 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.124 | 33.689 | 33.436 | 33.022 | 33.917 | 33.156 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 11.860 | 10.534 | 12.449 | 10.471 | 10.428 | 18.575 | — |
| Synthetic cold | kujo-source | first | 8 | 10.554 | 9.551 | 10.428 | 9.252 | 9.089 | 16.673 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.816 | 7.079 | 7.636 | 7.234 | 8.012 | 13.335 | — |
| Synthetic cold | generated-30000 | default | 1 | 41.476 | 39.583 | 39.456 | 38.969 | 37.747 | 51.317 | — |
| Synthetic cold | generated-30000 | all | 1 | 76.772 | 75.994 | 79.513 | 75.174 | 76.727 | 92.398 | 86.926 |
| Synthetic cold | generated-30000 | extension | 1 | 75.784 | 74.928 | 75.838 | 74.298 | 75.791 | 91.355 | 93.413 |
| Synthetic cold | generated-30000 | regex | 1 | 75.840 | 75.247 | 77.220 | 75.101 | 76.707 | 92.148 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 149.140 | 148.292 | 149.561 | 147.966 | 152.403 | 185.735 | 159.384 |
| Synthetic cold | generated-30000 | sorted | 1 | 98.377 | 98.804 | 97.865 | 98.101 | 99.429 | 110.921 | 98.427 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 79.752 | 77.435 | 78.526 | 78.134 | 78.830 | 93.052 | 93.393 |
| Synthetic cold | generated-30000 | first | 1 | 10.442 | 9.026 | 11.109 | 8.885 | 9.180 | 16.094 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.825 | 7.281 | 7.837 | 7.301 | 8.309 | 13.356 | — |
| Synthetic cold | generated-30000 | default | 8 | 23.187 | 22.069 | 23.326 | 21.347 | 20.849 | 34.916 | — |
| Synthetic cold | generated-30000 | all | 8 | 21.235 | 20.266 | 22.051 | 20.553 | 20.256 | 31.811 | — |
| Synthetic cold | generated-30000 | extension | 8 | 21.924 | 21.238 | 21.946 | 20.140 | 19.527 | 31.855 | — |
| Synthetic cold | generated-30000 | regex | 8 | 22.256 | 20.563 | 22.902 | 20.816 | 20.135 | 32.971 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 48.193 | 46.502 | 48.057 | 47.407 | 48.274 | 67.112 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.453 | 41.759 | 41.716 | 41.859 | 44.240 | 49.773 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 21.002 | 19.724 | 21.660 | 19.899 | 19.533 | 28.961 | — |
| Synthetic cold | generated-30000 | first | 8 | 10.100 | 8.754 | 9.977 | 8.713 | 8.591 | 16.167 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.798 | 6.959 | 7.680 | 7.018 | 8.184 | 12.999 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.482 | 53.849 | 54.529 | 53.452 | 60.646 | 175.793 | — |
| Million entries warm | generated-1000000 | all | 1 | 238.760 | 237.028 | 237.389 | 238.484 | 267.878 | 529.344 | 337.060 |
| Million entries warm | generated-1000000 | extension | 1 | 225.512 | 226.201 | 227.467 | 225.774 | 242.782 | 485.386 | 530.335 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 214.287 | 213.554 | 219.504 | 214.311 | 245.886 | 397.767 | 442.595 |
| Million entries warm | generated-1000000 | default | 8 | 25.263 | 27.191 | 23.209 | 23.450 | 28.853 | 89.065 | — |
| Million entries warm | generated-1000000 | all | 8 | 224.480 | 222.464 | 104.096 | 102.591 | 118.005 | 220.067 | — |
| Million entries warm | generated-1000000 | extension | 8 | 92.425 | 92.063 | 92.816 | 93.258 | 103.436 | 190.320 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 87.972 | 86.786 | 88.072 | 88.322 | 103.611 | 164.468 | — |
| Production warm | linux-6.12 | default | 1 | 40.200 | 39.953 | 40.451 | 40.251 | 43.108 | 86.675 | — |
| Production warm | linux-6.12 | all | 1 | 35.767 | 36.019 | 36.040 | 35.945 | 39.950 | 78.595 | 56.714 |
| Production warm | linux-6.12 | extension | 1 | 33.895 | 33.959 | 33.977 | 34.225 | 36.376 | 59.402 | 72.624 |
| Production warm | linux-6.12 | regex | 1 | 34.119 | 34.108 | 34.086 | 34.413 | 39.795 | 61.756 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.540 | 117.127 | 117.258 | 117.609 | 123.875 | 226.190 | 138.675 |
| Production warm | linux-6.12 | sorted | 1 | 51.766 | 51.157 | 51.376 | 51.057 | 55.214 | 92.580 | 69.529 |
| Production warm | linux-6.12 | traversal-only | 1 | 32.883 | 32.671 | 33.054 | 33.710 | 37.128 | 57.132 | 64.925 |
| Production warm | linux-6.12 | first | 1 | 0.682 | 0.660 | 0.699 | 0.675 | 0.703 | 1.498 | — |
| Production warm | linux-6.12 | startup | 1 | 0.618 | 0.598 | 0.627 | 0.591 | 0.658 | 1.019 | — |
| Production warm | linux-6.12 | default | 8 | 15.664 | 15.426 | 15.497 | 15.378 | 17.629 | 34.603 | — |
| Production warm | linux-6.12 | all | 8 | 13.700 | 14.188 | 13.833 | 13.775 | 16.039 | 28.965 | — |
| Production warm | linux-6.12 | extension | 8 | 12.343 | 12.187 | 12.493 | 12.459 | 14.327 | 26.209 | — |
| Production warm | linux-6.12 | regex | 8 | 12.226 | 12.194 | 12.528 | 12.222 | 15.007 | 27.059 | — |
| Production warm | linux-6.12 | metadata | 8 | 35.832 | 35.833 | 36.122 | 35.802 | 39.922 | 70.942 | — |
| Production warm | linux-6.12 | sorted | 8 | 31.122 | 30.694 | 31.716 | 31.553 | 34.153 | 43.430 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 13.648 | 13.731 | 13.545 | 13.400 | 17.003 | 26.138 | — |
| Production warm | linux-6.12 | first | 8 | 0.762 | 0.707 | 0.723 | 0.767 | 0.850 | 2.560 | — |
| Production warm | linux-6.12 | startup | 8 | 0.639 | 0.619 | 0.636 | 0.621 | 0.650 | 1.035 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 30.286 | 30.058 | 29.668 | 29.262 | 30.821 | 55.301 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 20.719 | 20.049 | 20.052 | 19.674 | 20.915 | 39.022 | 33.900 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 19.262 | 18.463 | 19.108 | 18.742 | 19.227 | 30.342 | 40.519 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 18.053 | 17.972 | 18.298 | 18.067 | 20.156 | 30.417 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 47.000 | 51.536 | 61.979 | 54.441 | 51.736 | 89.866 | 65.187 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 28.764 | 28.908 | 28.592 | 28.799 | 30.192 | 47.045 | 40.944 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 18.887 | 18.884 | 19.202 | 19.144 | 20.648 | 30.430 | 38.542 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.666 | 0.664 | 0.690 | 0.663 | 0.682 | 1.513 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.619 | 0.606 | 0.633 | 0.590 | 0.626 | 1.002 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.347 | 13.205 | 13.144 | 13.659 | 13.573 | 26.231 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.908 | 8.727 | 8.861 | 8.991 | 9.823 | 16.690 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.041 | 7.846 | 7.776 | 7.765 | 8.619 | 15.800 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.982 | 7.728 | 7.875 | 7.736 | 8.962 | 15.263 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 14.710 | 15.057 | 14.877 | 14.850 | 16.291 | 29.877 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.545 | 14.613 | 15.139 | 14.834 | 16.021 | 22.377 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.699 | 7.816 | 7.832 | 7.671 | 8.844 | 14.630 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.674 | 0.683 | 0.679 | 0.632 | 0.696 | 2.640 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.629 | 0.597 | 0.629 | 0.616 | 0.634 | 1.033 | — |
| Production cold | linux-6.12 | default | 1 | 612.164 | 617.050 | 616.358 | 613.432 | 617.542 | 728.306 | — |
| Production cold | linux-6.12 | all | 1 | 615.467 | 610.493 | 608.056 | 608.887 | 602.311 | 675.936 | 634.110 |
| Production cold | linux-6.12 | extension | 1 | 612.952 | 615.562 | 619.492 | 613.667 | 612.710 | 676.382 | 658.934 |
| Production cold | linux-6.12 | regex | 1 | 607.065 | 610.202 | 617.066 | 615.841 | 622.655 | 676.278 | — |
| Production cold | linux-6.12 | metadata | 1 | 783.921 | 782.384 | 787.961 | 793.236 | 786.397 | 963.440 | 816.004 |
| Production cold | linux-6.12 | sorted | 1 | 650.054 | 647.136 | 655.956 | 643.496 | 648.472 | 711.753 | 660.900 |
| Production cold | linux-6.12 | traversal-only | 1 | 666.218 | 629.698 | 617.834 | 646.821 | 640.226 | 685.931 | 669.073 |
| Production cold | linux-6.12 | first | 1 | 10.513 | 9.260 | 10.872 | 9.135 | 9.391 | 15.618 | — |
| Production cold | linux-6.12 | startup | 1 | 7.947 | 7.235 | 7.868 | 6.974 | 8.777 | 13.642 | — |
| Production cold | linux-6.12 | default | 8 | 93.687 | 92.378 | 93.711 | 91.543 | 94.784 | 120.477 | — |
| Production cold | linux-6.12 | all | 8 | 91.190 | 90.836 | 92.272 | 90.003 | 91.736 | 107.713 | — |
| Production cold | linux-6.12 | extension | 8 | 92.695 | 91.135 | 92.713 | 91.030 | 92.351 | 106.863 | — |
| Production cold | linux-6.12 | regex | 8 | 91.994 | 91.311 | 93.495 | 91.803 | 92.340 | 107.675 | — |
| Production cold | linux-6.12 | metadata | 8 | 151.916 | 149.099 | 151.660 | 150.288 | 153.732 | 197.946 | — |
| Production cold | linux-6.12 | sorted | 8 | 121.094 | 120.325 | 120.160 | 119.689 | 122.580 | 138.981 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 95.738 | 95.160 | 93.706 | 92.991 | 95.084 | 109.220 | — |
| Production cold | linux-6.12 | first | 8 | 10.516 | 9.348 | 10.523 | 8.973 | 9.234 | 16.980 | — |
| Production cold | linux-6.12 | startup | 8 | 7.878 | 7.157 | 7.896 | 7.131 | 8.470 | 13.533 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 580.075 | 577.508 | 594.038 | 566.764 | 566.332 | 590.137 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 555.654 | 547.456 | 562.132 | 553.382 | 552.301 | 563.555 | 581.596 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 602.500 | 569.979 | 579.906 | 586.845 | 605.108 | 587.160 | 610.399 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 569.315 | 581.484 | 609.312 | 599.478 | 590.724 | 595.094 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 665.531 | 659.978 | 638.351 | 634.968 | 645.654 | 694.975 | 673.971 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 601.639 | 572.854 | 605.865 | 606.005 | 584.679 | 574.256 | 593.859 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 572.097 | 546.592 | 565.642 | 556.158 | 567.650 | 573.798 | 587.554 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 10.625 | 9.375 | 10.703 | 9.291 | 9.490 | 16.061 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 8.301 | 7.782 | 8.140 | 7.768 | 8.765 | 13.979 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 87.831 | 86.059 | 88.429 | 86.299 | 84.465 | 103.079 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 79.166 | 78.000 | 80.198 | 78.118 | 78.175 | 90.813 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 78.805 | 76.832 | 78.422 | 77.029 | 79.462 | 89.889 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 78.358 | 77.363 | 78.911 | 77.652 | 77.804 | 89.623 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 91.781 | 91.780 | 91.674 | 90.537 | 91.484 | 115.042 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 96.636 | 95.466 | 97.507 | 95.971 | 95.938 | 108.354 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 81.170 | 79.643 | 81.812 | 79.177 | 80.896 | 90.766 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 10.297 | 9.241 | 10.572 | 9.252 | 9.346 | 16.700 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 8.150 | 7.484 | 8.133 | 7.488 | 8.701 | 13.631 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.155 | 11.188 | 11.229 | 11.104 | 12.799 | 24.990 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.826 | 10.669 | 10.715 | 10.574 | 11.859 | 23.911 | 21.310 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.880 | 10.799 | 10.903 | 10.713 | 12.105 | 24.968 | 24.453 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.354 | 10.273 | 10.390 | 10.273 | 11.697 | 18.020 | 22.882 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.667 | 6.620 | 6.665 | 6.559 | 9.533 | 13.381 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.494 | 6.318 | 6.477 | 6.349 | 9.012 | 12.580 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.321 | 6.479 | 6.578 | 6.396 | 8.977 | 13.554 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.947 | 5.838 | 5.914 | 5.952 | 8.914 | 11.659 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 392.274 | 396.886 | 393.959 | 389.366 | 393.457 | 418.708 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 424.148 | 430.314 | 435.066 | 440.864 | 424.401 | 445.490 | 462.475 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 419.307 | 414.952 | 425.988 | 434.975 | 417.262 | 435.855 | 449.922 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 390.762 | 404.584 | 404.651 | 403.053 | 407.403 | 421.381 | 425.241 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 65.782 | 64.425 | 66.131 | 64.096 | 70.797 | 82.385 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 64.589 | 63.240 | 65.198 | 63.401 | 68.278 | 76.604 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 66.890 | 65.848 | 65.988 | 64.926 | 69.593 | 79.869 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 64.030 | 62.939 | 64.845 | 63.114 | 67.599 | 75.521 | — |
