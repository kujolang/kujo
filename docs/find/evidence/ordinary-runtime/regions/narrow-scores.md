| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 32/36 | 36/36 | 26/36 | 33/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 33/36 | 34/36 | 34/36 |
| Production cold | 22/36 | 26/36 | 15/36 | 16/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 6/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.983 | 0.969 | 0.989 | 0.954 | 0.993 | 3.467 | — |
| Synthetic warm | kujo-source | all | 1 | 0.761 | 0.724 | 0.769 | 0.706 | 0.815 | 1.917 | 0.862 |
| Synthetic warm | kujo-source | extension | 1 | 0.783 | 0.705 | 0.758 | 0.734 | 0.804 | 2.144 | 0.920 |
| Synthetic warm | kujo-source | regex | 1 | 0.700 | 0.652 | 0.730 | 0.665 | 0.827 | 1.890 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.839 | 0.786 | 0.833 | 0.837 | 0.886 | 2.310 | 0.942 |
| Synthetic warm | kujo-source | sorted | 1 | 1.840 | 1.849 | 1.850 | 1.876 | 1.887 | 2.941 | 1.882 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.693 | 0.654 | 0.704 | 0.679 | 0.823 | 1.740 | 0.851 |
| Synthetic warm | kujo-source | first | 1 | 0.607 | 0.573 | 0.622 | 0.573 | 0.653 | 1.435 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.566 | 0.580 | 0.589 | 0.544 | 0.630 | 0.993 | — |
| Synthetic warm | kujo-source | default | 8 | 0.915 | 0.897 | 0.926 | 0.913 | 1.224 | 5.545 | — |
| Synthetic warm | kujo-source | all | 8 | 0.730 | 0.704 | 0.732 | 0.711 | 1.184 | 3.301 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.741 | 0.698 | 0.752 | 0.721 | 1.167 | 4.333 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.689 | 0.658 | 0.698 | 0.661 | 1.212 | 3.267 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.806 | 0.802 | 0.832 | 0.789 | 1.309 | 3.644 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.857 | 1.861 | 1.800 | 1.844 | 2.267 | 4.410 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.706 | 0.685 | 0.691 | 0.647 | 1.243 | 3.162 | — |
| Synthetic warm | kujo-source | first | 8 | 0.624 | 0.602 | 0.608 | 0.599 | 0.664 | 1.848 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.559 | 0.550 | 0.555 | 0.541 | 0.598 | 0.951 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.481 | 2.386 | 2.441 | 2.400 | 2.669 | 7.392 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.757 | 7.746 | 7.929 | 7.787 | 8.725 | 17.974 | 10.885 |
| Synthetic warm | generated-30000 | extension | 1 | 7.371 | 7.478 | 7.379 | 7.378 | 8.032 | 17.943 | 16.266 |
| Synthetic warm | generated-30000 | regex | 1 | 7.378 | 7.313 | 7.350 | 7.295 | 8.651 | 18.320 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 23.614 | 24.262 | 25.068 | 24.787 | 25.612 | 54.811 | 27.494 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.970 | 14.184 | 14.127 | 14.014 | 15.089 | 22.669 | 16.216 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.096 | 7.013 | 6.986 | 6.997 | 8.172 | 13.888 | 13.652 |
| Synthetic warm | generated-30000 | first | 1 | 0.607 | 0.576 | 0.599 | 0.556 | 0.649 | 1.578 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.566 | 0.546 | 0.582 | 0.566 | 0.595 | 0.969 | — |
| Synthetic warm | generated-30000 | default | 8 | 1.987 | 1.954 | 1.968 | 1.940 | 2.108 | 6.236 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.234 | 4.487 | 4.226 | 4.401 | 4.947 | 10.360 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.983 | 3.882 | 3.973 | 3.906 | 4.310 | 9.323 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.901 | 3.959 | 3.966 | 3.871 | 4.759 | 10.580 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.339 | 8.239 | 8.686 | 8.201 | 9.346 | 19.590 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.538 | 10.813 | 10.221 | 10.527 | 10.886 | 15.892 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.653 | 3.666 | 3.654 | 3.623 | 4.182 | 8.951 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.582 | 0.559 | 0.572 | 0.525 | 0.653 | 2.759 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.576 | 0.558 | 0.579 | 0.537 | 0.635 | 0.973 | — |
| Synthetic cold | kujo-source | default | 1 | 13.341 | 12.700 | 15.047 | 13.598 | 14.774 | 27.722 | — |
| Synthetic cold | kujo-source | all | 1 | 9.949 | 9.157 | 11.002 | 9.162 | 11.568 | 21.144 | 10.898 |
| Synthetic cold | kujo-source | extension | 1 | 10.296 | 8.846 | 10.925 | 9.647 | 12.123 | 22.671 | 11.191 |
| Synthetic cold | kujo-source | regex | 1 | 9.527 | 8.405 | 11.224 | 9.437 | 13.103 | 22.966 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.202 | 9.323 | 11.069 | 9.889 | 11.857 | 22.724 | 11.100 |
| Synthetic cold | kujo-source | sorted | 1 | 15.361 | 14.589 | 15.631 | 15.056 | 16.753 | 24.648 | 14.943 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.671 | 9.480 | 12.081 | 10.349 | 12.167 | 21.732 | 11.054 |
| Synthetic cold | kujo-source | first | 1 | 7.459 | 6.111 | 8.307 | 6.348 | 8.928 | 18.035 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.838 | 5.399 | 6.143 | 5.370 | 7.900 | 14.261 | — |
| Synthetic cold | kujo-source | default | 8 | 13.150 | 12.093 | 14.722 | 13.467 | 13.208 | 26.481 | — |
| Synthetic cold | kujo-source | all | 8 | 9.542 | 8.506 | 11.026 | 9.233 | 10.423 | 20.102 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.121 | 8.980 | 11.291 | 9.659 | 10.591 | 22.595 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.710 | 8.628 | 11.457 | 10.074 | 10.861 | 22.487 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.578 | 9.313 | 11.464 | 9.973 | 10.125 | 22.135 | — |
| Synthetic cold | kujo-source | sorted | 8 | 15.466 | 15.328 | 16.580 | 15.658 | 15.754 | 25.363 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.842 | 9.547 | 12.594 | 10.688 | 10.577 | 21.218 | — |
| Synthetic cold | kujo-source | first | 8 | 7.409 | 6.093 | 8.167 | 6.407 | 8.969 | 19.019 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.997 | 5.451 | 5.996 | 5.312 | 7.931 | 14.123 | — |
| Synthetic cold | generated-30000 | default | 1 | 56.021 | 55.447 | 56.942 | 54.355 | 57.282 | 74.735 | — |
| Synthetic cold | generated-30000 | all | 1 | 128.866 | 127.136 | 133.234 | 129.033 | 132.165 | 150.962 | 134.692 |
| Synthetic cold | generated-30000 | extension | 1 | 132.676 | 130.710 | 132.295 | 127.759 | 134.633 | 156.760 | 140.056 |
| Synthetic cold | generated-30000 | regex | 1 | 125.613 | 123.547 | 125.239 | 130.378 | 129.432 | 149.540 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 208.498 | 204.582 | 205.122 | 202.611 | 212.517 | 272.311 | 208.973 |
| Synthetic cold | generated-30000 | sorted | 1 | 132.772 | 130.565 | 129.846 | 127.036 | 132.652 | 154.160 | 131.784 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 120.742 | 120.189 | 123.174 | 121.251 | 123.853 | 140.452 | 137.653 |
| Synthetic cold | generated-30000 | first | 1 | 7.061 | 5.977 | 7.880 | 6.316 | 9.199 | 18.366 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.712 | 5.125 | 5.975 | 5.152 | 7.723 | 13.969 | — |
| Synthetic cold | generated-30000 | default | 8 | 34.570 | 32.555 | 34.525 | 33.113 | 33.173 | 45.791 | — |
| Synthetic cold | generated-30000 | all | 8 | 30.715 | 29.843 | 32.215 | 30.381 | 34.033 | 44.418 | — |
| Synthetic cold | generated-30000 | extension | 8 | 31.052 | 29.875 | 31.349 | 29.714 | 32.296 | 46.293 | — |
| Synthetic cold | generated-30000 | regex | 8 | 31.529 | 29.960 | 31.883 | 31.185 | 34.082 | 48.208 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 51.020 | 49.734 | 52.839 | 53.124 | 55.535 | 74.706 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.237 | 39.990 | 41.501 | 39.323 | 43.621 | 55.338 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 31.619 | 30.681 | 32.464 | 31.453 | 33.635 | 44.544 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.022 | 5.582 | 7.744 | 6.081 | 8.569 | 19.122 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.773 | 5.267 | 5.869 | 5.140 | 7.758 | 14.025 | — |
| Million entries warm | generated-1000000 | default | 1 | 54.799 | 54.603 | 54.458 | 54.161 | 62.638 | 170.392 | — |
| Million entries warm | generated-1000000 | all | 1 | 425.266 | 429.517 | 427.000 | 421.902 | 447.948 | 732.439 | 508.352 |
| Million entries warm | generated-1000000 | extension | 1 | 240.906 | 243.417 | 239.962 | 239.696 | 255.934 | 527.073 | 513.226 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 236.732 | 233.016 | 229.705 | 230.922 | 262.513 | 407.670 | 438.593 |
| Million entries warm | generated-1000000 | default | 8 | 23.161 | 23.198 | 25.277 | 26.584 | 27.620 | 76.310 | — |
| Million entries warm | generated-1000000 | all | 8 | 272.013 | 273.609 | 276.495 | 273.575 | 287.128 | 355.241 | — |
| Million entries warm | generated-1000000 | extension | 8 | 95.546 | 96.148 | 95.346 | 95.302 | 105.453 | 190.581 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 91.068 | 90.583 | 90.143 | 89.829 | 104.594 | 159.172 | — |
| Production warm | linux-6.12 | default | 1 | 42.947 | 44.093 | 40.612 | 40.415 | 45.951 | 95.778 | — |
| Production warm | linux-6.12 | all | 1 | 39.225 | 39.824 | 36.431 | 37.709 | 40.620 | 87.961 | 55.653 |
| Production warm | linux-6.12 | extension | 1 | 34.782 | 35.728 | 35.363 | 34.721 | 36.219 | 58.370 | 70.800 |
| Production warm | linux-6.12 | regex | 1 | 36.777 | 37.572 | 37.710 | 37.750 | 42.414 | 62.633 | — |
| Production warm | linux-6.12 | metadata | 1 | 126.856 | 126.583 | 125.034 | 124.287 | 132.462 | 245.617 | 146.323 |
| Production warm | linux-6.12 | sorted | 1 | 50.531 | 50.190 | 49.333 | 48.507 | 54.295 | 100.598 | 70.357 |
| Production warm | linux-6.12 | traversal-only | 1 | 33.460 | 34.435 | 33.294 | 33.376 | 36.821 | 56.326 | 62.683 |
| Production warm | linux-6.12 | first | 1 | 0.610 | 0.608 | 0.627 | 0.592 | 0.656 | 1.547 | — |
| Production warm | linux-6.12 | startup | 1 | 0.571 | 0.571 | 0.587 | 0.573 | 0.635 | 0.996 | — |
| Production warm | linux-6.12 | default | 8 | 15.844 | 16.142 | 15.783 | 15.718 | 18.218 | 34.945 | — |
| Production warm | linux-6.12 | all | 8 | 13.836 | 13.643 | 13.873 | 13.954 | 15.934 | 27.869 | — |
| Production warm | linux-6.12 | extension | 8 | 11.902 | 11.898 | 12.057 | 12.022 | 14.384 | 25.169 | — |
| Production warm | linux-6.12 | regex | 8 | 11.884 | 11.955 | 12.033 | 11.883 | 14.532 | 25.581 | — |
| Production warm | linux-6.12 | metadata | 8 | 35.060 | 35.050 | 35.283 | 36.758 | 38.733 | 68.780 | — |
| Production warm | linux-6.12 | sorted | 8 | 33.496 | 41.552 | 44.345 | 34.396 | 34.730 | 46.891 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.446 | 12.410 | 12.640 | 12.434 | 15.276 | 24.051 | — |
| Production warm | linux-6.12 | first | 8 | 0.578 | 0.550 | 0.581 | 0.536 | 0.613 | 2.558 | — |
| Production warm | linux-6.12 | startup | 8 | 1.385 | 1.394 | 2.482 | 1.720 | 1.389 | 3.380 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 35.042 | 32.773 | 31.537 | 31.606 | 32.044 | 60.970 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 22.193 | 23.658 | 22.449 | 21.067 | 23.659 | 44.639 | 33.745 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 18.676 | 18.257 | 17.999 | 18.053 | 18.844 | 29.577 | 38.727 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 18.609 | 20.083 | 18.835 | 18.641 | 21.427 | 33.570 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 40.421 | 40.573 | 45.652 | 48.339 | 46.854 | 89.230 | 59.128 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 26.987 | 26.921 | 26.651 | 26.783 | 30.206 | 52.077 | 41.693 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 18.231 | 18.235 | 18.455 | 18.250 | 19.391 | 28.651 | 35.860 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.597 | 0.592 | 0.633 | 0.583 | 0.671 | 1.530 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.600 | 0.564 | 0.593 | 0.580 | 0.623 | 1.021 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.567 | 12.460 | 12.764 | 12.489 | 13.625 | 25.921 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.972 | 8.947 | 8.916 | 9.065 | 10.327 | 17.175 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.658 | 7.672 | 7.639 | 7.622 | 8.440 | 14.777 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.676 | 7.536 | 7.697 | 7.621 | 8.751 | 15.527 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 14.726 | 14.161 | 14.694 | 15.014 | 16.727 | 29.548 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 13.966 | 14.598 | 14.616 | 14.093 | 15.482 | 20.621 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.446 | 7.447 | 7.500 | 7.423 | 8.551 | 14.196 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.566 | 0.551 | 0.586 | 0.544 | 0.609 | 1.840 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.561 | 0.543 | 0.564 | 0.542 | 0.591 | 0.955 | — |
| Production cold | linux-6.12 | default | 1 | 1151.386 | 1132.645 | 1137.989 | 1132.849 | 1144.461 | 1298.188 | — |
| Production cold | linux-6.12 | all | 1 | 1125.532 | 1122.067 | 1132.647 | 1131.147 | 1127.030 | 1211.153 | 1132.453 |
| Production cold | linux-6.12 | extension | 1 | 1108.004 | 1088.303 | 1135.432 | 1125.214 | 1111.252 | 1143.318 | 1161.296 |
| Production cold | linux-6.12 | regex | 1 | 1140.054 | 1104.933 | 1157.206 | 1143.378 | 1112.306 | 1174.371 | — |
| Production cold | linux-6.12 | metadata | 1 | 1303.872 | 1314.200 | 1326.325 | 1293.012 | 1318.611 | 1567.457 | 1346.948 |
| Production cold | linux-6.12 | sorted | 1 | 1131.374 | 1136.365 | 1129.138 | 1139.310 | 1127.665 | 1176.841 | 1122.701 |
| Production cold | linux-6.12 | traversal-only | 1 | 1065.556 | 1103.149 | 1085.704 | 1115.440 | 1085.553 | 1140.354 | 1122.129 |
| Production cold | linux-6.12 | first | 1 | 7.473 | 6.063 | 8.146 | 6.680 | 9.235 | 18.628 | — |
| Production cold | linux-6.12 | startup | 1 | 5.814 | 5.316 | 6.176 | 5.381 | 8.117 | 14.187 | — |
| Production cold | linux-6.12 | default | 8 | 257.505 | 266.751 | 273.841 | 272.936 | 271.581 | 306.357 | — |
| Production cold | linux-6.12 | all | 8 | 268.729 | 273.517 | 272.759 | 278.881 | 272.271 | 278.768 | — |
| Production cold | linux-6.12 | extension | 8 | 267.131 | 277.197 | 274.797 | 278.060 | 283.966 | 275.821 | — |
| Production cold | linux-6.12 | regex | 8 | 278.245 | 278.870 | 278.093 | 276.954 | 273.242 | 285.299 | — |
| Production cold | linux-6.12 | metadata | 8 | 195.003 | 193.222 | 195.083 | 193.241 | 197.783 | 242.138 | — |
| Production cold | linux-6.12 | sorted | 8 | 278.548 | 277.012 | 282.018 | 280.489 | 278.046 | 284.152 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 270.677 | 271.878 | 279.251 | 279.579 | 278.355 | 280.488 | — |
| Production cold | linux-6.12 | first | 8 | 7.004 | 6.071 | 7.990 | 6.385 | 8.997 | 18.816 | — |
| Production cold | linux-6.12 | startup | 8 | 5.657 | 5.322 | 6.005 | 5.326 | 7.707 | 13.797 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 957.305 | 938.445 | 971.324 | 955.238 | 950.465 | 1014.381 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 936.535 | 954.946 | 941.807 | 956.253 | 955.657 | 1025.023 | 962.535 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 945.982 | 969.487 | 965.989 | 965.570 | 973.247 | 1018.689 | 996.594 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 960.314 | 981.570 | 957.621 | 967.987 | 953.269 | 988.754 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 978.254 | 1002.186 | 1000.128 | 1000.705 | 998.778 | 1062.477 | 1014.838 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 991.696 | 947.833 | 979.637 | 961.106 | 944.454 | 1006.422 | 982.570 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 918.983 | 912.106 | 945.477 | 937.755 | 913.930 | 957.487 | 952.965 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.331 | 6.039 | 8.262 | 6.559 | 9.322 | 17.663 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.833 | 5.351 | 6.180 | 5.680 | 8.029 | 14.410 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 233.353 | 238.408 | 237.692 | 238.113 | 248.938 | 241.942 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 234.742 | 234.189 | 240.399 | 233.123 | 231.063 | 242.612 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 240.236 | 235.270 | 239.240 | 234.424 | 237.588 | 239.667 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 237.509 | 232.784 | 235.320 | 240.612 | 235.330 | 243.924 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 188.559 | 188.332 | 185.780 | 190.593 | 182.255 | 189.249 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 244.842 | 235.132 | 243.174 | 240.518 | 241.976 | 245.998 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 231.380 | 233.922 | 237.955 | 235.701 | 233.310 | 239.934 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.103 | 6.009 | 7.924 | 6.373 | 8.959 | 17.732 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.045 | 5.440 | 6.265 | 5.425 | 8.099 | 13.893 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.324 | 11.161 | 11.196 | 11.133 | 13.043 | 26.921 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 12.124 | 12.217 | 12.427 | 12.238 | 13.681 | 29.343 | 23.869 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 12.393 | 12.628 | 12.659 | 12.288 | 14.007 | 30.617 | 27.309 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.825 | 11.747 | 11.888 | 11.601 | 13.158 | 20.183 | 25.597 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.847 | 6.884 | 6.881 | 6.947 | 9.392 | 12.935 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.655 | 6.545 | 6.517 | 6.653 | 9.163 | 12.252 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.541 | 6.606 | 6.615 | 6.579 | 9.008 | 12.847 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.028 | 5.999 | 5.974 | 5.948 | 8.831 | 11.558 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 834.545 | 819.548 | 822.146 | 825.527 | 837.192 | 900.365 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 847.103 | 842.668 | 835.443 | 827.460 | 839.743 | 908.036 | 840.891 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 846.544 | 825.063 | 841.674 | 839.937 | 847.877 | 891.148 | 856.619 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 837.196 | 835.252 | 862.204 | 841.866 | 838.993 | 842.668 | 862.897 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 165.343 | 178.143 | 170.689 | 168.511 | 183.208 | 160.082 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 162.932 | 178.307 | 145.647 | 175.780 | 160.402 | 185.333 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 178.637 | 154.429 | 182.269 | 176.299 | 178.396 | 170.917 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 170.139 | 169.640 | 175.868 | 162.275 | 178.864 | 168.049 | — |
