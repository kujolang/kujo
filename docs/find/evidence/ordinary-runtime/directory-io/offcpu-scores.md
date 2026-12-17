| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 33/36 | 35/36 | 35/36 |
| Synthetic cold | 21/36 | 31/36 | 20/36 | 26/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 34/36 | 34/36 | 35/36 |
| Production cold | 30/36 | 30/36 | 29/36 | 29/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 7/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.042 | 1.030 | 1.023 | 1.025 | 1.014 | 3.406 | — |
| Synthetic warm | kujo-source | all | 1 | 0.729 | 0.735 | 0.744 | 0.696 | 0.824 | 1.803 | 0.906 |
| Synthetic warm | kujo-source | extension | 1 | 0.769 | 0.738 | 0.754 | 0.738 | 0.793 | 1.977 | 0.960 |
| Synthetic warm | kujo-source | regex | 1 | 0.696 | 0.737 | 0.711 | 0.682 | 0.844 | 1.861 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.872 | 0.829 | 0.866 | 0.793 | 0.908 | 2.293 | 0.999 |
| Synthetic warm | kujo-source | sorted | 1 | 1.965 | 1.953 | 1.942 | 1.955 | 2.005 | 3.120 | 1.988 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.760 | 0.716 | 0.726 | 0.691 | 0.871 | 1.687 | 0.855 |
| Synthetic warm | kujo-source | first | 1 | 0.637 | 0.633 | 0.641 | 0.601 | 0.674 | 1.466 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.611 | 0.602 | 0.609 | 0.592 | 0.654 | 0.989 | — |
| Synthetic warm | kujo-source | default | 8 | 1.037 | 1.004 | 1.025 | 0.978 | 1.333 | 5.419 | — |
| Synthetic warm | kujo-source | all | 8 | 0.801 | 0.754 | 0.757 | 0.711 | 1.166 | 3.301 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.785 | 0.773 | 0.784 | 0.737 | 1.204 | 3.494 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.727 | 0.725 | 0.725 | 0.656 | 1.126 | 3.290 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.859 | 0.833 | 0.835 | 0.817 | 1.204 | 4.520 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.937 | 1.936 | 1.915 | 1.903 | 2.262 | 4.454 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.725 | 0.720 | 0.728 | 0.716 | 1.271 | 3.127 | — |
| Synthetic warm | kujo-source | first | 8 | 0.661 | 0.616 | 0.656 | 0.608 | 0.678 | 2.684 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.611 | 0.620 | 0.628 | 0.597 | 0.630 | 1.007 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.470 | 2.423 | 2.440 | 2.443 | 2.678 | 7.695 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.030 | 7.880 | 7.896 | 7.780 | 8.892 | 19.112 | 11.248 |
| Synthetic warm | generated-30000 | extension | 1 | 7.215 | 7.216 | 7.282 | 7.163 | 7.823 | 17.156 | 16.943 |
| Synthetic warm | generated-30000 | regex | 1 | 7.342 | 7.276 | 7.345 | 7.251 | 8.765 | 17.803 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 35.722 | 35.240 | 35.026 | 34.916 | 37.067 | 61.492 | 38.361 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.025 | 14.112 | 13.952 | 13.949 | 15.132 | 23.988 | 16.128 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.844 | 6.855 | 6.934 | 6.853 | 8.046 | 14.281 | 14.233 |
| Synthetic warm | generated-30000 | first | 1 | 0.639 | 0.664 | 0.653 | 0.615 | 0.707 | 1.595 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.616 | 0.599 | 0.628 | 0.607 | 0.640 | 1.024 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.130 | 2.198 | 2.158 | 2.122 | 2.166 | 7.038 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.483 | 4.503 | 4.405 | 4.674 | 5.065 | 11.074 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.193 | 4.349 | 4.093 | 4.057 | 4.620 | 9.874 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.266 | 4.245 | 4.100 | 4.082 | 5.004 | 10.649 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 10.351 | 10.318 | 10.578 | 10.445 | 11.644 | 22.518 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.123 | 10.863 | 10.456 | 10.582 | 11.599 | 16.622 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.856 | 3.682 | 3.825 | 3.891 | 4.384 | 8.657 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.647 | 0.639 | 0.665 | 0.625 | 0.713 | 2.013 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.619 | 0.675 | 0.624 | 0.593 | 0.632 | 1.044 | — |
| Synthetic cold | kujo-source | default | 1 | 11.793 | 11.222 | 12.850 | 11.886 | 11.425 | 20.825 | — |
| Synthetic cold | kujo-source | all | 1 | 8.984 | 8.564 | 8.318 | 7.884 | 9.715 | 15.744 | 18.006 |
| Synthetic cold | kujo-source | extension | 1 | 9.817 | 9.034 | 9.577 | 8.796 | 10.138 | 16.705 | 19.108 |
| Synthetic cold | kujo-source | regex | 1 | 9.354 | 8.836 | 9.833 | 8.837 | 9.987 | 16.462 | — |
| Synthetic cold | kujo-source | metadata | 1 | 10.063 | 9.142 | 9.947 | 9.204 | 10.222 | 17.292 | 18.429 |
| Synthetic cold | kujo-source | sorted | 1 | 33.050 | 32.824 | 32.638 | 32.698 | 33.367 | 32.473 | 31.773 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.018 | 9.291 | 10.141 | 9.582 | 10.405 | 16.105 | 18.984 |
| Synthetic cold | kujo-source | first | 1 | 7.607 | 7.326 | 8.017 | 7.299 | 8.543 | 13.972 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.921 | 6.648 | 7.268 | 7.033 | 7.695 | 12.607 | — |
| Synthetic cold | kujo-source | default | 8 | 13.693 | 13.637 | 14.626 | 13.749 | 12.610 | 23.440 | — |
| Synthetic cold | kujo-source | all | 8 | 9.726 | 8.949 | 9.571 | 8.907 | 9.500 | 16.612 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.767 | 9.300 | 10.132 | 9.093 | 9.389 | 17.709 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.809 | 9.210 | 9.714 | 8.883 | 9.338 | 17.671 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.929 | 9.167 | 9.963 | 9.591 | 9.301 | 17.456 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.291 | 32.792 | 33.731 | 33.279 | 33.352 | 32.662 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.933 | 9.435 | 10.465 | 9.709 | 9.560 | 18.359 | — |
| Synthetic cold | kujo-source | first | 8 | 7.855 | 7.099 | 8.286 | 7.649 | 8.395 | 15.441 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.903 | 6.613 | 7.200 | 6.870 | 7.910 | 12.843 | — |
| Synthetic cold | generated-30000 | default | 1 | 34.287 | 33.330 | 35.437 | 34.394 | 34.052 | 47.048 | — |
| Synthetic cold | generated-30000 | all | 1 | 60.238 | 62.232 | 63.867 | 61.888 | 64.166 | 76.910 | 72.022 |
| Synthetic cold | generated-30000 | extension | 1 | 60.730 | 58.165 | 61.839 | 58.402 | 59.850 | 76.190 | 79.308 |
| Synthetic cold | generated-30000 | regex | 1 | 62.564 | 64.921 | 59.492 | 58.801 | 61.179 | 80.202 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 130.548 | 133.326 | 133.053 | 135.017 | 134.534 | 167.740 | 145.015 |
| Synthetic cold | generated-30000 | sorted | 1 | 85.545 | 88.483 | 88.422 | 87.446 | 86.917 | 97.942 | 83.215 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 62.786 | 64.667 | 63.430 | 63.140 | 65.490 | 79.046 | 79.437 |
| Synthetic cold | generated-30000 | first | 1 | 7.774 | 7.240 | 8.190 | 7.317 | 8.483 | 14.716 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.114 | 6.706 | 7.369 | 7.170 | 8.233 | 12.824 | — |
| Synthetic cold | generated-30000 | default | 8 | 19.759 | 18.481 | 19.183 | 19.518 | 18.503 | 30.040 | — |
| Synthetic cold | generated-30000 | all | 8 | 18.732 | 18.209 | 19.085 | 18.211 | 18.512 | 28.489 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.963 | 18.216 | 18.683 | 18.375 | 18.019 | 30.171 | — |
| Synthetic cold | generated-30000 | regex | 8 | 19.024 | 18.177 | 18.614 | 17.933 | 19.010 | 32.132 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 47.062 | 46.429 | 47.778 | 46.147 | 47.438 | 66.119 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.765 | 42.393 | 41.724 | 41.654 | 44.404 | 49.867 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 20.553 | 20.049 | 19.708 | 18.841 | 18.753 | 30.784 | — |
| Synthetic cold | generated-30000 | first | 8 | 8.395 | 7.579 | 8.396 | 7.927 | 8.815 | 15.818 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.392 | 6.858 | 7.590 | 7.159 | 8.353 | 12.640 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.439 | 53.108 | 53.807 | 53.680 | 60.920 | 175.552 | — |
| Million entries warm | generated-1000000 | all | 1 | 238.095 | 240.326 | 240.500 | 242.003 | 268.338 | 545.766 | 339.058 |
| Million entries warm | generated-1000000 | extension | 1 | 226.529 | 228.272 | 227.775 | 228.128 | 245.052 | 490.840 | 531.279 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 217.239 | 217.256 | 218.314 | 217.978 | 246.922 | 402.825 | 441.974 |
| Million entries warm | generated-1000000 | default | 8 | 24.490 | 24.822 | 24.393 | 24.110 | 27.921 | 80.475 | — |
| Million entries warm | generated-1000000 | all | 8 | 220.051 | 221.071 | 106.250 | 105.904 | 140.083 | 222.447 | — |
| Million entries warm | generated-1000000 | extension | 8 | 95.578 | 96.194 | 96.626 | 96.245 | 105.843 | 193.936 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.994 | 89.926 | 89.689 | 91.122 | 106.104 | 166.384 | — |
| Production warm | linux-6.12 | default | 1 | 54.055 | 65.448 | 62.957 | 72.062 | 65.105 | 113.123 | — |
| Production warm | linux-6.12 | all | 1 | 37.416 | 37.589 | 37.447 | 37.602 | 41.455 | 81.018 | 57.958 |
| Production warm | linux-6.12 | extension | 1 | 35.457 | 35.484 | 35.790 | 36.039 | 37.703 | 61.087 | 74.252 |
| Production warm | linux-6.12 | regex | 1 | 35.797 | 35.793 | 35.889 | 35.440 | 40.701 | 63.611 | — |
| Production warm | linux-6.12 | metadata | 1 | 121.261 | 121.160 | 120.800 | 121.500 | 127.492 | 229.801 | 142.136 |
| Production warm | linux-6.12 | sorted | 1 | 53.263 | 53.118 | 53.527 | 53.439 | 56.915 | 97.415 | 71.714 |
| Production warm | linux-6.12 | traversal-only | 1 | 35.559 | 35.465 | 35.676 | 35.158 | 40.058 | 60.699 | 67.964 |
| Production warm | linux-6.12 | first | 1 | 0.645 | 0.666 | 0.666 | 0.642 | 0.710 | 1.595 | — |
| Production warm | linux-6.12 | startup | 1 | 0.640 | 0.663 | 0.628 | 0.624 | 0.651 | 1.083 | — |
| Production warm | linux-6.12 | default | 8 | 17.923 | 17.646 | 17.298 | 17.073 | 19.277 | 36.663 | — |
| Production warm | linux-6.12 | all | 8 | 16.083 | 15.677 | 15.694 | 15.880 | 17.683 | 31.240 | — |
| Production warm | linux-6.12 | extension | 8 | 13.884 | 13.901 | 13.916 | 14.078 | 16.338 | 28.285 | — |
| Production warm | linux-6.12 | regex | 8 | 13.695 | 13.677 | 13.715 | 13.661 | 16.451 | 29.202 | — |
| Production warm | linux-6.12 | metadata | 8 | 39.686 | 38.798 | 38.873 | 38.868 | 42.874 | 73.758 | — |
| Production warm | linux-6.12 | sorted | 8 | 32.772 | 33.418 | 33.305 | 32.794 | 35.978 | 46.669 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 13.743 | 13.755 | 13.718 | 13.606 | 16.183 | 26.373 | — |
| Production warm | linux-6.12 | first | 8 | 0.676 | 0.679 | 0.671 | 0.637 | 0.727 | 2.596 | — |
| Production warm | linux-6.12 | startup | 8 | 0.637 | 0.640 | 0.635 | 0.624 | 0.642 | 1.073 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 32.016 | 32.009 | 32.094 | 32.291 | 33.028 | 57.830 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 24.531 | 24.270 | 25.540 | 25.181 | 25.518 | 44.383 | 41.624 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 24.069 | 23.615 | 23.760 | 23.617 | 24.220 | 35.310 | 45.863 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 23.276 | 23.245 | 23.320 | 23.314 | 24.663 | 35.481 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 48.768 | 49.025 | 49.162 | 49.030 | 50.970 | 91.167 | 63.015 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 30.585 | 30.681 | 30.761 | 30.297 | 31.619 | 50.059 | 42.870 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 23.113 | 23.083 | 23.161 | 23.328 | 24.454 | 34.098 | 41.716 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.644 | 0.631 | 0.650 | 0.667 | 0.691 | 1.589 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.650 | 0.650 | 0.637 | 0.632 | 0.652 | 1.106 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.303 | 14.399 | 14.122 | 14.171 | 15.277 | 28.627 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.836 | 9.862 | 10.164 | 9.891 | 10.928 | 18.849 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 9.008 | 9.120 | 8.883 | 8.938 | 9.874 | 17.513 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.758 | 8.684 | 9.046 | 8.655 | 10.068 | 16.955 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 17.396 | 17.129 | 17.277 | 17.104 | 18.492 | 32.357 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.655 | 16.924 | 16.803 | 16.986 | 18.425 | 24.155 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.778 | 8.814 | 8.757 | 8.870 | 10.328 | 15.779 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.651 | 0.664 | 0.665 | 0.645 | 0.757 | 2.820 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.641 | 0.650 | 0.692 | 0.632 | 0.692 | 1.139 | — |
| Production cold | linux-6.12 | default | 1 | 510.472 | 503.609 | 509.739 | 513.449 | 513.722 | 613.559 | — |
| Production cold | linux-6.12 | all | 1 | 513.901 | 503.241 | 510.775 | 499.223 | 506.052 | 551.532 | 540.684 |
| Production cold | linux-6.12 | extension | 1 | 523.920 | 517.298 | 509.068 | 518.184 | 524.666 | 549.366 | 577.616 |
| Production cold | linux-6.12 | regex | 1 | 548.229 | 532.997 | 523.011 | 499.923 | 541.476 | 575.635 | — |
| Production cold | linux-6.12 | metadata | 1 | 683.285 | 684.715 | 689.852 | 677.999 | 700.629 | 833.836 | 713.601 |
| Production cold | linux-6.12 | sorted | 1 | 546.486 | 539.761 | 547.565 | 550.766 | 547.928 | 593.182 | 560.990 |
| Production cold | linux-6.12 | traversal-only | 1 | 515.646 | 505.396 | 514.849 | 521.321 | 526.142 | 559.032 | 573.006 |
| Production cold | linux-6.12 | first | 1 | 7.666 | 7.229 | 8.110 | 7.327 | 8.622 | 14.742 | — |
| Production cold | linux-6.12 | startup | 1 | 6.951 | 6.783 | 7.359 | 7.665 | 8.185 | 12.559 | — |
| Production cold | linux-6.12 | default | 8 | 88.275 | 88.440 | 90.357 | 88.147 | 90.503 | 117.319 | — |
| Production cold | linux-6.12 | all | 8 | 88.773 | 91.734 | 94.119 | 95.050 | 90.778 | 107.322 | — |
| Production cold | linux-6.12 | extension | 8 | 91.546 | 90.169 | 88.389 | 88.682 | 90.611 | 105.906 | — |
| Production cold | linux-6.12 | regex | 8 | 85.942 | 85.563 | 85.547 | 84.630 | 87.188 | 102.942 | — |
| Production cold | linux-6.12 | metadata | 8 | 147.831 | 148.521 | 148.054 | 147.578 | 149.477 | 194.526 | — |
| Production cold | linux-6.12 | sorted | 8 | 116.317 | 116.823 | 117.855 | 115.232 | 118.159 | 134.949 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 87.027 | 87.521 | 90.155 | 87.691 | 87.702 | 101.720 | — |
| Production cold | linux-6.12 | first | 8 | 7.622 | 7.093 | 8.017 | 7.591 | 8.514 | 15.514 | — |
| Production cold | linux-6.12 | startup | 8 | 6.867 | 6.745 | 7.228 | 7.068 | 8.056 | 12.768 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 400.105 | 402.898 | 411.422 | 413.538 | 402.127 | 436.482 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 377.475 | 380.489 | 378.769 | 378.050 | 379.853 | 412.289 | 401.513 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 386.906 | 385.237 | 386.185 | 382.191 | 386.835 | 402.617 | 419.725 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 415.123 | 406.140 | 403.129 | 415.675 | 409.518 | 434.542 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 430.506 | 426.982 | 429.772 | 428.697 | 432.243 | 492.136 | 454.099 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 396.034 | 404.688 | 405.067 | 411.525 | 396.938 | 427.617 | 415.205 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 395.739 | 404.512 | 404.838 | 405.015 | 403.144 | 412.121 | 441.225 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.801 | 7.169 | 8.064 | 7.631 | 8.452 | 14.376 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.075 | 6.820 | 7.235 | 7.203 | 8.038 | 12.568 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 77.833 | 76.793 | 78.820 | 77.473 | 76.422 | 91.907 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 70.558 | 69.410 | 70.121 | 69.249 | 71.436 | 81.893 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 70.395 | 68.755 | 69.615 | 68.226 | 71.444 | 80.798 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 68.898 | 68.956 | 69.586 | 68.700 | 71.545 | 81.492 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 82.547 | 81.586 | 82.896 | 82.507 | 84.598 | 106.275 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 84.243 | 84.704 | 85.777 | 83.920 | 87.715 | 96.383 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 70.228 | 69.347 | 70.339 | 69.591 | 71.112 | 80.619 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.729 | 7.284 | 7.991 | 7.518 | 8.595 | 15.650 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.001 | 6.739 | 7.329 | 7.118 | 8.047 | 12.424 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 12.326 | 12.633 | 12.255 | 12.418 | 14.184 | 28.137 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.705 | 11.820 | 11.852 | 11.497 | 13.231 | 25.532 | 22.763 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 13.260 | 13.153 | 13.619 | 13.291 | 14.642 | 28.245 | 27.287 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 12.819 | 12.818 | 12.703 | 12.801 | 14.437 | 20.580 | 25.601 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.765 | 6.932 | 6.763 | 6.772 | 9.970 | 13.982 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.622 | 6.522 | 6.587 | 6.552 | 9.424 | 13.031 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.663 | 6.740 | 6.699 | 6.681 | 9.637 | 14.013 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.120 | 6.111 | 6.151 | 5.915 | 9.236 | 12.050 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 440.801 | 441.743 | 432.426 | 432.733 | 439.480 | 459.509 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 423.153 | 403.332 | 430.515 | 441.287 | 444.449 | 432.410 | 467.825 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 403.226 | 397.986 | 406.747 | 405.490 | 399.086 | 423.049 | 436.054 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 413.359 | 408.051 | 429.584 | 419.788 | 418.990 | 446.446 | 440.870 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 65.485 | 65.645 | 66.689 | 65.589 | 72.183 | 82.018 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 63.972 | 63.170 | 64.350 | 63.603 | 70.130 | 77.126 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 64.783 | 63.419 | 63.777 | 62.811 | 68.736 | 78.547 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 64.651 | 63.011 | 63.612 | 64.044 | 68.535 | 74.840 | — |
