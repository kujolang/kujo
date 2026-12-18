| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 34/36 | 33/36 | 34/36 |
| Synthetic cold | 32/36 | 34/36 | 33/36 | 35/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 35/36 | 35/36 | 35/36 |
| Production cold | 21/36 | 27/36 | 23/36 | 25/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 7/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.495 | 1.457 | 1.507 | 1.450 | 1.500 | 4.879 | — |
| Synthetic warm | kujo-source | all | 1 | 1.159 | 1.110 | 1.145 | 1.102 | 1.244 | 2.777 | 1.412 |
| Synthetic warm | kujo-source | extension | 1 | 1.154 | 1.118 | 1.173 | 1.118 | 1.244 | 3.136 | 1.523 |
| Synthetic warm | kujo-source | regex | 1 | 1.083 | 1.048 | 1.089 | 1.071 | 1.281 | 2.777 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.368 | 1.350 | 1.336 | 1.325 | 1.471 | 3.615 | 1.664 |
| Synthetic warm | kujo-source | sorted | 1 | 2.825 | 2.851 | 2.848 | 2.872 | 2.950 | 4.583 | 2.965 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.134 | 1.122 | 1.157 | 1.104 | 1.375 | 2.696 | 1.474 |
| Synthetic warm | kujo-source | first | 1 | 0.966 | 0.913 | 0.952 | 0.923 | 1.039 | 2.192 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.942 | 0.860 | 0.915 | 0.895 | 0.994 | 1.706 | — |
| Synthetic warm | kujo-source | default | 8 | 1.470 | 1.429 | 1.515 | 2.037 | 1.965 | 6.501 | — |
| Synthetic warm | kujo-source | all | 8 | 1.176 | 1.118 | 1.176 | 1.103 | 1.804 | 4.527 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.185 | 1.153 | 1.191 | 1.141 | 1.714 | 4.858 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.085 | 1.066 | 1.101 | 1.062 | 1.747 | 5.126 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.940 | 1.917 | 1.933 | 1.917 | 1.832 | 5.130 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.822 | 2.808 | 2.869 | 2.873 | 3.496 | 6.672 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.115 | 1.087 | 1.121 | 1.098 | 1.718 | 4.477 | — |
| Synthetic warm | kujo-source | first | 8 | 0.943 | 0.926 | 0.936 | 0.912 | 1.028 | 3.384 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.904 | 0.849 | 0.899 | 0.868 | 0.969 | 1.599 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.970 | 4.883 | 4.961 | 4.927 | 5.349 | 10.722 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.297 | 17.290 | 17.108 | 17.191 | 18.435 | 35.411 | 23.861 |
| Synthetic warm | generated-30000 | extension | 1 | 16.265 | 16.195 | 16.319 | 16.282 | 17.025 | 28.888 | 30.642 |
| Synthetic warm | generated-30000 | regex | 1 | 16.357 | 16.387 | 16.443 | 16.328 | 18.715 | 30.417 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 59.405 | 58.993 | 58.890 | 59.028 | 64.605 | 132.822 | 68.121 |
| Synthetic warm | generated-30000 | sorted | 1 | 25.795 | 25.839 | 26.261 | 26.115 | 27.308 | 37.512 | 31.108 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.719 | 15.707 | 15.771 | 15.689 | 17.591 | 25.456 | 27.145 |
| Synthetic warm | generated-30000 | first | 1 | 0.924 | 0.903 | 0.929 | 0.897 | 1.000 | 2.283 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.885 | 0.873 | 0.907 | 0.866 | 0.959 | 1.570 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.499 | 3.528 | 3.666 | 3.445 | 3.519 | 8.664 | — |
| Synthetic warm | generated-30000 | all | 8 | 7.804 | 7.811 | 8.055 | 7.836 | 9.434 | 16.672 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.389 | 7.329 | 7.399 | 7.283 | 8.165 | 16.023 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.486 | 7.406 | 7.465 | 7.422 | 8.850 | 16.282 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 21.452 | 21.501 | 20.557 | 20.706 | 23.419 | 46.980 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.702 | 18.435 | 18.286 | 18.048 | 19.180 | 25.981 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.113 | 7.210 | 7.308 | 7.045 | 8.282 | 14.445 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.961 | 0.972 | 0.963 | 0.936 | 1.097 | 5.042 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.957 | 0.901 | 0.939 | 0.904 | 1.014 | 1.732 | — |
| Synthetic cold | kujo-source | default | 1 | 15.048 | 12.575 | 14.086 | 13.472 | 15.376 | 27.181 | — |
| Synthetic cold | kujo-source | all | 1 | 11.487 | 9.068 | 10.341 | 9.669 | 12.017 | 21.782 | 12.161 |
| Synthetic cold | kujo-source | extension | 1 | 11.393 | 9.163 | 10.547 | 9.800 | 11.685 | 21.903 | 12.380 |
| Synthetic cold | kujo-source | regex | 1 | 10.414 | 8.588 | 10.137 | 8.905 | 12.867 | 22.325 | — |
| Synthetic cold | kujo-source | metadata | 1 | 12.090 | 10.442 | 11.206 | 11.599 | 12.792 | 23.076 | 12.954 |
| Synthetic cold | kujo-source | sorted | 1 | 20.179 | 18.439 | 19.598 | 17.213 | 19.713 | 26.457 | 17.815 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.427 | 9.881 | 11.503 | 10.528 | 12.197 | 21.147 | 12.349 |
| Synthetic cold | kujo-source | first | 1 | 7.946 | 6.640 | 7.734 | 6.867 | 9.566 | 17.007 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.367 | 5.504 | 6.051 | 5.680 | 8.188 | 14.286 | — |
| Synthetic cold | kujo-source | default | 8 | 13.545 | 12.151 | 12.972 | 12.326 | 13.824 | 28.886 | — |
| Synthetic cold | kujo-source | all | 8 | 10.034 | 8.297 | 9.727 | 8.390 | 11.295 | 21.442 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.960 | 8.759 | 10.126 | 8.928 | 11.105 | 23.256 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.028 | 7.904 | 10.235 | 8.817 | 11.069 | 21.702 | — |
| Synthetic cold | kujo-source | metadata | 8 | 11.123 | 8.983 | 10.151 | 9.700 | 11.490 | 22.531 | — |
| Synthetic cold | kujo-source | sorted | 8 | 18.165 | 18.312 | 17.498 | 18.049 | 18.262 | 26.995 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.554 | 9.598 | 10.659 | 9.363 | 11.441 | 20.973 | — |
| Synthetic cold | kujo-source | first | 8 | 8.241 | 6.425 | 7.877 | 6.998 | 9.703 | 19.829 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.353 | 5.601 | 6.486 | 6.140 | 8.464 | 13.876 | — |
| Synthetic cold | generated-30000 | default | 1 | 56.193 | 56.289 | 57.257 | 55.792 | 57.586 | 74.121 | — |
| Synthetic cold | generated-30000 | all | 1 | 119.862 | 118.892 | 123.281 | 125.270 | 123.879 | 145.271 | 135.523 |
| Synthetic cold | generated-30000 | extension | 1 | 118.098 | 120.251 | 118.022 | 117.404 | 119.663 | 147.846 | 141.615 |
| Synthetic cold | generated-30000 | regex | 1 | 118.000 | 119.860 | 119.602 | 116.214 | 126.913 | 148.006 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 320.725 | 324.593 | 320.157 | 325.625 | 331.195 | 423.804 | 338.412 |
| Synthetic cold | generated-30000 | sorted | 1 | 132.849 | 135.539 | 137.086 | 130.533 | 136.832 | 158.301 | 141.205 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 118.983 | 122.020 | 122.725 | 119.924 | 129.468 | 142.835 | 134.397 |
| Synthetic cold | generated-30000 | first | 1 | 7.692 | 8.252 | 7.512 | 6.478 | 9.131 | 18.925 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.980 | 5.446 | 5.835 | 5.582 | 8.000 | 13.910 | — |
| Synthetic cold | generated-30000 | default | 8 | 25.417 | 23.516 | 25.162 | 23.561 | 25.746 | 40.812 | — |
| Synthetic cold | generated-30000 | all | 8 | 29.864 | 28.875 | 28.704 | 29.614 | 30.161 | 46.875 | — |
| Synthetic cold | generated-30000 | extension | 8 | 29.938 | 27.946 | 29.499 | 28.443 | 29.659 | 49.028 | — |
| Synthetic cold | generated-30000 | regex | 8 | 29.760 | 26.790 | 29.722 | 28.878 | 31.202 | 49.367 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 93.750 | 92.207 | 93.639 | 94.711 | 96.528 | 133.265 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 45.313 | 42.049 | 43.758 | 42.630 | 43.685 | 58.882 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 29.541 | 27.953 | 29.692 | 28.814 | 29.434 | 47.515 | — |
| Synthetic cold | generated-30000 | first | 8 | 8.161 | 6.342 | 7.459 | 7.349 | 9.021 | 18.559 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.350 | 5.522 | 5.939 | 5.747 | 8.131 | 14.573 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.634 | 110.466 | 110.310 | 110.131 | 121.954 | 210.710 | — |
| Million entries warm | generated-1000000 | all | 1 | 515.871 | 517.503 | 514.561 | 517.789 | 555.574 | 864.841 | 715.960 |
| Million entries warm | generated-1000000 | extension | 1 | 492.945 | 492.923 | 493.380 | 493.955 | 519.468 | 933.163 | 946.702 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 477.623 | 482.029 | 474.926 | 477.127 | 531.116 | 726.182 | 833.476 |
| Million entries warm | generated-1000000 | default | 8 | 43.753 | 43.212 | 43.060 | 43.324 | 49.642 | 100.221 | — |
| Million entries warm | generated-1000000 | all | 8 | 190.861 | 191.433 | 191.015 | 192.309 | 217.620 | 337.048 | — |
| Million entries warm | generated-1000000 | extension | 8 | 180.706 | 181.453 | 180.721 | 180.693 | 197.518 | 310.759 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 175.466 | 174.599 | 174.377 | 175.061 | 198.673 | 273.399 | — |
| Production warm | linux-6.12 | default | 1 | 78.799 | 78.639 | 78.719 | 79.178 | 83.155 | 141.935 | — |
| Production warm | linux-6.12 | all | 1 | 74.033 | 73.506 | 73.548 | 73.838 | 78.216 | 124.077 | 120.492 |
| Production warm | linux-6.12 | extension | 1 | 70.786 | 70.626 | 70.778 | 70.465 | 73.219 | 106.144 | 140.425 |
| Production warm | linux-6.12 | regex | 1 | 70.538 | 70.730 | 70.384 | 70.368 | 78.114 | 109.071 | — |
| Production warm | linux-6.12 | metadata | 1 | 198.016 | 198.640 | 198.775 | 201.070 | 214.832 | 447.312 | 257.134 |
| Production warm | linux-6.12 | sorted | 1 | 96.073 | 96.695 | 95.892 | 95.792 | 100.934 | 166.738 | 141.053 |
| Production warm | linux-6.12 | traversal-only | 1 | 70.710 | 70.881 | 71.019 | 70.699 | 76.509 | 104.597 | 133.909 |
| Production warm | linux-6.12 | first | 1 | 1.030 | 1.036 | 1.084 | 1.107 | 1.145 | 2.658 | — |
| Production warm | linux-6.12 | startup | 1 | 0.936 | 0.908 | 0.936 | 0.944 | 0.993 | 1.861 | — |
| Production warm | linux-6.12 | default | 8 | 30.108 | 29.761 | 29.664 | 29.994 | 33.108 | 55.819 | — |
| Production warm | linux-6.12 | all | 8 | 28.168 | 28.599 | 28.306 | 28.096 | 31.852 | 50.005 | — |
| Production warm | linux-6.12 | extension | 8 | 26.344 | 26.709 | 26.381 | 26.087 | 29.629 | 44.317 | — |
| Production warm | linux-6.12 | regex | 8 | 26.277 | 26.192 | 26.381 | 26.541 | 30.844 | 46.211 | — |
| Production warm | linux-6.12 | metadata | 8 | 69.673 | 69.428 | 68.704 | 68.663 | 77.819 | 151.459 | — |
| Production warm | linux-6.12 | sorted | 8 | 56.803 | 55.412 | 55.450 | 56.574 | 60.105 | 72.787 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.331 | 26.607 | 26.670 | 26.424 | 30.377 | 43.023 | — |
| Production warm | linux-6.12 | first | 8 | 0.951 | 0.938 | 0.947 | 0.929 | 1.038 | 3.495 | — |
| Production warm | linux-6.12 | startup | 8 | 0.922 | 0.891 | 0.908 | 0.879 | 0.959 | 1.633 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 61.269 | 61.214 | 61.301 | 61.208 | 60.897 | 93.922 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 47.293 | 47.055 | 47.093 | 46.713 | 47.835 | 74.260 | 83.711 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 45.696 | 45.547 | 45.527 | 45.645 | 45.700 | 63.277 | 92.133 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 44.257 | 44.587 | 44.162 | 44.046 | 46.616 | 63.330 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 85.595 | 84.944 | 85.528 | 85.434 | 90.455 | 180.613 | 125.837 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 56.425 | 56.062 | 56.035 | 56.099 | 56.804 | 84.370 | 90.421 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 45.615 | 45.413 | 45.642 | 45.314 | 46.856 | 62.348 | 88.334 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.967 | 0.971 | 0.965 | 0.965 | 1.085 | 2.338 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.908 | 0.891 | 0.909 | 0.883 | 0.965 | 1.653 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 25.160 | 25.231 | 25.178 | 25.059 | 26.871 | 41.047 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.716 | 18.832 | 18.514 | 18.469 | 20.044 | 30.396 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 17.358 | 17.489 | 17.476 | 17.598 | 18.923 | 28.492 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.493 | 17.355 | 17.125 | 17.494 | 19.434 | 28.966 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.289 | 31.304 | 31.729 | 31.658 | 35.117 | 63.745 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.503 | 28.439 | 28.673 | 28.259 | 30.354 | 38.504 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.161 | 17.373 | 17.789 | 17.333 | 19.376 | 26.711 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.970 | 0.934 | 0.965 | 0.940 | 1.050 | 3.029 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.891 | 0.884 | 0.910 | 0.930 | 0.986 | 1.653 | — |
| Production cold | linux-6.12 | default | 1 | 1038.117 | 1028.529 | 1019.276 | 1056.770 | 1037.952 | 1212.361 | — |
| Production cold | linux-6.12 | all | 1 | 1009.405 | 1014.120 | 1005.926 | 1036.898 | 1039.188 | 1138.219 | 1075.098 |
| Production cold | linux-6.12 | extension | 1 | 1017.652 | 1000.544 | 1007.859 | 999.307 | 1000.873 | 1067.652 | 1099.215 |
| Production cold | linux-6.12 | regex | 1 | 988.923 | 991.638 | 1002.639 | 999.146 | 1005.693 | 1076.774 | — |
| Production cold | linux-6.12 | metadata | 1 | 1523.324 | 1540.779 | 1514.557 | 1510.592 | 1543.222 | 1946.122 | 1618.029 |
| Production cold | linux-6.12 | sorted | 1 | 1041.650 | 1022.206 | 1024.065 | 1042.931 | 1031.541 | 1189.132 | 1084.866 |
| Production cold | linux-6.12 | traversal-only | 1 | 1016.956 | 1015.850 | 991.517 | 1006.996 | 985.597 | 1040.222 | 1074.262 |
| Production cold | linux-6.12 | first | 1 | 8.258 | 7.704 | 7.977 | 6.806 | 10.128 | 18.958 | — |
| Production cold | linux-6.12 | startup | 1 | 6.343 | 5.724 | 6.382 | 6.027 | 8.705 | 14.567 | — |
| Production cold | linux-6.12 | default | 8 | 311.833 | 312.378 | 310.496 | 309.892 | 314.054 | 353.806 | — |
| Production cold | linux-6.12 | all | 8 | 312.215 | 310.931 | 309.774 | 312.252 | 318.804 | 318.117 | — |
| Production cold | linux-6.12 | extension | 8 | 322.013 | 315.362 | 312.591 | 313.865 | 313.214 | 327.961 | — |
| Production cold | linux-6.12 | regex | 8 | 312.940 | 310.037 | 322.044 | 308.835 | 308.115 | 315.941 | — |
| Production cold | linux-6.12 | metadata | 8 | 338.639 | 341.070 | 337.949 | 336.871 | 353.018 | 424.536 | — |
| Production cold | linux-6.12 | sorted | 8 | 352.220 | 348.640 | 352.436 | 334.242 | 341.764 | 364.593 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 312.756 | 308.575 | 306.230 | 313.497 | 312.623 | 325.905 | — |
| Production cold | linux-6.12 | first | 8 | 7.731 | 6.888 | 7.857 | 6.866 | 9.253 | 19.003 | — |
| Production cold | linux-6.12 | startup | 8 | 6.194 | 5.532 | 6.092 | 5.600 | 8.227 | 14.048 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 888.364 | 893.399 | 897.473 | 894.542 | 885.065 | 976.462 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 871.589 | 854.277 | 850.453 | 845.297 | 862.750 | 950.282 | 905.023 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 858.803 | 836.996 | 856.044 | 850.927 | 854.900 | 896.467 | 916.220 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 847.433 | 846.971 | 847.699 | 844.827 | 852.532 | 920.544 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1004.134 | 1003.781 | 1005.508 | 1009.699 | 998.345 | 1195.655 | 1068.667 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 870.289 | 871.577 | 882.356 | 860.196 | 874.269 | 956.991 | 922.381 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 840.395 | 848.906 | 861.273 | 842.796 | 852.518 | 893.471 | 924.874 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.661 | 6.788 | 7.798 | 6.955 | 9.793 | 18.171 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.603 | 5.649 | 6.612 | 5.866 | 8.544 | 14.233 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 286.305 | 272.962 | 280.717 | 271.407 | 269.900 | 300.369 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 260.592 | 261.975 | 260.794 | 257.716 | 256.851 | 269.931 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 256.691 | 263.419 | 262.182 | 263.100 | 264.220 | 268.061 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 261.726 | 258.264 | 261.444 | 261.668 | 261.815 | 270.331 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 281.420 | 272.123 | 278.562 | 279.879 | 285.865 | 300.768 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 282.059 | 286.065 | 290.902 | 278.133 | 276.049 | 282.723 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 262.120 | 264.737 | 266.526 | 264.893 | 264.967 | 265.796 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.593 | 6.952 | 8.374 | 7.114 | 9.544 | 19.052 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.707 | 5.710 | 6.498 | 6.244 | 8.660 | 14.445 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 31.519 | 31.642 | 31.407 | 31.313 | 33.517 | 51.508 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 30.695 | 30.509 | 31.091 | 30.877 | 32.672 | 50.574 | 59.185 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 30.653 | 30.794 | 30.976 | 30.861 | 32.524 | 51.758 | 63.646 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 29.976 | 30.271 | 29.566 | 29.719 | 32.049 | 42.662 | 60.840 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.124 | 13.549 | 13.336 | 13.244 | 18.904 | 22.926 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.114 | 13.092 | 13.049 | 12.987 | 18.137 | 22.517 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.302 | 13.507 | 13.115 | 13.169 | 18.157 | 23.809 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.440 | 12.564 | 12.400 | 12.633 | 17.931 | 20.808 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 709.737 | 716.130 | 701.864 | 704.153 | 699.088 | 779.157 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 674.408 | 662.300 | 673.884 | 668.475 | 674.294 | 758.309 | 714.499 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 665.606 | 669.955 | 668.550 | 669.021 | 671.242 | 752.902 | 714.386 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 678.391 | 673.571 | 667.949 | 672.397 | 681.303 | 700.977 | 718.007 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 221.281 | 196.930 | 224.734 | 222.641 | 225.766 | 228.167 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 188.843 | 201.070 | 221.209 | 212.722 | 227.368 | 225.023 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 222.765 | 216.041 | 218.774 | 218.054 | 216.273 | 225.804 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 208.741 | 183.916 | 203.127 | 182.648 | 216.565 | 221.336 | — |
