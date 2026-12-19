| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 31/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 21/36 | 22/36 | 20/36 | 25/36 |
| Million entries warm | 8/8 | 7/8 | 7/8 | 7/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 35/36 |
| Production cold | 20/36 | 27/36 | 19/36 | 27/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 5/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.981 | 0.949 | 0.954 | 0.943 | 0.972 | 3.240 | — |
| Synthetic warm | kujo-source | all | 1 | 0.732 | 0.733 | 0.729 | 0.699 | 0.780 | 1.731 | 0.884 |
| Synthetic warm | kujo-source | extension | 1 | 0.740 | 0.712 | 0.708 | 0.708 | 0.792 | 1.903 | 0.926 |
| Synthetic warm | kujo-source | regex | 1 | 0.685 | 0.685 | 0.695 | 0.646 | 0.786 | 1.775 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.835 | 0.797 | 0.819 | 0.772 | 0.863 | 2.164 | 0.949 |
| Synthetic warm | kujo-source | sorted | 1 | 1.895 | 1.888 | 1.928 | 1.873 | 1.875 | 2.897 | 1.918 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.695 | 0.692 | 0.697 | 0.676 | 0.841 | 1.611 | 0.839 |
| Synthetic warm | kujo-source | first | 1 | 0.614 | 0.594 | 0.610 | 0.591 | 0.671 | 1.365 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.633 | 0.571 | 0.589 | 0.576 | 0.610 | 0.954 | — |
| Synthetic warm | kujo-source | default | 8 | 0.962 | 0.956 | 0.981 | 0.963 | 1.331 | 4.670 | — |
| Synthetic warm | kujo-source | all | 8 | 0.736 | 0.747 | 0.771 | 0.736 | 1.169 | 3.111 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.751 | 0.763 | 0.763 | 0.739 | 1.140 | 4.250 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.699 | 0.697 | 0.729 | 0.687 | 1.162 | 4.070 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.835 | 0.828 | 0.844 | 0.807 | 1.180 | 3.488 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.858 | 1.868 | 1.917 | 1.862 | 2.258 | 5.163 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.709 | 0.702 | 0.704 | 0.671 | 1.131 | 3.065 | — |
| Synthetic warm | kujo-source | first | 8 | 0.642 | 0.610 | 0.617 | 0.614 | 0.673 | 2.822 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.596 | 0.572 | 0.586 | 0.571 | 0.608 | 0.952 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.408 | 2.405 | 2.373 | 2.401 | 2.630 | 7.548 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.522 | 7.505 | 7.511 | 7.526 | 8.317 | 18.261 | 10.822 |
| Synthetic warm | generated-30000 | extension | 1 | 7.139 | 7.116 | 7.127 | 7.109 | 7.661 | 16.638 | 16.722 |
| Synthetic warm | generated-30000 | regex | 1 | 7.154 | 7.126 | 7.083 | 7.085 | 8.517 | 17.459 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 27.471 | 27.646 | 23.773 | 22.017 | 29.492 | 54.840 | 29.967 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.581 | 13.542 | 13.648 | 13.713 | 14.529 | 23.246 | 15.729 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.745 | 6.761 | 6.798 | 6.776 | 7.815 | 13.754 | 13.920 |
| Synthetic warm | generated-30000 | first | 1 | 0.651 | 0.608 | 0.617 | 0.614 | 0.662 | 1.562 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.614 | 0.589 | 0.605 | 0.596 | 0.608 | 1.011 | — |
| Synthetic warm | generated-30000 | default | 8 | 1.998 | 2.155 | 2.087 | 1.999 | 2.162 | 7.073 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.252 | 4.201 | 4.250 | 4.312 | 4.921 | 10.930 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.953 | 3.945 | 3.836 | 3.976 | 4.245 | 9.916 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.116 | 3.918 | 3.913 | 3.885 | 4.770 | 11.147 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.761 | 8.555 | 8.400 | 8.656 | 9.561 | 20.585 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.398 | 10.446 | 10.566 | 10.623 | 10.854 | 15.991 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.610 | 3.587 | 3.595 | 3.643 | 4.218 | 8.181 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.645 | 0.637 | 0.621 | 0.601 | 0.662 | 3.044 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.620 | 0.591 | 0.604 | 0.586 | 0.617 | 0.990 | — |
| Synthetic cold | kujo-source | default | 1 | 11.346 | 11.020 | 11.508 | 10.849 | 10.838 | 18.862 | — |
| Synthetic cold | kujo-source | all | 1 | 8.126 | 7.389 | 8.205 | 7.650 | 8.475 | 13.784 | 13.659 |
| Synthetic cold | kujo-source | extension | 1 | 8.793 | 8.317 | 9.294 | 8.879 | 8.950 | 15.688 | 18.371 |
| Synthetic cold | kujo-source | regex | 1 | 8.846 | 8.305 | 9.177 | 8.325 | 9.387 | 15.884 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.383 | 8.723 | 9.587 | 8.791 | 9.477 | 16.233 | 17.724 |
| Synthetic cold | kujo-source | sorted | 1 | 33.081 | 32.177 | 30.814 | 32.049 | 32.142 | 31.839 | 31.625 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.078 | 8.759 | 9.886 | 8.877 | 9.269 | 15.198 | 17.644 |
| Synthetic cold | kujo-source | first | 1 | 7.747 | 6.887 | 7.827 | 6.930 | 8.109 | 13.666 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.775 | 6.581 | 7.289 | 6.579 | 7.434 | 12.180 | — |
| Synthetic cold | kujo-source | default | 8 | 13.227 | 12.568 | 13.494 | 12.368 | 11.469 | 22.671 | — |
| Synthetic cold | kujo-source | all | 8 | 9.199 | 8.752 | 9.549 | 9.208 | 8.991 | 15.598 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.301 | 8.940 | 10.038 | 9.215 | 8.927 | 17.290 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.033 | 8.598 | 9.863 | 8.926 | 9.015 | 16.533 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.046 | 9.377 | 10.272 | 9.609 | 8.955 | 16.872 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.741 | 32.955 | 31.568 | 32.181 | 32.660 | 32.354 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.751 | 9.398 | 10.116 | 9.759 | 9.153 | 16.113 | — |
| Synthetic cold | kujo-source | first | 8 | 7.774 | 7.224 | 7.848 | 7.303 | 7.989 | 15.634 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.111 | 6.710 | 7.079 | 6.746 | 7.756 | 12.392 | — |
| Synthetic cold | generated-30000 | default | 1 | 31.978 | 31.747 | 32.257 | 31.196 | 31.806 | 43.627 | — |
| Synthetic cold | generated-30000 | all | 1 | 59.007 | 60.160 | 58.743 | 58.684 | 60.125 | 74.377 | 72.515 |
| Synthetic cold | generated-30000 | extension | 1 | 58.505 | 60.041 | 59.832 | 58.466 | 59.943 | 74.554 | 77.713 |
| Synthetic cold | generated-30000 | regex | 1 | 58.895 | 58.209 | 58.891 | 58.692 | 61.609 | 74.860 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 127.343 | 125.912 | 129.544 | 126.851 | 130.565 | 166.280 | 143.637 |
| Synthetic cold | generated-30000 | sorted | 1 | 84.934 | 84.746 | 85.589 | 84.155 | 86.031 | 96.684 | 82.559 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 62.051 | 60.719 | 60.919 | 60.952 | 64.954 | 76.607 | 79.278 |
| Synthetic cold | generated-30000 | first | 1 | 7.588 | 7.602 | 7.940 | 7.221 | 8.079 | 15.750 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.093 | 6.337 | 7.201 | 6.730 | 7.802 | 13.033 | — |
| Synthetic cold | generated-30000 | default | 8 | 19.549 | 19.334 | 20.605 | 19.813 | 18.081 | 29.818 | — |
| Synthetic cold | generated-30000 | all | 8 | 18.613 | 18.232 | 18.868 | 17.951 | 17.786 | 27.799 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.731 | 18.270 | 18.408 | 17.854 | 17.258 | 29.329 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.792 | 18.075 | 19.015 | 18.221 | 17.944 | 29.609 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.576 | 43.642 | 42.698 | 43.080 | 43.723 | 61.478 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.154 | 39.086 | 40.243 | 39.389 | 41.740 | 47.481 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.712 | 17.184 | 18.249 | 17.484 | 16.855 | 27.894 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.342 | 6.740 | 7.608 | 7.289 | 7.675 | 14.486 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.635 | 6.207 | 6.788 | 6.616 | 7.352 | 11.913 | — |
| Million entries warm | generated-1000000 | default | 1 | 49.620 | 49.597 | 49.162 | 49.341 | 55.805 | 172.004 | — |
| Million entries warm | generated-1000000 | all | 1 | 230.852 | 230.281 | 227.575 | 228.231 | 254.248 | 528.343 | 330.243 |
| Million entries warm | generated-1000000 | extension | 1 | 217.536 | 216.920 | 212.298 | 213.223 | 231.544 | 477.502 | 516.400 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 198.034 | 197.281 | 197.086 | 196.304 | 230.552 | 379.472 | 426.864 |
| Million entries warm | generated-1000000 | default | 8 | 22.422 | 22.011 | 22.060 | 22.175 | 25.450 | 76.884 | — |
| Million entries warm | generated-1000000 | all | 8 | 220.603 | 225.376 | 221.620 | 225.664 | 220.637 | 224.698 | — |
| Million entries warm | generated-1000000 | extension | 8 | 88.055 | 88.545 | 87.892 | 88.280 | 98.224 | 186.482 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 82.802 | 83.353 | 83.078 | 82.710 | 98.179 | 157.022 | — |
| Production warm | linux-6.12 | default | 1 | 33.899 | 33.887 | 33.740 | 33.841 | 36.489 | 78.608 | — |
| Production warm | linux-6.12 | all | 1 | 29.744 | 29.733 | 29.673 | 29.816 | 33.213 | 70.813 | 49.239 |
| Production warm | linux-6.12 | extension | 1 | 28.126 | 28.150 | 28.087 | 28.104 | 29.935 | 52.044 | 65.337 |
| Production warm | linux-6.12 | regex | 1 | 27.947 | 27.961 | 27.962 | 28.006 | 33.327 | 53.776 | — |
| Production warm | linux-6.12 | metadata | 1 | 81.584 | 79.358 | 76.509 | 76.663 | 85.251 | 184.755 | 96.753 |
| Production warm | linux-6.12 | sorted | 1 | 44.271 | 44.065 | 44.459 | 44.131 | 47.376 | 84.349 | 62.096 |
| Production warm | linux-6.12 | traversal-only | 1 | 27.743 | 27.763 | 27.693 | 27.713 | 32.044 | 51.041 | 58.955 |
| Production warm | linux-6.12 | first | 1 | 0.611 | 0.595 | 0.601 | 0.595 | 0.637 | 1.392 | — |
| Production warm | linux-6.12 | startup | 1 | 0.592 | 0.580 | 0.602 | 0.589 | 0.623 | 0.971 | — |
| Production warm | linux-6.12 | default | 8 | 14.278 | 14.472 | 14.239 | 14.266 | 15.980 | 33.127 | — |
| Production warm | linux-6.12 | all | 8 | 12.819 | 12.847 | 12.992 | 12.868 | 14.875 | 26.485 | — |
| Production warm | linux-6.12 | extension | 8 | 11.653 | 11.586 | 11.623 | 11.669 | 13.267 | 25.011 | — |
| Production warm | linux-6.12 | regex | 8 | 11.701 | 11.796 | 11.854 | 11.819 | 15.027 | 26.472 | — |
| Production warm | linux-6.12 | metadata | 8 | 29.106 | 29.508 | 28.802 | 28.998 | 32.546 | 64.225 | — |
| Production warm | linux-6.12 | sorted | 8 | 28.252 | 28.324 | 28.291 | 27.702 | 30.049 | 41.445 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.545 | 11.594 | 11.522 | 11.629 | 14.090 | 23.291 | — |
| Production warm | linux-6.12 | first | 8 | 0.603 | 0.606 | 0.614 | 0.582 | 0.658 | 2.645 | — |
| Production warm | linux-6.12 | startup | 8 | 0.606 | 0.588 | 0.607 | 0.594 | 0.626 | 0.987 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 25.503 | 25.406 | 25.535 | 25.430 | 26.268 | 49.450 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.112 | 17.085 | 17.147 | 17.084 | 18.206 | 35.200 | 30.403 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.453 | 16.337 | 16.360 | 16.354 | 16.907 | 26.834 | 37.260 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.354 | 16.336 | 16.360 | 16.312 | 18.101 | 27.691 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 28.721 | 28.689 | 28.835 | 28.579 | 30.852 | 70.361 | 42.547 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 22.889 | 22.806 | 22.862 | 22.797 | 23.974 | 39.326 | 34.962 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.250 | 16.204 | 16.204 | 16.257 | 17.624 | 26.310 | 34.529 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.597 | 0.595 | 0.632 | 0.595 | 0.655 | 1.411 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.599 | 0.591 | 0.605 | 0.581 | 0.618 | 0.999 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.207 | 12.234 | 12.416 | 12.130 | 12.741 | 25.400 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.250 | 8.169 | 8.156 | 8.195 | 9.067 | 16.363 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.934 | 8.890 | 8.304 | 8.261 | 9.412 | 15.128 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.825 | 8.170 | 8.066 | 8.268 | 9.513 | 16.294 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 23.954 | 21.265 | 33.820 | 34.786 | 33.946 | 33.090 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.111 | 15.785 | 15.480 | 15.952 | 17.066 | 22.433 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.080 | 7.910 | 7.746 | 7.788 | 8.928 | 14.559 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.610 | 0.597 | 0.632 | 0.589 | 0.672 | 2.657 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.592 | 0.594 | 0.604 | 0.581 | 0.611 | 0.983 | — |
| Production cold | linux-6.12 | default | 1 | 489.284 | 493.977 | 488.882 | 499.888 | 485.425 | 574.392 | — |
| Production cold | linux-6.12 | all | 1 | 480.356 | 486.338 | 487.852 | 480.909 | 483.352 | 536.438 | 509.036 |
| Production cold | linux-6.12 | extension | 1 | 491.196 | 484.283 | 482.942 | 491.259 | 481.678 | 519.897 | 547.197 |
| Production cold | linux-6.12 | regex | 1 | 475.415 | 483.236 | 501.956 | 508.752 | 514.985 | 518.422 | — |
| Production cold | linux-6.12 | metadata | 1 | 701.439 | 719.233 | 689.020 | 690.946 | 746.453 | 881.998 | 720.099 |
| Production cold | linux-6.12 | sorted | 1 | 529.486 | 552.125 | 527.941 | 527.208 | 524.000 | 553.019 | 542.527 |
| Production cold | linux-6.12 | traversal-only | 1 | 506.667 | 497.167 | 488.735 | 490.326 | 509.987 | 539.682 | 528.142 |
| Production cold | linux-6.12 | first | 1 | 7.743 | 7.033 | 7.669 | 7.029 | 8.253 | 14.237 | — |
| Production cold | linux-6.12 | startup | 1 | 6.834 | 6.731 | 6.963 | 6.463 | 7.612 | 12.123 | — |
| Production cold | linux-6.12 | default | 8 | 86.055 | 87.202 | 87.430 | 85.520 | 88.026 | 113.357 | — |
| Production cold | linux-6.12 | all | 8 | 86.474 | 86.123 | 87.234 | 86.585 | 86.792 | 102.671 | — |
| Production cold | linux-6.12 | extension | 8 | 85.038 | 86.022 | 86.044 | 84.879 | 84.859 | 99.936 | — |
| Production cold | linux-6.12 | regex | 8 | 85.919 | 84.951 | 83.585 | 84.128 | 85.195 | 100.264 | — |
| Production cold | linux-6.12 | metadata | 8 | 137.976 | 138.477 | 138.329 | 137.510 | 140.700 | 186.730 | — |
| Production cold | linux-6.12 | sorted | 8 | 108.887 | 108.538 | 108.871 | 109.313 | 110.449 | 125.494 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 85.591 | 85.659 | 87.232 | 85.654 | 85.841 | 99.957 | — |
| Production cold | linux-6.12 | first | 8 | 7.759 | 7.042 | 7.733 | 7.233 | 8.508 | 15.182 | — |
| Production cold | linux-6.12 | startup | 8 | 6.970 | 6.729 | 6.971 | 6.855 | 7.854 | 12.459 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 407.056 | 405.751 | 409.253 | 412.436 | 406.599 | 446.004 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 374.939 | 375.016 | 374.207 | 376.959 | 373.463 | 402.227 | 397.953 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 375.088 | 370.434 | 373.534 | 368.919 | 373.037 | 395.525 | 409.789 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 370.285 | 369.259 | 367.820 | 372.809 | 373.737 | 391.344 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 437.685 | 442.211 | 440.416 | 426.348 | 437.461 | 493.816 | 462.461 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 406.264 | 395.974 | 398.879 | 399.788 | 403.554 | 422.732 | 415.845 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 413.701 | 409.580 | 392.592 | 377.435 | 394.698 | 403.207 | 433.967 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.625 | 7.031 | 7.788 | 6.864 | 8.386 | 13.928 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.023 | 6.696 | 6.931 | 6.576 | 7.706 | 12.300 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 77.288 | 76.831 | 77.052 | 75.946 | 75.143 | 90.718 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 69.825 | 69.244 | 70.525 | 69.905 | 69.907 | 80.632 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 69.632 | 69.038 | 69.463 | 69.040 | 69.046 | 81.337 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 69.939 | 68.961 | 69.161 | 69.109 | 68.968 | 80.436 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 81.417 | 80.503 | 81.139 | 80.658 | 81.142 | 104.225 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 84.955 | 83.201 | 84.504 | 83.634 | 83.461 | 95.358 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 70.077 | 69.772 | 70.764 | 69.750 | 70.477 | 79.720 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.569 | 7.190 | 7.845 | 7.154 | 8.241 | 14.914 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.647 | 6.641 | 7.005 | 6.722 | 7.592 | 12.159 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.881 | 10.826 | 10.764 | 10.780 | 12.455 | 24.121 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.434 | 10.354 | 10.433 | 10.408 | 11.582 | 22.844 | 20.532 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.588 | 10.511 | 10.542 | 10.532 | 11.666 | 23.713 | 23.586 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.146 | 10.113 | 10.119 | 10.128 | 11.454 | 17.151 | 22.238 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.489 | 6.493 | 6.478 | 6.415 | 9.262 | 12.173 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.148 | 6.262 | 6.329 | 6.232 | 8.728 | 12.240 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.372 | 6.201 | 6.262 | 6.261 | 8.759 | 13.117 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.900 | 5.832 | 5.834 | 5.613 | 8.464 | 11.422 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 392.062 | 390.918 | 384.911 | 384.750 | 383.886 | 411.203 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 390.171 | 408.368 | 401.943 | 411.131 | 403.171 | 425.575 | 423.577 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 389.067 | 387.494 | 390.136 | 383.960 | 393.185 | 402.508 | 411.539 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 384.652 | 384.232 | 390.490 | 380.787 | 383.924 | 398.675 | 409.104 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.609 | 61.822 | 62.451 | 61.492 | 67.974 | 78.158 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 61.250 | 60.616 | 61.897 | 60.044 | 65.111 | 72.900 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 60.898 | 60.842 | 61.285 | 60.471 | 65.190 | 74.652 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.062 | 60.439 | 61.389 | 60.808 | 64.759 | 72.044 | — |
