| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 36/36 | 36/36 | 36/36 |
| Synthetic cold | 26/36 | 33/36 | 30/36 | 34/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 35/36 | 36/36 |
| Production cold | 26/36 | 29/36 | 30/36 | 28/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 6/8 | 6/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.024 | 0.997 | 0.980 | 0.977 | 1.015 | 3.351 | — |
| Synthetic warm | kujo-source | all | 1 | 0.779 | 0.729 | 0.739 | 0.723 | 0.796 | 1.808 | 0.894 |
| Synthetic warm | kujo-source | extension | 1 | 0.755 | 0.741 | 0.750 | 0.722 | 0.814 | 1.963 | 0.947 |
| Synthetic warm | kujo-source | regex | 1 | 0.739 | 0.686 | 0.676 | 0.650 | 0.801 | 1.781 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.845 | 0.815 | 0.813 | 0.778 | 0.883 | 2.185 | 0.967 |
| Synthetic warm | kujo-source | sorted | 1 | 1.919 | 1.919 | 1.911 | 1.924 | 1.943 | 2.922 | 1.904 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.718 | 0.702 | 0.723 | 0.677 | 0.843 | 1.640 | 0.855 |
| Synthetic warm | kujo-source | first | 1 | 0.639 | 0.639 | 0.641 | 0.601 | 0.657 | 1.457 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.623 | 0.604 | 0.621 | 0.605 | 0.626 | 1.018 | — |
| Synthetic warm | kujo-source | default | 8 | 0.966 | 0.942 | 0.992 | 0.957 | 1.375 | 4.661 | — |
| Synthetic warm | kujo-source | all | 8 | 0.766 | 0.771 | 0.765 | 0.725 | 1.201 | 3.228 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.764 | 0.730 | 0.766 | 0.731 | 1.151 | 3.464 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.712 | 0.711 | 0.706 | 0.654 | 1.184 | 3.260 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.856 | 0.799 | 0.861 | 0.806 | 1.279 | 3.622 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.928 | 1.928 | 1.916 | 1.923 | 2.267 | 5.181 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.735 | 0.756 | 0.730 | 0.683 | 1.215 | 4.091 | — |
| Synthetic warm | kujo-source | first | 8 | 0.650 | 0.616 | 0.654 | 0.629 | 0.692 | 2.698 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.599 | 0.580 | 0.622 | 0.587 | 0.647 | 0.978 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.511 | 2.449 | 2.482 | 2.423 | 2.728 | 7.702 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.765 | 7.754 | 7.745 | 7.677 | 8.629 | 18.326 | 11.087 |
| Synthetic warm | generated-30000 | extension | 1 | 7.430 | 7.298 | 7.381 | 7.307 | 7.951 | 17.248 | 17.052 |
| Synthetic warm | generated-30000 | regex | 1 | 7.276 | 7.362 | 7.340 | 7.202 | 8.855 | 17.798 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 35.742 | 36.138 | 34.992 | 35.214 | 37.381 | 60.399 | 38.552 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.126 | 14.106 | 14.114 | 13.915 | 14.953 | 23.787 | 16.023 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.943 | 6.943 | 7.035 | 6.956 | 8.103 | 14.299 | 14.245 |
| Synthetic warm | generated-30000 | first | 1 | 0.656 | 0.609 | 0.645 | 0.602 | 0.696 | 1.608 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.663 | 0.622 | 0.617 | 0.612 | 0.635 | 1.026 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.193 | 2.170 | 2.149 | 2.141 | 2.343 | 6.322 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.410 | 4.477 | 4.346 | 4.351 | 4.878 | 11.196 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.149 | 4.238 | 4.064 | 4.057 | 4.405 | 10.991 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.093 | 4.044 | 4.102 | 4.047 | 4.823 | 11.274 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 9.587 | 9.579 | 9.555 | 9.488 | 10.595 | 22.077 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.733 | 10.586 | 10.628 | 10.883 | 11.282 | 16.796 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.906 | 3.732 | 3.761 | 3.789 | 4.314 | 8.713 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.610 | 0.590 | 0.636 | 0.622 | 0.702 | 3.221 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.640 | 0.584 | 0.630 | 0.595 | 0.653 | 0.994 | — |
| Synthetic cold | kujo-source | default | 1 | 11.291 | 10.907 | 11.153 | 10.874 | 12.059 | 19.875 | — |
| Synthetic cold | kujo-source | all | 1 | 8.852 | 8.216 | 7.900 | 7.973 | 9.052 | 13.999 | 14.149 |
| Synthetic cold | kujo-source | extension | 1 | 8.947 | 8.650 | 8.953 | 8.202 | 9.640 | 16.647 | 18.150 |
| Synthetic cold | kujo-source | regex | 1 | 8.812 | 8.297 | 8.342 | 7.796 | 9.688 | 16.492 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.360 | 8.984 | 9.286 | 8.421 | 9.658 | 16.608 | 17.978 |
| Synthetic cold | kujo-source | sorted | 1 | 32.708 | 31.897 | 31.349 | 31.908 | 31.500 | 32.085 | 30.683 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.843 | 9.316 | 9.536 | 8.758 | 9.673 | 15.792 | 17.806 |
| Synthetic cold | kujo-source | first | 1 | 7.508 | 7.507 | 7.958 | 7.191 | 9.069 | 14.358 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.772 | 7.021 | 6.708 | 6.612 | 7.487 | 12.378 | — |
| Synthetic cold | kujo-source | default | 8 | 12.635 | 12.166 | 12.887 | 11.868 | 12.588 | 23.330 | — |
| Synthetic cold | kujo-source | all | 8 | 9.517 | 8.849 | 9.039 | 8.342 | 9.531 | 16.979 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.250 | 8.696 | 9.315 | 8.554 | 9.667 | 18.642 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.504 | 8.278 | 8.815 | 8.003 | 9.638 | 17.466 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.569 | 8.867 | 9.496 | 8.421 | 9.496 | 18.317 | — |
| Synthetic cold | kujo-source | sorted | 8 | 31.801 | 32.177 | 32.072 | 32.676 | 31.566 | 30.923 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.849 | 8.739 | 9.208 | 8.780 | 9.319 | 15.782 | — |
| Synthetic cold | kujo-source | first | 8 | 7.515 | 7.201 | 7.520 | 6.992 | 8.364 | 15.144 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.140 | 7.142 | 6.973 | 6.328 | 7.988 | 12.044 | — |
| Synthetic cold | generated-30000 | default | 1 | 33.705 | 33.383 | 31.743 | 32.132 | 32.567 | 44.824 | — |
| Synthetic cold | generated-30000 | all | 1 | 63.875 | 62.761 | 62.828 | 63.200 | 64.421 | 80.064 | 78.490 |
| Synthetic cold | generated-30000 | extension | 1 | 63.875 | 62.404 | 66.745 | 64.614 | 65.913 | 78.247 | 88.089 |
| Synthetic cold | generated-30000 | regex | 1 | 66.278 | 65.988 | 67.883 | 66.222 | 69.149 | 82.367 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 133.035 | 133.628 | 136.874 | 136.150 | 140.083 | 174.435 | 147.717 |
| Synthetic cold | generated-30000 | sorted | 1 | 88.000 | 85.341 | 86.860 | 85.541 | 85.590 | 99.735 | 86.365 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 70.283 | 71.204 | 69.526 | 66.652 | 72.882 | 79.423 | 85.749 |
| Synthetic cold | generated-30000 | first | 1 | 7.050 | 6.851 | 7.188 | 6.601 | 8.006 | 14.092 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.508 | 6.360 | 6.369 | 6.127 | 7.526 | 11.827 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.819 | 18.079 | 17.771 | 17.279 | 18.600 | 29.731 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.815 | 17.174 | 17.787 | 16.996 | 18.034 | 28.074 | — |
| Synthetic cold | generated-30000 | extension | 8 | 17.714 | 17.071 | 17.998 | 17.191 | 17.477 | 28.372 | — |
| Synthetic cold | generated-30000 | regex | 8 | 17.866 | 17.164 | 17.492 | 16.764 | 18.183 | 29.179 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 44.146 | 43.767 | 44.258 | 43.308 | 45.032 | 63.346 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.326 | 40.712 | 40.029 | 41.174 | 42.279 | 46.822 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.844 | 17.279 | 17.468 | 17.058 | 17.556 | 26.348 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.434 | 6.609 | 8.619 | 6.682 | 7.993 | 14.991 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.667 | 6.600 | 6.585 | 6.766 | 7.957 | 12.504 | — |
| Million entries warm | generated-1000000 | default | 1 | 52.099 | 51.802 | 50.994 | 51.800 | 58.831 | 172.851 | — |
| Million entries warm | generated-1000000 | all | 1 | 241.254 | 239.113 | 239.432 | 239.519 | 267.945 | 522.342 | 339.052 |
| Million entries warm | generated-1000000 | extension | 1 | 227.370 | 228.572 | 227.562 | 227.034 | 243.614 | 486.980 | 530.383 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 215.456 | 218.094 | 217.196 | 216.217 | 247.920 | 401.234 | 443.947 |
| Million entries warm | generated-1000000 | default | 8 | 24.566 | 24.113 | 23.776 | 23.720 | 27.417 | 79.082 | — |
| Million entries warm | generated-1000000 | all | 8 | 220.055 | 225.176 | 103.779 | 104.086 | 118.623 | 206.739 | — |
| Million entries warm | generated-1000000 | extension | 8 | 93.915 | 94.507 | 93.588 | 93.496 | 103.224 | 194.397 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.076 | 87.649 | 88.568 | 87.740 | 103.553 | 160.733 | — |
| Production warm | linux-6.12 | default | 1 | 36.800 | 36.541 | 36.145 | 35.900 | 38.648 | 81.968 | — |
| Production warm | linux-6.12 | all | 1 | 30.260 | 30.287 | 30.113 | 30.025 | 33.848 | 72.078 | 50.351 |
| Production warm | linux-6.12 | extension | 1 | 28.830 | 28.941 | 28.504 | 28.319 | 30.449 | 53.177 | 66.307 |
| Production warm | linux-6.12 | regex | 1 | 28.144 | 28.345 | 28.434 | 28.241 | 33.883 | 55.065 | — |
| Production warm | linux-6.12 | metadata | 1 | 89.111 | 85.334 | 85.786 | 86.992 | 90.343 | 192.429 | 99.928 |
| Production warm | linux-6.12 | sorted | 1 | 45.347 | 45.373 | 44.584 | 44.855 | 48.263 | 83.855 | 62.621 |
| Production warm | linux-6.12 | traversal-only | 1 | 27.809 | 27.986 | 28.261 | 28.091 | 32.486 | 52.111 | 59.963 |
| Production warm | linux-6.12 | first | 1 | 0.652 | 0.638 | 0.646 | 0.615 | 0.655 | 1.441 | — |
| Production warm | linux-6.12 | startup | 1 | 0.624 | 0.589 | 0.622 | 0.596 | 0.638 | 1.008 | — |
| Production warm | linux-6.12 | default | 8 | 14.515 | 14.523 | 14.428 | 14.567 | 16.629 | 34.150 | — |
| Production warm | linux-6.12 | all | 8 | 13.226 | 13.205 | 13.163 | 13.315 | 15.703 | 27.338 | — |
| Production warm | linux-6.12 | extension | 8 | 11.859 | 11.829 | 11.767 | 11.781 | 13.387 | 25.295 | — |
| Production warm | linux-6.12 | regex | 8 | 11.776 | 11.888 | 11.781 | 11.836 | 14.536 | 26.260 | — |
| Production warm | linux-6.12 | metadata | 8 | 29.124 | 28.701 | 29.379 | 28.879 | 32.870 | 64.370 | — |
| Production warm | linux-6.12 | sorted | 8 | 28.987 | 28.516 | 29.105 | 28.861 | 31.134 | 42.009 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.672 | 11.708 | 11.596 | 11.492 | 13.767 | 23.425 | — |
| Production warm | linux-6.12 | first | 8 | 0.613 | 0.593 | 0.660 | 0.609 | 0.648 | 2.599 | — |
| Production warm | linux-6.12 | startup | 8 | 0.602 | 0.582 | 0.597 | 0.575 | 0.618 | 0.971 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 25.827 | 25.622 | 25.560 | 25.461 | 26.683 | 50.160 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 16.924 | 16.887 | 16.983 | 16.934 | 18.225 | 35.685 | 30.678 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.703 | 16.473 | 16.804 | 16.436 | 17.425 | 28.157 | 38.453 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.160 | 16.169 | 16.233 | 16.190 | 18.267 | 28.265 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 28.592 | 28.703 | 28.844 | 28.532 | 31.093 | 71.225 | 42.646 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 22.715 | 22.590 | 22.852 | 22.598 | 24.334 | 39.534 | 34.999 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 15.970 | 15.980 | 16.284 | 16.102 | 17.634 | 26.454 | 34.630 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.601 | 0.601 | 0.644 | 0.608 | 0.655 | 1.402 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.601 | 0.581 | 0.599 | 0.579 | 0.624 | 0.966 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.424 | 12.254 | 12.353 | 12.112 | 12.611 | 25.196 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.236 | 8.134 | 8.216 | 8.183 | 9.503 | 15.820 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.525 | 7.492 | 7.448 | 7.447 | 8.240 | 15.158 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.714 | 8.352 | 8.725 | 8.328 | 10.269 | 16.399 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.745 | 14.417 | 13.695 | 13.989 | 15.520 | 29.299 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.627 | 15.854 | 17.158 | 15.589 | 17.716 | 22.733 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.599 | 7.616 | 7.425 | 7.480 | 8.599 | 14.459 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.591 | 0.610 | 0.612 | 0.586 | 0.653 | 2.706 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.625 | 0.603 | 0.599 | 0.588 | 0.616 | 0.977 | — |
| Production cold | linux-6.12 | default | 1 | 489.098 | 484.849 | 491.510 | 485.743 | 495.526 | 570.888 | — |
| Production cold | linux-6.12 | all | 1 | 481.445 | 483.453 | 477.865 | 475.715 | 484.241 | 530.875 | 515.625 |
| Production cold | linux-6.12 | extension | 1 | 481.670 | 484.874 | 473.498 | 485.189 | 486.855 | 516.749 | 535.386 |
| Production cold | linux-6.12 | regex | 1 | 476.736 | 472.694 | 472.589 | 477.007 | 479.719 | 506.298 | — |
| Production cold | linux-6.12 | metadata | 1 | 658.378 | 659.970 | 660.895 | 655.474 | 675.188 | 821.809 | 705.490 |
| Production cold | linux-6.12 | sorted | 1 | 517.066 | 519.492 | 506.797 | 513.036 | 509.579 | 549.684 | 525.397 |
| Production cold | linux-6.12 | traversal-only | 1 | 557.731 | 549.439 | 536.015 | 559.093 | 537.041 | 580.629 | 596.283 |
| Production cold | linux-6.12 | first | 1 | 7.840 | 7.604 | 8.743 | 7.401 | 8.397 | 14.963 | — |
| Production cold | linux-6.12 | startup | 1 | 7.082 | 6.961 | 6.855 | 6.633 | 8.044 | 12.531 | — |
| Production cold | linux-6.12 | default | 8 | 89.404 | 87.817 | 89.360 | 88.842 | 92.816 | 118.128 | — |
| Production cold | linux-6.12 | all | 8 | 84.909 | 84.187 | 84.531 | 83.731 | 85.523 | 104.077 | — |
| Production cold | linux-6.12 | extension | 8 | 85.095 | 86.206 | 83.977 | 83.994 | 84.923 | 102.101 | — |
| Production cold | linux-6.12 | regex | 8 | 83.930 | 83.262 | 83.410 | 83.267 | 85.333 | 99.086 | — |
| Production cold | linux-6.12 | metadata | 8 | 141.298 | 141.014 | 140.604 | 140.708 | 142.918 | 186.639 | — |
| Production cold | linux-6.12 | sorted | 8 | 109.172 | 107.233 | 107.486 | 106.161 | 109.926 | 127.753 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 89.102 | 89.186 | 89.566 | 86.909 | 89.638 | 105.757 | — |
| Production cold | linux-6.12 | first | 8 | 7.702 | 7.263 | 7.698 | 7.159 | 8.943 | 16.159 | — |
| Production cold | linux-6.12 | startup | 8 | 6.964 | 6.341 | 7.001 | 7.419 | 7.509 | 11.462 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 481.251 | 474.346 | 434.457 | 450.257 | 437.697 | 531.074 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 427.285 | 408.825 | 423.251 | 402.758 | 395.145 | 447.125 | 422.892 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 400.594 | 404.897 | 401.361 | 413.108 | 399.866 | 428.914 | 426.952 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 394.011 | 393.352 | 405.090 | 391.125 | 427.771 | 422.352 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 449.967 | 445.448 | 444.830 | 450.644 | 448.442 | 516.094 | 471.501 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 420.922 | 416.248 | 415.260 | 428.066 | 421.054 | 438.899 | 431.572 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 430.054 | 395.743 | 401.277 | 396.228 | 399.250 | 432.737 | 434.080 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.746 | 7.127 | 7.570 | 7.002 | 8.488 | 14.103 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.014 | 6.940 | 6.937 | 6.879 | 7.785 | 12.626 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 78.380 | 77.597 | 77.348 | 76.727 | 76.276 | 93.148 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 70.743 | 70.081 | 70.333 | 70.480 | 71.246 | 83.178 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 70.946 | 68.802 | 70.986 | 68.977 | 70.510 | 80.207 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 69.453 | 68.855 | 70.716 | 69.729 | 70.894 | 83.022 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 81.923 | 81.679 | 81.929 | 81.352 | 82.687 | 104.697 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 84.915 | 85.090 | 84.628 | 84.895 | 85.114 | 96.614 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 70.373 | 69.581 | 70.096 | 69.365 | 70.737 | 80.106 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.624 | 7.172 | 7.581 | 6.805 | 8.471 | 15.199 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.068 | 6.974 | 7.127 | 7.227 | 7.838 | 12.509 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.930 | 10.914 | 10.940 | 10.830 | 12.679 | 24.893 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.588 | 10.531 | 10.465 | 10.439 | 11.735 | 23.343 | 20.860 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.783 | 10.713 | 10.624 | 10.588 | 11.908 | 24.373 | 24.051 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.340 | 10.299 | 10.255 | 10.152 | 11.620 | 17.575 | 22.650 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.359 | 6.419 | 6.427 | 6.419 | 9.210 | 13.186 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.238 | 6.124 | 6.158 | 6.233 | 8.789 | 12.460 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.156 | 6.185 | 6.253 | 6.222 | 9.042 | 12.692 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.019 | 5.767 | 6.054 | 6.003 | 8.748 | 11.644 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 398.497 | 398.501 | 398.904 | 398.198 | 403.960 | 419.249 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 416.992 | 416.078 | 417.592 | 418.196 | 421.078 | 435.076 | 431.387 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 395.924 | 392.263 | 392.891 | 390.907 | 384.477 | 413.591 | 418.393 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 397.587 | 390.286 | 397.548 | 386.238 | 387.449 | 401.534 | 416.612 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 63.194 | 63.003 | 65.566 | 62.128 | 73.504 | 80.904 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 61.295 | 61.028 | 61.129 | 60.582 | 66.226 | 74.362 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 61.706 | 61.194 | 61.593 | 60.780 | 65.827 | 76.609 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.743 | 60.717 | 63.208 | 60.985 | 65.505 | 73.359 | — |
