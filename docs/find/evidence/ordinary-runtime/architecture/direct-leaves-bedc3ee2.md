| Matrix | kujo vs Blood | fd vs Blood | Baseline kujo vs Blood | Baseline fd vs Blood | kujo vs paired | fd vs paired |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm | 8/36 | 32/36 | 6/36 | 34/36 | 18/36 | 15/36 |
| Synthetic, cold | 0/36 | 6/36 | 0/36 | 3/36 | 25/36 | 31/36 |
| Million entries, warm | 8/8 | 8/8 | 8/8 | 8/8 | 4/8 | 2/8 |
| Linux / Kubernetes, warm | 26/36 | 34/36 | 25/36 | 35/36 | 20/36 | 17/36 |
| Linux / Kubernetes, cold | 4/36 | 18/36 | 2/36 | 14/36 | 20/36 | 20/36 |

| Corpus | Workload | Workers | kujo (ms) | Kujo fd (ms) | Baseline kujo (ms) | Baseline fd (ms) | Blood (ms) | Upstream fd (ms) | find (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm / kujo-source | default | 1 | 2.604 | 1.383 | 2.483 | 1.329 | 1.256 | 4.497 | — |
| Synthetic, warm / kujo-source | all | 1 | 2.204 | 0.997 | 2.176 | 1.022 | 1.070 | 2.643 | 1.177 |
| Synthetic, warm / kujo-source | extension | 1 | 2.199 | 1.016 | 2.151 | 1.006 | 1.046 | 2.707 | 1.246 |
| Synthetic, warm / kujo-source | regex | 1 | 2.215 | 1.028 | 2.179 | 1.037 | 1.104 | 2.534 | — |
| Synthetic, warm / kujo-source | metadata | 1 | 2.303 | 1.105 | 2.312 | 1.114 | 1.175 | 2.992 | 1.266 |
| Synthetic, warm / kujo-source | sorted | 1 | 3.676 | 2.395 | 3.684 | 2.499 | 2.540 | 3.899 | 2.453 |
| Synthetic, warm / kujo-source | traversal-only | 1 | 2.154 | 0.945 | 2.139 | 0.971 | 1.105 | 2.318 | 1.167 |
| Synthetic, warm / kujo-source | first | 1 | 1.949 | 0.842 | 1.904 | 0.814 | 0.856 | 1.889 | — |
| Synthetic, warm / kujo-source | startup | 1 | 1.934 | 0.804 | 1.829 | 0.789 | 0.807 | 1.412 | — |
| Synthetic, warm / kujo-source | default | 8 | 2.994 | 1.731 | 2.869 | 1.778 | 1.706 | 5.337 | — |
| Synthetic, warm / kujo-source | all | 8 | 2.609 | 1.456 | 2.651 | 1.403 | 1.552 | 4.056 | — |
| Synthetic, warm / kujo-source | extension | 8 | 2.654 | 1.483 | 2.595 | 1.400 | 1.494 | 5.097 | — |
| Synthetic, warm / kujo-source | regex | 8 | 2.649 | 1.438 | 2.736 | 1.488 | 1.526 | 4.105 | — |
| Synthetic, warm / kujo-source | metadata | 8 | 2.822 | 1.530 | 2.774 | 1.481 | 1.585 | 4.734 | — |
| Synthetic, warm / kujo-source | sorted | 8 | 4.215 | 2.940 | 4.134 | 2.909 | 2.925 | 6.353 | — |
| Synthetic, warm / kujo-source | traversal-only | 8 | 2.658 | 1.465 | 2.528 | 1.322 | 1.496 | 3.960 | — |
| Synthetic, warm / kujo-source | first | 8 | 2.029 | 0.866 | 2.071 | 0.865 | 0.909 | 3.192 | — |
| Synthetic, warm / kujo-source | startup | 8 | 1.907 | 0.774 | 1.935 | 0.791 | 0.797 | 1.405 | — |
| Synthetic, warm / generated-30000 | default | 1 | 4.741 | 3.543 | 4.805 | 3.519 | 3.914 | 10.354 | — |
| Synthetic, warm / generated-30000 | all | 1 | 12.116 | 11.276 | 12.429 | 10.970 | 12.289 | 23.758 | 15.304 |
| Synthetic, warm / generated-30000 | extension | 1 | 11.974 | 10.698 | 11.939 | 10.600 | 11.501 | 22.852 | 22.199 |
| Synthetic, warm / generated-30000 | regex | 1 | 11.873 | 10.713 | 11.992 | 10.723 | 12.886 | 24.185 | — |
| Synthetic, warm / generated-30000 | metadata | 1 | 36.614 | 35.167 | 36.682 | 35.166 | 38.642 | 75.009 | 40.431 |
| Synthetic, warm / generated-30000 | sorted | 1 | 20.304 | 19.329 | 20.607 | 18.795 | 20.324 | 31.231 | 22.852 |
| Synthetic, warm / generated-30000 | traversal-only | 1 | 11.453 | 10.293 | 11.510 | 10.186 | 11.979 | 19.481 | 18.930 |
| Synthetic, warm / generated-30000 | first | 1 | 1.911 | 0.825 | 1.897 | 0.841 | 0.871 | 2.056 | — |
| Synthetic, warm / generated-30000 | startup | 1 | 1.912 | 0.808 | 1.791 | 0.782 | 0.804 | 1.408 | — |
| Synthetic, warm / generated-30000 | default | 8 | 3.949 | 2.711 | 4.035 | 2.810 | 3.105 | 8.350 | — |
| Synthetic, warm / generated-30000 | all | 8 | 7.280 | 6.203 | 7.414 | 6.130 | 7.344 | 15.232 | — |
| Synthetic, warm / generated-30000 | extension | 8 | 7.061 | 5.792 | 7.287 | 5.958 | 6.557 | 14.423 | — |
| Synthetic, warm / generated-30000 | regex | 8 | 7.366 | 6.180 | 7.037 | 5.683 | 7.252 | 14.484 | — |
| Synthetic, warm / generated-30000 | metadata | 8 | 16.118 | 14.837 | 15.901 | 14.685 | 16.955 | 33.378 | — |
| Synthetic, warm / generated-30000 | sorted | 8 | 16.036 | 14.974 | 15.842 | 14.961 | 16.272 | 23.793 | — |
| Synthetic, warm / generated-30000 | traversal-only | 8 | 6.483 | 5.288 | 6.560 | 5.799 | 6.445 | 12.376 | — |
| Synthetic, warm / generated-30000 | first | 8 | 1.985 | 0.841 | 2.001 | 0.849 | 0.927 | 2.809 | — |
| Synthetic, warm / generated-30000 | startup | 8 | 1.848 | 0.787 | 1.893 | 0.789 | 0.798 | 1.413 | — |
| Synthetic, cold / kujo-source | default | 1 | 37.044 | 18.772 | 37.546 | 19.701 | 16.306 | 31.212 | — |
| Synthetic, cold / kujo-source | all | 1 | 30.903 | 15.008 | 31.881 | 15.777 | 13.493 | 23.821 | 12.607 |
| Synthetic, cold / kujo-source | extension | 1 | 31.283 | 14.987 | 32.112 | 16.321 | 13.667 | 26.134 | 13.540 |
| Synthetic, cold / kujo-source | regex | 1 | 32.981 | 16.425 | 33.641 | 17.663 | 13.328 | 26.368 | — |
| Synthetic, cold / kujo-source | metadata | 1 | 31.698 | 15.708 | 32.036 | 16.647 | 13.700 | 26.676 | 14.005 |
| Synthetic, cold / kujo-source | sorted | 1 | 37.222 | 22.716 | 36.872 | 23.077 | 21.508 | 30.957 | 19.426 |
| Synthetic, cold / kujo-source | traversal-only | 1 | 33.173 | 16.278 | 32.281 | 16.215 | 13.838 | 26.122 | 12.834 |
| Synthetic, cold / kujo-source | first | 1 | 28.181 | 12.697 | 29.450 | 14.045 | 10.688 | 20.670 | — |
| Synthetic, cold / kujo-source | startup | 1 | 19.318 | 9.358 | 20.185 | 10.240 | 9.502 | 17.995 | — |
| Synthetic, cold / kujo-source | default | 8 | 36.826 | 18.388 | 36.923 | 18.920 | 15.536 | 32.829 | — |
| Synthetic, cold / kujo-source | all | 8 | 30.903 | 14.687 | 32.017 | 15.160 | 12.890 | 23.537 | — |
| Synthetic, cold / kujo-source | extension | 8 | 32.433 | 15.945 | 31.312 | 15.456 | 13.519 | 26.572 | — |
| Synthetic, cold / kujo-source | regex | 8 | 33.593 | 16.074 | 33.469 | 17.136 | 12.502 | 27.092 | — |
| Synthetic, cold / kujo-source | metadata | 8 | 32.882 | 15.790 | 32.297 | 15.916 | 13.320 | 28.370 | — |
| Synthetic, cold / kujo-source | sorted | 8 | 37.818 | 22.648 | 37.092 | 22.726 | 20.713 | 31.695 | — |
| Synthetic, cold / kujo-source | traversal-only | 8 | 32.934 | 15.343 | 33.112 | 15.791 | 13.167 | 25.524 | — |
| Synthetic, cold / kujo-source | first | 8 | 28.371 | 12.756 | 27.806 | 13.349 | 10.874 | 21.797 | — |
| Synthetic, cold / kujo-source | startup | 8 | 19.745 | 9.368 | 20.059 | 10.207 | 9.446 | 18.209 | — |
| Synthetic, cold / generated-30000 | default | 1 | 82.459 | 65.111 | 82.915 | 64.931 | 61.437 | 81.430 | — |
| Synthetic, cold / generated-30000 | all | 1 | 129.122 | 115.685 | 130.215 | 119.111 | 113.484 | 139.209 | 115.620 |
| Synthetic, cold / generated-30000 | extension | 1 | 133.936 | 112.762 | 134.350 | 117.243 | 116.796 | 142.581 | 126.771 |
| Synthetic, cold / generated-30000 | regex | 1 | 142.613 | 117.611 | 133.765 | 119.409 | 116.964 | 142.175 | — |
| Synthetic, cold / generated-30000 | metadata | 1 | 233.420 | 223.519 | 240.610 | 216.738 | 230.028 | 284.883 | 228.235 |
| Synthetic, cold / generated-30000 | sorted | 1 | 150.815 | 130.291 | 152.010 | 130.835 | 128.864 | 158.321 | 131.685 |
| Synthetic, cold / generated-30000 | traversal-only | 1 | 132.791 | 113.959 | 138.260 | 116.473 | 118.301 | 135.583 | 123.413 |
| Synthetic, cold / generated-30000 | first | 1 | 28.317 | 12.497 | 29.261 | 13.624 | 11.035 | 22.460 | — |
| Synthetic, cold / generated-30000 | startup | 1 | 19.664 | 9.288 | 20.710 | 10.045 | 9.543 | 18.071 | — |
| Synthetic, cold / generated-30000 | default | 8 | 47.651 | 29.553 | 49.913 | 30.670 | 27.814 | 45.150 | — |
| Synthetic, cold / generated-30000 | all | 8 | 50.373 | 34.494 | 53.265 | 35.532 | 29.570 | 46.613 | — |
| Synthetic, cold / generated-30000 | extension | 8 | 50.582 | 32.586 | 51.885 | 34.121 | 28.976 | 49.344 | — |
| Synthetic, cold / generated-30000 | regex | 8 | 51.131 | 33.727 | 52.304 | 35.001 | 30.321 | 49.854 | — |
| Synthetic, cold / generated-30000 | metadata | 8 | 87.565 | 72.632 | 90.631 | 71.998 | 72.030 | 102.767 | — |
| Synthetic, cold / generated-30000 | sorted | 8 | 65.102 | 46.082 | 63.013 | 47.511 | 43.398 | 59.151 | — |
| Synthetic, cold / generated-30000 | traversal-only | 8 | 50.592 | 33.208 | 50.380 | 34.217 | 30.389 | 51.738 | — |
| Synthetic, cold / generated-30000 | first | 8 | 28.773 | 12.364 | 29.366 | 13.718 | 10.688 | 23.481 | — |
| Synthetic, cold / generated-30000 | startup | 8 | 21.051 | 10.163 | 20.692 | 10.350 | 9.755 | 17.786 | — |
| Million entries, warm / generated-1000000 | default | 1 | 71.485 | 70.047 | 84.017 | 96.978 | 108.156 | 272.311 | — |
| Million entries, warm / generated-1000000 | all | 1 | 315.499 | 314.402 | 315.087 | 312.434 | 359.379 | 693.160 | 448.367 |
| Million entries, warm / generated-1000000 | extension | 1 | 304.689 | 302.705 | 304.196 | 302.675 | 326.112 | 682.075 | 670.953 |
| Million entries, warm / generated-1000000 | traversal-only | 1 | 289.210 | 288.932 | 290.109 | 290.040 | 342.802 | 527.837 | 557.816 |
| Million entries, warm / generated-1000000 | default | 8 | 33.074 | 31.864 | 33.400 | 31.485 | 39.481 | 109.096 | — |
| Million entries, warm / generated-1000000 | all | 8 | 139.395 | 138.743 | 138.044 | 137.486 | 167.363 | 292.602 | — |
| Million entries, warm / generated-1000000 | extension | 8 | 135.711 | 131.923 | 131.572 | 130.774 | 155.192 | 288.965 | — |
| Million entries, warm / generated-1000000 | traversal-only | 8 | 126.052 | 125.184 | 126.257 | 124.744 | 157.936 | 238.899 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 1 | 52.061 | 52.043 | 52.084 | 51.062 | 54.522 | 110.764 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 1 | 47.026 | 45.859 | 46.815 | 45.523 | 50.442 | 105.441 | 71.568 |
| Linux / Kubernetes, warm / linux-6.12 | extension | 1 | 45.251 | 44.146 | 45.292 | 44.299 | 46.829 | 76.235 | 91.244 |
| Linux / Kubernetes, warm / linux-6.12 | regex | 1 | 44.794 | 43.997 | 44.657 | 43.595 | 50.823 | 77.621 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 1 | 117.017 | 116.052 | 117.610 | 117.287 | 126.571 | 258.211 | 146.368 |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 1 | 67.502 | 67.175 | 68.583 | 66.667 | 70.614 | 118.932 | 90.790 |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 1 | 44.709 | 43.585 | 44.716 | 43.436 | 49.264 | 73.630 | 82.777 |
| Linux / Kubernetes, warm / linux-6.12 | first | 1 | 2.025 | 0.855 | 2.093 | 0.870 | 0.935 | 2.084 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 1 | 1.867 | 0.819 | 1.881 | 0.818 | 0.840 | 1.399 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 8 | 23.699 | 22.327 | 23.416 | 22.014 | 26.086 | 47.796 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 8 | 21.561 | 20.262 | 21.638 | 20.144 | 24.478 | 41.374 | — |
| Linux / Kubernetes, warm / linux-6.12 | extension | 8 | 20.194 | 18.775 | 20.242 | 18.874 | 22.190 | 37.625 | — |
| Linux / Kubernetes, warm / linux-6.12 | regex | 8 | 20.246 | 18.995 | 19.975 | 18.737 | 23.998 | 39.355 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 8 | 48.781 | 47.241 | 49.775 | 47.901 | 55.276 | 104.737 | — |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 8 | 45.380 | 44.450 | 44.691 | 44.420 | 47.867 | 62.301 | — |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 8 | 19.830 | 18.666 | 19.739 | 18.423 | 23.046 | 35.109 | — |
| Linux / Kubernetes, warm / linux-6.12 | first | 8 | 2.005 | 0.844 | 2.002 | 0.876 | 0.917 | 3.159 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 8 | 1.868 | 0.762 | 1.893 | 0.803 | 0.804 | 1.360 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 1 | 41.446 | 40.145 | 42.500 | 40.528 | 42.457 | 81.322 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 1 | 29.213 | 27.845 | 29.205 | 28.168 | 29.378 | 52.714 | 46.082 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 1 | 28.330 | 27.055 | 28.146 | 27.147 | 27.583 | 41.707 | 53.841 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 1 | 27.950 | 26.807 | 27.879 | 26.854 | 29.150 | 42.539 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 1 | 49.972 | 49.040 | 50.328 | 49.315 | 52.585 | 117.025 | 67.749 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 1 | 37.330 | 36.074 | 37.366 | 35.910 | 37.470 | 59.061 | 53.048 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 1 | 28.424 | 27.237 | 28.266 | 27.122 | 28.830 | 41.488 | 50.822 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 1 | 2.085 | 0.910 | 2.103 | 0.893 | 0.909 | 2.054 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 1 | 1.990 | 0.898 | 2.066 | 0.865 | 0.852 | 1.462 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 8 | 22.539 | 20.326 | 22.181 | 20.619 | 22.093 | 38.115 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 8 | 15.158 | 13.787 | 15.495 | 14.190 | 16.165 | 25.184 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 8 | 13.863 | 12.536 | 13.913 | 12.605 | 14.234 | 22.635 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 8 | 14.659 | 12.925 | 14.178 | 12.783 | 15.092 | 24.006 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 8 | 23.256 | 21.955 | 23.124 | 21.762 | 24.974 | 45.100 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 8 | 23.648 | 22.913 | 24.344 | 22.964 | 25.929 | 32.517 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 8 | 14.079 | 12.644 | 13.959 | 12.673 | 14.168 | 22.278 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 8 | 2.219 | 0.950 | 2.182 | 0.940 | 1.009 | 3.396 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 8 | 2.100 | 0.915 | 2.119 | 0.885 | 0.989 | 1.621 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 1 | 927.516 | 930.325 | 960.652 | 916.205 | 927.092 | 1063.444 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 1 | 944.510 | 916.124 | 954.650 | 927.098 | 938.336 | 1043.233 | 953.331 |
| Linux / Kubernetes, cold / linux-6.12 | extension | 1 | 926.837 | 901.111 | 913.611 | 923.245 | 893.127 | 941.834 | 942.561 |
| Linux / Kubernetes, cold / linux-6.12 | regex | 1 | 914.618 | 901.901 | 916.011 | 922.312 | 905.013 | 955.776 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 1 | 1187.272 | 1176.976 | 1179.027 | 1199.366 | 1190.166 | 1472.100 | 1219.139 |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 1 | 954.987 | 949.788 | 959.946 | 941.017 | 953.710 | 1042.478 | 972.280 |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 1 | 927.413 | 912.252 | 917.607 | 907.257 | 905.059 | 957.806 | 934.700 |
| Linux / Kubernetes, cold / linux-6.12 | first | 1 | 28.701 | 12.514 | 28.685 | 14.308 | 11.021 | 21.914 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 1 | 19.820 | 9.381 | 21.839 | 11.282 | 9.627 | 18.059 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 8 | 333.615 | 314.789 | 319.043 | 312.836 | 316.554 | 352.964 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 8 | 321.530 | 312.024 | 320.585 | 314.762 | 310.231 | 326.347 | — |
| Linux / Kubernetes, cold / linux-6.12 | extension | 8 | 333.938 | 329.038 | 324.425 | 314.097 | 316.814 | 324.706 | — |
| Linux / Kubernetes, cold / linux-6.12 | regex | 8 | 326.584 | 312.998 | 346.593 | 310.534 | 326.625 | 325.692 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 8 | 336.964 | 327.744 | 341.711 | 329.995 | 334.133 | 353.420 | — |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 8 | 363.673 | 338.006 | 366.721 | 329.179 | 340.731 | 364.978 | — |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 8 | 338.424 | 310.615 | 323.714 | 303.871 | 318.570 | 321.333 | — |
| Linux / Kubernetes, cold / linux-6.12 | first | 8 | 29.349 | 12.958 | 29.242 | 14.076 | 10.974 | 22.844 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 8 | 19.956 | 9.295 | 20.505 | 10.613 | 9.752 | 17.879 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 1 | 811.069 | 802.025 | 821.290 | 807.310 | 773.482 | 880.452 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 1 | 763.184 | 768.718 | 783.233 | 777.467 | 767.390 | 875.366 | 781.778 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 1 | 781.305 | 762.738 | 769.123 | 756.835 | 775.183 | 788.178 | 791.611 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 1 | 770.807 | 773.686 | 766.542 | 756.035 | 753.230 | 789.795 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 1 | 844.256 | 825.078 | 866.493 | 835.837 | 834.961 | 963.561 | 852.687 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 1 | 801.878 | 777.238 | 791.406 | 775.653 | 758.670 | 840.688 | 790.272 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 1 | 764.732 | 748.601 | 764.502 | 744.410 | 748.054 | 769.382 | 798.999 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 1 | 28.553 | 13.155 | 29.548 | 14.426 | 12.443 | 22.189 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 1 | 19.960 | 9.922 | 20.525 | 11.334 | 10.249 | 18.077 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 8 | 291.452 | 262.659 | 308.330 | 274.895 | 265.991 | 264.827 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 8 | 266.434 | 263.805 | 275.323 | 263.321 | 268.231 | 271.419 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 8 | 266.973 | 267.239 | 271.583 | 264.758 | 266.558 | 271.737 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 8 | 275.693 | 268.388 | 282.096 | 279.339 | 272.275 | 293.033 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 8 | 284.300 | 287.332 | 299.220 | 269.624 | 276.194 | 290.446 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 8 | 288.757 | 291.575 | 288.184 | 285.071 | 279.451 | 281.715 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 8 | 277.019 | 266.549 | 272.553 | 267.495 | 263.418 | 271.917 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 8 | 28.939 | 13.058 | 28.641 | 14.306 | 11.141 | 22.613 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 8 | 19.959 | 9.722 | 20.799 | 10.969 | 9.896 | 17.767 | — |
