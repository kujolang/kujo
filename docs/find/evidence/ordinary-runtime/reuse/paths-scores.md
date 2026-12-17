| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 27/36 | 32/36 | 30/36 | 32/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 34/36 | 34/36 |
| Production cold | 23/36 | 30/36 | 22/36 | 23/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 3/8 | 5/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.655 | 1.492 | 1.557 | 1.521 | 1.703 | 5.337 | — |
| Synthetic warm | kujo-source | all | 1 | 1.264 | 1.227 | 1.258 | 1.174 | 1.411 | 3.115 | 1.615 |
| Synthetic warm | kujo-source | extension | 1 | 1.246 | 1.273 | 1.291 | 1.343 | 1.395 | 3.552 | 1.681 |
| Synthetic warm | kujo-source | regex | 1 | 1.143 | 1.161 | 1.197 | 1.095 | 1.414 | 3.100 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.410 | 1.397 | 1.398 | 1.365 | 1.593 | 3.859 | 1.758 |
| Synthetic warm | kujo-source | sorted | 1 | 2.901 | 2.854 | 2.873 | 2.825 | 3.015 | 4.630 | 3.037 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.198 | 1.130 | 1.131 | 1.080 | 1.417 | 2.766 | 1.468 |
| Synthetic warm | kujo-source | first | 1 | 0.972 | 0.939 | 0.965 | 0.918 | 1.066 | 2.251 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.918 | 0.885 | 0.877 | 0.884 | 0.983 | 1.650 | — |
| Synthetic warm | kujo-source | default | 8 | 1.509 | 1.461 | 1.494 | 1.419 | 1.961 | 6.564 | — |
| Synthetic warm | kujo-source | all | 8 | 1.215 | 1.155 | 1.161 | 1.115 | 1.698 | 4.428 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.210 | 1.158 | 1.178 | 1.136 | 1.723 | 4.950 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.120 | 1.073 | 1.107 | 1.091 | 1.794 | 4.472 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.442 | 1.370 | 1.399 | 1.386 | 1.869 | 6.098 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.826 | 2.845 | 2.868 | 2.837 | 3.506 | 6.238 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.137 | 1.078 | 1.147 | 1.128 | 1.843 | 5.062 | — |
| Synthetic warm | kujo-source | first | 8 | 0.992 | 0.949 | 0.987 | 0.943 | 1.108 | 3.917 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.924 | 0.892 | 0.913 | 0.900 | 0.976 | 1.679 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.229 | 5.064 | 5.098 | 5.074 | 5.517 | 11.225 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.448 | 17.419 | 17.337 | 17.675 | 18.833 | 30.458 | 24.348 |
| Synthetic warm | generated-30000 | extension | 1 | 16.749 | 16.573 | 16.814 | 17.086 | 17.601 | 29.474 | 31.179 |
| Synthetic warm | generated-30000 | regex | 1 | 17.199 | 16.991 | 16.873 | 16.792 | 19.168 | 31.193 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 60.917 | 60.638 | 60.695 | 60.623 | 66.008 | 135.372 | 69.686 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.818 | 27.018 | 26.834 | 26.426 | 28.823 | 39.295 | 32.866 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.960 | 15.710 | 15.880 | 15.570 | 17.792 | 25.684 | 27.282 |
| Synthetic warm | generated-30000 | first | 1 | 0.990 | 0.929 | 0.945 | 0.894 | 1.021 | 2.380 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.915 | 0.878 | 0.898 | 0.875 | 0.971 | 1.644 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.609 | 3.757 | 3.593 | 3.519 | 3.808 | 9.675 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.267 | 7.978 | 8.038 | 8.010 | 9.241 | 17.571 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.587 | 7.661 | 7.468 | 7.439 | 8.320 | 16.073 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.501 | 7.514 | 7.470 | 7.426 | 9.056 | 16.082 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 21.435 | 21.627 | 21.577 | 22.116 | 24.749 | 48.451 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 19.627 | 19.120 | 19.224 | 18.999 | 21.360 | 27.264 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.090 | 6.945 | 7.023 | 7.039 | 8.332 | 13.721 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.945 | 0.903 | 0.943 | 0.901 | 1.037 | 4.911 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.909 | 0.883 | 0.864 | 0.886 | 0.964 | 1.635 | — |
| Synthetic cold | kujo-source | default | 1 | 14.879 | 12.476 | 15.312 | 13.406 | 17.038 | 29.771 | — |
| Synthetic cold | kujo-source | all | 1 | 11.189 | 9.190 | 9.953 | 9.064 | 11.632 | 21.243 | 11.411 |
| Synthetic cold | kujo-source | extension | 1 | 10.579 | 9.318 | 10.886 | 9.584 | 11.649 | 22.723 | 12.192 |
| Synthetic cold | kujo-source | regex | 1 | 10.842 | 9.039 | 9.395 | 8.519 | 11.654 | 22.849 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.042 | 10.281 | 11.385 | 10.607 | 12.702 | 24.695 | 13.436 |
| Synthetic cold | kujo-source | sorted | 1 | 20.033 | 19.110 | 18.304 | 17.505 | 19.063 | 28.634 | 17.601 |
| Synthetic cold | kujo-source | traversal-only | 1 | 12.433 | 10.979 | 11.490 | 10.104 | 12.100 | 22.621 | 12.010 |
| Synthetic cold | kujo-source | first | 1 | 9.295 | 7.017 | 8.154 | 6.732 | 9.986 | 18.089 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.910 | 5.852 | 6.779 | 6.146 | 8.605 | 14.326 | — |
| Synthetic cold | kujo-source | default | 8 | 14.713 | 13.190 | 14.125 | 12.366 | 15.273 | 30.098 | — |
| Synthetic cold | kujo-source | all | 8 | 10.803 | 8.837 | 10.410 | 9.135 | 10.884 | 22.828 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.903 | 9.422 | 11.341 | 9.824 | 17.753 | 24.267 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.908 | 9.896 | 10.282 | 8.526 | 11.039 | 23.002 | — |
| Synthetic cold | kujo-source | metadata | 8 | 11.775 | 10.074 | 14.733 | 11.014 | 11.110 | 23.867 | — |
| Synthetic cold | kujo-source | sorted | 8 | 19.088 | 19.412 | 18.479 | 20.465 | 19.454 | 30.753 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 12.689 | 9.988 | 10.897 | 9.708 | 10.845 | 23.218 | — |
| Synthetic cold | kujo-source | first | 8 | 8.063 | 6.761 | 8.894 | 7.207 | 9.418 | 20.397 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.516 | 6.242 | 7.376 | 6.141 | 8.916 | 14.710 | — |
| Synthetic cold | generated-30000 | default | 1 | 59.813 | 59.346 | 61.714 | 61.877 | 63.718 | 77.182 | — |
| Synthetic cold | generated-30000 | all | 1 | 127.071 | 127.320 | 126.959 | 121.580 | 134.578 | 153.683 | 155.116 |
| Synthetic cold | generated-30000 | extension | 1 | 123.622 | 132.157 | 127.843 | 130.138 | 135.223 | 159.458 | 152.322 |
| Synthetic cold | generated-30000 | regex | 1 | 125.544 | 129.073 | 134.397 | 130.608 | 134.710 | 162.869 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 338.870 | 333.746 | 345.241 | 336.370 | 355.560 | 438.390 | 352.150 |
| Synthetic cold | generated-30000 | sorted | 1 | 158.882 | 149.753 | 142.405 | 141.454 | 149.919 | 178.042 | 156.257 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 125.663 | 128.261 | 139.565 | 135.890 | 128.078 | 153.787 | 139.240 |
| Synthetic cold | generated-30000 | first | 1 | 10.176 | 6.376 | 8.529 | 6.516 | 9.516 | 19.075 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.566 | 5.850 | 6.289 | 5.948 | 8.341 | 14.306 | — |
| Synthetic cold | generated-30000 | default | 8 | 30.251 | 26.271 | 27.042 | 26.910 | 26.117 | 40.941 | — |
| Synthetic cold | generated-30000 | all | 8 | 33.178 | 30.628 | 31.737 | 31.902 | 33.409 | 54.783 | — |
| Synthetic cold | generated-30000 | extension | 8 | 30.426 | 29.973 | 33.359 | 30.654 | 35.391 | 48.485 | — |
| Synthetic cold | generated-30000 | regex | 8 | 32.308 | 29.993 | 31.260 | 30.438 | 32.604 | 55.988 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 97.394 | 95.441 | 96.893 | 95.862 | 98.332 | 138.096 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.565 | 44.304 | 46.173 | 45.072 | 45.264 | 66.677 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 31.965 | 31.755 | 33.586 | 32.314 | 30.977 | 48.239 | — |
| Synthetic cold | generated-30000 | first | 8 | 8.310 | 7.409 | 7.870 | 6.671 | 9.067 | 19.554 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.626 | 5.862 | 7.505 | 6.308 | 8.509 | 15.447 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.129 | 110.872 | 111.133 | 111.408 | 124.089 | 211.424 | — |
| Million entries warm | generated-1000000 | all | 1 | 522.560 | 521.314 | 519.054 | 519.226 | 566.084 | 903.874 | 726.851 |
| Million entries warm | generated-1000000 | extension | 1 | 497.328 | 496.794 | 498.079 | 500.898 | 524.048 | 829.207 | 950.484 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 476.742 | 476.829 | 476.414 | 481.513 | 534.416 | 722.903 | 846.424 |
| Million entries warm | generated-1000000 | default | 8 | 42.762 | 42.999 | 43.076 | 42.657 | 49.479 | 98.843 | — |
| Million entries warm | generated-1000000 | all | 8 | 192.109 | 191.845 | 191.866 | 192.670 | 218.472 | 337.327 | — |
| Million entries warm | generated-1000000 | extension | 8 | 182.217 | 184.620 | 181.200 | 183.014 | 198.515 | 314.996 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 175.621 | 175.851 | 174.238 | 175.739 | 200.152 | 273.572 | — |
| Production warm | linux-6.12 | default | 1 | 79.049 | 79.268 | 79.986 | 79.876 | 84.044 | 141.262 | — |
| Production warm | linux-6.12 | all | 1 | 74.078 | 74.077 | 74.620 | 74.778 | 78.819 | 134.018 | 121.949 |
| Production warm | linux-6.12 | extension | 1 | 71.705 | 71.487 | 71.634 | 71.475 | 73.925 | 107.512 | 142.114 |
| Production warm | linux-6.12 | regex | 1 | 71.120 | 70.784 | 71.202 | 71.502 | 79.086 | 110.491 | — |
| Production warm | linux-6.12 | metadata | 1 | 202.512 | 203.139 | 202.668 | 203.317 | 220.471 | 445.787 | 261.706 |
| Production warm | linux-6.12 | sorted | 1 | 99.051 | 98.145 | 97.785 | 96.641 | 103.622 | 184.276 | 142.768 |
| Production warm | linux-6.12 | traversal-only | 1 | 71.302 | 70.954 | 71.107 | 71.952 | 77.400 | 106.214 | 134.690 |
| Production warm | linux-6.12 | first | 1 | 1.000 | 0.953 | 1.020 | 0.960 | 1.115 | 2.443 | — |
| Production warm | linux-6.12 | startup | 1 | 0.933 | 0.931 | 0.960 | 0.919 | 1.028 | 1.744 | — |
| Production warm | linux-6.12 | default | 8 | 30.142 | 30.587 | 30.356 | 30.295 | 34.314 | 57.387 | — |
| Production warm | linux-6.12 | all | 8 | 28.214 | 28.267 | 28.626 | 28.402 | 32.313 | 49.515 | — |
| Production warm | linux-6.12 | extension | 8 | 26.355 | 26.567 | 26.558 | 26.503 | 29.570 | 44.819 | — |
| Production warm | linux-6.12 | regex | 8 | 26.332 | 26.251 | 26.523 | 26.884 | 31.031 | 46.443 | — |
| Production warm | linux-6.12 | metadata | 8 | 69.988 | 69.731 | 69.929 | 70.232 | 78.964 | 151.763 | — |
| Production warm | linux-6.12 | sorted | 8 | 53.247 | 54.204 | 54.552 | 54.174 | 59.778 | 73.183 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.865 | 26.665 | 26.680 | 26.912 | 30.675 | 43.374 | — |
| Production warm | linux-6.12 | first | 8 | 0.973 | 0.932 | 0.980 | 0.931 | 1.062 | 3.104 | — |
| Production warm | linux-6.12 | startup | 8 | 0.910 | 0.897 | 0.931 | 0.913 | 0.987 | 1.672 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 60.746 | 60.485 | 61.034 | 60.875 | 60.822 | 105.811 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 47.197 | 47.239 | 47.449 | 47.384 | 48.423 | 75.347 | 84.131 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 45.989 | 46.095 | 46.174 | 46.215 | 46.169 | 64.359 | 92.660 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 45.765 | 46.028 | 45.616 | 46.244 | 47.470 | 65.007 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 86.351 | 86.302 | 86.077 | 86.556 | 90.830 | 181.801 | 126.228 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 56.191 | 56.183 | 55.983 | 55.704 | 57.509 | 91.687 | 91.494 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 45.183 | 45.503 | 46.016 | 45.764 | 46.975 | 63.699 | 88.940 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.984 | 0.928 | 0.986 | 0.929 | 1.069 | 2.358 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.905 | 0.906 | 0.943 | 0.902 | 0.981 | 1.698 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 25.268 | 25.057 | 25.213 | 24.988 | 26.641 | 41.093 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.370 | 18.966 | 18.380 | 18.401 | 20.017 | 30.165 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 17.363 | 17.388 | 17.330 | 17.336 | 18.694 | 27.430 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.685 | 17.510 | 17.586 | 17.579 | 20.043 | 28.841 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.605 | 31.699 | 31.735 | 31.624 | 35.313 | 63.922 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.275 | 28.882 | 28.730 | 28.293 | 30.300 | 39.247 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 17.383 | 17.214 | 17.628 | 17.488 | 19.057 | 27.228 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.974 | 0.943 | 0.964 | 0.920 | 1.066 | 3.596 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.946 | 0.911 | 0.925 | 0.901 | 0.998 | 1.707 | — |
| Production cold | linux-6.12 | default | 1 | 1075.059 | 1076.371 | 1086.906 | 1105.748 | 1082.517 | 1282.928 | — |
| Production cold | linux-6.12 | all | 1 | 1056.861 | 1066.227 | 1094.600 | 1048.297 | 1097.734 | 1198.393 | 1154.668 |
| Production cold | linux-6.12 | extension | 1 | 1088.408 | 1082.821 | 1095.801 | 1070.383 | 1088.479 | 1150.979 | 1193.539 |
| Production cold | linux-6.12 | regex | 1 | 1097.194 | 1102.994 | 1100.698 | 1074.362 | 1103.898 | 1182.962 | — |
| Production cold | linux-6.12 | metadata | 1 | 1666.764 | 1642.386 | 1637.720 | 1666.503 | 1662.735 | 2093.659 | 1726.594 |
| Production cold | linux-6.12 | sorted | 1 | 1132.779 | 1110.870 | 1107.926 | 1110.692 | 1089.815 | 1280.677 | 1180.595 |
| Production cold | linux-6.12 | traversal-only | 1 | 1084.161 | 1063.590 | 1063.930 | 1046.181 | 1075.754 | 1182.078 | 1162.850 |
| Production cold | linux-6.12 | first | 1 | 8.099 | 6.555 | 8.429 | 6.811 | 9.882 | 20.282 | — |
| Production cold | linux-6.12 | startup | 1 | 6.849 | 6.185 | 7.175 | 6.346 | 8.327 | 14.873 | — |
| Production cold | linux-6.12 | default | 8 | 327.201 | 319.186 | 318.108 | 328.099 | 319.141 | 358.268 | — |
| Production cold | linux-6.12 | all | 8 | 310.351 | 315.458 | 312.596 | 304.597 | 328.496 | 337.377 | — |
| Production cold | linux-6.12 | extension | 8 | 316.224 | 316.933 | 326.922 | 312.113 | 319.327 | 322.257 | — |
| Production cold | linux-6.12 | regex | 8 | 322.829 | 310.193 | 321.483 | 317.265 | 312.761 | 321.078 | — |
| Production cold | linux-6.12 | metadata | 8 | 347.145 | 348.082 | 349.842 | 339.859 | 357.697 | 438.824 | — |
| Production cold | linux-6.12 | sorted | 8 | 355.192 | 329.615 | 353.449 | 333.276 | 330.765 | 364.624 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 317.020 | 308.607 | 314.398 | 309.556 | 321.195 | 315.576 | — |
| Production cold | linux-6.12 | first | 8 | 10.469 | 7.540 | 8.253 | 6.818 | 9.999 | 20.159 | — |
| Production cold | linux-6.12 | startup | 8 | 7.254 | 6.286 | 7.532 | 6.284 | 11.100 | 15.932 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 990.072 | 968.401 | 970.344 | 964.275 | 947.414 | 1055.461 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 949.526 | 910.871 | 916.145 | 935.271 | 912.817 | 1015.830 | 986.545 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 916.721 | 926.075 | 919.576 | 909.628 | 927.827 | 963.328 | 994.836 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 906.219 | 901.986 | 925.583 | 900.952 | 923.932 | 975.801 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1086.592 | 1064.646 | 1079.505 | 1094.863 | 1086.868 | 1278.905 | 1152.700 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 959.117 | 943.818 | 938.103 | 959.919 | 977.172 | 1074.104 | 1013.525 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 937.528 | 932.887 | 924.664 | 936.592 | 917.901 | 959.896 | 995.682 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 9.477 | 7.260 | 8.083 | 7.046 | 10.326 | 19.409 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 8.084 | 6.244 | 7.555 | 7.030 | 9.129 | 15.211 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 268.289 | 268.876 | 288.912 | 283.194 | 271.762 | 301.164 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 272.935 | 261.571 | 261.784 | 277.841 | 262.643 | 288.606 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 275.873 | 269.278 | 265.018 | 264.496 | 277.781 | 293.723 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 257.822 | 273.675 | 277.766 | 275.709 | 264.890 | 295.864 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 285.603 | 284.484 | 275.625 | 283.252 | 291.890 | 305.993 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 294.326 | 284.791 | 286.688 | 275.037 | 286.195 | 309.464 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 279.770 | 270.507 | 280.915 | 260.360 | 267.887 | 270.844 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 9.219 | 7.205 | 8.387 | 6.720 | 10.110 | 20.609 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.232 | 6.375 | 7.368 | 6.498 | 9.252 | 15.432 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 31.758 | 31.774 | 31.802 | 31.516 | 34.322 | 52.522 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 30.819 | 30.853 | 31.516 | 31.053 | 33.249 | 51.584 | 59.851 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 31.641 | 31.717 | 31.938 | 31.650 | 33.960 | 53.546 | 65.290 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 29.920 | 29.333 | 29.648 | 29.607 | 31.790 | 42.427 | 59.864 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.628 | 13.998 | 13.950 | 13.920 | 19.349 | 23.696 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.278 | 13.311 | 13.427 | 13.233 | 18.422 | 22.646 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.758 | 13.367 | 13.831 | 13.792 | 18.545 | 24.316 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.527 | 12.576 | 12.305 | 12.676 | 18.212 | 21.025 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 725.740 | 743.154 | 741.352 | 742.557 | 725.261 | 827.920 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 704.109 | 735.939 | 714.197 | 735.850 | 729.311 | 788.280 | 770.320 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 737.842 | 728.704 | 732.482 | 709.474 | 721.449 | 826.904 | 795.481 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 702.040 | 732.156 | 742.228 | 730.376 | 719.580 | 739.693 | 781.449 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 211.906 | 209.562 | 208.988 | 206.080 | 218.843 | 224.767 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 209.681 | 214.051 | 213.175 | 207.254 | 215.783 | 226.491 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 212.500 | 220.041 | 188.912 | 204.883 | 216.681 | 221.305 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 214.358 | 210.180 | 188.779 | 199.206 | 219.375 | 226.314 | — |
