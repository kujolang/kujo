| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 35/36 | 36/36 |
| Synthetic cold | 31/36 | 33/36 | 32/36 | 35/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 35/36 | 36/36 | 35/36 |
| Production cold | 31/36 | 30/36 | 31/36 | 32/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 5/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.973 | 0.964 | 0.980 | 0.931 | 0.975 | 3.287 | — |
| Synthetic warm | kujo-source | all | 1 | 0.750 | 0.730 | 0.749 | 0.737 | 0.786 | 1.767 | 0.894 |
| Synthetic warm | kujo-source | extension | 1 | 0.754 | 0.713 | 0.743 | 0.736 | 0.775 | 2.004 | 0.943 |
| Synthetic warm | kujo-source | regex | 1 | 0.691 | 0.673 | 0.688 | 0.666 | 0.792 | 1.828 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.828 | 0.798 | 0.807 | 0.793 | 0.895 | 2.208 | 0.982 |
| Synthetic warm | kujo-source | sorted | 1 | 1.915 | 1.936 | 1.884 | 1.873 | 1.940 | 2.961 | 1.923 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.691 | 0.682 | 0.712 | 0.690 | 0.843 | 1.675 | 0.878 |
| Synthetic warm | kujo-source | first | 1 | 0.643 | 0.628 | 0.621 | 0.631 | 0.703 | 1.463 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.596 | 0.582 | 0.592 | 0.585 | 0.624 | 0.999 | — |
| Synthetic warm | kujo-source | default | 8 | 0.985 | 0.975 | 1.015 | 0.957 | 1.358 | 4.691 | — |
| Synthetic warm | kujo-source | all | 8 | 0.769 | 0.724 | 0.773 | 0.753 | 1.229 | 3.263 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.801 | 0.789 | 0.816 | 0.744 | 1.180 | 3.542 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.732 | 0.712 | 0.718 | 0.679 | 1.248 | 4.277 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.850 | 0.845 | 0.913 | 0.840 | 1.255 | 4.617 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.918 | 1.944 | 1.950 | 1.934 | 2.279 | 4.589 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.702 | 0.674 | 0.719 | 0.689 | 1.248 | 4.060 | — |
| Synthetic warm | kujo-source | first | 8 | 0.666 | 0.625 | 0.665 | 0.620 | 0.724 | 2.710 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.633 | 0.605 | 0.641 | 0.601 | 0.653 | 1.080 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.456 | 2.424 | 2.483 | 2.461 | 2.783 | 7.882 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.671 | 7.776 | 7.680 | 7.618 | 8.586 | 18.677 | 11.004 |
| Synthetic warm | generated-30000 | extension | 1 | 7.077 | 7.060 | 7.112 | 7.050 | 7.884 | 17.179 | 16.837 |
| Synthetic warm | generated-30000 | regex | 1 | 7.209 | 7.116 | 7.141 | 7.109 | 8.718 | 17.868 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 33.839 | 33.866 | 34.030 | 34.509 | 36.770 | 59.764 | 37.415 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.003 | 14.119 | 14.133 | 13.902 | 15.101 | 23.578 | 16.232 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.706 | 6.688 | 6.808 | 6.717 | 8.009 | 14.307 | 14.346 |
| Synthetic warm | generated-30000 | first | 1 | 0.661 | 0.665 | 0.648 | 0.622 | 0.713 | 1.641 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.631 | 0.595 | 0.614 | 0.592 | 0.654 | 1.014 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.095 | 2.077 | 2.083 | 2.129 | 2.234 | 6.371 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.405 | 4.363 | 4.357 | 4.472 | 4.944 | 11.569 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.964 | 4.605 | 3.979 | 4.076 | 4.916 | 10.762 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.205 | 4.038 | 4.319 | 4.046 | 4.941 | 11.448 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 9.686 | 9.843 | 9.786 | 9.636 | 10.920 | 21.971 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.026 | 10.769 | 10.795 | 10.663 | 11.286 | 17.072 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.813 | 3.729 | 3.742 | 3.766 | 4.439 | 8.666 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.664 | 0.634 | 0.638 | 0.604 | 0.700 | 3.257 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.611 | 0.591 | 0.623 | 0.589 | 0.640 | 1.018 | — |
| Synthetic cold | kujo-source | default | 1 | 11.099 | 10.887 | 11.561 | 10.799 | 12.019 | 19.897 | — |
| Synthetic cold | kujo-source | all | 1 | 8.741 | 8.246 | 7.610 | 8.517 | 9.939 | 17.757 | 16.895 |
| Synthetic cold | kujo-source | extension | 1 | 9.452 | 8.619 | 9.497 | 8.774 | 10.028 | 16.281 | 18.804 |
| Synthetic cold | kujo-source | regex | 1 | 9.433 | 8.626 | 9.604 | 8.795 | 10.519 | 17.044 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.627 | 9.300 | 9.935 | 9.062 | 10.306 | 17.154 | 18.335 |
| Synthetic cold | kujo-source | sorted | 1 | 32.066 | 31.948 | 32.138 | 32.052 | 32.385 | 32.217 | 30.915 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.999 | 8.415 | 9.988 | 8.566 | 10.257 | 15.702 | 19.433 |
| Synthetic cold | kujo-source | first | 1 | 7.411 | 7.072 | 7.568 | 7.055 | 8.587 | 13.828 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.988 | 6.498 | 6.704 | 6.599 | 7.872 | 11.905 | — |
| Synthetic cold | kujo-source | default | 8 | 12.943 | 14.007 | 13.385 | 12.921 | 13.235 | 22.761 | — |
| Synthetic cold | kujo-source | all | 8 | 8.629 | 7.817 | 10.454 | 8.210 | 9.250 | 17.284 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.094 | 8.028 | 9.192 | 8.467 | 9.347 | 17.680 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.908 | 7.861 | 8.688 | 8.118 | 9.218 | 17.632 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.627 | 8.728 | 9.662 | 8.914 | 9.866 | 18.512 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.002 | 32.131 | 31.785 | 32.181 | 31.898 | 31.621 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.695 | 7.798 | 8.702 | 8.096 | 9.448 | 16.437 | — |
| Synthetic cold | kujo-source | first | 8 | 7.214 | 7.187 | 7.428 | 7.049 | 8.452 | 15.351 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.642 | 6.315 | 6.603 | 6.428 | 8.112 | 12.276 | — |
| Synthetic cold | generated-30000 | default | 1 | 33.758 | 32.772 | 33.873 | 33.975 | 34.832 | 45.421 | — |
| Synthetic cold | generated-30000 | all | 1 | 62.626 | 60.814 | 60.446 | 59.738 | 61.756 | 75.334 | 75.439 |
| Synthetic cold | generated-30000 | extension | 1 | 59.541 | 59.931 | 62.937 | 60.448 | 61.875 | 74.557 | 80.185 |
| Synthetic cold | generated-30000 | regex | 1 | 63.134 | 62.426 | 59.780 | 60.164 | 62.044 | 78.538 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 131.512 | 135.078 | 133.658 | 134.320 | 136.895 | 169.671 | 144.796 |
| Synthetic cold | generated-30000 | sorted | 1 | 84.491 | 82.876 | 82.627 | 85.394 | 87.970 | 91.398 | 84.335 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 60.729 | 59.404 | 62.037 | 59.284 | 68.298 | 77.396 | 80.574 |
| Synthetic cold | generated-30000 | first | 1 | 7.535 | 6.735 | 7.624 | 7.081 | 8.326 | 14.451 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.499 | 6.356 | 6.617 | 6.557 | 8.010 | 11.986 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.241 | 17.461 | 18.860 | 18.272 | 18.403 | 28.545 | — |
| Synthetic cold | generated-30000 | all | 8 | 18.380 | 17.359 | 17.847 | 17.388 | 18.376 | 29.443 | — |
| Synthetic cold | generated-30000 | extension | 8 | 17.730 | 17.097 | 17.859 | 17.485 | 18.013 | 28.722 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.829 | 17.331 | 17.419 | 17.257 | 18.221 | 30.494 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.752 | 42.733 | 44.077 | 43.361 | 45.324 | 63.579 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.996 | 41.338 | 40.568 | 40.273 | 42.335 | 47.630 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.303 | 16.379 | 17.348 | 16.814 | 17.676 | 28.320 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.326 | 6.883 | 7.463 | 7.006 | 8.548 | 14.586 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.347 | 6.219 | 6.769 | 6.435 | 7.832 | 11.824 | — |
| Million entries warm | generated-1000000 | default | 1 | 52.338 | 52.220 | 51.936 | 52.136 | 58.784 | 173.669 | — |
| Million entries warm | generated-1000000 | all | 1 | 236.088 | 235.388 | 235.514 | 235.456 | 265.019 | 537.722 | 336.023 |
| Million entries warm | generated-1000000 | extension | 1 | 217.824 | 219.536 | 218.243 | 220.174 | 239.767 | 484.662 | 527.949 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 208.982 | 210.578 | 208.832 | 208.963 | 243.169 | 398.587 | 439.374 |
| Million entries warm | generated-1000000 | default | 8 | 23.786 | 23.973 | 22.941 | 22.939 | 26.788 | 77.725 | — |
| Million entries warm | generated-1000000 | all | 8 | 224.032 | 224.772 | 184.079 | 102.706 | 224.964 | 220.446 | — |
| Million entries warm | generated-1000000 | extension | 8 | 91.929 | 92.706 | 91.324 | 90.717 | 104.851 | 193.538 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.285 | 87.831 | 88.033 | 86.708 | 103.992 | 162.762 | — |
| Production warm | linux-6.12 | default | 1 | 36.122 | 35.427 | 35.469 | 36.833 | 38.542 | 81.194 | — |
| Production warm | linux-6.12 | all | 1 | 35.473 | 35.523 | 35.590 | 35.774 | 40.069 | 78.611 | 56.340 |
| Production warm | linux-6.12 | extension | 1 | 34.421 | 34.082 | 34.357 | 34.441 | 37.201 | 60.336 | 73.835 |
| Production warm | linux-6.12 | regex | 1 | 32.612 | 33.968 | 34.852 | 35.171 | 40.451 | 61.840 | — |
| Production warm | linux-6.12 | metadata | 1 | 118.015 | 117.072 | 117.085 | 117.392 | 123.373 | 226.780 | 138.549 |
| Production warm | linux-6.12 | sorted | 1 | 49.469 | 49.747 | 49.048 | 48.742 | 53.713 | 95.524 | 67.315 |
| Production warm | linux-6.12 | traversal-only | 1 | 28.938 | 28.128 | 27.902 | 27.593 | 32.853 | 52.517 | 60.532 |
| Production warm | linux-6.12 | first | 1 | 0.630 | 0.612 | 0.639 | 0.609 | 0.677 | 1.461 | — |
| Production warm | linux-6.12 | startup | 1 | 0.624 | 0.606 | 0.594 | 0.595 | 0.618 | 0.994 | — |
| Production warm | linux-6.12 | default | 8 | 15.090 | 14.890 | 14.808 | 14.989 | 16.674 | 33.648 | — |
| Production warm | linux-6.12 | all | 8 | 14.117 | 14.163 | 13.861 | 14.032 | 16.603 | 28.703 | — |
| Production warm | linux-6.12 | extension | 8 | 12.137 | 11.808 | 11.870 | 11.680 | 14.314 | 26.208 | — |
| Production warm | linux-6.12 | regex | 8 | 11.730 | 11.818 | 11.743 | 11.650 | 14.777 | 27.199 | — |
| Production warm | linux-6.12 | metadata | 8 | 35.808 | 35.948 | 35.763 | 35.656 | 39.683 | 71.988 | — |
| Production warm | linux-6.12 | sorted | 8 | 31.789 | 30.797 | 31.103 | 30.904 | 32.457 | 42.231 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.588 | 11.632 | 11.605 | 11.498 | 14.117 | 23.606 | — |
| Production warm | linux-6.12 | first | 8 | 0.633 | 0.624 | 0.639 | 0.612 | 0.669 | 2.628 | — |
| Production warm | linux-6.12 | startup | 8 | 0.610 | 0.590 | 0.593 | 0.585 | 0.618 | 1.015 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 29.117 | 29.653 | 28.624 | 27.375 | 31.312 | 61.715 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 29.373 | 26.833 | 22.541 | 29.916 | 24.702 | 44.269 | 41.969 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.175 | 16.820 | 16.461 | 16.380 | 17.538 | 28.527 | 38.451 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.336 | 16.373 | 16.321 | 16.328 | 18.436 | 28.812 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 39.563 | 40.184 | 39.858 | 40.282 | 40.736 | 80.100 | 52.948 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 25.885 | 25.943 | 25.075 | 25.000 | 27.330 | 43.954 | 38.504 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.786 | 19.695 | 17.441 | 17.397 | 21.129 | 30.560 | 38.888 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.658 | 0.626 | 0.644 | 0.607 | 0.701 | 1.491 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.607 | 0.587 | 0.607 | 0.598 | 0.631 | 1.008 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 11.060 | 11.103 | 11.236 | 11.300 | 13.667 | 26.725 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.350 | 8.464 | 8.508 | 8.293 | 9.141 | 16.502 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.597 | 7.558 | 7.578 | 7.513 | 8.733 | 15.087 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.614 | 7.698 | 7.603 | 7.579 | 9.271 | 15.660 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.927 | 13.127 | 13.112 | 13.178 | 14.625 | 28.083 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.313 | 14.458 | 14.299 | 14.822 | 15.357 | 20.811 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.529 | 7.498 | 7.415 | 7.451 | 8.537 | 14.496 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.626 | 0.638 | 0.626 | 0.591 | 0.672 | 2.665 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.595 | 0.588 | 0.614 | 0.585 | 0.624 | 0.990 | — |
| Production cold | linux-6.12 | default | 1 | 485.624 | 486.442 | 499.492 | 493.831 | 511.755 | 587.997 | — |
| Production cold | linux-6.12 | all | 1 | 495.070 | 492.912 | 490.243 | 503.067 | 499.205 | 554.623 | 532.929 |
| Production cold | linux-6.12 | extension | 1 | 552.769 | 521.631 | 577.862 | 542.596 | 520.303 | 560.457 | 615.651 |
| Production cold | linux-6.12 | regex | 1 | 482.787 | 484.979 | 492.691 | 491.247 | 494.296 | 527.571 | — |
| Production cold | linux-6.12 | metadata | 1 | 671.803 | 678.465 | 676.061 | 665.386 | 706.482 | 821.566 | 707.328 |
| Production cold | linux-6.12 | sorted | 1 | 510.303 | 519.881 | 513.137 | 524.815 | 529.589 | 552.707 | 534.075 |
| Production cold | linux-6.12 | traversal-only | 1 | 480.377 | 498.312 | 481.426 | 499.223 | 501.303 | 518.179 | 527.803 |
| Production cold | linux-6.12 | first | 1 | 7.355 | 6.794 | 7.571 | 7.120 | 8.530 | 13.942 | — |
| Production cold | linux-6.12 | startup | 1 | 6.813 | 6.412 | 6.733 | 6.612 | 8.049 | 12.371 | — |
| Production cold | linux-6.12 | default | 8 | 86.122 | 85.850 | 87.028 | 86.772 | 89.515 | 114.412 | — |
| Production cold | linux-6.12 | all | 8 | 84.392 | 84.672 | 87.347 | 85.419 | 86.324 | 104.099 | — |
| Production cold | linux-6.12 | extension | 8 | 84.234 | 83.260 | 83.527 | 83.474 | 84.726 | 100.359 | — |
| Production cold | linux-6.12 | regex | 8 | 82.935 | 82.516 | 84.190 | 82.857 | 85.061 | 100.706 | — |
| Production cold | linux-6.12 | metadata | 8 | 142.893 | 141.507 | 142.980 | 142.084 | 146.634 | 191.643 | — |
| Production cold | linux-6.12 | sorted | 8 | 107.873 | 106.819 | 107.691 | 106.743 | 110.979 | 129.472 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 83.669 | 82.474 | 83.907 | 82.843 | 85.145 | 97.754 | — |
| Production cold | linux-6.12 | first | 8 | 7.528 | 6.953 | 7.658 | 7.146 | 8.574 | 15.284 | — |
| Production cold | linux-6.12 | startup | 8 | 6.715 | 6.401 | 6.904 | 6.575 | 7.982 | 12.110 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 407.886 | 413.476 | 411.012 | 440.553 | 420.130 | 448.518 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 404.172 | 395.181 | 392.548 | 391.578 | 394.170 | 426.524 | 424.598 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 401.533 | 407.645 | 391.799 | 393.135 | 397.329 | 425.445 | 443.911 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 420.201 | 420.949 | 400.555 | 403.337 | 424.300 | 442.405 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 458.131 | 456.284 | 458.924 | 439.271 | 451.380 | 520.429 | 484.440 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 414.538 | 414.782 | 417.105 | 407.599 | 414.721 | 436.237 | 430.919 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 443.272 | 432.185 | 429.339 | 420.532 | 418.519 | 456.131 | 492.624 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.470 | 7.244 | 7.746 | 7.033 | 8.693 | 14.323 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.664 | 6.545 | 6.904 | 6.656 | 8.109 | 12.335 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 78.473 | 76.747 | 78.392 | 76.646 | 78.520 | 94.137 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 69.965 | 69.998 | 70.965 | 69.261 | 74.174 | 84.359 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 69.128 | 71.009 | 70.062 | 69.464 | 72.958 | 80.246 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 69.930 | 69.375 | 68.623 | 68.321 | 72.521 | 82.657 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 83.337 | 81.813 | 82.089 | 81.989 | 85.963 | 107.890 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 85.659 | 86.349 | 86.663 | 86.177 | 89.416 | 98.610 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 70.793 | 70.279 | 71.661 | 71.171 | 73.533 | 83.280 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.583 | 7.053 | 7.565 | 7.083 | 8.578 | 15.178 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.897 | 6.651 | 6.892 | 6.765 | 8.090 | 12.452 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.917 | 10.908 | 10.910 | 10.860 | 12.676 | 24.921 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.510 | 10.446 | 10.419 | 10.413 | 11.727 | 23.724 | 20.897 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.604 | 10.546 | 10.537 | 10.494 | 11.799 | 24.716 | 23.963 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.063 | 10.099 | 10.084 | 10.059 | 11.612 | 17.563 | 22.619 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.382 | 6.312 | 6.327 | 6.312 | 9.318 | 13.079 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.227 | 6.139 | 6.335 | 6.030 | 8.790 | 12.291 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.301 | 6.212 | 6.193 | 6.182 | 8.932 | 13.307 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.886 | 5.818 | 6.102 | 5.953 | 8.855 | 11.729 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 426.264 | 417.302 | 458.637 | 448.289 | 474.654 | 467.116 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 402.765 | 413.257 | 416.388 | 415.459 | 412.954 | 422.391 | 436.762 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 405.530 | 427.967 | 412.633 | 420.102 | 426.313 | 454.435 | 440.268 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 401.191 | 395.240 | 431.277 | 401.514 | 391.625 | 416.191 | 418.507 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.094 | 61.305 | 61.679 | 61.202 | 68.643 | 78.567 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 61.912 | 60.711 | 61.929 | 61.569 | 68.000 | 74.827 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 62.091 | 61.092 | 62.198 | 61.372 | 67.740 | 77.107 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.191 | 59.591 | 60.855 | 60.721 | 66.589 | 72.908 | — |
