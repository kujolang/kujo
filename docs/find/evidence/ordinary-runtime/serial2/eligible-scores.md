| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 33/36 | 34/36 |
| Synthetic cold | 30/36 | 35/36 | 27/36 | 34/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 27/36 | 29/36 | 29/36 | 29/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 8/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.960 | 0.950 | 0.945 | 0.994 | 0.967 | 3.298 | — |
| Synthetic warm | kujo-source | all | 1 | 0.724 | 0.692 | 0.770 | 0.690 | 0.765 | 1.745 | 0.877 |
| Synthetic warm | kujo-source | extension | 1 | 0.763 | 0.725 | 0.735 | 0.716 | 0.809 | 1.975 | 0.933 |
| Synthetic warm | kujo-source | regex | 1 | 0.681 | 0.666 | 0.718 | 0.668 | 0.798 | 1.751 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.837 | 0.784 | 0.813 | 0.800 | 0.863 | 2.170 | 0.937 |
| Synthetic warm | kujo-source | sorted | 1 | 1.905 | 1.926 | 1.929 | 1.892 | 1.883 | 2.915 | 1.907 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.698 | 0.676 | 0.734 | 0.682 | 0.836 | 1.615 | 0.850 |
| Synthetic warm | kujo-source | first | 1 | 0.626 | 0.606 | 0.639 | 0.617 | 0.678 | 1.406 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.631 | 0.603 | 0.612 | 0.583 | 0.633 | 1.007 | — |
| Synthetic warm | kujo-source | default | 8 | 0.980 | 0.958 | 0.979 | 0.919 | 1.344 | 4.593 | — |
| Synthetic warm | kujo-source | all | 8 | 0.764 | 0.712 | 0.759 | 0.714 | 1.121 | 3.207 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.733 | 0.733 | 0.734 | 0.730 | 1.151 | 4.227 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.679 | 0.688 | 0.701 | 0.670 | 1.145 | 3.224 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.813 | 0.800 | 0.840 | 0.792 | 1.193 | 4.372 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.920 | 1.936 | 1.925 | 1.906 | 2.253 | 5.210 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.709 | 0.682 | 0.734 | 0.686 | 1.203 | 3.043 | — |
| Synthetic warm | kujo-source | first | 8 | 0.656 | 0.636 | 0.644 | 0.604 | 0.682 | 2.729 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.651 | 0.603 | 0.618 | 0.585 | 0.636 | 0.996 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.470 | 2.402 | 2.460 | 2.424 | 2.630 | 7.633 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.686 | 7.682 | 7.702 | 7.621 | 8.520 | 18.307 | 11.045 |
| Synthetic warm | generated-30000 | extension | 1 | 7.184 | 7.201 | 7.259 | 7.112 | 7.810 | 16.956 | 16.950 |
| Synthetic warm | generated-30000 | regex | 1 | 7.232 | 7.142 | 7.158 | 7.167 | 8.588 | 17.611 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 26.172 | 26.207 | 26.586 | 25.505 | 28.895 | 52.976 | 29.704 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.699 | 13.731 | 13.707 | 13.769 | 14.669 | 23.037 | 15.876 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.849 | 6.838 | 6.916 | 6.833 | 8.006 | 13.887 | 14.110 |
| Synthetic warm | generated-30000 | first | 1 | 0.597 | 0.620 | 0.639 | 0.596 | 0.656 | 1.519 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.607 | 0.586 | 0.624 | 0.600 | 0.651 | 1.066 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.125 | 2.092 | 2.160 | 2.188 | 2.455 | 6.317 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.550 | 4.314 | 4.305 | 4.421 | 4.990 | 11.042 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.119 | 3.935 | 4.051 | 4.207 | 4.362 | 10.476 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.056 | 4.056 | 4.111 | 4.083 | 4.846 | 11.099 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.681 | 8.724 | 8.922 | 8.818 | 10.199 | 21.060 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.388 | 10.601 | 10.790 | 10.784 | 11.166 | 15.477 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.786 | 3.717 | 3.734 | 3.757 | 4.367 | 9.345 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.623 | 0.599 | 0.625 | 0.583 | 0.667 | 3.280 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.628 | 0.605 | 0.657 | 0.596 | 0.653 | 1.018 | — |
| Synthetic cold | kujo-source | default | 1 | 11.006 | 10.276 | 11.455 | 10.370 | 11.833 | 20.775 | — |
| Synthetic cold | kujo-source | all | 1 | 9.266 | 8.629 | 9.342 | 8.266 | 10.505 | 17.065 | 18.045 |
| Synthetic cold | kujo-source | extension | 1 | 9.657 | 8.652 | 9.925 | 8.474 | 10.418 | 18.903 | 19.189 |
| Synthetic cold | kujo-source | regex | 1 | 9.365 | 8.362 | 9.588 | 8.295 | 10.456 | 18.147 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.810 | 9.144 | 10.130 | 8.920 | 10.334 | 18.906 | 18.455 |
| Synthetic cold | kujo-source | sorted | 1 | 31.148 | 32.525 | 33.314 | 32.707 | 31.957 | 31.846 | 31.464 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.272 | 8.989 | 10.133 | 9.351 | 10.528 | 17.259 | 19.104 |
| Synthetic cold | kujo-source | first | 1 | 7.776 | 7.070 | 7.915 | 6.829 | 8.847 | 15.132 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.680 | 6.293 | 6.500 | 6.117 | 8.136 | 13.039 | — |
| Synthetic cold | kujo-source | default | 8 | 12.289 | 11.424 | 13.236 | 11.736 | 12.750 | 26.613 | — |
| Synthetic cold | kujo-source | all | 8 | 9.162 | 8.155 | 9.362 | 8.215 | 9.690 | 18.791 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.379 | 8.362 | 9.412 | 8.320 | 9.322 | 18.652 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.866 | 8.235 | 8.892 | 8.032 | 9.703 | 19.233 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.500 | 8.675 | 9.917 | 8.664 | 9.785 | 18.807 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.493 | 32.253 | 32.670 | 32.832 | 32.484 | 32.496 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.914 | 8.545 | 9.774 | 8.618 | 9.554 | 18.862 | — |
| Synthetic cold | kujo-source | first | 8 | 7.630 | 6.962 | 7.609 | 6.775 | 8.519 | 16.112 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.492 | 6.330 | 6.584 | 6.398 | 7.745 | 13.121 | — |
| Synthetic cold | generated-30000 | default | 1 | 35.822 | 34.984 | 35.282 | 34.998 | 35.596 | 49.851 | — |
| Synthetic cold | generated-30000 | all | 1 | 72.751 | 72.587 | 73.234 | 72.970 | 75.615 | 92.077 | 86.211 |
| Synthetic cold | generated-30000 | extension | 1 | 74.702 | 72.936 | 73.635 | 73.034 | 75.914 | 91.458 | 96.281 |
| Synthetic cold | generated-30000 | regex | 1 | 75.409 | 74.616 | 75.286 | 73.099 | 78.720 | 95.484 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 146.320 | 145.822 | 144.832 | 143.450 | 148.837 | 187.717 | 158.219 |
| Synthetic cold | generated-30000 | sorted | 1 | 96.273 | 96.207 | 96.835 | 96.443 | 98.644 | 107.500 | 94.233 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 75.319 | 74.346 | 74.911 | 74.061 | 78.184 | 91.868 | 92.427 |
| Synthetic cold | generated-30000 | first | 1 | 7.509 | 6.828 | 7.813 | 6.813 | 8.918 | 16.196 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.419 | 6.293 | 6.259 | 6.127 | 7.893 | 13.077 | — |
| Synthetic cold | generated-30000 | default | 8 | 19.407 | 18.171 | 19.745 | 19.269 | 19.942 | 33.401 | — |
| Synthetic cold | generated-30000 | all | 8 | 19.331 | 19.195 | 20.107 | 19.035 | 19.924 | 31.143 | — |
| Synthetic cold | generated-30000 | extension | 8 | 20.023 | 18.516 | 20.286 | 18.299 | 19.944 | 33.037 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.969 | 18.161 | 19.465 | 17.835 | 19.547 | 32.954 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 44.340 | 43.472 | 45.540 | 43.607 | 47.426 | 65.730 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.853 | 41.836 | 41.530 | 41.158 | 43.671 | 48.790 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 20.624 | 18.750 | 19.828 | 19.257 | 19.760 | 30.452 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.514 | 7.035 | 7.761 | 6.896 | 9.035 | 16.685 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.846 | 6.437 | 6.627 | 6.319 | 8.042 | 12.914 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.727 | 52.734 | 53.004 | 52.981 | 59.923 | 175.324 | — |
| Million entries warm | generated-1000000 | all | 1 | 238.626 | 238.229 | 238.009 | 239.431 | 268.521 | 533.119 | 338.461 |
| Million entries warm | generated-1000000 | extension | 1 | 225.053 | 226.147 | 224.347 | 225.122 | 244.214 | 488.048 | 527.887 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 212.851 | 214.111 | 213.588 | 213.948 | 243.298 | 400.301 | 441.447 |
| Million entries warm | generated-1000000 | default | 8 | 24.968 | 23.908 | 24.150 | 23.456 | 26.884 | 78.635 | — |
| Million entries warm | generated-1000000 | all | 8 | 225.135 | 224.923 | 134.219 | 105.189 | 219.884 | 225.654 | — |
| Million entries warm | generated-1000000 | extension | 8 | 94.647 | 94.044 | 94.815 | 94.857 | 105.394 | 192.343 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.513 | 89.252 | 89.378 | 89.062 | 106.639 | 161.727 | — |
| Production warm | linux-6.12 | default | 1 | 40.866 | 40.364 | 40.429 | 40.415 | 43.025 | 86.906 | — |
| Production warm | linux-6.12 | all | 1 | 34.976 | 35.122 | 34.774 | 34.843 | 39.239 | 77.552 | 55.221 |
| Production warm | linux-6.12 | extension | 1 | 38.202 | 35.516 | 35.337 | 36.656 | 38.083 | 60.146 | 75.571 |
| Production warm | linux-6.12 | regex | 1 | 37.310 | 38.381 | 38.518 | 36.944 | 43.245 | 66.050 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.061 | 117.742 | 117.830 | 117.855 | 124.330 | 227.914 | 138.364 |
| Production warm | linux-6.12 | sorted | 1 | 51.812 | 51.521 | 52.141 | 51.364 | 56.356 | 96.430 | 70.092 |
| Production warm | linux-6.12 | traversal-only | 1 | 33.350 | 33.250 | 32.856 | 32.650 | 36.743 | 57.506 | 65.701 |
| Production warm | linux-6.12 | first | 1 | 0.674 | 0.641 | 0.669 | 0.622 | 0.693 | 1.543 | — |
| Production warm | linux-6.12 | startup | 1 | 0.615 | 0.604 | 0.639 | 0.625 | 0.653 | 1.037 | — |
| Production warm | linux-6.12 | default | 8 | 15.339 | 15.435 | 15.525 | 15.581 | 17.001 | 34.222 | — |
| Production warm | linux-6.12 | all | 8 | 14.005 | 13.866 | 14.074 | 13.950 | 16.272 | 29.595 | — |
| Production warm | linux-6.12 | extension | 8 | 12.189 | 12.132 | 12.216 | 12.211 | 14.452 | 27.254 | — |
| Production warm | linux-6.12 | regex | 8 | 12.051 | 12.283 | 12.109 | 12.221 | 14.915 | 27.456 | — |
| Production warm | linux-6.12 | metadata | 8 | 36.555 | 36.472 | 35.881 | 35.754 | 40.234 | 71.602 | — |
| Production warm | linux-6.12 | sorted | 8 | 31.294 | 31.489 | 31.257 | 31.136 | 34.603 | 44.768 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.962 | 11.955 | 11.958 | 11.900 | 14.363 | 24.237 | — |
| Production warm | linux-6.12 | first | 8 | 0.632 | 0.620 | 0.663 | 0.611 | 0.683 | 2.770 | — |
| Production warm | linux-6.12 | startup | 8 | 0.616 | 0.602 | 0.622 | 0.590 | 0.649 | 1.028 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 26.461 | 25.995 | 25.731 | 25.793 | 30.101 | 55.424 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 20.672 | 20.387 | 19.999 | 19.871 | 21.815 | 40.920 | 34.460 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 18.008 | 18.255 | 18.667 | 18.757 | 19.079 | 29.589 | 40.296 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.236 | 17.374 | 17.530 | 17.355 | 19.762 | 29.782 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 45.613 | 46.215 | 47.003 | 46.128 | 48.840 | 88.906 | 60.231 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 26.917 | 26.711 | 27.013 | 26.925 | 28.268 | 45.202 | 39.195 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.077 | 16.992 | 16.981 | 16.639 | 18.544 | 27.947 | 35.947 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.637 | 0.626 | 0.647 | 0.628 | 0.686 | 1.463 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.596 | 0.590 | 0.633 | 0.606 | 0.637 | 1.037 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 11.498 | 11.403 | 11.293 | 11.227 | 13.407 | 25.657 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.515 | 8.394 | 8.473 | 8.343 | 9.302 | 15.842 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.800 | 7.876 | 7.722 | 7.684 | 8.459 | 15.543 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.721 | 7.563 | 7.693 | 7.721 | 9.145 | 15.754 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.765 | 13.660 | 13.767 | 14.063 | 15.324 | 29.446 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.911 | 14.500 | 14.854 | 14.763 | 15.823 | 21.750 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.676 | 7.602 | 7.669 | 7.848 | 9.221 | 14.991 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.634 | 0.610 | 0.669 | 0.613 | 0.695 | 1.806 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.607 | 0.594 | 0.603 | 0.588 | 0.614 | 0.995 | — |
| Production cold | linux-6.12 | default | 1 | 631.633 | 667.231 | 640.528 | 648.392 | 657.308 | 770.075 | — |
| Production cold | linux-6.12 | all | 1 | 640.105 | 658.263 | 651.236 | 661.054 | 647.913 | 725.488 | 676.445 |
| Production cold | linux-6.12 | extension | 1 | 674.666 | 647.506 | 636.115 | 634.376 | 649.497 | 705.642 | 684.226 |
| Production cold | linux-6.12 | regex | 1 | 660.967 | 653.390 | 651.980 | 629.981 | 652.571 | 730.919 | — |
| Production cold | linux-6.12 | metadata | 1 | 843.392 | 832.743 | 831.305 | 848.664 | 833.060 | 1008.759 | 845.914 |
| Production cold | linux-6.12 | sorted | 1 | 678.513 | 689.535 | 670.199 | 666.501 | 677.959 | 742.435 | 691.429 |
| Production cold | linux-6.12 | traversal-only | 1 | 627.317 | 632.012 | 635.487 | 634.592 | 628.650 | 738.994 | 685.852 |
| Production cold | linux-6.12 | first | 1 | 8.084 | 7.436 | 8.366 | 7.166 | 9.298 | 15.894 | — |
| Production cold | linux-6.12 | startup | 1 | 7.013 | 6.813 | 7.019 | 6.814 | 8.630 | 13.624 | — |
| Production cold | linux-6.12 | default | 8 | 96.040 | 95.000 | 96.701 | 96.202 | 101.690 | 125.552 | — |
| Production cold | linux-6.12 | all | 8 | 94.341 | 93.666 | 95.572 | 93.374 | 96.807 | 113.531 | — |
| Production cold | linux-6.12 | extension | 8 | 95.509 | 93.239 | 95.088 | 93.470 | 96.227 | 110.813 | — |
| Production cold | linux-6.12 | regex | 8 | 95.009 | 93.799 | 94.715 | 93.439 | 97.506 | 112.941 | — |
| Production cold | linux-6.12 | metadata | 8 | 150.372 | 150.386 | 152.155 | 151.074 | 155.875 | 199.171 | — |
| Production cold | linux-6.12 | sorted | 8 | 119.272 | 117.940 | 119.986 | 118.722 | 121.956 | 138.309 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 95.334 | 94.091 | 95.484 | 93.399 | 97.567 | 110.630 | — |
| Production cold | linux-6.12 | first | 8 | 7.983 | 7.489 | 8.486 | 7.205 | 9.502 | 17.126 | — |
| Production cold | linux-6.12 | startup | 8 | 7.142 | 7.035 | 7.129 | 6.952 | 8.639 | 14.510 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 575.712 | 584.675 | 587.494 | 603.058 | 586.512 | 570.894 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 578.943 | 571.544 | 574.648 | 559.424 | 573.847 | 576.633 | 592.327 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 584.117 | 548.953 | 544.470 | 571.892 | 564.855 | 545.993 | 596.349 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 565.887 | 549.965 | 548.590 | 564.213 | 580.199 | 538.658 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 596.270 | 600.530 | 596.927 | 582.858 | 601.471 | 655.183 | 622.448 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 576.542 | 589.108 | 584.820 | 581.800 | 588.861 | 582.669 | 606.655 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 569.269 | 555.901 | 566.713 | 597.820 | 565.695 | 554.057 | 584.068 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.305 | 8.198 | 8.776 | 7.745 | 9.797 | 16.446 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.402 | 7.308 | 7.415 | 7.017 | 9.005 | 13.954 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 88.580 | 87.588 | 89.539 | 87.431 | 87.232 | 104.674 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 80.502 | 79.913 | 81.959 | 79.474 | 82.944 | 95.074 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 80.189 | 78.297 | 79.413 | 78.590 | 80.657 | 93.656 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 81.467 | 78.786 | 80.346 | 78.699 | 81.418 | 94.355 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 92.856 | 91.609 | 92.674 | 91.998 | 94.170 | 117.360 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 95.691 | 95.311 | 96.072 | 95.435 | 97.266 | 110.027 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 80.605 | 79.338 | 81.210 | 79.814 | 81.103 | 93.441 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.303 | 7.748 | 8.650 | 7.613 | 9.529 | 17.645 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.277 | 7.128 | 7.316 | 7.099 | 8.962 | 14.414 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.960 | 11.027 | 11.236 | 10.999 | 13.095 | 25.441 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.893 | 10.937 | 10.701 | 10.666 | 12.084 | 24.286 | 21.550 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.814 | 10.791 | 10.744 | 10.685 | 12.118 | 25.089 | 24.464 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.195 | 10.266 | 10.366 | 10.321 | 11.730 | 18.086 | 22.895 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.698 | 6.487 | 6.522 | 6.499 | 9.622 | 13.590 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.383 | 6.312 | 6.224 | 6.169 | 9.068 | 12.540 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.524 | 6.403 | 6.369 | 6.268 | 9.128 | 13.629 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.894 | 6.016 | 5.994 | 5.911 | 9.032 | 11.906 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 410.887 | 416.307 | 413.991 | 409.761 | 420.411 | 445.917 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 406.656 | 407.103 | 421.129 | 403.364 | 413.692 | 438.920 | 440.080 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 408.901 | 407.220 | 407.806 | 413.712 | 412.764 | 435.059 | 438.237 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 410.019 | 407.046 | 408.146 | 405.449 | 411.174 | 422.026 | 435.351 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 64.241 | 63.734 | 63.835 | 63.096 | 71.965 | 83.281 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 63.312 | 61.911 | 62.800 | 61.352 | 68.004 | 77.068 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 62.644 | 61.607 | 63.058 | 61.729 | 68.097 | 78.763 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 63.105 | 61.766 | 62.903 | 61.803 | 68.264 | 76.809 | — |
