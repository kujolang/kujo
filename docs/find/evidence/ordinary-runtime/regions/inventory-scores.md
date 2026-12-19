| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 34/36 | 32/36 | 35/36 |
| Synthetic cold | 29/36 | 32/36 | 28/36 | 33/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 33/36 | 33/36 | 34/36 | 33/36 |
| Production cold | 27/36 | 31/36 | 25/36 | 31/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 6/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.969 | 0.949 | 0.981 | 0.936 | 0.972 | 3.241 | — |
| Synthetic warm | kujo-source | all | 1 | 0.728 | 0.694 | 0.734 | 0.698 | 0.775 | 1.744 | 0.871 |
| Synthetic warm | kujo-source | extension | 1 | 0.760 | 0.717 | 0.726 | 0.725 | 0.787 | 1.897 | 0.905 |
| Synthetic warm | kujo-source | regex | 1 | 0.690 | 0.655 | 0.717 | 0.664 | 0.815 | 1.754 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.822 | 0.791 | 0.815 | 0.807 | 0.885 | 2.165 | 0.965 |
| Synthetic warm | kujo-source | sorted | 1 | 1.913 | 1.897 | 1.900 | 1.893 | 1.893 | 2.832 | 1.904 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.730 | 0.690 | 0.675 | 0.660 | 0.836 | 1.651 | 0.837 |
| Synthetic warm | kujo-source | first | 1 | 0.640 | 0.607 | 0.640 | 0.599 | 0.672 | 1.472 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.617 | 0.594 | 0.616 | 0.573 | 0.642 | 0.975 | — |
| Synthetic warm | kujo-source | default | 8 | 0.970 | 0.942 | 0.978 | 0.923 | 1.280 | 5.386 | — |
| Synthetic warm | kujo-source | all | 8 | 0.745 | 0.722 | 0.772 | 0.727 | 1.139 | 4.216 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.749 | 0.727 | 0.745 | 0.722 | 1.178 | 4.218 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.718 | 0.702 | 0.714 | 0.680 | 1.129 | 3.089 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.806 | 0.792 | 0.847 | 0.808 | 1.206 | 4.360 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.859 | 1.864 | 1.897 | 1.869 | 2.253 | 5.159 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.713 | 0.707 | 0.716 | 0.666 | 1.195 | 2.939 | — |
| Synthetic warm | kujo-source | first | 8 | 0.648 | 0.629 | 0.618 | 0.591 | 0.659 | 2.646 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.585 | 0.598 | 0.597 | 0.575 | 0.595 | 0.962 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.398 | 2.422 | 2.417 | 2.389 | 2.648 | 7.438 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.518 | 7.564 | 7.576 | 7.517 | 8.302 | 18.081 | 10.727 |
| Synthetic warm | generated-30000 | extension | 1 | 7.114 | 7.072 | 7.102 | 7.077 | 7.674 | 16.542 | 16.633 |
| Synthetic warm | generated-30000 | regex | 1 | 7.150 | 7.145 | 7.127 | 7.154 | 8.479 | 17.064 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 20.487 | 20.368 | 20.550 | 20.593 | 22.272 | 48.934 | 23.082 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.523 | 13.658 | 13.453 | 13.645 | 14.444 | 22.323 | 15.707 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.833 | 6.852 | 6.773 | 6.785 | 7.867 | 13.689 | 14.079 |
| Synthetic warm | generated-30000 | first | 1 | 0.621 | 0.589 | 0.628 | 0.589 | 0.643 | 1.465 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.608 | 0.590 | 0.634 | 0.595 | 0.624 | 0.967 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.115 | 1.954 | 2.018 | 2.009 | 2.209 | 6.815 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.229 | 4.287 | 4.245 | 4.233 | 4.709 | 9.904 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.981 | 3.890 | 4.113 | 3.959 | 4.477 | 9.846 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.043 | 4.136 | 4.032 | 4.042 | 4.937 | 10.606 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.500 | 8.348 | 8.412 | 8.241 | 9.424 | 20.311 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.593 | 10.371 | 10.791 | 10.368 | 11.139 | 16.166 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.736 | 3.797 | 3.677 | 3.701 | 4.293 | 8.254 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.641 | 0.607 | 0.612 | 0.611 | 0.648 | 2.569 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.609 | 0.587 | 0.598 | 0.574 | 0.617 | 0.985 | — |
| Synthetic cold | kujo-source | default | 1 | 9.208 | 8.654 | 9.483 | 9.283 | 9.818 | 16.785 | — |
| Synthetic cold | kujo-source | all | 1 | 8.454 | 7.679 | 8.720 | 8.081 | 9.261 | 14.728 | 16.366 |
| Synthetic cold | kujo-source | extension | 1 | 8.621 | 8.062 | 8.981 | 8.299 | 8.929 | 16.071 | 18.215 |
| Synthetic cold | kujo-source | regex | 1 | 8.800 | 8.134 | 8.723 | 8.384 | 9.164 | 15.796 | — |
| Synthetic cold | kujo-source | metadata | 1 | 8.946 | 8.344 | 9.087 | 8.690 | 10.005 | 16.192 | 17.538 |
| Synthetic cold | kujo-source | sorted | 1 | 31.923 | 32.185 | 32.485 | 32.284 | 32.023 | 32.336 | 31.252 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.191 | 8.254 | 9.004 | 8.641 | 9.191 | 15.122 | 18.209 |
| Synthetic cold | kujo-source | first | 1 | 7.429 | 6.704 | 7.645 | 6.824 | 8.172 | 13.267 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.749 | 6.323 | 6.703 | 6.407 | 7.739 | 11.671 | — |
| Synthetic cold | kujo-source | default | 8 | 12.441 | 11.481 | 12.855 | 12.037 | 11.898 | 21.800 | — |
| Synthetic cold | kujo-source | all | 8 | 8.435 | 8.142 | 8.660 | 8.164 | 9.134 | 15.724 | — |
| Synthetic cold | kujo-source | extension | 8 | 9.182 | 7.919 | 8.822 | 8.465 | 9.247 | 16.980 | — |
| Synthetic cold | kujo-source | regex | 8 | 9.022 | 8.493 | 9.145 | 8.223 | 9.503 | 16.836 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.234 | 9.223 | 10.132 | 8.925 | 9.799 | 18.282 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.747 | 33.070 | 32.439 | 32.670 | 33.147 | 32.314 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.041 | 8.906 | 9.838 | 9.674 | 9.588 | 16.914 | — |
| Synthetic cold | kujo-source | first | 8 | 8.156 | 7.187 | 8.182 | 7.235 | 8.544 | 15.619 | — |
| Synthetic cold | kujo-source | startup | 8 | 7.296 | 6.626 | 6.978 | 6.495 | 8.056 | 13.517 | — |
| Synthetic cold | generated-30000 | default | 1 | 35.830 | 34.726 | 34.386 | 33.905 | 36.832 | 47.430 | — |
| Synthetic cold | generated-30000 | all | 1 | 67.167 | 63.924 | 67.278 | 65.414 | 69.546 | 82.457 | 80.585 |
| Synthetic cold | generated-30000 | extension | 1 | 62.706 | 64.678 | 63.206 | 62.801 | 63.370 | 78.612 | 85.383 |
| Synthetic cold | generated-30000 | regex | 1 | 60.395 | 59.943 | 61.411 | 61.143 | 62.572 | 77.854 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 125.500 | 124.696 | 126.196 | 124.960 | 128.593 | 161.758 | 138.500 |
| Synthetic cold | generated-30000 | sorted | 1 | 87.896 | 84.569 | 85.864 | 83.201 | 83.908 | 96.767 | 82.632 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 61.314 | 58.993 | 61.890 | 60.184 | 62.281 | 76.763 | 78.825 |
| Synthetic cold | generated-30000 | first | 1 | 7.279 | 6.558 | 7.352 | 6.748 | 8.092 | 14.281 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.641 | 6.372 | 6.593 | 5.991 | 7.515 | 11.520 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.347 | 17.947 | 18.570 | 17.633 | 17.690 | 28.561 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.654 | 17.158 | 17.951 | 17.075 | 18.243 | 28.548 | — |
| Synthetic cold | generated-30000 | extension | 8 | 17.909 | 17.265 | 17.905 | 17.046 | 17.936 | 29.114 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.364 | 17.402 | 18.015 | 16.820 | 18.189 | 30.172 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.078 | 42.332 | 43.236 | 42.237 | 43.865 | 61.874 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.246 | 40.743 | 40.465 | 40.316 | 41.949 | 46.980 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 18.348 | 17.198 | 18.276 | 17.244 | 17.533 | 27.542 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.441 | 6.678 | 7.394 | 6.729 | 8.217 | 14.588 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.698 | 6.481 | 6.838 | 6.177 | 7.625 | 11.833 | — |
| Million entries warm | generated-1000000 | default | 1 | 50.066 | 50.397 | 50.905 | 50.818 | 57.012 | 173.076 | — |
| Million entries warm | generated-1000000 | all | 1 | 234.679 | 232.862 | 234.497 | 236.359 | 264.567 | 523.627 | 335.174 |
| Million entries warm | generated-1000000 | extension | 1 | 225.023 | 223.971 | 223.428 | 223.002 | 242.303 | 485.640 | 528.863 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 213.169 | 212.091 | 214.240 | 215.040 | 244.371 | 396.518 | 440.722 |
| Million entries warm | generated-1000000 | default | 8 | 22.766 | 23.074 | 22.939 | 23.220 | 26.490 | 78.474 | — |
| Million entries warm | generated-1000000 | all | 8 | 223.364 | 223.158 | 223.554 | 223.483 | 223.967 | 221.652 | — |
| Million entries warm | generated-1000000 | extension | 8 | 93.271 | 92.640 | 92.172 | 92.505 | 103.311 | 190.048 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 85.523 | 86.453 | 86.976 | 87.217 | 102.426 | 160.395 | — |
| Production warm | linux-6.12 | default | 1 | 38.156 | 38.095 | 38.175 | 37.169 | 39.104 | 82.368 | — |
| Production warm | linux-6.12 | all | 1 | 33.703 | 33.845 | 32.869 | 33.438 | 37.693 | 76.058 | 53.610 |
| Production warm | linux-6.12 | extension | 1 | 28.855 | 28.937 | 29.577 | 29.387 | 30.980 | 54.222 | 67.129 |
| Production warm | linux-6.12 | regex | 1 | 31.808 | 32.048 | 34.529 | 33.632 | 39.665 | 60.194 | — |
| Production warm | linux-6.12 | metadata | 1 | 115.961 | 116.285 | 117.369 | 117.142 | 124.047 | 225.881 | 138.154 |
| Production warm | linux-6.12 | sorted | 1 | 51.749 | 51.222 | 51.227 | 51.400 | 54.572 | 95.223 | 69.060 |
| Production warm | linux-6.12 | traversal-only | 1 | 33.541 | 32.029 | 31.597 | 31.911 | 36.736 | 58.430 | 64.777 |
| Production warm | linux-6.12 | first | 1 | 0.623 | 0.628 | 0.632 | 0.607 | 0.656 | 1.466 | — |
| Production warm | linux-6.12 | startup | 1 | 0.599 | 0.587 | 0.611 | 0.604 | 0.638 | 0.998 | — |
| Production warm | linux-6.12 | default | 8 | 15.519 | 15.134 | 14.897 | 15.315 | 17.279 | 35.095 | — |
| Production warm | linux-6.12 | all | 8 | 14.115 | 13.553 | 13.853 | 13.926 | 16.022 | 28.417 | — |
| Production warm | linux-6.12 | extension | 8 | 11.785 | 11.868 | 11.821 | 11.795 | 13.997 | 25.424 | — |
| Production warm | linux-6.12 | regex | 8 | 11.822 | 11.846 | 11.822 | 12.117 | 14.531 | 27.232 | — |
| Production warm | linux-6.12 | metadata | 8 | 32.919 | 33.571 | 32.903 | 33.033 | 37.503 | 69.637 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.132 | 30.877 | 30.740 | 30.295 | 33.202 | 43.122 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.174 | 12.376 | 12.527 | 12.171 | 14.897 | 24.414 | — |
| Production warm | linux-6.12 | first | 8 | 0.646 | 0.814 | 0.744 | 0.813 | 0.837 | 2.743 | — |
| Production warm | linux-6.12 | startup | 8 | 0.608 | 0.751 | 0.698 | 0.671 | 0.659 | 1.213 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 37.534 | 37.775 | 34.334 | 35.717 | 35.110 | 62.210 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 22.250 | 20.474 | 19.616 | 18.710 | 21.174 | 55.727 | 33.712 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.967 | 16.963 | 16.757 | 16.814 | 17.671 | 28.742 | 38.265 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.614 | 16.668 | 16.828 | 16.680 | 18.558 | 28.706 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 39.529 | 39.542 | 36.419 | 40.787 | 38.660 | 79.213 | 52.192 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 24.812 | 24.597 | 24.675 | 24.296 | 25.777 | 46.078 | 37.103 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.571 | 16.495 | 16.489 | 16.524 | 17.947 | 27.098 | 35.119 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.633 | 0.611 | 0.631 | 0.588 | 0.642 | 1.408 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.603 | 0.583 | 0.618 | 0.600 | 0.614 | 0.979 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.258 | 12.346 | 12.303 | 12.445 | 12.699 | 25.137 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.162 | 8.243 | 8.435 | 8.169 | 9.142 | 15.788 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.440 | 7.496 | 7.500 | 7.436 | 8.690 | 15.075 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.569 | 7.443 | 7.512 | 7.795 | 8.654 | 15.633 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.620 | 12.799 | 12.511 | 12.438 | 13.757 | 27.811 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.409 | 14.051 | 13.949 | 14.094 | 15.137 | 20.555 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.503 | 7.542 | 7.544 | 7.533 | 8.649 | 13.850 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.599 | 0.594 | 0.618 | 0.576 | 0.659 | 1.724 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.591 | 0.590 | 0.613 | 0.598 | 0.618 | 0.977 | — |
| Production cold | linux-6.12 | default | 1 | 491.656 | 492.021 | 493.915 | 488.538 | 500.592 | 583.205 | — |
| Production cold | linux-6.12 | all | 1 | 491.871 | 480.920 | 479.270 | 487.269 | 488.086 | 526.858 | 518.748 |
| Production cold | linux-6.12 | extension | 1 | 490.067 | 505.277 | 493.913 | 483.923 | 496.390 | 530.278 | 541.106 |
| Production cold | linux-6.12 | regex | 1 | 492.655 | 507.104 | 508.145 | 506.261 | 529.435 | 536.974 | — |
| Production cold | linux-6.12 | metadata | 1 | 662.921 | 657.953 | 667.720 | 652.537 | 663.867 | 816.995 | 688.571 |
| Production cold | linux-6.12 | sorted | 1 | 508.763 | 511.237 | 510.657 | 509.890 | 527.074 | 545.424 | 524.234 |
| Production cold | linux-6.12 | traversal-only | 1 | 473.872 | 499.166 | 486.931 | 486.341 | 487.689 | 514.297 | 537.001 |
| Production cold | linux-6.12 | first | 1 | 7.555 | 6.953 | 7.709 | 6.858 | 8.333 | 14.162 | — |
| Production cold | linux-6.12 | startup | 1 | 6.748 | 6.556 | 6.866 | 6.437 | 7.880 | 11.786 | — |
| Production cold | linux-6.12 | default | 8 | 88.453 | 88.013 | 87.232 | 87.256 | 88.708 | 114.594 | — |
| Production cold | linux-6.12 | all | 8 | 85.966 | 87.018 | 87.032 | 85.675 | 86.415 | 104.098 | — |
| Production cold | linux-6.12 | extension | 8 | 85.263 | 84.717 | 85.995 | 84.821 | 85.507 | 101.716 | — |
| Production cold | linux-6.12 | regex | 8 | 85.528 | 84.595 | 85.604 | 84.135 | 85.223 | 101.366 | — |
| Production cold | linux-6.12 | metadata | 8 | 141.166 | 140.963 | 141.216 | 140.572 | 144.004 | 188.923 | — |
| Production cold | linux-6.12 | sorted | 8 | 109.817 | 108.931 | 109.496 | 107.803 | 110.086 | 125.557 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 83.923 | 83.521 | 83.640 | 82.842 | 82.989 | 97.476 | — |
| Production cold | linux-6.12 | first | 8 | 7.822 | 7.091 | 7.785 | 6.972 | 8.466 | 15.278 | — |
| Production cold | linux-6.12 | startup | 8 | 6.912 | 6.621 | 6.848 | 6.513 | 8.238 | 12.185 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 409.953 | 398.778 | 414.330 | 414.130 | 409.745 | 442.528 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 412.497 | 395.844 | 395.784 | 389.670 | 396.278 | 414.214 | 426.291 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 407.632 | 387.579 | 412.352 | 405.641 | 393.015 | 422.306 | 485.251 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 390.482 | 393.781 | 429.433 | 427.787 | 413.147 | 450.523 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 472.034 | 450.586 | 461.600 | 453.467 | 468.790 | 516.141 | 511.965 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 447.106 | 434.353 | 453.512 | 442.133 | 443.617 | 474.812 | 465.756 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 396.982 | 421.024 | 445.249 | 433.909 | 429.220 | 444.026 | 452.892 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.040 | 7.287 | 8.111 | 7.413 | 8.764 | 14.560 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.186 | 6.856 | 7.283 | 6.789 | 8.200 | 12.079 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 78.693 | 78.103 | 77.393 | 77.176 | 76.780 | 92.252 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 70.471 | 69.358 | 69.833 | 68.822 | 75.932 | 85.069 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 69.618 | 68.013 | 68.712 | 68.914 | 71.599 | 81.313 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 69.780 | 68.949 | 69.025 | 68.161 | 70.641 | 82.252 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 81.935 | 81.424 | 81.604 | 82.254 | 84.614 | 106.869 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 83.937 | 83.044 | 84.582 | 82.687 | 86.722 | 97.324 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 69.740 | 68.787 | 69.823 | 69.046 | 71.756 | 80.752 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.754 | 7.287 | 7.899 | 7.082 | 8.624 | 15.269 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.046 | 6.670 | 7.058 | 6.661 | 8.157 | 12.004 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.031 | 10.896 | 10.954 | 10.868 | 12.565 | 24.246 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.536 | 10.420 | 10.470 | 10.408 | 11.571 | 23.061 | 20.573 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.632 | 10.523 | 10.636 | 10.534 | 11.701 | 24.158 | 23.711 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.299 | 10.149 | 10.226 | 10.123 | 11.511 | 17.306 | 22.433 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.509 | 6.625 | 6.453 | 6.445 | 9.332 | 13.429 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.292 | 6.283 | 6.242 | 6.242 | 8.779 | 12.290 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.234 | 6.310 | 6.307 | 6.397 | 8.785 | 13.290 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.883 | 5.923 | 5.866 | 5.742 | 8.548 | 10.901 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 396.723 | 399.375 | 395.957 | 394.828 | 395.396 | 420.066 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 400.077 | 395.700 | 399.380 | 393.102 | 399.032 | 411.558 | 424.714 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 392.936 | 398.885 | 392.162 | 400.203 | 400.023 | 408.961 | 432.569 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 390.720 | 392.731 | 391.391 | 399.578 | 391.567 | 405.179 | 415.093 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 63.260 | 63.530 | 62.832 | 62.853 | 69.388 | 79.034 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 62.143 | 61.196 | 62.361 | 61.524 | 66.683 | 74.329 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 63.767 | 62.715 | 63.530 | 62.694 | 68.246 | 77.838 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 64.126 | 62.909 | 64.226 | 63.958 | 68.067 | 75.140 | — |
