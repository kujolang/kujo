| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 35/36 | 36/36 |
| Synthetic cold | 25/36 | 32/36 | 29/36 | 33/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 24/36 | 26/36 | 23/36 | 24/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 4/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.485 | 1.433 | 1.440 | 1.408 | 1.492 | 4.870 | — |
| Synthetic warm | kujo-source | all | 1 | 1.122 | 1.105 | 1.150 | 1.086 | 1.246 | 2.696 | 1.426 |
| Synthetic warm | kujo-source | extension | 1 | 1.143 | 1.131 | 1.151 | 1.116 | 1.249 | 3.043 | 1.450 |
| Synthetic warm | kujo-source | regex | 1 | 1.065 | 1.038 | 1.055 | 1.032 | 1.242 | 2.737 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.384 | 1.319 | 1.361 | 1.344 | 1.504 | 3.571 | 1.645 |
| Synthetic warm | kujo-source | sorted | 1 | 2.771 | 2.741 | 2.779 | 2.787 | 2.876 | 4.456 | 2.930 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.072 | 1.046 | 1.081 | 1.037 | 1.283 | 2.519 | 1.388 |
| Synthetic warm | kujo-source | first | 1 | 0.931 | 0.899 | 0.945 | 0.901 | 1.025 | 2.138 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.889 | 0.858 | 0.890 | 0.875 | 0.946 | 1.603 | — |
| Synthetic warm | kujo-source | default | 8 | 1.433 | 1.412 | 1.457 | 1.380 | 1.975 | 5.842 | — |
| Synthetic warm | kujo-source | all | 8 | 1.141 | 1.092 | 1.138 | 1.109 | 1.670 | 4.324 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.129 | 1.103 | 1.145 | 1.105 | 1.670 | 4.707 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.098 | 1.058 | 1.097 | 1.054 | 1.747 | 5.135 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.341 | 1.320 | 1.363 | 1.308 | 1.835 | 5.767 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.759 | 2.726 | 2.799 | 2.714 | 3.406 | 6.374 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.094 | 1.069 | 1.117 | 1.074 | 1.773 | 4.265 | — |
| Synthetic warm | kujo-source | first | 8 | 0.929 | 0.886 | 0.920 | 0.895 | 1.002 | 3.974 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.868 | 0.860 | 0.867 | 0.845 | 0.923 | 1.528 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.909 | 4.844 | 4.936 | 4.859 | 5.227 | 10.507 | — |
| Synthetic warm | generated-30000 | all | 1 | 16.761 | 16.685 | 16.940 | 16.676 | 18.065 | 29.390 | 23.265 |
| Synthetic warm | generated-30000 | extension | 1 | 16.184 | 16.163 | 16.229 | 16.184 | 17.057 | 28.896 | 30.286 |
| Synthetic warm | generated-30000 | regex | 1 | 16.244 | 16.363 | 16.083 | 16.034 | 18.449 | 29.962 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 60.136 | 59.994 | 59.778 | 59.897 | 65.546 | 141.998 | 68.563 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.149 | 26.264 | 26.121 | 25.909 | 27.481 | 42.817 | 31.142 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.796 | 15.727 | 15.784 | 15.637 | 17.577 | 25.662 | 27.316 |
| Synthetic warm | generated-30000 | first | 1 | 0.928 | 0.905 | 0.931 | 0.890 | 1.012 | 2.382 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.908 | 0.890 | 0.896 | 0.892 | 0.956 | 1.618 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.508 | 3.461 | 3.720 | 3.550 | 3.685 | 8.711 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.226 | 8.109 | 7.936 | 8.541 | 9.043 | 17.216 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.458 | 7.434 | 7.467 | 7.441 | 8.672 | 16.238 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.581 | 7.422 | 7.531 | 7.445 | 8.911 | 17.474 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 20.926 | 20.827 | 21.379 | 21.006 | 24.006 | 48.478 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.357 | 18.870 | 18.555 | 18.922 | 19.646 | 26.417 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.053 | 6.999 | 7.100 | 7.022 | 8.171 | 14.533 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.967 | 0.934 | 0.967 | 0.936 | 1.099 | 5.198 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.898 | 0.881 | 0.910 | 0.887 | 0.989 | 1.656 | — |
| Synthetic cold | kujo-source | default | 1 | 14.693 | 12.662 | 14.082 | 12.186 | 14.919 | 27.506 | — |
| Synthetic cold | kujo-source | all | 1 | 9.740 | 8.500 | 9.381 | 8.443 | 10.977 | 18.645 | 11.108 |
| Synthetic cold | kujo-source | extension | 1 | 11.196 | 8.922 | 9.995 | 9.156 | 11.350 | 20.488 | 12.040 |
| Synthetic cold | kujo-source | regex | 1 | 10.266 | 8.956 | 9.884 | 9.195 | 12.687 | 25.454 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.861 | 10.420 | 11.688 | 10.128 | 13.920 | 23.897 | 14.503 |
| Synthetic cold | kujo-source | sorted | 1 | 18.173 | 18.567 | 17.116 | 16.998 | 19.876 | 25.354 | 17.531 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.588 | 8.691 | 9.934 | 9.319 | 10.890 | 19.323 | 12.134 |
| Synthetic cold | kujo-source | first | 1 | 7.192 | 6.047 | 7.259 | 6.397 | 9.719 | 16.069 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.964 | 5.935 | 6.704 | 6.096 | 8.367 | 14.762 | — |
| Synthetic cold | kujo-source | default | 8 | 12.974 | 12.224 | 13.075 | 11.816 | 13.789 | 27.322 | — |
| Synthetic cold | kujo-source | all | 8 | 9.539 | 8.133 | 9.577 | 7.956 | 9.829 | 19.447 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.840 | 8.659 | 9.688 | 8.292 | 10.254 | 20.706 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.575 | 8.211 | 9.472 | 8.144 | 10.124 | 20.308 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.532 | 9.382 | 10.848 | 9.325 | 10.479 | 22.580 | — |
| Synthetic cold | kujo-source | sorted | 8 | 17.867 | 17.563 | 17.593 | 17.958 | 17.162 | 25.795 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.567 | 9.210 | 9.894 | 8.839 | 10.018 | 20.743 | — |
| Synthetic cold | kujo-source | first | 8 | 7.410 | 6.210 | 7.088 | 6.032 | 8.488 | 18.459 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.437 | 5.533 | 6.006 | 5.496 | 7.786 | 13.125 | — |
| Synthetic cold | generated-30000 | default | 1 | 56.998 | 55.045 | 59.609 | 58.751 | 56.411 | 71.125 | — |
| Synthetic cold | generated-30000 | all | 1 | 122.397 | 117.961 | 115.950 | 117.098 | 121.566 | 149.428 | 133.098 |
| Synthetic cold | generated-30000 | extension | 1 | 123.779 | 120.447 | 118.214 | 120.396 | 125.181 | 149.286 | 143.575 |
| Synthetic cold | generated-30000 | regex | 1 | 128.096 | 132.430 | 121.879 | 115.484 | 127.358 | 152.108 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 324.044 | 323.896 | 321.827 | 323.860 | 327.007 | 425.926 | 338.129 |
| Synthetic cold | generated-30000 | sorted | 1 | 136.670 | 134.164 | 135.286 | 132.987 | 138.191 | 162.775 | 149.478 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 114.880 | 114.630 | 114.690 | 114.769 | 116.817 | 135.131 | 130.095 |
| Synthetic cold | generated-30000 | first | 1 | 8.158 | 6.622 | 7.339 | 6.140 | 9.651 | 18.142 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.135 | 5.499 | 7.149 | 5.596 | 8.652 | 13.577 | — |
| Synthetic cold | generated-30000 | default | 8 | 27.038 | 26.245 | 26.592 | 25.702 | 26.706 | 41.312 | — |
| Synthetic cold | generated-30000 | all | 8 | 33.085 | 31.348 | 31.554 | 29.592 | 31.229 | 47.807 | — |
| Synthetic cold | generated-30000 | extension | 8 | 32.421 | 29.833 | 31.568 | 30.251 | 30.370 | 48.630 | — |
| Synthetic cold | generated-30000 | regex | 8 | 31.121 | 30.988 | 31.167 | 29.266 | 32.184 | 49.232 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 95.307 | 94.993 | 96.347 | 94.630 | 101.203 | 136.146 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.090 | 46.369 | 46.852 | 45.483 | 46.803 | 63.163 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 33.032 | 31.313 | 32.569 | 31.188 | 31.090 | 44.838 | — |
| Synthetic cold | generated-30000 | first | 8 | 8.337 | 6.616 | 8.221 | 6.307 | 10.671 | 21.515 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.757 | 6.202 | 6.541 | 6.089 | 8.618 | 15.200 | — |
| Million entries warm | generated-1000000 | default | 1 | 109.609 | 110.106 | 110.146 | 110.513 | 121.645 | 224.909 | — |
| Million entries warm | generated-1000000 | all | 1 | 519.745 | 519.671 | 521.040 | 518.078 | 564.585 | 873.656 | 726.791 |
| Million entries warm | generated-1000000 | extension | 1 | 495.145 | 495.231 | 493.922 | 492.667 | 526.093 | 825.088 | 943.418 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 478.487 | 477.155 | 479.665 | 477.677 | 535.672 | 728.725 | 841.819 |
| Million entries warm | generated-1000000 | default | 8 | 42.507 | 42.482 | 42.624 | 42.511 | 49.271 | 99.713 | — |
| Million entries warm | generated-1000000 | all | 8 | 191.519 | 191.985 | 191.252 | 191.126 | 219.933 | 337.133 | — |
| Million entries warm | generated-1000000 | extension | 8 | 181.348 | 183.686 | 182.150 | 182.850 | 198.861 | 311.995 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 175.202 | 174.024 | 175.102 | 175.331 | 200.445 | 273.189 | — |
| Production warm | linux-6.12 | default | 1 | 77.160 | 77.388 | 77.940 | 77.891 | 82.667 | 143.623 | — |
| Production warm | linux-6.12 | all | 1 | 73.745 | 73.055 | 72.245 | 72.163 | 77.579 | 124.552 | 120.103 |
| Production warm | linux-6.12 | extension | 1 | 71.115 | 71.598 | 71.261 | 71.081 | 73.621 | 107.686 | 142.289 |
| Production warm | linux-6.12 | regex | 1 | 70.296 | 70.745 | 70.945 | 70.377 | 78.228 | 110.001 | — |
| Production warm | linux-6.12 | metadata | 1 | 201.278 | 201.024 | 201.830 | 200.829 | 218.465 | 446.365 | 260.646 |
| Production warm | linux-6.12 | sorted | 1 | 96.036 | 95.971 | 97.167 | 95.878 | 100.933 | 175.297 | 143.509 |
| Production warm | linux-6.12 | traversal-only | 1 | 71.343 | 70.861 | 71.030 | 70.914 | 77.134 | 106.102 | 134.602 |
| Production warm | linux-6.12 | first | 1 | 0.935 | 0.917 | 0.927 | 0.916 | 1.017 | 2.350 | — |
| Production warm | linux-6.12 | startup | 1 | 0.912 | 0.862 | 0.885 | 0.872 | 0.959 | 1.627 | — |
| Production warm | linux-6.12 | default | 8 | 29.453 | 29.524 | 29.926 | 29.789 | 33.182 | 55.995 | — |
| Production warm | linux-6.12 | all | 8 | 27.827 | 28.062 | 27.868 | 27.934 | 31.521 | 48.970 | — |
| Production warm | linux-6.12 | extension | 8 | 26.291 | 26.327 | 26.436 | 26.322 | 29.507 | 44.633 | — |
| Production warm | linux-6.12 | regex | 8 | 26.336 | 26.189 | 26.336 | 26.171 | 30.891 | 45.776 | — |
| Production warm | linux-6.12 | metadata | 8 | 70.069 | 70.042 | 69.572 | 69.486 | 78.728 | 152.121 | — |
| Production warm | linux-6.12 | sorted | 8 | 52.944 | 53.992 | 54.945 | 54.468 | 59.854 | 73.010 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.225 | 26.096 | 26.092 | 25.977 | 29.995 | 42.971 | — |
| Production warm | linux-6.12 | first | 8 | 0.939 | 0.920 | 0.949 | 0.912 | 1.038 | 3.540 | — |
| Production warm | linux-6.12 | startup | 8 | 0.884 | 0.877 | 0.912 | 0.877 | 0.952 | 1.635 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 60.776 | 60.712 | 60.954 | 60.359 | 61.019 | 95.629 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 45.944 | 46.018 | 46.095 | 46.414 | 47.025 | 73.375 | 82.857 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 45.509 | 45.480 | 45.227 | 45.434 | 45.498 | 63.826 | 92.323 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 43.343 | 44.527 | 44.370 | 44.333 | 46.493 | 63.640 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 86.938 | 87.081 | 86.912 | 87.231 | 91.733 | 188.181 | 127.620 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 56.310 | 56.401 | 56.205 | 56.182 | 57.214 | 101.804 | 91.803 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 46.194 | 46.209 | 46.105 | 46.032 | 47.519 | 63.631 | 89.990 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.940 | 0.902 | 0.940 | 0.916 | 1.033 | 2.248 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.892 | 0.879 | 0.896 | 0.870 | 0.947 | 1.635 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 24.673 | 24.607 | 24.823 | 24.524 | 26.255 | 40.918 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.050 | 17.990 | 18.118 | 18.146 | 20.353 | 30.158 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.942 | 17.157 | 17.033 | 17.109 | 18.693 | 27.886 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.088 | 17.117 | 17.007 | 17.099 | 19.112 | 28.590 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.561 | 31.825 | 31.594 | 31.642 | 35.590 | 64.015 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.639 | 28.212 | 28.656 | 28.369 | 31.813 | 39.159 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.288 | 17.176 | 17.248 | 17.275 | 19.189 | 27.387 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.947 | 0.932 | 0.953 | 0.925 | 1.047 | 3.022 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.908 | 0.885 | 0.910 | 0.876 | 0.974 | 1.633 | — |
| Production cold | linux-6.12 | default | 1 | 1015.239 | 1028.365 | 1068.224 | 1067.283 | 1037.232 | 1217.180 | — |
| Production cold | linux-6.12 | all | 1 | 1035.709 | 1031.009 | 1023.518 | 1023.741 | 1051.713 | 1161.718 | 1106.758 |
| Production cold | linux-6.12 | extension | 1 | 1005.509 | 1008.573 | 1017.826 | 1019.011 | 1022.821 | 1063.296 | 1140.103 |
| Production cold | linux-6.12 | regex | 1 | 1011.975 | 994.658 | 1016.776 | 1002.116 | 1024.995 | 1063.360 | — |
| Production cold | linux-6.12 | metadata | 1 | 1581.450 | 1569.374 | 1559.624 | 1554.486 | 1578.012 | 2011.384 | 1661.039 |
| Production cold | linux-6.12 | sorted | 1 | 1065.441 | 1066.906 | 1071.746 | 1032.817 | 1063.163 | 1207.491 | 1113.362 |
| Production cold | linux-6.12 | traversal-only | 1 | 1033.058 | 1036.069 | 1019.184 | 1040.033 | 1030.291 | 1083.251 | 1111.224 |
| Production cold | linux-6.12 | first | 1 | 7.840 | 6.545 | 7.225 | 6.204 | 8.666 | 16.971 | — |
| Production cold | linux-6.12 | startup | 1 | 6.419 | 5.300 | 5.981 | 5.782 | 7.834 | 14.050 | — |
| Production cold | linux-6.12 | default | 8 | 314.638 | 315.689 | 312.923 | 315.178 | 320.609 | 353.181 | — |
| Production cold | linux-6.12 | all | 8 | 317.132 | 311.791 | 307.667 | 310.831 | 312.889 | 317.475 | — |
| Production cold | linux-6.12 | extension | 8 | 312.110 | 315.599 | 316.504 | 312.985 | 313.128 | 329.776 | — |
| Production cold | linux-6.12 | regex | 8 | 315.605 | 311.511 | 316.529 | 313.457 | 320.909 | 318.334 | — |
| Production cold | linux-6.12 | metadata | 8 | 343.480 | 338.579 | 339.807 | 336.271 | 348.671 | 422.417 | — |
| Production cold | linux-6.12 | sorted | 8 | 334.570 | 333.189 | 328.983 | 331.413 | 335.029 | 363.480 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 316.379 | 311.560 | 320.325 | 317.506 | 315.816 | 323.878 | — |
| Production cold | linux-6.12 | first | 8 | 7.419 | 6.014 | 7.291 | 6.317 | 9.033 | 17.457 | — |
| Production cold | linux-6.12 | startup | 8 | 6.336 | 5.450 | 6.286 | 5.453 | 8.056 | 13.698 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 896.162 | 900.421 | 908.664 | 915.101 | 895.476 | 986.399 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 868.474 | 868.421 | 893.213 | 890.682 | 887.855 | 962.156 | 932.459 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 871.201 | 876.855 | 861.064 | 857.214 | 875.326 | 919.562 | 926.671 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 869.564 | 877.842 | 865.248 | 871.916 | 867.874 | 898.263 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1033.769 | 1034.384 | 1055.665 | 1048.558 | 1042.483 | 1212.030 | 1080.142 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 901.530 | 927.007 | 900.523 | 919.790 | 896.972 | 1001.294 | 947.839 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 881.569 | 884.367 | 887.530 | 898.330 | 886.927 | 934.742 | 950.878 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.987 | 7.506 | 8.529 | 7.318 | 10.822 | 21.169 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.761 | 6.511 | 7.431 | 7.011 | 9.877 | 16.951 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 261.860 | 271.262 | 286.891 | 278.164 | 276.478 | 299.863 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 267.627 | 259.213 | 262.844 | 274.528 | 263.676 | 292.496 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 258.767 | 261.973 | 267.394 | 263.724 | 259.999 | 294.480 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 270.381 | 276.977 | 258.880 | 258.385 | 265.621 | 292.591 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 289.605 | 285.383 | 283.154 | 257.871 | 268.318 | 300.823 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 285.241 | 272.326 | 270.531 | 268.344 | 275.929 | 296.296 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 261.868 | 258.135 | 275.964 | 263.420 | 270.858 | 269.336 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.188 | 6.600 | 8.148 | 7.265 | 9.607 | 18.586 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.697 | 5.822 | 6.508 | 5.905 | 8.414 | 15.424 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 31.793 | 31.876 | 31.838 | 31.933 | 34.745 | 52.744 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 31.079 | 31.262 | 31.496 | 31.164 | 33.466 | 52.091 | 60.356 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 31.196 | 31.507 | 31.877 | 31.786 | 33.781 | 53.692 | 65.895 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 31.162 | 31.265 | 31.456 | 31.312 | 33.789 | 44.630 | 63.368 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.565 | 13.628 | 13.496 | 13.396 | 19.082 | 23.399 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.112 | 13.036 | 12.966 | 12.947 | 18.037 | 22.202 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.008 | 12.759 | 12.725 | 12.808 | 17.769 | 23.000 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.474 | 12.482 | 12.399 | 12.399 | 17.699 | 20.800 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 648.907 | 637.776 | 624.310 | 629.405 | 632.826 | 705.550 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 645.934 | 636.302 | 623.625 | 635.744 | 627.219 | 708.570 | 672.723 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 638.712 | 632.373 | 632.761 | 625.859 | 632.770 | 720.015 | 683.428 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 650.133 | 644.234 | 644.156 | 650.421 | 633.298 | 663.277 | 686.804 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 203.553 | 197.006 | 223.766 | 201.629 | 227.259 | 231.218 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 205.436 | 212.661 | 222.478 | 196.422 | 206.966 | 230.880 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 198.386 | 222.394 | 222.901 | 197.087 | 231.343 | 236.152 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 203.532 | 222.147 | 196.510 | 197.605 | 225.974 | 230.133 | — |
