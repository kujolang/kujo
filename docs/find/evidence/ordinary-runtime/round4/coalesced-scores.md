| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 32/36 | 33/36 | 33/36 | 31/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 25/36 | 29/36 | 26/36 | 28/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 4/8 | 5/8 | 7/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.477 | 1.420 | 1.468 | 1.436 | 1.590 | 4.961 | — |
| Synthetic warm | kujo-source | all | 1 | 1.132 | 1.111 | 1.200 | 1.108 | 1.253 | 2.751 | 1.403 |
| Synthetic warm | kujo-source | extension | 1 | 1.137 | 1.116 | 1.149 | 1.120 | 1.253 | 3.128 | 1.520 |
| Synthetic warm | kujo-source | regex | 1 | 1.085 | 1.029 | 1.065 | 1.053 | 1.241 | 2.775 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.368 | 1.331 | 1.345 | 1.299 | 1.488 | 3.630 | 1.642 |
| Synthetic warm | kujo-source | sorted | 1 | 2.855 | 2.795 | 2.794 | 2.790 | 2.941 | 4.550 | 2.948 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.102 | 1.056 | 1.074 | 1.050 | 1.357 | 2.591 | 1.447 |
| Synthetic warm | kujo-source | first | 1 | 0.980 | 0.909 | 0.948 | 0.917 | 1.024 | 2.167 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.891 | 0.869 | 0.887 | 0.863 | 0.943 | 1.599 | — |
| Synthetic warm | kujo-source | default | 8 | 1.542 | 1.468 | 1.478 | 1.443 | 1.945 | 6.650 | — |
| Synthetic warm | kujo-source | all | 8 | 1.176 | 1.129 | 1.184 | 1.134 | 1.770 | 4.729 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.189 | 1.151 | 1.208 | 1.139 | 1.739 | 5.557 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.112 | 1.102 | 1.108 | 1.073 | 1.789 | 4.457 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.967 | 1.950 | 1.972 | 1.903 | 1.987 | 6.071 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.819 | 2.797 | 2.831 | 2.792 | 3.515 | 7.083 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.104 | 1.064 | 1.100 | 1.047 | 1.744 | 5.009 | — |
| Synthetic warm | kujo-source | first | 8 | 0.963 | 0.932 | 0.952 | 0.902 | 1.017 | 3.448 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.875 | 0.866 | 0.882 | 0.860 | 0.949 | 1.631 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.941 | 4.895 | 5.007 | 4.937 | 5.389 | 10.656 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.117 | 17.219 | 17.196 | 17.051 | 18.527 | 30.170 | 24.008 |
| Synthetic warm | generated-30000 | extension | 1 | 16.393 | 16.285 | 16.358 | 16.216 | 17.482 | 29.427 | 30.866 |
| Synthetic warm | generated-30000 | regex | 1 | 16.370 | 16.347 | 16.294 | 16.175 | 18.654 | 30.308 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 59.187 | 59.670 | 59.352 | 59.311 | 63.897 | 151.331 | 68.119 |
| Synthetic warm | generated-30000 | sorted | 1 | 25.862 | 25.973 | 25.920 | 25.849 | 27.426 | 37.924 | 30.907 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.649 | 15.636 | 15.665 | 15.532 | 17.680 | 25.900 | 27.470 |
| Synthetic warm | generated-30000 | first | 1 | 0.930 | 0.895 | 0.955 | 0.876 | 1.005 | 2.354 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.898 | 0.877 | 0.887 | 0.855 | 0.959 | 1.621 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.290 | 3.290 | 3.352 | 3.283 | 3.695 | 9.357 | — |
| Synthetic warm | generated-30000 | all | 8 | 7.873 | 7.712 | 7.823 | 7.638 | 8.837 | 17.219 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.215 | 7.178 | 7.420 | 7.186 | 8.117 | 15.938 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.438 | 7.238 | 7.325 | 7.274 | 8.742 | 16.034 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 20.696 | 20.797 | 20.599 | 20.318 | 23.880 | 47.781 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 17.300 | 17.743 | 17.694 | 18.167 | 19.215 | 25.310 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 6.824 | 6.965 | 6.829 | 6.861 | 7.993 | 14.209 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.931 | 0.907 | 0.932 | 0.899 | 1.021 | 3.226 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.881 | 0.867 | 0.894 | 0.834 | 0.927 | 1.581 | — |
| Synthetic cold | kujo-source | default | 1 | 17.428 | 13.768 | 15.210 | 13.940 | 19.093 | 29.550 | — |
| Synthetic cold | kujo-source | all | 1 | 10.121 | 9.325 | 10.064 | 8.819 | 11.223 | 19.306 | 11.776 |
| Synthetic cold | kujo-source | extension | 1 | 10.754 | 8.721 | 10.639 | 8.994 | 11.239 | 21.007 | 12.662 |
| Synthetic cold | kujo-source | regex | 1 | 10.487 | 9.036 | 10.139 | 8.782 | 11.553 | 24.941 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.780 | 10.015 | 11.323 | 9.942 | 12.725 | 22.763 | 13.120 |
| Synthetic cold | kujo-source | sorted | 1 | 18.714 | 18.447 | 18.052 | 18.331 | 19.229 | 26.916 | 18.445 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.188 | 9.424 | 10.068 | 8.704 | 11.700 | 20.502 | 12.367 |
| Synthetic cold | kujo-source | first | 1 | 8.170 | 6.853 | 8.067 | 6.953 | 9.599 | 21.030 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.937 | 5.698 | 5.942 | 5.825 | 8.472 | 14.079 | — |
| Synthetic cold | kujo-source | default | 8 | 14.093 | 11.959 | 12.975 | 12.077 | 13.602 | 32.801 | — |
| Synthetic cold | kujo-source | all | 8 | 10.702 | 8.562 | 10.727 | 9.443 | 11.332 | 25.424 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.095 | 9.402 | 10.357 | 8.694 | 11.135 | 22.982 | — |
| Synthetic cold | kujo-source | regex | 8 | 10.644 | 8.711 | 10.486 | 9.309 | 12.336 | 23.606 | — |
| Synthetic cold | kujo-source | metadata | 8 | 11.034 | 9.232 | 10.508 | 12.400 | 11.071 | 22.586 | — |
| Synthetic cold | kujo-source | sorted | 8 | 18.358 | 18.888 | 18.471 | 19.018 | 19.085 | 29.636 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.784 | 8.453 | 9.604 | 8.456 | 10.909 | 21.385 | — |
| Synthetic cold | kujo-source | first | 8 | 8.937 | 7.558 | 8.132 | 7.573 | 10.310 | 19.865 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.127 | 5.937 | 6.081 | 5.897 | 9.221 | 15.357 | — |
| Synthetic cold | generated-30000 | default | 1 | 55.932 | 56.242 | 55.959 | 65.550 | 57.379 | 72.548 | — |
| Synthetic cold | generated-30000 | all | 1 | 127.894 | 119.625 | 124.305 | 123.998 | 122.205 | 149.466 | 131.813 |
| Synthetic cold | generated-30000 | extension | 1 | 120.223 | 121.293 | 119.011 | 121.523 | 120.857 | 150.432 | 145.815 |
| Synthetic cold | generated-30000 | regex | 1 | 124.032 | 122.505 | 129.743 | 127.114 | 126.463 | 152.925 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 332.487 | 343.142 | 329.381 | 331.881 | 337.739 | 439.892 | 348.493 |
| Synthetic cold | generated-30000 | sorted | 1 | 140.236 | 141.748 | 144.647 | 139.077 | 142.496 | 165.248 | 148.845 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 120.944 | 117.846 | 122.831 | 115.019 | 128.353 | 141.507 | 135.986 |
| Synthetic cold | generated-30000 | first | 1 | 7.464 | 6.485 | 7.172 | 6.595 | 9.534 | 18.575 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.432 | 5.556 | 5.815 | 5.652 | 7.930 | 13.578 | — |
| Synthetic cold | generated-30000 | default | 8 | 26.507 | 24.192 | 25.654 | 25.063 | 26.309 | 39.964 | — |
| Synthetic cold | generated-30000 | all | 8 | 30.015 | 28.158 | 28.972 | 28.299 | 30.947 | 48.539 | — |
| Synthetic cold | generated-30000 | extension | 8 | 29.534 | 27.704 | 29.798 | 28.254 | 34.147 | 45.452 | — |
| Synthetic cold | generated-30000 | regex | 8 | 28.465 | 28.306 | 28.783 | 27.599 | 30.403 | 46.911 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 95.575 | 95.397 | 95.369 | 94.406 | 99.025 | 133.857 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 45.311 | 43.563 | 45.682 | 44.115 | 48.540 | 62.671 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 30.468 | 31.853 | 28.806 | 27.092 | 30.087 | 45.745 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.459 | 6.112 | 7.283 | 7.745 | 9.477 | 18.390 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.171 | 5.603 | 5.849 | 5.835 | 8.323 | 14.140 | — |
| Million entries warm | generated-1000000 | default | 1 | 110.005 | 110.217 | 110.317 | 110.545 | 123.208 | 218.740 | — |
| Million entries warm | generated-1000000 | all | 1 | 513.023 | 515.121 | 513.911 | 514.066 | 558.327 | 886.575 | 718.722 |
| Million entries warm | generated-1000000 | extension | 1 | 484.333 | 487.300 | 485.416 | 486.406 | 520.214 | 853.262 | 938.434 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 473.035 | 472.718 | 475.576 | 476.554 | 534.979 | 727.395 | 840.387 |
| Million entries warm | generated-1000000 | default | 8 | 42.883 | 42.730 | 43.254 | 42.858 | 49.307 | 99.108 | — |
| Million entries warm | generated-1000000 | all | 8 | 189.658 | 194.020 | 190.236 | 190.691 | 217.079 | 335.457 | — |
| Million entries warm | generated-1000000 | extension | 8 | 177.455 | 176.879 | 177.639 | 177.581 | 197.377 | 311.096 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 171.883 | 172.051 | 172.073 | 171.768 | 199.647 | 273.783 | — |
| Production warm | linux-6.12 | default | 1 | 78.487 | 78.752 | 78.821 | 78.949 | 82.682 | 140.150 | — |
| Production warm | linux-6.12 | all | 1 | 73.036 | 72.997 | 73.229 | 73.211 | 77.740 | 124.210 | 120.751 |
| Production warm | linux-6.12 | extension | 1 | 69.853 | 69.914 | 69.960 | 69.722 | 73.157 | 106.612 | 140.479 |
| Production warm | linux-6.12 | regex | 1 | 69.653 | 69.690 | 69.738 | 69.471 | 77.684 | 108.353 | — |
| Production warm | linux-6.12 | metadata | 1 | 198.049 | 197.876 | 196.815 | 197.233 | 214.378 | 440.095 | 256.452 |
| Production warm | linux-6.12 | sorted | 1 | 95.003 | 94.936 | 96.138 | 95.479 | 100.919 | 185.461 | 143.860 |
| Production warm | linux-6.12 | traversal-only | 1 | 69.785 | 69.893 | 69.914 | 69.720 | 76.436 | 104.270 | 133.348 |
| Production warm | linux-6.12 | first | 1 | 0.943 | 0.902 | 0.942 | 0.905 | 1.036 | 2.258 | — |
| Production warm | linux-6.12 | startup | 1 | 0.902 | 0.871 | 0.909 | 0.872 | 0.964 | 1.619 | — |
| Production warm | linux-6.12 | default | 8 | 29.674 | 29.643 | 29.744 | 29.451 | 33.465 | 56.742 | — |
| Production warm | linux-6.12 | all | 8 | 27.887 | 27.879 | 27.621 | 27.862 | 31.521 | 49.940 | — |
| Production warm | linux-6.12 | extension | 8 | 25.528 | 25.563 | 25.650 | 25.319 | 28.666 | 44.338 | — |
| Production warm | linux-6.12 | regex | 8 | 25.510 | 25.829 | 25.761 | 25.399 | 30.546 | 45.911 | — |
| Production warm | linux-6.12 | metadata | 8 | 67.980 | 67.784 | 67.319 | 67.597 | 76.352 | 150.427 | — |
| Production warm | linux-6.12 | sorted | 8 | 52.923 | 54.783 | 53.072 | 52.979 | 59.949 | 72.212 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 25.360 | 25.430 | 25.476 | 25.272 | 29.746 | 42.196 | — |
| Production warm | linux-6.12 | first | 8 | 0.952 | 0.929 | 0.966 | 0.910 | 1.049 | 3.176 | — |
| Production warm | linux-6.12 | startup | 8 | 0.891 | 0.907 | 0.887 | 0.862 | 0.974 | 1.634 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 55.279 | 55.328 | 55.036 | 55.128 | 60.200 | 97.786 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 46.579 | 46.326 | 46.568 | 45.953 | 47.367 | 73.204 | 83.908 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 44.641 | 44.717 | 44.884 | 44.753 | 45.376 | 63.199 | 91.612 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 44.759 | 45.040 | 44.676 | 45.134 | 46.613 | 64.292 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 84.557 | 84.242 | 84.693 | 85.029 | 88.592 | 178.909 | 124.975 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 55.262 | 55.866 | 55.259 | 55.113 | 56.386 | 78.776 | 90.616 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 44.700 | 44.731 | 45.104 | 45.177 | 46.358 | 62.464 | 88.274 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.949 | 0.920 | 0.941 | 0.917 | 1.021 | 2.241 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.886 | 0.867 | 0.887 | 0.867 | 0.937 | 1.597 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 22.195 | 21.947 | 22.276 | 22.138 | 25.748 | 40.126 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 17.699 | 18.067 | 17.951 | 17.997 | 19.662 | 29.841 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.765 | 16.687 | 16.729 | 16.435 | 18.714 | 27.532 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 16.505 | 17.024 | 16.778 | 16.515 | 19.120 | 28.357 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 30.789 | 30.819 | 31.222 | 30.839 | 34.726 | 63.899 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 27.842 | 28.000 | 27.298 | 27.540 | 30.728 | 37.827 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 16.754 | 17.075 | 16.652 | 16.586 | 18.631 | 26.929 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.934 | 0.922 | 0.937 | 0.903 | 1.025 | 3.381 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.901 | 0.864 | 0.889 | 0.859 | 0.931 | 1.572 | — |
| Production cold | linux-6.12 | default | 1 | 1126.596 | 1132.024 | 1144.524 | 1118.295 | 1129.938 | 1323.481 | — |
| Production cold | linux-6.12 | all | 1 | 1112.131 | 1125.124 | 1130.711 | 1135.199 | 1124.193 | 1230.737 | 1219.700 |
| Production cold | linux-6.12 | extension | 1 | 1106.803 | 1113.917 | 1094.212 | 1090.622 | 1101.976 | 1182.356 | 1176.996 |
| Production cold | linux-6.12 | regex | 1 | 1094.729 | 1103.873 | 1077.461 | 1080.595 | 1121.767 | 1168.910 | — |
| Production cold | linux-6.12 | metadata | 1 | 1677.461 | 1647.989 | 1642.039 | 1634.202 | 1670.421 | 2076.702 | 1732.829 |
| Production cold | linux-6.12 | sorted | 1 | 1160.362 | 1161.946 | 1176.467 | 1179.513 | 1219.997 | 1317.914 | 1266.814 |
| Production cold | linux-6.12 | traversal-only | 1 | 1132.798 | 1131.908 | 1110.261 | 1113.058 | 1133.263 | 1178.970 | 1218.254 |
| Production cold | linux-6.12 | first | 1 | 8.590 | 7.375 | 8.549 | 7.986 | 11.541 | 21.375 | — |
| Production cold | linux-6.12 | startup | 1 | 6.944 | 6.532 | 7.267 | 6.844 | 9.404 | 16.481 | — |
| Production cold | linux-6.12 | default | 8 | 314.884 | 304.170 | 304.205 | 315.556 | 312.909 | 356.133 | — |
| Production cold | linux-6.12 | all | 8 | 312.846 | 305.764 | 310.745 | 310.048 | 320.952 | 339.463 | — |
| Production cold | linux-6.12 | extension | 8 | 313.860 | 315.385 | 306.539 | 311.139 | 320.625 | 339.732 | — |
| Production cold | linux-6.12 | regex | 8 | 328.998 | 317.941 | 303.548 | 308.553 | 316.764 | 340.772 | — |
| Production cold | linux-6.12 | metadata | 8 | 346.047 | 343.877 | 352.941 | 344.747 | 360.849 | 431.918 | — |
| Production cold | linux-6.12 | sorted | 8 | 354.320 | 342.675 | 341.976 | 353.408 | 355.104 | 366.908 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 320.671 | 311.246 | 310.672 | 317.101 | 314.348 | 317.027 | — |
| Production cold | linux-6.12 | first | 8 | 8.028 | 6.857 | 7.770 | 6.970 | 9.195 | 19.526 | — |
| Production cold | linux-6.12 | startup | 8 | 6.179 | 6.044 | 6.283 | 5.762 | 8.271 | 14.455 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1037.515 | 1053.349 | 1045.831 | 1007.703 | 1044.855 | 1138.569 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 948.543 | 943.479 | 942.045 | 953.386 | 963.550 | 1056.307 | 984.918 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 952.286 | 946.376 | 952.582 | 935.064 | 956.963 | 975.166 | 1035.452 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 915.608 | 920.523 | 920.940 | 910.636 | 919.366 | 971.691 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1099.115 | 1085.746 | 1107.752 | 1116.597 | 1133.642 | 1280.565 | 1188.184 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 989.506 | 972.416 | 981.684 | 979.493 | 988.716 | 1074.291 | 1015.925 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 922.710 | 941.134 | 947.955 | 951.563 | 923.526 | 982.124 | 994.554 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 9.370 | 8.365 | 9.104 | 8.128 | 10.922 | 20.820 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.272 | 7.694 | 7.055 | 6.656 | 9.651 | 17.710 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 276.123 | 261.267 | 283.442 | 283.846 | 268.384 | 299.993 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 267.391 | 262.944 | 267.886 | 261.706 | 265.545 | 292.805 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 264.305 | 276.336 | 279.917 | 266.182 | 276.892 | 276.288 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 265.213 | 262.184 | 261.694 | 266.541 | 263.740 | 296.305 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 287.490 | 265.699 | 278.036 | 283.109 | 286.966 | 300.164 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 284.596 | 279.311 | 286.614 | 285.536 | 281.841 | 303.615 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 260.534 | 256.089 | 272.129 | 267.420 | 262.915 | 262.595 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 9.674 | 8.270 | 8.909 | 8.320 | 10.973 | 23.219 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.049 | 6.701 | 7.073 | 7.020 | 9.453 | 15.983 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 30.695 | 30.880 | 30.875 | 30.878 | 33.355 | 51.261 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 29.952 | 30.034 | 30.601 | 30.536 | 32.621 | 50.799 | 59.437 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 30.358 | 30.608 | 30.711 | 30.680 | 32.865 | 52.126 | 63.922 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 29.644 | 29.700 | 29.750 | 29.765 | 32.072 | 42.698 | 61.479 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 12.893 | 13.116 | 12.978 | 13.146 | 18.515 | 23.099 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 12.879 | 12.850 | 12.900 | 12.239 | 17.738 | 22.038 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 12.940 | 12.987 | 12.810 | 12.632 | 17.812 | 23.404 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.038 | 12.283 | 12.252 | 12.154 | 17.498 | 20.184 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 693.228 | 695.164 | 700.699 | 694.324 | 724.678 | 778.355 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 714.292 | 692.014 | 688.832 | 687.675 | 688.100 | 786.040 | 753.388 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 677.111 | 677.926 | 690.173 | 677.747 | 698.295 | 766.790 | 718.467 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 721.597 | 741.840 | 685.305 | 693.159 | 711.479 | 726.745 | 745.444 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 221.604 | 218.647 | 213.067 | 208.859 | 213.288 | 227.183 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 206.322 | 214.677 | 185.585 | 221.440 | 219.841 | 223.641 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 219.638 | 205.352 | 198.173 | 208.728 | 208.570 | 228.497 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 213.499 | 205.224 | 183.839 | 203.493 | 220.376 | 223.550 | — |
