| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 34/36 | 36/36 |
| Synthetic cold | 29/36 | 34/36 | 30/36 | 33/36 |
| Million entries warm | 8/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 34/36 | 35/36 |
| Production cold | 30/36 | 33/36 | 29/36 | 32/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 5/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.013 | 1.016 | 0.988 | 0.964 | 1.036 | 3.372 | — |
| Synthetic warm | kujo-source | all | 1 | 0.722 | 0.725 | 0.749 | 0.696 | 0.792 | 1.811 | 0.874 |
| Synthetic warm | kujo-source | extension | 1 | 0.784 | 0.728 | 0.763 | 0.727 | 0.823 | 2.022 | 0.944 |
| Synthetic warm | kujo-source | regex | 1 | 0.725 | 0.678 | 0.692 | 0.690 | 0.809 | 1.820 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.841 | 0.814 | 0.811 | 0.808 | 0.895 | 2.198 | 0.961 |
| Synthetic warm | kujo-source | sorted | 1 | 1.908 | 1.927 | 1.874 | 1.888 | 1.930 | 2.993 | 1.936 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.721 | 0.711 | 0.695 | 0.696 | 0.852 | 1.642 | 0.865 |
| Synthetic warm | kujo-source | first | 1 | 0.608 | 0.623 | 0.639 | 0.608 | 0.688 | 1.481 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.645 | 0.591 | 0.642 | 0.599 | 0.629 | 0.995 | — |
| Synthetic warm | kujo-source | default | 8 | 1.024 | 0.966 | 1.011 | 0.982 | 1.309 | 4.726 | — |
| Synthetic warm | kujo-source | all | 8 | 0.798 | 0.757 | 0.751 | 0.711 | 1.192 | 3.307 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.762 | 0.757 | 0.779 | 0.749 | 1.170 | 4.517 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.725 | 0.697 | 0.729 | 0.689 | 1.220 | 4.163 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.853 | 0.810 | 0.863 | 0.822 | 1.241 | 4.495 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.904 | 1.897 | 1.907 | 1.879 | 2.213 | 4.405 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.746 | 0.695 | 0.741 | 0.691 | 1.244 | 3.025 | — |
| Synthetic warm | kujo-source | first | 8 | 0.650 | 0.636 | 0.638 | 0.622 | 0.689 | 2.843 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.614 | 0.606 | 0.605 | 0.623 | 0.638 | 1.034 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.517 | 2.457 | 2.471 | 2.443 | 2.704 | 7.798 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.717 | 7.766 | 7.723 | 7.589 | 8.691 | 18.714 | 11.141 |
| Synthetic warm | generated-30000 | extension | 1 | 7.274 | 7.162 | 7.253 | 7.117 | 7.857 | 17.076 | 16.774 |
| Synthetic warm | generated-30000 | regex | 1 | 7.393 | 7.219 | 7.292 | 7.168 | 8.785 | 17.947 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 36.376 | 36.431 | 36.835 | 36.479 | 38.671 | 61.758 | 39.803 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.101 | 14.199 | 14.209 | 13.984 | 14.860 | 23.653 | 16.047 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.892 | 6.816 | 6.837 | 6.763 | 8.025 | 14.175 | 14.064 |
| Synthetic warm | generated-30000 | first | 1 | 0.620 | 0.606 | 0.624 | 0.605 | 0.653 | 1.607 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.601 | 0.608 | 0.600 | 0.584 | 0.631 | 1.032 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.213 | 2.304 | 2.171 | 2.196 | 2.456 | 7.454 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.443 | 4.331 | 4.426 | 4.434 | 4.992 | 10.713 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.031 | 4.132 | 4.074 | 4.052 | 4.528 | 10.945 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.056 | 4.076 | 4.083 | 4.157 | 4.851 | 10.563 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 10.035 | 10.287 | 10.127 | 10.566 | 11.110 | 22.045 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.840 | 10.533 | 10.509 | 10.550 | 10.863 | 16.086 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.731 | 3.719 | 3.649 | 3.630 | 4.390 | 8.267 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.673 | 0.634 | 0.646 | 0.595 | 0.711 | 3.356 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.606 | 0.601 | 0.640 | 0.589 | 0.634 | 1.023 | — |
| Synthetic cold | kujo-source | default | 1 | 11.134 | 10.225 | 10.904 | 10.387 | 10.955 | 19.156 | — |
| Synthetic cold | kujo-source | all | 1 | 8.941 | 8.198 | 8.505 | 7.242 | 9.628 | 15.185 | 17.877 |
| Synthetic cold | kujo-source | extension | 1 | 9.318 | 8.439 | 9.017 | 8.652 | 9.719 | 16.044 | 18.802 |
| Synthetic cold | kujo-source | regex | 1 | 8.837 | 8.127 | 8.820 | 8.310 | 9.583 | 15.707 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.328 | 8.696 | 9.137 | 8.873 | 9.649 | 16.676 | 18.041 |
| Synthetic cold | kujo-source | sorted | 1 | 31.896 | 32.046 | 31.786 | 31.948 | 32.025 | 31.746 | 30.381 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.436 | 8.762 | 9.260 | 8.803 | 9.558 | 15.088 | 17.564 |
| Synthetic cold | kujo-source | first | 1 | 7.362 | 6.702 | 7.470 | 6.860 | 7.996 | 13.164 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.523 | 6.337 | 6.831 | 6.538 | 7.552 | 11.767 | — |
| Synthetic cold | kujo-source | default | 8 | 12.000 | 11.495 | 11.912 | 11.648 | 11.555 | 21.622 | — |
| Synthetic cold | kujo-source | all | 8 | 8.441 | 7.844 | 8.485 | 8.055 | 8.786 | 16.174 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.645 | 7.839 | 8.609 | 8.123 | 8.726 | 17.510 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.367 | 7.873 | 8.390 | 7.845 | 8.801 | 16.786 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.938 | 8.091 | 8.900 | 8.264 | 9.050 | 17.126 | — |
| Synthetic cold | kujo-source | sorted | 8 | 30.750 | 32.044 | 32.070 | 31.931 | 31.989 | 31.956 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.071 | 8.276 | 8.817 | 8.379 | 8.804 | 15.627 | — |
| Synthetic cold | kujo-source | first | 8 | 7.458 | 6.611 | 7.413 | 6.853 | 7.929 | 14.271 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.641 | 6.334 | 6.723 | 6.432 | 7.505 | 11.712 | — |
| Synthetic cold | generated-30000 | default | 1 | 30.214 | 29.240 | 30.709 | 30.070 | 29.932 | 41.083 | — |
| Synthetic cold | generated-30000 | all | 1 | 54.672 | 53.718 | 53.988 | 53.631 | 55.555 | 68.501 | 68.052 |
| Synthetic cold | generated-30000 | extension | 1 | 54.579 | 53.668 | 55.128 | 53.322 | 55.548 | 69.009 | 75.469 |
| Synthetic cold | generated-30000 | regex | 1 | 54.709 | 53.417 | 54.251 | 54.743 | 55.659 | 69.605 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 119.552 | 116.054 | 119.977 | 118.467 | 121.378 | 153.367 | 132.920 |
| Synthetic cold | generated-30000 | sorted | 1 | 77.370 | 77.435 | 77.930 | 75.467 | 77.804 | 85.826 | 76.719 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 54.448 | 53.259 | 54.695 | 54.113 | 55.660 | 64.390 | 72.813 |
| Synthetic cold | generated-30000 | first | 1 | 7.124 | 6.494 | 7.110 | 6.540 | 7.799 | 13.746 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.216 | 6.054 | 6.580 | 6.165 | 7.327 | 11.538 | — |
| Synthetic cold | generated-30000 | default | 8 | 17.203 | 16.145 | 17.494 | 16.864 | 16.702 | 25.939 | — |
| Synthetic cold | generated-30000 | all | 8 | 16.844 | 16.301 | 16.590 | 16.793 | 17.041 | 28.027 | — |
| Synthetic cold | generated-30000 | extension | 8 | 16.972 | 16.060 | 16.594 | 16.334 | 16.694 | 28.601 | — |
| Synthetic cold | generated-30000 | regex | 8 | 16.532 | 15.932 | 16.395 | 16.118 | 17.160 | 27.747 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 41.674 | 41.233 | 41.207 | 41.016 | 42.916 | 60.162 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.814 | 40.037 | 39.712 | 39.951 | 41.508 | 46.408 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 16.920 | 16.304 | 16.625 | 16.398 | 16.660 | 26.203 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.092 | 6.434 | 7.106 | 6.460 | 7.690 | 14.318 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.301 | 6.039 | 6.494 | 6.222 | 7.360 | 11.746 | — |
| Million entries warm | generated-1000000 | default | 1 | 49.849 | 49.943 | 50.014 | 50.878 | 56.522 | 172.087 | — |
| Million entries warm | generated-1000000 | all | 1 | 235.576 | 236.231 | 230.203 | 230.512 | 259.692 | 532.184 | 332.063 |
| Million entries warm | generated-1000000 | extension | 1 | 214.933 | 214.040 | 218.185 | 217.343 | 229.638 | 473.624 | 516.666 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 215.349 | 213.971 | 212.982 | 213.023 | 245.983 | 399.029 | 438.315 |
| Million entries warm | generated-1000000 | default | 8 | 22.812 | 22.583 | 22.545 | 22.670 | 26.375 | 77.012 | — |
| Million entries warm | generated-1000000 | all | 8 | 221.262 | 222.146 | 220.010 | 221.265 | 221.944 | 220.618 | — |
| Million entries warm | generated-1000000 | extension | 8 | 91.580 | 90.588 | 92.641 | 90.192 | 99.684 | 188.645 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 84.576 | 84.628 | 84.053 | 84.740 | 97.859 | 156.962 | — |
| Production warm | linux-6.12 | default | 1 | 34.768 | 34.663 | 34.490 | 34.470 | 37.341 | 79.804 | — |
| Production warm | linux-6.12 | all | 1 | 30.900 | 31.008 | 30.551 | 30.519 | 34.553 | 72.286 | 50.674 |
| Production warm | linux-6.12 | extension | 1 | 28.408 | 28.437 | 29.507 | 28.902 | 30.136 | 52.771 | 66.642 |
| Production warm | linux-6.12 | regex | 1 | 28.184 | 28.031 | 27.861 | 27.934 | 33.470 | 54.870 | — |
| Production warm | linux-6.12 | metadata | 1 | 112.548 | 113.184 | 111.765 | 110.592 | 119.400 | 217.524 | 132.350 |
| Production warm | linux-6.12 | sorted | 1 | 47.662 | 47.731 | 46.340 | 46.351 | 51.042 | 88.740 | 65.238 |
| Production warm | linux-6.12 | traversal-only | 1 | 27.998 | 28.008 | 28.543 | 28.093 | 32.993 | 52.123 | 60.094 |
| Production warm | linux-6.12 | first | 1 | 0.619 | 0.625 | 0.624 | 0.606 | 0.671 | 1.432 | — |
| Production warm | linux-6.12 | startup | 1 | 0.598 | 0.589 | 0.599 | 0.591 | 0.637 | 0.989 | — |
| Production warm | linux-6.12 | default | 8 | 15.130 | 15.319 | 15.087 | 15.138 | 16.934 | 34.370 | — |
| Production warm | linux-6.12 | all | 8 | 13.725 | 14.017 | 13.691 | 13.859 | 16.189 | 28.241 | — |
| Production warm | linux-6.12 | extension | 8 | 11.841 | 11.723 | 11.787 | 11.704 | 13.424 | 25.855 | — |
| Production warm | linux-6.12 | regex | 8 | 11.748 | 11.725 | 11.647 | 11.683 | 15.211 | 26.323 | — |
| Production warm | linux-6.12 | metadata | 8 | 32.994 | 32.438 | 32.343 | 32.413 | 35.914 | 69.256 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.767 | 29.569 | 29.270 | 29.891 | 32.206 | 42.444 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.729 | 11.584 | 11.547 | 11.551 | 14.110 | 22.865 | — |
| Production warm | linux-6.12 | first | 8 | 0.629 | 0.631 | 0.652 | 0.604 | 0.671 | 2.612 | — |
| Production warm | linux-6.12 | startup | 8 | 0.589 | 0.594 | 0.604 | 0.589 | 0.621 | 1.002 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 26.260 | 26.371 | 27.140 | 26.929 | 27.001 | 50.709 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.495 | 17.406 | 17.371 | 17.277 | 18.656 | 36.026 | 31.232 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.334 | 16.235 | 16.248 | 16.232 | 17.015 | 27.161 | 37.359 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.920 | 16.339 | 16.267 | 16.302 | 18.124 | 28.628 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 43.799 | 41.111 | 46.021 | 45.388 | 44.881 | 95.075 | 56.837 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.787 | 23.878 | 23.466 | 23.406 | 25.089 | 43.876 | 36.336 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.362 | 16.390 | 16.220 | 16.303 | 17.858 | 27.408 | 35.274 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.646 | 0.603 | 0.669 | 0.614 | 0.683 | 1.460 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.597 | 0.596 | 0.610 | 0.597 | 0.615 | 1.000 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.636 | 12.605 | 12.533 | 12.449 | 13.183 | 26.177 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.542 | 8.342 | 8.341 | 8.444 | 9.338 | 16.234 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.452 | 7.439 | 7.409 | 7.427 | 8.315 | 15.096 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.503 | 7.405 | 7.497 | 7.391 | 8.913 | 15.441 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.670 | 13.169 | 12.861 | 13.037 | 14.747 | 28.258 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 17.700 | 16.322 | 14.715 | 15.239 | 16.829 | 22.250 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.358 | 7.453 | 7.570 | 7.442 | 8.845 | 13.808 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.633 | 0.610 | 0.632 | 0.589 | 0.668 | 2.640 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.589 | 0.583 | 0.585 | 0.579 | 0.596 | 0.961 | — |
| Production cold | linux-6.12 | default | 1 | 491.063 | 499.397 | 493.585 | 493.335 | 496.520 | 583.674 | — |
| Production cold | linux-6.12 | all | 1 | 491.816 | 491.739 | 486.669 | 487.395 | 488.523 | 530.037 | 533.611 |
| Production cold | linux-6.12 | extension | 1 | 488.197 | 482.507 | 495.772 | 480.303 | 489.984 | 515.249 | 538.791 |
| Production cold | linux-6.12 | regex | 1 | 491.148 | 490.862 | 486.860 | 486.184 | 497.085 | 521.528 | — |
| Production cold | linux-6.12 | metadata | 1 | 658.779 | 655.415 | 660.885 | 661.590 | 670.431 | 807.350 | 693.754 |
| Production cold | linux-6.12 | sorted | 1 | 525.274 | 522.032 | 520.329 | 518.847 | 523.547 | 546.380 | 539.494 |
| Production cold | linux-6.12 | traversal-only | 1 | 489.483 | 488.264 | 486.148 | 479.754 | 494.881 | 511.898 | 539.017 |
| Production cold | linux-6.12 | first | 1 | 7.496 | 6.624 | 7.374 | 6.947 | 8.005 | 13.511 | — |
| Production cold | linux-6.12 | startup | 1 | 6.443 | 6.205 | 6.811 | 6.441 | 7.676 | 11.648 | — |
| Production cold | linux-6.12 | default | 8 | 87.054 | 85.275 | 85.919 | 85.437 | 87.353 | 113.384 | — |
| Production cold | linux-6.12 | all | 8 | 84.513 | 83.773 | 84.614 | 83.609 | 85.099 | 101.875 | — |
| Production cold | linux-6.12 | extension | 8 | 82.740 | 82.085 | 83.325 | 82.351 | 82.605 | 98.417 | — |
| Production cold | linux-6.12 | regex | 8 | 83.002 | 81.881 | 82.287 | 82.763 | 83.417 | 99.627 | — |
| Production cold | linux-6.12 | metadata | 8 | 145.326 | 142.395 | 142.995 | 142.225 | 145.863 | 188.898 | — |
| Production cold | linux-6.12 | sorted | 8 | 108.097 | 107.795 | 108.934 | 107.652 | 111.105 | 128.420 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 83.416 | 83.559 | 84.103 | 83.950 | 84.263 | 98.737 | — |
| Production cold | linux-6.12 | first | 8 | 8.159 | 7.182 | 7.697 | 7.359 | 8.461 | 15.296 | — |
| Production cold | linux-6.12 | startup | 8 | 7.004 | 6.819 | 7.231 | 7.000 | 8.273 | 12.847 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 442.727 | 446.543 | 457.672 | 452.420 | 449.672 | 485.326 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 374.141 | 374.365 | 373.432 | 372.000 | 376.074 | 403.131 | 399.820 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 374.121 | 374.175 | 371.854 | 376.385 | 376.488 | 396.757 | 405.270 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 374.080 | 371.874 | 373.611 | 374.486 | 372.152 | 393.208 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 425.452 | 418.995 | 419.191 | 418.667 | 425.225 | 478.870 | 450.467 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 403.458 | 394.148 | 411.626 | 410.937 | 408.241 | 414.414 | 433.708 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 382.513 | 379.992 | 383.143 | 383.054 | 376.359 | 393.941 | 416.535 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.659 | 7.167 | 7.693 | 7.216 | 8.631 | 14.507 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.978 | 6.522 | 7.100 | 6.752 | 8.101 | 12.507 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 79.580 | 78.889 | 80.495 | 78.827 | 80.035 | 95.189 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 70.690 | 71.552 | 72.424 | 72.355 | 73.562 | 83.433 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 66.612 | 66.233 | 66.521 | 65.989 | 68.941 | 77.401 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 66.542 | 65.489 | 66.533 | 66.372 | 68.886 | 78.585 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 78.734 | 77.954 | 78.779 | 78.146 | 82.366 | 102.431 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 82.296 | 81.882 | 81.977 | 81.857 | 84.296 | 92.794 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 66.874 | 66.105 | 67.327 | 66.002 | 68.609 | 77.159 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.405 | 6.763 | 7.512 | 6.920 | 8.136 | 14.471 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.616 | 6.263 | 6.881 | 6.573 | 7.671 | 11.849 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.752 | 10.702 | 10.730 | 10.646 | 12.359 | 23.719 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.378 | 10.305 | 10.308 | 10.251 | 11.480 | 22.623 | 20.387 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.524 | 10.500 | 10.440 | 10.400 | 11.595 | 23.649 | 23.510 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.097 | 10.070 | 10.031 | 10.035 | 11.393 | 17.131 | 22.196 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.324 | 6.328 | 6.241 | 6.159 | 9.121 | 12.947 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.154 | 6.101 | 6.091 | 5.982 | 8.641 | 12.315 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.131 | 6.119 | 6.149 | 6.161 | 8.718 | 12.881 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.826 | 5.818 | 5.827 | 5.761 | 8.418 | 11.339 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 403.745 | 398.074 | 390.274 | 392.400 | 397.274 | 422.848 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 395.140 | 390.031 | 385.459 | 388.398 | 385.197 | 411.862 | 415.454 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 386.453 | 383.303 | 384.940 | 382.312 | 386.113 | 410.576 | 410.031 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 384.602 | 386.535 | 385.341 | 383.268 | 386.136 | 402.693 | 405.506 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.531 | 61.050 | 61.597 | 61.252 | 68.539 | 78.048 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 60.232 | 59.809 | 60.411 | 59.986 | 65.704 | 73.472 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 60.204 | 59.056 | 60.022 | 59.332 | 64.793 | 72.953 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 60.108 | 59.412 | 59.981 | 59.556 | 64.781 | 71.638 | — |
