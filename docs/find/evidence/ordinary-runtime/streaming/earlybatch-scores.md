| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 34/36 | 35/36 |
| Synthetic cold | 26/36 | 35/36 | 31/36 | 32/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 23/36 | 23/36 | 26/36 | 25/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 8/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.676 | 1.625 | 1.640 | 1.606 | 1.720 | 5.611 | — |
| Synthetic warm | kujo-source | all | 1 | 1.264 | 1.201 | 1.271 | 1.219 | 1.395 | 3.098 | 1.621 |
| Synthetic warm | kujo-source | extension | 1 | 1.289 | 1.267 | 1.289 | 1.271 | 1.407 | 3.559 | 1.769 |
| Synthetic warm | kujo-source | regex | 1 | 1.211 | 1.175 | 1.227 | 1.188 | 1.451 | 3.203 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.575 | 1.518 | 1.597 | 1.508 | 1.728 | 4.260 | 1.958 |
| Synthetic warm | kujo-source | sorted | 1 | 3.052 | 3.049 | 3.077 | 3.031 | 3.205 | 4.888 | 3.266 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.198 | 1.188 | 1.202 | 1.197 | 1.475 | 2.825 | 1.566 |
| Synthetic warm | kujo-source | first | 1 | 1.009 | 0.991 | 1.009 | 0.974 | 1.114 | 2.376 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.981 | 0.939 | 0.973 | 0.963 | 1.029 | 1.755 | — |
| Synthetic warm | kujo-source | default | 8 | 2.086 | 1.577 | 2.194 | 1.579 | 2.091 | 6.930 | — |
| Synthetic warm | kujo-source | all | 8 | 1.258 | 1.213 | 1.288 | 1.209 | 1.862 | 5.433 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.273 | 1.230 | 1.280 | 1.247 | 1.825 | 5.686 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.230 | 1.150 | 1.218 | 1.174 | 1.900 | 4.917 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.039 | 2.019 | 2.129 | 2.026 | 2.026 | 5.944 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.093 | 3.057 | 3.051 | 3.053 | 3.621 | 6.486 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.205 | 1.185 | 1.229 | 1.162 | 1.967 | 4.540 | — |
| Synthetic warm | kujo-source | first | 8 | 1.034 | 0.986 | 1.014 | 0.998 | 1.109 | 3.806 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.973 | 0.989 | 0.954 | 0.963 | 1.058 | 1.770 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.138 | 5.165 | 5.090 | 5.067 | 5.588 | 11.282 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.023 | 17.156 | 16.926 | 17.029 | 18.752 | 31.735 | 25.436 |
| Synthetic warm | generated-30000 | extension | 1 | 16.526 | 16.533 | 16.449 | 16.474 | 17.564 | 30.266 | 32.240 |
| Synthetic warm | generated-30000 | regex | 1 | 16.281 | 16.373 | 16.262 | 16.149 | 19.011 | 31.094 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 66.629 | 66.657 | 64.980 | 66.879 | 71.941 | 159.729 | 80.643 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.741 | 26.706 | 26.720 | 26.632 | 28.440 | 40.382 | 33.464 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.741 | 15.673 | 15.638 | 15.705 | 17.827 | 26.384 | 28.573 |
| Synthetic warm | generated-30000 | first | 1 | 0.977 | 0.947 | 0.988 | 0.988 | 1.103 | 2.589 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.948 | 0.936 | 1.056 | 0.925 | 1.086 | 1.744 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.643 | 3.642 | 3.525 | 3.577 | 3.637 | 8.962 | — |
| Synthetic warm | generated-30000 | all | 8 | 7.751 | 8.004 | 7.913 | 7.466 | 8.629 | 17.181 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.170 | 7.096 | 7.158 | 7.062 | 8.167 | 15.873 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.140 | 7.094 | 7.318 | 7.103 | 8.586 | 15.845 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 21.180 | 21.430 | 21.337 | 21.034 | 25.781 | 50.792 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 19.461 | 18.625 | 18.192 | 18.785 | 19.658 | 26.718 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 6.798 | 6.806 | 6.826 | 7.028 | 7.988 | 13.779 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.040 | 1.010 | 1.027 | 0.985 | 1.147 | 3.765 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.942 | 0.933 | 0.959 | 0.948 | 1.034 | 1.749 | — |
| Synthetic cold | kujo-source | default | 1 | 11.656 | 11.258 | 11.215 | 11.094 | 11.320 | 22.734 | — |
| Synthetic cold | kujo-source | all | 1 | 8.717 | 7.334 | 8.579 | 7.774 | 8.733 | 15.939 | 9.388 |
| Synthetic cold | kujo-source | extension | 1 | 8.858 | 7.578 | 8.615 | 8.016 | 8.951 | 17.141 | 10.207 |
| Synthetic cold | kujo-source | regex | 1 | 8.889 | 7.816 | 8.047 | 7.848 | 9.246 | 16.517 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.477 | 8.689 | 9.527 | 9.435 | 9.961 | 17.948 | 11.228 |
| Synthetic cold | kujo-source | sorted | 1 | 14.199 | 13.657 | 14.021 | 14.286 | 14.921 | 20.643 | 14.685 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.692 | 8.563 | 9.195 | 8.306 | 9.010 | 16.064 | 10.160 |
| Synthetic cold | kujo-source | first | 1 | 7.235 | 5.329 | 6.263 | 6.100 | 6.747 | 12.972 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.234 | 5.194 | 5.244 | 4.805 | 6.188 | 10.813 | — |
| Synthetic cold | kujo-source | default | 8 | 11.373 | 9.943 | 11.372 | 10.889 | 11.063 | 22.739 | — |
| Synthetic cold | kujo-source | all | 8 | 8.779 | 7.611 | 8.058 | 7.407 | 9.201 | 16.752 | — |
| Synthetic cold | kujo-source | extension | 8 | 7.937 | 6.965 | 8.884 | 8.124 | 8.943 | 17.874 | — |
| Synthetic cold | kujo-source | regex | 8 | 7.598 | 6.950 | 8.360 | 7.579 | 9.146 | 17.534 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.789 | 7.872 | 9.109 | 8.577 | 9.134 | 17.962 | — |
| Synthetic cold | kujo-source | sorted | 8 | 15.229 | 14.468 | 14.269 | 14.536 | 14.698 | 22.347 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.872 | 7.989 | 8.409 | 8.014 | 8.723 | 17.614 | — |
| Synthetic cold | kujo-source | first | 8 | 6.183 | 5.456 | 6.398 | 5.684 | 7.547 | 14.694 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.933 | 4.628 | 5.234 | 4.940 | 6.120 | 11.103 | — |
| Synthetic cold | generated-30000 | default | 1 | 45.651 | 44.681 | 45.518 | 44.987 | 46.631 | 59.060 | — |
| Synthetic cold | generated-30000 | all | 1 | 102.672 | 103.491 | 104.274 | 108.315 | 106.461 | 124.434 | 117.103 |
| Synthetic cold | generated-30000 | extension | 1 | 100.278 | 95.374 | 98.845 | 99.921 | 98.675 | 119.544 | 113.289 |
| Synthetic cold | generated-30000 | regex | 1 | 98.265 | 102.374 | 98.552 | 99.888 | 103.167 | 124.701 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 318.598 | 320.347 | 324.568 | 321.377 | 333.242 | 429.066 | 339.742 |
| Synthetic cold | generated-30000 | sorted | 1 | 127.227 | 124.060 | 117.015 | 112.423 | 119.634 | 145.119 | 128.476 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 96.378 | 93.571 | 96.551 | 100.615 | 96.842 | 119.638 | 108.976 |
| Synthetic cold | generated-30000 | first | 1 | 6.161 | 5.187 | 6.047 | 5.583 | 8.126 | 15.045 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.484 | 5.962 | 6.277 | 5.839 | 8.593 | 12.583 | — |
| Synthetic cold | generated-30000 | default | 8 | 22.591 | 20.244 | 22.005 | 23.727 | 22.765 | 36.093 | — |
| Synthetic cold | generated-30000 | all | 8 | 23.697 | 24.443 | 25.786 | 24.524 | 25.162 | 40.807 | — |
| Synthetic cold | generated-30000 | extension | 8 | 26.136 | 24.223 | 25.312 | 24.543 | 25.315 | 42.521 | — |
| Synthetic cold | generated-30000 | regex | 8 | 24.521 | 24.399 | 24.805 | 24.205 | 24.936 | 43.382 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 91.092 | 88.831 | 91.224 | 89.636 | 97.185 | 129.816 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.089 | 38.871 | 38.126 | 37.441 | 39.286 | 51.385 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 24.698 | 23.545 | 24.071 | 23.345 | 23.677 | 34.447 | — |
| Synthetic cold | generated-30000 | first | 8 | 6.424 | 5.339 | 6.299 | 6.163 | 6.857 | 14.664 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.019 | 4.795 | 5.124 | 4.713 | 6.469 | 10.926 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.064 | 110.960 | 110.841 | 110.753 | 124.024 | 235.786 | — |
| Million entries warm | generated-1000000 | all | 1 | 522.972 | 516.890 | 514.366 | 515.467 | 571.777 | 935.239 | 770.529 |
| Million entries warm | generated-1000000 | extension | 1 | 492.901 | 493.770 | 495.355 | 493.597 | 526.794 | 878.873 | 987.428 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 473.287 | 474.194 | 474.904 | 475.054 | 539.779 | 751.729 | 862.412 |
| Million entries warm | generated-1000000 | default | 8 | 41.493 | 40.193 | 40.406 | 40.763 | 48.144 | 95.036 | — |
| Million entries warm | generated-1000000 | all | 8 | 180.466 | 180.241 | 179.826 | 179.166 | 206.555 | 330.678 | — |
| Million entries warm | generated-1000000 | extension | 8 | 170.950 | 170.322 | 170.660 | 170.592 | 188.669 | 303.135 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 164.650 | 165.616 | 163.983 | 163.926 | 191.285 | 270.781 | — |
| Production warm | linux-6.12 | default | 1 | 82.641 | 82.503 | 82.563 | 82.298 | 88.994 | 146.478 | — |
| Production warm | linux-6.12 | all | 1 | 76.875 | 76.660 | 76.828 | 76.607 | 84.555 | 135.438 | 142.921 |
| Production warm | linux-6.12 | extension | 1 | 73.979 | 73.854 | 74.089 | 73.941 | 78.901 | 115.745 | 162.894 |
| Production warm | linux-6.12 | regex | 1 | 73.498 | 73.531 | 73.516 | 73.468 | 84.093 | 118.451 | — |
| Production warm | linux-6.12 | metadata | 1 | 227.606 | 228.329 | 228.236 | 228.298 | 250.006 | 520.738 | 316.456 |
| Production warm | linux-6.12 | sorted | 1 | 100.448 | 100.521 | 99.878 | 100.288 | 107.846 | 167.502 | 165.973 |
| Production warm | linux-6.12 | traversal-only | 1 | 73.136 | 73.539 | 73.610 | 73.255 | 82.501 | 113.284 | 154.268 |
| Production warm | linux-6.12 | first | 1 | 1.006 | 0.975 | 1.030 | 0.962 | 1.091 | 2.436 | — |
| Production warm | linux-6.12 | startup | 1 | 0.954 | 0.948 | 0.944 | 0.926 | 1.036 | 1.725 | — |
| Production warm | linux-6.12 | default | 8 | 29.651 | 29.384 | 29.448 | 29.336 | 33.581 | 56.548 | — |
| Production warm | linux-6.12 | all | 8 | 27.700 | 27.638 | 27.404 | 27.518 | 32.231 | 49.270 | — |
| Production warm | linux-6.12 | extension | 8 | 26.090 | 25.833 | 25.692 | 25.704 | 29.458 | 45.573 | — |
| Production warm | linux-6.12 | regex | 8 | 25.935 | 25.586 | 25.617 | 25.653 | 30.888 | 46.342 | — |
| Production warm | linux-6.12 | metadata | 8 | 73.093 | 72.553 | 72.528 | 72.476 | 86.300 | 166.737 | — |
| Production warm | linux-6.12 | sorted | 8 | 56.914 | 56.344 | 55.803 | 55.953 | 59.968 | 75.574 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 25.663 | 25.596 | 25.776 | 25.462 | 30.254 | 42.423 | — |
| Production warm | linux-6.12 | first | 8 | 1.018 | 0.993 | 1.019 | 0.976 | 1.117 | 3.590 | — |
| Production warm | linux-6.12 | startup | 8 | 0.964 | 0.931 | 0.973 | 0.932 | 1.023 | 1.773 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 63.138 | 63.484 | 63.641 | 63.236 | 65.508 | 99.590 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 49.285 | 49.270 | 49.543 | 49.091 | 52.595 | 81.955 | 103.343 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 47.774 | 47.795 | 47.889 | 47.495 | 50.342 | 70.443 | 111.660 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 47.813 | 47.702 | 47.786 | 47.709 | 52.044 | 72.066 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 95.817 | 95.277 | 96.598 | 96.198 | 102.578 | 212.021 | 156.079 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 59.185 | 59.273 | 59.008 | 58.944 | 62.183 | 102.706 | 111.302 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 47.602 | 47.597 | 47.733 | 47.586 | 51.139 | 69.314 | 108.198 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.999 | 1.001 | 1.013 | 0.963 | 1.107 | 2.433 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.986 | 0.942 | 0.967 | 0.936 | 1.035 | 1.755 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 23.910 | 23.698 | 24.050 | 23.669 | 26.304 | 40.813 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.037 | 18.167 | 17.763 | 17.881 | 20.266 | 30.877 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.722 | 16.684 | 16.554 | 16.566 | 19.364 | 27.659 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 16.734 | 16.522 | 16.695 | 16.574 | 19.761 | 28.580 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.886 | 32.051 | 31.895 | 31.872 | 38.034 | 68.717 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 29.059 | 29.388 | 28.336 | 28.704 | 31.249 | 41.864 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 16.573 | 16.595 | 16.796 | 16.909 | 19.147 | 27.446 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.000 | 0.994 | 1.018 | 0.987 | 1.123 | 3.635 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.951 | 0.923 | 0.955 | 0.934 | 1.034 | 1.752 | — |
| Production cold | linux-6.12 | default | 1 | 813.339 | 802.001 | 816.526 | 797.899 | 817.344 | 979.804 | — |
| Production cold | linux-6.12 | all | 1 | 854.941 | 816.881 | 815.691 | 799.752 | 843.742 | 920.816 | 911.663 |
| Production cold | linux-6.12 | extension | 1 | 906.521 | 907.606 | 897.845 | 905.489 | 916.536 | 990.121 | 1004.972 |
| Production cold | linux-6.12 | regex | 1 | 862.667 | 856.307 | 831.615 | 831.136 | 856.233 | 892.269 | — |
| Production cold | linux-6.12 | metadata | 1 | 1398.331 | 1404.337 | 1437.635 | 1412.377 | 1446.086 | 1863.737 | 1513.782 |
| Production cold | linux-6.12 | sorted | 1 | 843.307 | 849.271 | 850.723 | 876.942 | 868.894 | 970.070 | 924.841 |
| Production cold | linux-6.12 | traversal-only | 1 | 830.085 | 797.064 | 815.420 | 811.569 | 806.924 | 858.267 | 898.074 |
| Production cold | linux-6.12 | first | 1 | 6.926 | 6.705 | 6.663 | 6.166 | 7.665 | 14.996 | — |
| Production cold | linux-6.12 | startup | 1 | 5.709 | 5.008 | 5.321 | 4.885 | 6.902 | 11.613 | — |
| Production cold | linux-6.12 | default | 8 | 313.265 | 313.122 | 308.534 | 296.962 | 323.891 | 358.382 | — |
| Production cold | linux-6.12 | all | 8 | 313.373 | 311.568 | 315.139 | 310.077 | 317.819 | 329.490 | — |
| Production cold | linux-6.12 | extension | 8 | 313.494 | 309.385 | 319.358 | 317.220 | 320.748 | 325.406 | — |
| Production cold | linux-6.12 | regex | 8 | 315.079 | 312.503 | 312.940 | 317.037 | 315.740 | 329.740 | — |
| Production cold | linux-6.12 | metadata | 8 | 333.400 | 335.130 | 332.627 | 335.516 | 339.096 | 416.246 | — |
| Production cold | linux-6.12 | sorted | 8 | 328.712 | 331.123 | 331.405 | 334.706 | 331.093 | 360.873 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 317.840 | 321.532 | 319.587 | 319.197 | 312.292 | 323.542 | — |
| Production cold | linux-6.12 | first | 8 | 6.285 | 5.308 | 6.892 | 5.702 | 7.040 | 14.713 | — |
| Production cold | linux-6.12 | startup | 8 | 5.256 | 4.917 | 5.326 | 5.085 | 6.303 | 11.128 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 758.565 | 755.808 | 746.849 | 731.398 | 732.745 | 805.158 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 690.943 | 679.808 | 706.197 | 693.048 | 713.451 | 764.357 | 785.072 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 699.910 | 713.156 | 719.664 | 728.147 | 697.717 | 737.783 | 800.610 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 719.382 | 705.779 | 709.945 | 724.487 | 692.883 | 737.474 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 879.523 | 933.130 | 923.436 | 891.057 | 895.086 | 1073.258 | 1004.947 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 751.739 | 764.900 | 748.086 | 729.277 | 751.753 | 817.463 | 805.469 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 758.935 | 767.021 | 752.163 | 735.703 | 764.966 | 817.312 | 820.348 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.965 | 6.065 | 6.925 | 6.373 | 8.144 | 14.681 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.566 | 5.426 | 5.875 | 5.216 | 6.940 | 12.150 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 278.513 | 264.481 | 255.826 | 256.600 | 254.872 | 288.075 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 262.922 | 256.668 | 255.009 | 257.312 | 257.819 | 265.220 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 257.297 | 256.744 | 254.605 | 257.786 | 256.342 | 262.632 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 257.587 | 256.529 | 257.258 | 258.170 | 250.575 | 263.752 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 269.563 | 276.601 | 264.738 | 275.711 | 281.687 | 286.754 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 277.100 | 265.832 | 267.858 | 267.427 | 269.394 | 279.210 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 260.167 | 256.126 | 256.805 | 257.503 | 253.867 | 262.524 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.624 | 5.823 | 6.800 | 5.955 | 7.365 | 14.622 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.423 | 4.878 | 5.415 | 5.327 | 6.694 | 10.946 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 33.142 | 33.124 | 33.064 | 32.932 | 37.739 | 55.801 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 32.447 | 32.655 | 32.426 | 32.347 | 36.437 | 54.331 | 74.090 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 32.616 | 32.746 | 32.612 | 32.508 | 36.563 | 55.603 | 78.902 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 32.511 | 32.500 | 32.448 | 32.511 | 36.851 | 49.236 | 77.535 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.559 | 13.423 | 13.212 | 13.207 | 20.163 | 23.875 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.142 | 13.337 | 13.204 | 13.269 | 19.227 | 23.263 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.014 | 12.999 | 12.836 | 12.991 | 19.119 | 24.145 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.798 | 12.706 | 12.616 | 12.794 | 19.454 | 21.417 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 567.498 | 562.002 | 549.008 | 559.417 | 589.864 | 623.924 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 561.737 | 582.428 | 557.960 | 569.992 | 570.086 | 649.466 | 611.063 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 588.374 | 572.623 | 565.972 | 577.172 | 568.314 | 627.908 | 612.624 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 563.938 | 563.605 | 567.442 | 553.806 | 574.112 | 595.497 | 632.258 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 189.331 | 185.622 | 194.248 | 191.720 | 200.351 | 192.308 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 191.042 | 189.411 | 191.735 | 188.723 | 227.164 | 219.790 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 191.206 | 189.131 | 190.284 | 189.300 | 199.408 | 210.615 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 190.484 | 191.518 | 194.855 | 192.683 | 199.354 | 196.514 | — |
