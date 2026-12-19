| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 36/36 | 35/36 | 35/36 | 36/36 |
| Synthetic cold | 30/36 | 33/36 | 28/36 | 33/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 31/36 | 30/36 | 30/36 | 29/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 6/8 | 6/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.960 | 0.963 | 0.985 | 0.945 | 0.983 | 3.367 | — |
| Synthetic warm | kujo-source | all | 1 | 0.775 | 0.727 | 0.760 | 0.743 | 0.835 | 1.822 | 0.911 |
| Synthetic warm | kujo-source | extension | 1 | 0.794 | 0.737 | 0.762 | 0.727 | 0.817 | 2.027 | 0.947 |
| Synthetic warm | kujo-source | regex | 1 | 0.700 | 0.684 | 0.694 | 0.679 | 0.818 | 1.824 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.822 | 0.812 | 0.807 | 0.811 | 0.891 | 2.220 | 0.965 |
| Synthetic warm | kujo-source | sorted | 1 | 1.938 | 1.954 | 1.936 | 1.923 | 1.946 | 2.979 | 1.963 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.696 | 0.684 | 0.714 | 0.686 | 0.848 | 1.695 | 0.843 |
| Synthetic warm | kujo-source | first | 1 | 0.638 | 0.641 | 0.635 | 0.609 | 0.684 | 1.520 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.607 | 0.588 | 0.627 | 0.601 | 0.643 | 1.026 | — |
| Synthetic warm | kujo-source | default | 8 | 0.972 | 0.953 | 1.000 | 0.966 | 1.317 | 4.659 | — |
| Synthetic warm | kujo-source | all | 8 | 0.767 | 0.775 | 0.778 | 0.737 | 1.187 | 3.189 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.791 | 0.772 | 0.774 | 0.757 | 1.228 | 4.357 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.728 | 0.739 | 0.718 | 0.710 | 1.202 | 3.388 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.867 | 0.826 | 0.834 | 0.857 | 1.263 | 4.548 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.913 | 1.871 | 1.914 | 1.932 | 2.253 | 4.447 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.740 | 0.714 | 0.743 | 0.673 | 1.219 | 3.937 | — |
| Synthetic warm | kujo-source | first | 8 | 0.637 | 0.618 | 0.635 | 0.616 | 0.709 | 1.819 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.616 | 0.601 | 0.623 | 0.601 | 0.650 | 1.000 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.397 | 2.432 | 2.416 | 2.376 | 2.659 | 7.586 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.472 | 7.486 | 7.437 | 7.488 | 8.327 | 18.177 | 10.894 |
| Synthetic warm | generated-30000 | extension | 1 | 6.936 | 6.968 | 7.128 | 7.109 | 7.629 | 16.537 | 16.722 |
| Synthetic warm | generated-30000 | regex | 1 | 7.029 | 7.026 | 7.108 | 7.104 | 8.558 | 17.203 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 21.571 | 21.528 | 20.802 | 21.139 | 22.215 | 51.326 | 23.531 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.559 | 13.706 | 13.648 | 13.689 | 14.422 | 23.371 | 15.673 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.718 | 6.620 | 6.739 | 6.736 | 7.835 | 13.825 | 13.973 |
| Synthetic warm | generated-30000 | first | 1 | 0.628 | 0.600 | 0.652 | 0.609 | 0.676 | 1.523 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.602 | 0.583 | 0.613 | 0.572 | 0.624 | 0.994 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.099 | 2.112 | 1.970 | 2.036 | 2.160 | 6.038 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.366 | 4.224 | 4.215 | 4.307 | 5.165 | 10.202 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.978 | 3.948 | 3.898 | 4.047 | 4.283 | 10.695 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.826 | 3.821 | 3.846 | 3.855 | 4.760 | 11.703 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.395 | 8.388 | 8.308 | 8.243 | 9.514 | 20.696 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.672 | 10.154 | 10.420 | 10.095 | 11.052 | 15.575 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.740 | 3.631 | 3.615 | 3.498 | 4.290 | 8.287 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.637 | 0.624 | 0.613 | 0.579 | 0.699 | 2.033 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.592 | 0.577 | 0.598 | 0.571 | 0.620 | 0.987 | — |
| Synthetic cold | kujo-source | default | 1 | 11.277 | 10.752 | 11.938 | 10.809 | 12.400 | 20.559 | — |
| Synthetic cold | kujo-source | all | 1 | 8.005 | 7.775 | 8.272 | 8.437 | 9.300 | 14.590 | 14.711 |
| Synthetic cold | kujo-source | extension | 1 | 9.450 | 9.244 | 9.726 | 9.295 | 10.547 | 16.553 | 18.683 |
| Synthetic cold | kujo-source | regex | 1 | 9.111 | 8.434 | 9.466 | 9.174 | 10.180 | 16.780 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.161 | 8.802 | 9.324 | 9.089 | 10.049 | 16.954 | 18.051 |
| Synthetic cold | kujo-source | sorted | 1 | 32.654 | 32.666 | 32.927 | 32.355 | 32.535 | 31.566 | 30.913 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.953 | 9.781 | 10.150 | 9.410 | 10.730 | 16.501 | 18.949 |
| Synthetic cold | kujo-source | first | 1 | 7.925 | 7.217 | 7.829 | 7.582 | 8.659 | 13.981 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.789 | 6.586 | 7.030 | 6.834 | 8.014 | 12.280 | — |
| Synthetic cold | kujo-source | default | 8 | 12.911 | 11.889 | 13.182 | 12.670 | 12.511 | 23.203 | — |
| Synthetic cold | kujo-source | all | 8 | 9.093 | 8.068 | 9.358 | 8.724 | 9.538 | 17.316 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.923 | 8.489 | 9.625 | 8.745 | 9.665 | 16.809 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.611 | 8.255 | 8.837 | 8.500 | 9.920 | 18.130 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.110 | 8.560 | 9.646 | 9.296 | 9.629 | 18.606 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.379 | 32.587 | 32.455 | 32.389 | 31.310 | 32.618 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.435 | 9.282 | 9.586 | 8.865 | 9.836 | 17.493 | — |
| Synthetic cold | kujo-source | first | 8 | 7.371 | 6.870 | 9.094 | 7.245 | 8.547 | 14.888 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.541 | 6.477 | 7.004 | 6.700 | 8.014 | 12.086 | — |
| Synthetic cold | generated-30000 | default | 1 | 32.962 | 31.655 | 32.473 | 31.575 | 32.755 | 44.075 | — |
| Synthetic cold | generated-30000 | all | 1 | 59.906 | 59.016 | 60.291 | 60.327 | 61.579 | 79.568 | 72.319 |
| Synthetic cold | generated-30000 | extension | 1 | 59.107 | 60.810 | 59.180 | 58.788 | 61.018 | 75.145 | 80.449 |
| Synthetic cold | generated-30000 | regex | 1 | 58.796 | 59.751 | 59.344 | 60.484 | 61.806 | 76.384 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 127.052 | 125.375 | 126.561 | 125.229 | 129.708 | 163.743 | 139.538 |
| Synthetic cold | generated-30000 | sorted | 1 | 90.426 | 91.235 | 90.792 | 91.258 | 88.044 | 102.367 | 88.491 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 59.273 | 58.547 | 59.936 | 58.871 | 62.178 | 72.159 | 76.050 |
| Synthetic cold | generated-30000 | first | 1 | 7.096 | 6.830 | 7.398 | 7.031 | 8.488 | 14.434 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.380 | 6.354 | 6.764 | 6.828 | 7.989 | 11.954 | — |
| Synthetic cold | generated-30000 | default | 8 | 16.962 | 16.315 | 18.134 | 16.533 | 17.577 | 28.639 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.110 | 17.224 | 18.193 | 17.288 | 18.681 | 29.699 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.091 | 16.852 | 17.823 | 17.484 | 18.310 | 29.308 | — |
| Synthetic cold | generated-30000 | regex | 8 | 17.404 | 16.692 | 17.406 | 16.986 | 18.457 | 30.231 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 45.124 | 44.187 | 44.982 | 44.387 | 47.379 | 63.267 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.572 | 40.590 | 40.196 | 41.848 | 42.887 | 48.270 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.875 | 17.289 | 18.375 | 17.431 | 18.337 | 27.610 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.271 | 7.064 | 7.754 | 7.288 | 8.713 | 15.119 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.547 | 6.504 | 6.887 | 6.677 | 8.141 | 12.367 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.119 | 53.671 | 53.524 | 53.386 | 60.666 | 172.872 | — |
| Million entries warm | generated-1000000 | all | 1 | 239.564 | 239.559 | 239.456 | 240.022 | 268.465 | 534.461 | 340.973 |
| Million entries warm | generated-1000000 | extension | 1 | 221.756 | 221.590 | 226.529 | 225.764 | 244.493 | 486.737 | 528.599 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 211.660 | 211.661 | 214.996 | 216.272 | 245.926 | 401.722 | 443.565 |
| Million entries warm | generated-1000000 | default | 8 | 23.707 | 24.241 | 23.679 | 23.503 | 27.804 | 79.629 | — |
| Million entries warm | generated-1000000 | all | 8 | 224.243 | 224.066 | 102.820 | 104.450 | 167.840 | 223.197 | — |
| Million entries warm | generated-1000000 | extension | 8 | 91.931 | 90.792 | 94.312 | 93.822 | 104.914 | 193.033 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 85.914 | 87.361 | 88.172 | 88.482 | 103.812 | 161.238 | — |
| Production warm | linux-6.12 | default | 1 | 37.646 | 37.964 | 37.525 | 37.349 | 40.572 | 83.272 | — |
| Production warm | linux-6.12 | all | 1 | 34.149 | 33.768 | 33.862 | 33.835 | 37.974 | 75.276 | 53.916 |
| Production warm | linux-6.12 | extension | 1 | 28.603 | 28.772 | 29.383 | 29.365 | 31.501 | 54.370 | 67.358 |
| Production warm | linux-6.12 | regex | 1 | 30.411 | 30.281 | 31.051 | 31.447 | 36.570 | 58.190 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.247 | 117.405 | 116.106 | 116.237 | 123.807 | 225.253 | 137.950 |
| Production warm | linux-6.12 | sorted | 1 | 50.425 | 50.467 | 50.729 | 50.822 | 54.861 | 95.486 | 68.801 |
| Production warm | linux-6.12 | traversal-only | 1 | 29.877 | 29.048 | 29.621 | 29.819 | 34.295 | 53.763 | 61.605 |
| Production warm | linux-6.12 | first | 1 | 0.620 | 0.616 | 0.630 | 0.602 | 0.672 | 1.508 | — |
| Production warm | linux-6.12 | startup | 1 | 0.609 | 0.609 | 0.596 | 0.594 | 0.612 | 0.996 | — |
| Production warm | linux-6.12 | default | 8 | 14.531 | 14.686 | 14.644 | 14.684 | 16.885 | 34.134 | — |
| Production warm | linux-6.12 | all | 8 | 13.193 | 13.091 | 13.106 | 13.178 | 15.203 | 28.467 | — |
| Production warm | linux-6.12 | extension | 8 | 11.674 | 11.529 | 11.716 | 11.694 | 13.368 | 25.743 | — |
| Production warm | linux-6.12 | regex | 8 | 11.607 | 11.639 | 11.777 | 11.819 | 15.019 | 26.249 | — |
| Production warm | linux-6.12 | metadata | 8 | 34.788 | 34.861 | 34.342 | 34.830 | 37.926 | 70.565 | — |
| Production warm | linux-6.12 | sorted | 8 | 31.354 | 30.886 | 30.554 | 31.228 | 34.490 | 43.481 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.166 | 12.272 | 12.366 | 12.305 | 15.249 | 24.747 | — |
| Production warm | linux-6.12 | first | 8 | 0.645 | 0.628 | 0.640 | 0.619 | 0.696 | 1.913 | — |
| Production warm | linux-6.12 | startup | 8 | 0.603 | 0.603 | 0.618 | 0.589 | 0.636 | 1.020 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 27.351 | 27.361 | 27.250 | 27.156 | 31.189 | 55.770 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 20.796 | 20.886 | 20.815 | 20.726 | 22.061 | 40.216 | 34.728 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 18.896 | 18.933 | 18.483 | 19.072 | 19.775 | 30.841 | 40.720 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 18.210 | 18.451 | 18.420 | 18.329 | 20.884 | 31.323 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 47.858 | 47.956 | 47.575 | 47.892 | 49.956 | 89.583 | 61.523 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 28.657 | 28.528 | 28.375 | 28.124 | 30.046 | 49.231 | 40.935 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 20.977 | 20.808 | 21.246 | 21.258 | 22.847 | 32.204 | 40.413 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.647 | 0.659 | 0.667 | 0.644 | 0.714 | 1.583 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.643 | 0.628 | 0.634 | 0.617 | 0.646 | 1.075 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 11.932 | 11.731 | 11.899 | 11.878 | 14.125 | 26.378 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.656 | 8.650 | 8.684 | 8.849 | 9.776 | 16.777 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.657 | 7.744 | 7.972 | 7.803 | 8.747 | 14.922 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.914 | 7.778 | 7.832 | 7.770 | 9.828 | 16.153 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 15.118 | 14.975 | 14.851 | 14.989 | 16.679 | 30.132 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.450 | 14.956 | 15.693 | 16.259 | 16.966 | 23.021 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.569 | 7.593 | 7.759 | 7.724 | 8.817 | 14.791 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.645 | 0.617 | 0.634 | 0.600 | 0.708 | 2.690 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.611 | 0.607 | 0.626 | 0.606 | 0.665 | 1.066 | — |
| Production cold | linux-6.12 | default | 1 | 519.221 | 525.948 | 525.696 | 522.610 | 522.176 | 616.391 | — |
| Production cold | linux-6.12 | all | 1 | 489.276 | 490.850 | 493.803 | 487.810 | 496.648 | 537.691 | 524.059 |
| Production cold | linux-6.12 | extension | 1 | 497.247 | 506.506 | 530.782 | 538.332 | 544.783 | 536.356 | 586.833 |
| Production cold | linux-6.12 | regex | 1 | 480.582 | 484.372 | 506.139 | 496.904 | 494.382 | 521.821 | — |
| Production cold | linux-6.12 | metadata | 1 | 663.012 | 682.839 | 684.197 | 689.939 | 689.342 | 813.837 | 722.345 |
| Production cold | linux-6.12 | sorted | 1 | 558.887 | 552.786 | 542.191 | 535.347 | 533.326 | 582.025 | 551.719 |
| Production cold | linux-6.12 | traversal-only | 1 | 496.373 | 494.796 | 493.811 | 497.531 | 509.776 | 536.882 | 544.085 |
| Production cold | linux-6.12 | first | 1 | 7.367 | 7.049 | 7.562 | 7.173 | 8.543 | 14.065 | — |
| Production cold | linux-6.12 | startup | 1 | 6.630 | 6.556 | 7.013 | 6.713 | 8.205 | 11.915 | — |
| Production cold | linux-6.12 | default | 8 | 86.149 | 85.096 | 85.625 | 85.500 | 88.578 | 114.226 | — |
| Production cold | linux-6.12 | all | 8 | 85.403 | 84.656 | 86.054 | 84.520 | 87.295 | 103.565 | — |
| Production cold | linux-6.12 | extension | 8 | 85.588 | 85.656 | 84.473 | 84.079 | 86.502 | 103.153 | — |
| Production cold | linux-6.12 | regex | 8 | 86.919 | 84.534 | 84.885 | 85.089 | 87.323 | 102.659 | — |
| Production cold | linux-6.12 | metadata | 8 | 143.073 | 143.027 | 142.425 | 143.030 | 147.407 | 192.193 | — |
| Production cold | linux-6.12 | sorted | 8 | 108.990 | 108.671 | 108.875 | 109.354 | 112.718 | 128.296 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 84.969 | 85.493 | 84.698 | 83.916 | 85.299 | 100.304 | — |
| Production cold | linux-6.12 | first | 8 | 7.484 | 7.295 | 7.907 | 7.319 | 8.847 | 15.325 | — |
| Production cold | linux-6.12 | startup | 8 | 6.797 | 6.488 | 7.072 | 6.894 | 8.312 | 12.669 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 430.080 | 431.174 | 429.801 | 431.527 | 423.649 | 470.891 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 411.089 | 415.292 | 410.839 | 409.527 | 416.962 | 451.319 | 440.414 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 413.211 | 429.435 | 407.555 | 425.021 | 424.022 | 446.921 | 459.298 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 418.418 | 408.719 | 404.496 | 405.471 | 420.506 | 435.690 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 455.758 | 451.693 | 451.123 | 451.652 | 458.492 | 513.244 | 476.202 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 426.220 | 427.413 | 424.012 | 418.804 | 424.211 | 441.960 | 449.061 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 424.247 | 415.231 | 422.192 | 433.379 | 415.835 | 429.980 | 445.944 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.978 | 7.311 | 8.440 | 7.737 | 9.389 | 15.329 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.059 | 6.744 | 7.344 | 7.286 | 8.388 | 12.856 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 81.829 | 80.120 | 81.596 | 80.387 | 82.658 | 96.069 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 73.408 | 72.708 | 73.381 | 72.734 | 76.787 | 85.353 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 72.312 | 71.123 | 78.274 | 71.814 | 75.561 | 84.017 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 76.480 | 71.968 | 72.353 | 71.984 | 76.252 | 87.210 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 84.918 | 85.622 | 86.121 | 90.863 | 92.777 | 111.394 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 87.915 | 86.364 | 87.083 | 87.346 | 90.214 | 99.852 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 77.292 | 76.117 | 76.247 | 74.935 | 78.138 | 85.851 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.293 | 7.699 | 8.126 | 8.181 | 9.248 | 16.320 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.888 | 6.900 | 7.593 | 7.062 | 8.633 | 12.770 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.816 | 11.844 | 12.016 | 11.943 | 13.911 | 26.224 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.620 | 11.539 | 11.617 | 11.427 | 12.934 | 25.091 | 22.565 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.710 | 11.635 | 11.913 | 11.961 | 13.298 | 26.646 | 25.865 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.109 | 11.010 | 11.549 | 11.305 | 13.014 | 19.410 | 24.633 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.832 | 6.775 | 6.889 | 6.829 | 10.031 | 14.080 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.639 | 6.717 | 6.595 | 6.590 | 9.353 | 13.012 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.868 | 6.646 | 6.663 | 6.577 | 9.477 | 14.059 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.977 | 6.137 | 6.039 | 5.938 | 9.147 | 11.964 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 420.140 | 415.428 | 429.098 | 420.050 | 427.583 | 443.153 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 392.832 | 399.981 | 389.308 | 393.188 | 385.850 | 407.382 | 406.546 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 391.015 | 399.330 | 387.116 | 384.292 | 398.840 | 413.468 | 431.358 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 390.263 | 386.007 | 385.672 | 408.126 | 410.208 | 400.894 | 430.376 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.803 | 64.820 | 67.383 | 66.320 | 73.858 | 83.915 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 66.150 | 63.240 | 65.596 | 64.097 | 71.658 | 80.080 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 66.561 | 64.976 | 64.959 | 65.955 | 72.018 | 81.204 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 64.777 | 64.146 | 65.096 | 64.174 | 69.722 | 77.003 | — |
