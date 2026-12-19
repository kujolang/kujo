| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 35/36 | 35/36 |
| Synthetic cold | 26/36 | 27/36 | 24/36 | 29/36 |
| Million entries warm | 7/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 24/36 | 23/36 | 22/36 | 22/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 3/8 | 5/8 | 4/8 | 4/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.359 | 1.263 | 1.298 | 1.258 | 1.370 | 4.352 | — |
| Synthetic warm | kujo-source | all | 1 | 0.944 | 0.941 | 0.977 | 0.934 | 1.068 | 2.348 | 1.288 |
| Synthetic warm | kujo-source | extension | 1 | 0.967 | 0.932 | 0.976 | 0.922 | 1.056 | 2.656 | 1.309 |
| Synthetic warm | kujo-source | regex | 1 | 0.932 | 0.890 | 0.911 | 0.897 | 1.080 | 2.371 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.148 | 1.139 | 1.171 | 1.146 | 1.278 | 3.090 | 1.460 |
| Synthetic warm | kujo-source | sorted | 1 | 2.384 | 2.401 | 2.407 | 2.339 | 2.531 | 3.796 | 2.518 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.918 | 0.900 | 0.917 | 0.912 | 1.154 | 2.172 | 1.226 |
| Synthetic warm | kujo-source | first | 1 | 0.802 | 0.771 | 0.809 | 0.777 | 0.885 | 1.823 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.766 | 0.777 | 0.784 | 0.739 | 0.830 | 1.418 | — |
| Synthetic warm | kujo-source | default | 8 | 1.256 | 1.638 | 1.327 | 1.247 | 1.724 | 5.504 | — |
| Synthetic warm | kujo-source | all | 8 | 0.970 | 0.973 | 1.025 | 0.967 | 1.514 | 3.954 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.981 | 0.959 | 0.994 | 0.948 | 1.439 | 4.209 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.937 | 0.926 | 0.944 | 0.900 | 1.443 | 3.869 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.585 | 1.567 | 1.560 | 1.537 | 1.608 | 5.258 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.406 | 2.429 | 2.426 | 2.430 | 2.873 | 5.364 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.963 | 0.910 | 0.936 | 0.899 | 1.458 | 3.816 | — |
| Synthetic warm | kujo-source | first | 8 | 0.814 | 0.782 | 0.825 | 0.771 | 0.889 | 2.257 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.735 | 0.746 | 0.735 | 0.733 | 0.825 | 1.352 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.955 | 3.939 | 4.012 | 3.953 | 4.622 | 9.640 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.306 | 13.436 | 13.405 | 13.351 | 14.781 | 25.054 | 20.290 |
| Synthetic warm | generated-30000 | extension | 1 | 12.532 | 12.526 | 12.592 | 12.523 | 13.731 | 23.841 | 25.061 |
| Synthetic warm | generated-30000 | regex | 1 | 12.675 | 12.581 | 12.643 | 12.581 | 14.755 | 24.537 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 54.082 | 55.330 | 56.051 | 54.956 | 60.244 | 124.737 | 65.431 |
| Synthetic warm | generated-30000 | sorted | 1 | 20.642 | 20.797 | 21.080 | 20.741 | 22.223 | 31.767 | 26.300 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.124 | 12.073 | 12.213 | 12.177 | 14.139 | 20.905 | 22.150 |
| Synthetic warm | generated-30000 | first | 1 | 0.802 | 0.777 | 0.794 | 0.775 | 0.879 | 2.021 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.776 | 0.731 | 0.760 | 0.731 | 0.815 | 1.399 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.676 | 2.613 | 2.725 | 2.604 | 2.977 | 7.309 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.979 | 5.726 | 6.010 | 5.826 | 6.988 | 13.653 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.428 | 5.468 | 5.448 | 5.363 | 6.038 | 13.086 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.487 | 5.525 | 5.436 | 5.356 | 6.611 | 13.772 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 17.376 | 17.337 | 17.208 | 18.247 | 20.920 | 40.504 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 15.063 | 14.920 | 15.123 | 15.119 | 15.096 | 20.709 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.098 | 5.146 | 5.116 | 5.073 | 6.528 | 10.909 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.794 | 0.770 | 0.778 | 0.764 | 0.877 | 2.411 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.766 | 0.760 | 0.801 | 0.753 | 0.865 | 1.495 | — |
| Synthetic cold | kujo-source | default | 1 | 144.870 | 11.385 | 15.836 | 48.496 | 11.845 | 21.874 | — |
| Synthetic cold | kujo-source | all | 1 | 7.621 | 13.339 | 8.833 | 15.656 | 9.971 | 29.292 | 9.560 |
| Synthetic cold | kujo-source | extension | 1 | 7.775 | 6.850 | 8.475 | 7.133 | 26.084 | 16.506 | 9.329 |
| Synthetic cold | kujo-source | regex | 1 | 7.491 | 6.469 | 8.114 | 6.990 | 9.615 | 18.344 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.292 | 8.192 | 10.964 | 8.847 | 10.281 | 19.503 | 11.875 |
| Synthetic cold | kujo-source | sorted | 1 | 12.823 | 14.114 | 14.711 | 13.898 | 15.307 | 22.766 | 12.917 |
| Synthetic cold | kujo-source | traversal-only | 1 | 12.287 | 8.578 | 8.447 | 7.530 | 9.767 | 85.359 | 9.464 |
| Synthetic cold | kujo-source | first | 1 | 6.024 | 4.713 | 6.072 | 5.992 | 7.087 | 158.736 | — |
| Synthetic cold | kujo-source | startup | 1 | 9.404 | 4.441 | 5.568 | 4.415 | 6.536 | 11.331 | — |
| Synthetic cold | kujo-source | default | 8 | 12.538 | 9.485 | 85.894 | 74.240 | 210.281 | 974.316 | — |
| Synthetic cold | kujo-source | all | 8 | 11.262 | 39.078 | 25.481 | 6.977 | 19.594 | 73.030 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.885 | 7.210 | 23.289 | 6.773 | 11.160 | 31.341 | — |
| Synthetic cold | kujo-source | regex | 8 | 98.709 | 7.296 | 7.581 | 6.827 | 9.978 | 41.123 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.223 | 6.794 | 30.859 | 7.751 | 11.026 | 25.976 | — |
| Synthetic cold | kujo-source | sorted | 8 | 16.137 | 13.472 | 12.777 | 17.295 | 13.092 | 20.011 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 7.010 | 11.871 | 7.460 | 6.281 | 8.246 | 16.917 | — |
| Synthetic cold | kujo-source | first | 8 | 5.374 | 4.547 | 5.604 | 5.036 | 6.745 | 14.244 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.459 | 3.993 | 4.723 | 4.298 | 6.480 | 11.658 | — |
| Synthetic cold | generated-30000 | default | 1 | 52.219 | 55.687 | 65.840 | 72.902 | 59.977 | 106.614 | — |
| Synthetic cold | generated-30000 | all | 1 | 231.300 | 142.863 | 179.788 | 156.339 | 240.116 | 220.940 | 136.088 |
| Synthetic cold | generated-30000 | extension | 1 | 116.529 | 105.246 | 186.431 | 126.878 | 159.081 | 179.684 | 251.847 |
| Synthetic cold | generated-30000 | regex | 1 | 173.422 | 116.234 | 140.777 | 126.154 | 155.143 | 132.432 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 430.977 | 837.984 | 837.853 | 828.186 | 840.630 | 1111.034 | 1326.562 |
| Synthetic cold | generated-30000 | sorted | 1 | 406.173 | 186.187 | 934.426 | 1059.676 | 289.558 | 602.900 | 182.056 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 313.767 | 682.221 | 679.267 | 1388.954 | 491.133 | 441.220 | 863.562 |
| Synthetic cold | generated-30000 | first | 1 | 26.616 | 5.427 | 14.166 | 6.039 | 7.138 | 16.311 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.389 | 4.047 | 6.101 | 4.560 | 299.654 | 11.655 | — |
| Synthetic cold | generated-30000 | default | 8 | 58.149 | 27.102 | 33.685 | 54.253 | 231.931 | 56.275 | — |
| Synthetic cold | generated-30000 | all | 8 | 28.239 | 113.665 | 26.910 | 26.834 | 32.200 | 79.487 | — |
| Synthetic cold | generated-30000 | extension | 8 | 83.618 | 70.474 | 28.014 | 26.321 | 32.007 | 100.140 | — |
| Synthetic cold | generated-30000 | regex | 8 | 26.802 | 25.530 | 80.300 | 26.997 | 51.421 | 41.074 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 117.723 | 114.054 | 115.468 | 107.647 | 90.328 | 164.060 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 37.027 | 61.993 | 38.363 | 42.527 | 47.122 | 120.605 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 26.947 | 28.453 | 49.511 | 55.216 | 112.337 | 127.058 | — |
| Synthetic cold | generated-30000 | first | 8 | 5.691 | 4.799 | 7.988 | 5.216 | 8.421 | 17.138 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.339 | 4.018 | 5.028 | 4.106 | 16.698 | 11.611 | — |
| Million entries warm | generated-1000000 | default | 1 | 86.759 | 86.564 | 87.474 | 87.126 | 97.929 | 203.442 | — |
| Million entries warm | generated-1000000 | all | 1 | 660.022 | 571.620 | 575.827 | 557.960 | 773.288 | 894.901 | 761.024 |
| Million entries warm | generated-1000000 | extension | 1 | 377.363 | 378.345 | 377.097 | 375.220 | 409.917 | 691.360 | 767.804 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 366.397 | 366.513 | 365.154 | 366.202 | 421.943 | 586.853 | 672.446 |
| Million entries warm | generated-1000000 | default | 8 | 31.935 | 31.903 | 32.072 | 31.940 | 36.822 | 81.120 | — |
| Million entries warm | generated-1000000 | all | 8 | 509.807 | 317.153 | 309.810 | 311.784 | 393.695 | 428.218 | — |
| Million entries warm | generated-1000000 | extension | 8 | 130.054 | 130.092 | 129.701 | 131.157 | 146.284 | 236.007 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 125.712 | 125.256 | 126.869 | 125.347 | 148.179 | 209.699 | — |
| Production warm | linux-6.12 | default | 1 | 65.531 | 65.458 | 65.813 | 65.996 | 70.230 | 120.232 | — |
| Production warm | linux-6.12 | all | 1 | 60.672 | 60.041 | 60.091 | 60.050 | 65.986 | 106.298 | 112.047 |
| Production warm | linux-6.12 | extension | 1 | 56.912 | 57.213 | 57.307 | 56.678 | 62.031 | 91.177 | 126.573 |
| Production warm | linux-6.12 | regex | 1 | 57.296 | 57.315 | 58.237 | 57.921 | 66.387 | 93.518 | — |
| Production warm | linux-6.12 | metadata | 1 | 186.729 | 190.087 | 189.420 | 188.573 | 214.218 | 422.071 | 257.465 |
| Production warm | linux-6.12 | sorted | 1 | 79.056 | 78.807 | 79.306 | 79.083 | 85.423 | 142.533 | 128.854 |
| Production warm | linux-6.12 | traversal-only | 1 | 57.545 | 57.990 | 58.547 | 58.900 | 66.200 | 89.903 | 125.700 |
| Production warm | linux-6.12 | first | 1 | 0.803 | 0.759 | 0.795 | 0.761 | 0.883 | 1.925 | — |
| Production warm | linux-6.12 | startup | 1 | 0.745 | 0.736 | 0.753 | 0.746 | 0.821 | 1.380 | — |
| Production warm | linux-6.12 | default | 8 | 23.677 | 23.225 | 23.161 | 23.343 | 26.872 | 45.552 | — |
| Production warm | linux-6.12 | all | 8 | 21.564 | 21.739 | 22.005 | 22.025 | 25.549 | 40.184 | — |
| Production warm | linux-6.12 | extension | 8 | 19.956 | 19.863 | 20.003 | 20.258 | 23.322 | 35.749 | — |
| Production warm | linux-6.12 | regex | 8 | 20.853 | 20.855 | 20.919 | 20.960 | 25.436 | 37.986 | — |
| Production warm | linux-6.12 | metadata | 8 | 60.044 | 60.771 | 60.671 | 58.876 | 71.328 | 134.666 | — |
| Production warm | linux-6.12 | sorted | 8 | 44.497 | 44.248 | 44.621 | 44.743 | 48.446 | 60.559 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 20.417 | 20.442 | 20.252 | 20.148 | 23.951 | 35.178 | — |
| Production warm | linux-6.12 | first | 8 | 0.788 | 0.772 | 0.808 | 0.783 | 0.886 | 4.722 | — |
| Production warm | linux-6.12 | startup | 8 | 0.739 | 0.741 | 0.754 | 0.751 | 0.840 | 1.463 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 48.834 | 48.849 | 49.083 | 48.779 | 52.710 | 82.265 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 40.051 | 39.754 | 40.008 | 40.536 | 42.121 | 64.858 | 81.892 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 38.651 | 38.542 | 38.564 | 38.537 | 40.621 | 56.895 | 88.069 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 38.706 | 38.886 | 38.583 | 38.605 | 42.104 | 57.930 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 79.253 | 79.596 | 79.530 | 79.385 | 85.034 | 165.413 | 125.735 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 47.600 | 47.525 | 48.064 | 48.279 | 50.069 | 70.595 | 87.940 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 39.201 | 39.028 | 39.097 | 39.155 | 42.027 | 56.369 | 86.010 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.788 | 0.784 | 0.841 | 0.779 | 0.913 | 1.958 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.765 | 0.748 | 0.809 | 0.740 | 0.870 | 1.464 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 18.053 | 17.868 | 17.963 | 18.031 | 20.737 | 33.479 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 14.433 | 14.471 | 14.298 | 14.261 | 16.444 | 24.583 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 13.403 | 13.283 | 13.300 | 13.702 | 14.596 | 23.230 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 13.400 | 13.397 | 13.482 | 13.479 | 15.558 | 23.362 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 25.934 | 25.857 | 26.806 | 26.522 | 30.343 | 54.831 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 24.306 | 23.286 | 23.692 | 22.160 | 26.257 | 33.209 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 13.195 | 13.378 | 13.295 | 13.219 | 15.253 | 21.483 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.808 | 0.792 | 0.836 | 0.792 | 0.914 | 3.347 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.737 | 0.714 | 0.751 | 0.721 | 0.820 | 1.354 | — |
| Production cold | linux-6.12 | default | 1 | 1930.677 | 1517.801 | 2214.014 | 1320.917 | 1618.323 | 1727.065 | — |
| Production cold | linux-6.12 | all | 1 | 1372.225 | 1613.965 | 1696.713 | 1637.155 | 1286.285 | 1479.650 | 1776.051 |
| Production cold | linux-6.12 | extension | 1 | 1448.578 | 1484.642 | 1471.253 | 1104.984 | 2022.770 | 1671.226 | 1448.091 |
| Production cold | linux-6.12 | regex | 1 | 1311.733 | 1481.033 | 2043.958 | 1559.707 | 1672.048 | 1645.293 | — |
| Production cold | linux-6.12 | metadata | 1 | 2470.931 | 2395.261 | 2446.239 | 2166.916 | 2064.936 | 2709.030 | 2512.195 |
| Production cold | linux-6.12 | sorted | 1 | 1826.122 | 1950.347 | 2081.444 | 1913.319 | 2163.782 | 2201.536 | 1839.858 |
| Production cold | linux-6.12 | traversal-only | 1 | 1937.697 | 1655.828 | 1575.491 | 2183.407 | 2266.839 | 1700.787 | 2241.830 |
| Production cold | linux-6.12 | first | 1 | 6.522 | 5.587 | 6.601 | 5.877 | 8.459 | 17.763 | — |
| Production cold | linux-6.12 | startup | 1 | 5.585 | 4.317 | 4.836 | 4.455 | 6.622 | 13.232 | — |
| Production cold | linux-6.12 | default | 8 | 246.682 | 253.634 | 238.714 | 251.846 | 178.893 | 324.797 | — |
| Production cold | linux-6.12 | all | 8 | 219.868 | 250.432 | 225.455 | 263.481 | 223.417 | 269.162 | — |
| Production cold | linux-6.12 | extension | 8 | 397.384 | 350.319 | 165.886 | 343.121 | 242.687 | 323.387 | — |
| Production cold | linux-6.12 | regex | 8 | 251.891 | 205.233 | 259.099 | 455.011 | 276.346 | 271.946 | — |
| Production cold | linux-6.12 | metadata | 8 | 407.217 | 374.489 | 350.561 | 416.653 | 315.770 | 397.505 | — |
| Production cold | linux-6.12 | sorted | 8 | 223.067 | 214.609 | 252.978 | 273.844 | 270.642 | 272.335 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 271.281 | 210.924 | 275.776 | 250.463 | 289.202 | 263.403 | — |
| Production cold | linux-6.12 | first | 8 | 7.050 | 5.349 | 6.074 | 5.398 | 7.274 | 14.839 | — |
| Production cold | linux-6.12 | startup | 8 | 4.741 | 4.192 | 4.941 | 4.684 | 6.721 | 11.821 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 942.096 | 912.314 | 905.916 | 1022.213 | 966.149 | 1091.836 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 860.055 | 1265.251 | 903.620 | 1038.728 | 1315.607 | 1214.602 | 978.022 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 1625.422 | 1301.410 | 966.384 | 1018.610 | 1126.360 | 1020.740 | 1103.822 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 900.188 | 884.764 | 1004.404 | 944.359 | 858.172 | 811.514 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 2425.530 | 1294.340 | 1730.511 | 1360.737 | 1624.534 | 1729.926 | 1629.247 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 2551.093 | 2811.555 | 2110.757 | 1230.850 | 3159.748 | 3114.638 | 1564.118 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 2122.614 | 1123.604 | 2203.431 | 1870.063 | 2315.826 | 1968.349 | 1982.068 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.462 | 8.800 | 7.092 | 6.192 | 8.123 | 21.335 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.551 | 4.426 | 4.970 | 5.644 | 7.028 | 13.279 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 220.594 | 237.857 | 190.306 | 238.957 | 211.071 | 216.128 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 161.476 | 192.936 | 271.781 | 168.708 | 187.843 | 238.564 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 215.569 | 159.102 | 227.879 | 235.388 | 219.728 | 224.518 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 278.936 | 294.569 | 235.495 | 325.967 | 231.151 | 343.312 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 204.013 | 253.629 | 482.087 | 324.532 | 511.753 | 434.072 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 251.185 | 176.276 | 232.087 | 185.166 | 160.617 | 419.926 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 193.551 | 179.233 | 244.390 | 253.563 | 343.193 | 432.716 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.354 | 5.257 | 10.817 | 5.896 | 7.616 | 16.328 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 4.921 | 4.568 | 4.963 | 4.853 | 7.799 | 13.124 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 26.810 | 26.839 | 26.922 | 27.334 | 30.653 | 46.216 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 25.553 | 25.810 | 26.364 | 25.589 | 29.077 | 43.370 | 58.482 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 25.209 | 25.204 | 25.372 | 25.061 | 28.390 | 43.605 | 61.127 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 24.457 | 24.690 | 24.611 | 24.438 | 27.979 | 37.496 | 59.151 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.281 | 10.382 | 10.128 | 10.126 | 15.600 | 19.290 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.233 | 10.151 | 10.326 | 9.971 | 15.118 | 19.145 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.907 | 9.976 | 10.168 | 10.076 | 15.102 | 19.730 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.441 | 9.418 | 9.565 | 9.502 | 14.585 | 16.847 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 1060.051 | 871.316 | 830.758 | 1071.413 | 871.993 | 1248.228 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 1816.188 | 1457.090 | 1176.601 | 1006.199 | 1291.456 | 1353.443 | 1134.504 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 1478.416 | 1037.770 | 1285.963 | 1543.052 | 790.653 | 1148.149 | 1012.856 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 1226.832 | 1440.272 | 1089.831 | 959.924 | 1234.783 | 1465.760 | 1616.735 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 112.800 | 114.847 | 173.227 | 160.539 | 152.455 | 179.366 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 225.413 | 153.349 | 149.203 | 189.078 | 163.295 | 139.534 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 164.294 | 118.093 | 173.657 | 138.140 | 154.912 | 163.214 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 142.334 | 121.068 | 204.251 | 116.627 | 146.862 | 182.117 | — |
