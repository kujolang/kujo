| Matrix | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 4/36 | 24/36 | 4/36 | 24/36 |
| Synthetic cold | 1/36 | 10/36 | 1/36 | 7/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 21/36 | 31/36 | 23/36 | 28/36 |
| Production cold | 5/36 | 20/36 | 2/36 | 19/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 1/8 | 6/8 | 0/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.946 | 1.078 | 1.858 | 1.069 | 1.009 | 3.440 | — |
| Synthetic warm | kujo-source | all | 1 | 1.631 | 0.796 | 1.628 | 0.784 | 0.815 | 1.826 | 0.918 |
| Synthetic warm | kujo-source | extension | 1 | 1.581 | 0.812 | 1.598 | 0.796 | 0.807 | 2.014 | 0.959 |
| Synthetic warm | kujo-source | regex | 1 | 1.542 | 0.775 | 1.553 | 0.773 | 0.826 | 1.825 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.720 | 0.884 | 1.745 | 0.907 | 0.898 | 2.240 | 1.015 |
| Synthetic warm | kujo-source | sorted | 1 | 2.859 | 1.916 | 2.895 | 1.951 | 1.944 | 3.038 | 1.922 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.714 | 0.786 | 1.666 | 0.765 | 0.913 | 1.734 | 0.866 |
| Synthetic warm | kujo-source | first | 1 | 1.475 | 0.702 | 1.565 | 0.697 | 0.685 | 1.496 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.300 | 0.638 | 1.430 | 0.643 | 0.644 | 1.024 | — |
| Synthetic warm | kujo-source | default | 8 | 2.234 | 1.479 | 2.335 | 1.466 | 1.326 | 4.608 | — |
| Synthetic warm | kujo-source | all | 8 | 2.109 | 1.221 | 2.111 | 1.160 | 1.185 | 4.265 | — |
| Synthetic warm | kujo-source | extension | 8 | 2.136 | 1.272 | 2.152 | 1.206 | 1.165 | 4.473 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.075 | 1.186 | 2.169 | 1.225 | 1.247 | 3.426 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.130 | 1.248 | 2.161 | 1.231 | 1.250 | 4.665 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.190 | 2.318 | 3.249 | 2.292 | 2.298 | 5.341 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 2.208 | 1.133 | 2.091 | 1.148 | 1.176 | 3.962 | — |
| Synthetic warm | kujo-source | first | 8 | 1.616 | 0.704 | 1.555 | 0.692 | 0.686 | 2.830 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.408 | 0.664 | 1.490 | 0.664 | 0.660 | 1.059 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.509 | 2.561 | 3.500 | 2.504 | 2.731 | 7.825 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.908 | 7.890 | 8.994 | 7.831 | 8.733 | 18.853 | 11.203 |
| Synthetic warm | generated-30000 | extension | 1 | 8.464 | 7.343 | 8.449 | 7.289 | 7.902 | 17.198 | 16.917 |
| Synthetic warm | generated-30000 | regex | 1 | 8.381 | 7.403 | 8.498 | 7.283 | 8.748 | 17.816 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 33.370 | 32.253 | 32.907 | 29.844 | 34.762 | 56.949 | 35.418 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.951 | 14.078 | 15.061 | 13.910 | 14.936 | 23.713 | 16.056 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.802 | 6.828 | 7.714 | 6.817 | 7.846 | 14.057 | 14.045 |
| Synthetic warm | generated-30000 | first | 1 | 1.523 | 0.698 | 1.559 | 0.670 | 0.669 | 1.574 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.357 | 0.663 | 1.461 | 0.663 | 0.651 | 1.021 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.097 | 2.091 | 3.106 | 2.102 | 2.400 | 7.194 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.491 | 4.581 | 5.464 | 4.535 | 5.046 | 10.898 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.884 | 4.162 | 5.223 | 4.099 | 4.453 | 10.603 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.293 | 4.208 | 5.190 | 4.136 | 5.150 | 10.329 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 10.080 | 9.065 | 10.453 | 9.206 | 10.473 | 21.982 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.603 | 10.522 | 11.348 | 10.210 | 11.079 | 15.929 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.727 | 3.683 | 4.723 | 3.938 | 4.624 | 8.431 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.462 | 0.684 | 1.579 | 0.701 | 0.698 | 3.225 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.337 | 0.657 | 1.409 | 0.659 | 0.648 | 1.031 | — |
| Synthetic cold | kujo-source | default | 1 | 23.813 | 13.119 | 24.211 | 14.777 | 12.518 | 19.743 | — |
| Synthetic cold | kujo-source | all | 1 | 21.633 | 11.247 | 20.540 | 10.888 | 9.837 | 16.667 | 15.526 |
| Synthetic cold | kujo-source | extension | 1 | 21.731 | 11.034 | 21.228 | 11.962 | 10.818 | 16.596 | 19.160 |
| Synthetic cold | kujo-source | regex | 1 | 22.118 | 11.725 | 22.534 | 11.681 | 10.297 | 16.945 | — |
| Synthetic cold | kujo-source | metadata | 1 | 21.702 | 10.841 | 21.395 | 11.376 | 10.803 | 16.469 | 18.408 |
| Synthetic cold | kujo-source | sorted | 1 | 32.637 | 33.530 | 33.312 | 33.554 | 33.849 | 33.435 | 31.642 |
| Synthetic cold | kujo-source | traversal-only | 1 | 21.713 | 11.250 | 21.675 | 11.089 | 10.600 | 16.859 | 18.008 |
| Synthetic cold | kujo-source | first | 1 | 20.127 | 9.810 | 20.256 | 9.985 | 8.897 | 14.422 | — |
| Synthetic cold | kujo-source | startup | 1 | 15.162 | 8.203 | 15.434 | 7.809 | 8.477 | 12.931 | — |
| Synthetic cold | kujo-source | default | 8 | 25.941 | 14.763 | 25.283 | 15.247 | 12.846 | 23.523 | — |
| Synthetic cold | kujo-source | all | 8 | 20.539 | 10.384 | 20.665 | 10.272 | 9.562 | 17.471 | — |
| Synthetic cold | kujo-source | extension | 8 | 21.528 | 10.632 | 20.430 | 10.613 | 9.795 | 18.635 | — |
| Synthetic cold | kujo-source | regex | 8 | 20.675 | 10.788 | 22.021 | 10.831 | 9.699 | 17.169 | — |
| Synthetic cold | kujo-source | metadata | 8 | 20.354 | 10.412 | 20.836 | 10.677 | 9.766 | 18.636 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.840 | 32.430 | 33.420 | 32.252 | 32.527 | 33.196 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 21.478 | 10.623 | 22.209 | 10.660 | 10.255 | 16.882 | — |
| Synthetic cold | kujo-source | first | 8 | 19.853 | 9.338 | 19.430 | 10.064 | 9.203 | 15.845 | — |
| Synthetic cold | kujo-source | startup | 8 | 14.685 | 7.711 | 15.059 | 7.959 | 7.866 | 11.951 | — |
| Synthetic cold | generated-30000 | default | 1 | 46.340 | 35.002 | 46.296 | 35.325 | 33.361 | 46.416 | — |
| Synthetic cold | generated-30000 | all | 1 | 76.888 | 66.734 | 76.381 | 66.412 | 67.034 | 82.455 | 77.369 |
| Synthetic cold | generated-30000 | extension | 1 | 75.633 | 66.079 | 75.338 | 66.165 | 65.737 | 81.612 | 83.967 |
| Synthetic cold | generated-30000 | regex | 1 | 77.001 | 66.774 | 77.037 | 67.754 | 67.413 | 80.803 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 157.242 | 137.128 | 148.540 | 138.993 | 139.462 | 171.238 | 149.353 |
| Synthetic cold | generated-30000 | sorted | 1 | 104.979 | 90.609 | 93.413 | 89.137 | 89.062 | 99.582 | 87.185 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 79.191 | 66.102 | 76.796 | 66.877 | 66.402 | 78.949 | 81.593 |
| Synthetic cold | generated-30000 | first | 1 | 18.919 | 9.171 | 18.549 | 9.422 | 8.425 | 14.421 | — |
| Synthetic cold | generated-30000 | startup | 1 | 14.901 | 7.988 | 14.833 | 7.933 | 7.797 | 12.280 | — |
| Synthetic cold | generated-30000 | default | 8 | 31.834 | 20.258 | 32.952 | 21.011 | 18.235 | 29.725 | — |
| Synthetic cold | generated-30000 | all | 8 | 30.731 | 20.389 | 30.688 | 20.535 | 19.784 | 30.380 | — |
| Synthetic cold | generated-30000 | extension | 8 | 29.372 | 19.572 | 29.047 | 19.711 | 18.582 | 29.400 | — |
| Synthetic cold | generated-30000 | regex | 8 | 31.403 | 20.249 | 31.339 | 20.869 | 18.693 | 31.598 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 57.507 | 46.622 | 57.100 | 46.768 | 47.014 | 64.737 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 45.979 | 43.460 | 44.823 | 43.824 | 42.193 | 48.853 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 29.791 | 19.572 | 29.908 | 19.510 | 18.811 | 28.151 | — |
| Synthetic cold | generated-30000 | first | 8 | 19.025 | 9.449 | 18.898 | 9.838 | 8.934 | 15.819 | — |
| Synthetic cold | generated-30000 | startup | 8 | 15.361 | 8.411 | 15.582 | 7.709 | 8.519 | 12.522 | — |
| Million entries warm | generated-1000000 | default | 1 | 55.351 | 54.086 | 53.947 | 53.408 | 59.549 | 175.203 | — |
| Million entries warm | generated-1000000 | all | 1 | 241.303 | 241.398 | 240.548 | 239.780 | 268.044 | 522.470 | 339.649 |
| Million entries warm | generated-1000000 | extension | 1 | 227.429 | 225.934 | 227.100 | 225.131 | 242.579 | 486.745 | 528.988 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 216.269 | 214.645 | 216.165 | 215.261 | 247.828 | 399.600 | 440.095 |
| Million entries warm | generated-1000000 | default | 8 | 24.302 | 23.245 | 24.510 | 23.239 | 26.839 | 78.278 | — |
| Million entries warm | generated-1000000 | all | 8 | 225.071 | 224.049 | 103.432 | 102.655 | 117.175 | 224.572 | — |
| Million entries warm | generated-1000000 | extension | 8 | 93.454 | 92.995 | 93.815 | 92.770 | 103.781 | 194.966 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.403 | 87.609 | 87.986 | 87.943 | 102.675 | 160.276 | — |
| Production warm | linux-6.12 | default | 1 | 41.881 | 40.736 | 41.450 | 40.350 | 43.249 | 86.355 | — |
| Production warm | linux-6.12 | all | 1 | 36.178 | 35.140 | 34.850 | 34.548 | 37.336 | 76.826 | 53.494 |
| Production warm | linux-6.12 | extension | 1 | 35.496 | 34.240 | 35.223 | 33.974 | 36.400 | 59.535 | 73.188 |
| Production warm | linux-6.12 | regex | 1 | 34.942 | 33.818 | 35.245 | 33.957 | 39.215 | 60.864 | — |
| Production warm | linux-6.12 | metadata | 1 | 120.356 | 117.561 | 119.107 | 118.830 | 124.180 | 226.211 | 138.685 |
| Production warm | linux-6.12 | sorted | 1 | 53.238 | 51.818 | 52.625 | 52.068 | 55.591 | 93.281 | 70.438 |
| Production warm | linux-6.12 | traversal-only | 1 | 34.631 | 33.423 | 35.037 | 33.647 | 38.198 | 58.681 | 66.438 |
| Production warm | linux-6.12 | first | 1 | 1.481 | 0.675 | 1.556 | 0.712 | 0.656 | 1.492 | — |
| Production warm | linux-6.12 | startup | 1 | 1.237 | 0.659 | 1.320 | 0.644 | 0.624 | 0.999 | — |
| Production warm | linux-6.12 | default | 8 | 17.323 | 16.341 | 17.214 | 16.494 | 18.543 | 35.900 | — |
| Production warm | linux-6.12 | all | 8 | 15.913 | 14.687 | 15.748 | 14.591 | 16.711 | 30.076 | — |
| Production warm | linux-6.12 | extension | 8 | 13.797 | 12.617 | 13.414 | 12.314 | 14.068 | 25.843 | — |
| Production warm | linux-6.12 | regex | 8 | 13.145 | 12.111 | 13.060 | 12.059 | 14.506 | 26.848 | — |
| Production warm | linux-6.12 | metadata | 8 | 38.658 | 38.416 | 38.831 | 37.611 | 41.142 | 73.164 | — |
| Production warm | linux-6.12 | sorted | 8 | 33.913 | 34.056 | 33.760 | 33.691 | 35.086 | 44.929 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 13.708 | 12.403 | 13.392 | 12.120 | 14.643 | 24.085 | — |
| Production warm | linux-6.12 | first | 8 | 1.504 | 0.686 | 1.379 | 0.704 | 0.666 | 2.677 | — |
| Production warm | linux-6.12 | startup | 8 | 1.249 | 0.632 | 1.281 | 0.649 | 0.635 | 0.991 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 32.033 | 31.312 | 32.744 | 31.415 | 31.972 | 57.960 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 24.953 | 27.420 | 28.695 | 26.073 | 25.473 | 52.787 | 41.700 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 21.434 | 18.540 | 21.774 | 19.460 | 19.741 | 29.910 | 42.125 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 18.663 | 17.624 | 19.245 | 18.120 | 20.713 | 30.957 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 48.884 | 47.726 | 48.733 | 47.998 | 49.685 | 89.831 | 61.125 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 31.646 | 29.775 | 30.073 | 28.751 | 30.399 | 52.221 | 40.406 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 20.956 | 19.737 | 20.313 | 19.127 | 20.391 | 30.673 | 38.299 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.515 | 0.695 | 1.559 | 0.723 | 0.695 | 1.524 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.240 | 0.638 | 1.299 | 0.632 | 0.639 | 1.012 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.657 | 13.374 | 14.853 | 13.240 | 14.301 | 26.806 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.497 | 8.590 | 9.766 | 8.725 | 10.116 | 17.751 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.692 | 7.820 | 9.055 | 8.127 | 8.468 | 16.597 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 9.168 | 7.900 | 8.767 | 7.786 | 9.054 | 16.152 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 16.613 | 15.141 | 16.369 | 15.066 | 16.749 | 29.936 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.459 | 16.087 | 16.469 | 16.211 | 16.502 | 23.266 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.416 | 7.592 | 8.579 | 7.909 | 8.910 | 14.786 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.322 | 0.667 | 1.401 | 0.679 | 0.664 | 2.615 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.243 | 0.618 | 1.278 | 0.638 | 0.635 | 1.003 | — |
| Production cold | linux-6.12 | default | 1 | 567.079 | 600.282 | 581.268 | 588.115 | 570.674 | 705.210 | — |
| Production cold | linux-6.12 | all | 1 | 592.020 | 607.264 | 617.511 | 580.105 | 607.874 | 617.694 | 621.143 |
| Production cold | linux-6.12 | extension | 1 | 516.355 | 511.114 | 533.000 | 524.377 | 526.765 | 549.469 | 569.494 |
| Production cold | linux-6.12 | regex | 1 | 571.472 | 561.950 | 548.644 | 539.807 | 564.803 | 597.935 | — |
| Production cold | linux-6.12 | metadata | 1 | 690.812 | 678.995 | 689.929 | 717.771 | 681.870 | 823.374 | 714.339 |
| Production cold | linux-6.12 | sorted | 1 | 537.494 | 526.095 | 536.061 | 525.925 | 534.894 | 569.636 | 548.248 |
| Production cold | linux-6.12 | traversal-only | 1 | 563.188 | 556.363 | 542.529 | 528.368 | 537.344 | 589.064 | 581.543 |
| Production cold | linux-6.12 | first | 1 | 19.486 | 9.451 | 19.443 | 9.857 | 8.985 | 14.420 | — |
| Production cold | linux-6.12 | startup | 1 | 15.479 | 8.492 | 15.355 | 8.376 | 8.464 | 13.098 | — |
| Production cold | linux-6.12 | default | 8 | 100.951 | 89.134 | 102.050 | 90.398 | 91.579 | 117.505 | — |
| Production cold | linux-6.12 | all | 8 | 101.414 | 89.319 | 98.949 | 89.225 | 89.116 | 105.238 | — |
| Production cold | linux-6.12 | extension | 8 | 98.555 | 88.470 | 98.594 | 88.946 | 87.527 | 104.223 | — |
| Production cold | linux-6.12 | regex | 8 | 98.927 | 88.584 | 99.682 | 87.538 | 88.157 | 104.966 | — |
| Production cold | linux-6.12 | metadata | 8 | 162.822 | 151.732 | 166.050 | 153.178 | 156.348 | 197.297 | — |
| Production cold | linux-6.12 | sorted | 8 | 122.409 | 113.336 | 124.796 | 118.051 | 117.747 | 134.008 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 99.411 | 89.398 | 100.056 | 89.262 | 88.943 | 102.777 | — |
| Production cold | linux-6.12 | first | 8 | 19.688 | 9.612 | 20.700 | 9.766 | 8.953 | 16.374 | — |
| Production cold | linux-6.12 | startup | 8 | 15.390 | 8.269 | 15.379 | 8.196 | 8.392 | 12.626 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 449.435 | 434.734 | 449.368 | 449.353 | 434.993 | 470.823 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 442.314 | 429.213 | 458.380 | 446.790 | 457.748 | 475.063 | 478.940 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 478.235 | 451.944 | 464.378 | 448.848 | 467.483 | 474.622 | 508.956 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 431.348 | 419.826 | 455.280 | 513.566 | 446.045 | 447.912 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 522.107 | 504.692 | 473.543 | 469.088 | 468.925 | 549.719 | 485.745 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 446.267 | 435.735 | 435.241 | 435.955 | 429.476 | 453.064 | 441.121 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 419.537 | 411.530 | 424.427 | 419.564 | 414.754 | 441.119 | 443.967 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 19.315 | 9.350 | 19.440 | 9.574 | 8.902 | 14.689 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 15.278 | 7.813 | 15.544 | 8.074 | 8.276 | 12.745 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 92.817 | 81.715 | 92.439 | 81.368 | 79.581 | 94.950 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 84.336 | 73.942 | 83.676 | 74.421 | 74.474 | 84.598 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 84.679 | 75.725 | 85.779 | 74.205 | 74.909 | 84.880 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 87.530 | 76.132 | 87.909 | 76.166 | 77.158 | 85.850 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 101.147 | 90.942 | 99.730 | 89.711 | 91.023 | 113.904 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 96.787 | 89.942 | 98.256 | 90.327 | 89.251 | 100.179 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 82.641 | 73.484 | 82.699 | 73.313 | 73.714 | 82.472 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 18.524 | 9.604 | 18.608 | 9.338 | 8.703 | 15.335 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 15.295 | 7.979 | 15.394 | 8.025 | 8.218 | 12.507 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 12.116 | 11.133 | 12.135 | 11.144 | 12.750 | 25.086 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.747 | 10.863 | 11.892 | 10.719 | 12.017 | 24.398 | 21.592 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.607 | 10.777 | 11.680 | 10.686 | 11.888 | 24.965 | 24.179 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.251 | 10.369 | 11.348 | 10.332 | 11.687 | 18.010 | 22.831 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.432 | 6.579 | 7.491 | 6.757 | 9.498 | 13.272 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.118 | 6.427 | 7.327 | 6.373 | 8.940 | 12.570 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.391 | 6.386 | 7.449 | 6.479 | 8.976 | 13.333 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.705 | 5.927 | 6.713 | 5.859 | 8.679 | 11.109 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 408.520 | 394.149 | 408.504 | 399.433 | 399.334 | 421.200 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 408.676 | 404.021 | 408.014 | 397.068 | 399.482 | 414.451 | 419.569 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 428.855 | 417.727 | 427.734 | 414.774 | 415.452 | 435.657 | 439.795 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 431.949 | 428.972 | 441.179 | 430.174 | 437.446 | 447.484 | 452.977 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 79.745 | 68.649 | 79.963 | 69.087 | 73.873 | 83.083 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 75.125 | 63.969 | 74.241 | 64.994 | 68.457 | 77.763 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 77.615 | 64.085 | 73.577 | 63.270 | 70.205 | 76.601 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 73.187 | 62.896 | 73.046 | 63.071 | 66.449 | 73.730 | — |
