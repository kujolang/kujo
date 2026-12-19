| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 36/36 | 34/36 | 35/36 |
| Synthetic cold | 33/36 | 35/36 | 30/36 | 34/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 35/36 | 35/36 | 35/36 |
| Production cold | 28/36 | 32/36 | 21/36 | 23/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 7/8 | 4/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.280 | 1.205 | 1.233 | 1.202 | 1.232 | 4.471 | — |
| Synthetic warm | kujo-source | all | 1 | 0.908 | 0.871 | 0.897 | 0.887 | 1.001 | 2.341 | 1.103 |
| Synthetic warm | kujo-source | extension | 1 | 0.876 | 0.892 | 0.875 | 0.845 | 0.954 | 2.517 | 1.101 |
| Synthetic warm | kujo-source | regex | 1 | 0.820 | 0.800 | 0.822 | 0.771 | 0.993 | 2.241 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.970 | 0.938 | 0.968 | 0.934 | 1.104 | 2.865 | 1.167 |
| Synthetic warm | kujo-source | sorted | 1 | 2.323 | 2.271 | 2.345 | 2.338 | 2.302 | 3.500 | 2.280 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.886 | 0.824 | 0.854 | 0.813 | 1.057 | 2.125 | 1.080 |
| Synthetic warm | kujo-source | first | 1 | 0.765 | 0.727 | 0.774 | 0.715 | 0.841 | 1.846 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.741 | 0.690 | 0.693 | 0.679 | 0.750 | 1.265 | — |
| Synthetic warm | kujo-source | default | 8 | 1.232 | 1.228 | 1.234 | 1.203 | 1.711 | 5.769 | — |
| Synthetic warm | kujo-source | all | 8 | 0.900 | 0.866 | 0.900 | 0.876 | 1.520 | 4.168 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.944 | 0.895 | 0.906 | 0.899 | 1.432 | 4.153 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.869 | 0.799 | 0.875 | 0.839 | 1.412 | 3.954 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.037 | 1.009 | 1.009 | 1.006 | 1.579 | 4.264 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.443 | 2.412 | 2.335 | 2.378 | 2.830 | 5.173 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.858 | 0.859 | 0.880 | 0.846 | 1.493 | 3.716 | — |
| Synthetic warm | kujo-source | first | 8 | 0.775 | 0.709 | 0.787 | 0.735 | 0.871 | 3.208 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.721 | 0.689 | 0.717 | 0.680 | 0.769 | 1.284 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.304 | 3.258 | 3.249 | 3.174 | 3.647 | 10.151 | — |
| Synthetic warm | generated-30000 | all | 1 | 10.853 | 10.704 | 10.668 | 10.249 | 11.973 | 24.571 | 14.773 |
| Synthetic warm | generated-30000 | extension | 1 | 10.053 | 10.083 | 9.953 | 9.974 | 10.782 | 22.845 | 22.160 |
| Synthetic warm | generated-30000 | regex | 1 | 10.004 | 9.846 | 9.934 | 10.144 | 11.758 | 24.037 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 39.002 | 39.318 | 38.434 | 38.496 | 41.747 | 77.475 | 43.906 |
| Synthetic warm | generated-30000 | sorted | 1 | 17.977 | 18.094 | 18.523 | 18.366 | 19.633 | 31.146 | 22.080 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 9.740 | 9.604 | 9.812 | 9.558 | 11.132 | 19.316 | 18.898 |
| Synthetic warm | generated-30000 | first | 1 | 0.731 | 0.709 | 0.732 | 0.694 | 0.811 | 1.953 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.732 | 0.687 | 0.694 | 0.663 | 0.768 | 1.295 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.603 | 2.691 | 2.741 | 2.722 | 2.773 | 8.355 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.578 | 5.656 | 5.610 | 5.646 | 6.390 | 13.744 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.086 | 5.116 | 5.098 | 5.047 | 5.744 | 12.915 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.028 | 5.099 | 5.185 | 5.191 | 6.127 | 13.121 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 13.867 | 13.764 | 13.011 | 13.621 | 15.099 | 29.086 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.338 | 13.580 | 14.583 | 13.605 | 15.298 | 20.996 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.064 | 4.803 | 4.686 | 5.010 | 5.656 | 11.593 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.641 | 0.658 | 0.715 | 0.666 | 0.772 | 3.878 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.736 | 0.680 | 0.680 | 0.696 | 0.787 | 1.262 | — |
| Synthetic cold | kujo-source | default | 1 | 21.780 | 15.239 | 35.729 | 38.928 | 39.450 | 58.804 | — |
| Synthetic cold | kujo-source | all | 1 | 10.936 | 9.167 | 10.429 | 8.909 | 12.204 | 20.556 | 10.976 |
| Synthetic cold | kujo-source | extension | 1 | 11.223 | 9.302 | 10.849 | 9.208 | 11.961 | 22.347 | 11.823 |
| Synthetic cold | kujo-source | regex | 1 | 10.189 | 8.797 | 9.950 | 8.788 | 11.714 | 22.564 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.384 | 9.945 | 11.069 | 9.721 | 11.862 | 22.443 | 11.058 |
| Synthetic cold | kujo-source | sorted | 1 | 15.667 | 15.862 | 15.527 | 14.759 | 17.688 | 25.095 | 15.369 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.612 | 9.744 | 11.352 | 9.910 | 11.231 | 20.458 | 10.838 |
| Synthetic cold | kujo-source | first | 1 | 6.822 | 5.502 | 6.882 | 5.819 | 8.522 | 16.040 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.201 | 4.794 | 5.114 | 5.056 | 7.626 | 13.669 | — |
| Synthetic cold | kujo-source | default | 8 | 12.698 | 10.517 | 12.502 | 10.843 | 13.381 | 26.030 | — |
| Synthetic cold | kujo-source | all | 8 | 9.525 | 7.496 | 8.837 | 7.705 | 9.947 | 20.436 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.858 | 7.720 | 9.894 | 7.981 | 9.924 | 21.760 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.406 | 7.516 | 8.630 | 7.676 | 10.403 | 21.394 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.197 | 8.481 | 9.963 | 8.284 | 10.839 | 23.298 | — |
| Synthetic cold | kujo-source | sorted | 8 | 16.697 | 15.524 | 17.296 | 16.587 | 16.193 | 25.779 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.471 | 8.732 | 10.559 | 8.900 | 10.540 | 21.108 | — |
| Synthetic cold | kujo-source | first | 8 | 7.340 | 6.070 | 7.333 | 5.775 | 8.941 | 18.526 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.567 | 5.040 | 6.332 | 5.134 | 7.779 | 13.658 | — |
| Synthetic cold | generated-30000 | default | 1 | 52.993 | 51.652 | 54.825 | 53.532 | 55.735 | 72.473 | — |
| Synthetic cold | generated-30000 | all | 1 | 123.875 | 122.225 | 121.453 | 121.118 | 120.185 | 148.677 | 125.157 |
| Synthetic cold | generated-30000 | extension | 1 | 115.609 | 119.065 | 118.470 | 116.359 | 120.226 | 144.864 | 129.419 |
| Synthetic cold | generated-30000 | regex | 1 | 121.432 | 115.463 | 118.937 | 115.559 | 122.430 | 144.588 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 219.054 | 217.528 | 222.857 | 219.375 | 222.553 | 289.127 | 226.963 |
| Synthetic cold | generated-30000 | sorted | 1 | 127.070 | 129.003 | 128.444 | 127.175 | 132.181 | 152.940 | 137.915 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 116.336 | 115.284 | 119.610 | 114.723 | 118.821 | 137.069 | 128.470 |
| Synthetic cold | generated-30000 | first | 1 | 6.900 | 5.828 | 6.710 | 5.501 | 8.770 | 18.175 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.224 | 4.968 | 5.223 | 4.800 | 7.548 | 13.627 | — |
| Synthetic cold | generated-30000 | default | 8 | 39.330 | 37.800 | 40.769 | 40.336 | 41.593 | 51.001 | — |
| Synthetic cold | generated-30000 | all | 8 | 35.604 | 33.718 | 34.698 | 34.518 | 36.777 | 52.983 | — |
| Synthetic cold | generated-30000 | extension | 8 | 35.789 | 33.370 | 36.254 | 34.069 | 38.595 | 51.281 | — |
| Synthetic cold | generated-30000 | regex | 8 | 33.833 | 31.488 | 32.274 | 31.687 | 37.691 | 52.737 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 58.640 | 58.729 | 60.809 | 59.153 | 66.484 | 87.595 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.385 | 45.178 | 46.020 | 45.463 | 49.693 | 64.504 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 34.457 | 32.517 | 34.415 | 33.541 | 37.976 | 48.332 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.127 | 5.675 | 6.893 | 5.869 | 8.332 | 17.675 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.149 | 4.872 | 5.374 | 4.817 | 7.473 | 14.138 | — |
| Million entries warm | generated-1000000 | default | 1 | 69.722 | 70.429 | 69.755 | 69.562 | 77.486 | 224.973 | — |
| Million entries warm | generated-1000000 | all | 1 | 477.456 | 475.193 | 474.353 | 475.704 | 494.341 | 793.188 | 600.168 |
| Million entries warm | generated-1000000 | extension | 1 | 290.447 | 284.748 | 287.709 | 289.260 | 305.912 | 635.471 | 636.070 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 277.795 | 277.118 | 273.847 | 276.410 | 313.801 | 505.271 | 543.979 |
| Million entries warm | generated-1000000 | default | 8 | 27.358 | 28.723 | 29.382 | 29.001 | 33.324 | 95.969 | — |
| Million entries warm | generated-1000000 | all | 8 | 292.722 | 295.765 | 295.315 | 294.662 | 311.174 | 417.064 | — |
| Million entries warm | generated-1000000 | extension | 8 | 116.245 | 113.195 | 113.568 | 113.077 | 125.357 | 236.019 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 110.054 | 108.977 | 108.752 | 110.437 | 130.189 | 199.128 | — |
| Production warm | linux-6.12 | default | 1 | 57.349 | 59.087 | 58.707 | 57.600 | 59.888 | 123.216 | — |
| Production warm | linux-6.12 | all | 1 | 47.882 | 47.865 | 48.555 | 48.606 | 52.181 | 101.794 | 74.329 |
| Production warm | linux-6.12 | extension | 1 | 45.850 | 46.329 | 46.439 | 46.387 | 48.269 | 77.787 | 93.911 |
| Production warm | linux-6.12 | regex | 1 | 45.690 | 45.520 | 45.593 | 46.187 | 52.537 | 79.054 | — |
| Production warm | linux-6.12 | metadata | 1 | 129.705 | 129.329 | 130.160 | 130.203 | 138.955 | 279.992 | 159.255 |
| Production warm | linux-6.12 | sorted | 1 | 67.524 | 66.686 | 67.138 | 66.188 | 70.677 | 134.028 | 91.562 |
| Production warm | linux-6.12 | traversal-only | 1 | 45.679 | 45.606 | 46.324 | 45.760 | 50.720 | 75.783 | 86.694 |
| Production warm | linux-6.12 | first | 1 | 0.754 | 0.731 | 0.786 | 0.708 | 0.833 | 1.921 | — |
| Production warm | linux-6.12 | startup | 1 | 5.543 | 1.375 | 2.462 | 2.352 | 1.172 | 2.881 | — |
| Production warm | linux-6.12 | default | 8 | 22.452 | 23.031 | 21.299 | 21.657 | 24.431 | 45.149 | — |
| Production warm | linux-6.12 | all | 8 | 19.546 | 19.805 | 19.112 | 19.913 | 22.665 | 38.542 | — |
| Production warm | linux-6.12 | extension | 8 | 17.508 | 17.724 | 18.103 | 17.480 | 20.348 | 33.976 | — |
| Production warm | linux-6.12 | regex | 8 | 17.696 | 17.552 | 17.155 | 17.204 | 21.037 | 35.616 | — |
| Production warm | linux-6.12 | metadata | 8 | 47.335 | 46.516 | 49.330 | 48.873 | 54.100 | 96.692 | — |
| Production warm | linux-6.12 | sorted | 8 | 42.053 | 43.890 | 42.620 | 41.805 | 44.960 | 58.526 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 17.668 | 17.349 | 17.463 | 17.248 | 20.547 | 31.549 | — |
| Production warm | linux-6.12 | first | 8 | 0.726 | 0.699 | 0.730 | 0.725 | 0.814 | 2.348 | — |
| Production warm | linux-6.12 | startup | 8 | 0.689 | 0.663 | 0.682 | 0.682 | 0.747 | 1.201 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 36.689 | 36.440 | 40.156 | 40.521 | 40.911 | 73.689 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 29.185 | 29.378 | 29.301 | 29.207 | 30.584 | 55.019 | 46.939 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 27.119 | 27.540 | 27.259 | 27.543 | 27.748 | 41.860 | 54.287 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 26.672 | 27.329 | 26.371 | 26.960 | 28.791 | 42.867 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 53.861 | 53.646 | 53.284 | 53.337 | 56.375 | 112.160 | 71.948 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 36.693 | 36.430 | 35.862 | 36.560 | 38.160 | 71.641 | 53.625 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 28.246 | 28.069 | 28.502 | 28.283 | 30.052 | 42.005 | 52.831 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.738 | 0.695 | 0.754 | 0.721 | 0.794 | 1.862 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.708 | 0.672 | 0.704 | 0.673 | 0.748 | 1.227 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 16.295 | 15.766 | 17.298 | 17.819 | 18.389 | 33.301 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 11.728 | 11.723 | 11.654 | 11.552 | 13.309 | 21.524 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 10.504 | 10.693 | 10.518 | 10.480 | 11.470 | 19.600 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 10.560 | 10.529 | 10.450 | 10.446 | 12.128 | 20.209 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 20.429 | 20.402 | 20.229 | 20.439 | 22.636 | 40.574 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 20.362 | 20.620 | 20.739 | 20.732 | 21.806 | 29.388 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 10.801 | 10.622 | 10.812 | 10.919 | 12.525 | 19.302 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.749 | 0.754 | 0.758 | 0.713 | 0.832 | 3.068 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.695 | 0.692 | 0.698 | 0.687 | 0.737 | 1.247 | — |
| Production cold | linux-6.12 | default | 1 | 1107.812 | 1110.099 | 1084.198 | 1106.423 | 1079.281 | 1240.798 | — |
| Production cold | linux-6.12 | all | 1 | 1094.558 | 1083.838 | 1071.260 | 1064.270 | 1085.934 | 1181.707 | 1103.850 |
| Production cold | linux-6.12 | extension | 1 | 1053.146 | 1073.047 | 1102.636 | 1074.071 | 1072.746 | 1154.886 | 1133.603 |
| Production cold | linux-6.12 | regex | 1 | 1072.051 | 1063.232 | 1074.434 | 1069.824 | 1070.201 | 1120.539 | — |
| Production cold | linux-6.12 | metadata | 1 | 1298.177 | 1290.543 | 1314.224 | 1328.416 | 1319.790 | 1569.521 | 1382.079 |
| Production cold | linux-6.12 | sorted | 1 | 1149.331 | 1091.792 | 1096.475 | 1090.246 | 1130.522 | 1218.487 | 1137.093 |
| Production cold | linux-6.12 | traversal-only | 1 | 1085.963 | 1080.898 | 1112.104 | 1129.070 | 1097.902 | 1146.681 | 1126.034 |
| Production cold | linux-6.12 | first | 1 | 7.326 | 5.875 | 7.134 | 6.112 | 8.651 | 17.728 | — |
| Production cold | linux-6.12 | startup | 1 | 5.399 | 4.882 | 5.197 | 4.976 | 7.755 | 13.757 | — |
| Production cold | linux-6.12 | default | 8 | 187.799 | 184.863 | 202.220 | 191.425 | 191.638 | 242.493 | — |
| Production cold | linux-6.12 | all | 8 | 185.667 | 192.760 | 202.890 | 204.419 | 187.306 | 194.105 | — |
| Production cold | linux-6.12 | extension | 8 | 279.261 | 276.135 | 277.034 | 276.325 | 276.451 | 279.887 | — |
| Production cold | linux-6.12 | regex | 8 | 279.753 | 271.831 | 276.551 | 272.527 | 276.991 | 280.261 | — |
| Production cold | linux-6.12 | metadata | 8 | 220.631 | 223.641 | 220.018 | 219.903 | 227.357 | 281.175 | — |
| Production cold | linux-6.12 | sorted | 8 | 188.695 | 186.874 | 202.820 | 201.424 | 191.983 | 202.044 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 264.750 | 271.716 | 254.938 | 250.777 | 275.069 | 277.122 | — |
| Production cold | linux-6.12 | first | 8 | 7.108 | 5.965 | 6.980 | 5.697 | 8.386 | 17.461 | — |
| Production cold | linux-6.12 | startup | 8 | 5.403 | 4.862 | 5.159 | 4.790 | 7.776 | 13.966 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 923.249 | 932.387 | 954.543 | 929.166 | 947.549 | 979.796 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 935.870 | 939.964 | 928.588 | 913.146 | 936.336 | 1000.864 | 989.649 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 929.449 | 924.446 | 921.732 | 913.405 | 926.286 | 961.865 | 949.106 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 909.966 | 914.967 | 905.800 | 931.213 | 919.635 | 920.486 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1023.305 | 998.653 | 1001.878 | 994.643 | 1042.799 | 1120.675 | 1058.017 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 956.935 | 932.830 | 964.922 | 956.242 | 954.479 | 1002.458 | 959.183 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 892.492 | 918.456 | 920.107 | 837.666 | 935.644 | 956.502 | 949.298 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.341 | 6.068 | 7.433 | 5.884 | 9.022 | 17.358 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.770 | 5.297 | 5.437 | 5.273 | 7.769 | 13.944 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 184.753 | 183.727 | 215.574 | 189.709 | 193.723 | 210.361 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 179.318 | 173.507 | 188.670 | 201.354 | 184.663 | 186.054 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 188.653 | 188.715 | 198.379 | 192.876 | 191.449 | 203.378 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 182.571 | 182.602 | 193.338 | 191.279 | 189.473 | 194.102 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 140.840 | 138.491 | 142.008 | 140.130 | 143.992 | 177.036 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 178.795 | 177.176 | 192.486 | 187.968 | 181.591 | 185.194 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 184.761 | 187.504 | 187.286 | 197.509 | 187.634 | 194.084 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.188 | 5.872 | 7.164 | 5.796 | 8.432 | 17.642 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.502 | 4.922 | 5.307 | 4.981 | 7.637 | 13.233 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 14.153 | 14.081 | 14.133 | 14.466 | 15.644 | 34.044 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 13.617 | 14.010 | 13.697 | 13.635 | 15.202 | 32.358 | 26.931 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 14.109 | 13.653 | 14.045 | 13.764 | 15.360 | 33.455 | 30.431 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 13.231 | 13.308 | 13.417 | 13.219 | 15.146 | 22.863 | 29.154 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 8.135 | 8.263 | 8.215 | 7.971 | 11.763 | 15.729 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.819 | 7.995 | 8.048 | 7.808 | 10.923 | 14.794 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 8.073 | 8.089 | 7.699 | 7.827 | 11.140 | 16.293 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 7.603 | 7.552 | 7.603 | 7.478 | 11.059 | 14.015 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 752.057 | 763.803 | 769.617 | 763.907 | 767.452 | 820.763 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 747.921 | 752.420 | 752.052 | 751.456 | 761.231 | 807.766 | 779.177 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 758.395 | 765.901 | 763.818 | 767.272 | 769.351 | 812.702 | 791.649 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 752.004 | 753.480 | 735.140 | 732.223 | 763.302 | 783.184 | 768.752 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 128.405 | 148.252 | 128.168 | 140.438 | 127.836 | 153.093 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 144.111 | 125.195 | 148.203 | 143.953 | 137.593 | 128.709 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 146.169 | 126.806 | 148.895 | 123.714 | 145.881 | 131.357 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 118.184 | 117.672 | 117.445 | 127.161 | 136.021 | 126.118 | — |
