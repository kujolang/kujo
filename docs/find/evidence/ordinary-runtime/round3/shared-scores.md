| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 33/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 33/36 | 36/36 | 34/36 | 34/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 34/36 | 35/36 | 36/36 |
| Production cold | 32/36 | 33/36 | 32/36 | 29/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 7/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.990 | 0.963 | 0.970 | 0.954 | 1.016 | 3.496 | — |
| Synthetic warm | kujo-source | all | 1 | 0.792 | 0.746 | 0.750 | 0.738 | 0.788 | 1.791 | 0.920 |
| Synthetic warm | kujo-source | extension | 1 | 0.792 | 0.751 | 0.754 | 0.748 | 0.827 | 1.995 | 0.944 |
| Synthetic warm | kujo-source | regex | 1 | 0.711 | 0.687 | 0.732 | 0.695 | 0.805 | 1.786 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.816 | 0.816 | 0.823 | 0.800 | 0.923 | 2.154 | 0.975 |
| Synthetic warm | kujo-source | sorted | 1 | 1.909 | 1.952 | 1.931 | 1.917 | 1.958 | 2.981 | 1.920 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.691 | 0.695 | 0.725 | 0.636 | 0.846 | 1.649 | 0.860 |
| Synthetic warm | kujo-source | first | 1 | 0.651 | 0.609 | 0.653 | 0.611 | 0.673 | 1.433 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.638 | 0.592 | 0.600 | 0.583 | 0.643 | 0.987 | — |
| Synthetic warm | kujo-source | default | 8 | 1.007 | 0.952 | 1.001 | 0.957 | 1.339 | 4.710 | — |
| Synthetic warm | kujo-source | all | 8 | 0.775 | 0.749 | 0.800 | 0.734 | 1.177 | 4.094 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.737 | 0.762 | 0.783 | 0.727 | 1.193 | 4.440 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.706 | 0.682 | 0.699 | 0.682 | 1.169 | 3.187 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.861 | 0.823 | 0.861 | 0.809 | 1.200 | 3.538 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.934 | 1.952 | 1.903 | 1.923 | 2.331 | 5.228 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.722 | 0.732 | 0.745 | 0.693 | 1.287 | 3.210 | — |
| Synthetic warm | kujo-source | first | 8 | 0.661 | 0.617 | 0.659 | 0.616 | 0.695 | 1.867 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.652 | 0.598 | 0.605 | 0.596 | 0.662 | 1.001 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.462 | 2.398 | 2.449 | 2.409 | 2.687 | 7.557 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.634 | 7.581 | 7.571 | 7.566 | 8.418 | 18.338 | 10.905 |
| Synthetic warm | generated-30000 | extension | 1 | 7.054 | 6.971 | 7.131 | 7.076 | 7.702 | 16.799 | 16.717 |
| Synthetic warm | generated-30000 | regex | 1 | 7.017 | 6.996 | 7.028 | 7.100 | 8.517 | 17.325 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 22.970 | 23.189 | 27.388 | 23.230 | 32.395 | 53.637 | 33.211 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.930 | 13.805 | 13.864 | 13.886 | 14.845 | 23.783 | 15.847 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.858 | 6.693 | 6.784 | 6.794 | 7.987 | 14.120 | 14.144 |
| Synthetic warm | generated-30000 | first | 1 | 0.688 | 0.644 | 0.639 | 0.610 | 0.682 | 1.604 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.620 | 0.611 | 0.608 | 0.593 | 0.617 | 1.051 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.163 | 2.109 | 2.180 | 2.069 | 2.247 | 7.335 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.480 | 4.488 | 4.500 | 4.459 | 4.988 | 10.927 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.076 | 4.185 | 4.084 | 4.068 | 4.502 | 10.679 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.986 | 3.977 | 4.523 | 4.379 | 5.032 | 11.126 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 9.707 | 9.725 | 9.714 | 9.570 | 10.674 | 21.826 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.494 | 10.918 | 10.927 | 10.898 | 11.374 | 16.931 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.730 | 3.651 | 3.731 | 3.699 | 4.475 | 9.453 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.654 | 0.641 | 0.664 | 0.628 | 0.714 | 3.072 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.629 | 0.606 | 0.612 | 0.626 | 0.655 | 1.015 | — |
| Synthetic cold | kujo-source | default | 1 | 11.111 | 10.714 | 11.577 | 10.632 | 11.659 | 20.884 | — |
| Synthetic cold | kujo-source | all | 1 | 9.447 | 8.760 | 9.552 | 8.778 | 10.678 | 17.330 | 18.799 |
| Synthetic cold | kujo-source | extension | 1 | 9.828 | 8.793 | 10.084 | 8.916 | 10.625 | 18.117 | 19.472 |
| Synthetic cold | kujo-source | regex | 1 | 9.695 | 8.833 | 9.386 | 8.553 | 10.951 | 18.694 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.131 | 9.616 | 9.764 | 8.916 | 10.748 | 18.384 | 18.054 |
| Synthetic cold | kujo-source | sorted | 1 | 32.629 | 32.326 | 32.297 | 32.657 | 32.832 | 32.231 | 31.670 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.185 | 8.415 | 9.775 | 8.920 | 10.644 | 17.236 | 19.093 |
| Synthetic cold | kujo-source | first | 1 | 7.807 | 7.116 | 7.759 | 7.084 | 9.163 | 15.658 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.777 | 6.596 | 6.596 | 6.583 | 8.207 | 13.334 | — |
| Synthetic cold | kujo-source | default | 8 | 13.165 | 12.324 | 13.074 | 12.182 | 13.206 | 23.885 | — |
| Synthetic cold | kujo-source | all | 8 | 9.228 | 8.381 | 9.147 | 8.370 | 10.246 | 17.262 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.466 | 8.365 | 9.428 | 8.570 | 9.917 | 19.888 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.261 | 8.156 | 8.913 | 8.208 | 9.954 | 20.046 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.630 | 8.671 | 9.562 | 8.675 | 10.215 | 19.926 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.422 | 32.897 | 33.286 | 33.684 | 33.348 | 33.484 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.463 | 8.201 | 9.737 | 9.115 | 10.201 | 18.869 | — |
| Synthetic cold | kujo-source | first | 8 | 7.847 | 7.181 | 7.757 | 7.158 | 9.196 | 16.766 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.630 | 6.658 | 6.880 | 6.721 | 8.407 | 13.339 | — |
| Synthetic cold | generated-30000 | default | 1 | 38.023 | 36.544 | 37.413 | 36.488 | 38.087 | 51.164 | — |
| Synthetic cold | generated-30000 | all | 1 | 75.188 | 74.631 | 75.194 | 74.884 | 77.622 | 94.890 | 89.323 |
| Synthetic cold | generated-30000 | extension | 1 | 75.601 | 74.800 | 74.617 | 73.342 | 78.249 | 91.620 | 95.488 |
| Synthetic cold | generated-30000 | regex | 1 | 74.113 | 75.208 | 75.082 | 72.685 | 78.791 | 92.771 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 146.459 | 144.350 | 146.183 | 144.522 | 148.567 | 186.194 | 158.475 |
| Synthetic cold | generated-30000 | sorted | 1 | 99.950 | 97.009 | 99.591 | 101.586 | 99.134 | 108.274 | 96.964 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 74.449 | 74.598 | 74.580 | 74.768 | 77.513 | 87.506 | 93.048 |
| Synthetic cold | generated-30000 | first | 1 | 7.610 | 6.935 | 8.000 | 7.052 | 9.385 | 15.661 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.699 | 6.402 | 6.506 | 6.371 | 8.361 | 13.232 | — |
| Synthetic cold | generated-30000 | default | 8 | 19.822 | 19.157 | 20.222 | 19.236 | 19.642 | 33.501 | — |
| Synthetic cold | generated-30000 | all | 8 | 20.255 | 18.505 | 19.849 | 18.694 | 20.331 | 31.578 | — |
| Synthetic cold | generated-30000 | extension | 8 | 20.311 | 19.438 | 20.326 | 18.465 | 21.327 | 33.356 | — |
| Synthetic cold | generated-30000 | regex | 8 | 19.147 | 18.980 | 19.361 | 18.265 | 20.667 | 33.584 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 44.541 | 43.255 | 44.885 | 43.867 | 46.057 | 65.247 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.673 | 41.642 | 41.963 | 41.671 | 44.173 | 49.303 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 19.373 | 18.438 | 19.684 | 19.218 | 20.067 | 29.876 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.628 | 7.018 | 7.587 | 6.834 | 8.944 | 16.297 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.570 | 6.350 | 6.689 | 6.281 | 8.303 | 13.239 | — |
| Million entries warm | generated-1000000 | default | 1 | 52.762 | 52.526 | 53.042 | 52.245 | 59.699 | 174.759 | — |
| Million entries warm | generated-1000000 | all | 1 | 238.638 | 238.834 | 236.154 | 237.940 | 265.189 | 539.645 | 336.276 |
| Million entries warm | generated-1000000 | extension | 1 | 220.592 | 219.868 | 223.033 | 224.000 | 240.059 | 484.930 | 528.284 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 207.356 | 208.076 | 209.635 | 211.085 | 244.052 | 395.245 | 438.148 |
| Million entries warm | generated-1000000 | default | 8 | 23.526 | 22.730 | 22.841 | 22.716 | 26.059 | 75.722 | — |
| Million entries warm | generated-1000000 | all | 8 | 224.000 | 223.377 | 157.228 | 102.436 | 224.997 | 223.602 | — |
| Million entries warm | generated-1000000 | extension | 8 | 90.014 | 90.106 | 92.042 | 92.416 | 101.451 | 193.156 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 86.484 | 86.089 | 86.615 | 87.821 | 103.526 | 159.733 | — |
| Production warm | linux-6.12 | default | 1 | 36.213 | 35.761 | 38.219 | 37.063 | 41.154 | 83.756 | — |
| Production warm | linux-6.12 | all | 1 | 32.669 | 32.441 | 31.700 | 32.015 | 35.724 | 74.300 | 51.491 |
| Production warm | linux-6.12 | extension | 1 | 27.719 | 27.891 | 28.227 | 28.274 | 30.471 | 53.176 | 66.630 |
| Production warm | linux-6.12 | regex | 1 | 27.831 | 27.893 | 28.201 | 28.219 | 33.775 | 55.655 | — |
| Production warm | linux-6.12 | metadata | 1 | 99.563 | 102.122 | 90.403 | 91.672 | 101.418 | 205.156 | 113.693 |
| Production warm | linux-6.12 | sorted | 1 | 44.406 | 44.309 | 44.949 | 44.590 | 49.102 | 84.305 | 62.328 |
| Production warm | linux-6.12 | traversal-only | 1 | 27.341 | 27.342 | 27.535 | 27.634 | 32.078 | 50.957 | 59.342 |
| Production warm | linux-6.12 | first | 1 | 0.610 | 0.604 | 0.646 | 0.602 | 0.646 | 1.386 | — |
| Production warm | linux-6.12 | startup | 1 | 0.611 | 0.614 | 0.597 | 0.596 | 0.615 | 0.997 | — |
| Production warm | linux-6.12 | default | 8 | 14.384 | 14.390 | 14.676 | 14.240 | 16.453 | 33.503 | — |
| Production warm | linux-6.12 | all | 8 | 13.107 | 12.988 | 12.978 | 12.911 | 14.980 | 28.096 | — |
| Production warm | linux-6.12 | extension | 8 | 11.555 | 11.426 | 11.782 | 11.866 | 13.418 | 25.492 | — |
| Production warm | linux-6.12 | regex | 8 | 11.493 | 11.566 | 11.718 | 11.664 | 14.708 | 25.889 | — |
| Production warm | linux-6.12 | metadata | 8 | 29.841 | 29.778 | 29.515 | 29.524 | 33.354 | 66.561 | — |
| Production warm | linux-6.12 | sorted | 8 | 29.763 | 29.392 | 28.271 | 28.727 | 30.895 | 41.498 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.441 | 11.501 | 11.628 | 11.785 | 14.019 | 23.468 | — |
| Production warm | linux-6.12 | first | 8 | 0.618 | 0.614 | 0.634 | 0.609 | 0.688 | 2.655 | — |
| Production warm | linux-6.12 | startup | 8 | 0.608 | 0.590 | 0.601 | 0.593 | 0.628 | 0.981 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 23.130 | 23.074 | 23.100 | 22.957 | 26.715 | 50.425 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.064 | 17.105 | 17.089 | 17.065 | 18.366 | 35.729 | 31.009 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.050 | 16.093 | 16.277 | 16.372 | 16.974 | 27.428 | 37.615 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.150 | 16.255 | 16.322 | 16.304 | 18.284 | 28.207 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 32.169 | 31.052 | 32.157 | 32.326 | 34.193 | 78.183 | 46.070 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.331 | 23.155 | 23.264 | 23.072 | 24.490 | 40.546 | 35.845 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.078 | 16.081 | 16.177 | 16.148 | 17.705 | 27.037 | 34.921 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.615 | 0.612 | 0.623 | 0.601 | 0.659 | 1.461 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.614 | 0.597 | 0.606 | 0.614 | 0.630 | 0.998 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.579 | 12.844 | 13.279 | 15.211 | 16.797 | 28.381 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 14.551 | 9.809 | 11.475 | 11.108 | 11.945 | 18.750 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.910 | 8.153 | 8.111 | 8.001 | 9.086 | 16.115 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.200 | 8.122 | 8.163 | 8.121 | 9.410 | 16.259 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 26.147 | 19.314 | 22.237 | 18.877 | 19.238 | 32.769 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.381 | 14.425 | 14.295 | 14.428 | 15.199 | 21.553 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.413 | 7.460 | 7.464 | 7.354 | 8.610 | 14.526 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.626 | 0.648 | 0.625 | 0.605 | 0.675 | 2.754 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.606 | 0.600 | 0.597 | 0.596 | 0.614 | 1.013 | — |
| Production cold | linux-6.12 | default | 1 | 613.174 | 624.282 | 621.131 | 615.670 | 627.876 | 739.349 | — |
| Production cold | linux-6.12 | all | 1 | 610.661 | 609.362 | 615.387 | 619.494 | 617.034 | 701.382 | 651.464 |
| Production cold | linux-6.12 | extension | 1 | 628.388 | 617.006 | 612.532 | 610.592 | 623.193 | 679.132 | 655.942 |
| Production cold | linux-6.12 | regex | 1 | 618.704 | 619.810 | 623.645 | 620.831 | 606.850 | 697.000 | — |
| Production cold | linux-6.12 | metadata | 1 | 780.492 | 780.791 | 785.600 | 791.804 | 787.337 | 971.747 | 820.889 |
| Production cold | linux-6.12 | sorted | 1 | 649.574 | 644.201 | 642.360 | 660.394 | 653.247 | 722.303 | 664.094 |
| Production cold | linux-6.12 | traversal-only | 1 | 639.203 | 657.067 | 697.722 | 669.931 | 659.412 | 713.877 | 729.723 |
| Production cold | linux-6.12 | first | 1 | 8.117 | 7.402 | 8.593 | 7.459 | 9.653 | 17.469 | — |
| Production cold | linux-6.12 | startup | 1 | 6.746 | 6.532 | 6.932 | 6.744 | 8.867 | 14.060 | — |
| Production cold | linux-6.12 | default | 8 | 91.013 | 90.063 | 91.410 | 90.067 | 94.828 | 120.199 | — |
| Production cold | linux-6.12 | all | 8 | 90.136 | 91.333 | 89.046 | 88.720 | 99.451 | 109.735 | — |
| Production cold | linux-6.12 | extension | 8 | 87.040 | 86.914 | 86.943 | 86.520 | 90.596 | 103.581 | — |
| Production cold | linux-6.12 | regex | 8 | 86.946 | 85.591 | 86.779 | 85.683 | 89.871 | 104.641 | — |
| Production cold | linux-6.12 | metadata | 8 | 147.189 | 146.775 | 147.230 | 145.763 | 154.007 | 202.313 | — |
| Production cold | linux-6.12 | sorted | 8 | 114.568 | 113.410 | 112.797 | 113.117 | 117.051 | 134.019 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 87.307 | 86.146 | 88.544 | 86.942 | 89.941 | 102.650 | — |
| Production cold | linux-6.12 | first | 8 | 7.766 | 7.009 | 7.745 | 7.041 | 9.004 | 16.372 | — |
| Production cold | linux-6.12 | startup | 8 | 6.785 | 6.523 | 6.755 | 6.552 | 8.771 | 13.700 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 558.368 | 574.939 | 557.011 | 547.266 | 566.507 | 612.062 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 534.057 | 550.978 | 538.565 | 521.690 | 556.512 | 590.446 | 572.972 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 516.917 | 524.671 | 534.597 | 515.193 | 531.971 | 561.533 | 560.871 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 528.808 | 530.794 | 542.298 | 542.151 | 546.092 | 570.715 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 576.954 | 571.250 | 588.019 | 569.415 | 606.438 | 647.821 | 602.117 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 547.724 | 552.587 | 554.117 | 547.427 | 567.477 | 596.018 | 573.445 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 562.856 | 568.661 | 574.883 | 607.957 | 577.745 | 598.974 | 614.635 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.004 | 7.423 | 8.046 | 7.352 | 9.447 | 16.130 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.867 | 6.786 | 7.026 | 6.721 | 8.798 | 13.510 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 86.438 | 85.989 | 87.728 | 86.778 | 86.365 | 103.579 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 80.530 | 78.645 | 79.992 | 78.990 | 81.455 | 94.571 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 82.856 | 82.868 | 78.348 | 77.290 | 78.439 | 96.015 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 77.865 | 76.916 | 76.891 | 76.493 | 79.673 | 90.432 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 93.844 | 95.497 | 93.027 | 91.460 | 95.629 | 118.450 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 97.668 | 95.812 | 95.283 | 96.750 | 99.340 | 110.283 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 77.255 | 76.461 | 78.339 | 77.367 | 79.433 | 89.579 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.031 | 7.364 | 7.987 | 7.213 | 9.124 | 16.645 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.938 | 6.637 | 6.766 | 6.829 | 8.598 | 13.601 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.781 | 10.798 | 10.826 | 10.794 | 12.594 | 24.995 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.384 | 10.374 | 10.414 | 10.429 | 11.681 | 23.313 | 20.801 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.504 | 10.509 | 10.569 | 10.570 | 11.803 | 24.463 | 23.917 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.122 | 10.135 | 10.192 | 10.216 | 11.654 | 17.527 | 22.582 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.458 | 6.425 | 6.475 | 6.567 | 9.374 | 13.283 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.304 | 6.339 | 6.330 | 6.319 | 8.882 | 12.219 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.324 | 6.388 | 6.351 | 6.356 | 9.005 | 13.167 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.798 | 5.783 | 5.924 | 5.865 | 8.590 | 11.466 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 428.187 | 424.446 | 409.030 | 411.657 | 412.840 | 439.536 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 401.507 | 402.783 | 408.706 | 406.944 | 411.691 | 433.058 | 431.495 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 403.086 | 401.294 | 405.613 | 403.594 | 410.135 | 436.940 | 433.689 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 401.287 | 393.254 | 401.363 | 401.354 | 400.589 | 414.521 | 428.866 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 64.745 | 63.326 | 64.617 | 63.991 | 72.152 | 82.315 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 62.618 | 61.452 | 62.752 | 61.332 | 68.287 | 75.759 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 61.519 | 60.517 | 61.463 | 60.498 | 67.025 | 77.193 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.026 | 60.124 | 61.191 | 60.810 | 66.684 | 74.253 | — |
