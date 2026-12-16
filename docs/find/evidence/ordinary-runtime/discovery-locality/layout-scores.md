| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 30/36 | 32/36 | 30/36 | 33/36 |
| Synthetic cold | 7/36 | 13/36 | 9/36 | 21/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 35/36 | 35/36 | 35/36 |
| Production cold | 15/36 | 18/36 | 20/36 | 20/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 5/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.378 | 1.327 | 1.369 | 1.275 | 1.313 | 4.158 | — |
| Synthetic warm | kujo-source | all | 1 | 1.017 | 1.007 | 1.030 | 0.967 | 1.092 | 2.358 | 1.275 |
| Synthetic warm | kujo-source | extension | 1 | 1.053 | 0.974 | 1.032 | 0.960 | 1.067 | 2.585 | 1.292 |
| Synthetic warm | kujo-source | regex | 1 | 0.996 | 0.955 | 1.003 | 0.948 | 1.103 | 2.362 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.182 | 1.171 | 1.209 | 1.157 | 1.289 | 3.075 | 1.426 |
| Synthetic warm | kujo-source | sorted | 1 | 2.424 | 2.358 | 2.431 | 2.399 | 2.490 | 3.773 | 2.510 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.989 | 0.941 | 1.006 | 0.951 | 1.164 | 2.178 | 1.212 |
| Synthetic warm | kujo-source | first | 1 | 0.856 | 0.809 | 0.879 | 0.818 | 0.902 | 1.811 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.757 | 0.756 | 0.767 | 0.741 | 0.789 | 1.375 | — |
| Synthetic warm | kujo-source | default | 8 | 1.774 | 1.694 | 1.766 | 1.669 | 1.594 | 5.511 | — |
| Synthetic warm | kujo-source | all | 8 | 1.416 | 1.408 | 1.456 | 1.406 | 1.498 | 3.959 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.506 | 1.442 | 1.505 | 1.386 | 1.379 | 4.143 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.460 | 1.394 | 1.441 | 1.384 | 1.456 | 3.821 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.499 | 1.506 | 1.560 | 1.502 | 1.547 | 5.252 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.886 | 2.851 | 2.925 | 2.830 | 2.794 | 6.012 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.457 | 1.376 | 1.465 | 1.387 | 1.449 | 4.544 | — |
| Synthetic warm | kujo-source | first | 8 | 0.870 | 0.807 | 0.863 | 0.821 | 0.873 | 2.344 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.765 | 0.764 | 0.792 | 0.764 | 0.806 | 1.388 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.032 | 3.965 | 4.053 | 3.954 | 4.321 | 9.573 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.237 | 13.226 | 13.376 | 13.182 | 14.740 | 24.962 | 19.885 |
| Synthetic warm | generated-30000 | extension | 1 | 12.647 | 12.648 | 12.792 | 12.623 | 13.604 | 23.697 | 25.026 |
| Synthetic warm | generated-30000 | regex | 1 | 12.704 | 12.691 | 12.740 | 12.578 | 14.774 | 24.479 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 51.907 | 51.677 | 51.833 | 51.229 | 57.878 | 127.043 | 63.158 |
| Synthetic warm | generated-30000 | sorted | 1 | 21.109 | 20.852 | 20.649 | 20.453 | 21.989 | 31.603 | 26.104 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.134 | 12.117 | 12.214 | 12.117 | 13.995 | 20.883 | 22.032 |
| Synthetic warm | generated-30000 | first | 1 | 0.838 | 0.795 | 0.848 | 0.794 | 0.885 | 2.006 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.782 | 0.737 | 0.775 | 0.723 | 0.802 | 1.353 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.625 | 2.555 | 2.598 | 2.534 | 3.033 | 8.186 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.303 | 5.967 | 5.896 | 5.899 | 6.754 | 13.527 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.837 | 5.695 | 5.588 | 5.476 | 6.166 | 13.302 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.803 | 5.977 | 5.693 | 5.818 | 6.630 | 12.980 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 16.517 | 16.592 | 16.430 | 16.388 | 20.173 | 40.218 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 15.154 | 14.264 | 14.502 | 14.620 | 15.573 | 20.059 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.260 | 5.139 | 5.650 | 5.171 | 5.994 | 10.301 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.855 | 0.783 | 0.840 | 0.776 | 0.867 | 2.428 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.777 | 0.741 | 0.766 | 0.725 | 0.816 | 1.390 | — |
| Synthetic cold | kujo-source | default | 1 | 17.568 | 13.782 | 15.318 | 14.255 | 12.140 | 23.552 | — |
| Synthetic cold | kujo-source | all | 1 | 12.786 | 10.428 | 12.695 | 10.405 | 9.394 | 17.368 | 9.585 |
| Synthetic cold | kujo-source | extension | 1 | 13.496 | 10.245 | 12.059 | 18.638 | 10.401 | 20.237 | 9.206 |
| Synthetic cold | kujo-source | regex | 1 | 13.586 | 12.560 | 14.568 | 15.244 | 9.955 | 19.149 | — |
| Synthetic cold | kujo-source | metadata | 1 | 13.829 | 22.606 | 14.683 | 11.096 | 10.755 | 20.895 | 27.083 |
| Synthetic cold | kujo-source | sorted | 1 | 27.598 | 16.162 | 16.480 | 16.090 | 15.007 | 22.825 | 13.511 |
| Synthetic cold | kujo-source | traversal-only | 1 | 13.733 | 10.840 | 11.731 | 9.706 | 9.506 | 19.267 | 9.207 |
| Synthetic cold | kujo-source | first | 1 | 13.835 | 8.765 | 9.454 | 7.539 | 7.639 | 15.103 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.634 | 6.010 | 5.937 | 5.102 | 6.724 | 12.073 | — |
| Synthetic cold | kujo-source | default | 8 | 16.000 | 12.767 | 14.265 | 11.783 | 10.881 | 23.548 | — |
| Synthetic cold | kujo-source | all | 8 | 11.897 | 9.936 | 11.207 | 8.892 | 16.481 | 52.122 | — |
| Synthetic cold | kujo-source | extension | 8 | 11.532 | 9.384 | 10.729 | 8.357 | 8.525 | 19.370 | — |
| Synthetic cold | kujo-source | regex | 8 | 12.774 | 10.353 | 11.727 | 9.801 | 8.890 | 19.043 | — |
| Synthetic cold | kujo-source | metadata | 8 | 12.110 | 9.848 | 11.205 | 9.291 | 8.799 | 20.383 | — |
| Synthetic cold | kujo-source | sorted | 8 | 16.408 | 14.029 | 15.543 | 13.461 | 13.647 | 23.750 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 12.373 | 9.663 | 11.071 | 8.847 | 8.853 | 17.936 | — |
| Synthetic cold | kujo-source | first | 8 | 11.553 | 13.773 | 10.013 | 7.573 | 8.380 | 15.837 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.685 | 5.966 | 6.141 | 5.254 | 6.478 | 12.668 | — |
| Synthetic cold | generated-30000 | default | 1 | 51.909 | 49.581 | 50.934 | 49.872 | 48.514 | 62.641 | — |
| Synthetic cold | generated-30000 | all | 1 | 129.555 | 129.293 | 108.728 | 188.377 | 111.036 | 150.697 | 142.550 |
| Synthetic cold | generated-30000 | extension | 1 | 104.674 | 102.845 | 104.238 | 97.879 | 104.254 | 129.303 | 115.354 |
| Synthetic cold | generated-30000 | regex | 1 | 104.540 | 101.286 | 103.308 | 100.566 | 100.761 | 120.801 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 346.410 | 307.725 | 342.927 | 323.153 | 467.736 | 433.748 | 466.184 |
| Synthetic cold | generated-30000 | sorted | 1 | 133.832 | 117.268 | 135.663 | 121.937 | 125.702 | 168.710 | 143.802 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 102.905 | 101.214 | 104.473 | 110.895 | 103.853 | 129.757 | 113.173 |
| Synthetic cold | generated-30000 | first | 1 | 10.220 | 8.181 | 9.460 | 7.286 | 7.324 | 15.761 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.160 | 5.647 | 5.872 | 4.980 | 6.423 | 11.980 | — |
| Synthetic cold | generated-30000 | default | 8 | 25.482 | 25.193 | 26.904 | 24.823 | 23.848 | 38.020 | — |
| Synthetic cold | generated-30000 | all | 8 | 29.239 | 27.011 | 28.075 | 26.360 | 27.664 | 37.537 | — |
| Synthetic cold | generated-30000 | extension | 8 | 29.267 | 26.768 | 29.209 | 26.677 | 26.601 | 45.223 | — |
| Synthetic cold | generated-30000 | regex | 8 | 29.591 | 27.484 | 29.271 | 26.770 | 26.852 | 39.926 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 75.974 | 76.170 | 76.121 | 72.681 | 77.254 | 110.476 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.217 | 45.795 | 41.762 | 38.747 | 39.209 | 53.976 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 32.473 | 26.331 | 29.053 | 27.401 | 27.966 | 38.261 | — |
| Synthetic cold | generated-30000 | first | 8 | 12.312 | 9.976 | 10.794 | 8.322 | 8.405 | 17.984 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.751 | 6.441 | 6.921 | 5.350 | 8.006 | 13.694 | — |
| Million entries warm | generated-1000000 | default | 1 | 86.185 | 85.801 | 86.082 | 85.706 | 96.207 | 210.677 | — |
| Million entries warm | generated-1000000 | all | 1 | 546.493 | 579.168 | 572.904 | 565.634 | 620.314 | 911.341 | 768.021 |
| Million entries warm | generated-1000000 | extension | 1 | 383.665 | 381.107 | 382.484 | 381.246 | 409.138 | 697.252 | 768.018 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 367.851 | 365.823 | 367.160 | 369.980 | 421.643 | 587.803 | 672.171 |
| Million entries warm | generated-1000000 | default | 8 | 33.022 | 31.406 | 31.893 | 31.739 | 36.871 | 80.834 | — |
| Million entries warm | generated-1000000 | all | 8 | 318.277 | 312.086 | 309.283 | 299.983 | 335.782 | 476.068 | — |
| Million entries warm | generated-1000000 | extension | 8 | 132.001 | 131.681 | 132.357 | 132.005 | 147.200 | 240.056 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 127.007 | 127.040 | 126.509 | 127.146 | 150.059 | 208.340 | — |
| Production warm | linux-6.12 | default | 1 | 64.178 | 63.984 | 64.461 | 64.372 | 69.766 | 115.487 | — |
| Production warm | linux-6.12 | all | 1 | 59.280 | 59.324 | 59.453 | 59.379 | 65.947 | 106.104 | 111.510 |
| Production warm | linux-6.12 | extension | 1 | 56.866 | 56.720 | 57.677 | 56.841 | 62.406 | 91.490 | 127.538 |
| Production warm | linux-6.12 | regex | 1 | 56.461 | 56.743 | 56.674 | 56.633 | 65.539 | 93.101 | — |
| Production warm | linux-6.12 | metadata | 1 | 185.351 | 184.621 | 184.861 | 185.209 | 202.235 | 407.678 | 253.960 |
| Production warm | linux-6.12 | sorted | 1 | 77.645 | 77.618 | 78.390 | 77.912 | 84.111 | 125.619 | 128.515 |
| Production warm | linux-6.12 | traversal-only | 1 | 56.652 | 56.256 | 57.168 | 56.672 | 65.317 | 89.102 | 121.218 |
| Production warm | linux-6.12 | first | 1 | 0.862 | 0.821 | 0.860 | 0.803 | 0.886 | 1.970 | — |
| Production warm | linux-6.12 | startup | 1 | 7.850 | 0.908 | 7.529 | 1.081 | 0.852 | 2.928 | — |
| Production warm | linux-6.12 | default | 8 | 30.021 | 25.136 | 24.939 | 24.100 | 30.055 | 50.209 | — |
| Production warm | linux-6.12 | all | 8 | 21.190 | 21.461 | 21.335 | 21.051 | 24.904 | 40.253 | — |
| Production warm | linux-6.12 | extension | 8 | 19.611 | 19.782 | 19.790 | 19.642 | 22.662 | 35.776 | — |
| Production warm | linux-6.12 | regex | 8 | 19.416 | 19.436 | 19.593 | 19.443 | 23.431 | 35.340 | — |
| Production warm | linux-6.12 | metadata | 8 | 57.817 | 58.029 | 57.170 | 57.509 | 69.157 | 132.517 | — |
| Production warm | linux-6.12 | sorted | 8 | 42.092 | 43.269 | 42.061 | 43.405 | 47.693 | 57.393 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 19.528 | 19.391 | 19.539 | 19.499 | 23.426 | 33.488 | — |
| Production warm | linux-6.12 | first | 8 | 0.846 | 0.801 | 0.860 | 0.811 | 0.869 | 3.415 | — |
| Production warm | linux-6.12 | startup | 8 | 0.746 | 0.737 | 0.763 | 0.726 | 0.778 | 1.338 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 49.667 | 49.403 | 49.410 | 49.415 | 51.875 | 79.747 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 37.989 | 37.840 | 38.230 | 37.778 | 41.435 | 63.279 | 80.794 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 36.829 | 36.789 | 37.443 | 36.922 | 39.576 | 55.561 | 87.165 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 36.432 | 36.587 | 36.279 | 36.477 | 40.851 | 56.375 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 77.556 | 76.912 | 77.656 | 78.212 | 82.552 | 173.105 | 124.584 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 46.301 | 45.680 | 46.067 | 45.693 | 48.785 | 69.076 | 87.866 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 36.735 | 36.805 | 37.438 | 36.709 | 40.622 | 55.060 | 84.456 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.833 | 0.795 | 0.853 | 0.788 | 0.879 | 1.887 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.766 | 0.733 | 0.778 | 0.745 | 0.792 | 1.373 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 18.775 | 18.802 | 19.409 | 18.678 | 20.448 | 32.162 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 13.744 | 13.714 | 13.962 | 13.490 | 15.937 | 24.029 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 12.738 | 12.853 | 12.781 | 12.630 | 15.271 | 21.881 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 12.761 | 12.691 | 12.787 | 12.744 | 15.144 | 23.074 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 24.510 | 24.516 | 25.323 | 25.587 | 29.714 | 53.862 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 22.161 | 22.526 | 22.261 | 22.994 | 24.598 | 31.650 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 12.733 | 12.656 | 12.649 | 12.570 | 15.013 | 21.712 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.878 | 0.820 | 0.867 | 0.799 | 0.880 | 2.411 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.771 | 0.742 | 0.788 | 0.735 | 0.795 | 1.341 | — |
| Production cold | linux-6.12 | default | 1 | 1575.280 | 1238.666 | 1153.240 | 1715.991 | 1285.052 | 1341.038 | — |
| Production cold | linux-6.12 | all | 1 | 1202.054 | 1378.993 | 1017.089 | 1072.390 | 1314.157 | 1425.026 | 1264.906 |
| Production cold | linux-6.12 | extension | 1 | 1124.290 | 1211.471 | 932.827 | 905.005 | 1042.040 | 1101.663 | 1186.674 |
| Production cold | linux-6.12 | regex | 1 | 993.066 | 960.837 | 1017.122 | 999.017 | 1076.341 | 1237.898 | — |
| Production cold | linux-6.12 | metadata | 1 | 1988.404 | 1933.397 | 2235.024 | 1869.891 | 1826.698 | 2351.207 | 2665.111 |
| Production cold | linux-6.12 | sorted | 1 | 1308.265 | 1277.467 | 1005.485 | 1047.591 | 1009.752 | 1418.642 | 1223.982 |
| Production cold | linux-6.12 | traversal-only | 1 | 1480.509 | 1611.221 | 1443.118 | 1036.941 | 1116.869 | 1391.269 | 1295.395 |
| Production cold | linux-6.12 | first | 1 | 10.706 | 8.405 | 9.813 | 7.744 | 7.759 | 17.602 | — |
| Production cold | linux-6.12 | startup | 1 | 6.395 | 5.786 | 6.102 | 5.393 | 6.557 | 11.894 | — |
| Production cold | linux-6.12 | default | 8 | 276.718 | 270.194 | 255.140 | 276.089 | 262.688 | 297.271 | — |
| Production cold | linux-6.12 | all | 8 | 277.043 | 243.920 | 265.743 | 263.540 | 270.922 | 252.191 | — |
| Production cold | linux-6.12 | extension | 8 | 278.227 | 152.993 | 256.254 | 262.738 | 229.026 | 438.049 | — |
| Production cold | linux-6.12 | regex | 8 | 231.324 | 270.592 | 280.917 | 265.347 | 238.560 | 303.252 | — |
| Production cold | linux-6.12 | metadata | 8 | 257.771 | 247.504 | 248.054 | 244.844 | 257.263 | 408.766 | — |
| Production cold | linux-6.12 | sorted | 8 | 236.141 | 258.467 | 301.327 | 282.955 | 264.736 | 280.493 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 266.366 | 246.792 | 265.532 | 285.288 | 275.362 | 274.322 | — |
| Production cold | linux-6.12 | first | 8 | 10.786 | 8.788 | 9.703 | 7.529 | 7.540 | 16.043 | — |
| Production cold | linux-6.12 | startup | 8 | 6.820 | 6.037 | 6.407 | 5.378 | 6.841 | 12.324 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 910.366 | 1692.569 | 1740.592 | 1546.104 | 1406.432 | 1866.621 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 821.923 | 978.238 | 1122.939 | 1010.238 | 959.183 | 914.548 | 974.429 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 777.753 | 881.837 | 876.197 | 800.377 | 1146.463 | 1290.878 | 911.320 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1225.321 | 1214.740 | 766.019 | 935.256 | 1078.454 | 955.030 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1151.176 | 1030.075 | 1220.505 | 1102.652 | 1060.869 | 1556.090 | 1059.712 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1037.581 | 1053.761 | 1098.658 | 919.376 | 1063.344 | 889.135 | 934.198 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1090.183 | 798.168 | 790.694 | 825.486 | 857.438 | 799.068 | 825.376 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 11.303 | 8.448 | 9.939 | 7.757 | 8.091 | 15.545 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.261 | 6.702 | 6.769 | 5.828 | 7.005 | 12.905 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 241.123 | 240.138 | 242.765 | 201.841 | 164.400 | 248.315 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 145.051 | 368.138 | 214.547 | 166.869 | 182.959 | 176.424 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 174.229 | 249.119 | 160.364 | 187.191 | 234.369 | 250.086 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 230.586 | 229.345 | 345.365 | 225.756 | 138.680 | 243.197 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 209.477 | 159.971 | 151.709 | 141.271 | 205.757 | 231.349 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 247.928 | 241.625 | 239.932 | 248.544 | 256.976 | 239.557 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 231.538 | 219.829 | 203.762 | 232.268 | 229.298 | 246.014 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 11.691 | 8.919 | 10.219 | 8.806 | 8.456 | 17.474 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.985 | 6.808 | 6.866 | 10.121 | 7.718 | 13.647 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 25.108 | 25.221 | 25.066 | 24.999 | 29.016 | 43.448 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 24.472 | 24.711 | 24.793 | 24.548 | 28.412 | 42.232 | 57.550 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 24.733 | 24.748 | 24.986 | 24.702 | 28.573 | 43.514 | 61.511 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 24.117 | 24.042 | 24.334 | 24.094 | 28.282 | 37.694 | 59.577 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.150 | 10.317 | 10.339 | 10.263 | 15.181 | 19.144 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.129 | 10.010 | 10.051 | 9.918 | 14.513 | 18.026 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 10.018 | 10.213 | 10.234 | 10.140 | 14.637 | 19.472 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.418 | 9.477 | 9.580 | 9.735 | 14.408 | 16.857 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 565.569 | 832.287 | 822.878 | 760.649 | 788.746 | 790.745 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 583.825 | 594.574 | 565.675 | 585.528 | 592.511 | 628.203 | 605.704 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 613.805 | 578.991 | 563.783 | 567.191 | 581.937 | 614.465 | 599.265 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 560.967 | 566.925 | 565.782 | 564.751 | 637.583 | 584.248 | 609.328 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 155.052 | 163.367 | 173.261 | 171.685 | 168.868 | 173.746 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 164.985 | 154.444 | 173.625 | 156.722 | 182.398 | 178.683 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 150.865 | 88.752 | 190.799 | 180.326 | 168.366 | 106.141 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 170.620 | 133.346 | 172.094 | 145.145 | 181.396 | 186.808 | — |
