| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 35/36 | 35/36 |
| Synthetic cold | 25/36 | 32/36 | 25/36 | 31/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 35/36 | 35/36 | 35/36 |
| Production cold | 25/36 | 20/36 | 20/36 | 21/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 4/8 | 6/8 | 2/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.267 | 1.225 | 1.264 | 1.219 | 1.289 | 4.100 | — |
| Synthetic warm | kujo-source | all | 1 | 0.952 | 0.927 | 0.977 | 0.923 | 1.063 | 2.276 | 1.221 |
| Synthetic warm | kujo-source | extension | 1 | 0.984 | 0.932 | 0.974 | 0.959 | 1.039 | 2.588 | 1.284 |
| Synthetic warm | kujo-source | regex | 1 | 0.940 | 0.886 | 0.905 | 0.882 | 1.072 | 2.334 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.150 | 1.111 | 1.151 | 1.137 | 1.257 | 3.042 | 1.437 |
| Synthetic warm | kujo-source | sorted | 1 | 2.404 | 2.364 | 2.373 | 2.352 | 2.439 | 3.769 | 2.497 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.935 | 0.920 | 0.932 | 0.930 | 1.130 | 2.171 | 1.208 |
| Synthetic warm | kujo-source | first | 1 | 0.791 | 0.777 | 0.811 | 0.761 | 0.871 | 1.806 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.750 | 0.743 | 0.743 | 0.717 | 0.817 | 1.374 | — |
| Synthetic warm | kujo-source | default | 8 | 1.718 | 1.232 | 1.256 | 1.215 | 1.599 | 5.343 | — |
| Synthetic warm | kujo-source | all | 8 | 0.971 | 0.928 | 0.963 | 0.937 | 1.409 | 3.794 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.988 | 0.956 | 0.976 | 0.954 | 1.473 | 4.015 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.916 | 0.879 | 0.927 | 0.877 | 1.424 | 3.790 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.627 | 1.574 | 1.585 | 1.569 | 1.559 | 4.436 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.384 | 2.350 | 2.374 | 2.355 | 2.850 | 5.329 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.960 | 0.911 | 0.952 | 0.924 | 1.492 | 3.753 | — |
| Synthetic warm | kujo-source | first | 8 | 0.791 | 0.762 | 0.801 | 0.761 | 0.877 | 3.073 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.744 | 0.737 | 0.748 | 0.723 | 0.820 | 1.385 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.009 | 3.986 | 3.986 | 3.920 | 4.357 | 9.541 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.100 | 13.196 | 13.305 | 13.220 | 14.530 | 24.859 | 19.932 |
| Synthetic warm | generated-30000 | extension | 1 | 12.695 | 12.632 | 12.740 | 12.642 | 13.582 | 23.670 | 24.955 |
| Synthetic warm | generated-30000 | regex | 1 | 12.631 | 12.699 | 12.724 | 12.593 | 14.677 | 24.373 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 52.444 | 52.405 | 51.793 | 51.821 | 57.284 | 124.197 | 63.181 |
| Synthetic warm | generated-30000 | sorted | 1 | 20.500 | 20.674 | 20.597 | 20.430 | 21.864 | 31.363 | 25.946 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.200 | 12.214 | 12.247 | 12.154 | 13.951 | 20.759 | 21.999 |
| Synthetic warm | generated-30000 | first | 1 | 0.776 | 0.782 | 0.765 | 0.763 | 0.874 | 1.941 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.764 | 0.702 | 0.742 | 0.715 | 0.820 | 1.331 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.688 | 2.640 | 2.685 | 2.732 | 2.766 | 7.607 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.872 | 5.864 | 5.905 | 5.899 | 6.799 | 13.719 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.511 | 5.463 | 5.580 | 5.537 | 6.147 | 13.137 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.633 | 5.498 | 5.519 | 5.534 | 6.510 | 13.463 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 16.562 | 16.948 | 16.915 | 16.390 | 20.253 | 40.519 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.539 | 14.243 | 14.554 | 14.903 | 15.725 | 21.456 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.218 | 5.186 | 5.161 | 5.144 | 5.953 | 11.522 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.807 | 0.768 | 0.791 | 0.753 | 0.851 | 2.575 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.758 | 0.714 | 0.758 | 0.705 | 0.815 | 1.341 | — |
| Synthetic cold | kujo-source | default | 1 | 14.297 | 10.366 | 11.150 | 10.093 | 11.085 | 24.509 | — |
| Synthetic cold | kujo-source | all | 1 | 8.011 | 7.398 | 9.247 | 8.517 | 9.310 | 15.326 | 8.745 |
| Synthetic cold | kujo-source | extension | 1 | 8.808 | 8.351 | 12.010 | 10.297 | 8.992 | 17.155 | 9.691 |
| Synthetic cold | kujo-source | regex | 1 | 7.953 | 6.937 | 8.210 | 7.462 | 10.093 | 18.327 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.125 | 8.731 | 9.410 | 8.495 | 14.848 | 18.937 | 10.226 |
| Synthetic cold | kujo-source | sorted | 1 | 13.795 | 19.126 | 16.884 | 12.202 | 14.234 | 22.459 | 12.044 |
| Synthetic cold | kujo-source | traversal-only | 1 | 17.345 | 7.736 | 10.193 | 8.947 | 10.052 | 17.672 | 9.362 |
| Synthetic cold | kujo-source | first | 1 | 6.161 | 5.193 | 6.430 | 5.263 | 10.231 | 15.197 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.560 | 4.105 | 4.659 | 4.266 | 5.997 | 10.794 | — |
| Synthetic cold | kujo-source | default | 8 | 9.791 | 8.877 | 9.753 | 9.009 | 10.464 | 71.402 | — |
| Synthetic cold | kujo-source | all | 8 | 7.539 | 6.172 | 8.644 | 7.146 | 8.215 | 15.069 | — |
| Synthetic cold | kujo-source | extension | 8 | 7.710 | 6.447 | 7.606 | 6.885 | 8.091 | 20.095 | — |
| Synthetic cold | kujo-source | regex | 8 | 7.328 | 5.869 | 7.107 | 6.341 | 7.980 | 18.854 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.432 | 6.911 | 8.535 | 7.213 | 8.366 | 17.747 | — |
| Synthetic cold | kujo-source | sorted | 8 | 12.029 | 12.449 | 12.320 | 12.113 | 13.012 | 19.564 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.677 | 6.556 | 8.250 | 7.300 | 8.392 | 16.411 | — |
| Synthetic cold | kujo-source | first | 8 | 5.902 | 4.707 | 6.100 | 5.201 | 7.072 | 14.870 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.091 | 4.156 | 4.748 | 14.114 | 6.533 | 10.713 | — |
| Synthetic cold | generated-30000 | default | 1 | 89.812 | 57.431 | 62.688 | 45.833 | 61.851 | 62.974 | — |
| Synthetic cold | generated-30000 | all | 1 | 137.817 | 117.714 | 110.693 | 96.984 | 100.689 | 123.761 | 111.538 |
| Synthetic cold | generated-30000 | extension | 1 | 108.376 | 96.419 | 99.156 | 127.405 | 101.377 | 115.639 | 114.874 |
| Synthetic cold | generated-30000 | regex | 1 | 119.531 | 104.691 | 102.908 | 106.276 | 115.667 | 119.975 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 271.819 | 277.432 | 279.055 | 301.436 | 275.339 | 363.377 | 293.599 |
| Synthetic cold | generated-30000 | sorted | 1 | 109.142 | 109.383 | 109.724 | 115.089 | 115.156 | 128.253 | 138.341 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 94.051 | 105.810 | 198.444 | 184.245 | 165.734 | 113.434 | 204.321 |
| Synthetic cold | generated-30000 | first | 1 | 5.921 | 4.610 | 5.679 | 5.148 | 7.091 | 16.589 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.392 | 4.759 | 4.534 | 4.521 | 6.673 | 10.709 | — |
| Synthetic cold | generated-30000 | default | 8 | 27.780 | 32.014 | 30.836 | 27.864 | 28.774 | 41.285 | — |
| Synthetic cold | generated-30000 | all | 8 | 27.284 | 25.229 | 26.524 | 26.087 | 30.166 | 38.214 | — |
| Synthetic cold | generated-30000 | extension | 8 | 27.423 | 24.959 | 26.666 | 25.416 | 29.578 | 40.639 | — |
| Synthetic cold | generated-30000 | regex | 8 | 31.189 | 24.487 | 27.759 | 25.131 | 31.596 | 60.077 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 89.190 | 73.284 | 74.668 | 76.643 | 80.477 | 106.326 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 52.744 | 36.634 | 37.748 | 36.339 | 42.531 | 55.405 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 27.392 | 24.958 | 26.842 | 26.313 | 29.470 | 39.334 | — |
| Synthetic cold | generated-30000 | first | 8 | 5.658 | 4.340 | 5.837 | 4.973 | 7.089 | 14.322 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.451 | 3.830 | 4.164 | 3.976 | 5.816 | 10.798 | — |
| Million entries warm | generated-1000000 | default | 1 | 86.573 | 86.374 | 86.838 | 86.326 | 98.149 | 204.996 | — |
| Million entries warm | generated-1000000 | all | 1 | 571.853 | 571.806 | 569.459 | 571.713 | 621.121 | 896.145 | 744.227 |
| Million entries warm | generated-1000000 | extension | 1 | 384.720 | 384.073 | 385.472 | 385.887 | 410.719 | 687.520 | 768.411 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 370.932 | 369.553 | 369.753 | 369.655 | 421.214 | 587.984 | 672.000 |
| Million entries warm | generated-1000000 | default | 8 | 31.920 | 32.305 | 32.345 | 31.760 | 37.087 | 81.831 | — |
| Million entries warm | generated-1000000 | all | 8 | 309.339 | 311.881 | 309.923 | 311.747 | 334.163 | 418.211 | — |
| Million entries warm | generated-1000000 | extension | 8 | 133.253 | 132.846 | 133.403 | 133.462 | 149.641 | 236.704 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 127.129 | 128.168 | 127.673 | 127.709 | 151.218 | 208.904 | — |
| Production warm | linux-6.12 | default | 1 | 71.002 | 68.044 | 70.020 | 70.229 | 74.025 | 132.223 | — |
| Production warm | linux-6.12 | all | 1 | 61.619 | 63.010 | 60.885 | 60.219 | 74.073 | 117.370 | 114.149 |
| Production warm | linux-6.12 | extension | 1 | 57.568 | 57.935 | 58.246 | 57.616 | 61.622 | 91.008 | 126.780 |
| Production warm | linux-6.12 | regex | 1 | 57.130 | 57.094 | 57.278 | 57.394 | 65.203 | 92.809 | — |
| Production warm | linux-6.12 | metadata | 1 | 186.519 | 185.728 | 185.050 | 184.535 | 201.740 | 403.807 | 252.899 |
| Production warm | linux-6.12 | sorted | 1 | 78.719 | 78.109 | 78.135 | 78.209 | 83.941 | 141.235 | 127.444 |
| Production warm | linux-6.12 | traversal-only | 1 | 57.194 | 57.397 | 57.457 | 56.744 | 64.764 | 88.715 | 119.906 |
| Production warm | linux-6.12 | first | 1 | 0.803 | 0.788 | 0.795 | 0.778 | 0.868 | 1.951 | — |
| Production warm | linux-6.12 | startup | 1 | 0.744 | 0.733 | 0.731 | 0.730 | 0.806 | 1.352 | — |
| Production warm | linux-6.12 | default | 8 | 23.181 | 23.144 | 23.193 | 22.904 | 26.219 | 44.577 | — |
| Production warm | linux-6.12 | all | 8 | 21.741 | 21.596 | 21.585 | 21.591 | 24.750 | 39.473 | — |
| Production warm | linux-6.12 | extension | 8 | 20.757 | 20.685 | 20.703 | 20.774 | 23.750 | 35.863 | — |
| Production warm | linux-6.12 | regex | 8 | 19.905 | 19.788 | 20.627 | 20.377 | 24.288 | 36.353 | — |
| Production warm | linux-6.12 | metadata | 8 | 58.720 | 58.438 | 58.785 | 58.510 | 69.494 | 132.742 | — |
| Production warm | linux-6.12 | sorted | 8 | 42.645 | 43.576 | 43.248 | 42.544 | 46.989 | 57.551 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 19.526 | 19.423 | 19.510 | 19.375 | 22.833 | 33.313 | — |
| Production warm | linux-6.12 | first | 8 | 0.793 | 0.755 | 0.794 | 0.765 | 0.896 | 3.125 | — |
| Production warm | linux-6.12 | startup | 8 | 0.738 | 0.747 | 0.738 | 0.729 | 0.794 | 1.346 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 52.635 | 52.889 | 54.239 | 54.325 | 51.339 | 80.417 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 38.571 | 38.852 | 39.120 | 38.570 | 41.271 | 63.824 | 81.049 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 38.154 | 37.275 | 37.915 | 37.398 | 39.464 | 55.514 | 87.023 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 36.942 | 36.953 | 37.147 | 36.841 | 40.361 | 56.238 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 77.559 | 77.655 | 77.344 | 77.666 | 82.645 | 163.410 | 123.556 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 46.349 | 46.212 | 46.622 | 46.164 | 48.547 | 79.902 | 86.780 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 35.599 | 35.117 | 36.090 | 35.398 | 38.227 | 51.833 | 76.832 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.783 | 0.760 | 0.788 | 0.739 | 0.859 | 1.877 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.723 | 0.706 | 0.712 | 0.715 | 0.774 | 1.322 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 18.995 | 18.915 | 19.556 | 19.586 | 20.406 | 32.316 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 13.826 | 13.913 | 13.770 | 13.751 | 16.123 | 24.524 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 12.903 | 13.160 | 13.010 | 12.776 | 15.064 | 21.464 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 12.730 | 12.718 | 12.988 | 13.444 | 15.177 | 22.677 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 25.064 | 25.068 | 25.212 | 25.335 | 29.301 | 54.400 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 21.975 | 22.784 | 22.200 | 22.818 | 25.159 | 31.209 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 13.052 | 12.852 | 13.009 | 12.902 | 14.769 | 20.900 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.810 | 0.768 | 0.803 | 0.781 | 0.889 | 3.125 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.753 | 0.750 | 0.736 | 0.731 | 0.807 | 1.373 | — |
| Production cold | linux-6.12 | default | 1 | 891.287 | 898.686 | 881.838 | 863.494 | 878.183 | 1005.671 | — |
| Production cold | linux-6.12 | all | 1 | 870.534 | 881.469 | 859.660 | 833.460 | 881.905 | 1000.957 | 920.075 |
| Production cold | linux-6.12 | extension | 1 | 971.926 | 930.900 | 864.078 | 916.232 | 865.702 | 991.759 | 993.110 |
| Production cold | linux-6.12 | regex | 1 | 834.989 | 847.866 | 880.695 | 890.384 | 906.299 | 934.655 | — |
| Production cold | linux-6.12 | metadata | 1 | 1321.587 | 1407.514 | 1367.315 | 1378.543 | 1340.005 | 1825.583 | 1477.565 |
| Production cold | linux-6.12 | sorted | 1 | 951.056 | 1068.134 | 942.602 | 991.205 | 968.167 | 945.361 | 962.806 |
| Production cold | linux-6.12 | traversal-only | 1 | 843.515 | 997.241 | 917.037 | 903.951 | 874.134 | 893.875 | 971.610 |
| Production cold | linux-6.12 | first | 1 | 6.001 | 4.676 | 5.744 | 5.028 | 6.908 | 14.675 | — |
| Production cold | linux-6.12 | startup | 1 | 4.369 | 3.951 | 4.418 | 4.270 | 6.131 | 10.935 | — |
| Production cold | linux-6.12 | default | 8 | 264.276 | 285.875 | 266.808 | 259.995 | 290.113 | 308.759 | — |
| Production cold | linux-6.12 | all | 8 | 194.176 | 289.866 | 259.027 | 259.837 | 263.188 | 272.246 | — |
| Production cold | linux-6.12 | extension | 8 | 267.592 | 265.164 | 279.450 | 281.767 | 271.261 | 284.491 | — |
| Production cold | linux-6.12 | regex | 8 | 266.899 | 278.135 | 275.459 | 279.561 | 277.893 | 284.221 | — |
| Production cold | linux-6.12 | metadata | 8 | 296.054 | 384.588 | 295.092 | 389.187 | 295.754 | 348.045 | — |
| Production cold | linux-6.12 | sorted | 8 | 215.360 | 272.759 | 181.055 | 222.702 | 274.679 | 281.244 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 267.269 | 207.642 | 297.667 | 230.460 | 284.624 | 278.906 | — |
| Production cold | linux-6.12 | first | 8 | 6.253 | 4.963 | 5.998 | 5.444 | 7.151 | 14.338 | — |
| Production cold | linux-6.12 | startup | 8 | 4.568 | 3.991 | 4.552 | 4.267 | 6.120 | 10.553 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 869.690 | 882.276 | 789.943 | 806.821 | 786.082 | 1115.096 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 780.688 | 753.543 | 821.424 | 758.237 | 934.380 | 825.353 | 867.611 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 833.205 | 792.321 | 779.888 | 820.300 | 768.801 | 830.877 | 807.358 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1068.040 | 738.676 | 1035.032 | 959.570 | 813.033 | 823.120 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 917.190 | 871.366 | 855.364 | 875.632 | 873.114 | 1032.216 | 940.524 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 788.045 | 873.766 | 857.604 | 755.308 | 809.800 | 852.886 | 806.563 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 849.329 | 793.030 | 792.885 | 769.103 | 817.986 | 826.373 | 839.904 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.200 | 4.814 | 5.903 | 5.150 | 7.113 | 13.292 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 4.523 | 4.187 | 4.471 | 4.446 | 6.291 | 10.638 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 216.175 | 183.531 | 239.410 | 253.864 | 200.451 | 240.728 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 218.566 | 238.160 | 236.874 | 187.306 | 221.224 | 240.864 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 237.059 | 242.387 | 238.213 | 233.866 | 239.660 | 239.515 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 236.775 | 242.282 | 239.109 | 225.428 | 233.141 | 237.067 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 180.495 | 155.593 | 173.961 | 170.250 | 167.471 | 190.993 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 215.181 | 248.760 | 239.567 | 243.605 | 239.340 | 243.161 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 176.618 | 231.810 | 232.865 | 232.575 | 217.999 | 221.090 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.850 | 4.768 | 7.033 | 5.611 | 6.882 | 14.272 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 4.552 | 4.176 | 4.734 | 4.706 | 6.370 | 11.156 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 26.258 | 26.209 | 26.098 | 25.986 | 29.628 | 44.206 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 27.154 | 26.972 | 26.940 | 26.685 | 30.113 | 45.715 | 59.224 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 27.535 | 27.417 | 27.389 | 27.335 | 30.137 | 47.597 | 63.189 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 26.747 | 26.528 | 26.717 | 26.426 | 30.050 | 39.894 | 61.427 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.803 | 10.899 | 10.860 | 10.753 | 16.489 | 19.841 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.044 | 10.161 | 10.174 | 10.126 | 14.885 | 18.539 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.848 | 9.851 | 10.067 | 9.875 | 14.793 | 18.740 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.533 | 9.567 | 9.606 | 9.573 | 14.303 | 16.154 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 604.164 | 800.476 | 721.807 | 856.109 | 645.366 | 928.432 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 657.358 | 678.201 | 748.245 | 627.813 | 676.086 | 715.213 | 663.986 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 668.344 | 654.837 | 657.704 | 728.897 | 672.233 | 732.588 | 707.585 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 681.878 | 723.541 | 699.237 | 813.017 | 813.752 | 717.005 | 831.151 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 90.913 | 170.600 | 161.665 | 176.211 | 165.327 | 172.474 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 164.151 | 158.399 | 159.548 | 183.773 | 179.556 | 192.773 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 155.791 | 178.216 | 146.401 | 188.818 | 178.914 | 193.676 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 160.504 | 163.158 | 143.508 | 189.994 | 149.706 | 196.275 | — |
