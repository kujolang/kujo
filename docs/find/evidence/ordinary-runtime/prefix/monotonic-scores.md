| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 35/36 | 35/36 |
| Synthetic cold | 24/36 | 35/36 | 24/36 | 31/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 7/8 |
| Production warm | 36/36 | 36/36 | 35/36 | 35/36 |
| Production cold | 24/36 | 24/36 | 21/36 | 18/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 5/8 | 5/8 | 3/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.134 | 1.102 | 1.055 | 1.039 | 1.094 | 3.991 | — |
| Synthetic warm | kujo-source | all | 1 | 0.820 | 0.774 | 0.797 | 0.739 | 0.896 | 2.103 | 0.975 |
| Synthetic warm | kujo-source | extension | 1 | 0.866 | 0.752 | 0.793 | 0.781 | 0.909 | 2.248 | 1.020 |
| Synthetic warm | kujo-source | regex | 1 | 0.764 | 0.721 | 0.745 | 0.712 | 0.860 | 1.963 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.884 | 0.838 | 0.863 | 0.825 | 0.964 | 2.516 | 1.028 |
| Synthetic warm | kujo-source | sorted | 1 | 2.103 | 2.086 | 2.080 | 2.151 | 2.195 | 3.222 | 2.130 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.781 | 0.737 | 0.740 | 0.733 | 0.896 | 1.804 | 0.891 |
| Synthetic warm | kujo-source | first | 1 | 0.667 | 0.614 | 0.631 | 0.634 | 0.698 | 1.567 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.636 | 0.587 | 0.626 | 0.606 | 0.657 | 1.080 | — |
| Synthetic warm | kujo-source | default | 8 | 1.083 | 1.026 | 1.070 | 1.050 | 1.504 | 5.122 | — |
| Synthetic warm | kujo-source | all | 8 | 0.796 | 0.757 | 0.818 | 0.782 | 1.386 | 4.616 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.818 | 0.781 | 0.813 | 0.816 | 1.303 | 3.880 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.747 | 0.726 | 0.790 | 0.741 | 1.335 | 3.661 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.913 | 0.854 | 0.960 | 0.876 | 1.403 | 3.902 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.088 | 2.099 | 2.104 | 2.081 | 2.428 | 4.701 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.801 | 0.734 | 0.788 | 0.762 | 1.296 | 3.427 | — |
| Synthetic warm | kujo-source | first | 8 | 0.674 | 0.628 | 0.639 | 0.618 | 0.704 | 3.094 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.613 | 0.624 | 0.647 | 0.600 | 0.692 | 1.144 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.869 | 2.816 | 2.915 | 2.895 | 3.201 | 9.048 | — |
| Synthetic warm | generated-30000 | all | 1 | 9.211 | 9.081 | 9.142 | 9.133 | 10.167 | 21.392 | 12.968 |
| Synthetic warm | generated-30000 | extension | 1 | 8.672 | 8.667 | 8.801 | 8.749 | 9.413 | 20.327 | 19.196 |
| Synthetic warm | generated-30000 | regex | 1 | 8.755 | 8.812 | 8.749 | 8.734 | 10.423 | 21.460 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 29.002 | 29.425 | 34.214 | 35.304 | 32.013 | 73.456 | 36.424 |
| Synthetic warm | generated-30000 | sorted | 1 | 16.045 | 16.170 | 16.157 | 15.964 | 17.278 | 28.339 | 19.409 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 8.210 | 8.237 | 8.291 | 8.173 | 9.657 | 16.414 | 16.280 |
| Synthetic warm | generated-30000 | first | 1 | 0.621 | 0.619 | 0.640 | 0.602 | 0.704 | 1.805 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.627 | 0.605 | 0.643 | 0.604 | 0.659 | 1.094 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.322 | 2.348 | 2.412 | 2.300 | 2.492 | 7.435 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.922 | 4.897 | 4.987 | 5.399 | 5.587 | 12.323 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.603 | 4.486 | 4.544 | 4.700 | 4.962 | 11.946 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.545 | 4.503 | 4.609 | 4.632 | 5.599 | 12.521 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 10.157 | 10.070 | 10.323 | 10.073 | 11.535 | 25.041 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 12.934 | 12.686 | 12.623 | 12.459 | 13.385 | 19.204 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.247 | 4.137 | 4.782 | 4.274 | 4.993 | 9.999 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.685 | 0.663 | 0.663 | 0.626 | 0.718 | 2.921 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.666 | 0.602 | 0.649 | 0.635 | 0.709 | 1.150 | — |
| Synthetic cold | kujo-source | default | 1 | 25.151 | 19.053 | 44.378 | 58.743 | 20.190 | 43.339 | — |
| Synthetic cold | kujo-source | all | 1 | 9.323 | 8.009 | 9.508 | 8.610 | 10.864 | 18.225 | 9.606 |
| Synthetic cold | kujo-source | extension | 1 | 9.779 | 7.897 | 9.620 | 8.687 | 10.568 | 19.777 | 9.716 |
| Synthetic cold | kujo-source | regex | 1 | 9.756 | 7.915 | 9.478 | 8.135 | 10.491 | 19.858 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.619 | 9.079 | 10.292 | 9.777 | 11.059 | 21.995 | 10.506 |
| Synthetic cold | kujo-source | sorted | 1 | 14.984 | 14.099 | 15.320 | 14.597 | 16.550 | 24.369 | 14.560 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.382 | 9.897 | 11.409 | 10.132 | 11.274 | 20.257 | 10.642 |
| Synthetic cold | kujo-source | first | 1 | 6.993 | 5.543 | 6.971 | 6.227 | 8.022 | 16.071 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.519 | 4.516 | 5.467 | 5.072 | 7.045 | 12.753 | — |
| Synthetic cold | kujo-source | default | 8 | 12.538 | 10.821 | 12.447 | 11.855 | 11.049 | 24.338 | — |
| Synthetic cold | kujo-source | all | 8 | 9.597 | 8.530 | 9.557 | 8.911 | 8.908 | 18.005 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.732 | 8.090 | 9.847 | 8.905 | 9.386 | 19.920 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.870 | 8.249 | 9.729 | 8.539 | 8.970 | 19.274 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.352 | 8.638 | 9.819 | 8.896 | 9.088 | 20.074 | — |
| Synthetic cold | kujo-source | sorted | 8 | 14.350 | 13.419 | 14.050 | 13.403 | 14.005 | 21.922 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.607 | 9.429 | 10.235 | 9.451 | 9.124 | 18.856 | — |
| Synthetic cold | kujo-source | first | 8 | 6.595 | 5.326 | 6.742 | 5.610 | 7.911 | 16.219 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.230 | 4.368 | 5.050 | 4.910 | 6.881 | 12.359 | — |
| Synthetic cold | generated-30000 | default | 1 | 48.662 | 47.635 | 47.122 | 47.074 | 47.773 | 62.975 | — |
| Synthetic cold | generated-30000 | all | 1 | 101.418 | 100.272 | 105.825 | 100.406 | 102.609 | 121.974 | 107.080 |
| Synthetic cold | generated-30000 | extension | 1 | 96.913 | 96.384 | 96.578 | 97.333 | 101.187 | 119.727 | 111.743 |
| Synthetic cold | generated-30000 | regex | 1 | 98.694 | 96.274 | 102.402 | 95.514 | 101.574 | 121.517 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 197.302 | 195.657 | 193.216 | 192.293 | 196.705 | 265.656 | 215.738 |
| Synthetic cold | generated-30000 | sorted | 1 | 114.847 | 115.877 | 115.714 | 115.120 | 119.584 | 137.593 | 122.419 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 100.348 | 98.341 | 101.073 | 100.590 | 101.735 | 116.917 | 108.345 |
| Synthetic cold | generated-30000 | first | 1 | 6.626 | 4.987 | 6.720 | 5.558 | 7.983 | 15.785 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.268 | 4.614 | 5.221 | 4.989 | 7.016 | 12.517 | — |
| Synthetic cold | generated-30000 | default | 8 | 39.417 | 37.471 | 41.552 | 39.464 | 38.393 | 50.547 | — |
| Synthetic cold | generated-30000 | all | 8 | 36.036 | 34.412 | 35.560 | 34.094 | 37.569 | 46.697 | — |
| Synthetic cold | generated-30000 | extension | 8 | 35.543 | 33.482 | 36.588 | 35.549 | 36.829 | 50.375 | — |
| Synthetic cold | generated-30000 | regex | 8 | 33.125 | 30.916 | 33.420 | 32.322 | 35.088 | 46.851 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 58.325 | 55.298 | 59.074 | 57.310 | 63.480 | 83.634 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.574 | 45.457 | 47.751 | 47.051 | 50.409 | 58.547 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 35.635 | 34.756 | 35.979 | 34.368 | 36.028 | 45.383 | — |
| Synthetic cold | generated-30000 | first | 8 | 6.623 | 4.993 | 7.153 | 5.515 | 7.630 | 17.837 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.099 | 4.388 | 4.905 | 4.970 | 6.653 | 12.210 | — |
| Million entries warm | generated-1000000 | default | 1 | 65.982 | 70.704 | 177.554 | 175.497 | 186.874 | 503.836 | — |
| Million entries warm | generated-1000000 | all | 1 | 470.191 | 474.734 | 472.388 | 469.792 | 504.256 | 819.900 | 591.113 |
| Million entries warm | generated-1000000 | extension | 1 | 285.003 | 288.110 | 284.339 | 511.022 | 301.765 | 618.701 | 613.733 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 272.642 | 274.050 | 272.744 | 272.611 | 311.688 | 487.320 | 532.713 |
| Million entries warm | generated-1000000 | default | 8 | 27.715 | 29.271 | 27.600 | 27.436 | 32.624 | 92.691 | — |
| Million entries warm | generated-1000000 | all | 8 | 291.677 | 291.402 | 291.719 | 290.798 | 309.840 | 395.385 | — |
| Million entries warm | generated-1000000 | extension | 8 | 108.765 | 109.717 | 108.539 | 111.705 | 122.687 | 228.659 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 103.439 | 103.129 | 104.495 | 104.911 | 120.923 | 185.318 | — |
| Production warm | linux-6.12 | default | 1 | 52.775 | 53.205 | 51.475 | 52.791 | 53.489 | 104.951 | — |
| Production warm | linux-6.12 | all | 1 | 43.907 | 42.947 | 43.122 | 43.142 | 46.836 | 90.185 | 66.910 |
| Production warm | linux-6.12 | extension | 1 | 42.587 | 42.753 | 42.823 | 43.291 | 44.602 | 71.251 | 84.885 |
| Production warm | linux-6.12 | regex | 1 | 42.068 | 41.559 | 40.650 | 40.668 | 46.402 | 72.335 | — |
| Production warm | linux-6.12 | metadata | 1 | 151.875 | 151.446 | 152.054 | 151.931 | 161.095 | 301.707 | 178.364 |
| Production warm | linux-6.12 | sorted | 1 | 66.507 | 66.586 | 65.732 | 65.863 | 68.752 | 130.147 | 89.238 |
| Production warm | linux-6.12 | traversal-only | 1 | 45.324 | 45.240 | 45.590 | 45.581 | 50.237 | 73.226 | 81.980 |
| Production warm | linux-6.12 | first | 1 | 0.678 | 0.650 | 0.694 | 0.659 | 0.756 | 1.721 | — |
| Production warm | linux-6.12 | startup | 1 | 0.617 | 0.602 | 0.617 | 0.614 | 0.668 | 1.045 | — |
| Production warm | linux-6.12 | default | 8 | 18.852 | 18.618 | 18.131 | 18.095 | 20.545 | 40.015 | — |
| Production warm | linux-6.12 | all | 8 | 21.247 | 22.083 | 19.779 | 20.174 | 25.726 | 41.666 | — |
| Production warm | linux-6.12 | extension | 8 | 20.855 | 16.108 | 17.418 | 18.918 | 20.871 | 35.311 | — |
| Production warm | linux-6.12 | regex | 8 | 18.634 | 17.157 | 19.932 | 17.428 | 21.955 | 36.607 | — |
| Production warm | linux-6.12 | metadata | 8 | 53.987 | 53.526 | 53.538 | 52.693 | 59.934 | 110.164 | — |
| Production warm | linux-6.12 | sorted | 8 | 40.532 | 39.053 | 40.747 | 39.735 | 42.231 | 53.864 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 14.564 | 14.490 | 14.596 | 14.650 | 17.558 | 27.663 | — |
| Production warm | linux-6.12 | first | 8 | 0.669 | 0.656 | 0.668 | 0.654 | 0.747 | 2.681 | — |
| Production warm | linux-6.12 | startup | 8 | 0.627 | 0.605 | 0.610 | 0.604 | 0.673 | 1.102 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 33.895 | 33.225 | 33.574 | 33.011 | 33.962 | 64.785 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 23.502 | 23.759 | 23.691 | 23.482 | 25.604 | 54.496 | 40.150 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 20.448 | 20.505 | 20.907 | 21.075 | 20.828 | 34.261 | 44.990 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 20.704 | 21.072 | 21.013 | 20.725 | 23.263 | 36.516 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 57.963 | 58.510 | 57.976 | 58.658 | 60.969 | 113.090 | 75.029 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 34.982 | 34.554 | 33.016 | 33.563 | 35.756 | 57.130 | 49.370 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 22.472 | 22.347 | 22.370 | 22.138 | 24.413 | 35.593 | 44.762 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.693 | 0.664 | 0.660 | 0.646 | 0.732 | 1.798 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.657 | 0.627 | 0.637 | 0.653 | 0.687 | 1.124 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 16.085 | 15.949 | 16.041 | 15.764 | 16.530 | 30.182 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 10.037 | 10.334 | 10.294 | 10.077 | 11.758 | 18.950 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 9.411 | 9.299 | 9.434 | 9.426 | 10.594 | 17.999 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 9.327 | 9.179 | 9.334 | 9.362 | 11.325 | 17.764 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 17.560 | 17.116 | 17.327 | 17.031 | 19.785 | 36.383 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 18.947 | 17.928 | 18.067 | 17.894 | 18.984 | 26.098 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 9.352 | 9.231 | 9.286 | 9.261 | 10.928 | 17.299 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.661 | 0.675 | 0.627 | 0.614 | 0.699 | 2.827 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.646 | 0.608 | 0.635 | 0.601 | 0.687 | 1.116 | — |
| Production cold | linux-6.12 | default | 1 | 1001.848 | 994.357 | 961.361 | 959.573 | 988.172 | 1162.621 | — |
| Production cold | linux-6.12 | all | 1 | 988.665 | 986.996 | 913.617 | 954.270 | 931.118 | 1034.393 | 941.055 |
| Production cold | linux-6.12 | extension | 1 | 1016.579 | 988.738 | 957.515 | 952.506 | 988.644 | 1045.714 | 968.702 |
| Production cold | linux-6.12 | regex | 1 | 868.255 | 873.645 | 873.464 | 884.690 | 878.786 | 920.172 | — |
| Production cold | linux-6.12 | metadata | 1 | 1247.626 | 1189.290 | 1155.631 | 1138.050 | 1170.032 | 1432.431 | 1177.093 |
| Production cold | linux-6.12 | sorted | 1 | 991.670 | 972.950 | 1048.655 | 1061.682 | 1031.474 | 1086.321 | 1058.067 |
| Production cold | linux-6.12 | traversal-only | 1 | 987.691 | 987.682 | 958.553 | 974.391 | 995.780 | 1030.158 | 1038.534 |
| Production cold | linux-6.12 | first | 1 | 6.927 | 5.241 | 6.993 | 6.060 | 8.029 | 16.377 | — |
| Production cold | linux-6.12 | startup | 1 | 5.495 | 4.525 | 5.266 | 4.905 | 7.008 | 12.461 | — |
| Production cold | linux-6.12 | default | 8 | 189.310 | 186.306 | 187.856 | 197.959 | 210.036 | 216.390 | — |
| Production cold | linux-6.12 | all | 8 | 189.052 | 187.893 | 190.897 | 208.307 | 189.551 | 196.899 | — |
| Production cold | linux-6.12 | extension | 8 | 259.814 | 259.246 | 278.377 | 281.753 | 276.733 | 282.319 | — |
| Production cold | linux-6.12 | regex | 8 | 271.761 | 279.411 | 277.755 | 279.508 | 276.151 | 279.551 | — |
| Production cold | linux-6.12 | metadata | 8 | 210.635 | 208.944 | 210.168 | 206.753 | 215.894 | 266.322 | — |
| Production cold | linux-6.12 | sorted | 8 | 193.283 | 182.129 | 184.959 | 186.535 | 185.395 | 193.157 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 276.914 | 274.951 | 273.948 | 270.904 | 267.968 | 277.955 | — |
| Production cold | linux-6.12 | first | 8 | 7.234 | 6.001 | 7.334 | 6.302 | 8.338 | 16.806 | — |
| Production cold | linux-6.12 | startup | 8 | 5.819 | 4.980 | 5.812 | 5.309 | 7.613 | 13.311 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 865.343 | 885.143 | 886.803 | 903.550 | 888.999 | 937.637 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 840.871 | 839.529 | 863.895 | 856.249 | 844.674 | 913.466 | 883.237 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 860.700 | 852.640 | 856.085 | 866.649 | 847.856 | 849.585 | 884.698 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 843.763 | 833.485 | 883.866 | 878.823 | 821.896 | 864.293 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 897.433 | 886.225 | 933.886 | 966.309 | 902.153 | 995.300 | 930.581 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 825.207 | 825.125 | 814.832 | 798.413 | 790.146 | 839.222 | 814.545 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 865.728 | 885.251 | 792.772 | 843.341 | 871.052 | 869.836 | 857.907 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.076 | 5.711 | 7.005 | 6.122 | 8.209 | 15.954 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.450 | 4.764 | 5.562 | 5.233 | 7.057 | 12.464 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 188.877 | 176.301 | 202.468 | 193.925 | 184.761 | 216.524 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 181.898 | 184.829 | 192.305 | 193.890 | 191.454 | 193.243 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 196.139 | 202.075 | 199.742 | 192.130 | 200.149 | 203.680 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 193.694 | 192.827 | 195.400 | 194.086 | 198.083 | 202.053 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 132.171 | 131.921 | 135.934 | 132.598 | 134.804 | 160.105 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 192.039 | 185.879 | 207.251 | 196.069 | 191.852 | 195.685 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 195.490 | 199.487 | 201.119 | 197.990 | 192.482 | 206.100 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.936 | 5.294 | 6.929 | 5.758 | 7.380 | 15.086 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.167 | 4.673 | 5.464 | 4.964 | 6.793 | 12.256 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 13.514 | 13.445 | 13.313 | 13.429 | 15.085 | 31.168 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 12.982 | 13.067 | 13.104 | 13.159 | 14.410 | 30.262 | 25.784 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 13.193 | 13.183 | 13.227 | 13.222 | 14.759 | 31.742 | 29.360 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 12.415 | 12.454 | 12.350 | 12.390 | 13.818 | 20.601 | 26.433 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.932 | 7.890 | 7.911 | 7.939 | 11.270 | 15.091 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.786 | 7.732 | 7.714 | 7.751 | 10.647 | 13.730 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.804 | 7.636 | 7.679 | 7.635 | 10.655 | 15.268 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.897 | 7.235 | 7.079 | 7.222 | 10.468 | 12.473 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 683.510 | 685.364 | 692.464 | 678.238 | 708.059 | 729.847 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 692.333 | 672.218 | 666.986 | 662.079 | 658.801 | 695.487 | 680.331 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 720.718 | 715.000 | 697.684 | 675.385 | 695.171 | 738.930 | 720.899 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 624.782 | 637.712 | 636.229 | 622.923 | 624.437 | 654.343 | 641.977 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 125.881 | 149.093 | 142.521 | 150.261 | 151.716 | 148.104 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 122.151 | 145.519 | 153.775 | 155.338 | 150.217 | 148.828 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 137.983 | 129.751 | 150.781 | 155.638 | 148.922 | 137.001 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 139.920 | 119.221 | 152.213 | 137.937 | 155.138 | 122.900 | — |
