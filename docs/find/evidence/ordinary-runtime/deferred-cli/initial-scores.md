| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 26/36 | 33/36 | 6/36 | 34/36 |
| Synthetic cold | 8/36 | 12/36 | 2/36 | 10/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 31/36 | 35/36 | 26/36 | 35/36 |
| Production cold | 14/36 | 20/36 | 4/36 | 23/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 6/8 | 1/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.195 | 1.110 | 1.695 | 1.052 | 1.042 | 3.536 | — |
| Synthetic warm | kujo-source | all | 1 | 0.859 | 0.810 | 1.421 | 0.804 | 0.860 | 1.872 | 0.938 |
| Synthetic warm | kujo-source | extension | 1 | 0.808 | 0.828 | 1.402 | 0.797 | 0.844 | 2.088 | 0.976 |
| Synthetic warm | kujo-source | regex | 1 | 0.800 | 0.780 | 1.326 | 0.727 | 0.812 | 1.859 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.938 | 0.870 | 1.471 | 0.856 | 0.932 | 2.282 | 0.999 |
| Synthetic warm | kujo-source | sorted | 1 | 2.006 | 1.961 | 2.607 | 1.936 | 2.010 | 3.156 | 1.962 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.794 | 0.785 | 1.431 | 0.761 | 0.926 | 1.735 | 0.913 |
| Synthetic warm | kujo-source | first | 1 | 0.761 | 0.692 | 1.374 | 0.701 | 0.727 | 1.538 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.647 | 0.657 | 1.230 | 0.635 | 0.651 | 1.061 | — |
| Synthetic warm | kujo-source | default | 8 | 1.554 | 1.472 | 2.188 | 1.484 | 1.483 | 5.802 | — |
| Synthetic warm | kujo-source | all | 8 | 1.278 | 1.250 | 1.925 | 1.237 | 1.332 | 3.474 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.291 | 1.168 | 1.951 | 1.213 | 1.324 | 3.643 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.281 | 1.201 | 1.911 | 1.196 | 1.270 | 3.435 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.329 | 1.229 | 2.040 | 1.237 | 1.317 | 4.031 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.420 | 2.405 | 3.101 | 2.314 | 2.412 | 4.551 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.244 | 1.154 | 1.791 | 1.201 | 1.246 | 3.266 | — |
| Synthetic warm | kujo-source | first | 8 | 0.727 | 0.674 | 1.283 | 0.655 | 0.754 | 2.692 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.699 | 0.636 | 1.166 | 0.634 | 0.681 | 1.066 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.643 | 2.603 | 3.328 | 2.601 | 2.842 | 8.043 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.085 | 8.070 | 8.654 | 7.856 | 8.907 | 19.269 | 11.386 |
| Synthetic warm | generated-30000 | extension | 1 | 7.588 | 7.488 | 8.326 | 7.485 | 8.132 | 17.495 | 17.087 |
| Synthetic warm | generated-30000 | regex | 1 | 7.620 | 7.460 | 8.332 | 7.395 | 8.979 | 18.122 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 39.051 | 38.663 | 38.703 | 38.011 | 40.229 | 63.512 | 40.926 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.791 | 14.564 | 15.321 | 14.424 | 15.614 | 24.579 | 16.341 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.056 | 6.977 | 7.789 | 6.891 | 8.279 | 14.515 | 14.358 |
| Synthetic warm | generated-30000 | first | 1 | 0.710 | 0.675 | 1.361 | 0.659 | 0.721 | 1.649 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.671 | 0.647 | 1.232 | 0.610 | 0.670 | 1.105 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.155 | 2.269 | 3.041 | 2.156 | 2.362 | 7.402 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.831 | 4.711 | 5.504 | 4.701 | 5.122 | 11.788 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.518 | 4.345 | 5.061 | 4.341 | 4.866 | 10.520 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.230 | 4.336 | 5.249 | 4.426 | 5.146 | 11.847 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 11.555 | 11.618 | 12.222 | 11.337 | 12.826 | 23.352 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.431 | 11.723 | 11.984 | 11.034 | 11.630 | 16.843 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.028 | 3.951 | 4.819 | 3.852 | 4.563 | 9.563 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.729 | 0.696 | 1.341 | 0.665 | 0.701 | 3.561 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.644 | 0.610 | 1.223 | 0.627 | 0.672 | 1.079 | — |
| Synthetic cold | kujo-source | default | 1 | 14.709 | 12.475 | 20.471 | 12.918 | 11.621 | 19.477 | — |
| Synthetic cold | kujo-source | all | 1 | 10.940 | 9.048 | 15.881 | 9.243 | 8.759 | 13.787 | 14.810 |
| Synthetic cold | kujo-source | extension | 1 | 11.407 | 10.151 | 17.634 | 10.486 | 10.194 | 16.298 | 19.668 |
| Synthetic cold | kujo-source | regex | 1 | 12.329 | 10.723 | 18.301 | 10.945 | 10.191 | 16.599 | — |
| Synthetic cold | kujo-source | metadata | 1 | 11.687 | 10.519 | 17.560 | 10.593 | 10.006 | 16.685 | 19.255 |
| Synthetic cold | kujo-source | sorted | 1 | 33.175 | 33.351 | 33.210 | 32.486 | 33.669 | 33.881 | 32.945 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.860 | 10.412 | 17.755 | 10.565 | 9.721 | 15.449 | 19.833 |
| Synthetic cold | kujo-source | first | 1 | 10.572 | 8.755 | 15.349 | 8.781 | 8.322 | 14.977 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.892 | 7.545 | 11.904 | 7.377 | 8.025 | 12.755 | — |
| Synthetic cold | kujo-source | default | 8 | 15.603 | 14.155 | 22.914 | 14.459 | 12.504 | 22.854 | — |
| Synthetic cold | kujo-source | all | 8 | 11.714 | 9.494 | 17.486 | 9.697 | 9.491 | 17.686 | — |
| Synthetic cold | kujo-source | extension | 8 | 11.271 | 9.688 | 17.474 | 9.757 | 9.141 | 17.107 | — |
| Synthetic cold | kujo-source | regex | 8 | 11.676 | 10.396 | 19.658 | 10.635 | 9.553 | 19.219 | — |
| Synthetic cold | kujo-source | metadata | 8 | 12.167 | 9.716 | 17.716 | 9.760 | 9.678 | 18.500 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.618 | 33.889 | 33.613 | 34.210 | 33.546 | 33.717 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 11.132 | 9.690 | 18.010 | 9.723 | 9.196 | 16.834 | — |
| Synthetic cold | kujo-source | first | 8 | 10.233 | 8.763 | 15.468 | 8.933 | 8.426 | 14.951 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.731 | 7.369 | 11.410 | 7.878 | 7.816 | 12.142 | — |
| Synthetic cold | generated-30000 | default | 1 | 44.618 | 32.154 | 44.051 | 33.273 | 31.517 | 43.524 | — |
| Synthetic cold | generated-30000 | all | 1 | 56.514 | 58.506 | 62.062 | 67.849 | 54.745 | 81.123 | 66.583 |
| Synthetic cold | generated-30000 | extension | 1 | 58.773 | 57.082 | 66.861 | 54.666 | 62.175 | 71.073 | 84.297 |
| Synthetic cold | generated-30000 | regex | 1 | 67.795 | 71.657 | 74.263 | 68.991 | 66.376 | 84.888 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 143.489 | 141.811 | 151.707 | 145.889 | 143.288 | 182.393 | 152.572 |
| Synthetic cold | generated-30000 | sorted | 1 | 82.758 | 82.515 | 81.767 | 80.401 | 82.249 | 101.970 | 84.816 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 61.393 | 59.127 | 64.727 | 55.767 | 63.464 | 77.915 | 78.764 |
| Synthetic cold | generated-30000 | first | 1 | 10.169 | 9.382 | 16.065 | 8.830 | 8.518 | 15.572 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.862 | 7.039 | 11.656 | 7.662 | 8.014 | 12.597 | — |
| Synthetic cold | generated-30000 | default | 8 | 20.011 | 18.209 | 27.270 | 19.831 | 17.745 | 29.621 | — |
| Synthetic cold | generated-30000 | all | 8 | 19.681 | 18.667 | 26.625 | 19.066 | 19.069 | 29.009 | — |
| Synthetic cold | generated-30000 | extension | 8 | 19.445 | 18.243 | 26.325 | 18.415 | 17.308 | 28.768 | — |
| Synthetic cold | generated-30000 | regex | 8 | 20.543 | 19.775 | 27.449 | 19.479 | 18.459 | 30.521 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 48.144 | 46.975 | 54.371 | 46.726 | 47.536 | 64.725 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.144 | 41.843 | 43.285 | 41.452 | 42.355 | 48.853 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 20.165 | 18.421 | 26.118 | 18.647 | 17.515 | 27.856 | — |
| Synthetic cold | generated-30000 | first | 8 | 10.029 | 8.531 | 15.113 | 8.634 | 8.089 | 15.008 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.465 | 7.285 | 11.318 | 7.095 | 7.665 | 12.029 | — |
| Million entries warm | generated-1000000 | default | 1 | 54.600 | 54.258 | 54.996 | 54.387 | 61.186 | 174.979 | — |
| Million entries warm | generated-1000000 | all | 1 | 242.571 | 243.151 | 242.316 | 241.203 | 270.698 | 538.907 | 340.948 |
| Million entries warm | generated-1000000 | extension | 1 | 228.183 | 228.146 | 228.267 | 227.304 | 244.100 | 488.928 | 530.138 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 215.757 | 215.223 | 217.274 | 214.552 | 246.668 | 403.732 | 440.081 |
| Million entries warm | generated-1000000 | default | 8 | 25.986 | 25.647 | 25.543 | 26.243 | 28.279 | 83.131 | — |
| Million entries warm | generated-1000000 | all | 8 | 222.816 | 186.146 | 108.278 | 104.516 | 121.477 | 208.809 | — |
| Million entries warm | generated-1000000 | extension | 8 | 95.321 | 95.314 | 95.701 | 93.771 | 104.862 | 191.542 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 92.613 | 89.184 | 89.505 | 88.628 | 103.101 | 160.835 | — |
| Production warm | linux-6.12 | default | 1 | 38.908 | 39.453 | 40.187 | 39.490 | 41.868 | 85.586 | — |
| Production warm | linux-6.12 | all | 1 | 34.604 | 34.856 | 35.740 | 34.873 | 38.787 | 78.443 | 55.289 |
| Production warm | linux-6.12 | extension | 1 | 33.377 | 33.404 | 33.451 | 32.296 | 34.336 | 57.666 | 70.872 |
| Production warm | linux-6.12 | regex | 1 | 29.683 | 29.955 | 31.298 | 30.461 | 36.156 | 57.633 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.022 | 117.009 | 119.266 | 118.741 | 123.562 | 225.669 | 138.357 |
| Production warm | linux-6.12 | sorted | 1 | 51.246 | 51.529 | 52.103 | 52.246 | 55.158 | 93.318 | 69.250 |
| Production warm | linux-6.12 | traversal-only | 1 | 30.582 | 30.591 | 31.379 | 30.604 | 34.995 | 54.463 | 62.263 |
| Production warm | linux-6.12 | first | 1 | 0.689 | 0.662 | 1.206 | 0.667 | 0.681 | 1.454 | — |
| Production warm | linux-6.12 | startup | 1 | 0.639 | 0.624 | 1.079 | 0.601 | 0.632 | 1.000 | — |
| Production warm | linux-6.12 | default | 8 | 14.922 | 14.952 | 15.411 | 14.865 | 16.679 | 33.659 | — |
| Production warm | linux-6.12 | all | 8 | 13.634 | 13.863 | 14.371 | 13.706 | 15.866 | 28.510 | — |
| Production warm | linux-6.12 | extension | 8 | 11.998 | 12.063 | 12.765 | 12.040 | 13.774 | 26.331 | — |
| Production warm | linux-6.12 | regex | 8 | 11.947 | 12.136 | 12.996 | 12.106 | 14.937 | 27.534 | — |
| Production warm | linux-6.12 | metadata | 8 | 34.123 | 34.432 | 34.119 | 33.424 | 37.581 | 68.885 | — |
| Production warm | linux-6.12 | sorted | 8 | 29.380 | 29.389 | 30.362 | 29.757 | 31.991 | 42.395 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.880 | 11.901 | 12.639 | 11.971 | 14.193 | 24.064 | — |
| Production warm | linux-6.12 | first | 8 | 0.668 | 0.668 | 1.162 | 0.653 | 0.667 | 2.662 | — |
| Production warm | linux-6.12 | startup | 8 | 0.638 | 0.620 | 1.080 | 0.636 | 0.649 | 0.995 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 33.586 | 29.456 | 33.938 | 33.666 | 35.419 | 62.196 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.071 | 17.797 | 18.800 | 17.897 | 18.979 | 36.883 | 31.750 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.338 | 17.141 | 18.141 | 17.232 | 18.050 | 28.808 | 38.698 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.841 | 16.707 | 17.412 | 16.796 | 18.489 | 28.996 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 42.490 | 42.677 | 43.459 | 42.751 | 44.812 | 87.832 | 56.034 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 24.037 | 23.931 | 24.339 | 23.666 | 24.913 | 46.615 | 36.343 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.750 | 16.602 | 17.664 | 16.761 | 18.051 | 27.502 | 35.561 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.657 | 0.623 | 1.197 | 0.651 | 0.660 | 1.442 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.622 | 0.631 | 1.078 | 0.599 | 0.638 | 1.009 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.863 | 12.999 | 13.562 | 12.785 | 13.064 | 25.802 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.535 | 8.557 | 9.305 | 8.432 | 9.507 | 16.811 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.835 | 7.771 | 8.498 | 7.789 | 8.709 | 15.496 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.825 | 7.759 | 8.523 | 7.737 | 8.827 | 15.575 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 14.101 | 13.707 | 14.172 | 13.718 | 14.791 | 28.378 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.582 | 14.518 | 15.406 | 14.474 | 15.974 | 20.872 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.776 | 7.604 | 8.426 | 7.648 | 8.853 | 14.642 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.668 | 0.653 | 1.180 | 0.671 | 0.661 | 2.612 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.653 | 0.627 | 1.130 | 0.627 | 0.636 | 1.021 | — |
| Production cold | linux-6.12 | default | 1 | 505.007 | 500.054 | 499.109 | 493.136 | 487.342 | 587.471 | — |
| Production cold | linux-6.12 | all | 1 | 502.620 | 525.158 | 529.018 | 516.053 | 540.950 | 584.472 | 548.123 |
| Production cold | linux-6.12 | extension | 1 | 495.546 | 513.831 | 499.064 | 495.063 | 491.038 | 545.370 | 553.035 |
| Production cold | linux-6.12 | regex | 1 | 521.053 | 498.421 | 491.647 | 494.265 | 501.767 | 542.852 | — |
| Production cold | linux-6.12 | metadata | 1 | 674.677 | 677.923 | 682.992 | 671.792 | 706.533 | 838.481 | 704.509 |
| Production cold | linux-6.12 | sorted | 1 | 524.598 | 524.703 | 544.301 | 531.894 | 539.543 | 560.373 | 546.082 |
| Production cold | linux-6.12 | traversal-only | 1 | 510.274 | 509.025 | 506.072 | 497.365 | 501.637 | 531.317 | 548.265 |
| Production cold | linux-6.12 | first | 1 | 10.029 | 8.535 | 15.052 | 8.644 | 8.175 | 13.635 | — |
| Production cold | linux-6.12 | startup | 1 | 7.543 | 7.018 | 11.093 | 7.198 | 7.555 | 12.406 | — |
| Production cold | linux-6.12 | default | 8 | 87.799 | 87.781 | 94.717 | 87.199 | 88.115 | 114.394 | — |
| Production cold | linux-6.12 | all | 8 | 86.630 | 87.264 | 92.840 | 85.445 | 85.537 | 102.778 | — |
| Production cold | linux-6.12 | extension | 8 | 85.068 | 84.102 | 91.462 | 83.928 | 83.618 | 99.433 | — |
| Production cold | linux-6.12 | regex | 8 | 86.297 | 84.613 | 92.819 | 84.591 | 84.095 | 99.597 | — |
| Production cold | linux-6.12 | metadata | 8 | 144.454 | 142.376 | 150.118 | 142.728 | 146.426 | 188.317 | — |
| Production cold | linux-6.12 | sorted | 8 | 109.323 | 108.398 | 115.108 | 108.432 | 109.573 | 126.033 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 86.725 | 85.055 | 96.795 | 87.585 | 87.728 | 100.703 | — |
| Production cold | linux-6.12 | first | 8 | 10.274 | 9.043 | 15.554 | 8.783 | 8.524 | 15.207 | — |
| Production cold | linux-6.12 | startup | 8 | 8.033 | 7.415 | 11.962 | 7.663 | 8.260 | 12.606 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 489.929 | 503.974 | 511.683 | 485.723 | 497.568 | 534.750 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 452.861 | 453.293 | 459.505 | 463.792 | 443.890 | 480.343 | 477.114 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 452.270 | 441.233 | 445.325 | 438.200 | 452.224 | 464.819 | 489.246 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 452.249 | 477.433 | 456.823 | 440.295 | 450.256 | 463.803 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 508.330 | 495.098 | 526.293 | 528.249 | 517.890 | 552.906 | 545.852 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 467.695 | 473.713 | 477.325 | 470.740 | 467.365 | 490.834 | 494.022 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 457.810 | 461.695 | 475.834 | 459.467 | 457.129 | 487.842 | 487.438 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 9.799 | 8.658 | 15.170 | 8.628 | 8.284 | 13.833 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.695 | 7.190 | 11.054 | 7.326 | 7.892 | 12.127 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 83.822 | 81.517 | 90.636 | 81.909 | 79.875 | 96.021 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 75.991 | 73.876 | 81.576 | 73.714 | 74.576 | 85.146 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 75.097 | 74.023 | 81.009 | 73.828 | 74.523 | 85.088 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 75.318 | 74.389 | 81.899 | 74.154 | 74.580 | 85.107 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 88.499 | 86.787 | 95.180 | 88.372 | 89.296 | 110.031 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 92.218 | 90.789 | 98.905 | 90.951 | 91.814 | 103.568 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 77.761 | 75.909 | 83.730 | 76.883 | 77.344 | 86.031 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 10.041 | 8.792 | 15.244 | 8.995 | 8.465 | 14.878 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.642 | 7.207 | 11.192 | 7.215 | 7.669 | 12.340 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.023 | 10.941 | 11.628 | 10.912 | 12.609 | 25.035 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.664 | 10.552 | 11.215 | 10.566 | 11.687 | 23.519 | 20.866 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.797 | 10.705 | 11.415 | 10.731 | 11.829 | 24.631 | 23.916 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.386 | 10.268 | 10.969 | 10.315 | 11.651 | 17.515 | 22.500 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.627 | 6.706 | 7.437 | 6.656 | 9.424 | 13.346 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.475 | 6.444 | 6.999 | 6.530 | 8.930 | 12.477 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.463 | 6.444 | 7.188 | 6.410 | 9.135 | 12.914 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.999 | 5.984 | 6.523 | 5.984 | 8.806 | 11.629 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 396.481 | 403.437 | 409.781 | 401.517 | 423.015 | 420.389 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 408.712 | 406.673 | 410.734 | 394.311 | 402.626 | 420.460 | 426.772 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 415.350 | 399.929 | 412.129 | 409.035 | 407.087 | 425.363 | 439.939 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 397.809 | 401.320 | 400.973 | 395.443 | 400.450 | 417.918 | 429.334 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 64.720 | 63.192 | 70.832 | 63.053 | 68.568 | 79.306 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 64.538 | 63.275 | 71.897 | 63.522 | 67.071 | 74.982 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 66.063 | 64.794 | 73.153 | 64.876 | 69.313 | 78.761 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 67.381 | 66.184 | 74.729 | 68.207 | 71.962 | 81.050 | — |
