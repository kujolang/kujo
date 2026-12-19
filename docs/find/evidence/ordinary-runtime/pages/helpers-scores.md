| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 33/36 | 35/36 | 28/36 | 31/36 |
| Synthetic cold | 24/36 | 33/36 | 8/36 | 22/36 |
| Million entries warm | 7/8 | 6/8 | 8/8 | 8/8 |
| Production warm | 33/36 | 35/36 | 33/36 | 35/36 |
| Production cold | 25/36 | 22/36 | 18/36 | 19/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 3/8 | 4/8 | 2/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.977 | 0.974 | 0.996 | 0.976 | 0.963 | 3.405 | — |
| Synthetic warm | kujo-source | all | 1 | 0.733 | 0.698 | 0.774 | 0.715 | 0.772 | 1.871 | 0.845 |
| Synthetic warm | kujo-source | extension | 1 | 0.740 | 0.705 | 0.751 | 0.725 | 0.776 | 2.009 | 0.893 |
| Synthetic warm | kujo-source | regex | 1 | 0.704 | 0.662 | 0.731 | 0.652 | 0.791 | 1.790 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.801 | 0.789 | 0.819 | 0.790 | 0.876 | 2.211 | 0.918 |
| Synthetic warm | kujo-source | sorted | 1 | 1.838 | 1.817 | 1.837 | 1.844 | 1.870 | 2.933 | 1.849 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.665 | 0.645 | 0.713 | 0.674 | 0.821 | 1.699 | 0.828 |
| Synthetic warm | kujo-source | first | 1 | 0.601 | 0.607 | 0.627 | 0.585 | 0.636 | 1.465 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.554 | 0.552 | 0.577 | 0.556 | 0.580 | 0.945 | — |
| Synthetic warm | kujo-source | default | 8 | 0.980 | 0.972 | 1.445 | 1.336 | 1.340 | 4.765 | — |
| Synthetic warm | kujo-source | all | 8 | 0.740 | 0.717 | 1.291 | 1.269 | 1.163 | 3.431 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.749 | 0.829 | 1.306 | 1.229 | 1.163 | 3.622 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.686 | 0.689 | 1.161 | 1.255 | 1.217 | 3.309 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.827 | 0.792 | 1.258 | 1.265 | 1.262 | 3.604 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.882 | 1.861 | 2.417 | 2.234 | 2.337 | 5.330 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.708 | 0.687 | 1.239 | 1.115 | 1.251 | 3.260 | — |
| Synthetic warm | kujo-source | first | 8 | 0.618 | 0.591 | 0.623 | 0.588 | 0.647 | 2.542 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.591 | 0.578 | 0.597 | 0.564 | 0.624 | 0.973 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.469 | 2.439 | 2.492 | 2.442 | 2.650 | 7.283 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.446 | 8.532 | 8.408 | 8.327 | 9.569 | 19.407 | 12.006 |
| Synthetic warm | generated-30000 | extension | 1 | 8.490 | 8.456 | 8.560 | 8.416 | 9.188 | 20.090 | 18.909 |
| Synthetic warm | generated-30000 | regex | 1 | 7.361 | 7.339 | 7.462 | 7.362 | 8.745 | 18.912 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 27.589 | 27.865 | 27.932 | 26.964 | 33.207 | 60.441 | 33.684 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.573 | 13.970 | 14.123 | 14.149 | 15.104 | 22.724 | 16.224 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.611 | 7.460 | 7.098 | 7.007 | 8.184 | 13.961 | 13.692 |
| Synthetic warm | generated-30000 | first | 1 | 0.574 | 0.546 | 0.632 | 0.593 | 0.622 | 1.542 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.592 | 0.570 | 0.594 | 0.572 | 0.592 | 0.990 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.323 | 2.073 | 2.106 | 2.233 | 2.247 | 6.458 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.794 | 4.834 | 4.984 | 4.847 | 5.540 | 12.147 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.244 | 3.864 | 4.160 | 4.050 | 4.396 | 9.502 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.919 | 3.880 | 4.167 | 4.084 | 4.705 | 10.675 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.532 | 8.666 | 8.407 | 8.565 | 9.507 | 19.817 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.404 | 10.110 | 9.989 | 10.079 | 10.905 | 14.848 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.594 | 3.666 | 3.763 | 3.870 | 4.190 | 8.348 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.550 | 0.556 | 0.589 | 0.545 | 0.617 | 3.127 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.558 | 0.536 | 0.589 | 0.543 | 0.597 | 0.941 | — |
| Synthetic cold | kujo-source | default | 1 | 16.134 | 15.223 | 20.382 | 18.399 | 16.181 | 29.383 | — |
| Synthetic cold | kujo-source | all | 1 | 11.125 | 9.554 | 15.138 | 13.145 | 14.192 | 22.674 | 11.458 |
| Synthetic cold | kujo-source | extension | 1 | 10.602 | 9.152 | 13.826 | 12.157 | 12.419 | 22.792 | 10.895 |
| Synthetic cold | kujo-source | regex | 1 | 10.664 | 9.164 | 14.188 | 12.734 | 12.211 | 22.837 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.954 | 9.713 | 15.232 | 13.015 | 12.184 | 24.020 | 11.210 |
| Synthetic cold | kujo-source | sorted | 1 | 16.303 | 15.200 | 19.121 | 17.015 | 17.678 | 25.869 | 14.620 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.757 | 10.472 | 14.451 | 12.423 | 12.025 | 21.625 | 10.665 |
| Synthetic cold | kujo-source | first | 1 | 7.632 | 6.132 | 11.743 | 9.133 | 10.112 | 17.410 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.634 | 5.098 | 7.808 | 5.882 | 8.913 | 14.015 | — |
| Synthetic cold | kujo-source | default | 8 | 15.781 | 13.199 | 16.668 | 14.555 | 13.763 | 26.802 | — |
| Synthetic cold | kujo-source | all | 8 | 10.912 | 9.275 | 12.639 | 10.380 | 10.522 | 20.987 | — |
| Synthetic cold | kujo-source | extension | 8 | 11.352 | 9.657 | 12.504 | 10.807 | 10.866 | 22.415 | — |
| Synthetic cold | kujo-source | regex | 8 | 11.795 | 10.301 | 13.232 | 11.727 | 10.668 | 24.565 | — |
| Synthetic cold | kujo-source | metadata | 8 | 12.251 | 10.192 | 13.460 | 10.863 | 11.032 | 23.612 | — |
| Synthetic cold | kujo-source | sorted | 8 | 16.828 | 15.244 | 18.558 | 16.214 | 16.086 | 25.648 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 12.784 | 11.025 | 13.847 | 11.425 | 10.995 | 21.663 | — |
| Synthetic cold | kujo-source | first | 8 | 7.920 | 6.466 | 11.615 | 9.574 | 9.288 | 18.922 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.018 | 5.069 | 7.806 | 5.987 | 8.532 | 15.346 | — |
| Synthetic cold | generated-30000 | default | 1 | 60.626 | 58.107 | 60.406 | 61.604 | 59.338 | 75.943 | — |
| Synthetic cold | generated-30000 | all | 1 | 130.195 | 128.846 | 135.712 | 133.230 | 133.474 | 152.330 | 135.081 |
| Synthetic cold | generated-30000 | extension | 1 | 124.189 | 123.794 | 135.030 | 131.069 | 133.355 | 151.255 | 140.926 |
| Synthetic cold | generated-30000 | regex | 1 | 125.354 | 128.083 | 132.676 | 132.128 | 130.618 | 150.819 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 218.633 | 220.099 | 216.561 | 210.118 | 217.235 | 263.587 | 216.957 |
| Synthetic cold | generated-30000 | sorted | 1 | 134.943 | 135.194 | 146.486 | 145.857 | 149.083 | 161.590 | 140.159 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 126.511 | 125.525 | 134.843 | 130.646 | 132.436 | 145.134 | 130.591 |
| Synthetic cold | generated-30000 | first | 1 | 8.369 | 5.976 | 11.462 | 9.482 | 9.496 | 19.340 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.756 | 4.912 | 7.198 | 5.889 | 7.910 | 14.629 | — |
| Synthetic cold | generated-30000 | default | 8 | 30.854 | 29.900 | 30.061 | 30.622 | 27.349 | 46.706 | — |
| Synthetic cold | generated-30000 | all | 8 | 29.393 | 27.026 | 31.197 | 29.158 | 27.807 | 45.384 | — |
| Synthetic cold | generated-30000 | extension | 8 | 28.403 | 27.124 | 30.392 | 28.720 | 31.170 | 42.578 | — |
| Synthetic cold | generated-30000 | regex | 8 | 28.708 | 26.520 | 32.814 | 30.903 | 29.768 | 46.586 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 55.808 | 52.718 | 53.163 | 51.820 | 53.583 | 73.761 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 37.415 | 35.367 | 39.956 | 37.751 | 38.310 | 53.985 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 27.850 | 27.579 | 31.339 | 28.273 | 29.117 | 42.112 | — |
| Synthetic cold | generated-30000 | first | 8 | 8.258 | 6.215 | 11.325 | 9.224 | 9.497 | 19.638 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.300 | 5.053 | 6.804 | 5.886 | 8.033 | 14.097 | — |
| Million entries warm | generated-1000000 | default | 1 | 57.706 | 62.875 | 54.782 | 53.709 | 62.259 | 176.094 | — |
| Million entries warm | generated-1000000 | all | 1 | 427.933 | 424.979 | 370.016 | 428.945 | 453.000 | 729.159 | 515.351 |
| Million entries warm | generated-1000000 | extension | 1 | 275.400 | 274.957 | 244.061 | 244.821 | 292.029 | 596.866 | 609.012 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 231.740 | 232.385 | 232.351 | 231.969 | 263.669 | 405.244 | 444.863 |
| Million entries warm | generated-1000000 | default | 8 | 24.093 | 24.198 | 23.970 | 23.738 | 27.883 | 78.938 | — |
| Million entries warm | generated-1000000 | all | 8 | 279.145 | 278.924 | 279.309 | 276.320 | 292.616 | 370.426 | — |
| Million entries warm | generated-1000000 | extension | 8 | 108.086 | 108.093 | 95.722 | 96.491 | 106.688 | 196.177 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 101.204 | 101.788 | 101.342 | 100.996 | 117.000 | 172.738 | — |
| Production warm | linux-6.12 | default | 1 | 42.609 | 43.603 | 42.783 | 43.359 | 44.417 | 94.208 | — |
| Production warm | linux-6.12 | all | 1 | 40.814 | 40.479 | 40.964 | 40.696 | 42.731 | 84.736 | 57.711 |
| Production warm | linux-6.12 | extension | 1 | 37.883 | 38.282 | 37.923 | 36.653 | 40.288 | 61.181 | 73.474 |
| Production warm | linux-6.12 | regex | 1 | 38.703 | 38.778 | 37.248 | 35.689 | 42.217 | 63.605 | — |
| Production warm | linux-6.12 | metadata | 1 | 127.079 | 127.577 | 126.878 | 126.854 | 133.132 | 248.068 | 147.479 |
| Production warm | linux-6.12 | sorted | 1 | 59.955 | 59.877 | 59.274 | 55.615 | 62.813 | 110.304 | 83.449 |
| Production warm | linux-6.12 | traversal-only | 1 | 35.471 | 35.424 | 33.552 | 32.982 | 36.612 | 55.099 | 63.272 |
| Production warm | linux-6.12 | first | 1 | 0.605 | 0.605 | 0.652 | 0.624 | 0.657 | 1.573 | — |
| Production warm | linux-6.12 | startup | 1 | 0.598 | 0.580 | 0.614 | 0.589 | 0.632 | 1.002 | — |
| Production warm | linux-6.12 | default | 8 | 15.013 | 15.065 | 14.970 | 15.561 | 17.215 | 33.315 | — |
| Production warm | linux-6.12 | all | 8 | 13.610 | 13.849 | 14.195 | 14.271 | 16.421 | 28.773 | — |
| Production warm | linux-6.12 | extension | 8 | 12.083 | 12.269 | 12.326 | 12.267 | 14.171 | 25.557 | — |
| Production warm | linux-6.12 | regex | 8 | 12.365 | 12.313 | 12.462 | 12.334 | 15.079 | 26.866 | — |
| Production warm | linux-6.12 | metadata | 8 | 40.240 | 39.853 | 41.729 | 39.805 | 45.634 | 80.647 | — |
| Production warm | linux-6.12 | sorted | 8 | 38.436 | 36.851 | 37.987 | 36.246 | 39.336 | 55.396 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 14.609 | 14.273 | 14.291 | 14.123 | 16.753 | 27.224 | — |
| Production warm | linux-6.12 | first | 8 | 0.691 | 0.643 | 0.691 | 0.636 | 0.723 | 3.102 | — |
| Production warm | linux-6.12 | startup | 8 | 8.869 | 2.353 | 5.943 | 5.606 | 2.863 | 6.083 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 38.702 | 59.991 | 36.559 | 31.830 | 37.878 | 61.481 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 22.609 | 21.450 | 29.218 | 21.472 | 23.411 | 45.193 | 36.532 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 18.865 | 19.198 | 21.509 | 20.826 | 21.061 | 32.159 | 44.445 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.798 | 17.842 | 17.740 | 17.693 | 19.406 | 30.011 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 39.998 | 40.576 | 36.735 | 36.504 | 41.189 | 87.701 | 49.654 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 25.278 | 24.792 | 23.847 | 23.715 | 25.058 | 44.873 | 37.331 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.096 | 17.078 | 17.124 | 17.098 | 18.241 | 27.164 | 34.481 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.580 | 0.568 | 0.618 | 0.616 | 0.662 | 1.453 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.587 | 0.559 | 0.581 | 0.569 | 0.633 | 0.985 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.217 | 12.277 | 12.146 | 12.083 | 12.582 | 24.865 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.088 | 8.238 | 8.485 | 8.263 | 9.327 | 15.869 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.568 | 7.669 | 7.753 | 7.681 | 8.809 | 15.182 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.255 | 7.661 | 7.705 | 7.719 | 8.967 | 15.112 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.326 | 13.276 | 13.526 | 13.218 | 15.600 | 29.564 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.564 | 14.077 | 14.396 | 13.523 | 15.166 | 20.683 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.601 | 7.586 | 7.459 | 7.635 | 8.623 | 13.842 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.574 | 0.566 | 0.592 | 0.573 | 0.620 | 2.690 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.559 | 0.549 | 0.559 | 0.534 | 0.591 | 0.958 | — |
| Production cold | linux-6.12 | default | 1 | 1206.399 | 1247.175 | 1253.291 | 1241.946 | 1265.318 | 1411.358 | — |
| Production cold | linux-6.12 | all | 1 | 1243.121 | 1221.118 | 1243.090 | 1252.247 | 1245.896 | 1319.334 | 1278.893 |
| Production cold | linux-6.12 | extension | 1 | 1249.597 | 1257.200 | 1252.310 | 1243.127 | 1254.551 | 1283.301 | 1302.669 |
| Production cold | linux-6.12 | regex | 1 | 1258.452 | 1242.914 | 1238.843 | 1265.209 | 1242.658 | 1271.367 | — |
| Production cold | linux-6.12 | metadata | 1 | 1444.090 | 1453.061 | 1430.293 | 1447.025 | 1447.466 | 1648.475 | 1474.399 |
| Production cold | linux-6.12 | sorted | 1 | 1264.505 | 1288.032 | 1308.399 | 1280.313 | 1285.356 | 1382.255 | 1302.775 |
| Production cold | linux-6.12 | traversal-only | 1 | 1231.651 | 1244.690 | 1231.405 | 1244.524 | 1235.923 | 1277.980 | 1274.882 |
| Production cold | linux-6.12 | first | 1 | 7.930 | 6.266 | 11.721 | 9.583 | 9.818 | 18.829 | — |
| Production cold | linux-6.12 | startup | 1 | 5.785 | 5.240 | 7.148 | 6.153 | 8.598 | 14.905 | — |
| Production cold | linux-6.12 | default | 8 | 279.024 | 278.720 | 280.293 | 281.502 | 275.615 | 290.032 | — |
| Production cold | linux-6.12 | all | 8 | 269.507 | 273.265 | 278.714 | 280.581 | 282.553 | 276.002 | — |
| Production cold | linux-6.12 | extension | 8 | 280.282 | 274.053 | 282.933 | 279.914 | 289.721 | 282.436 | — |
| Production cold | linux-6.12 | regex | 8 | 279.829 | 283.777 | 280.530 | 281.087 | 280.452 | 284.600 | — |
| Production cold | linux-6.12 | metadata | 8 | 198.942 | 197.142 | 204.049 | 205.697 | 203.644 | 248.133 | — |
| Production cold | linux-6.12 | sorted | 8 | 286.585 | 283.024 | 283.544 | 284.043 | 279.821 | 287.174 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 265.769 | 273.791 | 284.273 | 279.143 | 279.585 | 286.414 | — |
| Production cold | linux-6.12 | first | 8 | 7.584 | 6.081 | 11.274 | 9.097 | 9.471 | 18.871 | — |
| Production cold | linux-6.12 | startup | 8 | 5.994 | 5.091 | 7.428 | 5.972 | 8.439 | 14.500 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1123.441 | 1125.459 | 1120.760 | 1126.157 | 1145.195 | 1185.759 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 1088.257 | 1078.584 | 1086.662 | 1103.670 | 1088.629 | 1134.207 | 1095.010 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1110.322 | 1092.284 | 1103.032 | 1090.531 | 1082.443 | 1115.192 | 1128.855 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1094.230 | 1116.152 | 1059.622 | 1044.575 | 1062.972 | 1123.055 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1142.459 | 1138.482 | 1149.797 | 1159.237 | 1113.541 | 1239.143 | 1161.882 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1115.709 | 1098.986 | 1113.307 | 1120.936 | 1095.580 | 1158.170 | 1129.513 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1071.754 | 1066.203 | 1073.861 | 1120.833 | 1070.481 | 1099.894 | 1112.865 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 9.073 | 6.668 | 12.181 | 10.947 | 10.091 | 19.717 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.079 | 5.376 | 7.343 | 6.376 | 8.465 | 15.273 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 238.769 | 238.169 | 236.190 | 240.719 | 239.134 | 242.147 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 230.859 | 236.247 | 234.457 | 235.621 | 237.526 | 239.582 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 229.293 | 237.405 | 235.104 | 236.896 | 234.185 | 240.290 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 237.405 | 230.327 | 235.070 | 236.211 | 232.285 | 242.552 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 190.156 | 177.328 | 192.820 | 187.641 | 180.959 | 191.785 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 244.554 | 242.145 | 243.571 | 240.475 | 241.949 | 242.736 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 239.029 | 238.738 | 238.395 | 234.576 | 245.399 | 240.344 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.280 | 6.550 | 12.817 | 10.434 | 10.446 | 21.082 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.390 | 5.606 | 7.610 | 6.521 | 9.679 | 15.783 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.322 | 11.340 | 11.510 | 11.578 | 13.263 | 27.063 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.333 | 11.091 | 11.290 | 11.164 | 12.277 | 26.703 | 21.439 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.593 | 11.440 | 11.636 | 11.435 | 13.027 | 28.191 | 24.612 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.947 | 10.878 | 11.189 | 11.153 | 12.459 | 18.666 | 23.249 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.861 | 6.980 | 6.884 | 6.840 | 9.709 | 13.980 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.672 | 6.754 | 6.711 | 6.706 | 9.249 | 12.210 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.484 | 6.754 | 6.709 | 6.760 | 9.217 | 13.009 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.876 | 6.844 | 7.026 | 6.911 | 10.200 | 12.394 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 838.954 | 827.381 | 858.347 | 862.625 | 836.742 | 899.066 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 835.112 | 845.162 | 841.854 | 836.256 | 833.306 | 887.835 | 850.676 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 830.927 | 821.170 | 842.401 | 829.934 | 857.346 | 866.652 | 854.138 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 852.223 | 855.968 | 828.953 | 867.479 | 850.322 | 868.924 | 846.193 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 148.577 | 180.772 | 163.219 | 183.145 | 157.118 | 181.267 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 169.576 | 164.370 | 182.706 | 169.090 | 181.575 | 173.212 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 154.210 | 184.239 | 157.430 | 172.888 | 171.471 | 187.352 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 152.187 | 182.701 | 169.099 | 171.288 | 170.813 | 185.926 | — |
