| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 26/36 | 33/36 |
| Synthetic cold | 21/36 | 31/36 | 8/36 | 11/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 30/36 | 32/36 | 29/36 | 31/36 |
| Production cold | 21/36 | 22/36 | 13/36 | 13/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 5/8 | 5/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.354 | 1.316 | 1.421 | 1.337 | 1.291 | 3.895 | — |
| Synthetic warm | kujo-source | all | 1 | 0.996 | 0.966 | 1.067 | 1.000 | 1.078 | 2.379 | 1.183 |
| Synthetic warm | kujo-source | extension | 1 | 1.006 | 0.968 | 1.089 | 0.979 | 1.140 | 2.594 | 1.286 |
| Synthetic warm | kujo-source | regex | 1 | 0.963 | 0.884 | 0.988 | 0.917 | 1.045 | 2.298 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.169 | 1.142 | 1.206 | 1.143 | 1.263 | 2.968 | 1.393 |
| Synthetic warm | kujo-source | sorted | 1 | 2.369 | 2.352 | 2.444 | 2.355 | 2.444 | 3.706 | 2.437 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.941 | 0.906 | 0.997 | 0.921 | 1.108 | 2.196 | 1.159 |
| Synthetic warm | kujo-source | first | 1 | 0.780 | 0.785 | 0.863 | 0.793 | 0.854 | 1.754 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.739 | 0.731 | 0.765 | 0.721 | 0.799 | 1.355 | — |
| Synthetic warm | kujo-source | default | 8 | 1.411 | 1.356 | 1.753 | 1.659 | 1.648 | 5.243 | — |
| Synthetic warm | kujo-source | all | 8 | 1.005 | 0.976 | 1.464 | 1.382 | 1.437 | 3.720 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.018 | 0.951 | 1.428 | 1.356 | 1.404 | 4.156 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.956 | 0.939 | 1.426 | 1.377 | 1.450 | 3.917 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.190 | 1.148 | 1.543 | 1.523 | 1.511 | 4.312 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.411 | 2.397 | 2.899 | 2.780 | 2.827 | 5.465 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.024 | 0.959 | 1.439 | 1.374 | 1.506 | 3.758 | — |
| Synthetic warm | kujo-source | first | 8 | 0.851 | 0.808 | 0.924 | 0.859 | 0.967 | 3.545 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.795 | 0.749 | 0.777 | 0.775 | 0.828 | 1.409 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.038 | 3.998 | 4.080 | 4.000 | 4.127 | 9.570 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.340 | 13.584 | 13.719 | 13.431 | 14.454 | 22.827 | 18.482 |
| Synthetic warm | generated-30000 | extension | 1 | 13.115 | 13.037 | 13.075 | 13.011 | 13.537 | 22.034 | 22.148 |
| Synthetic warm | generated-30000 | regex | 1 | 12.718 | 12.782 | 12.852 | 12.822 | 14.102 | 22.638 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 50.380 | 49.952 | 50.936 | 50.802 | 54.578 | 114.188 | 56.704 |
| Synthetic warm | generated-30000 | sorted | 1 | 20.218 | 20.152 | 20.302 | 20.051 | 20.766 | 29.580 | 23.834 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.455 | 12.447 | 12.409 | 12.415 | 13.298 | 19.570 | 19.142 |
| Synthetic warm | generated-30000 | first | 1 | 0.841 | 0.803 | 0.886 | 0.798 | 0.911 | 2.117 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.765 | 0.751 | 0.788 | 0.750 | 0.813 | 1.409 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.592 | 2.509 | 2.658 | 2.543 | 2.825 | 7.301 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.894 | 6.343 | 6.249 | 6.015 | 6.815 | 11.968 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.483 | 5.566 | 5.819 | 5.664 | 6.742 | 12.462 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.382 | 5.436 | 5.512 | 5.837 | 6.256 | 11.832 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 17.420 | 17.039 | 17.293 | 17.138 | 19.107 | 36.626 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 13.528 | 13.657 | 14.447 | 13.343 | 14.033 | 18.529 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.072 | 5.085 | 5.770 | 4.996 | 5.664 | 9.932 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.857 | 0.805 | 0.912 | 0.840 | 0.929 | 2.717 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.751 | 0.741 | 0.794 | 0.733 | 0.800 | 1.386 | — |
| Synthetic cold | kujo-source | default | 1 | 14.553 | 13.211 | 15.355 | 13.455 | 12.310 | 22.612 | — |
| Synthetic cold | kujo-source | all | 1 | 9.454 | 7.850 | 11.793 | 10.161 | 9.662 | 17.099 | 8.722 |
| Synthetic cold | kujo-source | extension | 1 | 9.656 | 8.185 | 12.088 | 10.594 | 9.782 | 19.022 | 9.341 |
| Synthetic cold | kujo-source | regex | 1 | 9.456 | 7.810 | 11.837 | 10.360 | 9.882 | 18.246 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.057 | 9.151 | 13.265 | 11.713 | 10.604 | 20.254 | 12.327 |
| Synthetic cold | kujo-source | sorted | 1 | 14.717 | 13.338 | 17.199 | 15.210 | 14.965 | 21.680 | 13.193 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.945 | 8.735 | 12.357 | 10.728 | 10.005 | 18.457 | 9.840 |
| Synthetic cold | kujo-source | first | 1 | 7.540 | 5.934 | 9.949 | 8.083 | 7.735 | 14.744 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.999 | 4.934 | 6.476 | 5.650 | 6.723 | 12.191 | — |
| Synthetic cold | kujo-source | default | 8 | 13.968 | 12.192 | 14.642 | 12.656 | 11.320 | 22.735 | — |
| Synthetic cold | kujo-source | all | 8 | 9.698 | 8.241 | 11.028 | 9.143 | 8.603 | 18.139 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.757 | 8.181 | 10.893 | 9.270 | 8.635 | 18.773 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.888 | 8.052 | 11.414 | 9.382 | 8.888 | 19.408 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.663 | 9.063 | 11.570 | 9.605 | 8.981 | 19.174 | — |
| Synthetic cold | kujo-source | sorted | 8 | 14.538 | 13.327 | 16.218 | 14.001 | 13.625 | 21.898 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.412 | 8.813 | 11.434 | 10.131 | 8.940 | 17.895 | — |
| Synthetic cold | kujo-source | first | 8 | 7.500 | 5.999 | 9.770 | 8.295 | 7.763 | 15.933 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.728 | 5.026 | 6.358 | 5.632 | 6.749 | 12.115 | — |
| Synthetic cold | generated-30000 | default | 1 | 49.226 | 47.790 | 49.523 | 47.522 | 48.241 | 63.739 | — |
| Synthetic cold | generated-30000 | all | 1 | 102.189 | 101.909 | 106.126 | 103.536 | 106.256 | 120.227 | 109.820 |
| Synthetic cold | generated-30000 | extension | 1 | 99.018 | 101.952 | 106.405 | 102.164 | 101.834 | 117.090 | 112.173 |
| Synthetic cold | generated-30000 | regex | 1 | 101.293 | 99.720 | 104.353 | 103.939 | 103.399 | 119.992 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 295.330 | 287.540 | 284.167 | 282.831 | 290.579 | 361.459 | 289.833 |
| Synthetic cold | generated-30000 | sorted | 1 | 111.385 | 111.533 | 117.004 | 116.013 | 114.690 | 129.748 | 115.275 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 103.231 | 101.814 | 106.193 | 105.470 | 107.260 | 118.738 | 110.947 |
| Synthetic cold | generated-30000 | first | 1 | 7.441 | 5.983 | 10.641 | 8.433 | 7.828 | 17.065 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.816 | 4.845 | 6.451 | 5.423 | 6.717 | 13.230 | — |
| Synthetic cold | generated-30000 | default | 8 | 22.815 | 26.406 | 29.422 | 24.193 | 26.928 | 41.523 | — |
| Synthetic cold | generated-30000 | all | 8 | 27.136 | 24.221 | 29.212 | 27.430 | 26.992 | 36.038 | — |
| Synthetic cold | generated-30000 | extension | 8 | 26.453 | 25.242 | 28.824 | 26.158 | 24.829 | 41.412 | — |
| Synthetic cold | generated-30000 | regex | 8 | 25.821 | 24.034 | 28.058 | 27.502 | 24.981 | 38.412 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 74.422 | 72.046 | 75.021 | 73.716 | 77.953 | 102.377 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 36.014 | 35.057 | 38.114 | 36.035 | 37.101 | 48.360 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 26.093 | 25.038 | 27.804 | 25.645 | 25.385 | 39.810 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.242 | 5.644 | 9.675 | 7.780 | 7.535 | 15.843 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.558 | 4.613 | 6.453 | 5.110 | 6.831 | 11.886 | — |
| Million entries warm | generated-1000000 | default | 1 | 82.826 | 84.897 | 86.059 | 86.148 | 93.833 | 205.513 | — |
| Million entries warm | generated-1000000 | all | 1 | 576.660 | 538.521 | 568.964 | 564.830 | 596.076 | 804.176 | 718.089 |
| Million entries warm | generated-1000000 | extension | 1 | 391.350 | 387.917 | 380.899 | 381.507 | 412.482 | 638.057 | 691.695 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 380.062 | 380.370 | 380.919 | 379.574 | 405.974 | 553.725 | 589.224 |
| Million entries warm | generated-1000000 | default | 8 | 30.257 | 30.309 | 30.065 | 30.126 | 33.789 | 77.397 | — |
| Million entries warm | generated-1000000 | all | 8 | 307.857 | 308.597 | 309.384 | 309.386 | 322.214 | 385.499 | — |
| Million entries warm | generated-1000000 | extension | 8 | 128.253 | 126.779 | 127.439 | 126.278 | 134.887 | 208.994 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 120.766 | 119.803 | 120.571 | 119.506 | 134.148 | 182.504 | — |
| Production warm | linux-6.12 | default | 1 | 80.080 | 69.345 | 69.460 | 69.716 | 69.477 | 109.985 | — |
| Production warm | linux-6.12 | all | 1 | 59.555 | 59.786 | 59.238 | 59.417 | 61.389 | 94.808 | 92.989 |
| Production warm | linux-6.12 | extension | 1 | 57.476 | 57.111 | 57.112 | 57.719 | 59.002 | 82.243 | 106.295 |
| Production warm | linux-6.12 | regex | 1 | 56.337 | 56.011 | 56.979 | 56.723 | 60.192 | 82.952 | — |
| Production warm | linux-6.12 | metadata | 1 | 176.560 | 171.911 | 174.383 | 174.532 | 188.022 | 379.789 | 218.550 |
| Production warm | linux-6.12 | sorted | 1 | 71.882 | 73.309 | 73.641 | 71.301 | 74.450 | 119.106 | 105.013 |
| Production warm | linux-6.12 | traversal-only | 1 | 55.524 | 54.760 | 54.681 | 54.986 | 60.073 | 77.482 | 97.755 |
| Production warm | linux-6.12 | first | 1 | 0.756 | 0.731 | 0.790 | 0.736 | 0.790 | 1.747 | — |
| Production warm | linux-6.12 | startup | 1 | 0.663 | 0.657 | 0.704 | 0.674 | 0.736 | 1.226 | — |
| Production warm | linux-6.12 | default | 8 | 24.851 | 21.918 | 21.892 | 21.322 | 23.366 | 38.681 | — |
| Production warm | linux-6.12 | all | 8 | 22.888 | 21.771 | 22.125 | 24.022 | 25.613 | 39.758 | — |
| Production warm | linux-6.12 | extension | 8 | 20.321 | 19.375 | 19.799 | 19.862 | 21.423 | 31.706 | — |
| Production warm | linux-6.12 | regex | 8 | 18.317 | 18.570 | 18.820 | 18.110 | 21.237 | 30.924 | — |
| Production warm | linux-6.12 | metadata | 8 | 54.608 | 54.859 | 56.227 | 55.448 | 60.890 | 114.233 | — |
| Production warm | linux-6.12 | sorted | 8 | 38.699 | 38.481 | 38.004 | 37.608 | 40.748 | 49.103 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 18.295 | 18.494 | 18.469 | 18.187 | 20.387 | 28.246 | — |
| Production warm | linux-6.12 | first | 8 | 0.753 | 0.730 | 0.817 | 0.756 | 0.825 | 3.016 | — |
| Production warm | linux-6.12 | startup | 8 | 0.696 | 0.661 | 0.686 | 0.664 | 0.741 | 1.242 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 46.323 | 46.674 | 45.873 | 46.333 | 43.590 | 67.840 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 35.571 | 35.694 | 36.807 | 36.419 | 36.173 | 55.039 | 62.898 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 36.725 | 36.983 | 37.244 | 37.714 | 36.064 | 50.205 | 70.075 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 37.177 | 37.431 | 36.852 | 37.135 | 37.369 | 51.040 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 71.654 | 71.141 | 72.060 | 70.665 | 73.372 | 149.005 | 101.897 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 44.203 | 43.902 | 44.040 | 43.739 | 44.444 | 62.875 | 69.397 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 36.489 | 35.775 | 35.944 | 35.844 | 36.346 | 48.538 | 65.397 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.750 | 0.701 | 0.797 | 0.718 | 0.782 | 1.708 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.679 | 0.677 | 0.713 | 0.648 | 0.734 | 1.236 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 17.750 | 17.395 | 17.816 | 17.590 | 17.004 | 27.380 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 13.120 | 13.120 | 13.150 | 13.043 | 13.916 | 20.547 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.910 | 11.702 | 12.407 | 12.715 | 12.846 | 19.226 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 12.944 | 12.690 | 12.826 | 12.689 | 14.224 | 19.910 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 24.206 | 24.369 | 24.294 | 24.348 | 26.145 | 47.604 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 21.501 | 20.606 | 20.834 | 20.404 | 21.953 | 27.443 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 12.274 | 12.442 | 12.383 | 12.413 | 14.313 | 19.022 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.743 | 0.698 | 0.812 | 0.748 | 0.798 | 2.845 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.714 | 0.693 | 0.723 | 0.692 | 0.755 | 1.277 | — |
| Production cold | linux-6.12 | default | 1 | 888.747 | 904.209 | 883.877 | 889.235 | 883.598 | 992.446 | — |
| Production cold | linux-6.12 | all | 1 | 882.546 | 877.881 | 888.344 | 925.724 | 875.120 | 946.152 | 925.918 |
| Production cold | linux-6.12 | extension | 1 | 918.594 | 943.004 | 931.950 | 937.632 | 947.787 | 969.488 | 983.409 |
| Production cold | linux-6.12 | regex | 1 | 887.475 | 881.145 | 900.357 | 888.116 | 895.276 | 958.560 | — |
| Production cold | linux-6.12 | metadata | 1 | 1336.155 | 1299.649 | 1309.958 | 1308.016 | 1306.212 | 1601.677 | 1349.874 |
| Production cold | linux-6.12 | sorted | 1 | 898.755 | 929.994 | 902.056 | 932.632 | 898.496 | 949.549 | 927.825 |
| Production cold | linux-6.12 | traversal-only | 1 | 868.027 | 863.912 | 857.206 | 903.329 | 868.977 | 904.432 | 961.668 |
| Production cold | linux-6.12 | first | 1 | 7.434 | 6.008 | 9.847 | 8.324 | 7.981 | 15.924 | — |
| Production cold | linux-6.12 | startup | 1 | 5.849 | 4.812 | 6.373 | 5.687 | 6.930 | 12.035 | — |
| Production cold | linux-6.12 | default | 8 | 279.938 | 268.712 | 270.675 | 276.153 | 265.457 | 288.839 | — |
| Production cold | linux-6.12 | all | 8 | 266.632 | 270.199 | 275.210 | 278.808 | 269.210 | 274.469 | — |
| Production cold | linux-6.12 | extension | 8 | 274.655 | 281.017 | 276.190 | 279.563 | 274.741 | 280.176 | — |
| Production cold | linux-6.12 | regex | 8 | 285.119 | 277.134 | 283.300 | 272.520 | 278.810 | 287.013 | — |
| Production cold | linux-6.12 | metadata | 8 | 225.153 | 227.205 | 230.152 | 222.947 | 232.038 | 297.572 | — |
| Production cold | linux-6.12 | sorted | 8 | 289.736 | 276.209 | 287.432 | 285.370 | 293.465 | 284.859 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 278.016 | 281.383 | 281.603 | 285.455 | 279.035 | 286.127 | — |
| Production cold | linux-6.12 | first | 8 | 7.219 | 5.651 | 9.325 | 7.932 | 7.439 | 15.473 | — |
| Production cold | linux-6.12 | startup | 8 | 5.676 | 4.752 | 6.101 | 5.458 | 6.512 | 11.897 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 747.917 | 743.691 | 732.567 | 742.698 | 738.607 | 789.007 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 722.411 | 731.587 | 727.129 | 727.368 | 718.769 | 758.206 | 752.792 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 760.758 | 730.297 | 760.743 | 761.660 | 741.383 | 777.338 | 789.115 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 762.039 | 751.677 | 753.643 | 755.382 | 756.868 | 771.144 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 894.228 | 907.537 | 921.499 | 898.457 | 935.526 | 1026.321 | 946.632 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 752.213 | 766.951 | 801.846 | 766.539 | 809.994 | 795.076 | 800.941 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 738.299 | 738.819 | 744.130 | 745.528 | 730.009 | 768.569 | 750.857 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.522 | 6.026 | 9.933 | 8.007 | 7.894 | 15.024 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.774 | 4.890 | 6.518 | 5.732 | 6.761 | 12.204 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 236.600 | 238.868 | 239.079 | 241.974 | 240.132 | 245.409 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 242.228 | 225.487 | 240.594 | 237.128 | 237.159 | 241.225 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 240.561 | 237.856 | 241.303 | 240.515 | 235.952 | 245.190 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 216.489 | 239.783 | 241.344 | 242.334 | 238.677 | 243.820 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 176.334 | 170.461 | 176.633 | 179.466 | 158.929 | 170.232 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 244.984 | 239.771 | 247.692 | 246.438 | 241.946 | 251.119 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 234.726 | 236.982 | 238.394 | 237.370 | 236.620 | 240.383 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.645 | 6.269 | 10.020 | 8.514 | 7.858 | 16.394 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.893 | 5.018 | 6.509 | 5.649 | 7.084 | 12.480 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 26.187 | 26.302 | 25.949 | 25.729 | 27.864 | 40.539 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 25.499 | 25.877 | 25.981 | 25.641 | 27.303 | 40.001 | 49.090 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 26.225 | 25.976 | 26.364 | 25.803 | 27.291 | 42.885 | 52.017 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 25.156 | 25.483 | 25.828 | 25.636 | 27.009 | 35.763 | 50.524 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 9.862 | 9.901 | 9.897 | 9.732 | 13.819 | 17.742 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 9.087 | 8.988 | 9.241 | 9.026 | 12.597 | 15.984 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.109 | 9.287 | 9.422 | 9.086 | 12.659 | 17.270 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 8.412 | 8.514 | 8.646 | 8.443 | 12.648 | 14.679 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 595.247 | 605.442 | 596.360 | 606.077 | 604.017 | 639.108 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 600.999 | 599.379 | 612.680 | 607.778 | 589.283 | 627.250 | 621.825 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 611.618 | 591.366 | 595.462 | 594.428 | 602.100 | 640.330 | 628.722 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 608.156 | 602.104 | 616.725 | 611.643 | 621.552 | 617.308 | 637.579 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 163.201 | 180.342 | 162.613 | 191.218 | 170.761 | 178.399 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 169.390 | 167.729 | 177.106 | 169.556 | 190.964 | 169.177 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 176.345 | 160.507 | 188.882 | 170.430 | 176.540 | 176.065 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 147.303 | 160.517 | 190.195 | 158.300 | 188.274 | 166.565 | — |
