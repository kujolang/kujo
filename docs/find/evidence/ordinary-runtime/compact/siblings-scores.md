| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 34/36 | 36/36 |
| Synthetic cold | 33/36 | 35/36 | 29/36 | 34/36 |
| Million entries warm | 8/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 36/36 | 36/36 |
| Production cold | 31/36 | 29/36 | 32/36 | 31/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 7/8 | 8/8 | 8/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.963 | 0.955 | 0.980 | 0.966 | 0.994 | 3.244 | — |
| Synthetic warm | kujo-source | all | 1 | 0.762 | 0.717 | 0.745 | 0.718 | 0.791 | 1.739 | 0.895 |
| Synthetic warm | kujo-source | extension | 1 | 0.744 | 0.739 | 0.753 | 0.728 | 0.793 | 1.958 | 0.915 |
| Synthetic warm | kujo-source | regex | 1 | 0.696 | 0.699 | 0.684 | 0.652 | 0.797 | 1.788 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.817 | 0.810 | 0.829 | 0.791 | 0.871 | 2.162 | 0.965 |
| Synthetic warm | kujo-source | sorted | 1 | 1.925 | 1.895 | 1.912 | 1.905 | 1.949 | 2.899 | 1.922 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.712 | 0.697 | 0.688 | 0.662 | 0.851 | 1.624 | 0.862 |
| Synthetic warm | kujo-source | first | 1 | 0.651 | 0.585 | 0.667 | 0.603 | 0.667 | 1.407 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.608 | 0.587 | 0.600 | 0.588 | 0.615 | 0.964 | — |
| Synthetic warm | kujo-source | default | 8 | 0.968 | 0.957 | 0.986 | 0.933 | 1.369 | 5.558 | — |
| Synthetic warm | kujo-source | all | 8 | 0.769 | 0.745 | 0.750 | 0.720 | 1.160 | 4.124 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.757 | 0.728 | 0.783 | 0.717 | 1.179 | 3.393 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.678 | 0.674 | 0.726 | 0.690 | 1.156 | 4.140 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.862 | 0.817 | 0.839 | 0.812 | 1.235 | 3.703 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.870 | 1.852 | 1.879 | 1.922 | 2.211 | 5.134 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.727 | 0.674 | 0.740 | 0.684 | 1.229 | 3.944 | — |
| Synthetic warm | kujo-source | first | 8 | 0.619 | 0.594 | 0.662 | 0.617 | 0.662 | 2.630 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.633 | 0.592 | 0.621 | 0.580 | 0.636 | 0.975 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.435 | 2.405 | 2.425 | 2.380 | 2.649 | 7.534 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.507 | 7.508 | 7.536 | 7.542 | 8.289 | 18.112 | 10.637 |
| Synthetic warm | generated-30000 | extension | 1 | 7.059 | 7.084 | 7.038 | 7.052 | 7.519 | 16.467 | 16.510 |
| Synthetic warm | generated-30000 | regex | 1 | 7.136 | 7.056 | 7.103 | 7.105 | 8.483 | 17.019 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 20.141 | 19.818 | 19.869 | 19.961 | 21.908 | 48.205 | 23.177 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.538 | 13.526 | 13.547 | 13.492 | 14.273 | 22.767 | 15.571 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.626 | 6.687 | 6.674 | 6.680 | 7.782 | 13.608 | 13.896 |
| Synthetic warm | generated-30000 | first | 1 | 0.586 | 0.591 | 0.608 | 0.600 | 0.647 | 1.502 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.604 | 0.595 | 0.588 | 0.595 | 0.614 | 0.978 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.030 | 2.013 | 2.088 | 2.054 | 2.255 | 5.919 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.286 | 4.171 | 4.692 | 4.405 | 4.693 | 10.067 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.945 | 3.993 | 3.960 | 3.938 | 4.451 | 9.484 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.000 | 3.966 | 3.939 | 3.991 | 4.617 | 10.547 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.293 | 8.166 | 8.200 | 8.508 | 9.339 | 19.791 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.247 | 10.010 | 10.348 | 10.335 | 10.700 | 16.284 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.640 | 3.746 | 3.758 | 3.577 | 4.099 | 9.384 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.646 | 0.600 | 0.594 | 0.584 | 0.634 | 2.530 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.589 | 0.585 | 0.613 | 0.576 | 0.616 | 0.948 | — |
| Synthetic cold | kujo-source | default | 1 | 11.135 | 10.854 | 11.192 | 11.198 | 11.841 | 20.680 | — |
| Synthetic cold | kujo-source | all | 1 | 9.004 | 8.717 | 8.292 | 7.602 | 9.560 | 16.181 | 13.958 |
| Synthetic cold | kujo-source | extension | 1 | 9.381 | 8.886 | 9.472 | 8.829 | 10.592 | 17.519 | 18.392 |
| Synthetic cold | kujo-source | regex | 1 | 9.035 | 8.570 | 9.222 | 8.612 | 10.456 | 17.459 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.506 | 9.160 | 9.621 | 9.105 | 10.368 | 17.881 | 18.095 |
| Synthetic cold | kujo-source | sorted | 1 | 31.626 | 31.131 | 31.378 | 31.709 | 31.356 | 31.644 | 30.451 |
| Synthetic cold | kujo-source | traversal-only | 1 | 9.651 | 9.273 | 9.869 | 9.058 | 10.359 | 16.542 | 18.176 |
| Synthetic cold | kujo-source | first | 1 | 7.688 | 7.408 | 7.855 | 7.473 | 8.815 | 14.571 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.821 | 6.708 | 6.896 | 6.671 | 8.360 | 12.744 | — |
| Synthetic cold | kujo-source | default | 8 | 12.454 | 12.303 | 13.057 | 12.673 | 12.726 | 23.302 | — |
| Synthetic cold | kujo-source | all | 8 | 8.684 | 8.218 | 9.216 | 8.621 | 9.579 | 18.183 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.778 | 8.511 | 9.394 | 8.751 | 9.610 | 19.386 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.653 | 8.352 | 9.217 | 8.516 | 9.794 | 18.589 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.006 | 8.637 | 9.769 | 9.084 | 9.734 | 18.538 | — |
| Synthetic cold | kujo-source | sorted | 8 | 31.789 | 31.390 | 31.760 | 31.706 | 31.645 | 31.537 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.434 | 8.913 | 9.894 | 9.194 | 9.831 | 17.528 | — |
| Synthetic cold | kujo-source | first | 8 | 7.693 | 7.245 | 7.903 | 7.337 | 8.765 | 15.733 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.876 | 6.770 | 6.997 | 6.846 | 8.367 | 12.929 | — |
| Synthetic cold | generated-30000 | default | 1 | 32.231 | 32.092 | 32.391 | 31.895 | 33.084 | 48.058 | — |
| Synthetic cold | generated-30000 | all | 1 | 64.883 | 64.153 | 65.242 | 64.482 | 66.984 | 88.280 | 77.880 |
| Synthetic cold | generated-30000 | extension | 1 | 64.857 | 65.032 | 64.566 | 63.656 | 65.488 | 88.553 | 83.296 |
| Synthetic cold | generated-30000 | regex | 1 | 65.250 | 67.197 | 65.985 | 66.836 | 68.379 | 88.181 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 128.556 | 128.645 | 129.489 | 128.084 | 132.106 | 174.139 | 141.579 |
| Synthetic cold | generated-30000 | sorted | 1 | 89.600 | 89.441 | 88.575 | 87.860 | 88.986 | 102.244 | 88.126 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 66.245 | 65.551 | 65.169 | 66.453 | 67.799 | 84.461 | 86.104 |
| Synthetic cold | generated-30000 | first | 1 | 7.984 | 7.429 | 7.929 | 7.333 | 9.130 | 15.612 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.858 | 6.664 | 6.823 | 6.797 | 8.374 | 12.985 | — |
| Synthetic cold | generated-30000 | default | 8 | 17.494 | 17.065 | 17.661 | 16.828 | 17.522 | 32.094 | — |
| Synthetic cold | generated-30000 | all | 8 | 19.077 | 18.586 | 18.792 | 18.465 | 19.569 | 29.877 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.879 | 18.252 | 18.645 | 18.173 | 19.137 | 32.407 | — |
| Synthetic cold | generated-30000 | regex | 8 | 18.670 | 17.922 | 19.151 | 18.819 | 19.107 | 32.376 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.211 | 42.722 | 43.195 | 42.268 | 44.281 | 62.741 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 40.060 | 40.181 | 40.244 | 39.983 | 41.793 | 47.146 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 18.974 | 18.576 | 19.072 | 18.530 | 19.269 | 29.920 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.839 | 7.347 | 8.006 | 7.396 | 9.023 | 16.109 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.915 | 6.732 | 7.104 | 6.726 | 8.366 | 13.086 | — |
| Million entries warm | generated-1000000 | default | 1 | 49.415 | 48.937 | 49.329 | 49.212 | 55.749 | 170.802 | — |
| Million entries warm | generated-1000000 | all | 1 | 224.653 | 224.782 | 224.508 | 225.506 | 248.218 | 514.002 | 325.209 |
| Million entries warm | generated-1000000 | extension | 1 | 207.253 | 208.202 | 208.168 | 207.289 | 224.664 | 467.608 | 513.639 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 194.194 | 196.351 | 194.877 | 195.894 | 226.466 | 377.041 | 425.811 |
| Million entries warm | generated-1000000 | default | 8 | 22.382 | 22.147 | 22.175 | 22.154 | 26.134 | 76.284 | — |
| Million entries warm | generated-1000000 | all | 8 | 220.106 | 220.784 | 114.876 | 100.775 | 220.202 | 226.440 | — |
| Million entries warm | generated-1000000 | extension | 8 | 92.183 | 90.943 | 90.868 | 90.260 | 102.572 | 196.747 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 83.185 | 83.637 | 83.134 | 83.991 | 97.639 | 158.507 | — |
| Production warm | linux-6.12 | default | 1 | 34.303 | 34.295 | 34.301 | 34.311 | 37.006 | 79.052 | — |
| Production warm | linux-6.12 | all | 1 | 30.219 | 30.378 | 30.238 | 30.256 | 33.844 | 70.830 | 49.646 |
| Production warm | linux-6.12 | extension | 1 | 28.187 | 28.206 | 28.248 | 28.220 | 30.053 | 51.933 | 65.667 |
| Production warm | linux-6.12 | regex | 1 | 28.090 | 28.061 | 27.975 | 28.032 | 33.442 | 53.938 | — |
| Production warm | linux-6.12 | metadata | 1 | 74.171 | 73.769 | 73.707 | 73.262 | 80.241 | 180.096 | 94.361 |
| Production warm | linux-6.12 | sorted | 1 | 44.760 | 44.681 | 44.778 | 44.493 | 47.717 | 82.238 | 62.110 |
| Production warm | linux-6.12 | traversal-only | 1 | 27.886 | 27.981 | 27.819 | 28.000 | 32.144 | 50.990 | 59.170 |
| Production warm | linux-6.12 | first | 1 | 0.615 | 0.625 | 0.623 | 0.598 | 0.664 | 1.373 | — |
| Production warm | linux-6.12 | startup | 1 | 0.600 | 0.604 | 0.618 | 0.603 | 0.638 | 0.992 | — |
| Production warm | linux-6.12 | default | 8 | 15.250 | 14.783 | 14.979 | 14.771 | 16.790 | 33.057 | — |
| Production warm | linux-6.12 | all | 8 | 13.732 | 13.469 | 13.645 | 13.339 | 15.650 | 27.680 | — |
| Production warm | linux-6.12 | extension | 8 | 11.740 | 11.745 | 11.865 | 11.726 | 13.212 | 25.134 | — |
| Production warm | linux-6.12 | regex | 8 | 11.593 | 11.850 | 11.689 | 11.643 | 14.271 | 26.528 | — |
| Production warm | linux-6.12 | metadata | 8 | 28.294 | 28.696 | 28.624 | 28.505 | 32.430 | 63.834 | — |
| Production warm | linux-6.12 | sorted | 8 | 28.774 | 28.386 | 28.822 | 28.751 | 30.897 | 41.632 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.516 | 11.562 | 11.539 | 11.668 | 13.951 | 23.314 | — |
| Production warm | linux-6.12 | first | 8 | 0.589 | 0.597 | 0.618 | 0.595 | 0.647 | 1.916 | — |
| Production warm | linux-6.12 | startup | 8 | 0.609 | 0.580 | 0.611 | 0.608 | 0.630 | 0.982 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 25.596 | 25.605 | 25.594 | 25.581 | 26.546 | 49.151 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 17.398 | 17.347 | 17.288 | 17.394 | 18.472 | 35.322 | 30.642 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.289 | 16.335 | 16.254 | 16.288 | 16.821 | 26.709 | 37.171 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.192 | 16.204 | 16.239 | 16.212 | 17.992 | 27.564 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 28.911 | 28.821 | 29.039 | 28.778 | 30.983 | 69.502 | 42.404 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 26.096 | 24.919 | 28.830 | 28.514 | 29.975 | 45.015 | 42.165 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.622 | 16.387 | 16.573 | 16.577 | 18.220 | 27.092 | 35.119 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.599 | 0.594 | 0.635 | 0.607 | 0.678 | 1.363 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.587 | 0.576 | 0.601 | 0.575 | 0.606 | 0.949 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.075 | 12.269 | 12.247 | 12.117 | 12.445 | 24.802 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.464 | 8.920 | 8.185 | 8.092 | 9.258 | 16.075 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.515 | 7.592 | 7.510 | 7.382 | 8.353 | 14.067 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.431 | 7.484 | 7.547 | 7.627 | 8.884 | 15.261 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.729 | 12.517 | 12.275 | 12.475 | 13.559 | 26.758 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.904 | 14.837 | 14.637 | 14.696 | 15.315 | 20.435 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.378 | 7.392 | 7.467 | 7.469 | 8.535 | 14.180 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.600 | 0.593 | 0.619 | 0.590 | 0.672 | 2.596 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.594 | 0.582 | 0.599 | 0.583 | 0.614 | 0.955 | — |
| Production cold | linux-6.12 | default | 1 | 610.772 | 631.614 | 631.592 | 633.248 | 635.946 | 750.815 | — |
| Production cold | linux-6.12 | all | 1 | 606.140 | 613.273 | 616.601 | 609.398 | 605.650 | 681.018 | 657.109 |
| Production cold | linux-6.12 | extension | 1 | 609.444 | 618.999 | 604.320 | 605.318 | 603.401 | 667.993 | 665.461 |
| Production cold | linux-6.12 | regex | 1 | 610.029 | 618.622 | 615.771 | 610.098 | 618.601 | 676.252 | — |
| Production cold | linux-6.12 | metadata | 1 | 774.116 | 780.764 | 781.494 | 783.909 | 784.345 | 948.420 | 813.267 |
| Production cold | linux-6.12 | sorted | 1 | 639.256 | 634.667 | 638.780 | 638.338 | 648.286 | 705.886 | 658.353 |
| Production cold | linux-6.12 | traversal-only | 1 | 626.308 | 636.809 | 628.177 | 624.373 | 630.217 | 675.622 | 681.974 |
| Production cold | linux-6.12 | first | 1 | 7.840 | 7.347 | 8.114 | 7.585 | 9.311 | 15.682 | — |
| Production cold | linux-6.12 | startup | 1 | 7.006 | 6.719 | 7.026 | 6.585 | 8.374 | 13.161 | — |
| Production cold | linux-6.12 | default | 8 | 89.540 | 87.846 | 88.357 | 87.935 | 92.338 | 116.407 | — |
| Production cold | linux-6.12 | all | 8 | 87.238 | 86.384 | 86.931 | 86.237 | 89.336 | 105.323 | — |
| Production cold | linux-6.12 | extension | 8 | 85.701 | 85.634 | 86.063 | 85.516 | 88.208 | 101.838 | — |
| Production cold | linux-6.12 | regex | 8 | 85.789 | 85.396 | 85.801 | 85.039 | 88.748 | 102.828 | — |
| Production cold | linux-6.12 | metadata | 8 | 138.823 | 138.544 | 137.744 | 139.113 | 145.273 | 191.968 | — |
| Production cold | linux-6.12 | sorted | 8 | 110.066 | 109.242 | 109.460 | 110.077 | 113.273 | 127.772 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 87.940 | 86.796 | 87.257 | 86.202 | 88.468 | 102.500 | — |
| Production cold | linux-6.12 | first | 8 | 7.894 | 7.494 | 8.068 | 7.399 | 9.122 | 16.724 | — |
| Production cold | linux-6.12 | startup | 8 | 6.902 | 6.851 | 7.155 | 6.691 | 8.327 | 13.448 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 541.670 | 542.036 | 542.870 | 540.630 | 536.698 | 594.898 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 511.177 | 510.110 | 503.671 | 510.079 | 519.857 | 574.212 | 535.145 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 513.745 | 518.737 | 511.431 | 501.592 | 514.473 | 564.871 | 545.814 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 506.033 | 496.962 | 497.288 | 497.343 | 506.172 | 557.611 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 561.974 | 558.309 | 552.425 | 572.512 | 561.884 | 652.010 | 579.612 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 526.364 | 525.291 | 518.105 | 526.891 | 533.919 | 587.156 | 543.850 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 511.902 | 513.548 | 518.878 | 505.520 | 521.304 | 566.347 | 548.445 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.968 | 7.412 | 8.102 | 7.534 | 9.223 | 15.349 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.971 | 6.784 | 7.069 | 6.786 | 8.406 | 13.154 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 84.656 | 83.147 | 84.060 | 83.665 | 82.750 | 99.273 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 76.290 | 75.707 | 76.175 | 75.493 | 77.900 | 89.493 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 75.808 | 75.148 | 75.708 | 75.263 | 77.827 | 89.187 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 74.864 | 75.383 | 75.085 | 74.625 | 77.535 | 88.533 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 85.927 | 85.022 | 85.706 | 85.056 | 87.537 | 109.371 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 89.003 | 88.658 | 89.331 | 88.972 | 90.553 | 102.233 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 75.153 | 74.963 | 75.387 | 74.428 | 76.421 | 86.806 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.895 | 7.377 | 8.030 | 7.396 | 8.964 | 16.375 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.906 | 6.809 | 7.078 | 6.794 | 8.380 | 13.197 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.873 | 10.838 | 10.849 | 10.809 | 12.571 | 24.136 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.513 | 10.501 | 10.513 | 10.507 | 11.686 | 22.840 | 20.582 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.555 | 10.540 | 10.531 | 10.510 | 11.734 | 23.834 | 23.546 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.065 | 10.094 | 10.094 | 10.090 | 11.378 | 17.074 | 22.236 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.148 | 6.376 | 6.240 | 6.261 | 9.150 | 13.042 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.083 | 6.116 | 6.215 | 6.035 | 8.615 | 12.276 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.186 | 6.141 | 6.193 | 6.247 | 8.779 | 12.888 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.775 | 5.941 | 5.755 | 5.864 | 8.534 | 11.367 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 392.225 | 392.849 | 384.472 | 385.030 | 392.747 | 416.405 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 379.586 | 378.868 | 379.873 | 380.367 | 382.555 | 406.039 | 402.412 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 380.185 | 380.251 | 379.756 | 381.199 | 381.842 | 408.297 | 408.124 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 383.509 | 381.890 | 380.621 | 381.118 | 383.087 | 395.332 | 405.727 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.282 | 60.776 | 61.374 | 60.696 | 68.586 | 79.366 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 60.419 | 59.718 | 60.510 | 59.804 | 65.738 | 74.601 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 61.136 | 60.943 | 61.804 | 61.112 | 67.206 | 76.862 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.647 | 61.330 | 61.949 | 61.148 | 67.035 | 74.760 | — |
