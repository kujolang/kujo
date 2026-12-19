| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 6/36 | 29/36 | 5/36 | 24/36 |
| Synthetic cold | 1/36 | 17/36 | 2/36 | 11/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 24/36 | 32/36 | 23/36 | 30/36 |
| Production cold | 3/36 | 24/36 | 2/36 | 20/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 0/8 | 5/8 | 2/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.902 | 1.105 | 1.923 | 1.083 | 1.015 | 3.523 | — |
| Synthetic warm | kujo-source | all | 1 | 1.513 | 0.800 | 1.570 | 0.802 | 0.797 | 1.881 | 0.914 |
| Synthetic warm | kujo-source | extension | 1 | 1.480 | 0.785 | 1.573 | 0.824 | 0.828 | 2.048 | 0.976 |
| Synthetic warm | kujo-source | regex | 1 | 1.407 | 0.780 | 1.582 | 0.780 | 0.834 | 1.887 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.457 | 0.810 | 1.626 | 0.793 | 0.850 | 2.310 | 0.939 |
| Synthetic warm | kujo-source | sorted | 1 | 2.627 | 1.874 | 2.772 | 1.962 | 1.918 | 3.028 | 1.911 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.409 | 0.770 | 1.555 | 0.738 | 0.866 | 1.754 | 0.877 |
| Synthetic warm | kujo-source | first | 1 | 1.320 | 0.654 | 1.470 | 0.678 | 0.677 | 1.553 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.215 | 0.591 | 1.373 | 0.648 | 0.643 | 1.040 | — |
| Synthetic warm | kujo-source | default | 8 | 2.235 | 1.464 | 2.322 | 1.361 | 1.355 | 5.696 | — |
| Synthetic warm | kujo-source | all | 8 | 1.926 | 1.187 | 2.088 | 1.198 | 1.165 | 3.461 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.968 | 1.156 | 2.087 | 1.176 | 1.211 | 3.442 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.071 | 1.121 | 2.085 | 1.170 | 1.207 | 4.257 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.872 | 1.253 | 2.164 | 1.252 | 1.233 | 4.509 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.100 | 2.356 | 3.271 | 2.349 | 2.318 | 4.474 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 2.079 | 1.285 | 2.118 | 1.186 | 1.265 | 3.202 | — |
| Synthetic warm | kujo-source | first | 8 | 1.301 | 0.675 | 1.498 | 0.668 | 0.693 | 2.705 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.137 | 0.622 | 1.286 | 0.628 | 0.626 | 0.999 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.364 | 2.576 | 3.428 | 2.483 | 2.741 | 7.972 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.611 | 7.805 | 8.953 | 7.909 | 8.739 | 18.749 | 11.190 |
| Synthetic warm | generated-30000 | extension | 1 | 8.265 | 7.380 | 8.546 | 7.378 | 7.957 | 17.255 | 16.970 |
| Synthetic warm | generated-30000 | regex | 1 | 8.108 | 7.364 | 8.308 | 7.346 | 8.844 | 17.721 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 37.526 | 36.162 | 37.216 | 36.391 | 38.522 | 62.268 | 39.355 |
| Synthetic warm | generated-30000 | sorted | 1 | 15.647 | 14.590 | 15.479 | 14.395 | 15.819 | 24.473 | 16.577 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.676 | 6.847 | 8.039 | 6.925 | 8.092 | 14.260 | 14.186 |
| Synthetic warm | generated-30000 | first | 1 | 1.383 | 0.676 | 1.470 | 0.674 | 0.684 | 1.612 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.208 | 0.632 | 1.337 | 0.643 | 0.637 | 1.068 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.897 | 2.042 | 3.013 | 2.111 | 2.171 | 8.043 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.238 | 4.442 | 5.485 | 4.491 | 5.096 | 10.738 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.956 | 4.109 | 5.193 | 4.097 | 4.598 | 11.484 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.040 | 4.257 | 5.155 | 4.232 | 4.883 | 11.668 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 12.565 | 11.921 | 12.942 | 11.670 | 12.558 | 23.572 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.983 | 11.272 | 11.941 | 10.749 | 11.987 | 17.306 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.800 | 3.852 | 4.884 | 3.829 | 4.416 | 9.344 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.379 | 0.675 | 1.495 | 0.684 | 0.717 | 2.729 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.208 | 0.607 | 1.356 | 0.659 | 0.639 | 1.056 | — |
| Synthetic cold | kujo-source | default | 1 | 23.205 | 14.856 | 24.606 | 16.930 | 13.889 | 22.542 | — |
| Synthetic cold | kujo-source | all | 1 | 17.481 | 10.962 | 17.830 | 10.953 | 10.695 | 15.912 | 19.600 |
| Synthetic cold | kujo-source | extension | 1 | 18.083 | 10.640 | 18.327 | 10.888 | 10.386 | 16.661 | 20.492 |
| Synthetic cold | kujo-source | regex | 1 | 18.575 | 11.149 | 19.015 | 11.350 | 10.592 | 16.573 | — |
| Synthetic cold | kujo-source | metadata | 1 | 18.261 | 11.148 | 19.447 | 11.356 | 11.103 | 18.048 | 20.435 |
| Synthetic cold | kujo-source | sorted | 1 | 36.667 | 36.614 | 36.664 | 36.466 | 35.753 | 36.324 | 34.890 |
| Synthetic cold | kujo-source | traversal-only | 1 | 17.995 | 10.556 | 18.794 | 11.355 | 10.688 | 16.562 | 20.673 |
| Synthetic cold | kujo-source | first | 1 | 15.957 | 9.127 | 16.466 | 9.557 | 9.015 | 14.093 | — |
| Synthetic cold | kujo-source | startup | 1 | 11.519 | 7.653 | 12.528 | 8.031 | 8.223 | 12.445 | — |
| Synthetic cold | kujo-source | default | 8 | 22.594 | 14.058 | 23.303 | 14.675 | 12.923 | 24.431 | — |
| Synthetic cold | kujo-source | all | 8 | 17.648 | 10.363 | 18.390 | 10.987 | 10.373 | 18.389 | — |
| Synthetic cold | kujo-source | extension | 8 | 18.587 | 9.982 | 17.696 | 10.675 | 10.089 | 17.954 | — |
| Synthetic cold | kujo-source | regex | 8 | 18.680 | 10.963 | 18.424 | 10.728 | 9.956 | 17.704 | — |
| Synthetic cold | kujo-source | metadata | 8 | 17.163 | 9.786 | 17.304 | 10.144 | 9.855 | 17.890 | — |
| Synthetic cold | kujo-source | sorted | 8 | 36.315 | 35.728 | 35.367 | 35.995 | 35.886 | 35.315 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 18.238 | 10.245 | 18.794 | 11.133 | 10.372 | 17.726 | — |
| Synthetic cold | kujo-source | first | 8 | 16.981 | 9.120 | 18.096 | 10.491 | 9.328 | 15.850 | — |
| Synthetic cold | kujo-source | startup | 8 | 12.242 | 8.077 | 13.667 | 8.591 | 8.356 | 13.457 | — |
| Synthetic cold | generated-30000 | default | 1 | 49.166 | 38.839 | 48.023 | 36.218 | 37.237 | 48.645 | — |
| Synthetic cold | generated-30000 | all | 1 | 80.435 | 70.876 | 75.850 | 76.160 | 74.962 | 87.227 | 85.209 |
| Synthetic cold | generated-30000 | extension | 1 | 75.514 | 66.524 | 75.659 | 68.472 | 67.441 | 80.397 | 88.338 |
| Synthetic cold | generated-30000 | regex | 1 | 73.757 | 72.221 | 74.555 | 66.369 | 69.594 | 82.691 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 152.554 | 141.667 | 148.762 | 141.766 | 142.516 | 180.813 | 152.092 |
| Synthetic cold | generated-30000 | sorted | 1 | 90.958 | 95.076 | 93.259 | 94.122 | 101.725 | 105.901 | 94.562 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 73.470 | 66.444 | 72.520 | 66.657 | 67.696 | 76.671 | 81.921 |
| Synthetic cold | generated-30000 | first | 1 | 16.251 | 8.807 | 16.394 | 9.345 | 9.508 | 17.274 | — |
| Synthetic cold | generated-30000 | startup | 1 | 11.897 | 7.752 | 12.505 | 7.873 | 8.711 | 12.816 | — |
| Synthetic cold | generated-30000 | default | 8 | 28.859 | 21.205 | 29.097 | 20.392 | 20.336 | 32.413 | — |
| Synthetic cold | generated-30000 | all | 8 | 26.684 | 18.776 | 25.669 | 19.044 | 18.583 | 29.311 | — |
| Synthetic cold | generated-30000 | extension | 8 | 26.504 | 21.585 | 25.981 | 18.861 | 19.039 | 30.366 | — |
| Synthetic cold | generated-30000 | regex | 8 | 28.681 | 20.829 | 29.984 | 20.994 | 20.246 | 32.307 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 57.067 | 48.101 | 55.890 | 48.025 | 47.934 | 65.880 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.547 | 46.983 | 47.719 | 47.244 | 46.469 | 52.044 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 29.920 | 20.428 | 28.702 | 21.029 | 20.355 | 30.879 | — |
| Synthetic cold | generated-30000 | first | 8 | 16.848 | 9.704 | 17.695 | 9.601 | 9.618 | 17.264 | — |
| Synthetic cold | generated-30000 | startup | 8 | 12.043 | 7.554 | 12.832 | 8.238 | 8.388 | 12.911 | — |
| Million entries warm | generated-1000000 | default | 1 | 54.764 | 54.315 | 54.934 | 54.462 | 61.169 | 175.739 | — |
| Million entries warm | generated-1000000 | all | 1 | 241.245 | 240.730 | 241.697 | 240.461 | 270.945 | 535.866 | 340.399 |
| Million entries warm | generated-1000000 | extension | 1 | 230.205 | 229.248 | 230.031 | 228.643 | 244.801 | 487.829 | 533.440 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 217.067 | 216.967 | 219.609 | 236.846 | 248.768 | 402.999 | 443.786 |
| Million entries warm | generated-1000000 | default | 8 | 24.396 | 23.575 | 24.734 | 23.575 | 27.650 | 78.735 | — |
| Million entries warm | generated-1000000 | all | 8 | 224.442 | 224.069 | 106.033 | 117.997 | 120.105 | 224.353 | — |
| Million entries warm | generated-1000000 | extension | 8 | 94.589 | 93.184 | 94.320 | 93.844 | 104.084 | 192.646 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.760 | 87.852 | 89.597 | 86.710 | 102.863 | 162.627 | — |
| Production warm | linux-6.12 | default | 1 | 46.157 | 50.199 | 50.977 | 49.324 | 57.080 | 95.755 | — |
| Production warm | linux-6.12 | all | 1 | 52.058 | 54.355 | 58.859 | 59.579 | 48.576 | 96.758 | 80.472 |
| Production warm | linux-6.12 | extension | 1 | 35.576 | 34.537 | 35.604 | 35.259 | 37.104 | 60.329 | 73.912 |
| Production warm | linux-6.12 | regex | 1 | 36.170 | 35.389 | 35.978 | 35.137 | 40.477 | 62.729 | — |
| Production warm | linux-6.12 | metadata | 1 | 119.169 | 118.725 | 120.318 | 119.001 | 125.813 | 227.895 | 140.633 |
| Production warm | linux-6.12 | sorted | 1 | 52.186 | 51.626 | 52.556 | 51.417 | 55.799 | 93.548 | 70.281 |
| Production warm | linux-6.12 | traversal-only | 1 | 34.821 | 34.009 | 35.063 | 34.635 | 38.417 | 58.946 | 66.609 |
| Production warm | linux-6.12 | first | 1 | 1.204 | 0.677 | 1.272 | 0.650 | 0.674 | 1.415 | — |
| Production warm | linux-6.12 | startup | 1 | 1.061 | 0.624 | 1.186 | 0.617 | 0.615 | 0.958 | — |
| Production warm | linux-6.12 | default | 8 | 16.426 | 15.661 | 17.218 | 16.057 | 17.710 | 35.168 | — |
| Production warm | linux-6.12 | all | 8 | 14.745 | 14.876 | 15.220 | 14.595 | 16.339 | 29.434 | — |
| Production warm | linux-6.12 | extension | 8 | 13.146 | 12.512 | 13.377 | 12.514 | 14.441 | 25.973 | — |
| Production warm | linux-6.12 | regex | 8 | 13.794 | 12.780 | 13.637 | 12.579 | 15.781 | 28.644 | — |
| Production warm | linux-6.12 | metadata | 8 | 37.795 | 37.435 | 37.771 | 36.817 | 40.639 | 72.685 | — |
| Production warm | linux-6.12 | sorted | 8 | 32.916 | 31.777 | 33.505 | 32.360 | 34.645 | 45.133 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.789 | 12.063 | 12.801 | 12.022 | 14.349 | 24.007 | — |
| Production warm | linux-6.12 | first | 8 | 1.273 | 0.654 | 1.310 | 0.665 | 0.669 | 2.670 | — |
| Production warm | linux-6.12 | startup | 8 | 1.045 | 0.592 | 1.175 | 0.619 | 0.625 | 0.979 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 30.272 | 29.611 | 31.019 | 29.600 | 30.756 | 54.884 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.511 | 17.903 | 18.928 | 18.084 | 19.213 | 37.230 | 32.049 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.425 | 16.523 | 17.770 | 16.689 | 17.263 | 28.085 | 38.242 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 17.260 | 16.587 | 17.419 | 16.521 | 18.337 | 28.660 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 40.965 | 39.125 | 39.117 | 37.263 | 39.619 | 82.593 | 51.272 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 24.324 | 23.597 | 25.157 | 24.467 | 25.074 | 41.158 | 36.664 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 17.153 | 16.340 | 17.618 | 16.660 | 17.951 | 27.038 | 35.197 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.157 | 0.646 | 1.275 | 0.665 | 0.645 | 1.414 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.082 | 0.594 | 1.155 | 0.621 | 0.614 | 0.967 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 13.221 | 12.484 | 13.351 | 12.602 | 12.767 | 25.416 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.140 | 8.619 | 9.544 | 8.475 | 9.989 | 16.490 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.328 | 7.865 | 8.683 | 7.879 | 8.808 | 15.240 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.496 | 7.689 | 8.629 | 8.580 | 9.111 | 16.059 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 14.135 | 13.272 | 14.170 | 13.560 | 15.305 | 29.287 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.608 | 14.546 | 15.262 | 15.045 | 15.722 | 21.224 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.336 | 7.564 | 8.626 | 7.782 | 8.995 | 14.599 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.218 | 0.632 | 1.353 | 0.651 | 0.650 | 2.659 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.047 | 0.606 | 1.196 | 0.614 | 0.613 | 0.991 | — |
| Production cold | linux-6.12 | default | 1 | 521.189 | 509.408 | 513.261 | 536.892 | 523.370 | 612.223 | — |
| Production cold | linux-6.12 | all | 1 | 519.481 | 510.459 | 516.414 | 512.607 | 518.535 | 556.128 | 540.012 |
| Production cold | linux-6.12 | extension | 1 | 517.278 | 493.223 | 531.311 | 499.038 | 498.655 | 549.193 | 560.646 |
| Production cold | linux-6.12 | regex | 1 | 588.907 | 556.207 | 546.564 | 525.655 | 532.008 | 573.272 | — |
| Production cold | linux-6.12 | metadata | 1 | 742.474 | 730.309 | 774.773 | 744.217 | 752.885 | 900.285 | 794.334 |
| Production cold | linux-6.12 | sorted | 1 | 621.924 | 621.742 | 616.195 | 654.829 | 615.696 | 659.714 | 640.755 |
| Production cold | linux-6.12 | traversal-only | 1 | 535.908 | 521.697 | 528.376 | 529.060 | 525.387 | 567.688 | 564.168 |
| Production cold | linux-6.12 | first | 1 | 15.259 | 8.961 | 16.174 | 9.581 | 8.989 | 14.452 | — |
| Production cold | linux-6.12 | startup | 1 | 11.014 | 7.246 | 12.505 | 8.060 | 8.190 | 12.415 | — |
| Production cold | linux-6.12 | default | 8 | 98.854 | 90.800 | 98.553 | 91.640 | 92.294 | 118.150 | — |
| Production cold | linux-6.12 | all | 8 | 95.510 | 91.980 | 97.531 | 89.237 | 89.575 | 108.471 | — |
| Production cold | linux-6.12 | extension | 8 | 95.906 | 87.631 | 96.427 | 88.398 | 88.283 | 103.437 | — |
| Production cold | linux-6.12 | regex | 8 | 97.613 | 88.716 | 96.760 | 89.089 | 89.189 | 104.619 | — |
| Production cold | linux-6.12 | metadata | 8 | 152.887 | 147.528 | 153.205 | 146.932 | 147.989 | 194.204 | — |
| Production cold | linux-6.12 | sorted | 8 | 119.110 | 112.562 | 119.894 | 113.877 | 114.045 | 130.481 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 95.660 | 87.646 | 96.135 | 88.353 | 87.530 | 102.181 | — |
| Production cold | linux-6.12 | first | 8 | 15.485 | 9.067 | 16.159 | 9.279 | 8.962 | 15.259 | — |
| Production cold | linux-6.12 | startup | 8 | 11.231 | 7.535 | 12.885 | 8.014 | 8.552 | 13.701 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 435.801 | 436.369 | 440.057 | 446.150 | 439.610 | 459.365 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 419.989 | 409.366 | 414.455 | 404.298 | 407.847 | 440.703 | 432.394 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 420.515 | 421.482 | 414.741 | 418.421 | 412.287 | 423.188 | 447.046 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 424.207 | 409.752 | 415.794 | 403.357 | 408.716 | 426.321 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 460.200 | 451.536 | 470.734 | 457.436 | 453.395 | 509.167 | 483.074 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 449.533 | 436.366 | 438.055 | 429.891 | 430.751 | 441.447 | 442.732 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 430.897 | 423.666 | 424.343 | 418.689 | 415.603 | 435.356 | 445.582 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 15.927 | 9.096 | 16.165 | 9.435 | 9.116 | 14.595 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 11.669 | 7.528 | 12.802 | 8.392 | 9.108 | 13.431 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 90.645 | 80.712 | 90.025 | 81.003 | 79.818 | 94.097 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 78.326 | 71.096 | 78.147 | 72.028 | 72.711 | 81.977 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 77.216 | 70.421 | 78.286 | 71.573 | 71.387 | 81.642 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 78.085 | 71.063 | 79.310 | 71.571 | 72.256 | 82.519 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 90.840 | 83.169 | 90.934 | 81.816 | 84.418 | 105.940 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 93.658 | 86.477 | 94.075 | 87.170 | 88.330 | 97.498 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 77.934 | 70.602 | 78.744 | 71.206 | 71.761 | 81.136 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 15.789 | 9.112 | 15.951 | 9.558 | 9.079 | 15.971 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 11.319 | 7.584 | 12.396 | 8.088 | 8.471 | 12.748 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 12.478 | 11.682 | 12.732 | 11.684 | 13.465 | 25.738 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 12.031 | 11.205 | 12.002 | 10.998 | 12.376 | 25.143 | 21.932 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 12.350 | 11.505 | 12.257 | 11.253 | 12.686 | 25.878 | 25.158 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.406 | 10.619 | 11.889 | 10.702 | 12.123 | 18.595 | 23.428 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.327 | 6.667 | 7.556 | 6.662 | 9.584 | 13.582 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.108 | 6.458 | 7.475 | 6.296 | 9.090 | 12.575 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.139 | 6.269 | 7.356 | 6.470 | 9.061 | 13.637 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.575 | 5.890 | 6.804 | 5.850 | 8.776 | 11.697 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 491.011 | 473.510 | 468.783 | 458.898 | 458.522 | 478.399 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 471.687 | 447.074 | 487.408 | 460.896 | 433.668 | 470.658 | 464.044 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 442.913 | 431.349 | 427.198 | 419.908 | 440.276 | 453.608 | 444.389 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 434.312 | 433.847 | 424.247 | 407.817 | 424.425 | 450.157 | 457.163 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 72.026 | 64.302 | 72.676 | 65.166 | 70.293 | 80.234 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 70.201 | 62.374 | 70.693 | 63.981 | 67.541 | 75.169 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 71.419 | 63.218 | 69.619 | 63.570 | 67.084 | 76.691 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 69.201 | 62.105 | 72.973 | 63.746 | 68.451 | 74.802 | — |
