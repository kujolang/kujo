| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 34/36 | 34/36 |
| Synthetic cold | 27/36 | 35/36 | 31/36 | 35/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 34/36 | 33/36 | 33/36 |
| Production cold | 24/36 | 24/36 | 24/36 | 25/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 2/8 | 5/8 | 3/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.222 | 1.186 | 1.216 | 1.167 | 1.205 | 3.597 | — |
| Synthetic warm | kujo-source | all | 1 | 0.936 | 0.888 | 0.912 | 0.890 | 0.988 | 2.112 | 1.119 |
| Synthetic warm | kujo-source | extension | 1 | 0.890 | 0.885 | 0.901 | 0.856 | 0.992 | 2.326 | 1.158 |
| Synthetic warm | kujo-source | regex | 1 | 0.836 | 0.795 | 0.826 | 0.803 | 0.988 | 2.102 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.067 | 1.058 | 1.083 | 1.046 | 1.174 | 2.753 | 1.283 |
| Synthetic warm | kujo-source | sorted | 1 | 2.204 | 2.160 | 2.188 | 2.152 | 2.285 | 3.414 | 2.261 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.885 | 0.885 | 0.885 | 0.892 | 1.073 | 2.009 | 1.109 |
| Synthetic warm | kujo-source | first | 1 | 0.776 | 0.732 | 0.756 | 0.725 | 0.839 | 1.695 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.693 | 0.675 | 0.708 | 0.674 | 0.751 | 1.261 | — |
| Synthetic warm | kujo-source | default | 8 | 1.185 | 1.154 | 1.178 | 1.518 | 1.442 | 4.854 | — |
| Synthetic warm | kujo-source | all | 8 | 0.881 | 0.867 | 0.918 | 0.865 | 1.299 | 3.624 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.906 | 0.891 | 0.892 | 0.874 | 1.251 | 3.691 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.867 | 0.858 | 0.853 | 0.824 | 1.310 | 3.646 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.411 | 1.395 | 1.399 | 1.418 | 1.381 | 4.853 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.193 | 2.146 | 2.247 | 2.196 | 2.599 | 4.861 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.885 | 0.873 | 0.892 | 0.872 | 1.380 | 3.587 | — |
| Synthetic warm | kujo-source | first | 8 | 0.738 | 0.742 | 0.767 | 0.724 | 0.836 | 2.833 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.732 | 0.692 | 0.685 | 0.672 | 0.799 | 1.277 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.793 | 3.756 | 3.751 | 3.720 | 3.875 | 8.839 | — |
| Synthetic warm | generated-30000 | all | 1 | 12.567 | 12.597 | 12.773 | 12.606 | 13.336 | 21.512 | 17.471 |
| Synthetic warm | generated-30000 | extension | 1 | 12.022 | 12.110 | 12.150 | 11.974 | 12.720 | 20.858 | 20.598 |
| Synthetic warm | generated-30000 | regex | 1 | 12.299 | 12.262 | 12.232 | 12.160 | 13.308 | 20.820 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 41.835 | 42.323 | 41.459 | 42.119 | 47.888 | 102.226 | 46.878 |
| Synthetic warm | generated-30000 | sorted | 1 | 18.491 | 18.383 | 18.604 | 18.282 | 19.254 | 27.764 | 21.931 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 11.622 | 11.549 | 11.529 | 11.528 | 12.614 | 17.984 | 18.420 |
| Synthetic warm | generated-30000 | first | 1 | 0.714 | 0.682 | 0.740 | 0.700 | 0.816 | 1.805 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.708 | 0.667 | 0.688 | 0.691 | 0.751 | 1.268 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.440 | 2.421 | 2.328 | 2.438 | 2.785 | 7.399 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.264 | 5.413 | 5.228 | 5.147 | 5.656 | 11.921 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.951 | 5.196 | 4.914 | 4.886 | 5.330 | 11.101 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.916 | 4.897 | 4.969 | 5.005 | 5.742 | 10.914 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 14.260 | 14.209 | 13.995 | 14.073 | 16.524 | 33.404 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 12.166 | 12.716 | 12.169 | 12.570 | 12.756 | 17.132 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.750 | 4.473 | 4.466 | 4.410 | 5.263 | 8.650 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.703 | 0.659 | 0.698 | 0.659 | 0.774 | 2.150 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.659 | 0.651 | 0.657 | 0.653 | 0.712 | 1.223 | — |
| Synthetic cold | kujo-source | default | 1 | 12.509 | 10.465 | 12.235 | 9.631 | 13.720 | 22.393 | — |
| Synthetic cold | kujo-source | all | 1 | 8.507 | 7.722 | 8.498 | 7.731 | 9.941 | 17.227 | 8.561 |
| Synthetic cold | kujo-source | extension | 1 | 8.862 | 7.891 | 8.928 | 7.457 | 10.060 | 19.883 | 8.880 |
| Synthetic cold | kujo-source | regex | 1 | 8.912 | 7.861 | 8.627 | 7.612 | 10.358 | 18.988 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.720 | 8.423 | 10.066 | 8.077 | 10.343 | 19.629 | 10.688 |
| Synthetic cold | kujo-source | sorted | 1 | 12.732 | 12.671 | 12.638 | 12.333 | 14.414 | 21.010 | 12.175 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.239 | 8.196 | 9.339 | 8.106 | 9.791 | 18.033 | 8.935 |
| Synthetic cold | kujo-source | first | 1 | 5.917 | 5.009 | 6.285 | 5.223 | 7.512 | 14.126 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.392 | 4.418 | 4.665 | 4.447 | 6.453 | 11.388 | — |
| Synthetic cold | kujo-source | default | 8 | 10.387 | 8.920 | 10.369 | 8.530 | 10.617 | 21.949 | — |
| Synthetic cold | kujo-source | all | 8 | 8.503 | 6.520 | 8.078 | 6.648 | 8.503 | 17.088 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.000 | 6.460 | 7.997 | 6.812 | 8.402 | 19.033 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.091 | 6.580 | 7.735 | 6.311 | 8.493 | 19.009 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.509 | 7.274 | 8.574 | 7.102 | 9.163 | 18.627 | — |
| Synthetic cold | kujo-source | sorted | 8 | 12.794 | 12.525 | 12.829 | 12.240 | 13.121 | 21.127 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.111 | 7.279 | 8.537 | 7.169 | 9.986 | 17.100 | — |
| Synthetic cold | kujo-source | first | 8 | 5.728 | 5.192 | 6.537 | 5.213 | 7.621 | 16.092 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.553 | 4.280 | 4.795 | 4.497 | 6.611 | 12.432 | — |
| Synthetic cold | generated-30000 | default | 1 | 47.368 | 46.776 | 48.316 | 44.407 | 47.358 | 61.047 | — |
| Synthetic cold | generated-30000 | all | 1 | 104.411 | 104.816 | 103.921 | 100.555 | 104.065 | 120.380 | 108.994 |
| Synthetic cold | generated-30000 | extension | 1 | 103.933 | 102.833 | 106.912 | 103.510 | 105.559 | 121.781 | 113.013 |
| Synthetic cold | generated-30000 | regex | 1 | 116.516 | 101.151 | 104.272 | 100.274 | 103.627 | 121.239 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 266.742 | 261.646 | 273.456 | 271.271 | 280.515 | 343.094 | 270.060 |
| Synthetic cold | generated-30000 | sorted | 1 | 111.072 | 110.246 | 109.333 | 107.926 | 110.553 | 122.596 | 112.043 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 97.804 | 96.668 | 99.364 | 96.431 | 100.527 | 113.235 | 105.143 |
| Synthetic cold | generated-30000 | first | 1 | 5.699 | 4.965 | 5.879 | 4.796 | 7.453 | 15.068 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.252 | 3.991 | 4.330 | 4.185 | 6.258 | 11.416 | — |
| Synthetic cold | generated-30000 | default | 8 | 24.270 | 23.242 | 25.413 | 24.790 | 23.342 | 37.953 | — |
| Synthetic cold | generated-30000 | all | 8 | 23.491 | 22.047 | 21.852 | 23.365 | 24.487 | 38.133 | — |
| Synthetic cold | generated-30000 | extension | 8 | 24.972 | 23.686 | 24.011 | 22.392 | 24.827 | 36.837 | — |
| Synthetic cold | generated-30000 | regex | 8 | 22.688 | 23.688 | 23.731 | 22.204 | 24.813 | 41.369 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 67.020 | 67.249 | 66.559 | 65.610 | 69.801 | 95.933 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 32.346 | 30.853 | 33.054 | 30.216 | 36.798 | 47.343 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 25.122 | 22.115 | 24.501 | 23.413 | 23.976 | 37.813 | — |
| Synthetic cold | generated-30000 | first | 8 | 5.556 | 4.865 | 6.056 | 4.916 | 7.215 | 16.309 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.135 | 3.926 | 4.539 | 4.352 | 6.243 | 11.717 | — |
| Million entries warm | generated-1000000 | default | 1 | 79.176 | 79.258 | 183.926 | 166.342 | 229.900 | 262.561 | — |
| Million entries warm | generated-1000000 | all | 1 | 564.024 | 549.882 | 549.284 | 521.327 | 567.340 | 721.143 | 639.772 |
| Million entries warm | generated-1000000 | extension | 1 | 357.215 | 350.932 | 352.967 | 356.792 | 372.031 | 577.763 | 673.191 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 334.296 | 334.130 | 333.657 | 333.777 | 364.263 | 513.193 | 541.560 |
| Million entries warm | generated-1000000 | default | 8 | 27.526 | 28.138 | 27.843 | 27.586 | 30.741 | 71.134 | — |
| Million entries warm | generated-1000000 | all | 8 | 295.513 | 302.492 | 293.759 | 295.330 | 309.630 | 370.509 | — |
| Million entries warm | generated-1000000 | extension | 8 | 115.416 | 115.473 | 113.548 | 114.714 | 124.443 | 190.519 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 110.042 | 113.458 | 110.913 | 112.891 | 122.152 | 169.406 | — |
| Production warm | linux-6.12 | default | 1 | 60.143 | 59.723 | 59.279 | 59.392 | 62.246 | 102.702 | — |
| Production warm | linux-6.12 | all | 1 | 54.082 | 53.352 | 54.174 | 54.749 | 57.121 | 85.575 | 87.781 |
| Production warm | linux-6.12 | extension | 1 | 50.584 | 50.868 | 51.239 | 50.723 | 52.361 | 76.131 | 97.013 |
| Production warm | linux-6.12 | regex | 1 | 54.134 | 54.314 | 53.094 | 52.747 | 58.074 | 79.834 | — |
| Production warm | linux-6.12 | metadata | 1 | 157.509 | 157.006 | 157.030 | 157.477 | 173.390 | 340.894 | 203.587 |
| Production warm | linux-6.12 | sorted | 1 | 71.350 | 75.689 | 73.186 | 74.695 | 80.291 | 122.772 | 105.904 |
| Production warm | linux-6.12 | traversal-only | 1 | 54.831 | 53.859 | 55.274 | 55.494 | 59.145 | 77.484 | 95.914 |
| Production warm | linux-6.12 | first | 1 | 0.737 | 0.706 | 0.722 | 0.689 | 0.804 | 1.687 | — |
| Production warm | linux-6.12 | startup | 1 | 0.681 | 0.657 | 0.666 | 0.660 | 0.732 | 1.224 | — |
| Production warm | linux-6.12 | default | 8 | 20.759 | 20.363 | 20.055 | 19.910 | 22.368 | 35.861 | — |
| Production warm | linux-6.12 | all | 8 | 19.566 | 19.340 | 18.643 | 18.563 | 20.841 | 33.063 | — |
| Production warm | linux-6.12 | extension | 8 | 17.025 | 16.997 | 17.138 | 16.851 | 18.837 | 28.587 | — |
| Production warm | linux-6.12 | regex | 8 | 18.607 | 19.296 | 18.952 | 18.744 | 21.786 | 31.565 | — |
| Production warm | linux-6.12 | metadata | 8 | 59.392 | 68.594 | 55.711 | 57.396 | 69.286 | 128.920 | — |
| Production warm | linux-6.12 | sorted | 8 | 36.400 | 37.483 | 38.039 | 37.218 | 39.254 | 48.131 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 17.012 | 16.964 | 16.991 | 16.962 | 19.074 | 27.741 | — |
| Production warm | linux-6.12 | first | 8 | 0.726 | 0.719 | 0.724 | 0.682 | 0.832 | 2.854 | — |
| Production warm | linux-6.12 | startup | 8 | 0.666 | 0.659 | 0.687 | 0.639 | 0.727 | 1.221 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 44.533 | 44.472 | 44.685 | 45.265 | 43.464 | 68.380 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 35.445 | 36.259 | 36.316 | 36.608 | 36.386 | 55.297 | 63.210 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 36.074 | 35.768 | 35.230 | 34.929 | 34.238 | 48.567 | 66.829 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 35.178 | 34.934 | 35.429 | 35.207 | 35.220 | 48.449 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 70.442 | 70.005 | 69.786 | 70.951 | 72.364 | 144.817 | 99.401 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 44.658 | 44.755 | 44.427 | 43.389 | 45.306 | 61.408 | 70.748 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 33.485 | 33.978 | 34.629 | 34.890 | 35.453 | 47.269 | 65.152 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.751 | 0.711 | 0.748 | 0.709 | 0.862 | 1.742 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.682 | 0.663 | 0.701 | 0.669 | 0.749 | 1.253 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 15.664 | 15.535 | 15.846 | 15.597 | 16.973 | 26.855 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 11.801 | 12.371 | 11.969 | 11.626 | 13.266 | 19.938 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.234 | 11.216 | 11.172 | 11.158 | 11.778 | 18.800 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 11.288 | 11.194 | 11.262 | 11.231 | 13.109 | 18.713 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 22.348 | 23.166 | 23.013 | 22.492 | 25.246 | 46.888 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 19.841 | 20.124 | 19.906 | 19.850 | 22.887 | 28.815 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 10.892 | 10.934 | 11.362 | 11.051 | 12.427 | 17.750 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.711 | 0.693 | 0.721 | 0.668 | 0.790 | 2.899 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.712 | 0.708 | 0.716 | 0.693 | 0.787 | 1.328 | — |
| Production cold | linux-6.12 | default | 1 | 897.527 | 887.032 | 911.824 | 965.525 | 917.230 | 998.872 | — |
| Production cold | linux-6.12 | all | 1 | 922.424 | 905.207 | 899.202 | 888.107 | 889.561 | 944.648 | 967.825 |
| Production cold | linux-6.12 | extension | 1 | 890.013 | 886.135 | 869.722 | 871.882 | 886.884 | 922.292 | 931.941 |
| Production cold | linux-6.12 | regex | 1 | 885.932 | 899.362 | 944.938 | 886.199 | 896.604 | 921.049 | — |
| Production cold | linux-6.12 | metadata | 1 | 1325.618 | 1332.478 | 1305.877 | 1288.012 | 1311.828 | 1566.341 | 1414.571 |
| Production cold | linux-6.12 | sorted | 1 | 882.865 | 914.605 | 892.971 | 931.328 | 884.765 | 924.150 | 939.683 |
| Production cold | linux-6.12 | traversal-only | 1 | 899.373 | 887.145 | 871.306 | 870.327 | 917.934 | 905.547 | 914.533 |
| Production cold | linux-6.12 | first | 1 | 5.764 | 4.944 | 6.392 | 5.173 | 7.538 | 14.891 | — |
| Production cold | linux-6.12 | startup | 1 | 4.526 | 4.194 | 4.562 | 4.405 | 6.614 | 11.697 | — |
| Production cold | linux-6.12 | default | 8 | 271.380 | 273.568 | 277.207 | 282.500 | 272.946 | 297.533 | — |
| Production cold | linux-6.12 | all | 8 | 261.331 | 255.556 | 281.383 | 272.660 | 274.638 | 283.374 | — |
| Production cold | linux-6.12 | extension | 8 | 263.327 | 280.508 | 282.899 | 282.499 | 284.175 | 292.886 | — |
| Production cold | linux-6.12 | regex | 8 | 273.283 | 267.679 | 285.457 | 287.770 | 284.604 | 284.621 | — |
| Production cold | linux-6.12 | metadata | 8 | 216.000 | 215.498 | 214.310 | 213.996 | 225.098 | 282.911 | — |
| Production cold | linux-6.12 | sorted | 8 | 281.391 | 286.022 | 290.295 | 284.518 | 286.608 | 286.290 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 283.637 | 282.044 | 280.405 | 279.450 | 281.642 | 283.957 | — |
| Production cold | linux-6.12 | first | 8 | 5.734 | 5.030 | 5.975 | 4.926 | 7.182 | 15.304 | — |
| Production cold | linux-6.12 | startup | 8 | 4.224 | 4.126 | 4.592 | 4.442 | 6.517 | 11.393 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 782.443 | 792.370 | 769.992 | 786.165 | 780.220 | 810.143 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 749.322 | 746.879 | 748.118 | 747.897 | 755.252 | 777.367 | 775.533 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 751.349 | 751.624 | 738.068 | 741.631 | 748.859 | 759.797 | 772.228 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 769.548 | 766.231 | 750.256 | 732.839 | 733.399 | 764.132 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 883.476 | 854.878 | 871.676 | 865.354 | 860.453 | 991.338 | 920.268 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 735.368 | 744.847 | 735.811 | 738.185 | 767.992 | 782.870 | 772.770 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 769.985 | 767.373 | 747.904 | 748.919 | 754.272 | 781.974 | 759.734 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.043 | 5.405 | 6.302 | 5.325 | 7.829 | 14.621 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 4.725 | 4.521 | 4.834 | 4.643 | 6.756 | 12.068 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 239.638 | 240.523 | 241.358 | 238.310 | 243.423 | 243.045 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 240.490 | 239.053 | 238.836 | 237.313 | 240.465 | 238.809 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 225.827 | 244.106 | 239.552 | 242.850 | 234.435 | 243.529 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 238.790 | 223.905 | 239.828 | 238.566 | 233.916 | 244.720 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 176.470 | 168.874 | 172.881 | 171.402 | 161.794 | 179.085 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 235.913 | 239.644 | 238.432 | 246.606 | 240.974 | 246.946 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 235.250 | 239.552 | 233.097 | 242.157 | 239.781 | 245.004 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.051 | 5.319 | 6.613 | 5.282 | 7.761 | 15.888 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 4.783 | 4.471 | 4.798 | 4.559 | 6.748 | 11.660 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 23.568 | 23.355 | 23.729 | 23.568 | 25.087 | 37.573 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 22.819 | 23.175 | 22.925 | 22.745 | 24.743 | 36.619 | 44.314 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 23.074 | 22.943 | 23.278 | 22.935 | 24.566 | 36.607 | 47.585 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 21.763 | 21.732 | 21.848 | 21.706 | 23.305 | 31.121 | 44.218 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 8.495 | 8.708 | 8.719 | 8.560 | 12.175 | 16.067 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 8.581 | 8.389 | 8.724 | 8.738 | 11.714 | 15.277 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 8.377 | 8.429 | 8.518 | 8.468 | 11.647 | 15.470 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 7.977 | 7.882 | 8.078 | 8.045 | 11.586 | 14.182 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 585.603 | 594.242 | 584.818 | 585.303 | 585.940 | 632.861 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 609.446 | 594.198 | 600.337 | 600.502 | 603.319 | 627.490 | 622.792 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 607.050 | 634.728 | 619.578 | 598.069 | 615.074 | 657.019 | 629.856 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 606.582 | 611.483 | 619.905 | 615.461 | 598.356 | 638.878 | 612.213 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 163.004 | 169.848 | 169.237 | 178.119 | 176.602 | 196.269 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 166.964 | 192.622 | 164.387 | 181.962 | 158.612 | 194.068 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 148.336 | 189.043 | 163.361 | 188.983 | 164.739 | 191.804 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 163.621 | 189.031 | 159.753 | 186.639 | 163.513 | 191.417 | — |
