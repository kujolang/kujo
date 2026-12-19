| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 36/36 | 34/36 | 36/36 |
| Synthetic cold | 33/36 | 35/36 | 30/36 | 35/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 33/36 | 33/36 | 35/36 | 36/36 |
| Production cold | 30/36 | 29/36 | 31/36 | 31/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 7/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.063 | 0.976 | 1.016 | 0.954 | 0.998 | 3.269 | — |
| Synthetic warm | kujo-source | all | 1 | 0.739 | 0.730 | 0.767 | 0.699 | 0.806 | 1.800 | 0.904 |
| Synthetic warm | kujo-source | extension | 1 | 0.740 | 0.725 | 0.759 | 0.718 | 0.791 | 1.948 | 0.922 |
| Synthetic warm | kujo-source | regex | 1 | 0.688 | 0.685 | 0.694 | 0.670 | 0.825 | 1.827 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.813 | 0.814 | 0.814 | 0.808 | 0.876 | 2.215 | 0.966 |
| Synthetic warm | kujo-source | sorted | 1 | 1.903 | 1.892 | 1.911 | 1.878 | 1.943 | 2.967 | 1.915 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.699 | 0.690 | 0.728 | 0.676 | 0.859 | 1.608 | 0.865 |
| Synthetic warm | kujo-source | first | 1 | 0.614 | 0.607 | 0.632 | 0.607 | 0.682 | 1.452 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.622 | 0.591 | 0.621 | 0.598 | 0.632 | 0.974 | — |
| Synthetic warm | kujo-source | default | 8 | 0.986 | 0.939 | 0.957 | 0.945 | 1.264 | 5.467 | — |
| Synthetic warm | kujo-source | all | 8 | 0.740 | 0.718 | 0.733 | 0.699 | 1.207 | 3.230 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.744 | 0.764 | 0.754 | 0.710 | 1.197 | 3.416 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.709 | 0.667 | 0.724 | 0.668 | 1.191 | 3.226 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.841 | 0.812 | 0.849 | 0.812 | 1.251 | 3.463 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.902 | 1.891 | 1.876 | 1.906 | 2.262 | 4.407 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.690 | 0.685 | 0.727 | 0.686 | 1.208 | 3.106 | — |
| Synthetic warm | kujo-source | first | 8 | 0.632 | 0.629 | 0.636 | 0.633 | 0.685 | 2.576 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.594 | 0.584 | 0.607 | 0.579 | 0.617 | 0.981 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.434 | 2.425 | 2.424 | 2.431 | 2.672 | 7.546 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.640 | 7.636 | 7.624 | 7.527 | 8.459 | 18.457 | 10.985 |
| Synthetic warm | generated-30000 | extension | 1 | 7.231 | 7.188 | 7.261 | 7.153 | 7.786 | 17.011 | 16.701 |
| Synthetic warm | generated-30000 | regex | 1 | 7.189 | 7.237 | 7.187 | 7.162 | 8.648 | 17.488 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 20.965 | 20.873 | 21.171 | 20.850 | 23.601 | 50.503 | 24.666 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.830 | 13.525 | 13.539 | 13.417 | 14.373 | 23.338 | 15.675 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.782 | 6.814 | 6.810 | 6.703 | 7.879 | 13.638 | 13.949 |
| Synthetic warm | generated-30000 | first | 1 | 0.610 | 0.605 | 0.629 | 0.592 | 0.642 | 1.514 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.614 | 0.589 | 0.618 | 0.591 | 0.617 | 0.977 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.206 | 2.156 | 2.035 | 2.109 | 2.190 | 6.460 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.370 | 4.322 | 4.205 | 4.455 | 5.109 | 11.058 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.195 | 4.007 | 4.114 | 4.007 | 4.381 | 9.499 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.946 | 3.968 | 3.979 | 3.999 | 4.956 | 11.389 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.625 | 8.612 | 8.720 | 8.437 | 9.690 | 21.018 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.692 | 10.711 | 10.582 | 10.606 | 11.316 | 16.451 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.775 | 3.671 | 3.750 | 3.660 | 4.506 | 8.275 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.639 | 0.606 | 0.638 | 0.603 | 0.668 | 2.698 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.613 | 0.576 | 0.606 | 0.565 | 0.627 | 0.970 | — |
| Synthetic cold | kujo-source | default | 1 | 11.634 | 11.002 | 11.475 | 10.928 | 12.226 | 19.582 | — |
| Synthetic cold | kujo-source | all | 1 | 8.197 | 7.735 | 7.972 | 7.625 | 9.279 | 14.083 | 15.269 |
| Synthetic cold | kujo-source | extension | 1 | 8.529 | 7.950 | 8.273 | 8.079 | 9.295 | 15.012 | 15.965 |
| Synthetic cold | kujo-source | regex | 1 | 9.201 | 8.268 | 9.340 | 8.463 | 10.047 | 15.714 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.325 | 8.797 | 9.183 | 8.579 | 10.153 | 16.312 | 17.847 |
| Synthetic cold | kujo-source | sorted | 1 | 31.809 | 31.538 | 31.803 | 31.601 | 31.814 | 31.550 | 31.564 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.190 | 8.966 | 9.342 | 8.800 | 10.431 | 15.264 | 19.048 |
| Synthetic cold | kujo-source | first | 1 | 7.924 | 6.695 | 7.183 | 6.819 | 8.120 | 13.001 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.560 | 6.366 | 6.661 | 6.392 | 7.814 | 11.531 | — |
| Synthetic cold | kujo-source | default | 8 | 12.589 | 12.409 | 12.646 | 11.717 | 12.236 | 21.825 | — |
| Synthetic cold | kujo-source | all | 8 | 8.493 | 8.406 | 8.714 | 7.971 | 9.738 | 15.417 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.768 | 8.296 | 8.963 | 8.143 | 9.500 | 17.246 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.651 | 8.132 | 8.995 | 7.927 | 9.266 | 16.256 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.176 | 8.774 | 9.484 | 8.538 | 9.446 | 16.261 | — |
| Synthetic cold | kujo-source | sorted | 8 | 31.715 | 31.456 | 32.071 | 31.995 | 31.773 | 31.768 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.074 | 9.196 | 10.050 | 8.893 | 9.482 | 15.858 | — |
| Synthetic cold | kujo-source | first | 8 | 7.286 | 7.090 | 7.514 | 6.831 | 8.540 | 14.752 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.718 | 6.787 | 6.724 | 6.671 | 8.006 | 11.948 | — |
| Synthetic cold | generated-30000 | default | 1 | 34.292 | 32.754 | 34.119 | 32.073 | 33.795 | 45.799 | — |
| Synthetic cold | generated-30000 | all | 1 | 64.728 | 64.235 | 64.898 | 61.254 | 65.700 | 81.021 | 76.897 |
| Synthetic cold | generated-30000 | extension | 1 | 64.425 | 63.954 | 68.245 | 64.861 | 65.155 | 81.482 | 88.554 |
| Synthetic cold | generated-30000 | regex | 1 | 61.463 | 62.715 | 60.978 | 60.771 | 64.962 | 78.886 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 127.687 | 127.923 | 128.381 | 128.956 | 131.097 | 166.600 | 142.593 |
| Synthetic cold | generated-30000 | sorted | 1 | 79.647 | 78.547 | 81.681 | 78.854 | 81.849 | 89.257 | 79.309 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 57.947 | 55.739 | 57.707 | 57.271 | 57.927 | 69.105 | 72.980 |
| Synthetic cold | generated-30000 | first | 1 | 7.119 | 6.867 | 7.193 | 6.818 | 8.720 | 13.662 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.586 | 6.439 | 6.878 | 6.698 | 7.989 | 11.297 | — |
| Synthetic cold | generated-30000 | default | 8 | 17.549 | 17.869 | 18.182 | 17.759 | 18.217 | 29.646 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.765 | 17.334 | 17.494 | 17.711 | 18.522 | 30.723 | — |
| Synthetic cold | generated-30000 | extension | 8 | 17.105 | 16.962 | 17.750 | 17.402 | 18.070 | 27.872 | — |
| Synthetic cold | generated-30000 | regex | 8 | 16.987 | 17.231 | 18.110 | 17.245 | 18.554 | 29.503 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.250 | 42.042 | 43.494 | 42.613 | 45.422 | 61.011 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.962 | 40.297 | 39.414 | 40.328 | 42.266 | 47.282 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 16.833 | 17.048 | 17.524 | 17.488 | 17.928 | 27.129 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.290 | 6.818 | 7.378 | 7.257 | 8.422 | 14.523 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.171 | 6.239 | 6.526 | 6.513 | 8.097 | 11.208 | — |
| Million entries warm | generated-1000000 | default | 1 | 50.779 | 50.411 | 50.968 | 51.556 | 57.579 | 173.596 | — |
| Million entries warm | generated-1000000 | all | 1 | 240.131 | 238.713 | 238.625 | 238.762 | 268.834 | 530.493 | 339.170 |
| Million entries warm | generated-1000000 | extension | 1 | 228.554 | 227.421 | 224.817 | 224.124 | 239.731 | 485.244 | 525.871 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 216.116 | 217.143 | 216.272 | 215.773 | 244.184 | 403.022 | 447.158 |
| Million entries warm | generated-1000000 | default | 8 | 24.000 | 23.496 | 23.342 | 23.184 | 26.986 | 77.576 | — |
| Million entries warm | generated-1000000 | all | 8 | 225.874 | 192.486 | 106.008 | 104.740 | 120.387 | 205.741 | — |
| Million entries warm | generated-1000000 | extension | 8 | 96.438 | 93.955 | 93.676 | 93.975 | 103.808 | 196.865 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.707 | 89.189 | 89.202 | 88.250 | 103.746 | 160.746 | — |
| Production warm | linux-6.12 | default | 1 | 34.997 | 35.293 | 34.590 | 34.586 | 37.430 | 81.516 | — |
| Production warm | linux-6.12 | all | 1 | 30.614 | 30.841 | 30.281 | 30.275 | 34.490 | 73.500 | 50.704 |
| Production warm | linux-6.12 | extension | 1 | 28.603 | 28.760 | 29.223 | 28.850 | 31.060 | 53.788 | 67.230 |
| Production warm | linux-6.12 | regex | 1 | 28.406 | 28.445 | 28.425 | 28.378 | 34.070 | 55.495 | — |
| Production warm | linux-6.12 | metadata | 1 | 116.319 | 116.810 | 115.348 | 115.334 | 123.296 | 224.834 | 136.132 |
| Production warm | linux-6.12 | sorted | 1 | 50.731 | 50.030 | 50.908 | 51.178 | 54.284 | 91.748 | 68.166 |
| Production warm | linux-6.12 | traversal-only | 1 | 31.474 | 31.444 | 31.941 | 31.617 | 35.962 | 55.787 | 64.028 |
| Production warm | linux-6.12 | first | 1 | 0.642 | 0.619 | 0.629 | 0.583 | 0.689 | 1.416 | — |
| Production warm | linux-6.12 | startup | 1 | 0.589 | 0.590 | 0.611 | 0.603 | 0.644 | 0.998 | — |
| Production warm | linux-6.12 | default | 8 | 15.515 | 15.345 | 15.276 | 15.079 | 16.766 | 34.198 | — |
| Production warm | linux-6.12 | all | 8 | 13.972 | 13.613 | 13.996 | 13.245 | 16.031 | 28.577 | — |
| Production warm | linux-6.12 | extension | 8 | 12.013 | 11.986 | 12.145 | 11.951 | 13.961 | 26.311 | — |
| Production warm | linux-6.12 | regex | 8 | 11.843 | 11.919 | 12.070 | 11.831 | 14.627 | 27.022 | — |
| Production warm | linux-6.12 | metadata | 8 | 32.893 | 34.082 | 32.689 | 32.448 | 36.849 | 69.090 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.960 | 29.679 | 30.228 | 30.250 | 32.762 | 42.409 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.834 | 11.710 | 11.775 | 11.694 | 13.781 | 23.839 | — |
| Production warm | linux-6.12 | first | 8 | 0.624 | 0.592 | 0.637 | 0.600 | 0.682 | 2.073 | — |
| Production warm | linux-6.12 | startup | 8 | 0.591 | 0.587 | 0.604 | 0.580 | 0.615 | 0.983 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 26.299 | 26.109 | 26.316 | 26.296 | 27.243 | 52.120 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 22.969 | 26.813 | 21.881 | 22.377 | 23.514 | 43.910 | 37.569 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 18.936 | 19.062 | 17.680 | 17.403 | 18.853 | 30.601 | 39.610 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.754 | 16.641 | 16.582 | 16.561 | 18.521 | 28.887 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 40.749 | 40.434 | 42.496 | 42.737 | 44.266 | 84.518 | 55.950 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.781 | 24.034 | 24.630 | 23.984 | 25.102 | 43.926 | 37.116 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.650 | 16.655 | 16.612 | 16.543 | 18.043 | 27.376 | 35.350 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.757 | 0.755 | 0.736 | 0.700 | 0.750 | 1.685 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.747 | 0.702 | 0.728 | 0.652 | 0.717 | 1.207 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.622 | 12.336 | 12.389 | 12.424 | 13.137 | 26.079 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.375 | 8.536 | 8.642 | 8.578 | 9.300 | 16.213 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.478 | 7.547 | 7.597 | 7.748 | 8.264 | 15.466 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.602 | 7.522 | 7.530 | 7.725 | 8.852 | 15.125 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.957 | 12.757 | 12.664 | 12.827 | 14.794 | 27.468 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.311 | 14.976 | 14.194 | 14.412 | 15.882 | 22.352 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.589 | 7.408 | 7.583 | 7.465 | 8.566 | 14.452 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.607 | 0.609 | 0.632 | 0.615 | 0.658 | 1.835 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.598 | 0.597 | 0.612 | 0.597 | 0.628 | 0.997 | — |
| Production cold | linux-6.12 | default | 1 | 486.544 | 487.710 | 481.893 | 482.304 | 501.947 | 585.646 | — |
| Production cold | linux-6.12 | all | 1 | 494.055 | 559.520 | 507.421 | 522.630 | 500.873 | 534.667 | 519.619 |
| Production cold | linux-6.12 | extension | 1 | 505.337 | 520.302 | 505.906 | 509.275 | 554.916 | 544.688 | 577.885 |
| Production cold | linux-6.12 | regex | 1 | 515.703 | 510.783 | 540.903 | 522.370 | 543.307 | 587.415 | — |
| Production cold | linux-6.12 | metadata | 1 | 703.117 | 724.523 | 734.894 | 730.119 | 744.168 | 893.046 | 771.673 |
| Production cold | linux-6.12 | sorted | 1 | 604.217 | 560.474 | 542.831 | 561.452 | 527.081 | 569.736 | 565.150 |
| Production cold | linux-6.12 | traversal-only | 1 | 497.046 | 481.960 | 477.532 | 489.255 | 481.887 | 515.643 | 535.191 |
| Production cold | linux-6.12 | first | 1 | 7.201 | 7.053 | 7.286 | 7.270 | 9.175 | 13.793 | — |
| Production cold | linux-6.12 | startup | 1 | 6.597 | 6.740 | 6.862 | 6.621 | 8.243 | 11.825 | — |
| Production cold | linux-6.12 | default | 8 | 87.145 | 87.343 | 90.209 | 91.399 | 91.752 | 115.694 | — |
| Production cold | linux-6.12 | all | 8 | 85.460 | 85.764 | 86.855 | 86.154 | 89.492 | 104.383 | — |
| Production cold | linux-6.12 | extension | 8 | 85.563 | 84.432 | 85.113 | 84.869 | 87.401 | 98.936 | — |
| Production cold | linux-6.12 | regex | 8 | 84.419 | 84.360 | 86.544 | 84.875 | 88.071 | 101.170 | — |
| Production cold | linux-6.12 | metadata | 8 | 141.175 | 141.724 | 140.718 | 141.788 | 145.731 | 188.973 | — |
| Production cold | linux-6.12 | sorted | 8 | 113.191 | 106.565 | 107.718 | 107.542 | 113.506 | 127.835 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 87.417 | 88.295 | 87.735 | 90.828 | 89.563 | 103.962 | — |
| Production cold | linux-6.12 | first | 8 | 7.588 | 7.124 | 7.817 | 6.808 | 9.644 | 15.382 | — |
| Production cold | linux-6.12 | startup | 8 | 6.724 | 6.806 | 6.968 | 6.506 | 8.596 | 12.526 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 430.851 | 424.882 | 419.523 | 418.449 | 418.958 | 453.608 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 394.641 | 396.577 | 402.721 | 394.873 | 411.018 | 429.160 | 435.599 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 391.552 | 423.127 | 407.653 | 390.009 | 400.787 | 464.312 | 489.848 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 435.833 | 440.337 | 393.164 | 396.040 | 405.661 | 452.235 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 441.625 | 450.444 | 462.439 | 485.209 | 462.408 | 504.459 | 507.547 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 452.900 | 417.227 | 413.160 | 411.591 | 416.294 | 445.449 | 427.766 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 439.213 | 412.227 | 411.774 | 403.074 | 431.349 | 431.400 | 455.660 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.582 | 7.316 | 7.838 | 6.981 | 9.340 | 14.770 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.117 | 6.848 | 7.378 | 6.598 | 8.361 | 12.465 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 80.133 | 79.903 | 80.652 | 80.022 | 81.804 | 95.293 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 70.390 | 70.333 | 71.332 | 71.171 | 73.134 | 83.626 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 68.784 | 68.932 | 70.302 | 70.072 | 73.028 | 82.269 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 69.566 | 69.290 | 70.153 | 69.314 | 73.383 | 83.286 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 83.796 | 83.427 | 84.505 | 83.796 | 88.008 | 107.547 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 86.601 | 86.524 | 85.977 | 86.259 | 90.285 | 99.925 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 72.816 | 70.607 | 72.292 | 71.612 | 74.089 | 83.506 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.547 | 7.115 | 7.565 | 6.941 | 8.985 | 15.147 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.952 | 6.838 | 7.187 | 6.849 | 8.386 | 12.277 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.901 | 10.824 | 10.862 | 10.831 | 12.567 | 24.817 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.545 | 10.470 | 10.457 | 10.432 | 11.747 | 23.716 | 20.896 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.739 | 10.729 | 10.720 | 10.730 | 11.889 | 24.775 | 24.128 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.358 | 10.382 | 10.344 | 10.296 | 11.742 | 17.675 | 22.636 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.352 | 6.443 | 6.319 | 6.473 | 9.324 | 13.274 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.219 | 6.157 | 6.136 | 6.083 | 8.799 | 12.529 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.056 | 6.144 | 6.272 | 6.140 | 8.867 | 12.865 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.818 | 5.950 | 5.899 | 5.843 | 8.547 | 11.505 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 393.295 | 414.216 | 397.287 | 401.086 | 406.209 | 441.875 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 386.724 | 396.035 | 395.314 | 390.115 | 400.089 | 416.814 | 416.820 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 436.062 | 425.909 | 423.239 | 436.786 | 433.201 | 459.251 | 452.856 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 411.681 | 404.414 | 425.852 | 414.701 | 419.031 | 409.683 | 450.330 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 62.107 | 62.058 | 62.966 | 62.471 | 69.546 | 78.691 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 60.611 | 60.282 | 61.354 | 60.888 | 67.146 | 74.178 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 59.412 | 58.977 | 60.305 | 59.203 | 65.540 | 74.072 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 59.997 | 60.600 | 60.256 | 60.544 | 65.342 | 71.926 | — |
