| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 35/36 | 36/36 |
| Synthetic cold | 35/36 | 35/36 | 33/36 | 35/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 35/36 | 36/36 |
| Production cold | 26/36 | 32/36 | 25/36 | 27/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 5/8 | 7/8 | 4/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.250 | 1.227 | 1.240 | 1.214 | 1.265 | 4.132 | — |
| Synthetic warm | kujo-source | all | 1 | 1.004 | 0.936 | 0.952 | 0.922 | 1.067 | 2.340 | 1.249 |
| Synthetic warm | kujo-source | extension | 1 | 0.967 | 0.958 | 0.993 | 0.936 | 1.066 | 2.609 | 1.319 |
| Synthetic warm | kujo-source | regex | 1 | 0.920 | 0.869 | 0.903 | 0.879 | 1.099 | 2.311 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.140 | 1.126 | 1.152 | 1.114 | 1.262 | 3.073 | 1.426 |
| Synthetic warm | kujo-source | sorted | 1 | 2.379 | 2.353 | 2.361 | 2.314 | 2.490 | 3.719 | 2.518 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.912 | 0.890 | 0.936 | 0.894 | 1.125 | 2.189 | 1.228 |
| Synthetic warm | kujo-source | first | 1 | 0.790 | 0.778 | 0.786 | 0.766 | 0.886 | 1.837 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.749 | 0.721 | 0.740 | 0.729 | 0.770 | 1.346 | — |
| Synthetic warm | kujo-source | default | 8 | 1.265 | 1.221 | 1.259 | 1.235 | 1.689 | 5.469 | — |
| Synthetic warm | kujo-source | all | 8 | 0.997 | 1.019 | 0.966 | 0.930 | 1.358 | 4.598 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.003 | 0.959 | 0.991 | 0.937 | 1.398 | 4.274 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.937 | 0.893 | 0.934 | 0.890 | 1.456 | 4.281 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.591 | 1.555 | 1.596 | 1.565 | 1.570 | 5.345 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.418 | 2.359 | 2.376 | 2.355 | 2.825 | 5.494 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.926 | 0.907 | 0.955 | 0.903 | 1.479 | 3.638 | — |
| Synthetic warm | kujo-source | first | 8 | 0.781 | 0.762 | 0.791 | 0.768 | 0.852 | 2.458 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.767 | 0.723 | 0.760 | 0.725 | 0.795 | 1.360 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.993 | 3.921 | 3.926 | 3.880 | 4.298 | 9.577 | — |
| Synthetic warm | generated-30000 | all | 1 | 13.069 | 13.096 | 13.138 | 13.243 | 14.601 | 25.213 | 19.749 |
| Synthetic warm | generated-30000 | extension | 1 | 12.589 | 12.448 | 12.643 | 12.554 | 13.557 | 23.617 | 25.312 |
| Synthetic warm | generated-30000 | regex | 1 | 12.632 | 12.567 | 12.645 | 12.727 | 14.723 | 24.489 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 51.702 | 51.339 | 51.324 | 51.212 | 57.226 | 120.189 | 62.756 |
| Synthetic warm | generated-30000 | sorted | 1 | 20.586 | 20.557 | 20.549 | 20.498 | 21.821 | 31.493 | 25.929 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 12.019 | 11.979 | 12.158 | 12.099 | 13.951 | 20.814 | 22.091 |
| Synthetic warm | generated-30000 | first | 1 | 0.793 | 0.723 | 0.788 | 0.751 | 0.864 | 1.934 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.751 | 0.708 | 0.715 | 0.731 | 0.792 | 1.364 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.708 | 2.672 | 2.652 | 2.732 | 2.920 | 8.018 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.882 | 5.883 | 5.977 | 5.922 | 6.635 | 13.572 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.426 | 5.395 | 5.410 | 5.459 | 6.234 | 11.882 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.484 | 5.403 | 5.485 | 5.416 | 6.711 | 13.380 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 16.518 | 16.442 | 16.266 | 16.275 | 19.674 | 39.787 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.525 | 14.561 | 14.847 | 14.563 | 15.672 | 20.337 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 5.220 | 5.052 | 5.298 | 5.118 | 5.995 | 10.557 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.792 | 0.760 | 0.782 | 0.763 | 0.852 | 3.793 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.743 | 0.713 | 0.742 | 0.731 | 0.805 | 1.357 | — |
| Synthetic cold | kujo-source | default | 1 | 10.250 | 9.278 | 10.530 | 9.165 | 11.213 | 20.498 | — |
| Synthetic cold | kujo-source | all | 1 | 7.458 | 6.754 | 7.571 | 6.525 | 8.988 | 15.218 | 8.378 |
| Synthetic cold | kujo-source | extension | 1 | 7.977 | 6.899 | 7.858 | 7.124 | 8.700 | 16.571 | 8.342 |
| Synthetic cold | kujo-source | regex | 1 | 7.570 | 6.601 | 7.567 | 6.732 | 9.124 | 16.857 | — |
| Synthetic cold | kujo-source | metadata | 1 | 8.517 | 7.450 | 8.595 | 7.650 | 10.015 | 17.336 | 9.035 |
| Synthetic cold | kujo-source | sorted | 1 | 11.753 | 12.012 | 11.852 | 11.694 | 13.027 | 19.382 | 11.651 |
| Synthetic cold | kujo-source | traversal-only | 1 | 7.770 | 6.741 | 8.134 | 7.387 | 8.884 | 15.573 | 8.378 |
| Synthetic cold | kujo-source | first | 1 | 5.595 | 4.643 | 5.360 | 4.593 | 6.820 | 12.744 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.247 | 3.783 | 4.267 | 3.984 | 5.931 | 10.426 | — |
| Synthetic cold | kujo-source | default | 8 | 9.547 | 8.336 | 9.531 | 8.417 | 10.054 | 20.461 | — |
| Synthetic cold | kujo-source | all | 8 | 6.945 | 5.840 | 7.101 | 5.958 | 7.976 | 17.648 | — |
| Synthetic cold | kujo-source | extension | 8 | 7.737 | 6.120 | 7.183 | 6.417 | 7.638 | 17.785 | — |
| Synthetic cold | kujo-source | regex | 8 | 6.939 | 5.850 | 6.940 | 5.887 | 7.747 | 17.467 | — |
| Synthetic cold | kujo-source | metadata | 8 | 7.538 | 6.647 | 7.764 | 6.791 | 8.251 | 17.345 | — |
| Synthetic cold | kujo-source | sorted | 8 | 12.119 | 12.976 | 12.150 | 12.155 | 12.141 | 19.593 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 7.072 | 6.090 | 7.639 | 6.772 | 8.130 | 15.993 | — |
| Synthetic cold | kujo-source | first | 8 | 5.374 | 4.583 | 5.463 | 4.710 | 6.665 | 14.256 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.127 | 3.982 | 4.761 | 4.095 | 6.283 | 10.779 | — |
| Synthetic cold | generated-30000 | default | 1 | 42.174 | 40.897 | 42.450 | 42.368 | 44.533 | 56.507 | — |
| Synthetic cold | generated-30000 | all | 1 | 94.833 | 90.872 | 93.374 | 92.634 | 95.575 | 111.940 | 103.264 |
| Synthetic cold | generated-30000 | extension | 1 | 93.374 | 95.390 | 92.617 | 88.678 | 95.848 | 117.169 | 108.079 |
| Synthetic cold | generated-30000 | regex | 1 | 90.989 | 89.931 | 91.298 | 92.487 | 93.664 | 118.563 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 270.420 | 270.206 | 271.407 | 264.722 | 277.391 | 364.212 | 288.759 |
| Synthetic cold | generated-30000 | sorted | 1 | 104.375 | 103.315 | 104.540 | 101.321 | 104.389 | 122.672 | 107.516 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 90.936 | 88.804 | 91.038 | 92.952 | 93.063 | 108.513 | 101.356 |
| Synthetic cold | generated-30000 | first | 1 | 5.305 | 4.446 | 5.352 | 4.720 | 6.766 | 13.917 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.321 | 3.763 | 4.208 | 4.089 | 5.881 | 10.378 | — |
| Synthetic cold | generated-30000 | default | 8 | 27.117 | 25.940 | 31.929 | 26.736 | 28.606 | 39.597 | — |
| Synthetic cold | generated-30000 | all | 8 | 25.909 | 24.688 | 26.501 | 24.586 | 29.049 | 39.713 | — |
| Synthetic cold | generated-30000 | extension | 8 | 26.131 | 24.813 | 26.467 | 24.869 | 29.480 | 41.442 | — |
| Synthetic cold | generated-30000 | regex | 8 | 25.877 | 25.142 | 26.612 | 24.582 | 29.536 | 42.935 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 71.004 | 69.609 | 70.783 | 69.703 | 76.082 | 103.734 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 36.029 | 34.987 | 36.277 | 34.634 | 39.860 | 49.836 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 25.337 | 24.199 | 26.608 | 25.072 | 29.806 | 38.292 | — |
| Synthetic cold | generated-30000 | first | 8 | 5.120 | 4.497 | 5.384 | 4.652 | 6.757 | 14.600 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.088 | 3.844 | 4.216 | 4.020 | 6.080 | 10.411 | — |
| Million entries warm | generated-1000000 | default | 1 | 86.482 | 86.222 | 86.261 | 86.152 | 96.615 | 200.873 | — |
| Million entries warm | generated-1000000 | all | 1 | 571.745 | 546.242 | 569.427 | 553.858 | 613.303 | 876.063 | 756.413 |
| Million entries warm | generated-1000000 | extension | 1 | 376.583 | 374.817 | 382.206 | 383.453 | 411.065 | 698.421 | 766.375 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 364.491 | 364.963 | 368.562 | 369.337 | 422.049 | 588.207 | 670.502 |
| Million entries warm | generated-1000000 | default | 8 | 32.010 | 31.693 | 31.897 | 31.529 | 36.849 | 80.873 | — |
| Million entries warm | generated-1000000 | all | 8 | 312.377 | 309.647 | 313.514 | 309.824 | 331.662 | 423.870 | — |
| Million entries warm | generated-1000000 | extension | 8 | 129.986 | 131.025 | 132.200 | 132.537 | 146.638 | 235.913 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 124.697 | 124.827 | 126.491 | 126.956 | 148.865 | 208.936 | — |
| Production warm | linux-6.12 | default | 1 | 65.096 | 64.938 | 65.338 | 64.996 | 69.898 | 115.816 | — |
| Production warm | linux-6.12 | all | 1 | 60.283 | 60.358 | 60.682 | 60.395 | 66.194 | 109.048 | 111.883 |
| Production warm | linux-6.12 | extension | 1 | 57.010 | 57.025 | 58.365 | 57.629 | 62.070 | 91.422 | 126.978 |
| Production warm | linux-6.12 | regex | 1 | 57.160 | 57.126 | 57.754 | 57.284 | 65.744 | 93.247 | — |
| Production warm | linux-6.12 | metadata | 1 | 187.743 | 186.254 | 185.855 | 185.876 | 201.609 | 404.354 | 253.687 |
| Production warm | linux-6.12 | sorted | 1 | 78.440 | 78.623 | 80.146 | 84.323 | 85.186 | 138.907 | 139.941 |
| Production warm | linux-6.12 | traversal-only | 1 | 57.685 | 57.707 | 58.959 | 59.327 | 65.393 | 89.229 | 123.635 |
| Production warm | linux-6.12 | first | 1 | 0.831 | 0.764 | 0.803 | 0.779 | 0.896 | 1.943 | — |
| Production warm | linux-6.12 | startup | 1 | 1.460 | 1.406 | 1.415 | 1.400 | 1.412 | 3.042 | — |
| Production warm | linux-6.12 | default | 8 | 30.853 | 24.005 | 24.729 | 27.695 | 32.227 | 46.358 | — |
| Production warm | linux-6.12 | all | 8 | 21.918 | 21.587 | 21.288 | 21.192 | 24.812 | 39.344 | — |
| Production warm | linux-6.12 | extension | 8 | 19.418 | 19.439 | 19.630 | 19.630 | 22.532 | 34.717 | — |
| Production warm | linux-6.12 | regex | 8 | 19.471 | 20.004 | 19.798 | 19.612 | 24.021 | 36.247 | — |
| Production warm | linux-6.12 | metadata | 8 | 57.798 | 57.627 | 57.307 | 57.647 | 69.319 | 132.140 | — |
| Production warm | linux-6.12 | sorted | 8 | 43.217 | 43.094 | 44.645 | 44.157 | 47.897 | 57.438 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 19.304 | 19.280 | 19.528 | 19.551 | 23.347 | 33.304 | — |
| Production warm | linux-6.12 | first | 8 | 0.801 | 0.762 | 0.790 | 0.764 | 0.876 | 2.351 | — |
| Production warm | linux-6.12 | startup | 8 | 0.740 | 0.718 | 0.721 | 0.731 | 0.787 | 1.339 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 47.199 | 47.218 | 47.439 | 47.092 | 51.719 | 79.814 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 38.447 | 38.834 | 39.496 | 38.601 | 41.381 | 63.628 | 80.839 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 36.814 | 36.888 | 38.336 | 37.279 | 39.373 | 55.490 | 87.014 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 37.060 | 37.248 | 37.313 | 37.148 | 40.830 | 56.392 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 77.905 | 78.049 | 77.571 | 77.606 | 82.708 | 162.707 | 124.616 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 46.567 | 46.585 | 46.455 | 46.284 | 48.811 | 68.446 | 86.837 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 37.081 | 36.999 | 38.101 | 37.036 | 40.558 | 54.912 | 84.728 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.804 | 0.760 | 0.804 | 0.739 | 0.857 | 1.891 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.745 | 0.716 | 0.767 | 0.724 | 0.816 | 1.348 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 17.245 | 17.514 | 17.232 | 17.240 | 20.182 | 32.697 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 13.795 | 13.756 | 13.655 | 13.544 | 15.562 | 24.193 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 12.629 | 12.595 | 12.768 | 12.695 | 14.599 | 21.486 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 12.608 | 12.832 | 12.732 | 12.680 | 14.922 | 22.640 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 24.523 | 24.696 | 24.392 | 24.448 | 29.350 | 53.085 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 22.283 | 22.113 | 22.039 | 21.916 | 25.229 | 31.326 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 12.776 | 12.988 | 13.060 | 12.765 | 14.690 | 21.205 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.793 | 0.774 | 0.801 | 0.771 | 0.882 | 2.455 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.748 | 0.721 | 0.734 | 0.729 | 0.806 | 1.350 | — |
| Production cold | linux-6.12 | default | 1 | 809.452 | 813.765 | 810.263 | 818.134 | 831.055 | 953.008 | — |
| Production cold | linux-6.12 | all | 1 | 815.424 | 810.200 | 807.484 | 798.537 | 834.491 | 899.491 | 859.758 |
| Production cold | linux-6.12 | extension | 1 | 817.306 | 799.518 | 791.662 | 803.896 | 817.383 | 856.714 | 892.228 |
| Production cold | linux-6.12 | regex | 1 | 832.498 | 797.080 | 817.484 | 791.543 | 846.472 | 849.162 | — |
| Production cold | linux-6.12 | metadata | 1 | 1263.403 | 1246.072 | 1252.830 | 1256.086 | 1268.936 | 1560.720 | 1343.915 |
| Production cold | linux-6.12 | sorted | 1 | 846.625 | 826.438 | 827.478 | 824.936 | 843.732 | 924.295 | 888.265 |
| Production cold | linux-6.12 | traversal-only | 1 | 795.729 | 813.978 | 794.588 | 795.552 | 810.912 | 860.247 | 866.353 |
| Production cold | linux-6.12 | first | 1 | 5.382 | 4.640 | 5.518 | 4.803 | 7.005 | 13.558 | — |
| Production cold | linux-6.12 | startup | 1 | 4.247 | 4.005 | 4.300 | 4.271 | 6.191 | 10.833 | — |
| Production cold | linux-6.12 | default | 8 | 274.440 | 268.262 | 271.843 | 274.336 | 271.277 | 306.045 | — |
| Production cold | linux-6.12 | all | 8 | 272.595 | 266.945 | 270.220 | 269.368 | 272.054 | 277.406 | — |
| Production cold | linux-6.12 | extension | 8 | 282.056 | 282.169 | 284.007 | 282.431 | 280.534 | 285.845 | — |
| Production cold | linux-6.12 | regex | 8 | 254.925 | 266.467 | 284.746 | 274.853 | 278.431 | 286.651 | — |
| Production cold | linux-6.12 | metadata | 8 | 235.154 | 234.762 | 236.646 | 234.637 | 246.016 | 316.519 | — |
| Production cold | linux-6.12 | sorted | 8 | 283.031 | 277.432 | 281.512 | 277.973 | 278.263 | 285.542 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 267.714 | 272.425 | 282.812 | 295.205 | 280.246 | 283.562 | — |
| Production cold | linux-6.12 | first | 8 | 5.375 | 4.604 | 5.436 | 4.769 | 6.918 | 14.762 | — |
| Production cold | linux-6.12 | startup | 8 | 4.217 | 3.926 | 4.291 | 4.151 | 6.037 | 10.774 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 729.609 | 723.464 | 728.520 | 729.734 | 729.985 | 792.834 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 691.578 | 714.811 | 701.966 | 699.082 | 708.328 | 751.086 | 758.775 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 709.047 | 694.534 | 697.992 | 727.354 | 703.591 | 739.649 | 763.552 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 715.687 | 707.648 | 726.496 | 725.968 | 711.665 | 744.417 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 839.329 | 831.624 | 836.151 | 827.729 | 834.601 | 962.507 | 883.480 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 719.375 | 730.656 | 719.534 | 711.636 | 736.779 | 776.610 | 768.391 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 698.481 | 698.114 | 713.447 | 710.059 | 704.541 | 734.354 | 758.314 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 5.458 | 4.796 | 5.659 | 4.930 | 7.150 | 13.619 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 4.408 | 4.081 | 4.492 | 4.352 | 6.241 | 10.788 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 236.928 | 234.969 | 241.573 | 242.142 | 238.145 | 254.905 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 236.096 | 233.370 | 236.725 | 234.772 | 237.756 | 243.592 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 231.975 | 224.734 | 239.099 | 239.202 | 241.707 | 242.153 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 241.167 | 232.232 | 241.945 | 238.508 | 242.063 | 241.266 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 180.678 | 180.321 | 176.694 | 175.965 | 174.463 | 192.556 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 246.375 | 236.599 | 243.566 | 243.705 | 241.107 | 246.260 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 235.274 | 233.964 | 237.987 | 240.979 | 242.299 | 241.547 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 5.624 | 4.948 | 5.670 | 5.038 | 7.075 | 14.860 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 4.452 | 4.074 | 4.432 | 4.312 | 6.259 | 11.328 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 25.522 | 25.647 | 25.634 | 25.527 | 29.120 | 43.413 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 25.014 | 25.078 | 25.241 | 24.981 | 28.355 | 42.295 | 57.614 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 25.146 | 25.178 | 25.650 | 25.212 | 28.592 | 43.657 | 61.450 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 24.409 | 24.643 | 24.773 | 24.564 | 28.259 | 37.626 | 59.467 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 10.216 | 10.300 | 10.307 | 10.368 | 15.184 | 18.873 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 10.080 | 10.171 | 10.199 | 9.964 | 14.490 | 18.082 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 9.903 | 10.226 | 10.087 | 9.944 | 14.430 | 18.848 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 9.591 | 9.416 | 9.472 | 9.406 | 14.288 | 16.975 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 584.599 | 582.899 | 580.347 | 596.220 | 600.881 | 635.749 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 582.338 | 578.483 | 565.547 | 583.692 | 578.072 | 622.843 | 612.791 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 580.323 | 581.269 | 573.349 | 578.812 | 587.654 | 613.057 | 617.637 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 581.237 | 574.405 | 594.237 | 583.553 | 575.516 | 611.303 | 638.168 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 163.130 | 172.717 | 163.752 | 176.524 | 168.813 | 194.532 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 165.223 | 187.977 | 164.386 | 184.612 | 175.544 | 191.242 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 168.373 | 160.017 | 180.180 | 164.467 | 184.066 | 164.051 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 176.568 | 158.862 | 176.652 | 165.727 | 177.894 | 174.177 | — |
