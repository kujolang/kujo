| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 36/36 | 36/36 |
| Synthetic cold | 30/36 | 35/36 | 29/36 | 35/36 |
| Million entries warm | 7/8 | 8/8 | 7/8 | 6/8 |
| Production warm | 36/36 | 35/36 | 35/36 | 35/36 |
| Production cold | 34/36 | 31/36 | 31/36 | 33/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 8/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.974 | 0.941 | 0.944 | 0.925 | 0.948 | 3.210 | — |
| Synthetic warm | kujo-source | all | 1 | 0.734 | 0.692 | 0.715 | 0.694 | 0.767 | 1.763 | 0.910 |
| Synthetic warm | kujo-source | extension | 1 | 0.741 | 0.714 | 0.723 | 0.711 | 0.757 | 1.936 | 0.936 |
| Synthetic warm | kujo-source | regex | 1 | 0.705 | 0.662 | 0.677 | 0.645 | 0.789 | 1.733 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.816 | 0.771 | 0.810 | 0.795 | 0.854 | 2.114 | 0.926 |
| Synthetic warm | kujo-source | sorted | 1 | 1.871 | 1.888 | 1.865 | 1.849 | 1.869 | 2.827 | 1.866 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.652 | 0.648 | 0.692 | 0.663 | 0.808 | 1.542 | 0.846 |
| Synthetic warm | kujo-source | first | 1 | 0.607 | 0.603 | 0.610 | 0.603 | 0.656 | 1.405 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.574 | 0.565 | 0.593 | 0.553 | 0.600 | 0.945 | — |
| Synthetic warm | kujo-source | default | 8 | 0.945 | 0.937 | 0.949 | 0.917 | 1.304 | 4.602 | — |
| Synthetic warm | kujo-source | all | 8 | 0.729 | 0.726 | 0.728 | 0.692 | 1.105 | 3.082 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.751 | 0.722 | 0.733 | 0.714 | 1.167 | 3.375 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.690 | 0.686 | 0.702 | 0.672 | 1.153 | 4.085 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.808 | 0.803 | 0.835 | 0.795 | 1.141 | 3.418 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.864 | 1.857 | 1.831 | 1.841 | 2.205 | 4.172 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.693 | 0.687 | 0.716 | 0.679 | 1.178 | 3.929 | — |
| Synthetic warm | kujo-source | first | 8 | 0.639 | 0.593 | 0.614 | 0.574 | 0.650 | 2.777 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.590 | 0.597 | 0.593 | 0.589 | 0.597 | 0.965 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.391 | 2.401 | 2.401 | 2.373 | 2.637 | 7.447 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.441 | 7.512 | 7.473 | 7.494 | 8.305 | 18.209 | 10.696 |
| Synthetic warm | generated-30000 | extension | 1 | 7.020 | 6.936 | 7.082 | 7.091 | 7.647 | 16.275 | 16.672 |
| Synthetic warm | generated-30000 | regex | 1 | 7.048 | 7.014 | 7.067 | 7.129 | 8.487 | 16.942 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 19.942 | 19.901 | 19.879 | 20.067 | 21.762 | 46.538 | 23.105 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.349 | 13.510 | 13.314 | 13.491 | 14.299 | 22.543 | 15.491 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.508 | 6.550 | 6.631 | 6.672 | 7.806 | 13.541 | 13.956 |
| Synthetic warm | generated-30000 | first | 1 | 0.614 | 0.595 | 0.594 | 0.569 | 0.631 | 1.455 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.593 | 0.590 | 0.588 | 0.585 | 0.608 | 0.964 | — |
| Synthetic warm | generated-30000 | default | 8 | 1.966 | 1.994 | 1.982 | 2.026 | 2.249 | 6.914 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.363 | 4.358 | 4.222 | 4.214 | 4.772 | 10.864 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.891 | 3.848 | 3.884 | 3.890 | 4.356 | 9.417 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.840 | 3.840 | 3.916 | 4.008 | 4.758 | 10.703 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.149 | 8.152 | 8.156 | 8.133 | 9.201 | 19.835 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.103 | 10.281 | 10.202 | 10.022 | 10.335 | 15.363 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.554 | 3.672 | 3.603 | 3.603 | 4.076 | 8.945 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.606 | 0.597 | 0.613 | 0.586 | 0.656 | 1.982 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.579 | 0.571 | 0.581 | 0.570 | 0.600 | 0.953 | — |
| Synthetic cold | kujo-source | default | 1 | 10.708 | 9.785 | 10.593 | 10.171 | 10.497 | 18.760 | — |
| Synthetic cold | kujo-source | all | 1 | 8.472 | 8.167 | 8.002 | 7.744 | 9.255 | 14.742 | 16.377 |
| Synthetic cold | kujo-source | extension | 1 | 9.202 | 8.520 | 8.806 | 8.521 | 9.377 | 15.553 | 18.398 |
| Synthetic cold | kujo-source | regex | 1 | 8.702 | 8.125 | 8.804 | 8.144 | 9.528 | 15.804 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.235 | 8.652 | 9.266 | 8.658 | 9.694 | 16.114 | 18.005 |
| Synthetic cold | kujo-source | sorted | 1 | 32.305 | 31.913 | 32.435 | 31.610 | 31.897 | 31.601 | 29.886 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.953 | 8.453 | 9.346 | 8.759 | 9.386 | 15.273 | 18.682 |
| Synthetic cold | kujo-source | first | 1 | 7.073 | 6.706 | 7.144 | 6.704 | 7.856 | 13.271 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.177 | 6.214 | 6.364 | 6.202 | 7.184 | 11.488 | — |
| Synthetic cold | kujo-source | default | 8 | 12.051 | 11.006 | 11.960 | 11.267 | 11.574 | 21.473 | — |
| Synthetic cold | kujo-source | all | 8 | 8.332 | 7.586 | 8.397 | 7.886 | 8.986 | 15.863 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.610 | 8.090 | 8.687 | 8.136 | 8.704 | 16.264 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.062 | 7.598 | 8.257 | 7.724 | 8.766 | 16.221 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.880 | 7.962 | 8.662 | 8.045 | 8.863 | 16.752 | — |
| Synthetic cold | kujo-source | sorted | 8 | 31.328 | 30.528 | 31.892 | 31.868 | 31.660 | 31.731 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.408 | 7.967 | 8.990 | 8.277 | 8.746 | 16.039 | — |
| Synthetic cold | kujo-source | first | 8 | 7.082 | 6.586 | 7.182 | 6.731 | 7.809 | 14.329 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.283 | 6.224 | 6.484 | 6.328 | 7.281 | 11.266 | — |
| Synthetic cold | generated-30000 | default | 1 | 30.017 | 29.399 | 30.243 | 29.315 | 29.792 | 41.651 | — |
| Synthetic cold | generated-30000 | all | 1 | 52.717 | 52.911 | 52.879 | 52.413 | 54.301 | 68.740 | 64.889 |
| Synthetic cold | generated-30000 | extension | 1 | 53.065 | 52.628 | 52.733 | 52.588 | 53.588 | 67.443 | 72.545 |
| Synthetic cold | generated-30000 | regex | 1 | 52.474 | 51.579 | 52.509 | 53.353 | 54.540 | 68.619 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 118.004 | 115.545 | 116.635 | 117.248 | 120.300 | 153.747 | 129.194 |
| Synthetic cold | generated-30000 | sorted | 1 | 75.519 | 74.860 | 76.788 | 76.081 | 77.049 | 85.638 | 75.661 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 51.841 | 51.653 | 53.358 | 52.141 | 53.991 | 64.332 | 69.336 |
| Synthetic cold | generated-30000 | first | 1 | 7.034 | 6.634 | 7.070 | 6.760 | 7.855 | 13.439 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.391 | 6.093 | 6.456 | 6.263 | 7.309 | 11.411 | — |
| Synthetic cold | generated-30000 | default | 8 | 16.150 | 15.610 | 16.178 | 15.788 | 16.004 | 26.339 | — |
| Synthetic cold | generated-30000 | all | 8 | 16.080 | 15.583 | 16.218 | 15.752 | 16.617 | 26.769 | — |
| Synthetic cold | generated-30000 | extension | 8 | 16.171 | 15.779 | 16.373 | 15.841 | 16.416 | 27.310 | — |
| Synthetic cold | generated-30000 | regex | 8 | 15.853 | 15.281 | 15.821 | 15.535 | 16.826 | 28.573 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 41.443 | 40.616 | 41.062 | 40.630 | 42.783 | 60.049 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.891 | 39.769 | 39.215 | 39.300 | 41.353 | 45.618 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 15.840 | 15.352 | 16.223 | 15.812 | 16.790 | 26.440 | — |
| Synthetic cold | generated-30000 | first | 8 | 6.955 | 6.607 | 7.378 | 6.647 | 8.040 | 14.443 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.421 | 6.233 | 6.457 | 6.245 | 7.432 | 11.560 | — |
| Million entries warm | generated-1000000 | default | 1 | 49.367 | 49.508 | 50.028 | 71.717 | 56.887 | 172.680 | — |
| Million entries warm | generated-1000000 | all | 1 | 223.167 | 225.331 | 225.164 | 226.053 | 251.484 | 527.250 | 327.316 |
| Million entries warm | generated-1000000 | extension | 1 | 201.512 | 204.029 | 206.202 | 206.923 | 224.350 | 471.160 | 515.468 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 190.253 | 190.570 | 193.561 | 194.217 | 227.316 | 378.858 | 426.820 |
| Million entries warm | generated-1000000 | default | 8 | 21.981 | 22.239 | 22.178 | 22.193 | 25.501 | 76.660 | — |
| Million entries warm | generated-1000000 | all | 8 | 223.526 | 223.161 | 223.620 | 223.898 | 223.437 | 223.262 | — |
| Million entries warm | generated-1000000 | extension | 8 | 88.837 | 88.225 | 89.287 | 88.787 | 99.266 | 186.907 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 82.576 | 82.378 | 83.483 | 84.107 | 98.950 | 155.674 | — |
| Production warm | linux-6.12 | default | 1 | 33.596 | 33.634 | 33.609 | 33.499 | 36.454 | 78.117 | — |
| Production warm | linux-6.12 | all | 1 | 29.496 | 29.487 | 29.497 | 29.555 | 33.100 | 70.240 | 49.212 |
| Production warm | linux-6.12 | extension | 1 | 27.389 | 27.417 | 27.970 | 27.919 | 30.010 | 51.769 | 65.469 |
| Production warm | linux-6.12 | regex | 1 | 27.617 | 27.490 | 27.644 | 27.857 | 33.251 | 53.736 | — |
| Production warm | linux-6.12 | metadata | 1 | 72.256 | 71.841 | 71.827 | 71.930 | 79.197 | 179.356 | 92.856 |
| Production warm | linux-6.12 | sorted | 1 | 43.872 | 44.121 | 43.765 | 43.858 | 47.489 | 82.069 | 61.645 |
| Production warm | linux-6.12 | traversal-only | 1 | 27.243 | 27.285 | 27.594 | 27.671 | 32.106 | 50.772 | 59.056 |
| Production warm | linux-6.12 | first | 1 | 0.592 | 0.571 | 0.613 | 0.584 | 0.647 | 1.370 | — |
| Production warm | linux-6.12 | startup | 1 | 0.600 | 0.576 | 0.591 | 0.580 | 0.611 | 0.945 | — |
| Production warm | linux-6.12 | default | 8 | 14.125 | 14.159 | 13.994 | 14.149 | 16.088 | 32.264 | — |
| Production warm | linux-6.12 | all | 8 | 12.862 | 12.882 | 12.680 | 12.702 | 14.800 | 28.017 | — |
| Production warm | linux-6.12 | extension | 8 | 11.440 | 11.382 | 11.649 | 11.580 | 13.365 | 25.201 | — |
| Production warm | linux-6.12 | regex | 8 | 11.490 | 11.456 | 11.528 | 11.619 | 14.582 | 25.699 | — |
| Production warm | linux-6.12 | metadata | 8 | 27.415 | 27.435 | 27.708 | 27.765 | 31.206 | 63.212 | — |
| Production warm | linux-6.12 | sorted | 8 | 28.061 | 27.695 | 27.869 | 27.615 | 30.247 | 40.535 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.371 | 11.330 | 11.447 | 11.466 | 13.947 | 23.237 | — |
| Production warm | linux-6.12 | first | 8 | 0.607 | 0.608 | 0.608 | 0.586 | 0.639 | 1.789 | — |
| Production warm | linux-6.12 | startup | 8 | 0.590 | 0.578 | 0.584 | 0.576 | 0.611 | 0.957 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 22.508 | 22.530 | 22.505 | 22.698 | 26.118 | 49.168 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 16.940 | 16.866 | 16.875 | 16.884 | 18.197 | 34.934 | 30.287 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 15.978 | 15.973 | 16.175 | 16.193 | 16.837 | 26.766 | 37.179 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.017 | 15.995 | 16.069 | 16.129 | 18.023 | 27.497 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 28.508 | 28.459 | 28.507 | 28.740 | 30.842 | 75.817 | 42.399 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 22.716 | 22.701 | 22.719 | 22.613 | 23.899 | 39.092 | 34.949 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 15.895 | 15.780 | 16.041 | 16.048 | 17.444 | 26.271 | 34.339 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.618 | 0.597 | 0.605 | 0.595 | 0.635 | 1.371 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.594 | 0.586 | 0.597 | 0.572 | 0.620 | 0.962 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 10.972 | 11.007 | 10.521 | 10.834 | 12.439 | 24.368 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.067 | 8.461 | 8.048 | 8.079 | 9.528 | 15.850 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.271 | 7.324 | 7.410 | 7.473 | 8.259 | 15.358 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.249 | 7.278 | 7.394 | 7.332 | 8.559 | 14.560 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 12.536 | 12.610 | 12.179 | 12.416 | 13.609 | 27.572 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 18.081 | 21.144 | 22.311 | 17.864 | 25.262 | 25.526 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.626 | 7.811 | 7.634 | 7.726 | 9.080 | 14.072 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.647 | 0.709 | 0.646 | 0.623 | 0.654 | 2.652 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.182 | 0.930 | 1.326 | 1.446 | 1.227 | 1.779 | — |
| Production cold | linux-6.12 | default | 1 | 471.308 | 474.880 | 477.977 | 471.192 | 484.238 | 571.110 | — |
| Production cold | linux-6.12 | all | 1 | 469.735 | 465.369 | 466.612 | 476.529 | 477.276 | 520.563 | 511.273 |
| Production cold | linux-6.12 | extension | 1 | 460.173 | 461.049 | 459.762 | 460.384 | 466.597 | 500.993 | 511.031 |
| Production cold | linux-6.12 | regex | 1 | 467.426 | 474.003 | 466.832 | 463.331 | 470.144 | 500.505 | — |
| Production cold | linux-6.12 | metadata | 1 | 634.672 | 630.207 | 635.954 | 634.734 | 644.410 | 784.060 | 669.755 |
| Production cold | linux-6.12 | sorted | 1 | 500.108 | 502.042 | 497.761 | 499.181 | 498.572 | 536.520 | 514.126 |
| Production cold | linux-6.12 | traversal-only | 1 | 459.451 | 459.298 | 459.970 | 463.116 | 464.077 | 500.386 | 503.787 |
| Production cold | linux-6.12 | first | 1 | 7.018 | 6.730 | 7.225 | 6.750 | 7.911 | 13.354 | — |
| Production cold | linux-6.12 | startup | 1 | 6.306 | 6.161 | 6.464 | 6.433 | 7.346 | 11.449 | — |
| Production cold | linux-6.12 | default | 8 | 84.664 | 84.092 | 84.418 | 84.014 | 86.116 | 110.980 | — |
| Production cold | linux-6.12 | all | 8 | 82.179 | 82.638 | 82.440 | 82.301 | 83.499 | 99.469 | — |
| Production cold | linux-6.12 | extension | 8 | 81.472 | 80.790 | 81.265 | 80.700 | 81.662 | 96.547 | — |
| Production cold | linux-6.12 | regex | 8 | 80.809 | 80.842 | 81.228 | 80.685 | 82.233 | 97.320 | — |
| Production cold | linux-6.12 | metadata | 8 | 134.498 | 134.884 | 135.362 | 134.329 | 138.127 | 189.311 | — |
| Production cold | linux-6.12 | sorted | 8 | 104.667 | 103.843 | 104.352 | 104.125 | 107.033 | 123.471 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 81.082 | 80.202 | 81.972 | 81.376 | 81.615 | 94.733 | — |
| Production cold | linux-6.12 | first | 8 | 7.155 | 6.798 | 7.176 | 6.813 | 8.014 | 14.742 | — |
| Production cold | linux-6.12 | startup | 8 | 6.341 | 6.279 | 6.493 | 6.487 | 7.484 | 11.557 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 396.072 | 389.183 | 389.905 | 391.177 | 398.528 | 423.832 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 370.820 | 373.250 | 374.998 | 371.929 | 372.069 | 401.100 | 397.970 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 368.074 | 366.698 | 368.592 | 374.522 | 371.315 | 392.705 | 414.198 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 375.575 | 374.343 | 370.684 | 368.175 | 377.483 | 390.845 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 417.657 | 414.517 | 414.066 | 415.323 | 418.009 | 476.470 | 442.854 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 389.893 | 389.420 | 389.025 | 386.910 | 385.425 | 409.604 | 404.116 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 365.858 | 373.726 | 374.060 | 369.751 | 369.876 | 391.608 | 408.592 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.229 | 6.962 | 7.359 | 7.029 | 8.066 | 13.503 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.431 | 6.294 | 6.670 | 6.501 | 7.337 | 11.665 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 74.621 | 73.853 | 75.535 | 74.286 | 74.889 | 89.391 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 67.350 | 66.693 | 67.338 | 67.659 | 70.227 | 79.145 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 67.385 | 67.494 | 67.612 | 66.153 | 69.506 | 78.774 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 67.339 | 65.765 | 67.444 | 65.935 | 70.523 | 78.774 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 78.643 | 77.354 | 78.467 | 77.855 | 81.393 | 100.641 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 82.266 | 81.118 | 81.467 | 81.071 | 83.893 | 92.159 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 67.399 | 66.667 | 67.405 | 67.028 | 69.779 | 78.568 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.273 | 6.881 | 7.291 | 7.044 | 8.261 | 14.831 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.411 | 6.491 | 6.840 | 6.506 | 7.518 | 11.776 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.720 | 10.684 | 10.678 | 10.697 | 12.431 | 23.720 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.354 | 10.323 | 10.327 | 10.353 | 11.571 | 22.716 | 20.454 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.463 | 10.397 | 10.464 | 10.512 | 11.702 | 23.615 | 23.570 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 9.973 | 9.952 | 10.026 | 10.032 | 11.407 | 17.031 | 22.211 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.232 | 6.281 | 6.274 | 6.226 | 9.015 | 13.101 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.177 | 6.357 | 6.220 | 6.175 | 8.659 | 12.100 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.232 | 6.259 | 6.211 | 6.140 | 8.691 | 12.853 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.721 | 5.600 | 5.657 | 5.746 | 8.276 | 11.121 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 369.619 | 372.764 | 370.262 | 368.324 | 375.208 | 396.932 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 371.272 | 372.593 | 371.625 | 370.122 | 373.359 | 393.604 | 387.730 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 370.396 | 367.659 | 367.509 | 372.709 | 369.311 | 395.407 | 398.681 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 369.085 | 368.340 | 375.041 | 371.287 | 372.439 | 383.258 | 399.953 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 59.052 | 58.410 | 58.977 | 58.291 | 64.570 | 74.784 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 58.075 | 57.231 | 57.791 | 57.317 | 62.374 | 69.527 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 58.398 | 57.414 | 58.001 | 57.435 | 62.522 | 70.678 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 57.791 | 57.137 | 58.431 | 57.777 | 61.873 | 69.101 | — |
