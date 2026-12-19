| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 5/36 | 31/36 | 7/36 | 31/36 |
| Synthetic cold | 0/36 | 23/36 | 0/36 | 13/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 26/36 | 34/36 | 27/36 | 36/36 |
| Production cold | 6/36 | 29/36 | 3/36 | 23/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 1/8 | 6/8 | 1/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.809 | 1.079 | 1.687 | 1.029 | 0.999 | 3.394 | — |
| Synthetic warm | kujo-source | all | 1 | 1.323 | 0.780 | 1.283 | 0.753 | 0.775 | 1.785 | 0.894 |
| Synthetic warm | kujo-source | extension | 1 | 1.380 | 0.763 | 1.346 | 0.756 | 0.809 | 2.005 | 0.945 |
| Synthetic warm | kujo-source | regex | 1 | 1.269 | 0.762 | 1.249 | 0.733 | 0.793 | 1.780 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.410 | 0.835 | 1.374 | 0.811 | 0.882 | 2.195 | 0.986 |
| Synthetic warm | kujo-source | sorted | 1 | 2.459 | 1.876 | 2.447 | 1.856 | 1.896 | 2.890 | 1.886 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.255 | 0.717 | 1.240 | 0.733 | 0.833 | 1.574 | 0.864 |
| Synthetic warm | kujo-source | first | 1 | 1.165 | 0.653 | 1.144 | 0.616 | 0.671 | 1.421 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.070 | 0.588 | 1.062 | 0.627 | 0.625 | 0.968 | — |
| Synthetic warm | kujo-source | default | 8 | 1.951 | 1.374 | 2.017 | 1.352 | 1.286 | 5.519 | — |
| Synthetic warm | kujo-source | all | 8 | 1.853 | 1.167 | 1.733 | 1.162 | 1.130 | 4.169 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.854 | 1.106 | 1.726 | 1.136 | 1.227 | 4.182 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.790 | 1.092 | 1.770 | 1.111 | 1.244 | 4.146 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.841 | 1.180 | 1.814 | 1.141 | 1.260 | 3.497 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.917 | 2.229 | 2.947 | 2.334 | 2.248 | 5.244 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.786 | 1.158 | 1.777 | 1.082 | 1.205 | 4.051 | — |
| Synthetic warm | kujo-source | first | 8 | 1.200 | 0.662 | 1.215 | 0.660 | 0.690 | 1.888 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.071 | 0.619 | 1.068 | 0.585 | 0.636 | 0.976 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.165 | 2.475 | 3.093 | 2.433 | 2.660 | 7.776 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.268 | 7.707 | 8.435 | 7.660 | 8.535 | 18.570 | 10.967 |
| Synthetic warm | generated-30000 | extension | 1 | 7.929 | 7.152 | 7.890 | 7.109 | 7.653 | 16.983 | 16.785 |
| Synthetic warm | generated-30000 | regex | 1 | 7.963 | 7.252 | 7.988 | 7.170 | 8.652 | 17.751 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 34.101 | 33.647 | 34.665 | 33.589 | 35.361 | 59.321 | 36.833 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.672 | 13.670 | 14.760 | 13.852 | 14.781 | 23.629 | 15.867 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.683 | 6.864 | 7.575 | 6.862 | 8.015 | 14.003 | 14.200 |
| Synthetic warm | generated-30000 | first | 1 | 1.311 | 0.647 | 1.200 | 0.635 | 0.653 | 1.548 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.147 | 0.596 | 1.151 | 0.604 | 0.658 | 0.997 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.729 | 2.036 | 2.673 | 1.967 | 2.367 | 6.318 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.115 | 4.560 | 5.107 | 4.381 | 4.853 | 11.085 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.870 | 4.057 | 4.664 | 4.043 | 4.390 | 10.598 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.065 | 4.239 | 4.820 | 4.030 | 4.863 | 11.177 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 10.938 | 9.984 | 10.403 | 9.336 | 10.573 | 22.631 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.404 | 10.589 | 11.419 | 10.692 | 11.362 | 17.456 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.680 | 3.986 | 4.590 | 3.774 | 4.437 | 9.535 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.369 | 0.683 | 1.311 | 0.639 | 0.676 | 3.112 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.209 | 0.604 | 1.213 | 0.601 | 0.645 | 1.043 | — |
| Synthetic cold | kujo-source | default | 1 | 23.078 | 13.303 | 21.722 | 15.315 | 11.987 | 21.004 | — |
| Synthetic cold | kujo-source | all | 1 | 19.297 | 10.952 | 18.305 | 10.628 | 10.007 | 15.996 | 15.343 |
| Synthetic cold | kujo-source | extension | 1 | 20.380 | 10.987 | 18.395 | 11.795 | 11.333 | 18.664 | 19.372 |
| Synthetic cold | kujo-source | regex | 1 | 21.459 | 12.150 | 19.132 | 12.306 | 10.787 | 18.420 | — |
| Synthetic cold | kujo-source | metadata | 1 | 20.376 | 12.533 | 20.138 | 13.263 | 12.030 | 19.930 | 19.120 |
| Synthetic cold | kujo-source | sorted | 1 | 33.246 | 32.797 | 33.181 | 33.873 | 33.073 | 32.988 | 32.365 |
| Synthetic cold | kujo-source | traversal-only | 1 | 19.564 | 11.436 | 19.557 | 12.099 | 12.355 | 18.471 | 20.152 |
| Synthetic cold | kujo-source | first | 1 | 17.454 | 9.246 | 16.891 | 10.053 | 9.336 | 15.752 | — |
| Synthetic cold | kujo-source | startup | 1 | 12.361 | 8.596 | 13.254 | 7.487 | 8.703 | 13.377 | — |
| Synthetic cold | kujo-source | default | 8 | 23.553 | 14.566 | 23.928 | 15.237 | 14.388 | 23.989 | — |
| Synthetic cold | kujo-source | all | 8 | 17.610 | 9.610 | 17.675 | 10.882 | 10.652 | 16.630 | — |
| Synthetic cold | kujo-source | extension | 8 | 17.687 | 9.645 | 18.064 | 10.285 | 10.490 | 18.842 | — |
| Synthetic cold | kujo-source | regex | 8 | 17.982 | 10.038 | 17.885 | 10.490 | 9.541 | 17.508 | — |
| Synthetic cold | kujo-source | metadata | 8 | 17.567 | 9.862 | 17.868 | 10.255 | 9.932 | 18.601 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.879 | 33.009 | 33.347 | 32.737 | 32.408 | 32.380 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 17.773 | 9.854 | 17.495 | 10.072 | 9.878 | 16.710 | — |
| Synthetic cold | kujo-source | first | 8 | 15.776 | 8.656 | 15.419 | 9.292 | 8.822 | 15.139 | — |
| Synthetic cold | kujo-source | startup | 8 | 12.322 | 7.796 | 11.400 | 7.523 | 8.469 | 12.591 | — |
| Synthetic cold | generated-30000 | default | 1 | 43.067 | 33.559 | 41.835 | 34.418 | 33.075 | 45.244 | — |
| Synthetic cold | generated-30000 | all | 1 | 70.212 | 62.312 | 70.613 | 63.002 | 63.905 | 81.265 | 73.676 |
| Synthetic cold | generated-30000 | extension | 1 | 73.751 | 67.043 | 75.392 | 68.439 | 72.412 | 84.721 | 86.598 |
| Synthetic cold | generated-30000 | regex | 1 | 73.091 | 65.741 | 73.383 | 65.571 | 63.420 | 78.999 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 151.090 | 142.122 | 142.670 | 138.424 | 139.231 | 172.491 | 152.164 |
| Synthetic cold | generated-30000 | sorted | 1 | 89.096 | 82.963 | 87.153 | 83.149 | 85.511 | 94.170 | 83.275 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 68.414 | 61.454 | 68.747 | 61.177 | 62.661 | 75.239 | 76.933 |
| Synthetic cold | generated-30000 | first | 1 | 15.755 | 8.632 | 15.582 | 9.908 | 8.718 | 14.930 | — |
| Synthetic cold | generated-30000 | startup | 1 | 11.744 | 7.276 | 11.303 | 7.414 | 8.470 | 12.077 | — |
| Synthetic cold | generated-30000 | default | 8 | 27.930 | 19.066 | 27.700 | 18.863 | 18.478 | 28.918 | — |
| Synthetic cold | generated-30000 | all | 8 | 26.467 | 18.653 | 26.448 | 19.483 | 18.959 | 28.639 | — |
| Synthetic cold | generated-30000 | extension | 8 | 26.939 | 19.043 | 26.728 | 19.468 | 18.739 | 30.197 | — |
| Synthetic cold | generated-30000 | regex | 8 | 27.482 | 19.520 | 27.451 | 19.508 | 19.123 | 30.160 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 53.538 | 45.924 | 54.103 | 46.508 | 47.491 | 64.540 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 44.019 | 42.505 | 43.883 | 42.279 | 43.138 | 48.274 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 26.848 | 18.451 | 26.441 | 19.249 | 18.569 | 27.229 | — |
| Synthetic cold | generated-30000 | first | 8 | 15.998 | 8.727 | 15.452 | 9.132 | 8.960 | 15.207 | — |
| Synthetic cold | generated-30000 | startup | 8 | 11.684 | 7.383 | 11.057 | 7.235 | 8.175 | 12.372 | — |
| Million entries warm | generated-1000000 | default | 1 | 54.473 | 53.938 | 55.213 | 54.430 | 61.688 | 171.052 | — |
| Million entries warm | generated-1000000 | all | 1 | 241.192 | 241.978 | 243.374 | 242.196 | 270.492 | 540.290 | 340.925 |
| Million entries warm | generated-1000000 | extension | 1 | 230.802 | 229.327 | 229.902 | 228.907 | 245.774 | 488.968 | 536.658 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 216.911 | 216.633 | 218.871 | 217.339 | 248.208 | 405.046 | 444.960 |
| Million entries warm | generated-1000000 | default | 8 | 24.634 | 24.001 | 24.785 | 24.217 | 27.831 | 79.608 | — |
| Million entries warm | generated-1000000 | all | 8 | 220.596 | 192.961 | 106.023 | 105.617 | 119.743 | 207.479 | — |
| Million entries warm | generated-1000000 | extension | 8 | 94.248 | 94.990 | 95.606 | 94.404 | 104.680 | 193.630 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.080 | 88.571 | 89.069 | 88.548 | 103.762 | 160.964 | — |
| Production warm | linux-6.12 | default | 1 | 41.182 | 40.588 | 41.307 | 40.818 | 43.196 | 87.253 | — |
| Production warm | linux-6.12 | all | 1 | 36.930 | 36.018 | 36.842 | 36.501 | 40.726 | 79.797 | 56.763 |
| Production warm | linux-6.12 | extension | 1 | 35.746 | 35.655 | 36.137 | 35.219 | 37.077 | 60.621 | 73.658 |
| Production warm | linux-6.12 | regex | 1 | 35.448 | 35.224 | 35.063 | 34.697 | 39.730 | 62.112 | — |
| Production warm | linux-6.12 | metadata | 1 | 117.726 | 117.212 | 118.040 | 117.726 | 124.003 | 224.647 | 138.480 |
| Production warm | linux-6.12 | sorted | 1 | 52.471 | 51.751 | 52.548 | 51.475 | 55.177 | 92.341 | 69.722 |
| Production warm | linux-6.12 | traversal-only | 1 | 34.834 | 34.346 | 34.776 | 34.067 | 38.292 | 58.756 | 66.712 |
| Production warm | linux-6.12 | first | 1 | 1.255 | 0.666 | 1.228 | 0.636 | 0.684 | 1.453 | — |
| Production warm | linux-6.12 | startup | 1 | 1.124 | 0.610 | 1.084 | 0.597 | 0.637 | 1.030 | — |
| Production warm | linux-6.12 | default | 8 | 17.134 | 16.720 | 16.926 | 16.227 | 17.985 | 36.220 | — |
| Production warm | linux-6.12 | all | 8 | 15.483 | 14.704 | 15.105 | 14.584 | 17.026 | 29.650 | — |
| Production warm | linux-6.12 | extension | 8 | 13.476 | 12.648 | 13.431 | 12.662 | 14.824 | 26.792 | — |
| Production warm | linux-6.12 | regex | 8 | 13.517 | 12.662 | 13.658 | 12.637 | 15.559 | 27.639 | — |
| Production warm | linux-6.12 | metadata | 8 | 37.597 | 36.785 | 37.339 | 36.368 | 40.537 | 72.582 | — |
| Production warm | linux-6.12 | sorted | 8 | 33.393 | 32.419 | 33.073 | 31.290 | 35.160 | 44.967 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 15.397 | 14.542 | 15.079 | 13.900 | 16.869 | 27.042 | — |
| Production warm | linux-6.12 | first | 8 | 1.286 | 0.668 | 1.301 | 0.711 | 0.723 | 2.746 | — |
| Production warm | linux-6.12 | startup | 8 | 1.126 | 0.608 | 1.102 | 0.591 | 0.612 | 0.979 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 31.610 | 30.760 | 31.101 | 30.345 | 31.257 | 55.563 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.531 | 18.121 | 18.748 | 17.908 | 19.409 | 37.322 | 32.007 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.404 | 16.750 | 17.520 | 16.684 | 17.534 | 27.848 | 38.224 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.024 | 16.435 | 17.140 | 16.386 | 18.214 | 28.368 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 47.134 | 45.956 | 51.158 | 49.916 | 51.959 | 94.242 | 61.683 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 24.272 | 23.683 | 24.412 | 23.533 | 24.594 | 41.591 | 36.148 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.439 | 16.573 | 17.502 | 16.581 | 17.835 | 27.241 | 35.206 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.150 | 0.650 | 1.137 | 0.630 | 0.633 | 1.434 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.048 | 0.598 | 1.040 | 0.598 | 0.616 | 0.964 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.206 | 12.396 | 13.307 | 12.427 | 12.912 | 25.288 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.013 | 8.343 | 9.008 | 8.321 | 9.524 | 15.876 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.263 | 7.551 | 8.393 | 7.748 | 8.469 | 15.065 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.802 | 7.775 | 8.549 | 7.818 | 8.834 | 15.434 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.842 | 13.321 | 14.280 | 13.285 | 14.519 | 28.137 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.142 | 14.731 | 15.242 | 15.015 | 15.409 | 21.830 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.248 | 7.793 | 8.385 | 7.519 | 8.689 | 13.602 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.203 | 0.651 | 1.174 | 0.636 | 0.644 | 2.441 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.067 | 0.596 | 1.070 | 0.586 | 0.631 | 0.972 | — |
| Production cold | linux-6.12 | default | 1 | 521.784 | 526.396 | 549.436 | 518.168 | 526.043 | 621.448 | — |
| Production cold | linux-6.12 | all | 1 | 573.893 | 574.132 | 602.843 | 559.913 | 586.517 | 618.060 | 612.345 |
| Production cold | linux-6.12 | extension | 1 | 525.245 | 522.042 | 592.777 | 568.589 | 524.832 | 558.962 | 610.218 |
| Production cold | linux-6.12 | regex | 1 | 506.630 | 498.200 | 496.307 | 485.644 | 512.206 | 533.475 | — |
| Production cold | linux-6.12 | metadata | 1 | 660.384 | 655.809 | 700.174 | 700.298 | 663.355 | 798.980 | 680.812 |
| Production cold | linux-6.12 | sorted | 1 | 519.985 | 506.837 | 513.621 | 515.251 | 510.075 | 545.391 | 520.755 |
| Production cold | linux-6.12 | traversal-only | 1 | 483.219 | 485.001 | 502.220 | 493.532 | 488.328 | 518.426 | 540.790 |
| Production cold | linux-6.12 | first | 1 | 15.691 | 8.994 | 15.817 | 9.210 | 8.978 | 14.155 | — |
| Production cold | linux-6.12 | startup | 1 | 11.742 | 7.526 | 11.276 | 7.558 | 8.271 | 12.185 | — |
| Production cold | linux-6.12 | default | 8 | 94.560 | 85.264 | 94.329 | 87.166 | 87.916 | 113.233 | — |
| Production cold | linux-6.12 | all | 8 | 93.425 | 85.839 | 91.613 | 84.387 | 87.015 | 100.956 | — |
| Production cold | linux-6.12 | extension | 8 | 94.194 | 84.799 | 93.223 | 85.391 | 85.783 | 99.794 | — |
| Production cold | linux-6.12 | regex | 8 | 97.561 | 88.596 | 93.835 | 86.613 | 91.285 | 104.126 | — |
| Production cold | linux-6.12 | metadata | 8 | 150.454 | 144.026 | 149.978 | 142.717 | 146.343 | 193.176 | — |
| Production cold | linux-6.12 | sorted | 8 | 123.235 | 111.140 | 122.598 | 114.584 | 113.751 | 129.619 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 92.856 | 83.641 | 93.154 | 83.905 | 85.315 | 98.388 | — |
| Production cold | linux-6.12 | first | 8 | 15.569 | 8.647 | 15.137 | 9.195 | 9.093 | 14.957 | — |
| Production cold | linux-6.12 | startup | 8 | 11.768 | 7.621 | 11.459 | 7.416 | 8.373 | 12.557 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 435.710 | 414.812 | 419.254 | 419.053 | 414.513 | 449.516 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 391.505 | 384.161 | 396.309 | 383.815 | 389.958 | 404.395 | 416.531 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 399.558 | 384.032 | 393.656 | 393.953 | 385.318 | 401.734 | 433.620 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 412.548 | 410.224 | 393.752 | 388.161 | 395.979 | 415.287 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 443.360 | 425.674 | 435.800 | 443.320 | 454.344 | 496.238 | 451.425 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 424.217 | 408.830 | 420.424 | 410.412 | 414.321 | 427.382 | 411.402 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 400.335 | 406.717 | 403.383 | 392.422 | 388.764 | 403.996 | 431.059 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 15.599 | 8.871 | 15.245 | 9.254 | 8.806 | 14.354 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 11.459 | 7.306 | 11.158 | 7.457 | 8.331 | 12.360 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 85.988 | 76.849 | 85.084 | 76.880 | 75.674 | 92.571 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 75.563 | 69.554 | 76.423 | 68.656 | 71.585 | 79.864 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 80.192 | 71.107 | 78.969 | 73.498 | 73.576 | 81.742 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 77.130 | 69.302 | 77.560 | 69.716 | 71.280 | 79.693 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 88.794 | 84.097 | 91.350 | 85.074 | 85.716 | 108.608 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 93.010 | 86.926 | 93.420 | 85.965 | 87.642 | 97.358 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 79.435 | 72.833 | 78.473 | 71.519 | 73.971 | 82.711 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 16.954 | 9.079 | 15.789 | 9.500 | 9.199 | 15.831 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 11.814 | 7.511 | 11.583 | 7.782 | 8.995 | 12.757 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 15.070 | 14.737 | 15.054 | 13.998 | 16.167 | 29.890 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 16.191 | 15.395 | 16.025 | 15.273 | 16.671 | 30.095 | 25.768 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 12.714 | 12.526 | 13.150 | 12.663 | 13.714 | 27.165 | 26.135 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 12.129 | 11.240 | 12.114 | 11.270 | 12.796 | 19.279 | 24.461 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.646 | 6.861 | 7.528 | 6.872 | 9.823 | 14.155 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.201 | 6.578 | 7.244 | 6.605 | 9.164 | 12.960 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.227 | 6.499 | 7.199 | 6.536 | 9.370 | 13.049 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.671 | 5.957 | 6.730 | 6.019 | 8.989 | 11.738 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 455.493 | 438.514 | 461.699 | 437.489 | 463.236 | 462.419 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 401.466 | 396.591 | 400.588 | 420.329 | 390.557 | 414.248 | 420.319 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 396.682 | 388.604 | 401.227 | 393.737 | 390.761 | 410.192 | 425.320 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 420.581 | 415.259 | 417.160 | 403.277 | 407.861 | 427.707 | 432.415 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 73.796 | 65.766 | 74.191 | 65.740 | 71.697 | 81.735 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 71.681 | 63.433 | 71.062 | 63.837 | 67.831 | 76.385 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 72.318 | 63.443 | 70.962 | 63.639 | 67.890 | 77.571 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 74.173 | 62.206 | 70.859 | 63.174 | 67.478 | 74.346 | — |
