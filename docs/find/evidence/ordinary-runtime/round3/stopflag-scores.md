| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 34/36 | 34/36 |
| Synthetic cold | 32/36 | 35/36 | 32/36 | 35/36 |
| Million entries warm | 6/8 | 7/8 | 7/8 | 6/8 |
| Production warm | 31/36 | 32/36 | 31/36 | 32/36 |
| Production cold | 26/36 | 26/36 | 22/36 | 23/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 6/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.165 | 1.093 | 1.133 | 1.112 | 1.109 | 3.399 | — |
| Synthetic warm | kujo-source | all | 1 | 0.861 | 0.831 | 0.844 | 0.834 | 0.939 | 2.000 | 1.055 |
| Synthetic warm | kujo-source | extension | 1 | 0.868 | 0.803 | 0.848 | 0.850 | 0.955 | 2.221 | 1.089 |
| Synthetic warm | kujo-source | regex | 1 | 0.802 | 0.762 | 0.786 | 0.776 | 0.927 | 1.984 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.982 | 0.956 | 0.977 | 0.964 | 1.085 | 2.607 | 1.189 |
| Synthetic warm | kujo-source | sorted | 1 | 2.059 | 2.046 | 2.045 | 2.030 | 2.157 | 3.174 | 2.124 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.810 | 0.790 | 0.799 | 0.774 | 0.946 | 1.838 | 1.000 |
| Synthetic warm | kujo-source | first | 1 | 0.710 | 0.684 | 0.721 | 0.667 | 0.776 | 1.590 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.665 | 0.644 | 0.690 | 0.639 | 0.708 | 1.201 | — |
| Synthetic warm | kujo-source | default | 8 | 1.122 | 1.105 | 1.152 | 1.109 | 1.358 | 4.636 | — |
| Synthetic warm | kujo-source | all | 8 | 0.844 | 0.836 | 0.886 | 0.845 | 1.211 | 3.401 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.834 | 0.852 | 0.856 | 0.817 | 1.187 | 3.494 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.804 | 0.786 | 0.796 | 0.772 | 1.235 | 3.467 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.342 | 1.346 | 1.297 | 1.340 | 1.364 | 4.685 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.076 | 2.051 | 2.088 | 2.034 | 2.389 | 5.534 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.815 | 0.803 | 0.827 | 0.785 | 1.243 | 3.268 | — |
| Synthetic warm | kujo-source | first | 8 | 0.692 | 0.662 | 0.685 | 0.654 | 0.772 | 1.906 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.665 | 0.636 | 0.665 | 0.636 | 0.699 | 1.193 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.520 | 3.481 | 3.546 | 3.414 | 3.686 | 8.294 | — |
| Synthetic warm | generated-30000 | all | 1 | 11.920 | 12.008 | 11.980 | 11.982 | 12.656 | 20.436 | 16.501 |
| Synthetic warm | generated-30000 | extension | 1 | 11.742 | 11.681 | 11.754 | 11.679 | 11.585 | 19.425 | 19.636 |
| Synthetic warm | generated-30000 | regex | 1 | 11.712 | 11.674 | 11.672 | 11.642 | 12.767 | 19.807 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 37.557 | 37.528 | 37.249 | 37.307 | 42.401 | 104.988 | 43.486 |
| Synthetic warm | generated-30000 | sorted | 1 | 17.377 | 17.645 | 17.411 | 17.305 | 18.234 | 26.386 | 20.883 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 11.108 | 11.076 | 11.092 | 11.083 | 11.929 | 17.590 | 17.425 |
| Synthetic warm | generated-30000 | first | 1 | 0.684 | 0.654 | 0.698 | 0.660 | 0.767 | 1.688 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.682 | 0.647 | 0.655 | 0.639 | 0.712 | 1.227 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.281 | 2.151 | 2.251 | 2.200 | 2.294 | 7.051 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.939 | 5.044 | 4.869 | 4.916 | 5.369 | 11.116 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.659 | 4.743 | 4.660 | 4.673 | 4.933 | 9.810 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.666 | 4.622 | 4.618 | 4.584 | 5.422 | 10.782 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 13.020 | 13.084 | 13.096 | 12.901 | 15.189 | 32.375 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 12.016 | 12.181 | 12.018 | 11.857 | 12.458 | 15.956 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.390 | 4.352 | 4.362 | 4.369 | 4.892 | 8.719 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.676 | 0.681 | 0.701 | 0.674 | 0.780 | 2.362 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.644 | 0.635 | 0.649 | 0.622 | 0.724 | 1.202 | — |
| Synthetic cold | kujo-source | default | 1 | 12.285 | 10.363 | 12.078 | 10.630 | 12.930 | 23.722 | — |
| Synthetic cold | kujo-source | all | 1 | 8.865 | 7.376 | 9.012 | 7.534 | 10.217 | 17.990 | 9.881 |
| Synthetic cold | kujo-source | extension | 1 | 9.284 | 7.506 | 9.559 | 7.782 | 10.071 | 20.076 | 10.086 |
| Synthetic cold | kujo-source | regex | 1 | 8.911 | 7.204 | 9.226 | 7.427 | 10.385 | 20.107 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.697 | 8.247 | 9.937 | 8.460 | 10.503 | 20.323 | 10.430 |
| Synthetic cold | kujo-source | sorted | 1 | 14.652 | 14.661 | 14.716 | 14.675 | 15.533 | 23.195 | 14.198 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.057 | 8.441 | 10.065 | 8.593 | 10.423 | 18.712 | 9.857 |
| Synthetic cold | kujo-source | first | 1 | 6.700 | 5.305 | 6.784 | 5.538 | 8.192 | 15.814 | — |
| Synthetic cold | kujo-source | startup | 1 | 4.866 | 4.457 | 4.839 | 4.627 | 6.936 | 13.096 | — |
| Synthetic cold | kujo-source | default | 8 | 10.847 | 9.350 | 11.084 | 9.482 | 11.417 | 23.781 | — |
| Synthetic cold | kujo-source | all | 8 | 8.242 | 6.575 | 8.476 | 6.775 | 9.033 | 18.120 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.782 | 6.710 | 8.955 | 6.940 | 9.073 | 20.876 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.155 | 6.452 | 8.534 | 6.632 | 9.168 | 20.522 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.049 | 7.237 | 9.149 | 7.537 | 9.147 | 21.086 | — |
| Synthetic cold | kujo-source | sorted | 8 | 14.800 | 14.643 | 14.824 | 14.653 | 14.672 | 23.672 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.712 | 7.852 | 9.644 | 8.251 | 9.284 | 20.075 | — |
| Synthetic cold | kujo-source | first | 8 | 6.616 | 5.425 | 6.721 | 5.502 | 8.034 | 17.229 | — |
| Synthetic cold | kujo-source | startup | 8 | 4.973 | 4.505 | 4.902 | 4.615 | 7.071 | 13.182 | — |
| Synthetic cold | generated-30000 | default | 1 | 47.361 | 46.040 | 48.344 | 46.737 | 49.629 | 63.023 | — |
| Synthetic cold | generated-30000 | all | 1 | 99.826 | 98.187 | 99.433 | 98.455 | 103.060 | 117.385 | 105.392 |
| Synthetic cold | generated-30000 | extension | 1 | 100.626 | 97.787 | 99.977 | 98.987 | 100.938 | 117.676 | 109.868 |
| Synthetic cold | generated-30000 | regex | 1 | 100.558 | 98.917 | 99.583 | 97.786 | 103.667 | 117.604 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 260.588 | 259.502 | 260.559 | 260.132 | 262.900 | 333.702 | 266.497 |
| Synthetic cold | generated-30000 | sorted | 1 | 111.820 | 110.610 | 111.790 | 110.337 | 114.098 | 132.447 | 113.379 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 103.638 | 101.244 | 102.356 | 101.811 | 104.424 | 117.244 | 110.423 |
| Synthetic cold | generated-30000 | first | 1 | 6.600 | 5.180 | 6.708 | 5.296 | 8.238 | 16.987 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.899 | 4.329 | 4.950 | 4.517 | 6.897 | 13.162 | — |
| Synthetic cold | generated-30000 | default | 8 | 24.032 | 23.145 | 23.451 | 23.737 | 21.095 | 37.044 | — |
| Synthetic cold | generated-30000 | all | 8 | 25.290 | 21.492 | 24.435 | 24.043 | 26.932 | 35.741 | — |
| Synthetic cold | generated-30000 | extension | 8 | 26.218 | 23.309 | 25.424 | 23.935 | 25.730 | 37.993 | — |
| Synthetic cold | generated-30000 | regex | 8 | 25.465 | 22.698 | 25.633 | 22.905 | 25.721 | 40.078 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 67.270 | 64.945 | 66.087 | 65.198 | 68.194 | 94.408 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 35.870 | 33.648 | 36.081 | 33.642 | 36.693 | 49.299 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 25.282 | 24.841 | 25.202 | 24.781 | 26.843 | 35.749 | — |
| Synthetic cold | generated-30000 | first | 8 | 6.481 | 5.212 | 6.651 | 5.405 | 8.131 | 17.451 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.829 | 4.501 | 4.777 | 4.582 | 6.965 | 13.225 | — |
| Million entries warm | generated-1000000 | default | 1 | 184.454 | 227.322 | 233.732 | 160.219 | 114.218 | 450.987 | — |
| Million entries warm | generated-1000000 | all | 1 | 527.800 | 540.605 | 540.405 | 530.674 | 560.362 | 767.826 | 677.861 |
| Million entries warm | generated-1000000 | extension | 1 | 370.146 | 350.942 | 348.682 | 468.972 | 364.186 | 575.583 | 607.979 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 334.756 | 335.429 | 336.281 | 337.494 | 365.748 | 498.498 | 531.770 |
| Million entries warm | generated-1000000 | default | 8 | 26.950 | 26.496 | 26.607 | 26.326 | 29.479 | 69.045 | — |
| Million entries warm | generated-1000000 | all | 8 | 297.095 | 297.883 | 292.302 | 292.597 | 309.235 | 372.708 | — |
| Million entries warm | generated-1000000 | extension | 8 | 112.747 | 113.122 | 112.515 | 112.703 | 121.279 | 185.857 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 107.762 | 108.042 | 108.092 | 108.826 | 120.744 | 164.503 | — |
| Production warm | linux-6.12 | default | 1 | 60.294 | 59.812 | 60.550 | 60.171 | 60.132 | 93.472 | — |
| Production warm | linux-6.12 | all | 1 | 50.874 | 51.197 | 51.204 | 50.840 | 53.838 | 86.166 | 83.161 |
| Production warm | linux-6.12 | extension | 1 | 49.531 | 49.560 | 49.547 | 49.722 | 51.503 | 72.838 | 95.449 |
| Production warm | linux-6.12 | regex | 1 | 51.099 | 51.124 | 51.157 | 50.900 | 55.820 | 76.032 | — |
| Production warm | linux-6.12 | metadata | 1 | 152.049 | 150.346 | 152.266 | 151.228 | 162.013 | 335.309 | 192.671 |
| Production warm | linux-6.12 | sorted | 1 | 67.266 | 68.174 | 66.612 | 66.918 | 69.581 | 101.600 | 98.327 |
| Production warm | linux-6.12 | traversal-only | 1 | 49.858 | 50.699 | 50.382 | 51.198 | 53.854 | 74.821 | 91.752 |
| Production warm | linux-6.12 | first | 1 | 0.725 | 0.715 | 0.718 | 0.718 | 0.793 | 1.717 | — |
| Production warm | linux-6.12 | startup | 1 | 7.293 | 0.867 | 6.296 | 0.760 | 0.823 | 8.782 | — |
| Production warm | linux-6.12 | default | 8 | 25.500 | 22.858 | 21.579 | 20.694 | 29.113 | 40.286 | — |
| Production warm | linux-6.12 | all | 8 | 18.057 | 17.822 | 17.947 | 17.775 | 20.012 | 31.563 | — |
| Production warm | linux-6.12 | extension | 8 | 16.488 | 16.575 | 16.533 | 16.498 | 18.418 | 28.705 | — |
| Production warm | linux-6.12 | regex | 8 | 16.451 | 16.560 | 16.496 | 16.462 | 18.760 | 27.986 | — |
| Production warm | linux-6.12 | metadata | 8 | 50.836 | 51.057 | 50.827 | 50.825 | 55.594 | 108.797 | — |
| Production warm | linux-6.12 | sorted | 8 | 39.755 | 39.841 | 40.446 | 40.097 | 40.456 | 50.348 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 16.324 | 16.408 | 16.333 | 16.418 | 18.115 | 27.264 | — |
| Production warm | linux-6.12 | first | 8 | 0.717 | 0.708 | 0.706 | 0.678 | 0.800 | 2.128 | — |
| Production warm | linux-6.12 | startup | 8 | 0.663 | 0.644 | 0.654 | 0.645 | 0.711 | 1.229 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 40.248 | 40.466 | 40.709 | 40.555 | 39.752 | 65.068 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 33.324 | 33.477 | 33.251 | 33.273 | 33.114 | 49.752 | 59.701 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 31.906 | 32.309 | 31.836 | 31.812 | 31.603 | 44.739 | 63.540 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 32.459 | 32.339 | 32.352 | 32.402 | 33.265 | 44.532 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 60.865 | 60.642 | 60.280 | 59.995 | 62.966 | 132.584 | 87.512 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 39.018 | 38.956 | 39.105 | 39.083 | 39.227 | 54.965 | 64.810 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 31.444 | 31.676 | 31.563 | 31.833 | 31.967 | 42.540 | 60.707 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.689 | 0.661 | 0.688 | 0.681 | 0.750 | 1.634 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.650 | 0.631 | 0.638 | 0.626 | 0.696 | 1.171 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.500 | 14.588 | 14.447 | 14.490 | 15.433 | 25.415 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 11.290 | 11.426 | 11.411 | 11.388 | 12.626 | 19.518 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 10.755 | 10.619 | 10.585 | 10.572 | 11.525 | 17.932 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 10.470 | 10.472 | 10.489 | 10.511 | 11.533 | 17.783 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 20.893 | 21.538 | 20.544 | 20.558 | 22.870 | 43.192 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 18.274 | 17.866 | 17.960 | 18.162 | 20.764 | 24.898 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 10.481 | 10.453 | 10.524 | 10.435 | 11.921 | 16.682 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.698 | 0.681 | 0.714 | 0.669 | 0.789 | 2.932 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.666 | 0.637 | 0.663 | 0.649 | 0.731 | 1.207 | — |
| Production cold | linux-6.12 | default | 1 | 863.143 | 861.178 | 867.172 | 862.258 | 867.450 | 961.978 | — |
| Production cold | linux-6.12 | all | 1 | 856.325 | 856.208 | 860.909 | 852.722 | 859.730 | 904.817 | 889.580 |
| Production cold | linux-6.12 | extension | 1 | 847.984 | 846.349 | 848.337 | 846.771 | 851.603 | 879.367 | 891.785 |
| Production cold | linux-6.12 | regex | 1 | 845.237 | 844.875 | 846.029 | 841.736 | 851.788 | 880.510 | — |
| Production cold | linux-6.12 | metadata | 1 | 1266.900 | 1268.232 | 1261.067 | 1255.694 | 1274.872 | 1509.465 | 1303.167 |
| Production cold | linux-6.12 | sorted | 1 | 869.825 | 864.125 | 867.001 | 869.593 | 870.806 | 920.089 | 892.959 |
| Production cold | linux-6.12 | traversal-only | 1 | 851.258 | 857.679 | 851.726 | 848.149 | 854.410 | 878.389 | 886.652 |
| Production cold | linux-6.12 | first | 1 | 6.716 | 5.351 | 6.906 | 5.531 | 8.394 | 16.737 | — |
| Production cold | linux-6.12 | startup | 1 | 4.920 | 4.485 | 4.927 | 4.655 | 7.079 | 13.238 | — |
| Production cold | linux-6.12 | default | 8 | 276.958 | 271.850 | 275.024 | 275.313 | 273.312 | 301.345 | — |
| Production cold | linux-6.12 | all | 8 | 274.201 | 274.406 | 267.562 | 264.424 | 273.363 | 278.865 | — |
| Production cold | linux-6.12 | extension | 8 | 269.517 | 278.691 | 286.126 | 283.705 | 282.574 | 284.907 | — |
| Production cold | linux-6.12 | regex | 8 | 287.131 | 283.789 | 282.819 | 282.714 | 281.504 | 286.519 | — |
| Production cold | linux-6.12 | metadata | 8 | 213.173 | 212.066 | 212.978 | 212.446 | 220.521 | 282.536 | — |
| Production cold | linux-6.12 | sorted | 8 | 284.404 | 284.677 | 281.825 | 282.102 | 284.574 | 287.078 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 285.080 | 279.946 | 281.854 | 283.419 | 281.725 | 286.320 | — |
| Production cold | linux-6.12 | first | 8 | 6.635 | 5.264 | 6.768 | 5.480 | 8.173 | 17.285 | — |
| Production cold | linux-6.12 | startup | 8 | 4.930 | 4.431 | 4.944 | 4.639 | 7.150 | 13.311 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 745.598 | 743.907 | 745.811 | 741.955 | 739.964 | 773.850 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 733.136 | 728.855 | 731.970 | 729.808 | 734.485 | 763.587 | 756.321 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 739.395 | 732.852 | 730.649 | 729.551 | 733.805 | 755.778 | 762.119 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 724.254 | 723.657 | 725.997 | 727.709 | 730.506 | 746.574 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 834.328 | 833.233 | 837.478 | 841.981 | 839.506 | 929.154 | 867.858 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 736.970 | 733.248 | 734.284 | 733.747 | 738.568 | 769.127 | 755.233 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 725.797 | 723.510 | 728.987 | 724.910 | 727.537 | 740.887 | 754.836 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.845 | 5.485 | 7.079 | 5.743 | 8.538 | 16.474 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.239 | 4.753 | 5.085 | 4.938 | 7.248 | 13.584 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 242.296 | 238.884 | 242.317 | 241.524 | 238.385 | 245.997 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 236.238 | 238.630 | 241.912 | 237.971 | 237.050 | 244.245 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 235.454 | 240.139 | 240.062 | 240.758 | 238.454 | 243.526 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 227.043 | 239.819 | 243.217 | 241.447 | 225.341 | 243.015 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 186.946 | 173.542 | 186.090 | 178.764 | 178.610 | 191.179 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 247.260 | 239.540 | 244.587 | 246.260 | 243.612 | 249.888 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 226.306 | 240.873 | 240.284 | 241.683 | 238.575 | 243.270 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.852 | 5.493 | 7.011 | 5.817 | 8.329 | 17.097 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.137 | 4.786 | 5.242 | 4.743 | 7.343 | 13.608 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 22.160 | 22.225 | 21.737 | 22.280 | 23.628 | 32.492 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 21.329 | 21.397 | 21.317 | 21.362 | 22.678 | 31.774 | 40.979 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 21.546 | 21.428 | 21.466 | 21.779 | 22.963 | 33.289 | 43.944 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 21.931 | 21.921 | 21.962 | 21.902 | 23.319 | 30.142 | 44.363 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 8.268 | 8.333 | 8.397 | 8.344 | 11.709 | 15.544 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 8.275 | 8.147 | 8.073 | 8.073 | 11.279 | 15.050 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 8.244 | 8.210 | 8.339 | 8.286 | 11.401 | 15.334 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 7.880 | 7.800 | 7.891 | 7.778 | 11.176 | 13.846 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 565.510 | 563.068 | 566.207 | 563.983 | 569.245 | 596.610 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 564.775 | 565.032 | 564.391 | 563.737 | 569.892 | 590.248 | 583.788 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 565.703 | 562.465 | 564.424 | 562.404 | 566.723 | 597.436 | 584.516 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 566.410 | 564.570 | 567.200 | 566.216 | 566.937 | 580.954 | 587.295 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 145.406 | 165.985 | 175.254 | 172.726 | 189.459 | 177.232 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 160.971 | 187.095 | 159.395 | 183.485 | 173.729 | 192.406 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 160.025 | 191.096 | 170.842 | 191.381 | 159.698 | 186.897 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 173.269 | 159.520 | 179.599 | 190.549 | 184.012 | 168.328 | — |
