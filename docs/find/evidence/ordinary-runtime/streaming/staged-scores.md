| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 34/36 | 36/36 | 35/36 | 35/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 33/36 | 33/36 | 33/36 | 34/36 |
| Production cold | 30/36 | 28/36 | 27/36 | 29/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 5/8 | 6/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.707 | 1.652 | 1.617 | 1.586 | 1.714 | 5.515 | — |
| Synthetic warm | kujo-source | all | 1 | 1.277 | 1.269 | 1.254 | 1.207 | 1.452 | 3.280 | 1.612 |
| Synthetic warm | kujo-source | extension | 1 | 1.304 | 1.257 | 1.266 | 1.211 | 1.440 | 3.570 | 1.709 |
| Synthetic warm | kujo-source | regex | 1 | 1.189 | 1.118 | 1.174 | 1.122 | 1.483 | 3.189 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.457 | 1.365 | 1.480 | 1.391 | 1.637 | 4.081 | 1.803 |
| Synthetic warm | kujo-source | sorted | 1 | 3.034 | 2.964 | 3.030 | 2.952 | 3.179 | 4.878 | 3.098 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.176 | 1.154 | 1.178 | 1.142 | 1.458 | 2.888 | 1.568 |
| Synthetic warm | kujo-source | first | 1 | 1.041 | 0.978 | 1.004 | 0.939 | 1.117 | 2.411 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.959 | 0.920 | 0.977 | 0.912 | 1.035 | 1.813 | — |
| Synthetic warm | kujo-source | default | 8 | 1.640 | 2.141 | 1.669 | 1.555 | 2.385 | 7.320 | — |
| Synthetic warm | kujo-source | all | 8 | 1.233 | 1.204 | 1.241 | 1.226 | 1.932 | 4.903 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.284 | 1.228 | 1.303 | 1.202 | 1.936 | 6.054 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.283 | 1.195 | 1.274 | 1.177 | 1.982 | 5.070 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.154 | 2.125 | 2.013 | 2.097 | 2.131 | 6.404 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.138 | 3.141 | 3.135 | 3.121 | 3.881 | 6.917 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.292 | 1.256 | 1.305 | 1.255 | 1.990 | 4.706 | — |
| Synthetic warm | kujo-source | first | 8 | 1.037 | 1.000 | 1.055 | 0.988 | 1.178 | 4.450 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.995 | 0.966 | 1.008 | 0.950 | 1.081 | 1.920 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.319 | 5.307 | 5.368 | 5.272 | 5.825 | 11.490 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.942 | 17.677 | 17.751 | 17.736 | 19.085 | 31.045 | 24.531 |
| Synthetic warm | generated-30000 | extension | 1 | 16.970 | 17.133 | 17.236 | 17.082 | 17.931 | 30.443 | 31.493 |
| Synthetic warm | generated-30000 | regex | 1 | 17.051 | 17.082 | 17.017 | 17.611 | 19.463 | 31.178 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 61.812 | 62.506 | 61.540 | 62.245 | 67.722 | 137.243 | 70.581 |
| Synthetic warm | generated-30000 | sorted | 1 | 27.369 | 27.582 | 27.648 | 27.598 | 29.078 | 39.879 | 33.037 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 16.487 | 16.373 | 16.491 | 16.454 | 18.441 | 26.503 | 28.419 |
| Synthetic warm | generated-30000 | first | 1 | 1.043 | 0.953 | 1.004 | 1.000 | 1.084 | 2.716 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.973 | 0.938 | 0.995 | 0.943 | 1.022 | 1.852 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.739 | 3.775 | 4.041 | 3.749 | 4.117 | 9.999 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.251 | 8.078 | 8.574 | 8.028 | 9.238 | 17.448 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.744 | 7.938 | 7.801 | 7.847 | 8.600 | 16.795 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.697 | 7.733 | 7.773 | 7.758 | 9.293 | 17.181 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 21.657 | 21.661 | 21.856 | 22.025 | 24.662 | 48.802 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 19.244 | 19.738 | 19.627 | 19.051 | 21.335 | 27.187 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.091 | 6.981 | 7.172 | 7.005 | 8.505 | 14.632 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.962 | 0.931 | 0.940 | 0.923 | 1.044 | 4.821 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.929 | 0.891 | 0.920 | 0.887 | 0.985 | 1.654 | — |
| Synthetic cold | kujo-source | default | 1 | 17.910 | 16.579 | 17.908 | 16.745 | 22.931 | 38.973 | — |
| Synthetic cold | kujo-source | all | 1 | 14.419 | 10.767 | 12.152 | 10.934 | 15.001 | 26.533 | 14.187 |
| Synthetic cold | kujo-source | extension | 1 | 12.972 | 11.846 | 13.892 | 11.417 | 14.940 | 29.480 | 15.597 |
| Synthetic cold | kujo-source | regex | 1 | 12.866 | 11.404 | 12.715 | 11.062 | 15.724 | 30.440 | — |
| Synthetic cold | kujo-source | metadata | 1 | 14.821 | 12.832 | 13.889 | 12.748 | 16.979 | 29.961 | 17.773 |
| Synthetic cold | kujo-source | sorted | 1 | 22.242 | 22.407 | 22.503 | 22.059 | 23.131 | 34.882 | 23.718 |
| Synthetic cold | kujo-source | traversal-only | 1 | 14.220 | 12.889 | 13.926 | 12.455 | 16.673 | 30.987 | 14.790 |
| Synthetic cold | kujo-source | first | 1 | 10.110 | 8.403 | 10.509 | 8.231 | 12.776 | 23.274 | — |
| Synthetic cold | kujo-source | startup | 1 | 8.115 | 7.215 | 7.703 | 7.038 | 11.168 | 21.302 | — |
| Synthetic cold | kujo-source | default | 8 | 16.382 | 15.243 | 15.399 | 14.117 | 20.223 | 36.730 | — |
| Synthetic cold | kujo-source | all | 8 | 12.027 | 10.413 | 12.322 | 10.622 | 14.557 | 26.161 | — |
| Synthetic cold | kujo-source | extension | 8 | 12.855 | 11.485 | 11.961 | 11.174 | 14.291 | 29.791 | — |
| Synthetic cold | kujo-source | regex | 8 | 13.435 | 10.974 | 12.061 | 12.002 | 14.820 | 32.557 | — |
| Synthetic cold | kujo-source | metadata | 8 | 13.688 | 12.134 | 13.061 | 11.889 | 17.893 | 29.690 | — |
| Synthetic cold | kujo-source | sorted | 8 | 22.435 | 21.611 | 24.405 | 22.281 | 24.271 | 34.840 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 14.069 | 12.358 | 13.735 | 12.899 | 14.669 | 26.980 | — |
| Synthetic cold | kujo-source | first | 8 | 10.335 | 9.588 | 9.609 | 8.464 | 13.247 | 24.549 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.843 | 7.295 | 7.982 | 6.918 | 10.882 | 19.188 | — |
| Synthetic cold | generated-30000 | default | 1 | 71.100 | 71.982 | 71.275 | 68.764 | 76.359 | 97.810 | — |
| Synthetic cold | generated-30000 | all | 1 | 146.778 | 147.405 | 145.326 | 140.759 | 151.124 | 178.539 | 158.154 |
| Synthetic cold | generated-30000 | extension | 1 | 150.808 | 150.363 | 144.371 | 143.215 | 151.663 | 176.624 | 169.467 |
| Synthetic cold | generated-30000 | regex | 1 | 142.724 | 138.545 | 140.202 | 137.753 | 149.184 | 174.922 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 355.866 | 357.299 | 353.834 | 354.302 | 359.654 | 463.151 | 365.269 |
| Synthetic cold | generated-30000 | sorted | 1 | 161.679 | 158.492 | 159.193 | 164.537 | 160.769 | 188.084 | 170.615 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 142.631 | 138.751 | 139.243 | 139.059 | 144.637 | 169.118 | 157.541 |
| Synthetic cold | generated-30000 | first | 1 | 10.148 | 8.321 | 9.664 | 8.679 | 13.543 | 25.156 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.667 | 7.280 | 7.524 | 7.499 | 11.686 | 22.727 | — |
| Synthetic cold | generated-30000 | default | 8 | 32.144 | 29.121 | 30.712 | 29.950 | 33.570 | 54.551 | — |
| Synthetic cold | generated-30000 | all | 8 | 35.608 | 32.877 | 35.728 | 35.245 | 37.821 | 56.666 | — |
| Synthetic cold | generated-30000 | extension | 8 | 34.586 | 34.322 | 35.048 | 35.274 | 36.318 | 61.850 | — |
| Synthetic cold | generated-30000 | regex | 8 | 35.962 | 32.532 | 35.039 | 32.660 | 36.917 | 59.190 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 100.131 | 98.843 | 99.997 | 98.654 | 106.105 | 143.310 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 50.445 | 51.631 | 50.637 | 49.714 | 52.832 | 68.674 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 36.303 | 35.907 | 34.775 | 32.993 | 35.960 | 55.608 | — |
| Synthetic cold | generated-30000 | first | 8 | 10.384 | 8.380 | 9.944 | 8.026 | 12.541 | 25.378 | — |
| Synthetic cold | generated-30000 | startup | 8 | 8.643 | 7.682 | 8.396 | 8.175 | 12.066 | 19.983 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.924 | 111.727 | 112.931 | 112.188 | 124.787 | 224.734 | — |
| Million entries warm | generated-1000000 | all | 1 | 515.409 | 516.812 | 521.020 | 522.016 | 566.045 | 896.076 | 724.625 |
| Million entries warm | generated-1000000 | extension | 1 | 496.311 | 498.015 | 496.362 | 497.061 | 525.939 | 885.725 | 952.934 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 483.165 | 480.547 | 482.764 | 481.525 | 539.267 | 731.697 | 845.395 |
| Million entries warm | generated-1000000 | default | 8 | 43.754 | 43.641 | 43.756 | 43.499 | 50.365 | 100.885 | — |
| Million entries warm | generated-1000000 | all | 8 | 193.132 | 195.665 | 193.963 | 194.085 | 220.405 | 344.036 | — |
| Million entries warm | generated-1000000 | extension | 8 | 183.139 | 183.087 | 186.883 | 183.228 | 200.529 | 316.860 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 176.192 | 176.360 | 185.330 | 179.223 | 202.882 | 277.984 | — |
| Production warm | linux-6.12 | default | 1 | 81.132 | 80.783 | 80.546 | 80.756 | 84.661 | 144.687 | — |
| Production warm | linux-6.12 | all | 1 | 75.731 | 75.456 | 75.762 | 75.933 | 79.966 | 127.910 | 123.619 |
| Production warm | linux-6.12 | extension | 1 | 72.562 | 72.700 | 73.479 | 73.016 | 75.131 | 109.133 | 143.652 |
| Production warm | linux-6.12 | regex | 1 | 72.930 | 73.004 | 73.164 | 72.938 | 80.327 | 112.219 | — |
| Production warm | linux-6.12 | metadata | 1 | 206.413 | 207.144 | 205.740 | 207.140 | 223.749 | 455.134 | 267.188 |
| Production warm | linux-6.12 | sorted | 1 | 101.240 | 99.841 | 99.822 | 98.477 | 103.230 | 191.643 | 144.027 |
| Production warm | linux-6.12 | traversal-only | 1 | 72.307 | 72.124 | 72.325 | 71.934 | 77.811 | 105.894 | 136.326 |
| Production warm | linux-6.12 | first | 1 | 0.971 | 0.934 | 0.959 | 0.933 | 1.030 | 2.349 | — |
| Production warm | linux-6.12 | startup | 1 | 0.939 | 0.914 | 0.921 | 0.895 | 0.980 | 1.674 | — |
| Production warm | linux-6.12 | default | 8 | 30.499 | 30.373 | 30.690 | 30.738 | 34.831 | 57.118 | — |
| Production warm | linux-6.12 | all | 8 | 29.200 | 28.895 | 28.965 | 28.770 | 32.367 | 50.658 | — |
| Production warm | linux-6.12 | extension | 8 | 26.634 | 26.713 | 26.889 | 26.957 | 29.575 | 45.729 | — |
| Production warm | linux-6.12 | regex | 8 | 26.660 | 27.297 | 26.665 | 26.858 | 31.203 | 46.683 | — |
| Production warm | linux-6.12 | metadata | 8 | 70.147 | 70.183 | 69.678 | 70.033 | 80.714 | 154.154 | — |
| Production warm | linux-6.12 | sorted | 8 | 56.424 | 54.840 | 55.440 | 55.535 | 61.292 | 74.824 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.577 | 26.552 | 26.502 | 26.534 | 29.993 | 43.147 | — |
| Production warm | linux-6.12 | first | 8 | 0.997 | 0.946 | 0.982 | 0.941 | 1.083 | 3.319 | — |
| Production warm | linux-6.12 | startup | 8 | 0.947 | 0.899 | 0.914 | 0.889 | 0.986 | 1.729 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 62.488 | 62.075 | 63.112 | 62.224 | 61.930 | 95.954 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 48.357 | 48.347 | 48.585 | 48.283 | 47.854 | 77.937 | 85.797 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 46.927 | 46.954 | 47.097 | 46.859 | 46.924 | 65.431 | 94.057 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 46.805 | 46.683 | 46.738 | 46.835 | 48.884 | 66.498 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 89.491 | 88.851 | 88.830 | 89.660 | 93.948 | 192.156 | 129.589 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 57.996 | 57.570 | 58.132 | 57.769 | 59.172 | 99.218 | 93.541 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 46.416 | 46.350 | 46.170 | 46.105 | 47.654 | 63.775 | 90.095 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.966 | 0.971 | 0.954 | 0.913 | 1.013 | 2.244 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.959 | 0.905 | 0.945 | 0.907 | 1.028 | 1.694 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 25.182 | 25.454 | 25.115 | 25.156 | 26.804 | 42.539 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.615 | 18.603 | 19.023 | 18.785 | 20.665 | 30.545 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 17.563 | 17.813 | 17.718 | 17.674 | 19.030 | 27.870 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.327 | 17.315 | 17.726 | 17.904 | 19.749 | 28.546 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.599 | 31.600 | 31.692 | 31.862 | 35.993 | 64.537 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.937 | 28.855 | 29.087 | 28.844 | 30.809 | 38.596 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.641 | 17.248 | 17.480 | 17.362 | 19.168 | 27.600 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.964 | 0.952 | 0.961 | 0.953 | 1.049 | 3.432 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.938 | 0.912 | 0.937 | 0.915 | 0.999 | 1.714 | — |
| Production cold | linux-6.12 | default | 1 | 1166.445 | 1173.582 | 1159.984 | 1153.647 | 1198.226 | 1381.581 | — |
| Production cold | linux-6.12 | all | 1 | 1193.590 | 1148.215 | 1171.142 | 1149.463 | 1170.855 | 1270.278 | 1229.683 |
| Production cold | linux-6.12 | extension | 1 | 1142.891 | 1164.121 | 1182.158 | 1137.794 | 1168.590 | 1249.648 | 1275.468 |
| Production cold | linux-6.12 | regex | 1 | 1191.900 | 1138.992 | 1140.007 | 1141.009 | 1191.588 | 1224.601 | — |
| Production cold | linux-6.12 | metadata | 1 | 1715.992 | 1720.746 | 1716.896 | 1700.450 | 1755.828 | 2191.833 | 1816.091 |
| Production cold | linux-6.12 | sorted | 1 | 1181.132 | 1194.585 | 1240.318 | 1214.891 | 1229.945 | 1360.101 | 1275.331 |
| Production cold | linux-6.12 | traversal-only | 1 | 1169.264 | 1197.257 | 1146.726 | 1165.188 | 1172.729 | 1233.505 | 1286.865 |
| Production cold | linux-6.12 | first | 1 | 10.519 | 8.216 | 9.949 | 8.469 | 13.236 | 25.174 | — |
| Production cold | linux-6.12 | startup | 1 | 8.471 | 7.284 | 7.432 | 7.116 | 11.293 | 21.283 | — |
| Production cold | linux-6.12 | default | 8 | 330.294 | 323.210 | 325.254 | 323.498 | 332.221 | 368.532 | — |
| Production cold | linux-6.12 | all | 8 | 311.205 | 310.090 | 313.672 | 325.360 | 324.539 | 346.158 | — |
| Production cold | linux-6.12 | extension | 8 | 325.386 | 324.187 | 323.463 | 310.719 | 330.778 | 337.822 | — |
| Production cold | linux-6.12 | regex | 8 | 325.504 | 308.091 | 324.088 | 318.770 | 332.950 | 348.798 | — |
| Production cold | linux-6.12 | metadata | 8 | 352.196 | 351.167 | 357.745 | 353.475 | 360.873 | 449.623 | — |
| Production cold | linux-6.12 | sorted | 8 | 353.160 | 353.410 | 356.610 | 351.772 | 368.267 | 369.450 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 327.131 | 308.602 | 316.113 | 307.189 | 315.226 | 342.315 | — |
| Production cold | linux-6.12 | first | 8 | 9.925 | 8.421 | 9.955 | 8.693 | 12.569 | 26.646 | — |
| Production cold | linux-6.12 | startup | 8 | 7.624 | 8.476 | 8.225 | 7.668 | 11.648 | 20.150 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1030.528 | 1023.156 | 1008.089 | 1002.962 | 1009.544 | 1125.026 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 989.183 | 999.616 | 994.142 | 1002.407 | 1012.058 | 1100.112 | 1040.176 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 983.347 | 995.265 | 976.587 | 985.995 | 983.614 | 1038.622 | 1060.406 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 981.453 | 981.736 | 986.215 | 975.879 | 981.622 | 1026.484 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1165.276 | 1140.611 | 1168.505 | 1149.740 | 1151.811 | 1361.770 | 1222.577 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1000.719 | 1025.786 | 1008.190 | 1048.922 | 1009.220 | 1141.610 | 1064.719 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 975.700 | 979.582 | 972.030 | 986.021 | 984.572 | 1031.087 | 1026.772 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 9.843 | 8.462 | 10.064 | 8.618 | 12.442 | 23.734 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 8.332 | 7.629 | 8.122 | 7.667 | 10.739 | 19.402 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 282.705 | 280.262 | 284.725 | 289.730 | 288.534 | 305.200 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 278.845 | 260.395 | 275.048 | 263.508 | 283.601 | 293.568 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 266.971 | 269.138 | 280.208 | 274.361 | 268.750 | 298.387 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 266.458 | 278.772 | 280.171 | 266.015 | 277.076 | 287.690 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 287.163 | 286.960 | 283.807 | 284.239 | 280.580 | 306.630 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 276.504 | 281.886 | 281.777 | 297.526 | 301.421 | 314.475 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 273.485 | 251.652 | 272.121 | 274.333 | 280.825 | 294.238 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 10.336 | 8.835 | 9.864 | 8.684 | 12.647 | 25.746 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 8.421 | 7.591 | 7.813 | 7.135 | 10.956 | 19.894 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 33.563 | 33.516 | 33.735 | 33.617 | 36.049 | 54.434 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 32.903 | 32.859 | 32.880 | 32.948 | 34.613 | 53.412 | 62.029 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 32.985 | 32.935 | 33.114 | 32.711 | 34.795 | 54.627 | 66.626 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 31.623 | 31.586 | 32.064 | 31.710 | 33.864 | 44.586 | 63.792 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 14.195 | 14.275 | 14.297 | 13.971 | 19.929 | 24.344 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.496 | 13.574 | 13.500 | 13.485 | 18.592 | 23.173 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.559 | 13.365 | 13.474 | 13.599 | 18.613 | 23.975 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.893 | 12.704 | 12.698 | 12.488 | 17.918 | 20.886 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 752.918 | 753.204 | 785.459 | 782.301 | 798.928 | 853.505 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 769.018 | 770.181 | 788.302 | 766.185 | 770.332 | 842.418 | 817.919 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 778.586 | 784.455 | 759.429 | 761.503 | 774.348 | 848.109 | 821.252 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 750.510 | 766.722 | 789.602 | 748.426 | 760.544 | 784.197 | 795.241 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 210.216 | 209.220 | 209.916 | 214.510 | 217.798 | 238.025 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 208.429 | 212.952 | 206.648 | 213.428 | 211.993 | 214.534 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 205.594 | 207.905 | 205.904 | 209.313 | 211.607 | 218.679 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 205.926 | 207.368 | 207.027 | 204.799 | 207.699 | 223.780 | — |
