| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 35/36 | 36/36 | 35/36 |
| Synthetic cold | 32/36 | 35/36 | 32/36 | 34/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 35/36 | 34/36 | 36/36 |
| Production cold | 28/36 | 28/36 | 28/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 7/8 | 8/8 | 8/8 | 8/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.957 | 0.974 | 0.954 | 0.945 | 0.981 | 3.294 | — |
| Synthetic warm | kujo-source | all | 1 | 0.730 | 0.704 | 0.724 | 0.696 | 0.804 | 1.821 | 0.892 |
| Synthetic warm | kujo-source | extension | 1 | 0.798 | 0.713 | 0.747 | 0.710 | 0.765 | 1.998 | 0.923 |
| Synthetic warm | kujo-source | regex | 1 | 0.735 | 0.667 | 0.694 | 0.661 | 0.816 | 1.751 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.812 | 0.765 | 0.827 | 0.796 | 0.877 | 2.182 | 0.957 |
| Synthetic warm | kujo-source | sorted | 1 | 1.865 | 1.887 | 1.860 | 1.885 | 1.876 | 2.850 | 1.913 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.708 | 0.660 | 0.666 | 0.686 | 0.832 | 1.583 | 0.838 |
| Synthetic warm | kujo-source | first | 1 | 0.650 | 0.613 | 0.617 | 0.601 | 0.658 | 1.438 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.607 | 0.591 | 0.636 | 0.586 | 0.641 | 0.980 | — |
| Synthetic warm | kujo-source | default | 8 | 0.979 | 0.956 | 0.971 | 0.961 | 1.329 | 4.573 | — |
| Synthetic warm | kujo-source | all | 8 | 0.746 | 0.729 | 0.748 | 0.742 | 1.271 | 3.401 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.753 | 0.731 | 0.744 | 0.759 | 1.174 | 3.394 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.697 | 0.687 | 0.696 | 0.675 | 1.158 | 4.223 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.858 | 0.807 | 0.838 | 0.806 | 1.250 | 3.521 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.882 | 1.942 | 1.896 | 1.928 | 2.277 | 5.188 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.688 | 0.699 | 0.721 | 0.691 | 1.157 | 3.151 | — |
| Synthetic warm | kujo-source | first | 8 | 0.641 | 0.615 | 0.646 | 0.608 | 0.679 | 2.708 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.600 | 0.607 | 0.603 | 0.600 | 0.626 | 0.997 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.374 | 2.382 | 2.406 | 2.395 | 2.665 | 7.532 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.622 | 7.522 | 7.570 | 7.489 | 8.480 | 18.530 | 10.947 |
| Synthetic warm | generated-30000 | extension | 1 | 6.990 | 6.969 | 6.979 | 6.937 | 7.744 | 16.898 | 16.748 |
| Synthetic warm | generated-30000 | regex | 1 | 7.027 | 7.041 | 7.052 | 6.986 | 8.557 | 17.272 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 23.732 | 24.020 | 24.315 | 24.376 | 25.581 | 50.921 | 27.736 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.674 | 13.649 | 13.651 | 13.487 | 14.514 | 23.166 | 15.717 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.550 | 6.532 | 6.539 | 6.486 | 7.813 | 13.714 | 13.984 |
| Synthetic warm | generated-30000 | first | 1 | 0.616 | 0.598 | 0.626 | 0.600 | 0.673 | 1.530 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.605 | 0.613 | 0.607 | 0.601 | 0.622 | 1.000 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.021 | 2.073 | 1.976 | 2.023 | 2.248 | 6.195 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.335 | 4.283 | 4.548 | 4.332 | 4.830 | 11.224 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.853 | 3.891 | 3.803 | 3.866 | 4.343 | 10.447 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.143 | 3.898 | 3.806 | 3.936 | 4.849 | 10.974 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.369 | 8.456 | 8.367 | 8.255 | 9.475 | 20.070 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.343 | 10.658 | 10.894 | 10.667 | 10.986 | 15.888 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.550 | 3.565 | 3.640 | 3.646 | 4.221 | 9.073 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.636 | 0.614 | 0.632 | 0.598 | 0.662 | 1.831 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.596 | 0.597 | 0.590 | 0.585 | 0.617 | 1.014 | — |
| Synthetic cold | kujo-source | default | 1 | 11.263 | 11.222 | 11.620 | 11.731 | 12.483 | 19.511 | — |
| Synthetic cold | kujo-source | all | 1 | 7.979 | 7.455 | 8.051 | 8.119 | 9.211 | 14.015 | 15.961 |
| Synthetic cold | kujo-source | extension | 1 | 9.065 | 8.407 | 9.358 | 8.901 | 9.756 | 16.013 | 18.704 |
| Synthetic cold | kujo-source | regex | 1 | 8.739 | 8.145 | 8.928 | 9.082 | 9.943 | 16.051 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.362 | 8.739 | 9.492 | 9.312 | 10.092 | 16.769 | 18.500 |
| Synthetic cold | kujo-source | sorted | 1 | 31.963 | 32.119 | 32.086 | 32.282 | 31.869 | 31.050 | 30.762 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.609 | 8.109 | 8.777 | 8.628 | 9.565 | 15.783 | 18.587 |
| Synthetic cold | kujo-source | first | 1 | 7.387 | 6.973 | 7.423 | 7.408 | 8.522 | 13.546 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.288 | 6.200 | 6.672 | 7.256 | 7.735 | 11.932 | — |
| Synthetic cold | kujo-source | default | 8 | 12.649 | 12.127 | 12.703 | 12.647 | 12.292 | 21.766 | — |
| Synthetic cold | kujo-source | all | 8 | 8.779 | 8.496 | 8.677 | 8.680 | 9.200 | 16.453 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.859 | 8.296 | 8.926 | 8.639 | 9.302 | 16.461 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.786 | 7.784 | 8.621 | 8.419 | 9.239 | 17.176 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.035 | 8.299 | 9.105 | 8.986 | 9.349 | 18.234 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.445 | 31.682 | 31.297 | 32.360 | 32.451 | 32.134 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.258 | 7.839 | 8.569 | 8.424 | 9.292 | 16.275 | — |
| Synthetic cold | kujo-source | first | 8 | 7.469 | 7.043 | 7.564 | 7.413 | 8.371 | 15.187 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.688 | 6.631 | 7.566 | 6.878 | 7.788 | 12.021 | — |
| Synthetic cold | generated-30000 | default | 1 | 35.496 | 33.655 | 34.241 | 33.900 | 35.723 | 46.506 | — |
| Synthetic cold | generated-30000 | all | 1 | 67.129 | 64.996 | 67.607 | 65.182 | 67.320 | 81.761 | 78.381 |
| Synthetic cold | generated-30000 | extension | 1 | 64.488 | 66.905 | 68.788 | 65.391 | 68.971 | 81.405 | 86.324 |
| Synthetic cold | generated-30000 | regex | 1 | 65.534 | 65.894 | 64.758 | 64.809 | 67.405 | 81.872 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 131.830 | 131.620 | 133.258 | 135.005 | 136.140 | 169.050 | 145.989 |
| Synthetic cold | generated-30000 | sorted | 1 | 87.480 | 86.731 | 86.358 | 86.084 | 91.396 | 101.067 | 84.701 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 67.523 | 65.757 | 64.381 | 64.424 | 67.221 | 77.335 | 85.764 |
| Synthetic cold | generated-30000 | first | 1 | 7.479 | 6.649 | 7.705 | 7.242 | 8.538 | 16.002 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.566 | 6.413 | 6.752 | 6.935 | 7.908 | 12.115 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.642 | 18.237 | 19.064 | 18.246 | 18.634 | 27.750 | — |
| Synthetic cold | generated-30000 | all | 8 | 17.844 | 17.384 | 17.830 | 18.398 | 18.812 | 30.464 | — |
| Synthetic cold | generated-30000 | extension | 8 | 17.870 | 17.243 | 18.039 | 17.900 | 18.328 | 29.373 | — |
| Synthetic cold | generated-30000 | regex | 8 | 17.394 | 17.533 | 17.572 | 17.340 | 19.163 | 29.927 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.346 | 43.108 | 43.141 | 43.043 | 44.582 | 62.946 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 39.974 | 41.054 | 40.466 | 41.155 | 42.258 | 47.408 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 16.944 | 16.325 | 17.371 | 16.987 | 17.687 | 27.136 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.215 | 6.828 | 7.756 | 7.303 | 8.429 | 14.817 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.498 | 6.398 | 6.579 | 6.787 | 7.777 | 12.281 | — |
| Million entries warm | generated-1000000 | default | 1 | 51.430 | 51.817 | 51.813 | 51.783 | 58.610 | 174.384 | — |
| Million entries warm | generated-1000000 | all | 1 | 237.319 | 236.330 | 237.046 | 237.992 | 266.400 | 539.697 | 336.914 |
| Million entries warm | generated-1000000 | extension | 1 | 220.814 | 221.868 | 221.563 | 221.128 | 244.327 | 484.737 | 533.781 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 214.948 | 214.421 | 211.992 | 212.030 | 247.699 | 402.521 | 442.232 |
| Million entries warm | generated-1000000 | default | 8 | 23.133 | 23.423 | 23.880 | 23.088 | 26.812 | 79.111 | — |
| Million entries warm | generated-1000000 | all | 8 | 224.499 | 224.394 | 156.879 | 104.020 | 220.028 | 224.454 | — |
| Million entries warm | generated-1000000 | extension | 8 | 93.856 | 91.273 | 90.839 | 92.420 | 103.946 | 193.144 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 87.279 | 86.935 | 87.450 | 86.102 | 103.186 | 161.743 | — |
| Production warm | linux-6.12 | default | 1 | 40.005 | 40.178 | 40.224 | 40.020 | 43.259 | 86.844 | — |
| Production warm | linux-6.12 | all | 1 | 31.158 | 30.659 | 32.837 | 32.841 | 35.975 | 73.406 | 52.096 |
| Production warm | linux-6.12 | extension | 1 | 28.534 | 28.244 | 29.931 | 29.550 | 32.347 | 54.503 | 68.507 |
| Production warm | linux-6.12 | regex | 1 | 30.761 | 30.378 | 29.310 | 29.387 | 35.224 | 57.092 | — |
| Production warm | linux-6.12 | metadata | 1 | 116.240 | 115.598 | 115.808 | 116.228 | 123.287 | 222.542 | 136.395 |
| Production warm | linux-6.12 | sorted | 1 | 48.802 | 48.734 | 49.091 | 49.640 | 53.084 | 89.442 | 67.158 |
| Production warm | linux-6.12 | traversal-only | 1 | 28.953 | 28.492 | 30.250 | 30.333 | 34.774 | 53.575 | 62.814 |
| Production warm | linux-6.12 | first | 1 | 0.640 | 0.635 | 0.666 | 0.610 | 0.664 | 1.435 | — |
| Production warm | linux-6.12 | startup | 1 | 0.600 | 0.605 | 0.603 | 0.568 | 0.624 | 0.985 | — |
| Production warm | linux-6.12 | default | 8 | 14.504 | 14.477 | 14.649 | 14.624 | 16.876 | 33.803 | — |
| Production warm | linux-6.12 | all | 8 | 12.971 | 13.081 | 13.010 | 12.946 | 15.496 | 27.764 | — |
| Production warm | linux-6.12 | extension | 8 | 11.603 | 11.736 | 11.667 | 11.536 | 13.403 | 25.666 | — |
| Production warm | linux-6.12 | regex | 8 | 11.763 | 11.764 | 11.755 | 11.860 | 14.523 | 26.937 | — |
| Production warm | linux-6.12 | metadata | 8 | 34.954 | 35.174 | 34.795 | 34.588 | 38.623 | 70.014 | — |
| Production warm | linux-6.12 | sorted | 8 | 29.338 | 30.555 | 30.206 | 30.067 | 33.561 | 43.727 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.710 | 11.596 | 11.494 | 11.468 | 14.233 | 23.827 | — |
| Production warm | linux-6.12 | first | 8 | 0.622 | 0.604 | 0.639 | 0.595 | 0.698 | 2.800 | — |
| Production warm | linux-6.12 | startup | 8 | 0.617 | 0.601 | 0.594 | 0.594 | 0.615 | 1.009 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 24.010 | 23.311 | 23.421 | 23.164 | 26.896 | 52.260 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 18.230 | 18.246 | 18.659 | 18.408 | 19.612 | 37.269 | 32.237 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 19.732 | 19.095 | 19.867 | 20.011 | 20.200 | 32.210 | 41.930 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 18.135 | 18.167 | 18.688 | 18.169 | 20.566 | 31.934 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 43.258 | 42.604 | 42.286 | 40.418 | 43.361 | 82.746 | 55.373 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 27.499 | 28.137 | 28.589 | 28.270 | 30.412 | 48.233 | 40.990 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 18.717 | 19.690 | 18.626 | 18.356 | 20.236 | 30.290 | 38.178 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.641 | 0.647 | 0.676 | 0.612 | 0.676 | 1.472 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.633 | 0.610 | 0.612 | 0.599 | 0.637 | 1.023 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 11.425 | 11.666 | 11.780 | 11.627 | 13.388 | 26.770 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 13.380 | 11.455 | 9.816 | 9.732 | 11.202 | 20.762 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.612 | 7.964 | 7.914 | 7.755 | 8.948 | 15.279 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.507 | 7.421 | 7.516 | 7.502 | 8.788 | 15.259 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 14.193 | 13.348 | 13.661 | 13.714 | 15.510 | 28.952 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.614 | 14.864 | 15.006 | 15.386 | 16.569 | 21.757 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.487 | 7.440 | 7.588 | 7.549 | 8.768 | 14.717 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.634 | 0.626 | 0.644 | 0.613 | 0.674 | 2.644 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.616 | 0.608 | 0.612 | 0.592 | 0.642 | 1.014 | — |
| Production cold | linux-6.12 | default | 1 | 583.368 | 573.983 | 567.658 | 587.455 | 589.707 | 688.476 | — |
| Production cold | linux-6.12 | all | 1 | 614.148 | 610.612 | 596.177 | 609.779 | 593.162 | 679.892 | 650.344 |
| Production cold | linux-6.12 | extension | 1 | 581.839 | 557.393 | 558.111 | 554.176 | 564.224 | 587.558 | 642.393 |
| Production cold | linux-6.12 | regex | 1 | 492.706 | 491.997 | 497.547 | 502.028 | 490.517 | 525.582 | — |
| Production cold | linux-6.12 | metadata | 1 | 693.408 | 697.667 | 692.484 | 703.873 | 706.268 | 838.839 | 750.719 |
| Production cold | linux-6.12 | sorted | 1 | 534.935 | 532.593 | 539.121 | 538.777 | 535.351 | 573.734 | 572.865 |
| Production cold | linux-6.12 | traversal-only | 1 | 493.432 | 499.140 | 508.355 | 515.457 | 518.984 | 545.313 | 549.628 |
| Production cold | linux-6.12 | first | 1 | 7.885 | 6.958 | 8.041 | 7.684 | 8.958 | 14.316 | — |
| Production cold | linux-6.12 | startup | 1 | 6.680 | 6.740 | 6.960 | 7.013 | 8.108 | 12.989 | — |
| Production cold | linux-6.12 | default | 8 | 91.798 | 90.891 | 92.251 | 91.285 | 93.816 | 120.015 | — |
| Production cold | linux-6.12 | all | 8 | 87.717 | 87.644 | 86.836 | 87.680 | 88.744 | 106.531 | — |
| Production cold | linux-6.12 | extension | 8 | 85.353 | 86.134 | 85.143 | 84.765 | 85.112 | 100.368 | — |
| Production cold | linux-6.12 | regex | 8 | 84.332 | 83.763 | 84.854 | 84.441 | 85.779 | 100.397 | — |
| Production cold | linux-6.12 | metadata | 8 | 140.622 | 141.080 | 142.910 | 142.495 | 144.939 | 192.672 | — |
| Production cold | linux-6.12 | sorted | 8 | 109.167 | 108.791 | 109.150 | 108.935 | 110.450 | 128.539 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 84.032 | 84.368 | 84.663 | 85.135 | 85.463 | 99.531 | — |
| Production cold | linux-6.12 | first | 8 | 7.386 | 6.881 | 7.626 | 7.547 | 8.548 | 15.058 | — |
| Production cold | linux-6.12 | startup | 8 | 6.574 | 6.235 | 6.760 | 7.270 | 7.946 | 13.603 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 406.825 | 415.078 | 405.022 | 429.755 | 410.808 | 460.557 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 390.093 | 395.381 | 406.390 | 386.855 | 393.663 | 414.919 | 414.313 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 437.406 | 423.176 | 431.163 | 423.892 | 419.289 | 433.574 | 480.400 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 386.276 | 383.676 | 385.889 | 381.358 | 386.646 | 404.739 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 443.465 | 433.577 | 436.863 | 438.979 | 436.307 | 510.418 | 459.812 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 506.812 | 487.436 | 502.900 | 496.744 | 506.040 | 522.339 | 527.028 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 468.513 | 467.046 | 456.921 | 449.112 | 449.681 | 476.096 | 512.165 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.197 | 7.482 | 8.640 | 7.969 | 9.601 | 15.324 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.988 | 6.986 | 7.243 | 7.454 | 9.265 | 13.741 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 79.368 | 86.770 | 82.355 | 82.932 | 85.728 | 104.429 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 77.458 | 81.170 | 81.807 | 85.175 | 89.488 | 97.581 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 81.642 | 83.870 | 85.530 | 87.472 | 88.416 | 94.700 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 81.510 | 84.591 | 86.867 | 88.036 | 91.235 | 94.431 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 92.543 | 90.593 | 88.911 | 90.071 | 94.416 | 114.901 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 84.051 | 87.448 | 85.448 | 87.694 | 90.457 | 97.217 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 70.690 | 69.771 | 70.322 | 70.485 | 72.568 | 81.623 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.503 | 7.290 | 7.934 | 7.620 | 8.878 | 15.406 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.733 | 6.637 | 7.165 | 7.164 | 8.201 | 12.759 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.884 | 10.891 | 10.915 | 10.808 | 12.836 | 24.927 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.464 | 10.430 | 10.430 | 10.366 | 11.776 | 23.793 | 21.153 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.739 | 10.629 | 10.728 | 10.673 | 12.096 | 25.318 | 24.560 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.128 | 10.115 | 10.069 | 10.051 | 11.688 | 18.028 | 22.953 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.132 | 6.156 | 6.396 | 6.357 | 9.591 | 13.561 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.120 | 6.015 | 6.170 | 6.179 | 8.995 | 12.799 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.118 | 6.126 | 6.230 | 6.061 | 9.148 | 12.952 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.581 | 5.585 | 5.942 | 5.816 | 8.830 | 11.574 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 416.974 | 441.758 | 460.085 | 440.852 | 475.384 | 472.718 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 419.688 | 417.390 | 421.577 | 416.946 | 423.220 | 441.279 | 439.987 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 427.501 | 418.031 | 400.393 | 396.655 | 427.269 | 435.461 | 456.360 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 451.478 | 459.774 | 459.233 | 444.336 | 463.482 | 454.623 | 470.161 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 62.251 | 61.884 | 62.371 | 61.947 | 69.293 | 77.980 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 61.301 | 61.276 | 60.878 | 61.099 | 66.316 | 74.339 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 61.709 | 61.519 | 61.912 | 61.287 | 67.188 | 75.830 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 61.107 | 60.560 | 60.742 | 60.679 | 66.444 | 73.086 | — |
