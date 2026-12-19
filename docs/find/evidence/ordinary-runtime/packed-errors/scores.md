| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 6/36 | 30/36 | 7/36 | 33/36 |
| Synthetic cold | 5/36 | 17/36 | 0/36 | 19/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 26/36 | 33/36 | 25/36 | 32/36 |
| Production cold | 3/36 | 22/36 | 3/36 | 25/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 1/8 | 6/8 | 0/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.599 | 1.007 | 1.566 | 1.019 | 0.974 | 3.291 | — |
| Synthetic warm | kujo-source | all | 1 | 1.254 | 0.779 | 1.261 | 0.768 | 0.816 | 1.718 | 0.896 |
| Synthetic warm | kujo-source | extension | 1 | 1.246 | 0.731 | 1.263 | 0.728 | 0.782 | 1.947 | 0.921 |
| Synthetic warm | kujo-source | regex | 1 | 1.253 | 0.746 | 1.260 | 0.733 | 0.796 | 1.769 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.358 | 0.869 | 1.356 | 0.833 | 0.864 | 2.159 | 0.967 |
| Synthetic warm | kujo-source | sorted | 1 | 2.386 | 1.880 | 2.392 | 1.896 | 1.957 | 2.883 | 1.895 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.214 | 0.715 | 1.187 | 0.686 | 0.815 | 1.592 | 0.848 |
| Synthetic warm | kujo-source | first | 1 | 1.109 | 0.618 | 1.129 | 0.628 | 0.659 | 1.442 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.022 | 0.606 | 1.044 | 0.579 | 0.621 | 0.970 | — |
| Synthetic warm | kujo-source | default | 8 | 1.964 | 1.375 | 1.876 | 1.396 | 1.336 | 4.480 | — |
| Synthetic warm | kujo-source | all | 8 | 1.665 | 1.126 | 1.717 | 1.108 | 1.173 | 4.206 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.814 | 1.148 | 1.766 | 1.079 | 1.145 | 3.414 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.829 | 1.148 | 1.671 | 1.180 | 1.178 | 3.214 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.775 | 1.153 | 1.780 | 1.185 | 1.198 | 4.455 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.889 | 2.245 | 2.850 | 2.267 | 2.323 | 4.254 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.672 | 1.116 | 1.675 | 1.092 | 1.228 | 3.203 | — |
| Synthetic warm | kujo-source | first | 8 | 1.212 | 0.674 | 1.233 | 0.647 | 0.681 | 2.874 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.082 | 0.615 | 1.108 | 0.597 | 0.642 | 1.012 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.073 | 2.449 | 3.013 | 2.452 | 2.666 | 7.611 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.369 | 7.684 | 8.426 | 7.688 | 8.450 | 18.477 | 10.935 |
| Synthetic warm | generated-30000 | extension | 1 | 7.921 | 7.114 | 7.889 | 7.092 | 7.726 | 17.021 | 16.737 |
| Synthetic warm | generated-30000 | regex | 1 | 8.012 | 7.199 | 7.991 | 7.195 | 8.594 | 17.641 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 31.585 | 30.356 | 28.393 | 28.855 | 29.477 | 54.643 | 30.988 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.469 | 13.754 | 14.583 | 13.725 | 14.632 | 23.462 | 15.930 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.523 | 6.777 | 7.476 | 6.754 | 7.881 | 13.689 | 14.043 |
| Synthetic warm | generated-30000 | first | 1 | 1.161 | 0.636 | 1.214 | 0.628 | 0.640 | 1.535 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.058 | 0.602 | 1.057 | 0.590 | 0.626 | 0.986 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.733 | 1.994 | 2.658 | 2.029 | 2.271 | 6.739 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.248 | 4.529 | 5.250 | 4.375 | 4.944 | 11.820 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.782 | 4.047 | 4.733 | 4.032 | 4.292 | 10.318 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.853 | 4.110 | 4.789 | 4.125 | 4.726 | 10.947 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 9.662 | 8.425 | 9.427 | 8.498 | 9.537 | 21.056 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.139 | 10.766 | 11.482 | 10.578 | 11.366 | 15.825 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.470 | 3.847 | 4.418 | 3.823 | 4.658 | 9.282 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.277 | 0.667 | 1.256 | 0.633 | 0.653 | 3.245 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.088 | 0.618 | 1.093 | 0.603 | 0.627 | 1.029 | — |
| Synthetic cold | kujo-source | default | 1 | 20.422 | 13.858 | 20.778 | 13.007 | 11.903 | 19.966 | — |
| Synthetic cold | kujo-source | all | 1 | 17.234 | 9.717 | 16.978 | 10.051 | 9.521 | 14.122 | 15.209 |
| Synthetic cold | kujo-source | extension | 1 | 18.531 | 10.408 | 18.167 | 10.446 | 9.522 | 16.132 | 16.007 |
| Synthetic cold | kujo-source | regex | 1 | 17.802 | 11.110 | 18.365 | 11.238 | 10.097 | 16.471 | — |
| Synthetic cold | kujo-source | metadata | 1 | 17.902 | 11.085 | 18.085 | 10.634 | 10.944 | 17.249 | 18.712 |
| Synthetic cold | kujo-source | sorted | 1 | 31.264 | 31.619 | 31.915 | 31.351 | 31.793 | 31.424 | 30.657 |
| Synthetic cold | kujo-source | traversal-only | 1 | 17.475 | 10.705 | 17.725 | 10.267 | 10.297 | 15.270 | 18.491 |
| Synthetic cold | kujo-source | first | 1 | 14.660 | 8.629 | 15.223 | 8.417 | 8.353 | 13.270 | — |
| Synthetic cold | kujo-source | startup | 1 | 10.591 | 6.894 | 11.214 | 6.980 | 7.676 | 11.888 | — |
| Synthetic cold | kujo-source | default | 8 | 21.434 | 13.478 | 21.819 | 13.437 | 12.520 | 22.425 | — |
| Synthetic cold | kujo-source | all | 8 | 17.992 | 9.519 | 16.486 | 9.620 | 9.434 | 16.135 | — |
| Synthetic cold | kujo-source | extension | 8 | 17.035 | 9.521 | 17.013 | 9.429 | 9.530 | 18.088 | — |
| Synthetic cold | kujo-source | regex | 8 | 17.304 | 10.432 | 17.914 | 10.099 | 9.616 | 17.126 | — |
| Synthetic cold | kujo-source | metadata | 8 | 16.583 | 9.648 | 16.942 | 9.752 | 9.635 | 17.731 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.010 | 31.681 | 32.528 | 32.147 | 32.457 | 32.181 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 17.369 | 10.231 | 17.994 | 9.989 | 9.680 | 16.501 | — |
| Synthetic cold | kujo-source | first | 8 | 15.688 | 8.512 | 16.023 | 9.065 | 8.614 | 15.200 | — |
| Synthetic cold | kujo-source | startup | 8 | 11.931 | 7.243 | 11.699 | 7.127 | 7.982 | 12.197 | — |
| Synthetic cold | generated-30000 | default | 1 | 45.631 | 35.658 | 44.163 | 36.199 | 38.832 | 49.147 | — |
| Synthetic cold | generated-30000 | all | 1 | 72.093 | 68.991 | 82.531 | 72.802 | 74.991 | 101.990 | 84.815 |
| Synthetic cold | generated-30000 | extension | 1 | 73.262 | 67.710 | 80.265 | 67.658 | 75.104 | 81.116 | 84.958 |
| Synthetic cold | generated-30000 | regex | 1 | 74.357 | 72.574 | 75.049 | 68.481 | 68.227 | 81.609 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 145.068 | 133.308 | 140.290 | 131.854 | 135.337 | 172.898 | 148.194 |
| Synthetic cold | generated-30000 | sorted | 1 | 88.212 | 85.102 | 91.012 | 83.968 | 82.687 | 97.457 | 85.290 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 72.075 | 67.589 | 73.445 | 64.769 | 65.827 | 82.370 | 81.029 |
| Synthetic cold | generated-30000 | first | 1 | 15.797 | 8.761 | 16.031 | 8.931 | 8.978 | 14.579 | — |
| Synthetic cold | generated-30000 | startup | 1 | 12.489 | 7.431 | 11.503 | 7.168 | 8.572 | 12.613 | — |
| Synthetic cold | generated-30000 | default | 8 | 27.754 | 20.326 | 27.774 | 19.682 | 18.659 | 29.508 | — |
| Synthetic cold | generated-30000 | all | 8 | 26.155 | 19.002 | 26.646 | 18.707 | 18.836 | 30.834 | — |
| Synthetic cold | generated-30000 | extension | 8 | 28.101 | 18.582 | 27.971 | 18.570 | 19.205 | 30.847 | — |
| Synthetic cold | generated-30000 | regex | 8 | 29.180 | 20.441 | 29.316 | 24.400 | 19.644 | 32.214 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 52.449 | 43.915 | 51.847 | 43.988 | 45.764 | 63.264 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.576 | 40.293 | 42.967 | 40.812 | 42.825 | 46.659 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 27.252 | 19.571 | 27.710 | 20.265 | 19.429 | 28.702 | — |
| Synthetic cold | generated-30000 | first | 8 | 15.154 | 8.817 | 16.207 | 9.200 | 8.973 | 15.197 | — |
| Synthetic cold | generated-30000 | startup | 8 | 10.970 | 6.908 | 10.969 | 7.153 | 7.956 | 11.661 | — |
| Million entries warm | generated-1000000 | default | 1 | 52.597 | 51.499 | 53.054 | 51.050 | 58.366 | 173.110 | — |
| Million entries warm | generated-1000000 | all | 1 | 231.874 | 229.569 | 232.698 | 231.464 | 259.186 | 530.247 | 332.086 |
| Million entries warm | generated-1000000 | extension | 1 | 222.652 | 221.354 | 221.191 | 220.304 | 238.572 | 479.844 | 523.028 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 206.407 | 206.925 | 201.541 | 200.361 | 233.069 | 389.761 | 428.817 |
| Million entries warm | generated-1000000 | default | 8 | 23.562 | 22.832 | 23.362 | 23.090 | 26.088 | 78.577 | — |
| Million entries warm | generated-1000000 | all | 8 | 222.728 | 222.465 | 222.577 | 101.391 | 223.196 | 220.811 | — |
| Million entries warm | generated-1000000 | extension | 8 | 91.327 | 90.505 | 90.480 | 91.021 | 101.407 | 190.239 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 85.778 | 84.939 | 87.075 | 85.181 | 100.802 | 159.269 | — |
| Production warm | linux-6.12 | default | 1 | 35.747 | 34.738 | 35.522 | 34.741 | 37.229 | 79.446 | — |
| Production warm | linux-6.12 | all | 1 | 33.467 | 32.291 | 31.973 | 31.383 | 35.412 | 73.126 | 51.516 |
| Production warm | linux-6.12 | extension | 1 | 29.620 | 29.297 | 29.844 | 28.757 | 30.955 | 54.018 | 66.721 |
| Production warm | linux-6.12 | regex | 1 | 29.719 | 28.970 | 29.069 | 28.301 | 33.917 | 55.542 | — |
| Production warm | linux-6.12 | metadata | 1 | 112.058 | 111.478 | 114.855 | 114.305 | 121.340 | 219.436 | 135.070 |
| Production warm | linux-6.12 | sorted | 1 | 51.037 | 49.261 | 50.667 | 49.097 | 53.142 | 89.439 | 66.783 |
| Production warm | linux-6.12 | traversal-only | 1 | 28.494 | 27.960 | 28.508 | 27.852 | 32.131 | 51.430 | 59.519 |
| Production warm | linux-6.12 | first | 1 | 1.148 | 0.661 | 1.192 | 0.639 | 0.664 | 1.430 | — |
| Production warm | linux-6.12 | startup | 1 | 1.042 | 0.610 | 1.075 | 0.614 | 0.641 | 0.971 | — |
| Production warm | linux-6.12 | default | 8 | 15.407 | 14.715 | 15.405 | 14.804 | 16.605 | 33.004 | — |
| Production warm | linux-6.12 | all | 8 | 13.755 | 13.193 | 13.802 | 13.169 | 15.214 | 27.901 | — |
| Production warm | linux-6.12 | extension | 8 | 12.499 | 11.882 | 12.501 | 11.815 | 13.463 | 25.684 | — |
| Production warm | linux-6.12 | regex | 8 | 12.504 | 11.801 | 12.678 | 11.835 | 14.327 | 26.020 | — |
| Production warm | linux-6.12 | metadata | 8 | 35.690 | 34.078 | 33.260 | 32.818 | 36.052 | 68.815 | — |
| Production warm | linux-6.12 | sorted | 8 | 31.666 | 29.373 | 31.378 | 30.113 | 32.520 | 42.374 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.560 | 11.902 | 12.532 | 11.739 | 14.649 | 23.645 | — |
| Production warm | linux-6.12 | first | 8 | 1.174 | 0.644 | 1.225 | 0.647 | 0.677 | 1.950 | — |
| Production warm | linux-6.12 | startup | 8 | 1.049 | 0.589 | 1.071 | 0.614 | 0.606 | 0.977 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 27.066 | 26.226 | 27.326 | 26.444 | 27.640 | 51.109 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.001 | 17.401 | 17.989 | 17.249 | 18.511 | 35.920 | 31.097 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.417 | 16.494 | 18.042 | 17.320 | 17.039 | 27.753 | 38.277 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 18.294 | 17.318 | 17.892 | 17.264 | 18.956 | 29.403 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 40.332 | 39.470 | 39.167 | 33.259 | 36.631 | 80.150 | 49.685 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.760 | 23.679 | 24.703 | 24.290 | 24.920 | 44.013 | 36.353 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.934 | 17.282 | 18.354 | 17.347 | 18.559 | 28.341 | 37.133 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.276 | 0.656 | 1.252 | 0.694 | 0.732 | 1.509 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 2.016 | 1.265 | 1.742 | 1.487 | 0.885 | 1.874 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.364 | 16.538 | 15.335 | 16.019 | 15.221 | 32.999 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.228 | 8.331 | 9.097 | 8.382 | 9.860 | 16.081 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.359 | 7.631 | 8.306 | 7.650 | 8.655 | 15.141 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.470 | 7.559 | 8.394 | 7.733 | 9.222 | 15.654 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.715 | 13.309 | 13.780 | 13.254 | 14.304 | 27.957 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.023 | 14.633 | 15.133 | 14.670 | 15.936 | 20.841 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.131 | 7.465 | 8.117 | 7.657 | 8.808 | 14.038 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.092 | 0.624 | 1.134 | 0.639 | 0.668 | 2.613 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.033 | 0.587 | 1.045 | 0.587 | 0.622 | 0.979 | — |
| Production cold | linux-6.12 | default | 1 | 489.273 | 480.985 | 497.463 | 483.813 | 496.598 | 573.182 | — |
| Production cold | linux-6.12 | all | 1 | 481.334 | 474.459 | 479.108 | 476.391 | 479.172 | 521.261 | 504.507 |
| Production cold | linux-6.12 | extension | 1 | 485.368 | 479.244 | 489.844 | 479.110 | 480.249 | 508.253 | 523.821 |
| Production cold | linux-6.12 | regex | 1 | 489.247 | 478.746 | 490.613 | 474.523 | 481.564 | 513.018 | — |
| Production cold | linux-6.12 | metadata | 1 | 654.261 | 648.824 | 658.110 | 653.825 | 660.172 | 797.176 | 681.566 |
| Production cold | linux-6.12 | sorted | 1 | 513.133 | 506.556 | 509.123 | 509.353 | 511.697 | 536.607 | 518.905 |
| Production cold | linux-6.12 | traversal-only | 1 | 485.704 | 471.912 | 476.561 | 468.004 | 476.500 | 509.622 | 520.696 |
| Production cold | linux-6.12 | first | 1 | 14.504 | 8.486 | 14.838 | 8.378 | 8.493 | 13.263 | — |
| Production cold | linux-6.12 | startup | 1 | 10.702 | 7.097 | 10.835 | 6.972 | 7.888 | 11.450 | — |
| Production cold | linux-6.12 | default | 8 | 93.195 | 85.533 | 93.369 | 85.313 | 86.305 | 110.405 | — |
| Production cold | linux-6.12 | all | 8 | 90.281 | 83.103 | 90.514 | 83.179 | 83.700 | 99.056 | — |
| Production cold | linux-6.12 | extension | 8 | 90.254 | 82.535 | 90.730 | 82.183 | 82.497 | 96.844 | — |
| Production cold | linux-6.12 | regex | 8 | 91.278 | 83.813 | 90.877 | 83.322 | 83.234 | 97.646 | — |
| Production cold | linux-6.12 | metadata | 8 | 144.978 | 137.051 | 145.206 | 138.006 | 140.654 | 184.204 | — |
| Production cold | linux-6.12 | sorted | 8 | 115.242 | 107.645 | 115.480 | 109.321 | 109.561 | 125.058 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 92.235 | 86.135 | 92.219 | 85.025 | 85.149 | 97.416 | — |
| Production cold | linux-6.12 | first | 8 | 15.417 | 8.680 | 15.993 | 8.843 | 8.642 | 15.110 | — |
| Production cold | linux-6.12 | startup | 8 | 11.012 | 7.217 | 11.238 | 7.239 | 8.247 | 12.054 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 486.160 | 481.901 | 476.277 | 479.077 | 458.630 | 540.824 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 449.357 | 444.233 | 437.099 | 428.207 | 431.825 | 473.927 | 451.028 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 448.972 | 480.004 | 497.209 | 453.582 | 452.278 | 502.384 | 516.474 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 385.790 | 382.485 | 384.342 | 382.174 | 377.991 | 398.519 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 450.644 | 436.576 | 447.476 | 439.813 | 436.377 | 502.229 | 456.917 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 396.374 | 392.478 | 401.434 | 395.055 | 390.125 | 411.964 | 407.896 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 389.126 | 383.513 | 386.252 | 376.645 | 378.369 | 394.835 | 411.636 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 16.296 | 9.261 | 16.175 | 9.469 | 10.475 | 15.431 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 11.438 | 7.400 | 11.687 | 7.530 | 8.248 | 12.456 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 91.176 | 87.018 | 93.812 | 84.640 | 82.370 | 99.161 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 80.604 | 73.861 | 81.822 | 73.846 | 76.661 | 87.907 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 81.723 | 73.016 | 81.334 | 73.823 | 73.589 | 83.258 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 83.403 | 73.605 | 82.087 | 76.731 | 75.149 | 87.823 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 94.927 | 89.256 | 95.837 | 86.695 | 86.862 | 110.349 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 101.185 | 93.228 | 99.835 | 93.078 | 93.537 | 105.398 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 87.675 | 77.445 | 86.338 | 76.194 | 76.029 | 89.253 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 16.383 | 9.115 | 16.342 | 9.031 | 9.393 | 15.970 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 11.055 | 7.241 | 11.127 | 7.193 | 8.084 | 12.075 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.414 | 10.838 | 11.424 | 10.839 | 12.497 | 24.081 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.020 | 10.516 | 11.039 | 10.471 | 11.654 | 22.983 | 20.627 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.200 | 10.642 | 11.200 | 10.646 | 11.790 | 24.072 | 23.731 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.714 | 10.229 | 10.804 | 10.216 | 11.538 | 17.204 | 22.321 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.054 | 6.525 | 7.058 | 6.571 | 9.066 | 13.077 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.869 | 6.215 | 6.726 | 6.269 | 8.676 | 12.088 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.823 | 6.291 | 6.901 | 6.249 | 8.765 | 13.026 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.344 | 5.862 | 6.418 | 5.838 | 8.491 | 11.316 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 393.678 | 386.443 | 399.085 | 395.576 | 388.214 | 416.378 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 396.547 | 390.413 | 399.130 | 384.931 | 386.147 | 406.436 | 406.920 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 396.491 | 390.316 | 399.340 | 391.288 | 396.688 | 410.509 | 414.637 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 440.723 | 444.719 | 438.520 | 420.853 | 436.901 | 448.615 | 455.149 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 70.530 | 63.650 | 70.362 | 63.874 | 69.000 | 77.277 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 68.072 | 61.319 | 68.235 | 61.128 | 65.658 | 72.725 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 68.958 | 61.737 | 68.679 | 61.331 | 66.017 | 74.340 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 68.579 | 61.005 | 68.431 | 61.245 | 65.771 | 72.749 | — |
