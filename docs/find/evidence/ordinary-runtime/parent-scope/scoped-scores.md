| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 21/36 | 30/36 | 19/36 | 28/36 |
| Million entries warm | 7/8 | 8/8 | 7/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 27/36 | 29/36 | 25/36 | 26/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 8/8 | 8/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.982 | 0.939 | 0.995 | 0.953 | 0.970 | 3.266 | — |
| Synthetic warm | kujo-source | all | 1 | 0.731 | 0.715 | 0.731 | 0.726 | 0.785 | 1.740 | 0.888 |
| Synthetic warm | kujo-source | extension | 1 | 0.734 | 0.725 | 0.740 | 0.719 | 0.780 | 1.904 | 0.909 |
| Synthetic warm | kujo-source | regex | 1 | 0.689 | 0.665 | 0.688 | 0.663 | 0.774 | 1.718 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.796 | 0.791 | 0.826 | 0.788 | 0.872 | 2.146 | 0.928 |
| Synthetic warm | kujo-source | sorted | 1 | 1.840 | 1.877 | 1.849 | 1.854 | 1.867 | 2.859 | 1.899 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.709 | 0.691 | 0.693 | 0.660 | 0.830 | 1.595 | 0.840 |
| Synthetic warm | kujo-source | first | 1 | 0.623 | 0.591 | 0.631 | 0.605 | 0.655 | 1.436 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.619 | 0.590 | 0.604 | 0.586 | 0.619 | 1.005 | — |
| Synthetic warm | kujo-source | default | 8 | 0.972 | 0.962 | 0.998 | 0.991 | 1.339 | 4.617 | — |
| Synthetic warm | kujo-source | all | 8 | 0.765 | 0.721 | 0.750 | 0.725 | 1.116 | 3.238 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.761 | 0.724 | 0.754 | 0.726 | 1.148 | 4.195 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.732 | 0.670 | 0.724 | 0.690 | 1.127 | 3.283 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.854 | 0.791 | 0.846 | 0.809 | 1.168 | 4.358 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.872 | 1.883 | 1.846 | 1.878 | 2.279 | 4.253 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.732 | 0.698 | 0.736 | 0.691 | 1.213 | 3.956 | — |
| Synthetic warm | kujo-source | first | 8 | 0.648 | 0.609 | 0.614 | 0.597 | 0.655 | 2.598 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.610 | 0.608 | 0.590 | 0.595 | 0.632 | 0.967 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.409 | 2.430 | 2.403 | 2.393 | 2.631 | 7.599 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.521 | 7.560 | 7.577 | 7.528 | 8.371 | 18.165 | 10.818 |
| Synthetic warm | generated-30000 | extension | 1 | 7.247 | 7.167 | 7.182 | 7.137 | 7.729 | 16.747 | 16.709 |
| Synthetic warm | generated-30000 | regex | 1 | 7.156 | 7.126 | 7.162 | 7.139 | 8.570 | 17.432 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 20.605 | 21.163 | 21.016 | 20.195 | 23.300 | 49.858 | 25.091 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.006 | 13.643 | 13.699 | 13.523 | 14.467 | 22.907 | 15.781 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.702 | 7.047 | 6.760 | 6.696 | 7.857 | 13.721 | 13.957 |
| Synthetic warm | generated-30000 | first | 1 | 0.639 | 0.606 | 0.621 | 0.595 | 0.662 | 1.513 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.607 | 0.587 | 0.612 | 0.582 | 0.624 | 0.980 | — |
| Synthetic warm | generated-30000 | default | 8 | 1.963 | 2.045 | 2.028 | 1.993 | 2.218 | 6.889 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.689 | 4.435 | 4.469 | 4.684 | 4.852 | 11.500 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.000 | 3.969 | 3.978 | 3.958 | 4.400 | 10.531 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.267 | 3.955 | 3.903 | 3.845 | 4.746 | 11.178 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.397 | 8.418 | 8.458 | 8.384 | 9.556 | 20.576 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.580 | 10.477 | 10.806 | 10.655 | 11.144 | 15.428 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.646 | 3.637 | 3.816 | 3.885 | 4.454 | 9.247 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.604 | 0.611 | 0.617 | 0.595 | 0.700 | 1.947 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.599 | 0.590 | 0.605 | 0.608 | 0.629 | 0.987 | — |
| Synthetic cold | kujo-source | default | 1 | 11.510 | 10.916 | 12.297 | 11.080 | 11.694 | 19.963 | — |
| Synthetic cold | kujo-source | all | 1 | 9.191 | 8.449 | 8.162 | 7.421 | 8.639 | 16.206 | 13.570 |
| Synthetic cold | kujo-source | extension | 1 | 9.763 | 8.666 | 9.729 | 8.876 | 10.255 | 18.087 | 18.673 |
| Synthetic cold | kujo-source | regex | 1 | 9.702 | 8.682 | 9.906 | 9.020 | 10.199 | 17.857 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.018 | 8.957 | 10.645 | 9.456 | 10.589 | 17.967 | 18.275 |
| Synthetic cold | kujo-source | sorted | 1 | 32.572 | 32.237 | 32.332 | 32.375 | 32.509 | 32.852 | 30.933 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.136 | 9.489 | 10.807 | 9.231 | 10.341 | 17.241 | 18.688 |
| Synthetic cold | kujo-source | first | 1 | 8.491 | 7.252 | 8.313 | 6.117 | 9.030 | 15.325 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.143 | 6.821 | 7.277 | 6.783 | 8.267 | 13.314 | — |
| Synthetic cold | kujo-source | default | 8 | 14.276 | 13.416 | 14.736 | 13.714 | 12.952 | 23.967 | — |
| Synthetic cold | kujo-source | all | 8 | 10.042 | 9.764 | 10.588 | 9.395 | 9.929 | 16.765 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.558 | 9.876 | 10.896 | 9.847 | 9.696 | 18.647 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.232 | 9.684 | 10.488 | 9.395 | 9.766 | 18.924 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.206 | 10.039 | 10.876 | 9.803 | 10.122 | 19.421 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.703 | 32.526 | 33.018 | 32.137 | 31.701 | 32.781 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.372 | 9.868 | 10.855 | 9.840 | 9.706 | 17.218 | — |
| Synthetic cold | kujo-source | first | 8 | 8.087 | 7.387 | 8.198 | 7.637 | 8.609 | 16.259 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.123 | 6.756 | 7.306 | 6.678 | 8.134 | 12.766 | — |
| Synthetic cold | generated-30000 | default | 1 | 36.681 | 35.305 | 36.450 | 35.465 | 35.981 | 48.730 | — |
| Synthetic cold | generated-30000 | all | 1 | 73.508 | 74.138 | 73.985 | 73.445 | 76.248 | 90.957 | 86.587 |
| Synthetic cold | generated-30000 | extension | 1 | 74.618 | 71.892 | 73.891 | 73.910 | 75.768 | 91.147 | 91.946 |
| Synthetic cold | generated-30000 | regex | 1 | 74.765 | 74.737 | 75.433 | 73.058 | 76.066 | 94.052 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 147.817 | 144.902 | 147.989 | 147.484 | 149.827 | 185.045 | 161.407 |
| Synthetic cold | generated-30000 | sorted | 1 | 97.539 | 98.133 | 99.917 | 100.214 | 98.241 | 108.318 | 97.590 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 75.854 | 74.690 | 75.747 | 74.585 | 76.547 | 89.424 | 92.817 |
| Synthetic cold | generated-30000 | first | 1 | 7.871 | 7.187 | 8.298 | 7.335 | 9.078 | 15.743 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.848 | 6.542 | 7.126 | 6.658 | 8.171 | 13.035 | — |
| Synthetic cold | generated-30000 | default | 8 | 21.167 | 20.485 | 20.498 | 20.019 | 19.782 | 32.323 | — |
| Synthetic cold | generated-30000 | all | 8 | 20.449 | 19.480 | 20.534 | 19.479 | 19.573 | 29.758 | — |
| Synthetic cold | generated-30000 | extension | 8 | 19.893 | 19.072 | 20.436 | 19.670 | 19.248 | 31.993 | — |
| Synthetic cold | generated-30000 | regex | 8 | 21.002 | 20.480 | 21.322 | 20.088 | 20.677 | 33.904 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 45.818 | 45.684 | 45.923 | 44.191 | 46.125 | 63.820 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.605 | 40.999 | 40.831 | 40.891 | 43.007 | 47.108 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 20.911 | 19.867 | 21.096 | 20.286 | 19.383 | 29.983 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.935 | 7.182 | 7.999 | 7.233 | 9.095 | 15.985 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.982 | 6.558 | 7.260 | 6.556 | 8.029 | 13.135 | — |
| Million entries warm | generated-1000000 | default | 1 | 51.856 | 52.466 | 52.077 | 52.709 | 58.514 | 169.469 | — |
| Million entries warm | generated-1000000 | all | 1 | 236.811 | 237.826 | 236.586 | 236.695 | 265.263 | 536.051 | 335.440 |
| Million entries warm | generated-1000000 | extension | 1 | 224.506 | 224.820 | 226.091 | 225.793 | 242.401 | 485.341 | 534.458 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 210.371 | 211.528 | 212.071 | 212.624 | 247.849 | 397.734 | 442.792 |
| Million entries warm | generated-1000000 | default | 8 | 22.450 | 23.363 | 22.527 | 22.768 | 25.928 | 76.960 | — |
| Million entries warm | generated-1000000 | all | 8 | 223.558 | 221.512 | 223.510 | 212.821 | 222.939 | 220.507 | — |
| Million entries warm | generated-1000000 | extension | 8 | 92.926 | 92.379 | 92.105 | 91.371 | 101.369 | 192.426 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 84.794 | 85.269 | 84.568 | 85.004 | 100.947 | 157.515 | — |
| Production warm | linux-6.12 | default | 1 | 38.908 | 38.009 | 38.068 | 38.786 | 41.233 | 84.159 | — |
| Production warm | linux-6.12 | all | 1 | 33.138 | 33.639 | 33.339 | 33.457 | 36.510 | 74.551 | 52.869 |
| Production warm | linux-6.12 | extension | 1 | 29.292 | 28.709 | 28.812 | 28.480 | 31.298 | 54.108 | 66.903 |
| Production warm | linux-6.12 | regex | 1 | 28.716 | 28.868 | 29.335 | 29.619 | 34.963 | 56.214 | — |
| Production warm | linux-6.12 | metadata | 1 | 114.415 | 114.138 | 113.045 | 114.244 | 120.716 | 219.622 | 134.354 |
| Production warm | linux-6.12 | sorted | 1 | 48.535 | 49.383 | 49.168 | 49.415 | 53.317 | 89.145 | 66.198 |
| Production warm | linux-6.12 | traversal-only | 1 | 28.009 | 27.956 | 27.934 | 28.054 | 32.236 | 51.182 | 59.601 |
| Production warm | linux-6.12 | first | 1 | 0.635 | 0.607 | 0.623 | 0.598 | 0.668 | 1.409 | — |
| Production warm | linux-6.12 | startup | 1 | 0.597 | 0.604 | 0.602 | 0.606 | 0.612 | 0.966 | — |
| Production warm | linux-6.12 | default | 8 | 14.836 | 14.933 | 14.674 | 14.816 | 16.926 | 32.884 | — |
| Production warm | linux-6.12 | all | 8 | 13.392 | 13.518 | 13.434 | 13.470 | 15.742 | 27.781 | — |
| Production warm | linux-6.12 | extension | 8 | 11.753 | 11.698 | 11.686 | 11.802 | 13.347 | 25.361 | — |
| Production warm | linux-6.12 | regex | 8 | 11.695 | 11.734 | 11.777 | 11.700 | 14.268 | 26.714 | — |
| Production warm | linux-6.12 | metadata | 8 | 33.025 | 33.218 | 32.581 | 32.326 | 35.837 | 68.103 | — |
| Production warm | linux-6.12 | sorted | 8 | 28.707 | 29.142 | 29.497 | 29.338 | 31.253 | 40.968 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.615 | 11.559 | 11.662 | 11.859 | 13.731 | 23.149 | — |
| Production warm | linux-6.12 | first | 8 | 0.612 | 0.593 | 0.612 | 0.610 | 0.676 | 2.774 | — |
| Production warm | linux-6.12 | startup | 8 | 0.620 | 0.587 | 0.609 | 0.612 | 0.619 | 1.019 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 25.772 | 25.826 | 26.004 | 25.677 | 26.630 | 51.045 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.294 | 17.317 | 17.286 | 17.257 | 18.477 | 35.812 | 31.077 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.349 | 16.354 | 16.367 | 16.396 | 16.953 | 27.328 | 37.490 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.254 | 16.273 | 16.268 | 16.217 | 18.105 | 28.125 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 30.946 | 30.077 | 30.086 | 30.412 | 32.353 | 72.747 | 44.460 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.021 | 23.110 | 23.032 | 23.030 | 24.155 | 39.928 | 35.634 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.223 | 16.282 | 16.372 | 16.334 | 17.702 | 26.967 | 34.974 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.599 | 0.588 | 0.612 | 0.618 | 0.654 | 1.401 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.614 | 0.596 | 0.612 | 0.602 | 0.630 | 0.988 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.378 | 12.272 | 12.423 | 12.168 | 13.115 | 25.976 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.121 | 8.220 | 8.301 | 8.430 | 9.379 | 16.832 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.509 | 7.563 | 7.453 | 7.429 | 8.503 | 15.317 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.461 | 7.523 | 7.690 | 7.627 | 9.003 | 15.721 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 15.688 | 13.920 | 14.105 | 13.779 | 16.061 | 29.782 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.317 | 14.590 | 13.805 | 15.042 | 15.568 | 22.697 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.602 | 7.421 | 7.410 | 7.469 | 8.934 | 13.938 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.597 | 0.608 | 0.604 | 0.596 | 0.668 | 2.730 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.593 | 0.579 | 0.621 | 0.594 | 0.631 | 0.975 | — |
| Production cold | linux-6.12 | default | 1 | 619.637 | 620.630 | 618.861 | 615.414 | 622.066 | 732.633 | — |
| Production cold | linux-6.12 | all | 1 | 617.886 | 629.347 | 621.268 | 629.682 | 621.275 | 699.292 | 659.392 |
| Production cold | linux-6.12 | extension | 1 | 634.415 | 631.264 | 622.164 | 610.850 | 617.580 | 706.373 | 683.711 |
| Production cold | linux-6.12 | regex | 1 | 642.826 | 615.917 | 613.502 | 613.577 | 595.357 | 694.579 | — |
| Production cold | linux-6.12 | metadata | 1 | 788.270 | 789.671 | 789.788 | 796.533 | 795.471 | 972.024 | 824.448 |
| Production cold | linux-6.12 | sorted | 1 | 657.944 | 653.663 | 643.185 | 662.316 | 659.196 | 731.196 | 679.702 |
| Production cold | linux-6.12 | traversal-only | 1 | 618.292 | 615.667 | 636.182 | 653.763 | 646.113 | 687.415 | 683.376 |
| Production cold | linux-6.12 | first | 1 | 8.116 | 7.317 | 8.228 | 7.547 | 8.910 | 15.159 | — |
| Production cold | linux-6.12 | startup | 1 | 7.088 | 6.693 | 7.158 | 6.737 | 8.080 | 12.976 | — |
| Production cold | linux-6.12 | default | 8 | 91.948 | 89.724 | 91.399 | 90.705 | 93.531 | 118.138 | — |
| Production cold | linux-6.12 | all | 8 | 90.003 | 89.033 | 91.267 | 90.005 | 91.770 | 109.419 | — |
| Production cold | linux-6.12 | extension | 8 | 89.475 | 88.090 | 89.533 | 89.115 | 89.948 | 105.035 | — |
| Production cold | linux-6.12 | regex | 8 | 89.423 | 89.491 | 89.775 | 89.875 | 91.613 | 105.768 | — |
| Production cold | linux-6.12 | metadata | 8 | 148.681 | 145.744 | 146.538 | 146.462 | 151.126 | 194.590 | — |
| Production cold | linux-6.12 | sorted | 8 | 115.204 | 113.057 | 114.481 | 112.920 | 117.364 | 132.275 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 92.805 | 91.683 | 93.316 | 91.776 | 93.568 | 107.357 | — |
| Production cold | linux-6.12 | first | 8 | 8.510 | 7.639 | 8.396 | 7.926 | 9.258 | 16.798 | — |
| Production cold | linux-6.12 | startup | 8 | 7.468 | 6.935 | 7.745 | 6.998 | 8.597 | 14.029 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 590.512 | 608.408 | 625.035 | 600.069 | 606.672 | 591.059 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 537.388 | 531.107 | 605.385 | 535.648 | 537.086 | 572.369 | 574.681 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 528.014 | 541.234 | 583.282 | 529.969 | 549.139 | 575.202 | 586.850 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 543.559 | 543.315 | 547.555 | 542.706 | 540.544 | 585.725 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 600.917 | 578.873 | 579.863 | 599.933 | 599.125 | 653.556 | 617.849 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 552.723 | 551.076 | 567.677 | 577.041 | 550.142 | 584.182 | 575.867 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 538.894 | 532.963 | 516.516 | 536.107 | 527.459 | 564.234 | 563.027 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.573 | 8.372 | 8.974 | 7.899 | 9.641 | 15.966 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.372 | 7.091 | 7.726 | 7.153 | 8.664 | 13.637 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 86.181 | 84.913 | 85.724 | 84.874 | 84.974 | 101.378 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 78.212 | 77.108 | 77.820 | 77.301 | 78.249 | 90.720 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 77.662 | 76.624 | 77.590 | 76.673 | 77.051 | 88.834 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 77.239 | 76.562 | 77.430 | 78.586 | 77.352 | 89.678 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 90.530 | 89.838 | 90.357 | 89.486 | 90.640 | 113.959 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 92.529 | 91.728 | 92.979 | 92.193 | 92.777 | 104.322 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 76.870 | 76.427 | 77.393 | 76.505 | 77.406 | 88.349 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.838 | 8.025 | 8.850 | 7.667 | 9.224 | 16.770 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.477 | 7.134 | 7.394 | 6.961 | 8.703 | 13.465 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.779 | 10.777 | 10.768 | 10.755 | 12.446 | 23.930 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.423 | 10.402 | 10.390 | 10.381 | 11.605 | 22.855 | 20.626 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.560 | 10.584 | 10.537 | 10.527 | 11.753 | 23.967 | 23.819 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.173 | 10.161 | 10.129 | 10.132 | 11.476 | 17.276 | 22.308 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.453 | 6.484 | 6.420 | 6.426 | 9.140 | 13.037 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.202 | 6.194 | 6.187 | 6.215 | 8.619 | 12.225 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.269 | 6.319 | 6.227 | 6.272 | 8.812 | 13.086 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.868 | 5.789 | 5.721 | 5.775 | 8.455 | 10.550 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 392.580 | 398.757 | 392.562 | 391.189 | 395.920 | 424.888 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 396.611 | 393.011 | 397.007 | 394.867 | 397.363 | 425.001 | 418.873 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 397.888 | 397.283 | 399.947 | 398.410 | 403.282 | 429.321 | 422.115 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 397.361 | 394.604 | 391.152 | 393.099 | 394.537 | 410.462 | 417.959 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 65.811 | 65.258 | 66.398 | 65.400 | 71.991 | 83.343 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 65.480 | 64.701 | 64.778 | 64.397 | 69.363 | 77.651 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 66.003 | 65.249 | 66.451 | 65.019 | 69.895 | 79.788 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 66.606 | 66.498 | 67.017 | 66.517 | 71.153 | 78.653 | — |
