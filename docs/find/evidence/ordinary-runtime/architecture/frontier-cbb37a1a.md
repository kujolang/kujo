| Matrix | kujo vs Blood | fd vs Blood | Baseline kujo vs Blood | Baseline fd vs Blood | kujo vs paired | fd vs paired |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm | 3/36 | 23/36 | 4/36 | 25/36 | 6/36 | 9/36 |
| Synthetic, cold | 0/36 | 8/36 | 0/36 | 4/36 | 23/36 | 28/36 |
| Million entries, warm | 7/8 | 7/8 | 8/8 | 8/8 | 3/8 | 3/8 |
| Linux / Kubernetes, warm | 20/36 | 28/36 | 20/36 | 26/36 | 22/36 | 24/36 |
| Linux / Kubernetes, cold | 1/36 | 20/36 | 2/36 | 11/36 | 18/36 | 24/36 |
| Wide frontier, warm | 8/8 | 8/8 | 8/8 | 8/8 | 2/8 | 2/8 |
| Wide frontier, cold | 1/8 | 5/8 | 1/8 | 6/8 | 1/8 | 3/8 |

| Corpus | Workload | Workers | kujo (ms) | Kujo fd (ms) | Baseline kujo (ms) | Baseline fd (ms) | Blood (ms) | Upstream fd (ms) | find (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic, warm / kujo-source | default | 1 | 1.987 | 1.070 | 1.767 | 1.050 | 0.976 | 3.343 | — |
| Synthetic, warm / kujo-source | all | 1 | 1.662 | 0.793 | 1.516 | 0.767 | 0.774 | 1.827 | 0.893 |
| Synthetic, warm / kujo-source | extension | 1 | 1.575 | 0.787 | 1.533 | 0.785 | 0.809 | 1.999 | 0.938 |
| Synthetic, warm / kujo-source | regex | 1 | 1.525 | 0.774 | 1.486 | 0.760 | 0.805 | 1.763 | — |
| Synthetic, warm / kujo-source | metadata | 1 | 1.696 | 0.881 | 1.607 | 0.883 | 0.896 | 2.163 | 0.996 |
| Synthetic, warm / kujo-source | sorted | 1 | 2.724 | 1.908 | 2.724 | 1.886 | 1.916 | 2.945 | 1.934 |
| Synthetic, warm / kujo-source | traversal-only | 1 | 1.574 | 0.765 | 1.492 | 0.741 | 0.848 | 1.641 | 0.832 |
| Synthetic, warm / kujo-source | first | 1 | 1.442 | 0.697 | 1.465 | 0.694 | 0.681 | 1.489 | — |
| Synthetic, warm / kujo-source | startup | 1 | 1.331 | 0.666 | 1.394 | 0.646 | 0.645 | 1.038 | — |
| Synthetic, warm / kujo-source | default | 8 | 2.366 | 1.453 | 2.283 | 1.363 | 1.299 | 5.663 | — |
| Synthetic, warm / kujo-source | all | 8 | 2.025 | 1.169 | 1.994 | 1.167 | 1.153 | 3.193 | — |
| Synthetic, warm / kujo-source | extension | 8 | 2.068 | 1.196 | 1.998 | 1.173 | 1.159 | 3.478 | — |
| Synthetic, warm / kujo-source | regex | 8 | 1.997 | 1.174 | 1.969 | 1.169 | 1.174 | 4.205 | — |
| Synthetic, warm / kujo-source | metadata | 8 | 2.170 | 1.173 | 2.067 | 1.231 | 1.196 | 3.554 | — |
| Synthetic, warm / kujo-source | sorted | 8 | 3.243 | 2.365 | 3.153 | 2.303 | 2.419 | 4.241 | — |
| Synthetic, warm / kujo-source | traversal-only | 8 | 2.142 | 1.203 | 2.049 | 1.122 | 1.242 | 3.215 | — |
| Synthetic, warm / kujo-source | first | 8 | 1.508 | 0.679 | 1.504 | 0.710 | 0.688 | 1.927 | — |
| Synthetic, warm / kujo-source | startup | 8 | 1.398 | 0.660 | 1.365 | 0.664 | 0.623 | 1.021 | — |
| Synthetic, warm / generated-30000 | default | 1 | 3.549 | 2.567 | 3.417 | 2.519 | 2.682 | 7.734 | — |
| Synthetic, warm / generated-30000 | all | 1 | 8.788 | 7.722 | 8.780 | 7.732 | 8.582 | 18.543 | 10.998 |
| Synthetic, warm / generated-30000 | extension | 1 | 8.401 | 7.262 | 8.363 | 7.291 | 7.894 | 17.043 | 16.864 |
| Synthetic, warm / generated-30000 | regex | 1 | 8.433 | 7.446 | 8.405 | 7.374 | 8.707 | 17.733 | — |
| Synthetic, warm / generated-30000 | metadata | 1 | 36.471 | 35.238 | 36.192 | 35.184 | 36.978 | 60.599 | 38.455 |
| Synthetic, warm / generated-30000 | sorted | 1 | 15.388 | 14.336 | 15.100 | 14.011 | 15.056 | 24.219 | 16.384 |
| Synthetic, warm / generated-30000 | traversal-only | 1 | 7.891 | 6.846 | 7.813 | 6.799 | 7.987 | 14.092 | 14.161 |
| Synthetic, warm / generated-30000 | first | 1 | 1.520 | 0.699 | 1.470 | 0.695 | 0.695 | 1.581 | — |
| Synthetic, warm / generated-30000 | startup | 1 | 1.337 | 0.665 | 1.329 | 0.667 | 0.634 | 1.006 | — |
| Synthetic, warm / generated-30000 | default | 8 | 3.022 | 2.099 | 3.057 | 2.186 | 2.285 | 7.262 | — |
| Synthetic, warm / generated-30000 | all | 8 | 5.638 | 4.505 | 5.394 | 4.472 | 5.031 | 11.609 | — |
| Synthetic, warm / generated-30000 | extension | 8 | 5.207 | 4.295 | 5.207 | 4.031 | 4.586 | 10.716 | — |
| Synthetic, warm / generated-30000 | regex | 8 | 5.221 | 4.239 | 5.127 | 4.109 | 4.876 | 10.379 | — |
| Synthetic, warm / generated-30000 | metadata | 8 | 10.688 | 9.406 | 10.308 | 9.685 | 10.348 | 21.497 | — |
| Synthetic, warm / generated-30000 | sorted | 8 | 11.723 | 10.778 | 11.561 | 10.665 | 11.146 | 16.462 | — |
| Synthetic, warm / generated-30000 | traversal-only | 8 | 4.878 | 3.791 | 4.637 | 3.695 | 4.340 | 8.429 | — |
| Synthetic, warm / generated-30000 | first | 8 | 1.622 | 0.709 | 1.563 | 0.694 | 0.706 | 2.734 | — |
| Synthetic, warm / generated-30000 | startup | 8 | 1.439 | 0.703 | 1.466 | 0.685 | 0.653 | 1.049 | — |
| Synthetic, cold / kujo-source | default | 1 | 26.034 | 15.006 | 26.567 | 15.319 | 13.613 | 23.128 | — |
| Synthetic, cold / kujo-source | all | 1 | 21.491 | 11.821 | 21.451 | 12.127 | 11.228 | 18.240 | 16.039 |
| Synthetic, cold / kujo-source | extension | 1 | 21.605 | 11.463 | 21.586 | 12.388 | 10.382 | 18.789 | 16.458 |
| Synthetic, cold / kujo-source | regex | 1 | 22.302 | 12.343 | 23.482 | 11.974 | 10.494 | 18.538 | — |
| Synthetic, cold / kujo-source | metadata | 1 | 21.885 | 11.881 | 23.288 | 12.860 | 11.421 | 19.199 | 17.854 |
| Synthetic, cold / kujo-source | sorted | 1 | 33.170 | 36.603 | 33.353 | 31.005 | 32.926 | 32.703 | 29.404 |
| Synthetic, cold / kujo-source | traversal-only | 1 | 22.389 | 12.838 | 22.706 | 13.154 | 10.756 | 18.803 | 19.673 |
| Synthetic, cold / kujo-source | first | 1 | 21.249 | 11.429 | 20.992 | 12.994 | 9.194 | 15.976 | — |
| Synthetic, cold / kujo-source | startup | 1 | 15.337 | 7.983 | 15.594 | 8.754 | 8.315 | 13.703 | — |
| Synthetic, cold / kujo-source | default | 8 | 26.113 | 15.283 | 26.725 | 15.711 | 13.265 | 26.194 | — |
| Synthetic, cold / kujo-source | all | 8 | 21.232 | 10.747 | 21.531 | 11.635 | 11.701 | 20.130 | — |
| Synthetic, cold / kujo-source | extension | 8 | 21.500 | 11.571 | 22.174 | 11.457 | 9.854 | 20.866 | — |
| Synthetic, cold / kujo-source | regex | 8 | 21.622 | 11.249 | 22.334 | 12.246 | 10.137 | 20.893 | — |
| Synthetic, cold / kujo-source | metadata | 8 | 22.066 | 11.758 | 22.025 | 11.823 | 10.727 | 19.099 | — |
| Synthetic, cold / kujo-source | sorted | 8 | 34.924 | 32.285 | 34.098 | 33.602 | 31.569 | 33.378 | — |
| Synthetic, cold / kujo-source | traversal-only | 8 | 21.650 | 11.063 | 21.890 | 12.044 | 10.091 | 19.799 | — |
| Synthetic, cold / kujo-source | first | 8 | 19.513 | 10.054 | 20.541 | 10.497 | 9.134 | 16.702 | — |
| Synthetic, cold / kujo-source | startup | 8 | 15.942 | 7.984 | 16.263 | 9.114 | 8.349 | 13.345 | — |
| Synthetic, cold / generated-30000 | default | 1 | 48.978 | 38.710 | 49.348 | 38.747 | 37.431 | 49.321 | — |
| Synthetic, cold / generated-30000 | all | 1 | 88.370 | 76.718 | 87.565 | 76.497 | 75.468 | 93.519 | 88.749 |
| Synthetic, cold / generated-30000 | extension | 1 | 87.830 | 75.197 | 90.437 | 75.886 | 74.392 | 93.800 | 95.950 |
| Synthetic, cold / generated-30000 | regex | 1 | 88.670 | 76.283 | 87.451 | 75.797 | 76.902 | 94.717 | — |
| Synthetic, cold / generated-30000 | metadata | 1 | 159.651 | 148.983 | 159.093 | 148.602 | 150.284 | 188.099 | 158.661 |
| Synthetic, cold / generated-30000 | sorted | 1 | 104.537 | 97.877 | 104.352 | 97.751 | 95.939 | 107.108 | 94.725 |
| Synthetic, cold / generated-30000 | traversal-only | 1 | 83.700 | 73.882 | 84.621 | 75.681 | 73.533 | 88.578 | 89.873 |
| Synthetic, cold / generated-30000 | first | 1 | 21.966 | 9.674 | 19.997 | 10.616 | 9.112 | 16.149 | — |
| Synthetic, cold / generated-30000 | startup | 1 | 14.929 | 7.695 | 15.992 | 8.823 | 8.402 | 13.270 | — |
| Synthetic, cold / generated-30000 | default | 8 | 30.992 | 21.393 | 32.726 | 21.937 | 19.061 | 32.308 | — |
| Synthetic, cold / generated-30000 | all | 8 | 31.849 | 21.936 | 32.003 | 22.334 | 20.230 | 32.560 | — |
| Synthetic, cold / generated-30000 | extension | 8 | 31.074 | 20.968 | 31.959 | 21.540 | 20.004 | 32.200 | — |
| Synthetic, cold / generated-30000 | regex | 8 | 33.541 | 22.551 | 33.472 | 22.395 | 20.238 | 34.967 | — |
| Synthetic, cold / generated-30000 | metadata | 8 | 60.340 | 49.671 | 60.371 | 51.122 | 49.783 | 68.379 | — |
| Synthetic, cold / generated-30000 | sorted | 8 | 47.455 | 43.303 | 46.484 | 44.222 | 43.763 | 51.382 | — |
| Synthetic, cold / generated-30000 | traversal-only | 8 | 32.524 | 21.648 | 33.687 | 22.144 | 20.563 | 30.372 | — |
| Synthetic, cold / generated-30000 | first | 8 | 20.104 | 10.370 | 20.151 | 10.605 | 8.796 | 17.159 | — |
| Synthetic, cold / generated-30000 | startup | 8 | 17.546 | 8.655 | 16.061 | 8.813 | 8.407 | 13.304 | — |
| Million entries, warm / generated-1000000 | default | 1 | 55.105 | 54.285 | 55.076 | 54.149 | 61.230 | 178.079 | — |
| Million entries, warm / generated-1000000 | all | 1 | 240.843 | 240.127 | 243.206 | 240.179 | 269.805 | 547.074 | 340.620 |
| Million entries, warm / generated-1000000 | extension | 1 | 229.100 | 228.156 | 229.986 | 228.790 | 244.254 | 491.331 | 531.033 |
| Million entries, warm / generated-1000000 | traversal-only | 1 | 217.464 | 216.107 | 216.280 | 215.749 | 245.803 | 401.373 | 441.090 |
| Million entries, warm / generated-1000000 | default | 8 | 24.536 | 23.846 | 24.969 | 23.173 | 27.157 | 78.559 | — |
| Million entries, warm / generated-1000000 | all | 8 | 230.341 | 230.006 | 105.670 | 106.129 | 118.919 | 229.228 | — |
| Million entries, warm / generated-1000000 | extension | 8 | 94.105 | 93.565 | 93.289 | 94.000 | 104.163 | 190.884 | — |
| Million entries, warm / generated-1000000 | traversal-only | 8 | 88.440 | 88.066 | 88.406 | 87.934 | 103.694 | 159.977 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 1 | 42.095 | 41.476 | 42.573 | 41.571 | 44.152 | 88.397 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 1 | 37.958 | 37.344 | 37.969 | 37.114 | 40.783 | 79.799 | 57.351 |
| Linux / Kubernetes, warm / linux-6.12 | extension | 1 | 37.180 | 35.839 | 36.900 | 35.903 | 36.850 | 61.108 | 74.326 |
| Linux / Kubernetes, warm / linux-6.12 | regex | 1 | 36.886 | 35.400 | 36.675 | 35.647 | 40.694 | 63.143 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 1 | 120.597 | 118.589 | 120.040 | 118.660 | 125.022 | 226.508 | 140.327 |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 1 | 53.890 | 52.712 | 53.780 | 53.275 | 56.409 | 94.136 | 70.886 |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 1 | 36.943 | 35.929 | 37.115 | 36.205 | 39.899 | 60.051 | 68.098 |
| Linux / Kubernetes, warm / linux-6.12 | first | 1 | 1.607 | 0.730 | 1.588 | 0.745 | 0.717 | 1.576 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 1 | 1.442 | 0.666 | 1.431 | 0.688 | 0.662 | 1.056 | — |
| Linux / Kubernetes, warm / linux-6.12 | default | 8 | 18.028 | 16.609 | 17.570 | 16.583 | 18.664 | 36.388 | — |
| Linux / Kubernetes, warm / linux-6.12 | all | 8 | 16.118 | 15.438 | 16.182 | 14.957 | 17.363 | 30.158 | — |
| Linux / Kubernetes, warm / linux-6.12 | extension | 8 | 14.975 | 13.977 | 15.006 | 14.241 | 16.103 | 28.374 | — |
| Linux / Kubernetes, warm / linux-6.12 | regex | 8 | 14.836 | 13.825 | 15.017 | 13.715 | 16.568 | 29.350 | — |
| Linux / Kubernetes, warm / linux-6.12 | metadata | 8 | 39.630 | 38.636 | 39.783 | 38.431 | 42.149 | 74.478 | — |
| Linux / Kubernetes, warm / linux-6.12 | sorted | 8 | 35.622 | 34.214 | 42.444 | 41.421 | 51.324 | 47.380 | — |
| Linux / Kubernetes, warm / linux-6.12 | traversal-only | 8 | 15.507 | 14.449 | 15.670 | 14.587 | 17.397 | 26.651 | — |
| Linux / Kubernetes, warm / linux-6.12 | first | 8 | 1.717 | 0.735 | 1.731 | 0.826 | 0.747 | 2.784 | — |
| Linux / Kubernetes, warm / linux-6.12 | startup | 8 | 3.008 | 2.863 | 2.424 | 2.493 | 2.318 | 2.849 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 1 | 33.140 | 32.068 | 33.278 | 32.569 | 33.014 | 58.021 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 1 | 24.836 | 23.909 | 24.918 | 23.903 | 25.050 | 43.131 | 37.519 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 1 | 23.869 | 22.925 | 23.983 | 22.926 | 23.486 | 33.929 | 43.991 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 1 | 23.991 | 22.768 | 23.976 | 22.984 | 24.395 | 34.798 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 1 | 52.127 | 51.011 | 51.579 | 50.443 | 51.548 | 92.902 | 64.262 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 1 | 31.810 | 30.704 | 31.848 | 30.772 | 31.442 | 48.558 | 42.556 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 1 | 24.032 | 22.744 | 23.934 | 22.937 | 24.105 | 33.646 | 41.319 |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 1 | 1.581 | 0.711 | 1.584 | 0.733 | 0.701 | 1.517 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 1 | 1.478 | 0.664 | 1.484 | 0.683 | 0.632 | 1.046 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | default | 8 | 15.736 | 14.594 | 16.148 | 15.160 | 14.856 | 28.263 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | all | 8 | 10.942 | 9.924 | 10.986 | 10.111 | 11.055 | 18.765 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | extension | 8 | 9.344 | 8.545 | 9.584 | 8.325 | 9.208 | 15.736 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | regex | 8 | 9.340 | 8.382 | 9.331 | 8.302 | 9.776 | 16.433 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | metadata | 8 | 18.040 | 17.433 | 17.961 | 16.998 | 18.565 | 32.367 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | sorted | 8 | 17.920 | 17.492 | 18.063 | 17.269 | 17.184 | 24.608 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | traversal-only | 8 | 9.338 | 8.512 | 9.497 | 8.628 | 9.662 | 15.500 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | first | 8 | 1.561 | 0.718 | 1.607 | 0.738 | 0.704 | 2.783 | — |
| Linux / Kubernetes, warm / kubernetes-v1.32.0 | startup | 8 | 1.526 | 0.670 | 1.484 | 0.699 | 0.655 | 1.062 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 1 | 643.869 | 594.862 | 623.899 | 607.811 | 608.908 | 745.796 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 1 | 655.980 | 601.579 | 642.628 | 606.528 | 603.827 | 697.761 | 653.370 |
| Linux / Kubernetes, cold / linux-6.12 | extension | 1 | 639.696 | 594.862 | 600.255 | 590.102 | 603.873 | 699.729 | 669.315 |
| Linux / Kubernetes, cold / linux-6.12 | regex | 1 | 648.280 | 598.098 | 618.412 | 610.799 | 609.151 | 709.796 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 1 | 830.350 | 799.566 | 799.055 | 791.476 | 787.680 | 1002.382 | 822.088 |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 1 | 650.198 | 656.672 | 646.557 | 642.382 | 639.201 | 725.001 | 660.077 |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 1 | 665.389 | 615.742 | 629.015 | 637.467 | 654.422 | 730.097 | 670.118 |
| Linux / Kubernetes, cold / linux-6.12 | first | 1 | 20.212 | 10.888 | 21.123 | 11.168 | 9.631 | 16.215 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 1 | 16.137 | 8.573 | 16.452 | 9.276 | 9.180 | 14.249 | — |
| Linux / Kubernetes, cold / linux-6.12 | default | 8 | 107.236 | 93.572 | 104.244 | 95.177 | 95.706 | 119.563 | — |
| Linux / Kubernetes, cold / linux-6.12 | all | 8 | 106.634 | 93.173 | 104.053 | 93.600 | 93.113 | 110.799 | — |
| Linux / Kubernetes, cold / linux-6.12 | extension | 8 | 114.925 | 101.005 | 116.094 | 106.052 | 102.661 | 118.279 | — |
| Linux / Kubernetes, cold / linux-6.12 | regex | 8 | 120.510 | 112.411 | 125.805 | 115.410 | 112.328 | 124.870 | — |
| Linux / Kubernetes, cold / linux-6.12 | metadata | 8 | 164.762 | 163.443 | 165.162 | 153.711 | 153.897 | 196.387 | — |
| Linux / Kubernetes, cold / linux-6.12 | sorted | 8 | 128.701 | 116.882 | 127.229 | 117.498 | 119.085 | 134.053 | — |
| Linux / Kubernetes, cold / linux-6.12 | traversal-only | 8 | 107.833 | 93.121 | 104.801 | 93.399 | 93.826 | 106.312 | — |
| Linux / Kubernetes, cold / linux-6.12 | first | 8 | 20.884 | 10.423 | 21.334 | 11.435 | 9.765 | 17.675 | — |
| Linux / Kubernetes, cold / linux-6.12 | startup | 8 | 16.962 | 11.235 | 16.943 | 10.957 | 9.237 | 13.884 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 1 | 601.771 | 587.849 | 610.677 | 597.205 | 567.339 | 631.844 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 1 | 572.216 | 566.855 | 576.833 | 556.033 | 540.122 | 579.984 | 590.442 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 1 | 581.554 | 567.703 | 573.919 | 566.395 | 554.512 | 590.552 | 594.439 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 1 | 555.954 | 550.708 | 572.807 | 548.812 | 552.740 | 572.135 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 1 | 605.965 | 594.702 | 619.104 | 600.864 | 595.741 | 664.967 | 627.993 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 1 | 578.908 | 577.608 | 582.485 | 561.288 | 549.110 | 580.921 | 572.410 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 1 | 580.998 | 575.879 | 572.292 | 564.343 | 561.285 | 576.532 | 589.811 |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 1 | 20.302 | 10.643 | 21.295 | 10.896 | 9.936 | 16.818 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 1 | 15.989 | 8.838 | 16.427 | 9.875 | 9.146 | 13.975 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | default | 8 | 102.494 | 88.769 | 100.794 | 91.474 | 89.874 | 103.079 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | all | 8 | 93.795 | 79.259 | 90.192 | 79.512 | 79.268 | 90.310 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | extension | 8 | 93.550 | 78.603 | 90.706 | 78.008 | 79.703 | 89.418 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | regex | 8 | 92.310 | 77.963 | 92.541 | 79.357 | 79.740 | 92.992 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | metadata | 8 | 109.007 | 98.568 | 110.260 | 99.109 | 109.807 | 125.790 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | sorted | 8 | 112.023 | 100.805 | 117.821 | 109.516 | 105.028 | 113.389 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | traversal-only | 8 | 102.137 | 89.467 | 100.719 | 89.232 | 88.002 | 101.112 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | first | 8 | 20.591 | 10.150 | 21.575 | 11.314 | 9.848 | 18.087 | — |
| Linux / Kubernetes, cold / kubernetes-v1.32.0 | startup | 8 | 16.798 | 8.717 | 16.956 | 9.635 | 8.994 | 14.795 | — |
| Wide frontier, warm / generated-wide-16384 | default | 1 | 12.047 | 11.176 | 11.930 | 11.058 | 12.823 | 25.299 | — |
| Wide frontier, warm / generated-wide-16384 | all | 1 | 11.815 | 10.819 | 11.724 | 10.759 | 12.080 | 24.292 | 21.505 |
| Wide frontier, warm / generated-wide-16384 | extension | 1 | 11.940 | 10.998 | 11.844 | 10.858 | 12.291 | 25.155 | 24.548 |
| Wide frontier, warm / generated-wide-16384 | traversal-only | 1 | 11.816 | 10.776 | 11.705 | 10.701 | 12.131 | 18.643 | 23.360 |
| Wide frontier, warm / generated-wide-16384 | default | 8 | 7.646 | 6.794 | 7.840 | 6.773 | 9.708 | 13.752 | — |
| Wide frontier, warm / generated-wide-16384 | all | 8 | 7.439 | 6.500 | 7.466 | 6.520 | 9.182 | 12.224 | — |
| Wide frontier, warm / generated-wide-16384 | extension | 8 | 7.504 | 6.518 | 7.381 | 6.541 | 9.090 | 13.690 | — |
| Wide frontier, warm / generated-wide-16384 | traversal-only | 8 | 6.862 | 5.962 | 6.817 | 5.785 | 8.744 | 11.812 | — |
| Wide frontier, cold / generated-wide-16384 | default | 1 | 442.960 | 434.570 | 448.433 | 426.650 | 424.237 | 456.872 | — |
| Wide frontier, cold / generated-wide-16384 | all | 1 | 443.697 | 422.569 | 443.500 | 430.185 | 455.748 | 458.494 | 465.788 |
| Wide frontier, cold / generated-wide-16384 | extension | 1 | 452.230 | 426.788 | 435.204 | 416.355 | 412.307 | 431.428 | 450.716 |
| Wide frontier, cold / generated-wide-16384 | traversal-only | 1 | 451.308 | 419.310 | 418.932 | 410.053 | 416.386 | 422.458 | 438.576 |
| Wide frontier, cold / generated-wide-16384 | default | 8 | 81.514 | 68.710 | 78.646 | 68.206 | 74.283 | 83.825 | — |
| Wide frontier, cold / generated-wide-16384 | all | 8 | 79.676 | 67.974 | 77.259 | 66.686 | 70.023 | 79.265 | — |
| Wide frontier, cold / generated-wide-16384 | extension | 8 | 79.561 | 66.085 | 77.981 | 66.876 | 69.869 | 79.910 | — |
| Wide frontier, cold / generated-wide-16384 | traversal-only | 8 | 80.929 | 67.469 | 78.872 | 67.660 | 71.471 | 77.920 | — |
