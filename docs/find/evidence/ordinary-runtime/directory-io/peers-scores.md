| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 35/36 | 36/36 |
| Synthetic cold | 26/36 | 32/36 | 24/36 | 33/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 22/36 | 26/36 | 24/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 7/8 | 8/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.357 | 1.311 | 1.353 | 1.288 | 1.336 | 4.577 | — |
| Synthetic warm | kujo-source | all | 1 | 1.004 | 0.959 | 0.964 | 0.937 | 1.061 | 2.436 | 1.229 |
| Synthetic warm | kujo-source | extension | 1 | 0.985 | 0.954 | 0.955 | 0.955 | 1.080 | 2.714 | 1.219 |
| Synthetic warm | kujo-source | regex | 1 | 0.863 | 0.830 | 0.868 | 0.830 | 1.015 | 2.297 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.071 | 1.029 | 1.065 | 1.030 | 1.200 | 3.079 | 1.333 |
| Synthetic warm | kujo-source | sorted | 1 | 2.520 | 2.524 | 2.446 | 2.510 | 2.553 | 4.054 | 2.522 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.886 | 0.854 | 0.922 | 0.849 | 1.131 | 2.210 | 1.190 |
| Synthetic warm | kujo-source | first | 1 | 0.797 | 0.745 | 0.797 | 0.762 | 0.875 | 1.934 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.780 | 0.796 | 0.785 | 0.741 | 0.870 | 1.382 | — |
| Synthetic warm | kujo-source | default | 8 | 1.379 | 1.349 | 1.323 | 1.298 | 1.785 | 5.996 | — |
| Synthetic warm | kujo-source | all | 8 | 1.005 | 0.971 | 0.969 | 0.950 | 1.532 | 4.133 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.993 | 0.960 | 0.978 | 0.938 | 1.582 | 4.175 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.889 | 0.865 | 0.884 | 0.813 | 1.550 | 3.975 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.146 | 1.058 | 1.092 | 1.044 | 1.743 | 4.898 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.499 | 2.496 | 2.509 | 2.475 | 3.043 | 5.564 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.957 | 0.873 | 0.890 | 0.853 | 1.624 | 3.814 | — |
| Synthetic warm | kujo-source | first | 8 | 0.810 | 0.772 | 0.776 | 0.732 | 0.863 | 3.344 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.794 | 0.744 | 0.751 | 0.749 | 0.843 | 1.382 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.412 | 3.381 | 3.396 | 3.379 | 3.808 | 10.373 | — |
| Synthetic warm | generated-30000 | all | 1 | 11.075 | 11.068 | 11.052 | 11.053 | 12.370 | 24.517 | 15.840 |
| Synthetic warm | generated-30000 | extension | 1 | 10.339 | 10.579 | 10.634 | 10.545 | 11.466 | 24.015 | 22.989 |
| Synthetic warm | generated-30000 | regex | 1 | 10.497 | 10.908 | 10.652 | 10.543 | 12.931 | 25.910 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 39.052 | 39.282 | 39.415 | 39.618 | 42.320 | 79.917 | 44.099 |
| Synthetic warm | generated-30000 | sorted | 1 | 19.133 | 19.201 | 19.320 | 19.690 | 20.721 | 32.550 | 23.391 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 10.078 | 10.169 | 10.063 | 10.034 | 11.504 | 19.563 | 19.774 |
| Synthetic warm | generated-30000 | first | 1 | 0.775 | 0.748 | 0.784 | 0.719 | 0.848 | 2.064 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.846 | 0.803 | 0.800 | 0.755 | 0.897 | 1.457 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.742 | 2.772 | 2.891 | 2.839 | 3.371 | 8.697 | — |
| Synthetic warm | generated-30000 | all | 8 | 6.086 | 5.968 | 5.904 | 5.728 | 6.887 | 14.144 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.416 | 5.485 | 5.426 | 5.454 | 6.123 | 13.041 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.440 | 5.462 | 5.481 | 5.413 | 6.718 | 13.739 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 13.951 | 13.921 | 13.952 | 13.656 | 15.620 | 30.550 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.908 | 15.129 | 15.121 | 14.950 | 15.589 | 21.355 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.932 | 5.021 | 5.009 | 5.034 | 5.881 | 11.166 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.779 | 0.790 | 0.759 | 0.750 | 0.891 | 3.974 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.797 | 0.817 | 0.795 | 0.749 | 0.856 | 1.355 | — |
| Synthetic cold | kujo-source | default | 1 | 19.638 | 17.868 | 20.039 | 18.766 | 18.322 | 33.376 | — |
| Synthetic cold | kujo-source | all | 1 | 14.415 | 11.911 | 13.522 | 12.087 | 15.271 | 25.409 | 14.657 |
| Synthetic cold | kujo-source | extension | 1 | 14.295 | 12.567 | 14.248 | 13.172 | 15.757 | 28.293 | 15.046 |
| Synthetic cold | kujo-source | regex | 1 | 14.724 | 12.278 | 14.336 | 12.799 | 15.658 | 28.690 | — |
| Synthetic cold | kujo-source | metadata | 1 | 15.318 | 13.273 | 14.521 | 13.069 | 14.970 | 30.035 | 16.165 |
| Synthetic cold | kujo-source | sorted | 1 | 24.747 | 24.543 | 24.090 | 24.215 | 24.696 | 34.181 | 23.466 |
| Synthetic cold | kujo-source | traversal-only | 1 | 16.033 | 13.770 | 15.622 | 13.338 | 15.475 | 26.443 | 16.009 |
| Synthetic cold | kujo-source | first | 1 | 10.699 | 9.531 | 10.889 | 9.609 | 12.663 | 22.197 | — |
| Synthetic cold | kujo-source | startup | 1 | 9.220 | 8.164 | 8.995 | 8.393 | 10.719 | 18.002 | — |
| Synthetic cold | kujo-source | default | 8 | 19.217 | 17.238 | 21.183 | 18.105 | 17.152 | 34.080 | — |
| Synthetic cold | kujo-source | all | 8 | 13.858 | 12.190 | 15.112 | 12.595 | 13.912 | 26.341 | — |
| Synthetic cold | kujo-source | extension | 8 | 14.554 | 12.931 | 15.778 | 13.745 | 15.403 | 28.580 | — |
| Synthetic cold | kujo-source | regex | 8 | 16.394 | 12.622 | 15.586 | 12.980 | 15.288 | 28.487 | — |
| Synthetic cold | kujo-source | metadata | 8 | 14.916 | 12.876 | 16.146 | 13.754 | 14.398 | 28.485 | — |
| Synthetic cold | kujo-source | sorted | 8 | 25.555 | 23.944 | 23.834 | 24.042 | 24.442 | 33.994 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 15.090 | 13.391 | 15.680 | 13.755 | 14.522 | 26.907 | — |
| Synthetic cold | kujo-source | first | 8 | 10.398 | 8.898 | 10.328 | 8.974 | 11.355 | 22.293 | — |
| Synthetic cold | kujo-source | startup | 8 | 8.442 | 8.641 | 10.805 | 7.701 | 10.592 | 17.366 | — |
| Synthetic cold | generated-30000 | default | 1 | 73.803 | 74.479 | 74.090 | 72.585 | 74.271 | 93.167 | — |
| Synthetic cold | generated-30000 | all | 1 | 138.192 | 136.448 | 142.994 | 134.654 | 142.831 | 165.585 | 149.524 |
| Synthetic cold | generated-30000 | extension | 1 | 131.906 | 132.488 | 136.092 | 133.039 | 137.089 | 158.431 | 148.731 |
| Synthetic cold | generated-30000 | regex | 1 | 135.710 | 134.361 | 133.059 | 134.737 | 141.078 | 160.974 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 239.289 | 233.946 | 240.642 | 242.056 | 246.573 | 302.668 | 244.596 |
| Synthetic cold | generated-30000 | sorted | 1 | 148.363 | 151.360 | 153.076 | 148.397 | 150.504 | 175.285 | 154.623 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 142.464 | 142.036 | 143.873 | 138.638 | 148.019 | 176.803 | 151.038 |
| Synthetic cold | generated-30000 | first | 1 | 10.094 | 8.543 | 10.408 | 8.214 | 12.399 | 23.357 | — |
| Synthetic cold | generated-30000 | startup | 1 | 8.495 | 7.449 | 7.974 | 7.560 | 10.101 | 18.316 | — |
| Synthetic cold | generated-30000 | default | 8 | 52.912 | 49.220 | 50.881 | 51.663 | 47.823 | 65.024 | — |
| Synthetic cold | generated-30000 | all | 8 | 58.147 | 56.819 | 58.235 | 53.886 | 63.816 | 68.534 | — |
| Synthetic cold | generated-30000 | extension | 8 | 59.352 | 55.775 | 58.455 | 56.364 | 63.561 | 71.664 | — |
| Synthetic cold | generated-30000 | regex | 8 | 58.239 | 56.427 | 58.303 | 56.320 | 65.385 | 81.059 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 75.813 | 77.009 | 78.292 | 74.456 | 91.011 | 110.553 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 76.218 | 71.881 | 76.533 | 70.981 | 80.522 | 83.599 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 61.539 | 57.004 | 59.081 | 57.795 | 64.583 | 76.267 | — |
| Synthetic cold | generated-30000 | first | 8 | 10.607 | 9.223 | 10.868 | 9.415 | 11.878 | 24.029 | — |
| Synthetic cold | generated-30000 | startup | 8 | 8.691 | 7.603 | 8.184 | 7.452 | 10.979 | 18.410 | — |
| Million entries warm | generated-1000000 | default | 1 | 74.618 | 74.745 | 74.382 | 74.848 | 82.882 | 234.301 | — |
| Million entries warm | generated-1000000 | all | 1 | 446.784 | 436.942 | 437.033 | 446.719 | 466.610 | 825.418 | 586.190 |
| Million entries warm | generated-1000000 | extension | 1 | 319.478 | 319.277 | 320.904 | 323.320 | 341.393 | 707.672 | 717.483 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 308.064 | 310.665 | 309.128 | 309.901 | 350.024 | 553.473 | 615.574 |
| Million entries warm | generated-1000000 | default | 8 | 31.469 | 32.077 | 30.905 | 31.015 | 36.317 | 103.301 | — |
| Million entries warm | generated-1000000 | all | 8 | 238.006 | 228.579 | 238.226 | 237.989 | 257.616 | 367.332 | — |
| Million entries warm | generated-1000000 | extension | 8 | 126.072 | 127.596 | 126.487 | 126.793 | 140.172 | 258.613 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 118.918 | 120.853 | 119.211 | 118.217 | 139.005 | 213.679 | — |
| Production warm | linux-6.12 | default | 1 | 59.668 | 59.557 | 59.234 | 59.584 | 67.053 | 129.729 | — |
| Production warm | linux-6.12 | all | 1 | 50.374 | 50.489 | 50.656 | 52.181 | 54.401 | 109.367 | 80.239 |
| Production warm | linux-6.12 | extension | 1 | 47.783 | 47.604 | 47.976 | 48.187 | 50.099 | 79.798 | 97.483 |
| Production warm | linux-6.12 | regex | 1 | 47.197 | 47.572 | 47.421 | 47.671 | 54.608 | 82.237 | — |
| Production warm | linux-6.12 | metadata | 1 | 131.645 | 132.022 | 132.061 | 132.086 | 142.557 | 286.239 | 162.404 |
| Production warm | linux-6.12 | sorted | 1 | 69.669 | 69.641 | 70.531 | 70.579 | 74.315 | 118.342 | 99.511 |
| Production warm | linux-6.12 | traversal-only | 1 | 47.285 | 47.344 | 47.422 | 47.559 | 52.676 | 77.390 | 90.482 |
| Production warm | linux-6.12 | first | 1 | 0.754 | 0.754 | 0.756 | 0.738 | 0.852 | 1.966 | — |
| Production warm | linux-6.12 | startup | 1 | 0.775 | 0.765 | 0.803 | 0.771 | 0.819 | 1.337 | — |
| Production warm | linux-6.12 | default | 8 | 22.196 | 21.897 | 21.623 | 22.046 | 24.623 | 45.560 | — |
| Production warm | linux-6.12 | all | 8 | 20.434 | 20.291 | 20.752 | 20.217 | 23.051 | 39.180 | — |
| Production warm | linux-6.12 | extension | 8 | 18.617 | 18.390 | 18.437 | 18.710 | 21.243 | 36.066 | — |
| Production warm | linux-6.12 | regex | 8 | 18.573 | 18.619 | 18.333 | 18.619 | 22.416 | 37.266 | — |
| Production warm | linux-6.12 | metadata | 8 | 48.285 | 48.010 | 53.695 | 49.404 | 59.729 | 102.245 | — |
| Production warm | linux-6.12 | sorted | 8 | 45.015 | 43.529 | 45.452 | 44.900 | 48.242 | 61.019 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 18.433 | 18.599 | 18.205 | 18.468 | 21.997 | 32.811 | — |
| Production warm | linux-6.12 | first | 8 | 0.766 | 0.760 | 0.767 | 0.759 | 0.917 | 2.832 | — |
| Production warm | linux-6.12 | startup | 8 | 0.788 | 0.787 | 0.782 | 0.813 | 0.841 | 1.405 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 42.867 | 42.624 | 43.024 | 43.131 | 43.406 | 79.593 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 31.056 | 30.894 | 30.715 | 30.941 | 32.116 | 58.925 | 50.033 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 29.666 | 29.690 | 29.749 | 29.944 | 30.609 | 44.810 | 58.570 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 29.793 | 29.952 | 29.536 | 29.372 | 31.845 | 45.668 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 56.395 | 56.103 | 56.258 | 56.278 | 59.212 | 120.098 | 76.527 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 39.417 | 39.058 | 39.890 | 39.405 | 40.638 | 67.846 | 57.375 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 29.601 | 29.452 | 29.642 | 29.435 | 30.986 | 43.601 | 54.999 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.809 | 0.819 | 0.832 | 0.789 | 0.884 | 2.009 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.792 | 0.806 | 0.787 | 0.748 | 0.847 | 1.423 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 19.104 | 19.015 | 19.066 | 18.978 | 20.135 | 35.126 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 12.695 | 12.816 | 12.868 | 12.738 | 14.905 | 22.640 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.847 | 12.214 | 11.760 | 11.854 | 12.984 | 21.396 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 11.682 | 11.708 | 11.722 | 11.624 | 13.362 | 21.540 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 21.660 | 21.705 | 21.403 | 21.320 | 24.617 | 42.996 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 21.336 | 21.259 | 21.722 | 22.079 | 23.052 | 30.194 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 11.516 | 11.540 | 11.494 | 11.524 | 13.258 | 20.456 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.798 | 0.794 | 0.798 | 0.761 | 0.901 | 3.235 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.812 | 0.788 | 0.781 | 0.754 | 0.867 | 1.384 | — |
| Production cold | linux-6.12 | default | 1 | 1205.834 | 1226.904 | 1271.071 | 1273.624 | 1211.178 | 1408.263 | — |
| Production cold | linux-6.12 | all | 1 | 1178.136 | 1154.112 | 1118.086 | 1150.192 | 1157.457 | 1272.643 | 1187.293 |
| Production cold | linux-6.12 | extension | 1 | 1141.172 | 1174.952 | 1131.619 | 1141.426 | 1195.356 | 1190.634 | 1182.578 |
| Production cold | linux-6.12 | regex | 1 | 1137.390 | 1123.867 | 1155.602 | 1108.534 | 1125.683 | 1172.873 | — |
| Production cold | linux-6.12 | metadata | 1 | 1437.766 | 1439.839 | 1414.836 | 1421.731 | 1423.128 | 1687.410 | 1479.032 |
| Production cold | linux-6.12 | sorted | 1 | 1179.224 | 1190.244 | 1189.420 | 1205.480 | 1187.133 | 1282.963 | 1243.615 |
| Production cold | linux-6.12 | traversal-only | 1 | 1148.397 | 1170.467 | 1144.324 | 1148.354 | 1163.879 | 1210.502 | 1221.474 |
| Production cold | linux-6.12 | first | 1 | 10.051 | 8.663 | 10.195 | 9.233 | 11.904 | 22.464 | — |
| Production cold | linux-6.12 | startup | 1 | 8.007 | 7.354 | 7.897 | 7.307 | 10.267 | 16.905 | — |
| Production cold | linux-6.12 | default | 8 | 377.859 | 376.181 | 378.039 | 375.478 | 378.891 | 414.536 | — |
| Production cold | linux-6.12 | all | 8 | 376.421 | 373.614 | 375.907 | 373.861 | 376.527 | 386.430 | — |
| Production cold | linux-6.12 | extension | 8 | 376.226 | 373.694 | 375.597 | 374.503 | 377.691 | 386.770 | — |
| Production cold | linux-6.12 | regex | 8 | 376.719 | 374.384 | 375.753 | 373.653 | 376.950 | 386.378 | — |
| Production cold | linux-6.12 | metadata | 8 | 380.818 | 384.569 | 378.354 | 378.288 | 382.278 | 400.705 | — |
| Production cold | linux-6.12 | sorted | 8 | 403.758 | 400.550 | 401.356 | 400.905 | 402.401 | 411.391 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 378.221 | 374.591 | 378.395 | 376.087 | 375.657 | 385.749 | — |
| Production cold | linux-6.12 | first | 8 | 9.832 | 8.359 | 9.753 | 8.235 | 11.227 | 22.134 | — |
| Production cold | linux-6.12 | startup | 8 | 8.004 | 7.210 | 7.789 | 7.455 | 10.183 | 16.592 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1012.051 | 966.311 | 978.537 | 985.844 | 961.726 | 1036.251 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 994.437 | 1007.877 | 1005.471 | 990.357 | 1005.410 | 1064.497 | 1026.446 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 979.082 | 963.417 | 980.519 | 969.669 | 978.615 | 1027.652 | 1010.817 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1018.837 | 1031.765 | 1032.421 | 971.921 | 1017.914 | 1048.187 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1037.192 | 1045.089 | 1062.475 | 1019.799 | 1057.275 | 1173.380 | 1081.311 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 993.441 | 985.911 | 985.352 | 984.431 | 991.981 | 1031.673 | 972.695 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 958.707 | 948.911 | 943.189 | 941.775 | 927.428 | 948.880 | 958.705 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 11.000 | 10.040 | 10.612 | 9.500 | 12.760 | 23.341 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 9.120 | 8.487 | 9.041 | 8.559 | 11.326 | 18.577 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 328.048 | 326.625 | 328.313 | 325.570 | 321.375 | 333.216 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 319.398 | 315.528 | 316.265 | 315.420 | 320.963 | 326.062 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 319.657 | 317.254 | 315.777 | 308.929 | 318.461 | 329.561 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 320.299 | 313.504 | 315.565 | 315.353 | 316.476 | 329.477 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 318.759 | 317.250 | 315.362 | 317.825 | 319.704 | 332.885 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 332.489 | 329.005 | 326.099 | 330.428 | 334.088 | 342.563 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 318.634 | 315.479 | 318.593 | 317.033 | 317.259 | 328.841 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 11.037 | 9.051 | 10.601 | 9.153 | 12.128 | 23.606 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 8.783 | 7.911 | 8.797 | 7.798 | 10.850 | 17.618 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 18.590 | 18.738 | 18.213 | 17.380 | 19.916 | 37.885 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 17.225 | 17.708 | 17.830 | 17.721 | 19.504 | 37.261 | 32.333 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 19.302 | 19.357 | 19.631 | 19.381 | 21.071 | 39.487 | 38.243 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 19.329 | 19.587 | 19.131 | 19.202 | 21.224 | 29.610 | 36.648 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.032 | 9.816 | 9.883 | 9.709 | 14.194 | 18.285 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 9.602 | 9.368 | 9.472 | 9.565 | 13.068 | 17.650 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.460 | 9.383 | 9.404 | 9.549 | 13.152 | 18.468 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 8.308 | 8.475 | 8.381 | 8.620 | 12.502 | 15.111 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 793.844 | 799.372 | 800.183 | 795.369 | 805.909 | 876.673 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 749.120 | 727.075 | 727.631 | 719.148 | 730.294 | 796.128 | 746.660 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 741.343 | 733.135 | 728.535 | 715.270 | 757.980 | 791.740 | 758.089 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 725.646 | 747.205 | 729.681 | 737.054 | 730.644 | 754.268 | 764.031 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 252.005 | 251.407 | 244.004 | 241.318 | 259.189 | 269.817 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 244.890 | 240.210 | 244.872 | 246.487 | 249.528 | 259.066 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 252.185 | 249.171 | 249.704 | 248.395 | 258.889 | 266.829 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 247.022 | 243.670 | 244.431 | 244.845 | 255.604 | 264.126 | — |
