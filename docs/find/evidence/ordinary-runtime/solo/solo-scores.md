| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 32/36 | 35/36 | 35/36 | 35/36 |
| Synthetic cold | 25/36 | 31/36 | 26/36 | 32/36 |
| Million entries warm | 7/8 | 7/8 | 7/8 | 7/8 |
| Production warm | 34/36 | 35/36 | 36/36 | 35/36 |
| Production cold | 28/36 | 30/36 | 30/36 | 29/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 8/8 | 7/8 | 8/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.972 | 0.956 | 0.955 | 0.953 | 0.965 | 3.227 | — |
| Synthetic warm | kujo-source | all | 1 | 0.743 | 0.728 | 0.747 | 0.719 | 0.756 | 1.760 | 0.893 |
| Synthetic warm | kujo-source | extension | 1 | 0.747 | 0.726 | 0.745 | 0.733 | 0.787 | 1.949 | 0.948 |
| Synthetic warm | kujo-source | regex | 1 | 0.653 | 0.653 | 0.686 | 0.670 | 0.773 | 1.732 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.829 | 0.793 | 0.827 | 0.767 | 0.862 | 2.104 | 0.950 |
| Synthetic warm | kujo-source | sorted | 1 | 1.861 | 1.873 | 1.824 | 1.875 | 1.880 | 2.791 | 1.877 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.691 | 0.705 | 0.717 | 0.678 | 0.828 | 1.610 | 0.827 |
| Synthetic warm | kujo-source | first | 1 | 0.609 | 0.616 | 0.635 | 0.606 | 0.695 | 1.437 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.619 | 0.598 | 0.609 | 0.596 | 0.639 | 0.974 | — |
| Synthetic warm | kujo-source | default | 8 | 0.958 | 0.931 | 0.969 | 0.941 | 1.244 | 4.523 | — |
| Synthetic warm | kujo-source | all | 8 | 0.764 | 0.726 | 0.739 | 0.717 | 1.062 | 3.298 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.770 | 0.737 | 0.752 | 0.734 | 1.163 | 3.451 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.697 | 0.688 | 0.696 | 0.686 | 1.133 | 4.103 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.826 | 0.813 | 0.850 | 0.810 | 1.207 | 4.333 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.866 | 1.898 | 1.851 | 1.871 | 2.255 | 5.119 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.733 | 0.678 | 0.732 | 0.700 | 1.198 | 4.044 | — |
| Synthetic warm | kujo-source | first | 8 | 0.607 | 0.597 | 0.625 | 0.592 | 0.660 | 1.736 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.619 | 0.614 | 0.605 | 0.593 | 0.619 | 0.986 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.438 | 2.385 | 2.398 | 2.390 | 2.624 | 7.542 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.533 | 7.472 | 7.534 | 7.467 | 8.310 | 18.118 | 10.871 |
| Synthetic warm | generated-30000 | extension | 1 | 7.072 | 7.097 | 7.136 | 7.091 | 7.710 | 16.402 | 16.692 |
| Synthetic warm | generated-30000 | regex | 1 | 7.149 | 7.101 | 7.117 | 7.093 | 8.551 | 17.024 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 20.264 | 20.356 | 20.610 | 21.434 | 21.971 | 48.359 | 23.096 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.511 | 13.632 | 13.478 | 13.551 | 14.426 | 23.182 | 15.681 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.831 | 6.793 | 6.847 | 6.805 | 7.865 | 13.635 | 14.008 |
| Synthetic warm | generated-30000 | first | 1 | 0.600 | 0.592 | 0.656 | 0.603 | 0.667 | 1.456 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.618 | 0.620 | 0.609 | 0.601 | 0.624 | 0.991 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.081 | 2.067 | 2.072 | 2.039 | 2.034 | 6.128 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.397 | 4.264 | 4.288 | 4.361 | 4.848 | 10.144 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.010 | 3.952 | 4.150 | 3.904 | 4.353 | 9.860 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.976 | 3.892 | 3.959 | 3.988 | 4.724 | 10.045 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.253 | 8.328 | 8.217 | 8.271 | 9.473 | 20.257 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.669 | 10.561 | 10.111 | 10.389 | 11.049 | 15.414 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.701 | 3.646 | 3.685 | 3.654 | 4.333 | 8.151 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.645 | 0.595 | 0.633 | 0.604 | 0.644 | 2.005 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.628 | 0.605 | 0.621 | 0.602 | 0.637 | 0.990 | — |
| Synthetic cold | kujo-source | default | 1 | 11.954 | 11.032 | 12.221 | 11.578 | 12.745 | 21.700 | — |
| Synthetic cold | kujo-source | all | 1 | 8.618 | 7.924 | 8.905 | 7.503 | 9.245 | 15.503 | 15.518 |
| Synthetic cold | kujo-source | extension | 1 | 8.978 | 7.559 | 8.591 | 8.162 | 9.825 | 16.608 | 15.771 |
| Synthetic cold | kujo-source | regex | 1 | 8.290 | 7.914 | 8.369 | 7.997 | 9.429 | 16.777 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.814 | 8.589 | 9.323 | 8.529 | 10.209 | 17.935 | 18.038 |
| Synthetic cold | kujo-source | sorted | 1 | 32.102 | 31.947 | 31.722 | 32.364 | 30.039 | 31.755 | 30.848 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.332 | 8.803 | 9.428 | 8.737 | 9.758 | 16.524 | 19.479 |
| Synthetic cold | kujo-source | first | 1 | 7.904 | 6.856 | 7.689 | 6.809 | 8.674 | 14.933 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.095 | 6.708 | 6.862 | 6.323 | 8.068 | 13.101 | — |
| Synthetic cold | kujo-source | default | 8 | 13.332 | 12.181 | 13.162 | 12.297 | 12.191 | 23.673 | — |
| Synthetic cold | kujo-source | all | 8 | 8.766 | 9.169 | 9.196 | 8.070 | 9.625 | 17.430 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.546 | 8.548 | 9.306 | 9.071 | 9.619 | 18.530 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.179 | 7.998 | 9.113 | 8.327 | 9.797 | 18.349 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.484 | 8.875 | 9.955 | 8.453 | 9.263 | 19.158 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.250 | 32.805 | 32.883 | 32.174 | 32.895 | 32.809 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.043 | 8.719 | 10.119 | 9.120 | 9.681 | 17.641 | — |
| Synthetic cold | kujo-source | first | 8 | 7.604 | 6.871 | 7.842 | 7.058 | 8.458 | 16.676 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.709 | 6.545 | 6.743 | 6.765 | 8.134 | 12.900 | — |
| Synthetic cold | generated-30000 | default | 1 | 34.162 | 33.851 | 34.499 | 33.596 | 34.565 | 47.374 | — |
| Synthetic cold | generated-30000 | all | 1 | 73.193 | 71.119 | 70.011 | 70.266 | 72.076 | 96.090 | 83.821 |
| Synthetic cold | generated-30000 | extension | 1 | 70.229 | 70.978 | 69.299 | 69.328 | 70.405 | 86.365 | 92.138 |
| Synthetic cold | generated-30000 | regex | 1 | 72.651 | 70.914 | 70.953 | 71.249 | 71.839 | 90.711 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 139.711 | 138.278 | 139.322 | 139.014 | 141.804 | 176.819 | 152.479 |
| Synthetic cold | generated-30000 | sorted | 1 | 99.850 | 98.474 | 100.198 | 99.349 | 97.323 | 103.148 | 98.700 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 71.396 | 69.714 | 69.938 | 71.189 | 73.594 | 86.106 | 87.333 |
| Synthetic cold | generated-30000 | first | 1 | 7.529 | 7.346 | 8.156 | 7.028 | 8.855 | 15.519 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.037 | 6.372 | 6.712 | 6.519 | 8.092 | 13.314 | — |
| Synthetic cold | generated-30000 | default | 8 | 20.326 | 19.534 | 21.132 | 19.897 | 20.069 | 32.741 | — |
| Synthetic cold | generated-30000 | all | 8 | 20.407 | 19.366 | 19.881 | 19.514 | 19.784 | 31.697 | — |
| Synthetic cold | generated-30000 | extension | 8 | 20.242 | 19.406 | 19.312 | 19.289 | 19.077 | 31.969 | — |
| Synthetic cold | generated-30000 | regex | 8 | 19.197 | 18.871 | 19.823 | 18.503 | 19.728 | 34.452 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 44.808 | 43.943 | 45.246 | 44.449 | 46.065 | 64.625 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.871 | 40.729 | 42.074 | 41.912 | 43.506 | 50.156 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 20.479 | 20.299 | 20.106 | 19.529 | 20.031 | 30.705 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.828 | 7.038 | 7.534 | 6.729 | 8.697 | 15.951 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.004 | 6.897 | 6.875 | 6.515 | 7.835 | 12.835 | — |
| Million entries warm | generated-1000000 | default | 1 | 49.822 | 49.915 | 50.163 | 50.326 | 56.515 | 171.106 | — |
| Million entries warm | generated-1000000 | all | 1 | 231.811 | 234.345 | 233.125 | 234.665 | 261.881 | 537.319 | 335.007 |
| Million entries warm | generated-1000000 | extension | 1 | 222.485 | 222.833 | 223.017 | 222.900 | 240.865 | 484.271 | 531.079 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 213.180 | 213.257 | 213.929 | 213.567 | 243.254 | 399.109 | 440.999 |
| Million entries warm | generated-1000000 | default | 8 | 22.562 | 22.828 | 23.431 | 22.844 | 26.197 | 77.484 | — |
| Million entries warm | generated-1000000 | all | 8 | 223.503 | 222.722 | 223.414 | 223.997 | 220.115 | 222.397 | — |
| Million entries warm | generated-1000000 | extension | 8 | 92.750 | 92.852 | 92.257 | 91.637 | 103.122 | 192.049 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 86.788 | 86.157 | 86.083 | 86.375 | 101.401 | 159.453 | — |
| Production warm | linux-6.12 | default | 1 | 34.412 | 34.325 | 34.458 | 34.542 | 36.988 | 80.064 | — |
| Production warm | linux-6.12 | all | 1 | 30.202 | 30.174 | 30.091 | 30.144 | 33.824 | 71.960 | 49.854 |
| Production warm | linux-6.12 | extension | 1 | 28.368 | 28.322 | 28.393 | 28.301 | 30.222 | 52.284 | 65.906 |
| Production warm | linux-6.12 | regex | 1 | 28.255 | 28.118 | 28.260 | 28.143 | 33.612 | 54.317 | — |
| Production warm | linux-6.12 | metadata | 1 | 101.548 | 101.096 | 99.588 | 96.865 | 109.679 | 210.912 | 116.530 |
| Production warm | linux-6.12 | sorted | 1 | 45.383 | 44.965 | 46.077 | 45.352 | 49.069 | 84.195 | 63.370 |
| Production warm | linux-6.12 | traversal-only | 1 | 27.945 | 27.817 | 27.969 | 27.798 | 32.164 | 51.650 | 59.488 |
| Production warm | linux-6.12 | first | 1 | 0.626 | 0.603 | 0.639 | 0.591 | 0.648 | 1.427 | — |
| Production warm | linux-6.12 | startup | 1 | 0.609 | 0.600 | 0.609 | 0.596 | 0.629 | 0.979 | — |
| Production warm | linux-6.12 | default | 8 | 14.635 | 14.557 | 14.812 | 14.479 | 16.503 | 33.073 | — |
| Production warm | linux-6.12 | all | 8 | 13.297 | 13.105 | 13.186 | 13.321 | 15.443 | 26.948 | — |
| Production warm | linux-6.12 | extension | 8 | 11.991 | 11.745 | 11.708 | 11.662 | 13.734 | 25.152 | — |
| Production warm | linux-6.12 | regex | 8 | 11.699 | 11.680 | 11.662 | 11.599 | 14.413 | 26.474 | — |
| Production warm | linux-6.12 | metadata | 8 | 29.249 | 29.396 | 29.717 | 29.279 | 33.000 | 65.749 | — |
| Production warm | linux-6.12 | sorted | 8 | 28.745 | 28.492 | 29.231 | 28.993 | 31.581 | 41.178 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.668 | 11.558 | 11.519 | 11.878 | 14.078 | 22.783 | — |
| Production warm | linux-6.12 | first | 8 | 0.631 | 0.610 | 0.637 | 0.605 | 0.680 | 2.695 | — |
| Production warm | linux-6.12 | startup | 8 | 0.601 | 0.588 | 0.625 | 0.608 | 0.632 | 0.985 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 26.197 | 26.105 | 25.933 | 25.882 | 26.948 | 50.925 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.526 | 17.408 | 17.390 | 17.388 | 18.761 | 36.285 | 31.176 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.595 | 16.492 | 16.600 | 16.529 | 17.166 | 27.526 | 37.766 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.507 | 16.465 | 16.523 | 16.418 | 18.377 | 28.285 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 38.150 | 38.387 | 32.908 | 37.230 | 36.445 | 83.414 | 57.021 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.029 | 22.903 | 22.942 | 22.856 | 24.094 | 40.321 | 35.226 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.545 | 16.437 | 16.558 | 16.372 | 17.943 | 26.947 | 34.970 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.635 | 0.610 | 0.631 | 0.616 | 0.684 | 1.453 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.605 | 0.603 | 0.606 | 0.596 | 0.634 | 0.998 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.564 | 12.506 | 12.247 | 12.192 | 12.740 | 25.135 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.248 | 8.164 | 8.206 | 8.115 | 9.477 | 16.317 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.598 | 7.480 | 7.495 | 7.471 | 8.733 | 14.230 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.495 | 7.558 | 7.558 | 7.666 | 8.638 | 14.758 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.556 | 12.618 | 12.801 | 12.788 | 14.176 | 27.447 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.412 | 14.361 | 13.974 | 14.665 | 15.532 | 21.098 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.081 | 8.169 | 8.432 | 8.332 | 9.150 | 14.878 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.729 | 0.629 | 0.680 | 0.688 | 0.714 | 2.724 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.735 | 0.691 | 0.725 | 0.672 | 0.765 | 1.132 | — |
| Production cold | linux-6.12 | default | 1 | 618.679 | 625.401 | 619.427 | 614.519 | 630.455 | 763.039 | — |
| Production cold | linux-6.12 | all | 1 | 602.752 | 612.177 | 614.924 | 622.254 | 645.094 | 699.892 | 675.515 |
| Production cold | linux-6.12 | extension | 1 | 602.159 | 603.464 | 595.463 | 620.884 | 605.334 | 687.401 | 673.281 |
| Production cold | linux-6.12 | regex | 1 | 598.814 | 596.143 | 601.606 | 597.868 | 609.012 | 687.058 | — |
| Production cold | linux-6.12 | metadata | 1 | 764.484 | 767.539 | 780.101 | 765.485 | 793.858 | 961.222 | 811.614 |
| Production cold | linux-6.12 | sorted | 1 | 634.213 | 623.112 | 619.431 | 628.946 | 631.205 | 713.174 | 640.908 |
| Production cold | linux-6.12 | traversal-only | 1 | 590.005 | 582.411 | 585.571 | 599.039 | 598.165 | 668.055 | 630.985 |
| Production cold | linux-6.12 | first | 1 | 7.949 | 7.270 | 8.147 | 7.096 | 9.045 | 14.979 | — |
| Production cold | linux-6.12 | startup | 1 | 7.341 | 6.731 | 6.955 | 6.864 | 8.610 | 13.388 | — |
| Production cold | linux-6.12 | default | 8 | 91.121 | 90.226 | 91.265 | 89.737 | 94.053 | 119.401 | — |
| Production cold | linux-6.12 | all | 8 | 89.973 | 88.593 | 90.975 | 88.426 | 91.725 | 107.582 | — |
| Production cold | linux-6.12 | extension | 8 | 87.214 | 86.927 | 87.390 | 87.147 | 88.393 | 102.505 | — |
| Production cold | linux-6.12 | regex | 8 | 88.208 | 85.905 | 86.899 | 86.200 | 89.650 | 103.830 | — |
| Production cold | linux-6.12 | metadata | 8 | 146.513 | 144.542 | 145.457 | 145.258 | 149.663 | 191.342 | — |
| Production cold | linux-6.12 | sorted | 8 | 113.749 | 111.898 | 113.498 | 111.656 | 115.422 | 131.310 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 88.490 | 86.792 | 87.116 | 86.937 | 89.890 | 101.986 | — |
| Production cold | linux-6.12 | first | 8 | 8.138 | 7.159 | 7.948 | 7.125 | 8.780 | 16.363 | — |
| Production cold | linux-6.12 | startup | 8 | 6.994 | 6.897 | 6.926 | 6.640 | 8.218 | 13.349 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 579.821 | 570.626 | 572.663 | 571.132 | 563.184 | 596.813 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 553.040 | 576.406 | 573.582 | 599.853 | 568.832 | 576.957 | 574.467 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 572.532 | 552.492 | 532.314 | 532.391 | 533.377 | 562.770 | 585.214 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 545.836 | 538.181 | 542.223 | 530.236 | 542.975 | 556.865 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 581.438 | 581.356 | 584.348 | 579.784 | 585.641 | 646.108 | 605.813 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 555.537 | 556.987 | 561.147 | 567.229 | 568.546 | 586.681 | 586.272 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 538.917 | 541.744 | 545.173 | 550.626 | 549.100 | 566.932 | 578.053 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.637 | 7.511 | 8.258 | 7.487 | 9.426 | 16.111 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.908 | 7.163 | 7.297 | 7.344 | 8.756 | 14.585 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 92.849 | 90.557 | 92.203 | 91.801 | 88.816 | 107.388 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 84.471 | 82.706 | 84.432 | 83.433 | 84.992 | 97.057 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 82.488 | 81.981 | 82.813 | 81.228 | 82.003 | 93.572 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 81.663 | 80.574 | 80.373 | 79.300 | 81.665 | 95.274 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 92.219 | 91.765 | 92.866 | 92.139 | 94.102 | 115.490 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 97.325 | 96.858 | 97.258 | 96.127 | 96.652 | 111.598 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 83.226 | 82.783 | 82.471 | 81.938 | 81.552 | 93.691 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.964 | 8.284 | 8.556 | 8.281 | 9.954 | 18.202 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.546 | 7.294 | 7.689 | 7.098 | 9.001 | 14.156 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.808 | 10.807 | 10.821 | 10.741 | 12.486 | 24.309 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.430 | 10.358 | 10.381 | 10.345 | 11.599 | 23.090 | 20.570 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.586 | 10.559 | 10.574 | 10.501 | 11.748 | 24.002 | 23.734 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.254 | 10.253 | 10.306 | 10.205 | 11.663 | 17.517 | 22.572 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.252 | 6.434 | 6.358 | 6.324 | 9.246 | 13.002 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.141 | 6.110 | 6.063 | 6.126 | 8.835 | 12.267 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.147 | 6.122 | 6.195 | 6.134 | 8.731 | 13.178 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.925 | 5.878 | 5.839 | 5.719 | 8.655 | 11.456 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 401.843 | 401.873 | 398.459 | 398.440 | 406.985 | 431.036 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 404.562 | 406.010 | 407.120 | 404.432 | 406.547 | 434.077 | 431.050 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 397.820 | 393.996 | 388.282 | 389.863 | 396.224 | 423.614 | 417.648 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 394.711 | 394.823 | 395.142 | 391.565 | 397.405 | 407.889 | 421.299 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 64.344 | 63.133 | 64.108 | 63.085 | 69.934 | 80.704 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 61.931 | 61.875 | 62.452 | 61.580 | 67.462 | 74.916 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 62.664 | 62.230 | 62.588 | 61.791 | 68.194 | 77.361 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 62.898 | 62.021 | 62.997 | 62.112 | 67.288 | 74.912 | — |
