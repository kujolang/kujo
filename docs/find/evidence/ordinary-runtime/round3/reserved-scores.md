| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 31/36 | 33/36 | 30/36 | 33/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 35/36 | 35/36 |
| Production cold | 32/36 | 30/36 | 30/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 7/8 | 6/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.062 | 0.987 | 0.989 | 0.954 | 1.023 | 3.386 | — |
| Synthetic warm | kujo-source | all | 1 | 0.971 | 0.782 | 0.764 | 0.707 | 0.817 | 1.905 | 0.916 |
| Synthetic warm | kujo-source | extension | 1 | 0.776 | 0.756 | 0.766 | 0.732 | 0.844 | 2.083 | 0.947 |
| Synthetic warm | kujo-source | regex | 1 | 0.702 | 0.682 | 0.741 | 0.693 | 0.815 | 1.843 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.837 | 0.849 | 0.846 | 0.816 | 0.905 | 2.244 | 1.019 |
| Synthetic warm | kujo-source | sorted | 1 | 1.935 | 1.921 | 1.957 | 1.932 | 2.004 | 2.992 | 1.992 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.685 | 0.704 | 0.728 | 0.706 | 0.876 | 1.719 | 0.874 |
| Synthetic warm | kujo-source | first | 1 | 0.692 | 0.632 | 0.651 | 0.631 | 0.736 | 1.452 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.633 | 0.613 | 0.636 | 0.612 | 0.657 | 1.042 | — |
| Synthetic warm | kujo-source | default | 8 | 1.006 | 0.996 | 1.004 | 0.967 | 1.358 | 5.500 | — |
| Synthetic warm | kujo-source | all | 8 | 0.799 | 0.749 | 0.785 | 0.756 | 1.293 | 3.302 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.809 | 0.775 | 0.780 | 0.766 | 1.173 | 3.457 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.729 | 0.715 | 0.720 | 0.701 | 1.142 | 3.378 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.874 | 0.861 | 0.874 | 0.845 | 1.307 | 4.479 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.941 | 1.938 | 1.944 | 1.982 | 2.378 | 5.281 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.707 | 0.702 | 0.742 | 0.737 | 1.231 | 4.147 | — |
| Synthetic warm | kujo-source | first | 8 | 0.646 | 0.638 | 0.652 | 0.627 | 0.725 | 2.938 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.639 | 0.596 | 0.630 | 0.601 | 0.647 | 1.055 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.494 | 2.506 | 2.483 | 2.504 | 2.780 | 7.922 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.880 | 7.799 | 7.746 | 7.772 | 8.716 | 19.218 | 11.305 |
| Synthetic warm | generated-30000 | extension | 1 | 7.111 | 7.109 | 7.220 | 7.193 | 7.874 | 17.337 | 16.927 |
| Synthetic warm | generated-30000 | regex | 1 | 7.212 | 7.161 | 7.328 | 7.220 | 8.929 | 18.111 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 36.444 | 36.405 | 36.509 | 36.473 | 38.987 | 62.790 | 39.779 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.449 | 14.747 | 14.487 | 14.582 | 15.677 | 24.834 | 16.425 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.790 | 6.734 | 6.909 | 6.889 | 8.169 | 14.441 | 14.283 |
| Synthetic warm | generated-30000 | first | 1 | 0.655 | 0.636 | 0.656 | 0.630 | 0.731 | 1.674 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.622 | 0.617 | 0.662 | 0.636 | 0.686 | 1.091 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.167 | 2.153 | 2.220 | 2.118 | 2.370 | 7.277 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.692 | 4.729 | 4.635 | 4.650 | 5.178 | 11.857 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.242 | 4.362 | 4.265 | 4.211 | 4.907 | 11.548 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.255 | 4.123 | 4.368 | 4.083 | 5.107 | 11.962 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 12.484 | 12.338 | 11.826 | 11.633 | 12.991 | 23.957 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.752 | 11.447 | 11.815 | 11.487 | 11.931 | 18.249 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.809 | 3.814 | 3.762 | 4.102 | 4.419 | 8.843 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.645 | 0.635 | 0.657 | 0.637 | 0.746 | 2.681 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.636 | 0.617 | 0.643 | 0.593 | 0.658 | 1.030 | — |
| Synthetic cold | kujo-source | default | 1 | 12.273 | 10.857 | 12.217 | 11.194 | 13.438 | 22.093 | — |
| Synthetic cold | kujo-source | all | 1 | 10.128 | 9.423 | 10.431 | 9.314 | 11.339 | 18.576 | 18.816 |
| Synthetic cold | kujo-source | extension | 1 | 10.629 | 9.340 | 10.533 | 9.650 | 11.741 | 20.216 | 19.018 |
| Synthetic cold | kujo-source | regex | 1 | 10.028 | 9.135 | 10.419 | 9.271 | 11.517 | 19.253 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.258 | 9.602 | 11.071 | 10.866 | 11.353 | 20.112 | 19.387 |
| Synthetic cold | kujo-source | sorted | 1 | 32.825 | 32.657 | 32.755 | 32.408 | 32.213 | 32.527 | 31.492 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.345 | 8.635 | 10.502 | 9.223 | 10.564 | 17.392 | 18.901 |
| Synthetic cold | kujo-source | first | 1 | 8.072 | 7.394 | 8.421 | 7.564 | 9.167 | 16.301 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.669 | 6.557 | 7.125 | 6.727 | 8.224 | 13.250 | — |
| Synthetic cold | kujo-source | default | 8 | 12.842 | 12.176 | 13.102 | 12.057 | 12.783 | 24.560 | — |
| Synthetic cold | kujo-source | all | 8 | 9.771 | 8.612 | 9.770 | 8.829 | 10.435 | 18.566 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.840 | 8.836 | 10.082 | 8.722 | 10.185 | 20.132 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.457 | 8.613 | 9.725 | 8.642 | 10.298 | 19.710 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.386 | 9.340 | 10.474 | 9.225 | 10.536 | 20.705 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.908 | 33.249 | 33.441 | 33.502 | 33.476 | 33.367 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.464 | 9.300 | 11.759 | 10.034 | 11.390 | 20.817 | — |
| Synthetic cold | kujo-source | first | 8 | 8.273 | 7.752 | 8.693 | 8.042 | 9.441 | 18.053 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.492 | 6.959 | 7.583 | 7.062 | 9.370 | 14.894 | — |
| Synthetic cold | generated-30000 | default | 1 | 39.996 | 40.293 | 39.647 | 41.429 | 40.966 | 56.468 | — |
| Synthetic cold | generated-30000 | all | 1 | 80.977 | 82.511 | 85.033 | 79.874 | 82.752 | 103.549 | 97.162 |
| Synthetic cold | generated-30000 | extension | 1 | 82.895 | 79.115 | 82.813 | 82.605 | 83.948 | 100.067 | 98.095 |
| Synthetic cold | generated-30000 | regex | 1 | 84.354 | 82.546 | 79.127 | 82.596 | 86.869 | 106.417 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 156.536 | 156.301 | 159.639 | 160.030 | 160.401 | 199.873 | 182.728 |
| Synthetic cold | generated-30000 | sorted | 1 | 100.274 | 118.715 | 102.502 | 104.548 | 115.094 | 114.556 | 105.000 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 81.714 | 87.892 | 82.071 | 81.667 | 82.238 | 96.242 | 98.053 |
| Synthetic cold | generated-30000 | first | 1 | 8.931 | 8.449 | 9.350 | 7.974 | 11.134 | 17.963 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.202 | 6.663 | 7.401 | 7.243 | 8.759 | 13.969 | — |
| Synthetic cold | generated-30000 | default | 8 | 23.279 | 22.460 | 22.462 | 22.261 | 23.406 | 36.727 | — |
| Synthetic cold | generated-30000 | all | 8 | 24.466 | 22.324 | 21.762 | 22.039 | 23.487 | 35.775 | — |
| Synthetic cold | generated-30000 | extension | 8 | 23.805 | 22.969 | 24.134 | 22.513 | 23.141 | 38.055 | — |
| Synthetic cold | generated-30000 | regex | 8 | 21.267 | 20.485 | 22.126 | 19.970 | 22.554 | 35.393 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 46.719 | 47.124 | 48.201 | 47.037 | 49.110 | 68.558 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 43.365 | 43.248 | 44.219 | 44.015 | 45.998 | 50.577 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 20.687 | 19.355 | 21.939 | 20.535 | 20.703 | 31.285 | — |
| Synthetic cold | generated-30000 | first | 8 | 8.416 | 7.703 | 9.005 | 7.668 | 9.947 | 18.133 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.219 | 6.922 | 7.394 | 7.090 | 8.536 | 14.495 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.487 | 53.806 | 53.580 | 53.381 | 60.772 | 178.097 | — |
| Million entries warm | generated-1000000 | all | 1 | 241.676 | 240.613 | 241.889 | 242.368 | 272.583 | 550.998 | 343.344 |
| Million entries warm | generated-1000000 | extension | 1 | 223.619 | 222.446 | 226.316 | 227.174 | 245.902 | 492.410 | 530.789 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 210.704 | 210.183 | 213.150 | 214.075 | 242.480 | 401.561 | 441.535 |
| Million entries warm | generated-1000000 | default | 8 | 23.906 | 24.190 | 24.177 | 23.977 | 27.231 | 80.048 | — |
| Million entries warm | generated-1000000 | all | 8 | 227.350 | 209.210 | 119.115 | 106.098 | 130.727 | 211.350 | — |
| Million entries warm | generated-1000000 | extension | 8 | 94.042 | 93.564 | 95.756 | 95.204 | 107.220 | 197.949 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.784 | 89.620 | 89.455 | 91.112 | 104.764 | 163.683 | — |
| Production warm | linux-6.12 | default | 1 | 40.402 | 40.338 | 40.154 | 40.562 | 43.392 | 87.897 | — |
| Production warm | linux-6.12 | all | 1 | 36.338 | 36.048 | 35.709 | 35.694 | 40.126 | 80.685 | 56.539 |
| Production warm | linux-6.12 | extension | 1 | 34.032 | 33.851 | 35.072 | 34.964 | 37.279 | 59.966 | 73.593 |
| Production warm | linux-6.12 | regex | 1 | 33.884 | 33.634 | 34.502 | 34.430 | 39.601 | 61.924 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.139 | 117.623 | 117.492 | 118.383 | 124.829 | 227.638 | 138.781 |
| Production warm | linux-6.12 | sorted | 1 | 51.610 | 51.178 | 51.241 | 51.040 | 55.119 | 91.894 | 68.943 |
| Production warm | linux-6.12 | traversal-only | 1 | 33.005 | 33.087 | 33.684 | 33.531 | 37.848 | 58.498 | 66.202 |
| Production warm | linux-6.12 | first | 1 | 0.661 | 0.629 | 0.654 | 0.623 | 0.675 | 1.463 | — |
| Production warm | linux-6.12 | startup | 1 | 0.614 | 0.625 | 0.617 | 0.616 | 0.634 | 1.001 | — |
| Production warm | linux-6.12 | default | 8 | 15.255 | 15.001 | 15.101 | 15.251 | 16.624 | 34.484 | — |
| Production warm | linux-6.12 | all | 8 | 14.007 | 14.290 | 14.076 | 14.387 | 16.394 | 29.302 | — |
| Production warm | linux-6.12 | extension | 8 | 12.100 | 12.183 | 12.383 | 12.335 | 14.690 | 26.502 | — |
| Production warm | linux-6.12 | regex | 8 | 12.244 | 12.162 | 12.314 | 12.628 | 15.323 | 27.770 | — |
| Production warm | linux-6.12 | metadata | 8 | 36.699 | 36.148 | 36.149 | 36.130 | 40.202 | 72.254 | — |
| Production warm | linux-6.12 | sorted | 8 | 31.375 | 30.598 | 30.315 | 31.008 | 33.834 | 43.669 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.128 | 12.350 | 12.205 | 13.032 | 14.945 | 24.653 | — |
| Production warm | linux-6.12 | first | 8 | 0.799 | 0.663 | 0.784 | 0.702 | 0.746 | 3.134 | — |
| Production warm | linux-6.12 | startup | 8 | 0.726 | 0.714 | 0.692 | 0.635 | 0.729 | 1.169 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 29.242 | 28.563 | 27.788 | 27.226 | 32.221 | 57.751 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 20.509 | 19.892 | 20.530 | 19.693 | 22.211 | 40.354 | 34.788 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.948 | 17.859 | 18.272 | 18.594 | 18.832 | 29.841 | 39.853 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.919 | 18.247 | 18.319 | 18.141 | 20.697 | 30.915 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 47.351 | 47.056 | 47.553 | 47.458 | 50.119 | 89.334 | 61.086 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 29.580 | 29.706 | 29.511 | 29.392 | 31.047 | 48.709 | 41.894 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.077 | 16.635 | 16.604 | 16.802 | 18.911 | 28.141 | 36.283 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.636 | 0.637 | 0.635 | 0.610 | 0.691 | 1.468 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.614 | 0.601 | 0.634 | 0.607 | 0.657 | 1.019 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.196 | 11.720 | 12.083 | 11.721 | 13.877 | 26.927 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.685 | 8.649 | 8.802 | 8.633 | 9.706 | 17.715 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.831 | 7.647 | 7.839 | 7.734 | 9.002 | 15.978 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.783 | 7.831 | 7.860 | 7.822 | 8.987 | 16.029 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 14.667 | 13.959 | 13.847 | 13.684 | 15.549 | 31.390 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.270 | 15.869 | 15.829 | 16.324 | 17.141 | 22.492 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.139 | 7.974 | 8.015 | 7.978 | 9.087 | 15.137 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.657 | 0.627 | 0.662 | 0.636 | 0.717 | 2.760 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.644 | 0.627 | 0.632 | 0.653 | 0.651 | 1.085 | — |
| Production cold | linux-6.12 | default | 1 | 673.225 | 689.810 | 666.742 | 717.800 | 703.004 | 818.099 | — |
| Production cold | linux-6.12 | all | 1 | 745.138 | 702.269 | 656.958 | 665.953 | 708.457 | 767.002 | 718.291 |
| Production cold | linux-6.12 | extension | 1 | 656.866 | 646.511 | 670.201 | 662.423 | 660.048 | 711.650 | 741.004 |
| Production cold | linux-6.12 | regex | 1 | 636.813 | 660.865 | 623.700 | 621.597 | 650.339 | 702.721 | — |
| Production cold | linux-6.12 | metadata | 1 | 803.796 | 797.998 | 808.098 | 799.089 | 835.201 | 1011.200 | 873.191 |
| Production cold | linux-6.12 | sorted | 1 | 649.945 | 655.600 | 660.411 | 650.767 | 656.050 | 719.091 | 673.602 |
| Production cold | linux-6.12 | traversal-only | 1 | 614.990 | 615.326 | 618.291 | 606.282 | 639.353 | 679.655 | 660.851 |
| Production cold | linux-6.12 | first | 1 | 7.999 | 7.202 | 8.231 | 7.356 | 9.301 | 15.776 | — |
| Production cold | linux-6.12 | startup | 1 | 6.982 | 6.620 | 7.023 | 6.803 | 8.575 | 13.847 | — |
| Production cold | linux-6.12 | default | 8 | 91.081 | 90.085 | 91.755 | 89.812 | 94.759 | 120.414 | — |
| Production cold | linux-6.12 | all | 8 | 87.765 | 87.624 | 88.391 | 87.534 | 90.466 | 105.951 | — |
| Production cold | linux-6.12 | extension | 8 | 88.459 | 88.598 | 88.976 | 86.617 | 90.302 | 106.060 | — |
| Production cold | linux-6.12 | regex | 8 | 87.801 | 87.323 | 87.830 | 86.714 | 90.994 | 106.316 | — |
| Production cold | linux-6.12 | metadata | 8 | 146.298 | 147.726 | 147.036 | 147.624 | 152.427 | 194.958 | — |
| Production cold | linux-6.12 | sorted | 8 | 117.835 | 114.974 | 117.587 | 118.272 | 119.117 | 134.787 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 91.279 | 88.633 | 90.644 | 89.940 | 92.996 | 106.598 | — |
| Production cold | linux-6.12 | first | 8 | 8.047 | 7.285 | 8.211 | 7.279 | 9.157 | 16.899 | — |
| Production cold | linux-6.12 | startup | 8 | 6.770 | 6.584 | 6.906 | 6.673 | 8.356 | 13.426 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 545.741 | 552.805 | 558.715 | 553.084 | 561.434 | 614.239 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 535.131 | 532.730 | 523.913 | 533.161 | 525.871 | 575.862 | 553.667 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 608.579 | 644.049 | 660.963 | 667.356 | 644.512 | 690.202 | 673.289 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 675.960 | 669.319 | 651.574 | 644.945 | 690.049 | 696.655 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 681.598 | 707.364 | 692.950 | 739.590 | 788.385 | 763.796 | 707.506 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 597.185 | 616.084 | 617.501 | 621.502 | 575.628 | 600.966 | 601.302 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 523.111 | 527.620 | 532.941 | 528.408 | 550.702 | 575.780 | 557.726 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.273 | 7.674 | 8.486 | 7.624 | 9.620 | 16.193 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.232 | 6.846 | 7.267 | 7.151 | 8.809 | 14.134 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 86.748 | 85.974 | 86.777 | 85.632 | 85.677 | 105.166 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 82.983 | 83.325 | 80.479 | 80.717 | 83.730 | 96.356 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 81.786 | 80.643 | 78.578 | 77.410 | 83.027 | 95.713 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 86.237 | 89.039 | 88.725 | 87.575 | 87.024 | 101.202 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 103.273 | 103.018 | 102.812 | 101.692 | 108.650 | 130.805 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 98.772 | 100.733 | 99.236 | 97.844 | 100.573 | 117.474 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 83.891 | 81.775 | 83.115 | 82.161 | 84.644 | 94.916 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.736 | 7.874 | 8.996 | 7.944 | 9.837 | 18.203 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.630 | 7.191 | 7.756 | 7.206 | 9.636 | 14.801 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.971 | 12.184 | 11.723 | 11.557 | 13.384 | 26.826 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.067 | 11.058 | 11.420 | 11.240 | 12.571 | 25.745 | 22.116 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.756 | 11.575 | 11.635 | 11.353 | 13.186 | 27.221 | 25.598 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.907 | 10.929 | 10.787 | 10.758 | 12.607 | 19.332 | 23.859 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.649 | 6.808 | 6.885 | 6.908 | 10.017 | 14.159 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.430 | 6.341 | 6.617 | 6.672 | 9.511 | 12.950 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.441 | 6.461 | 6.747 | 6.726 | 9.586 | 13.967 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.971 | 5.952 | 6.081 | 6.040 | 9.090 | 11.082 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 390.632 | 490.155 | 493.003 | 463.211 | 476.103 | 505.182 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 395.201 | 399.236 | 424.748 | 425.588 | 402.797 | 422.160 | 455.314 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 398.476 | 395.136 | 390.808 | 396.774 | 401.104 | 423.800 | 425.158 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 398.430 | 397.523 | 400.819 | 397.594 | 401.216 | 418.862 | 418.745 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 64.214 | 63.353 | 64.742 | 63.249 | 71.457 | 83.123 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 62.763 | 61.613 | 62.952 | 62.604 | 68.672 | 77.780 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 61.677 | 60.545 | 61.803 | 60.821 | 67.056 | 77.126 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 60.991 | 59.996 | 61.872 | 60.597 | 66.712 | 74.956 | — |
