| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 32/36 | 35/36 | 31/36 | 34/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 7/8 |
| Production warm | 35/36 | 36/36 | 36/36 | 35/36 |
| Production cold | 26/36 | 29/36 | 28/36 | 26/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 5/8 | 8/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.189 | 1.200 | 1.207 | 1.125 | 1.297 | 4.359 | — |
| Synthetic warm | kujo-source | all | 1 | 0.878 | 0.867 | 0.877 | 0.821 | 0.960 | 2.229 | 1.100 |
| Synthetic warm | kujo-source | extension | 1 | 0.872 | 0.842 | 0.886 | 0.832 | 0.973 | 2.475 | 1.158 |
| Synthetic warm | kujo-source | regex | 1 | 0.804 | 0.784 | 0.781 | 0.786 | 0.973 | 2.277 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.987 | 0.927 | 0.958 | 0.939 | 1.104 | 2.753 | 1.168 |
| Synthetic warm | kujo-source | sorted | 1 | 2.305 | 2.249 | 2.342 | 2.290 | 2.335 | 3.577 | 2.321 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.795 | 0.789 | 0.830 | 0.778 | 1.015 | 2.064 | 1.054 |
| Synthetic warm | kujo-source | first | 1 | 0.719 | 0.691 | 0.745 | 0.694 | 0.784 | 1.763 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.696 | 0.672 | 0.697 | 0.644 | 0.746 | 1.266 | — |
| Synthetic warm | kujo-source | default | 8 | 1.675 | 1.598 | 1.212 | 1.152 | 1.751 | 5.492 | — |
| Synthetic warm | kujo-source | all | 8 | 0.906 | 0.882 | 0.930 | 0.862 | 1.415 | 3.938 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.904 | 0.841 | 0.911 | 0.845 | 1.378 | 4.038 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.847 | 0.805 | 0.857 | 0.781 | 1.466 | 4.638 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.460 | 1.441 | 0.998 | 0.928 | 1.482 | 4.222 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.391 | 2.420 | 2.411 | 2.397 | 2.866 | 5.502 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.821 | 0.839 | 0.849 | 0.813 | 1.482 | 3.797 | — |
| Synthetic warm | kujo-source | first | 8 | 0.780 | 0.735 | 0.781 | 0.716 | 0.870 | 2.981 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.719 | 0.695 | 0.712 | 0.672 | 0.804 | 1.373 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.255 | 3.133 | 3.314 | 3.198 | 3.759 | 9.999 | — |
| Synthetic warm | generated-30000 | all | 1 | 10.721 | 10.692 | 10.666 | 10.584 | 12.030 | 23.005 | 15.032 |
| Synthetic warm | generated-30000 | extension | 1 | 10.233 | 10.232 | 10.117 | 10.086 | 11.345 | 22.792 | 21.959 |
| Synthetic warm | generated-30000 | regex | 1 | 10.370 | 10.331 | 10.366 | 10.182 | 12.797 | 23.503 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 34.165 | 34.425 | 34.427 | 34.512 | 37.852 | 87.163 | 39.629 |
| Synthetic warm | generated-30000 | sorted | 1 | 18.501 | 18.323 | 18.705 | 18.403 | 20.146 | 33.187 | 22.773 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 9.664 | 9.674 | 9.666 | 9.580 | 11.678 | 19.174 | 18.405 |
| Synthetic warm | generated-30000 | first | 1 | 0.768 | 0.688 | 0.746 | 0.710 | 0.797 | 1.901 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.723 | 0.681 | 0.710 | 0.678 | 0.771 | 1.302 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.641 | 2.680 | 2.764 | 2.567 | 3.010 | 8.217 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.818 | 5.802 | 5.789 | 5.929 | 6.922 | 14.319 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.304 | 5.242 | 5.254 | 5.311 | 6.160 | 14.405 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.280 | 5.451 | 5.712 | 5.359 | 6.983 | 14.610 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 13.849 | 13.922 | 14.021 | 14.048 | 16.002 | 32.558 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 14.241 | 15.311 | 13.727 | 13.772 | 14.831 | 20.708 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.918 | 4.943 | 4.948 | 5.219 | 6.151 | 11.054 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.738 | 0.729 | 0.741 | 0.683 | 0.779 | 3.944 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.691 | 0.672 | 0.710 | 0.682 | 0.732 | 1.235 | — |
| Synthetic cold | kujo-source | default | 1 | 12.278 | 10.413 | 12.087 | 10.643 | 12.561 | 23.546 | — |
| Synthetic cold | kujo-source | all | 1 | 8.567 | 7.543 | 8.095 | 7.627 | 9.965 | 17.045 | 9.889 |
| Synthetic cold | kujo-source | extension | 1 | 8.542 | 7.726 | 8.877 | 7.420 | 9.818 | 18.705 | 9.735 |
| Synthetic cold | kujo-source | regex | 1 | 8.685 | 7.154 | 8.509 | 7.119 | 9.950 | 18.839 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.342 | 8.155 | 9.054 | 7.965 | 9.878 | 19.628 | 10.116 |
| Synthetic cold | kujo-source | sorted | 1 | 14.825 | 14.700 | 14.905 | 14.848 | 15.521 | 22.975 | 14.351 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.486 | 7.215 | 8.390 | 7.434 | 10.034 | 18.012 | 10.138 |
| Synthetic cold | kujo-source | first | 1 | 6.462 | 5.536 | 6.823 | 5.608 | 8.047 | 15.529 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.288 | 5.100 | 5.322 | 4.674 | 7.401 | 13.122 | — |
| Synthetic cold | kujo-source | default | 8 | 10.719 | 9.497 | 11.580 | 9.880 | 11.267 | 23.798 | — |
| Synthetic cold | kujo-source | all | 8 | 8.278 | 6.497 | 8.332 | 7.077 | 9.082 | 17.823 | — |
| Synthetic cold | kujo-source | extension | 8 | 7.995 | 6.540 | 8.906 | 7.199 | 9.029 | 19.894 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.079 | 6.637 | 8.110 | 6.697 | 9.077 | 19.915 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.673 | 7.322 | 8.914 | 7.517 | 9.054 | 19.881 | — |
| Synthetic cold | kujo-source | sorted | 8 | 15.537 | 15.025 | 15.536 | 15.701 | 16.221 | 24.508 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.211 | 6.513 | 8.066 | 6.694 | 9.571 | 18.234 | — |
| Synthetic cold | kujo-source | first | 8 | 6.538 | 5.482 | 6.712 | 5.705 | 8.145 | 16.280 | — |
| Synthetic cold | kujo-source | startup | 8 | 5.541 | 5.394 | 5.561 | 4.908 | 7.836 | 14.419 | — |
| Synthetic cold | generated-30000 | default | 1 | 47.556 | 45.379 | 50.182 | 47.657 | 46.573 | 63.015 | — |
| Synthetic cold | generated-30000 | all | 1 | 95.493 | 92.495 | 93.281 | 90.955 | 95.037 | 117.148 | 100.017 |
| Synthetic cold | generated-30000 | extension | 1 | 89.671 | 89.999 | 89.453 | 87.872 | 96.906 | 112.490 | 104.291 |
| Synthetic cold | generated-30000 | regex | 1 | 91.458 | 90.311 | 90.679 | 86.994 | 92.911 | 118.491 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 190.204 | 190.837 | 191.545 | 191.823 | 196.119 | 249.148 | 199.898 |
| Synthetic cold | generated-30000 | sorted | 1 | 105.476 | 102.126 | 104.313 | 101.022 | 103.610 | 126.291 | 108.633 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 88.391 | 89.969 | 89.788 | 89.274 | 94.384 | 107.934 | 100.207 |
| Synthetic cold | generated-30000 | first | 1 | 6.249 | 5.280 | 6.194 | 5.461 | 7.885 | 15.564 | — |
| Synthetic cold | generated-30000 | startup | 1 | 4.748 | 4.526 | 4.867 | 4.377 | 6.792 | 12.144 | — |
| Synthetic cold | generated-30000 | default | 8 | 20.413 | 18.532 | 20.500 | 18.996 | 20.845 | 31.434 | — |
| Synthetic cold | generated-30000 | all | 8 | 23.204 | 26.440 | 23.061 | 22.439 | 23.641 | 36.320 | — |
| Synthetic cold | generated-30000 | extension | 8 | 23.214 | 21.938 | 23.761 | 22.023 | 23.001 | 37.240 | — |
| Synthetic cold | generated-30000 | regex | 8 | 23.076 | 22.148 | 23.098 | 21.603 | 23.658 | 38.275 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 61.366 | 60.559 | 62.100 | 60.258 | 65.170 | 90.453 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 34.462 | 33.092 | 35.688 | 34.045 | 35.590 | 48.297 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 22.575 | 21.378 | 23.567 | 26.833 | 23.733 | 35.667 | — |
| Synthetic cold | generated-30000 | first | 8 | 6.247 | 5.425 | 6.954 | 5.777 | 7.657 | 16.679 | — |
| Synthetic cold | generated-30000 | startup | 8 | 4.783 | 4.475 | 4.776 | 4.524 | 6.980 | 11.891 | — |
| Million entries warm | generated-1000000 | default | 1 | 94.864 | 100.406 | 69.059 | 103.374 | 81.082 | 304.817 | — |
| Million entries warm | generated-1000000 | all | 1 | 308.924 | 309.552 | 310.211 | 315.409 | 354.782 | 679.887 | 447.554 |
| Million entries warm | generated-1000000 | extension | 1 | 290.613 | 291.062 | 290.598 | 290.871 | 323.142 | 640.258 | 669.008 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 281.165 | 280.793 | 287.552 | 286.151 | 344.129 | 521.531 | 563.106 |
| Million entries warm | generated-1000000 | default | 8 | 31.248 | 31.296 | 31.320 | 31.139 | 39.218 | 107.328 | — |
| Million entries warm | generated-1000000 | all | 8 | 135.203 | 135.108 | 134.413 | 134.190 | 163.594 | 284.934 | — |
| Million entries warm | generated-1000000 | extension | 8 | 124.367 | 126.466 | 125.406 | 124.025 | 146.825 | 279.644 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 120.056 | 119.746 | 119.883 | 120.409 | 151.537 | 229.855 | — |
| Production warm | linux-6.12 | default | 1 | 49.582 | 49.484 | 49.749 | 49.745 | 53.600 | 103.807 | — |
| Production warm | linux-6.12 | all | 1 | 44.956 | 44.566 | 45.066 | 44.927 | 49.505 | 93.633 | 70.412 |
| Production warm | linux-6.12 | extension | 1 | 50.816 | 46.600 | 45.982 | 47.045 | 46.689 | 92.958 | 104.248 |
| Production warm | linux-6.12 | regex | 1 | 42.350 | 42.235 | 42.405 | 42.511 | 50.114 | 76.547 | — |
| Production warm | linux-6.12 | metadata | 1 | 113.378 | 112.941 | 113.227 | 113.871 | 125.715 | 262.876 | 144.870 |
| Production warm | linux-6.12 | sorted | 1 | 63.416 | 63.216 | 63.142 | 63.062 | 68.041 | 106.550 | 87.803 |
| Production warm | linux-6.12 | traversal-only | 1 | 42.200 | 42.024 | 42.229 | 42.024 | 48.493 | 72.227 | 81.559 |
| Production warm | linux-6.12 | first | 1 | 0.746 | 0.745 | 0.761 | 0.731 | 0.854 | 1.973 | — |
| Production warm | linux-6.12 | startup | 1 | 0.711 | 0.675 | 0.684 | 0.661 | 0.768 | 1.331 | — |
| Production warm | linux-6.12 | default | 8 | 21.567 | 21.425 | 21.533 | 21.253 | 24.922 | 46.080 | — |
| Production warm | linux-6.12 | all | 8 | 19.461 | 19.221 | 19.265 | 19.284 | 23.036 | 39.352 | — |
| Production warm | linux-6.12 | extension | 8 | 18.144 | 17.961 | 18.022 | 18.040 | 21.465 | 36.584 | — |
| Production warm | linux-6.12 | regex | 8 | 18.095 | 18.204 | 18.137 | 18.126 | 23.165 | 38.831 | — |
| Production warm | linux-6.12 | metadata | 8 | 45.294 | 45.440 | 45.325 | 45.647 | 52.550 | 99.643 | — |
| Production warm | linux-6.12 | sorted | 8 | 41.849 | 42.283 | 41.543 | 41.409 | 45.703 | 59.719 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 17.933 | 17.909 | 17.794 | 17.735 | 22.408 | 34.594 | — |
| Production warm | linux-6.12 | first | 8 | 0.747 | 0.717 | 0.765 | 0.710 | 0.827 | 2.371 | — |
| Production warm | linux-6.12 | startup | 8 | 0.684 | 0.694 | 0.722 | 0.656 | 0.736 | 1.258 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 35.112 | 34.876 | 34.896 | 34.984 | 40.926 | 76.551 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 27.499 | 27.353 | 27.505 | 27.527 | 28.903 | 58.039 | 45.223 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 26.063 | 26.046 | 26.396 | 26.171 | 27.104 | 41.299 | 53.350 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 25.669 | 25.809 | 26.030 | 26.044 | 28.632 | 41.496 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 47.681 | 47.724 | 47.987 | 47.686 | 51.705 | 103.871 | 66.778 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 34.138 | 34.247 | 34.344 | 34.390 | 36.051 | 73.404 | 51.253 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 25.718 | 25.718 | 26.118 | 25.787 | 28.034 | 39.846 | 49.421 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.729 | 0.703 | 0.736 | 0.673 | 0.796 | 1.749 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.679 | 0.669 | 0.703 | 0.669 | 0.728 | 1.237 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 16.302 | 16.201 | 16.283 | 16.320 | 20.723 | 34.212 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 12.338 | 12.444 | 12.401 | 12.287 | 14.067 | 22.837 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 11.157 | 11.175 | 11.124 | 11.176 | 13.003 | 20.556 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 11.404 | 11.358 | 11.413 | 11.265 | 13.582 | 21.578 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 20.219 | 20.377 | 19.998 | 20.201 | 23.007 | 42.603 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 20.288 | 20.192 | 20.377 | 20.533 | 22.210 | 29.247 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 11.140 | 11.112 | 11.025 | 10.923 | 13.082 | 20.125 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.724 | 0.729 | 0.729 | 0.692 | 0.822 | 2.916 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.699 | 0.674 | 0.669 | 0.644 | 0.738 | 1.269 | — |
| Production cold | linux-6.12 | default | 1 | 791.704 | 780.570 | 794.375 | 814.144 | 784.279 | 940.791 | — |
| Production cold | linux-6.12 | all | 1 | 808.819 | 795.373 | 823.547 | 809.618 | 807.821 | 884.125 | 821.427 |
| Production cold | linux-6.12 | extension | 1 | 825.156 | 814.046 | 823.653 | 831.817 | 834.661 | 877.004 | 885.460 |
| Production cold | linux-6.12 | regex | 1 | 774.680 | 773.296 | 767.673 | 774.054 | 788.911 | 812.264 | — |
| Production cold | linux-6.12 | metadata | 1 | 1049.206 | 1037.655 | 1039.775 | 1035.980 | 1062.578 | 1289.858 | 1095.687 |
| Production cold | linux-6.12 | sorted | 1 | 813.814 | 800.147 | 812.439 | 812.373 | 821.554 | 912.448 | 851.235 |
| Production cold | linux-6.12 | traversal-only | 1 | 791.715 | 776.564 | 775.945 | 772.142 | 788.642 | 822.062 | 831.956 |
| Production cold | linux-6.12 | first | 1 | 6.492 | 5.691 | 6.542 | 5.533 | 8.271 | 16.135 | — |
| Production cold | linux-6.12 | startup | 1 | 5.253 | 4.829 | 5.125 | 4.718 | 7.528 | 12.519 | — |
| Production cold | linux-6.12 | default | 8 | 319.879 | 297.345 | 306.698 | 292.222 | 296.745 | 353.291 | — |
| Production cold | linux-6.12 | all | 8 | 288.713 | 318.165 | 313.281 | 293.199 | 321.893 | 331.478 | — |
| Production cold | linux-6.12 | extension | 8 | 319.122 | 290.715 | 291.860 | 305.968 | 324.378 | 330.364 | — |
| Production cold | linux-6.12 | regex | 8 | 316.257 | 310.559 | 293.374 | 315.800 | 322.322 | 334.626 | — |
| Production cold | linux-6.12 | metadata | 8 | 311.634 | 304.278 | 308.320 | 325.229 | 331.834 | 340.594 | — |
| Production cold | linux-6.12 | sorted | 8 | 338.108 | 338.297 | 342.173 | 338.355 | 336.373 | 345.947 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 312.742 | 299.664 | 320.310 | 310.756 | 305.298 | 330.724 | — |
| Production cold | linux-6.12 | first | 8 | 6.819 | 5.451 | 6.558 | 5.526 | 8.249 | 16.386 | — |
| Production cold | linux-6.12 | startup | 8 | 5.219 | 4.580 | 5.024 | 4.606 | 7.021 | 12.382 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 692.778 | 689.314 | 689.598 | 690.549 | 696.569 | 760.524 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 674.197 | 675.935 | 662.239 | 685.025 | 677.582 | 728.997 | 700.072 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 661.855 | 673.830 | 667.655 | 673.497 | 671.525 | 721.331 | 703.548 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 673.768 | 668.154 | 657.322 | 671.551 | 682.181 | 700.822 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 736.466 | 727.090 | 751.869 | 746.986 | 760.088 | 884.775 | 777.009 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 693.388 | 700.985 | 701.621 | 731.718 | 710.563 | 769.364 | 725.048 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 700.585 | 681.785 | 675.446 | 673.349 | 691.301 | 713.795 | 711.245 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 6.844 | 5.671 | 7.098 | 6.004 | 8.390 | 15.801 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 5.290 | 4.854 | 5.425 | 5.087 | 7.534 | 13.032 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 263.135 | 260.507 | 266.508 | 266.569 | 271.537 | 276.479 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 260.839 | 271.229 | 254.523 | 258.844 | 234.538 | 283.020 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 253.240 | 269.845 | 271.651 | 270.291 | 270.881 | 274.499 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 263.440 | 268.253 | 260.276 | 250.589 | 269.141 | 269.003 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 272.052 | 274.480 | 253.649 | 278.072 | 258.808 | 288.857 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 284.261 | 279.408 | 272.011 | 266.058 | 278.631 | 282.448 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 257.830 | 268.415 | 269.001 | 271.862 | 259.971 | 278.677 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 6.727 | 5.823 | 6.893 | 6.058 | 8.449 | 16.783 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 5.375 | 5.026 | 5.389 | 5.033 | 7.281 | 12.622 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 17.475 | 18.014 | 17.811 | 17.994 | 20.225 | 37.568 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 16.557 | 16.785 | 17.332 | 17.365 | 18.906 | 35.284 | 31.317 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 16.357 | 16.564 | 16.311 | 16.148 | 18.409 | 35.848 | 34.745 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 15.352 | 15.578 | 16.004 | 15.786 | 18.087 | 25.889 | 32.617 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 9.055 | 8.876 | 8.960 | 8.834 | 13.260 | 17.619 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 8.918 | 8.958 | 8.772 | 8.686 | 12.622 | 17.124 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 8.836 | 8.830 | 8.922 | 8.744 | 12.653 | 17.583 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 7.969 | 8.088 | 8.220 | 8.143 | 12.177 | 15.387 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 521.798 | 525.747 | 522.939 | 519.200 | 532.978 | 585.863 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 516.747 | 527.765 | 521.595 | 520.217 | 528.213 | 578.688 | 539.546 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 520.176 | 525.272 | 526.718 | 515.972 | 518.189 | 591.463 | 545.059 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 518.475 | 518.965 | 512.307 | 521.772 | 523.437 | 539.030 | 537.459 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 193.084 | 192.160 | 194.426 | 194.590 | 199.351 | 199.633 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 193.679 | 192.570 | 196.224 | 194.633 | 195.600 | 199.460 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 195.470 | 193.697 | 194.011 | 194.090 | 196.750 | 235.910 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 186.356 | 194.125 | 193.415 | 190.650 | 192.039 | 197.434 | — |
