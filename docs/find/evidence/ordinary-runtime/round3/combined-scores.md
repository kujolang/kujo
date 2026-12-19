| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 26/36 | 35/36 | 27/36 | 33/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 34/36 | 35/36 |
| Production cold | 29/36 | 35/36 | 31/36 | 33/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 8/8 | 8/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.977 | 0.955 | 0.951 | 0.950 | 0.974 | 3.245 | — |
| Synthetic warm | kujo-source | all | 1 | 0.745 | 0.752 | 0.743 | 0.698 | 0.783 | 1.823 | 0.884 |
| Synthetic warm | kujo-source | extension | 1 | 0.735 | 0.731 | 0.732 | 0.727 | 0.774 | 1.980 | 0.928 |
| Synthetic warm | kujo-source | regex | 1 | 0.693 | 0.665 | 0.707 | 0.644 | 0.808 | 1.782 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.788 | 0.794 | 0.820 | 0.773 | 0.898 | 2.124 | 0.938 |
| Synthetic warm | kujo-source | sorted | 1 | 1.851 | 1.854 | 1.838 | 1.847 | 1.889 | 2.833 | 1.874 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.707 | 0.660 | 0.698 | 0.679 | 0.814 | 1.612 | 0.844 |
| Synthetic warm | kujo-source | first | 1 | 0.627 | 0.594 | 0.608 | 0.608 | 0.640 | 1.395 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.613 | 0.599 | 0.577 | 0.585 | 0.616 | 0.966 | — |
| Synthetic warm | kujo-source | default | 8 | 0.964 | 0.954 | 0.977 | 0.943 | 1.392 | 5.475 | — |
| Synthetic warm | kujo-source | all | 8 | 0.785 | 0.730 | 0.752 | 0.714 | 1.142 | 4.156 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.754 | 0.752 | 0.787 | 0.715 | 1.162 | 3.335 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.701 | 0.698 | 0.723 | 0.657 | 1.122 | 4.061 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.847 | 0.803 | 0.836 | 0.804 | 1.190 | 3.574 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.917 | 1.925 | 1.882 | 1.909 | 2.307 | 5.226 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.734 | 0.723 | 0.715 | 0.675 | 1.146 | 3.047 | — |
| Synthetic warm | kujo-source | first | 8 | 0.645 | 0.604 | 0.631 | 0.608 | 0.681 | 2.825 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.633 | 0.589 | 0.600 | 0.581 | 0.640 | 0.976 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.464 | 2.420 | 2.454 | 2.383 | 2.671 | 7.649 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.662 | 7.615 | 7.571 | 7.646 | 8.440 | 18.371 | 10.985 |
| Synthetic warm | generated-30000 | extension | 1 | 7.062 | 7.062 | 7.241 | 7.124 | 7.782 | 17.011 | 16.810 |
| Synthetic warm | generated-30000 | regex | 1 | 7.143 | 7.126 | 7.177 | 7.192 | 8.685 | 17.560 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 35.969 | 35.632 | 35.489 | 36.043 | 37.649 | 60.926 | 38.768 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.590 | 13.792 | 13.648 | 13.574 | 14.728 | 23.192 | 15.730 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.752 | 6.681 | 6.925 | 7.029 | 8.009 | 14.049 | 14.415 |
| Synthetic warm | generated-30000 | first | 1 | 0.601 | 0.616 | 0.628 | 0.589 | 0.688 | 1.524 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.629 | 0.607 | 0.638 | 0.598 | 0.666 | 1.053 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.140 | 2.079 | 2.022 | 2.060 | 2.125 | 6.512 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.518 | 4.369 | 4.318 | 4.298 | 4.952 | 11.195 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.012 | 3.901 | 4.061 | 4.016 | 4.542 | 10.444 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.026 | 3.984 | 3.894 | 3.948 | 4.858 | 10.695 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.518 | 8.652 | 8.586 | 8.795 | 9.778 | 21.020 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.346 | 10.512 | 10.870 | 10.496 | 11.390 | 16.548 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.895 | 3.704 | 3.694 | 3.839 | 4.243 | 9.154 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.631 | 0.639 | 0.612 | 0.590 | 0.685 | 2.909 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.583 | 0.592 | 0.588 | 0.588 | 0.612 | 0.994 | — |
| Synthetic cold | kujo-source | default | 1 | 11.405 | 10.429 | 11.619 | 11.213 | 11.468 | 20.098 | — |
| Synthetic cold | kujo-source | all | 1 | 8.108 | 7.346 | 8.879 | 7.441 | 9.849 | 14.928 | 15.093 |
| Synthetic cold | kujo-source | extension | 1 | 10.147 | 8.503 | 9.645 | 8.667 | 10.048 | 16.918 | 19.300 |
| Synthetic cold | kujo-source | regex | 1 | 9.741 | 8.497 | 9.322 | 8.669 | 10.290 | 16.453 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.010 | 8.944 | 10.396 | 9.725 | 10.342 | 17.614 | 19.036 |
| Synthetic cold | kujo-source | sorted | 1 | 33.010 | 33.101 | 33.111 | 33.255 | 33.215 | 32.725 | 31.934 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.301 | 9.521 | 10.031 | 8.693 | 10.120 | 15.967 | 19.389 |
| Synthetic cold | kujo-source | first | 1 | 7.565 | 6.864 | 7.406 | 7.022 | 8.236 | 13.920 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.794 | 6.283 | 6.697 | 6.524 | 7.743 | 12.127 | — |
| Synthetic cold | kujo-source | default | 8 | 13.073 | 11.855 | 13.038 | 12.293 | 12.727 | 23.727 | — |
| Synthetic cold | kujo-source | all | 8 | 9.071 | 8.645 | 9.136 | 8.298 | 9.346 | 17.722 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.540 | 8.724 | 9.387 | 8.498 | 9.438 | 17.408 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.227 | 8.497 | 9.167 | 8.427 | 9.844 | 18.172 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.323 | 8.761 | 9.597 | 8.922 | 9.925 | 18.796 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.213 | 33.061 | 33.424 | 32.916 | 32.666 | 32.925 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.200 | 9.065 | 10.275 | 8.786 | 9.404 | 16.892 | — |
| Synthetic cold | kujo-source | first | 8 | 7.833 | 7.159 | 7.552 | 7.056 | 8.380 | 15.210 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.880 | 6.388 | 6.735 | 6.681 | 7.722 | 12.200 | — |
| Synthetic cold | generated-30000 | default | 1 | 32.849 | 31.873 | 32.791 | 31.918 | 32.645 | 45.057 | — |
| Synthetic cold | generated-30000 | all | 1 | 57.661 | 56.701 | 57.547 | 56.585 | 58.619 | 74.040 | 69.542 |
| Synthetic cold | generated-30000 | extension | 1 | 57.047 | 57.645 | 57.787 | 56.036 | 59.032 | 72.287 | 76.212 |
| Synthetic cold | generated-30000 | regex | 1 | 57.110 | 56.783 | 57.990 | 56.412 | 59.068 | 73.393 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 132.948 | 132.072 | 133.807 | 134.025 | 137.418 | 174.414 | 146.260 |
| Synthetic cold | generated-30000 | sorted | 1 | 85.385 | 83.666 | 83.289 | 85.692 | 85.439 | 93.588 | 82.461 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 59.639 | 58.561 | 59.488 | 58.575 | 60.495 | 71.287 | 78.447 |
| Synthetic cold | generated-30000 | first | 1 | 7.370 | 6.990 | 7.438 | 6.794 | 8.241 | 14.438 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.032 | 6.274 | 6.506 | 6.506 | 7.714 | 12.237 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.160 | 17.623 | 18.411 | 17.607 | 17.837 | 28.607 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.829 | 17.071 | 17.755 | 17.360 | 18.347 | 29.299 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.682 | 17.449 | 18.625 | 17.498 | 18.532 | 30.200 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.101 | 17.761 | 18.218 | 17.104 | 18.637 | 31.691 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 45.931 | 45.109 | 45.590 | 44.660 | 47.380 | 65.649 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.744 | 41.946 | 42.522 | 41.752 | 44.296 | 49.096 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 18.176 | 17.276 | 18.214 | 17.146 | 17.583 | 27.635 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.463 | 7.026 | 7.647 | 7.090 | 8.098 | 15.371 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.856 | 7.092 | 6.922 | 7.218 | 7.851 | 12.647 | — |
| Million entries warm | generated-1000000 | default | 1 | 54.030 | 53.946 | 54.019 | 53.945 | 60.943 | 173.248 | — |
| Million entries warm | generated-1000000 | all | 1 | 238.969 | 238.701 | 237.376 | 238.855 | 267.018 | 533.961 | 337.178 |
| Million entries warm | generated-1000000 | extension | 1 | 221.273 | 222.322 | 225.033 | 227.006 | 242.696 | 484.318 | 527.277 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 208.735 | 210.511 | 213.252 | 213.428 | 246.653 | 398.167 | 442.157 |
| Million entries warm | generated-1000000 | default | 8 | 23.343 | 23.438 | 23.381 | 23.206 | 26.977 | 78.612 | — |
| Million entries warm | generated-1000000 | all | 8 | 223.055 | 197.150 | 102.412 | 103.165 | 116.597 | 203.101 | — |
| Million entries warm | generated-1000000 | extension | 8 | 90.545 | 90.344 | 92.179 | 91.868 | 102.540 | 191.761 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 85.674 | 86.912 | 86.771 | 87.121 | 103.015 | 161.160 | — |
| Production warm | linux-6.12 | default | 1 | 40.135 | 40.018 | 40.172 | 40.216 | 43.257 | 86.626 | — |
| Production warm | linux-6.12 | all | 1 | 35.608 | 34.938 | 34.309 | 34.091 | 38.749 | 77.587 | 54.767 |
| Production warm | linux-6.12 | extension | 1 | 33.502 | 34.132 | 34.395 | 34.293 | 36.517 | 59.394 | 72.568 |
| Production warm | linux-6.12 | regex | 1 | 34.408 | 34.373 | 34.204 | 34.113 | 39.852 | 62.418 | — |
| Production warm | linux-6.12 | metadata | 1 | 116.243 | 115.916 | 115.399 | 115.968 | 122.778 | 222.006 | 136.041 |
| Production warm | linux-6.12 | sorted | 1 | 50.440 | 50.987 | 50.629 | 51.198 | 55.534 | 95.739 | 69.003 |
| Production warm | linux-6.12 | traversal-only | 1 | 33.960 | 33.913 | 33.688 | 33.892 | 38.227 | 58.861 | 66.064 |
| Production warm | linux-6.12 | first | 1 | 0.633 | 0.641 | 0.628 | 0.613 | 0.706 | 1.507 | — |
| Production warm | linux-6.12 | startup | 1 | 0.601 | 0.609 | 0.605 | 0.599 | 0.634 | 1.029 | — |
| Production warm | linux-6.12 | default | 8 | 16.279 | 16.389 | 15.994 | 15.822 | 18.415 | 35.231 | — |
| Production warm | linux-6.12 | all | 8 | 14.049 | 14.279 | 13.664 | 13.711 | 15.783 | 29.189 | — |
| Production warm | linux-6.12 | extension | 8 | 12.310 | 12.182 | 12.560 | 12.755 | 14.711 | 26.827 | — |
| Production warm | linux-6.12 | regex | 8 | 12.162 | 12.288 | 12.553 | 12.570 | 15.980 | 26.892 | — |
| Production warm | linux-6.12 | metadata | 8 | 36.450 | 36.460 | 36.257 | 35.569 | 40.484 | 71.441 | — |
| Production warm | linux-6.12 | sorted | 8 | 31.100 | 31.033 | 31.006 | 30.247 | 33.467 | 43.824 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.542 | 11.758 | 11.565 | 11.724 | 14.029 | 23.878 | — |
| Production warm | linux-6.12 | first | 8 | 0.622 | 0.602 | 0.626 | 0.585 | 0.657 | 1.758 | — |
| Production warm | linux-6.12 | startup | 8 | 0.598 | 0.594 | 0.612 | 0.585 | 0.614 | 1.003 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 23.429 | 23.595 | 23.975 | 23.756 | 27.951 | 51.868 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 25.655 | 23.970 | 25.897 | 30.165 | 24.569 | 47.406 | 44.783 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 21.225 | 21.471 | 21.064 | 21.287 | 22.547 | 33.908 | 43.755 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 18.235 | 18.227 | 18.262 | 18.260 | 20.562 | 31.159 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 44.226 | 44.771 | 45.035 | 45.016 | 47.489 | 86.078 | 59.002 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 27.520 | 27.479 | 28.284 | 27.700 | 27.981 | 46.028 | 40.094 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 20.987 | 20.690 | 20.867 | 20.891 | 22.379 | 31.774 | 39.955 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.666 | 0.654 | 0.662 | 0.656 | 0.746 | 1.647 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.632 | 0.623 | 0.644 | 0.642 | 0.711 | 1.131 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 11.810 | 11.708 | 11.833 | 11.914 | 13.612 | 26.296 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.754 | 8.654 | 8.580 | 8.531 | 9.979 | 16.121 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.463 | 7.531 | 7.643 | 7.544 | 8.677 | 15.549 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.594 | 7.592 | 7.602 | 7.591 | 8.884 | 16.179 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.600 | 13.687 | 13.516 | 14.089 | 14.781 | 29.841 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.809 | 14.778 | 14.835 | 14.786 | 16.753 | 22.772 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.505 | 7.588 | 7.594 | 7.518 | 8.710 | 14.774 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.642 | 0.620 | 0.642 | 0.608 | 0.705 | 2.699 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.611 | 0.589 | 0.626 | 0.600 | 0.642 | 0.990 | — |
| Production cold | linux-6.12 | default | 1 | 490.440 | 508.857 | 518.126 | 503.075 | 512.149 | 601.615 | — |
| Production cold | linux-6.12 | all | 1 | 487.966 | 482.731 | 486.912 | 482.931 | 497.441 | 541.183 | 511.524 |
| Production cold | linux-6.12 | extension | 1 | 488.646 | 478.549 | 478.161 | 483.105 | 478.784 | 512.633 | 526.545 |
| Production cold | linux-6.12 | regex | 1 | 516.647 | 476.104 | 474.646 | 479.233 | 487.801 | 523.628 | — |
| Production cold | linux-6.12 | metadata | 1 | 664.999 | 661.503 | 660.499 | 663.724 | 669.304 | 810.260 | 693.654 |
| Production cold | linux-6.12 | sorted | 1 | 543.592 | 552.058 | 560.935 | 555.714 | 571.557 | 586.132 | 571.085 |
| Production cold | linux-6.12 | traversal-only | 1 | 488.348 | 482.953 | 486.320 | 487.654 | 500.083 | 524.870 | 535.969 |
| Production cold | linux-6.12 | first | 1 | 7.613 | 6.775 | 7.399 | 6.734 | 8.144 | 14.130 | — |
| Production cold | linux-6.12 | startup | 1 | 6.568 | 6.259 | 6.358 | 6.182 | 7.652 | 11.909 | — |
| Production cold | linux-6.12 | default | 8 | 86.133 | 85.567 | 86.015 | 85.791 | 88.372 | 113.546 | — |
| Production cold | linux-6.12 | all | 8 | 86.502 | 86.282 | 88.152 | 86.194 | 87.737 | 104.076 | — |
| Production cold | linux-6.12 | extension | 8 | 87.002 | 85.416 | 85.417 | 85.196 | 87.017 | 102.186 | — |
| Production cold | linux-6.12 | regex | 8 | 85.900 | 85.189 | 85.010 | 84.589 | 88.013 | 102.315 | — |
| Production cold | linux-6.12 | metadata | 8 | 143.268 | 141.823 | 141.570 | 142.311 | 146.142 | 195.068 | — |
| Production cold | linux-6.12 | sorted | 8 | 109.264 | 108.697 | 109.808 | 108.293 | 112.823 | 127.835 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 85.600 | 84.362 | 85.018 | 83.546 | 84.597 | 97.709 | — |
| Production cold | linux-6.12 | first | 8 | 7.204 | 6.684 | 7.369 | 6.980 | 8.041 | 14.620 | — |
| Production cold | linux-6.12 | startup | 8 | 6.505 | 6.204 | 6.556 | 6.372 | 7.685 | 12.121 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 402.505 | 401.042 | 408.901 | 407.068 | 413.754 | 443.650 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 388.405 | 386.969 | 388.881 | 386.885 | 392.137 | 416.341 | 419.789 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 393.470 | 398.162 | 388.490 | 387.634 | 388.577 | 406.227 | 421.253 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 413.467 | 404.207 | 406.087 | 405.490 | 412.087 | 429.348 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 437.078 | 436.266 | 435.874 | 431.189 | 436.960 | 497.827 | 462.643 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 404.796 | 402.062 | 404.863 | 400.425 | 410.383 | 430.345 | 429.564 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 385.675 | 381.800 | 390.964 | 389.760 | 385.737 | 403.409 | 417.626 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.565 | 7.059 | 7.665 | 7.114 | 8.526 | 14.030 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.045 | 6.671 | 6.913 | 6.808 | 7.985 | 12.406 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 81.396 | 79.762 | 80.828 | 80.541 | 80.210 | 95.104 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 70.885 | 70.066 | 70.949 | 69.794 | 72.198 | 81.410 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 69.606 | 69.230 | 68.994 | 68.535 | 70.406 | 79.997 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 68.252 | 67.752 | 68.968 | 68.673 | 70.828 | 80.538 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 83.732 | 83.617 | 84.036 | 82.944 | 85.542 | 106.818 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 89.732 | 90.063 | 88.498 | 88.272 | 91.013 | 102.711 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 73.135 | 72.058 | 72.797 | 72.855 | 73.594 | 84.405 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.581 | 7.148 | 7.548 | 7.226 | 8.390 | 15.008 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.044 | 6.534 | 6.826 | 6.578 | 7.891 | 12.475 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 12.329 | 12.521 | 12.531 | 12.305 | 14.715 | 27.794 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 13.669 | 13.772 | 14.168 | 13.921 | 15.138 | 27.596 | 24.648 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 14.563 | 14.651 | 14.579 | 14.737 | 15.904 | 30.254 | 28.441 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 12.894 | 11.486 | 12.872 | 12.198 | 14.595 | 20.646 | 25.702 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.728 | 6.780 | 6.786 | 6.773 | 9.925 | 13.824 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.580 | 6.374 | 6.613 | 6.560 | 9.224 | 12.848 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.426 | 6.375 | 6.363 | 6.393 | 8.906 | 12.942 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.678 | 5.815 | 5.918 | 5.714 | 8.682 | 11.444 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 383.689 | 382.184 | 382.476 | 379.462 | 393.633 | 408.508 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 385.592 | 384.794 | 386.237 | 385.102 | 390.538 | 405.388 | 400.975 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 401.641 | 403.503 | 393.838 | 405.841 | 405.722 | 420.913 | 422.267 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 393.232 | 387.673 | 391.390 | 398.103 | 395.432 | 400.283 | 421.725 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 60.552 | 60.565 | 61.323 | 60.530 | 67.087 | 77.941 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 58.960 | 58.162 | 59.206 | 58.545 | 64.322 | 71.829 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 59.653 | 58.737 | 59.915 | 58.677 | 64.119 | 73.935 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 60.074 | 58.803 | 59.831 | 58.718 | 64.109 | 70.826 | — |
