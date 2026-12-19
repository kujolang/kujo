| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 36/36 | 35/36 |
| Synthetic cold | 32/36 | 30/36 | 31/36 | 34/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 34/36 | 34/36 | 36/36 |
| Production cold | 35/36 | 32/36 | 31/36 | 31/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 7/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.974 | 0.957 | 0.980 | 0.942 | 0.993 | 3.309 | — |
| Synthetic warm | kujo-source | all | 1 | 0.729 | 0.759 | 0.746 | 0.771 | 0.788 | 1.782 | 0.918 |
| Synthetic warm | kujo-source | extension | 1 | 0.750 | 0.744 | 0.748 | 0.725 | 0.794 | 1.988 | 0.948 |
| Synthetic warm | kujo-source | regex | 1 | 0.744 | 0.677 | 0.716 | 0.678 | 0.811 | 1.809 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.807 | 0.819 | 0.830 | 0.808 | 0.875 | 2.180 | 0.956 |
| Synthetic warm | kujo-source | sorted | 1 | 1.863 | 1.905 | 1.908 | 1.950 | 1.926 | 2.903 | 1.941 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.691 | 0.692 | 0.696 | 0.672 | 0.831 | 1.628 | 0.844 |
| Synthetic warm | kujo-source | first | 1 | 0.620 | 0.607 | 0.620 | 0.593 | 0.680 | 1.405 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.623 | 0.590 | 0.597 | 0.582 | 0.632 | 0.952 | — |
| Synthetic warm | kujo-source | default | 8 | 0.974 | 0.948 | 0.978 | 0.911 | 1.234 | 4.625 | — |
| Synthetic warm | kujo-source | all | 8 | 0.729 | 0.743 | 0.750 | 0.719 | 1.162 | 3.243 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.790 | 0.731 | 0.743 | 0.724 | 1.181 | 3.383 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.710 | 0.684 | 0.720 | 0.708 | 1.172 | 3.247 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.833 | 0.796 | 0.836 | 0.807 | 1.198 | 4.373 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.853 | 1.877 | 1.913 | 1.904 | 2.288 | 4.283 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.685 | 0.695 | 0.706 | 0.655 | 1.215 | 3.009 | — |
| Synthetic warm | kujo-source | first | 8 | 0.646 | 0.625 | 0.626 | 0.602 | 0.673 | 1.767 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.603 | 0.592 | 0.604 | 0.598 | 0.619 | 0.991 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.402 | 2.374 | 2.411 | 2.383 | 2.654 | 7.623 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.503 | 7.467 | 7.522 | 7.445 | 8.339 | 18.221 | 10.889 |
| Synthetic warm | generated-30000 | extension | 1 | 6.921 | 6.960 | 6.944 | 6.895 | 7.623 | 16.677 | 16.688 |
| Synthetic warm | generated-30000 | regex | 1 | 7.025 | 6.994 | 7.009 | 6.966 | 8.532 | 17.177 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 24.988 | 24.797 | 21.910 | 20.990 | 26.033 | 51.096 | 26.686 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.571 | 13.468 | 13.729 | 13.561 | 14.504 | 23.327 | 15.686 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.593 | 6.620 | 6.623 | 6.538 | 7.827 | 13.738 | 14.003 |
| Synthetic warm | generated-30000 | first | 1 | 0.592 | 0.608 | 0.617 | 0.597 | 0.639 | 1.521 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.599 | 0.592 | 0.593 | 0.589 | 0.625 | 0.972 | — |
| Synthetic warm | generated-30000 | default | 8 | 1.977 | 1.995 | 2.000 | 1.985 | 2.222 | 6.881 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.141 | 4.203 | 4.248 | 4.375 | 4.787 | 10.285 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.845 | 3.863 | 3.955 | 3.883 | 4.382 | 9.758 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.921 | 3.898 | 3.938 | 4.037 | 4.722 | 10.686 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.494 | 8.866 | 8.798 | 8.640 | 9.634 | 21.225 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.536 | 10.760 | 10.592 | 10.261 | 11.364 | 16.865 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.706 | 3.665 | 3.616 | 3.905 | 4.465 | 9.159 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.649 | 0.609 | 0.650 | 0.615 | 0.682 | 2.599 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.602 | 0.616 | 0.615 | 0.603 | 0.633 | 1.016 | — |
| Synthetic cold | kujo-source | default | 1 | 11.828 | 11.359 | 11.821 | 11.165 | 12.180 | 20.095 | — |
| Synthetic cold | kujo-source | all | 1 | 8.033 | 7.539 | 7.984 | 7.476 | 8.982 | 14.000 | 14.815 |
| Synthetic cold | kujo-source | extension | 1 | 8.108 | 7.587 | 8.210 | 7.714 | 9.407 | 14.991 | 16.427 |
| Synthetic cold | kujo-source | regex | 1 | 8.505 | 7.984 | 8.251 | 7.495 | 9.299 | 15.410 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.310 | 8.853 | 9.008 | 8.626 | 10.197 | 16.384 | 17.742 |
| Synthetic cold | kujo-source | sorted | 1 | 31.746 | 31.617 | 31.522 | 31.689 | 30.893 | 31.411 | 30.562 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.669 | 8.376 | 8.653 | 8.174 | 10.177 | 15.789 | 18.316 |
| Synthetic cold | kujo-source | first | 1 | 7.389 | 6.868 | 7.393 | 7.025 | 8.586 | 13.258 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.599 | 6.504 | 6.542 | 6.398 | 7.951 | 11.943 | — |
| Synthetic cold | kujo-source | default | 8 | 12.835 | 12.192 | 12.551 | 12.114 | 12.584 | 23.260 | — |
| Synthetic cold | kujo-source | all | 8 | 8.543 | 8.173 | 8.609 | 8.138 | 9.352 | 15.972 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.497 | 8.089 | 8.897 | 7.952 | 9.369 | 16.664 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.388 | 7.835 | 8.712 | 7.529 | 9.665 | 16.843 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.056 | 8.279 | 9.001 | 8.325 | 9.745 | 17.901 | — |
| Synthetic cold | kujo-source | sorted | 8 | 31.791 | 32.352 | 31.455 | 31.678 | 31.991 | 30.639 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.376 | 7.905 | 8.571 | 7.717 | 9.493 | 15.927 | — |
| Synthetic cold | kujo-source | first | 8 | 7.256 | 6.870 | 7.323 | 6.647 | 8.399 | 14.446 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.655 | 6.264 | 6.504 | 6.233 | 7.813 | 11.866 | — |
| Synthetic cold | generated-30000 | default | 1 | 32.695 | 32.368 | 33.170 | 32.925 | 33.134 | 44.638 | — |
| Synthetic cold | generated-30000 | all | 1 | 62.917 | 63.296 | 64.342 | 63.339 | 66.133 | 79.539 | 77.407 |
| Synthetic cold | generated-30000 | extension | 1 | 68.334 | 69.481 | 66.381 | 67.047 | 69.041 | 83.398 | 86.636 |
| Synthetic cold | generated-30000 | regex | 1 | 68.299 | 73.150 | 67.973 | 64.802 | 70.878 | 86.632 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 141.718 | 144.031 | 139.062 | 139.851 | 143.357 | 179.516 | 152.310 |
| Synthetic cold | generated-30000 | sorted | 1 | 88.906 | 90.222 | 86.681 | 89.755 | 85.706 | 95.537 | 85.327 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 63.529 | 62.939 | 65.787 | 61.950 | 65.552 | 74.068 | 81.824 |
| Synthetic cold | generated-30000 | first | 1 | 7.123 | 6.937 | 7.165 | 6.706 | 8.643 | 13.958 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.392 | 6.481 | 6.553 | 6.239 | 7.836 | 11.916 | — |
| Synthetic cold | generated-30000 | default | 8 | 17.310 | 16.831 | 17.322 | 16.912 | 17.297 | 28.161 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.674 | 16.925 | 17.842 | 17.127 | 18.471 | 28.108 | — |
| Synthetic cold | generated-30000 | extension | 8 | 17.188 | 16.570 | 17.627 | 16.994 | 18.205 | 28.405 | — |
| Synthetic cold | generated-30000 | regex | 8 | 17.141 | 16.594 | 17.261 | 16.788 | 18.604 | 29.789 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.039 | 42.825 | 43.370 | 42.568 | 45.046 | 61.318 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.354 | 40.261 | 40.061 | 40.358 | 42.316 | 47.120 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 16.923 | 16.325 | 17.010 | 16.343 | 18.069 | 26.666 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.227 | 6.614 | 7.312 | 6.701 | 8.458 | 14.642 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.614 | 6.258 | 6.429 | 6.245 | 7.761 | 11.906 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.456 | 52.622 | 52.898 | 52.966 | 59.747 | 175.732 | — |
| Million entries warm | generated-1000000 | all | 1 | 238.236 | 237.141 | 236.185 | 237.773 | 265.731 | 531.986 | 336.748 |
| Million entries warm | generated-1000000 | extension | 1 | 219.193 | 220.283 | 219.714 | 218.388 | 241.311 | 487.739 | 529.982 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 207.977 | 209.024 | 208.672 | 208.129 | 242.293 | 397.518 | 440.326 |
| Million entries warm | generated-1000000 | default | 8 | 23.872 | 23.573 | 23.400 | 23.451 | 27.205 | 78.902 | — |
| Million entries warm | generated-1000000 | all | 8 | 223.348 | 223.023 | 102.719 | 103.429 | 120.155 | 211.836 | — |
| Million entries warm | generated-1000000 | extension | 8 | 91.857 | 91.516 | 91.913 | 90.637 | 102.922 | 193.048 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 85.471 | 85.271 | 88.715 | 86.467 | 103.161 | 163.729 | — |
| Production warm | linux-6.12 | default | 1 | 40.369 | 40.592 | 40.674 | 40.637 | 43.591 | 88.139 | — |
| Production warm | linux-6.12 | all | 1 | 35.658 | 35.646 | 36.066 | 35.551 | 40.096 | 80.051 | 56.919 |
| Production warm | linux-6.12 | extension | 1 | 31.798 | 32.069 | 31.449 | 32.029 | 35.030 | 58.942 | 71.073 |
| Production warm | linux-6.12 | regex | 1 | 30.784 | 30.849 | 31.425 | 30.890 | 37.440 | 58.384 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.218 | 117.169 | 117.142 | 116.646 | 123.893 | 225.986 | 138.154 |
| Production warm | linux-6.12 | sorted | 1 | 49.972 | 50.821 | 50.227 | 50.166 | 54.454 | 91.837 | 68.961 |
| Production warm | linux-6.12 | traversal-only | 1 | 31.370 | 31.426 | 30.958 | 31.988 | 35.453 | 55.433 | 63.066 |
| Production warm | linux-6.12 | first | 1 | 0.679 | 0.643 | 0.654 | 0.618 | 0.704 | 1.468 | — |
| Production warm | linux-6.12 | startup | 1 | 0.596 | 0.595 | 0.614 | 0.607 | 0.626 | 1.026 | — |
| Production warm | linux-6.12 | default | 8 | 16.259 | 16.146 | 16.084 | 16.165 | 18.337 | 35.437 | — |
| Production warm | linux-6.12 | all | 8 | 13.641 | 13.549 | 14.085 | 14.201 | 15.943 | 29.308 | — |
| Production warm | linux-6.12 | extension | 8 | 11.929 | 12.522 | 12.144 | 11.876 | 14.508 | 25.332 | — |
| Production warm | linux-6.12 | regex | 8 | 12.035 | 11.983 | 12.040 | 11.896 | 14.596 | 27.493 | — |
| Production warm | linux-6.12 | metadata | 8 | 37.009 | 37.035 | 36.911 | 36.912 | 40.387 | 73.217 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.809 | 30.402 | 31.177 | 31.690 | 32.824 | 44.117 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 13.068 | 12.502 | 12.915 | 13.218 | 16.023 | 25.614 | — |
| Production warm | linux-6.12 | first | 8 | 0.692 | 0.780 | 0.677 | 0.674 | 0.775 | 3.096 | — |
| Production warm | linux-6.12 | startup | 8 | 0.665 | 0.654 | 0.757 | 0.715 | 0.716 | 1.205 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 26.295 | 25.845 | 25.775 | 25.409 | 29.955 | 53.905 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.682 | 18.591 | 19.375 | 19.582 | 20.641 | 38.709 | 33.421 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 18.099 | 17.825 | 17.018 | 17.365 | 18.811 | 29.754 | 39.199 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.668 | 16.618 | 16.482 | 16.332 | 18.615 | 29.214 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 43.434 | 43.261 | 42.749 | 40.791 | 46.319 | 86.268 | 57.537 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 29.093 | 33.197 | 26.724 | 25.119 | 29.972 | 48.907 | 43.408 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.433 | 16.360 | 16.380 | 16.298 | 18.261 | 27.524 | 35.714 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.617 | 0.623 | 0.647 | 0.604 | 0.658 | 1.445 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.595 | 0.590 | 0.635 | 0.603 | 0.618 | 1.014 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 11.811 | 11.984 | 12.266 | 11.718 | 13.948 | 26.750 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.387 | 8.594 | 8.515 | 8.524 | 9.799 | 16.705 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.572 | 7.481 | 7.414 | 7.538 | 8.563 | 15.548 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.408 | 7.527 | 7.544 | 7.522 | 8.634 | 15.852 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.928 | 13.730 | 13.369 | 13.483 | 15.236 | 28.783 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.238 | 15.280 | 15.095 | 15.088 | 15.875 | 22.373 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.590 | 7.559 | 7.504 | 7.523 | 8.717 | 14.725 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.636 | 0.633 | 0.629 | 0.605 | 0.685 | 1.885 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.613 | 0.600 | 0.617 | 0.593 | 0.631 | 1.023 | — |
| Production cold | linux-6.12 | default | 1 | 502.070 | 499.586 | 499.160 | 499.678 | 508.419 | 595.562 | — |
| Production cold | linux-6.12 | all | 1 | 492.594 | 501.854 | 499.185 | 507.849 | 500.291 | 546.931 | 526.951 |
| Production cold | linux-6.12 | extension | 1 | 522.885 | 513.433 | 523.044 | 504.814 | 510.252 | 546.994 | 581.270 |
| Production cold | linux-6.12 | regex | 1 | 499.066 | 490.050 | 505.756 | 502.703 | 531.715 | 535.984 | — |
| Production cold | linux-6.12 | metadata | 1 | 675.111 | 676.056 | 671.652 | 671.721 | 685.142 | 828.531 | 713.132 |
| Production cold | linux-6.12 | sorted | 1 | 521.867 | 522.839 | 542.651 | 539.671 | 539.117 | 585.709 | 559.940 |
| Production cold | linux-6.12 | traversal-only | 1 | 499.599 | 494.525 | 495.279 | 499.709 | 508.777 | 529.124 | 550.086 |
| Production cold | linux-6.12 | first | 1 | 7.409 | 6.860 | 7.455 | 6.984 | 8.594 | 14.062 | — |
| Production cold | linux-6.12 | startup | 1 | 6.708 | 6.497 | 6.622 | 6.438 | 7.987 | 12.107 | — |
| Production cold | linux-6.12 | default | 8 | 91.867 | 89.518 | 95.587 | 92.623 | 99.257 | 122.412 | — |
| Production cold | linux-6.12 | all | 8 | 86.003 | 84.886 | 86.491 | 84.644 | 87.528 | 103.728 | — |
| Production cold | linux-6.12 | extension | 8 | 84.202 | 83.464 | 84.682 | 84.187 | 85.522 | 100.044 | — |
| Production cold | linux-6.12 | regex | 8 | 84.191 | 83.102 | 84.423 | 83.207 | 85.681 | 100.100 | — |
| Production cold | linux-6.12 | metadata | 8 | 141.183 | 141.247 | 142.448 | 141.795 | 145.363 | 185.311 | — |
| Production cold | linux-6.12 | sorted | 8 | 108.563 | 107.734 | 108.095 | 107.871 | 111.118 | 126.637 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 84.971 | 84.189 | 84.874 | 84.287 | 85.877 | 98.851 | — |
| Production cold | linux-6.12 | first | 8 | 7.264 | 6.793 | 7.373 | 6.656 | 8.365 | 14.544 | — |
| Production cold | linux-6.12 | startup | 8 | 6.499 | 6.196 | 6.507 | 6.156 | 7.830 | 12.038 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 421.880 | 439.664 | 444.349 | 443.885 | 442.621 | 481.606 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 383.394 | 379.511 | 384.602 | 381.999 | 386.121 | 415.439 | 403.244 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 379.341 | 378.474 | 382.131 | 385.842 | 384.243 | 403.720 | 415.515 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 389.066 | 383.827 | 390.990 | 383.536 | 393.406 | 403.280 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 429.854 | 429.442 | 438.920 | 428.637 | 439.865 | 490.952 | 454.004 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 429.370 | 436.739 | 437.939 | 428.061 | 430.384 | 458.007 | 459.979 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 388.215 | 393.286 | 387.589 | 387.516 | 389.158 | 402.431 | 425.639 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.419 | 6.818 | 7.376 | 6.795 | 8.931 | 13.552 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.705 | 6.629 | 6.784 | 6.338 | 8.133 | 12.284 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 75.954 | 76.236 | 78.883 | 77.943 | 77.701 | 91.203 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 68.474 | 68.295 | 68.730 | 67.681 | 70.374 | 80.313 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 69.318 | 69.912 | 70.234 | 69.406 | 72.461 | 81.762 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 70.730 | 70.014 | 69.718 | 69.389 | 72.955 | 84.663 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 82.412 | 80.835 | 81.547 | 81.334 | 83.425 | 104.340 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 83.621 | 84.029 | 83.224 | 82.955 | 85.236 | 95.794 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 69.637 | 68.371 | 70.414 | 68.480 | 71.207 | 80.070 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.534 | 7.026 | 7.551 | 7.034 | 8.577 | 14.991 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.851 | 6.926 | 6.940 | 6.660 | 8.329 | 12.066 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.958 | 10.806 | 10.932 | 10.898 | 12.774 | 25.326 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.470 | 10.419 | 10.453 | 10.392 | 11.742 | 23.926 | 20.973 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.571 | 10.529 | 10.534 | 10.470 | 11.812 | 24.515 | 24.005 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.151 | 10.121 | 10.125 | 10.055 | 11.669 | 17.683 | 22.600 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.416 | 6.370 | 6.397 | 6.388 | 9.479 | 13.512 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.037 | 6.158 | 6.098 | 6.271 | 8.893 | 12.270 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.281 | 6.533 | 6.212 | 6.263 | 8.989 | 13.438 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.886 | 5.920 | 5.827 | 5.801 | 8.734 | 11.565 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 388.571 | 393.124 | 397.522 | 395.632 | 403.089 | 418.776 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 389.785 | 393.584 | 390.720 | 391.097 | 392.835 | 414.471 | 419.280 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 387.588 | 390.556 | 393.999 | 388.249 | 392.117 | 416.396 | 428.103 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 396.076 | 385.756 | 424.748 | 459.036 | 428.426 | 406.519 | 445.741 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.078 | 60.917 | 61.523 | 60.605 | 68.455 | 77.308 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 60.306 | 59.914 | 60.412 | 59.538 | 65.968 | 73.550 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 61.638 | 61.150 | 61.925 | 61.173 | 67.204 | 76.953 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.567 | 60.599 | 61.638 | 61.022 | 67.667 | 73.659 | — |
