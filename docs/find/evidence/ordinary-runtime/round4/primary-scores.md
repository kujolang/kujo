| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 36/36 | 35/36 | 35/36 |
| Synthetic cold | 31/36 | 34/36 | 31/36 | 33/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 35/36 | 36/36 | 34/36 | 36/36 |
| Production cold | 32/36 | 34/36 | 30/36 | 35/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 8/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.957 | 0.984 | 0.973 | 0.954 | 0.996 | 3.312 | — |
| Synthetic warm | kujo-source | all | 1 | 0.712 | 0.708 | 0.740 | 0.718 | 0.843 | 1.742 | 0.902 |
| Synthetic warm | kujo-source | extension | 1 | 0.730 | 0.717 | 0.778 | 0.731 | 0.813 | 2.012 | 0.946 |
| Synthetic warm | kujo-source | regex | 1 | 0.707 | 0.685 | 0.706 | 0.677 | 0.808 | 1.808 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.798 | 0.826 | 0.824 | 0.808 | 0.893 | 2.145 | 0.952 |
| Synthetic warm | kujo-source | sorted | 1 | 1.946 | 1.921 | 1.924 | 1.935 | 1.978 | 3.013 | 1.945 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.670 | 0.680 | 0.692 | 0.671 | 0.832 | 1.629 | 0.877 |
| Synthetic warm | kujo-source | first | 1 | 0.633 | 0.648 | 0.645 | 0.614 | 0.682 | 1.446 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.587 | 0.587 | 0.600 | 0.570 | 0.638 | 1.003 | — |
| Synthetic warm | kujo-source | default | 8 | 1.029 | 0.994 | 1.015 | 0.961 | 1.390 | 5.665 | — |
| Synthetic warm | kujo-source | all | 8 | 0.771 | 0.745 | 0.785 | 0.711 | 1.157 | 4.142 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.758 | 0.747 | 0.767 | 0.753 | 1.201 | 3.431 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.723 | 0.686 | 0.749 | 0.679 | 1.174 | 4.390 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.844 | 0.837 | 0.816 | 0.815 | 1.214 | 4.440 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.909 | 1.933 | 1.939 | 1.945 | 2.317 | 5.250 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.721 | 0.678 | 0.687 | 0.666 | 1.236 | 3.178 | — |
| Synthetic warm | kujo-source | first | 8 | 0.667 | 0.622 | 0.622 | 0.590 | 0.657 | 2.566 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.640 | 0.599 | 0.615 | 0.581 | 0.618 | 1.008 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.434 | 2.426 | 2.442 | 2.414 | 2.645 | 7.618 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.633 | 7.564 | 7.643 | 7.581 | 8.526 | 18.609 | 10.993 |
| Synthetic warm | generated-30000 | extension | 1 | 6.977 | 6.912 | 7.015 | 6.986 | 7.781 | 16.888 | 16.713 |
| Synthetic warm | generated-30000 | regex | 1 | 7.061 | 6.991 | 7.054 | 6.970 | 8.582 | 17.548 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 30.656 | 30.619 | 31.808 | 31.778 | 33.070 | 55.580 | 34.009 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.692 | 13.544 | 13.581 | 13.804 | 14.613 | 24.781 | 15.880 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.593 | 6.569 | 6.614 | 6.572 | 7.938 | 13.947 | 13.988 |
| Synthetic warm | generated-30000 | first | 1 | 0.646 | 0.610 | 0.657 | 0.612 | 0.686 | 1.583 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.632 | 0.596 | 0.606 | 0.593 | 0.636 | 1.011 | — |
| Synthetic warm | generated-30000 | default | 8 | 1.966 | 2.043 | 2.099 | 1.968 | 2.089 | 6.751 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.355 | 4.324 | 4.426 | 4.276 | 4.917 | 10.656 | — |
| Synthetic warm | generated-30000 | extension | 8 | 3.986 | 3.890 | 4.002 | 3.933 | 4.486 | 9.854 | — |
| Synthetic warm | generated-30000 | regex | 8 | 3.987 | 3.885 | 3.983 | 4.016 | 4.752 | 10.138 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.744 | 9.200 | 8.993 | 8.720 | 9.992 | 20.524 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.738 | 10.550 | 10.719 | 11.167 | 10.994 | 15.817 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.695 | 3.543 | 3.673 | 3.680 | 4.279 | 8.854 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.636 | 0.645 | 0.620 | 0.592 | 0.681 | 3.255 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.630 | 0.603 | 0.618 | 0.594 | 0.657 | 1.005 | — |
| Synthetic cold | kujo-source | default | 1 | 10.443 | 9.640 | 10.556 | 10.027 | 10.248 | 18.139 | — |
| Synthetic cold | kujo-source | all | 1 | 8.794 | 8.302 | 8.984 | 8.684 | 10.049 | 15.544 | 17.596 |
| Synthetic cold | kujo-source | extension | 1 | 8.781 | 8.252 | 9.355 | 8.619 | 9.726 | 16.332 | 18.233 |
| Synthetic cold | kujo-source | regex | 1 | 8.708 | 8.201 | 9.054 | 8.640 | 9.656 | 16.929 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.623 | 8.751 | 9.683 | 9.262 | 10.417 | 16.938 | 17.911 |
| Synthetic cold | kujo-source | sorted | 1 | 32.465 | 32.639 | 32.534 | 32.364 | 32.738 | 32.360 | 31.516 |
| Synthetic cold | kujo-source | traversal-only | 1 | 8.712 | 8.389 | 8.839 | 8.525 | 10.074 | 15.740 | 18.444 |
| Synthetic cold | kujo-source | first | 1 | 7.224 | 6.901 | 7.504 | 7.217 | 8.337 | 13.850 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.560 | 6.226 | 6.754 | 6.603 | 7.807 | 11.809 | — |
| Synthetic cold | kujo-source | default | 8 | 12.199 | 11.798 | 12.595 | 11.936 | 12.311 | 22.984 | — |
| Synthetic cold | kujo-source | all | 8 | 8.732 | 8.064 | 8.775 | 8.105 | 9.424 | 16.085 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.478 | 7.736 | 8.841 | 8.226 | 9.237 | 16.866 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.454 | 7.908 | 8.616 | 8.136 | 9.214 | 17.278 | — |
| Synthetic cold | kujo-source | metadata | 8 | 9.240 | 8.315 | 9.313 | 8.708 | 9.514 | 18.061 | — |
| Synthetic cold | kujo-source | sorted | 8 | 32.608 | 32.271 | 31.992 | 32.238 | 32.588 | 32.399 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 8.441 | 7.803 | 8.653 | 8.321 | 9.288 | 17.253 | — |
| Synthetic cold | kujo-source | first | 8 | 7.411 | 7.038 | 7.949 | 7.278 | 8.766 | 15.497 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.596 | 6.361 | 7.093 | 6.962 | 8.273 | 12.422 | — |
| Synthetic cold | generated-30000 | default | 1 | 35.469 | 33.814 | 36.220 | 33.237 | 35.147 | 47.779 | — |
| Synthetic cold | generated-30000 | all | 1 | 71.707 | 67.779 | 65.854 | 67.214 | 67.136 | 85.877 | 78.043 |
| Synthetic cold | generated-30000 | extension | 1 | 66.961 | 66.843 | 66.535 | 70.532 | 68.707 | 83.213 | 88.582 |
| Synthetic cold | generated-30000 | regex | 1 | 68.946 | 66.501 | 67.033 | 67.041 | 69.970 | 86.770 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 144.415 | 141.325 | 142.407 | 144.329 | 145.972 | 182.936 | 155.717 |
| Synthetic cold | generated-30000 | sorted | 1 | 93.769 | 93.567 | 93.010 | 94.204 | 93.435 | 101.261 | 92.314 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 68.130 | 69.385 | 68.148 | 65.486 | 70.394 | 83.094 | 84.017 |
| Synthetic cold | generated-30000 | first | 1 | 7.552 | 6.999 | 7.715 | 7.354 | 8.900 | 15.297 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.786 | 6.319 | 7.001 | 6.680 | 8.388 | 13.301 | — |
| Synthetic cold | generated-30000 | default | 8 | 18.969 | 18.647 | 19.130 | 18.632 | 19.149 | 31.005 | — |
| Synthetic cold | generated-30000 | all | 8 | 18.405 | 18.225 | 18.350 | 18.149 | 19.432 | 29.750 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.260 | 17.957 | 19.492 | 18.151 | 18.879 | 31.267 | — |
| Synthetic cold | generated-30000 | regex | 8 | 19.428 | 18.251 | 19.026 | 18.441 | 20.059 | 31.699 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 45.232 | 45.078 | 44.825 | 44.995 | 47.165 | 64.292 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.615 | 41.448 | 41.712 | 40.758 | 42.785 | 47.538 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.594 | 16.745 | 18.805 | 17.731 | 18.298 | 28.450 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.298 | 6.705 | 7.531 | 7.007 | 8.444 | 15.571 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.383 | 6.369 | 6.829 | 6.565 | 7.872 | 12.248 | — |
| Million entries warm | generated-1000000 | default | 1 | 53.455 | 53.327 | 53.253 | 53.504 | 60.311 | 176.454 | — |
| Million entries warm | generated-1000000 | all | 1 | 237.211 | 236.934 | 237.572 | 236.376 | 265.804 | 526.286 | 335.676 |
| Million entries warm | generated-1000000 | extension | 1 | 218.559 | 218.846 | 220.731 | 218.782 | 242.714 | 486.708 | 527.581 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 211.043 | 210.402 | 209.753 | 210.587 | 246.308 | 397.092 | 442.703 |
| Million entries warm | generated-1000000 | default | 8 | 23.452 | 24.019 | 23.806 | 23.352 | 26.903 | 79.103 | — |
| Million entries warm | generated-1000000 | all | 8 | 226.439 | 219.637 | 106.899 | 104.643 | 131.818 | 223.485 | — |
| Million entries warm | generated-1000000 | extension | 8 | 93.636 | 92.581 | 92.840 | 92.781 | 105.315 | 194.631 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.514 | 87.512 | 88.304 | 89.122 | 103.766 | 159.573 | — |
| Production warm | linux-6.12 | default | 1 | 36.194 | 36.485 | 37.425 | 37.787 | 39.995 | 82.870 | — |
| Production warm | linux-6.12 | all | 1 | 33.414 | 33.498 | 33.157 | 32.938 | 37.229 | 77.793 | 52.953 |
| Production warm | linux-6.12 | extension | 1 | 28.368 | 28.258 | 28.716 | 28.329 | 31.603 | 53.978 | 67.248 |
| Production warm | linux-6.12 | regex | 1 | 29.463 | 29.675 | 28.033 | 27.873 | 34.049 | 56.897 | — |
| Production warm | linux-6.12 | metadata | 1 | 115.345 | 115.257 | 115.941 | 116.216 | 123.621 | 224.663 | 136.600 |
| Production warm | linux-6.12 | sorted | 1 | 49.545 | 49.715 | 49.497 | 49.183 | 53.345 | 91.516 | 67.438 |
| Production warm | linux-6.12 | traversal-only | 1 | 30.260 | 30.220 | 29.683 | 30.322 | 34.863 | 54.144 | 61.798 |
| Production warm | linux-6.12 | first | 1 | 0.633 | 0.613 | 0.655 | 0.633 | 0.723 | 1.492 | — |
| Production warm | linux-6.12 | startup | 1 | 0.619 | 0.611 | 0.622 | 0.595 | 0.653 | 1.004 | — |
| Production warm | linux-6.12 | default | 8 | 14.697 | 14.906 | 15.025 | 15.154 | 16.478 | 34.092 | — |
| Production warm | linux-6.12 | all | 8 | 13.807 | 13.216 | 13.524 | 13.262 | 15.382 | 28.343 | — |
| Production warm | linux-6.12 | extension | 8 | 11.883 | 11.690 | 11.674 | 11.678 | 13.762 | 25.786 | — |
| Production warm | linux-6.12 | regex | 8 | 11.765 | 11.631 | 11.718 | 11.721 | 14.630 | 27.231 | — |
| Production warm | linux-6.12 | metadata | 8 | 33.931 | 34.487 | 33.052 | 32.786 | 37.777 | 69.903 | — |
| Production warm | linux-6.12 | sorted | 8 | 30.261 | 29.718 | 29.394 | 29.733 | 31.900 | 42.353 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.893 | 11.654 | 11.579 | 11.733 | 14.048 | 24.095 | — |
| Production warm | linux-6.12 | first | 8 | 0.640 | 0.639 | 0.644 | 0.640 | 0.690 | 2.681 | — |
| Production warm | linux-6.12 | startup | 8 | 0.613 | 0.592 | 0.596 | 0.597 | 0.629 | 0.994 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 27.173 | 26.628 | 25.726 | 26.409 | 29.817 | 54.656 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 32.182 | 27.410 | 25.916 | 26.609 | 27.432 | 49.960 | 40.971 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 17.114 | 17.060 | 16.896 | 17.493 | 18.435 | 28.806 | 39.065 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.577 | 16.490 | 16.789 | 16.595 | 18.645 | 29.197 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 44.435 | 44.043 | 46.003 | 45.236 | 45.890 | 85.975 | 58.241 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 25.474 | 25.455 | 25.583 | 25.540 | 26.717 | 44.688 | 38.261 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 18.613 | 18.426 | 18.518 | 18.630 | 20.385 | 30.418 | 38.474 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.698 | 0.646 | 0.641 | 0.657 | 0.708 | 1.506 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.650 | 0.631 | 0.699 | 0.651 | 0.672 | 1.106 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 11.381 | 11.078 | 11.854 | 11.304 | 13.234 | 25.292 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.556 | 8.521 | 8.447 | 8.375 | 9.681 | 16.202 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.629 | 7.515 | 7.579 | 7.779 | 8.747 | 15.629 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.653 | 7.617 | 7.655 | 8.071 | 9.198 | 16.193 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.994 | 13.954 | 14.039 | 14.118 | 15.328 | 28.307 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 14.793 | 14.584 | 14.590 | 15.030 | 15.469 | 22.510 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.588 | 7.574 | 7.724 | 7.609 | 8.659 | 14.790 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.643 | 0.623 | 0.651 | 0.614 | 0.688 | 1.928 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.616 | 0.618 | 0.607 | 0.587 | 0.636 | 1.002 | — |
| Production cold | linux-6.12 | default | 1 | 495.732 | 489.227 | 499.369 | 497.920 | 496.647 | 571.566 | — |
| Production cold | linux-6.12 | all | 1 | 481.673 | 483.453 | 485.327 | 480.365 | 486.836 | 534.380 | 508.111 |
| Production cold | linux-6.12 | extension | 1 | 491.156 | 482.375 | 483.096 | 471.708 | 492.397 | 522.287 | 546.553 |
| Production cold | linux-6.12 | regex | 1 | 486.937 | 488.068 | 496.808 | 491.601 | 498.028 | 531.026 | — |
| Production cold | linux-6.12 | metadata | 1 | 663.266 | 663.252 | 673.086 | 660.007 | 661.709 | 795.709 | 688.978 |
| Production cold | linux-6.12 | sorted | 1 | 515.135 | 505.037 | 505.003 | 510.337 | 515.409 | 545.200 | 521.794 |
| Production cold | linux-6.12 | traversal-only | 1 | 475.815 | 474.416 | 484.111 | 472.540 | 481.827 | 511.047 | 530.132 |
| Production cold | linux-6.12 | first | 1 | 7.188 | 6.666 | 7.544 | 7.053 | 8.360 | 13.782 | — |
| Production cold | linux-6.12 | startup | 1 | 6.344 | 6.069 | 6.640 | 6.519 | 7.568 | 11.896 | — |
| Production cold | linux-6.12 | default | 8 | 83.499 | 83.798 | 84.471 | 83.934 | 86.686 | 112.378 | — |
| Production cold | linux-6.12 | all | 8 | 82.007 | 81.936 | 82.826 | 82.080 | 84.122 | 99.765 | — |
| Production cold | linux-6.12 | extension | 8 | 81.157 | 80.483 | 82.474 | 81.675 | 82.519 | 97.311 | — |
| Production cold | linux-6.12 | regex | 8 | 81.374 | 80.941 | 81.475 | 80.950 | 83.328 | 98.653 | — |
| Production cold | linux-6.12 | metadata | 8 | 139.053 | 138.358 | 139.049 | 138.418 | 142.646 | 188.345 | — |
| Production cold | linux-6.12 | sorted | 8 | 106.025 | 105.290 | 106.135 | 105.546 | 109.767 | 124.309 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 81.605 | 80.503 | 81.645 | 81.346 | 82.809 | 96.318 | — |
| Production cold | linux-6.12 | first | 8 | 7.362 | 6.762 | 7.624 | 7.162 | 8.271 | 14.878 | — |
| Production cold | linux-6.12 | startup | 8 | 6.494 | 6.223 | 6.652 | 6.665 | 7.654 | 12.006 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 413.429 | 415.428 | 416.256 | 412.292 | 418.941 | 446.007 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 409.315 | 419.157 | 430.102 | 412.302 | 424.625 | 437.925 | 435.966 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 423.998 | 419.347 | 411.970 | 412.590 | 427.750 | 453.756 | 454.563 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 426.255 | 410.853 | 408.827 | 405.232 | 414.117 | 433.562 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 437.367 | 443.905 | 437.546 | 436.985 | 437.147 | 497.850 | 462.594 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 414.198 | 407.815 | 410.631 | 409.850 | 416.723 | 428.147 | 425.119 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 418.695 | 401.381 | 403.529 | 399.945 | 402.075 | 424.637 | 443.014 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 7.392 | 6.915 | 7.675 | 7.309 | 8.592 | 13.753 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.556 | 6.253 | 6.905 | 6.708 | 7.822 | 12.392 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 75.619 | 75.316 | 75.971 | 75.478 | 76.748 | 92.073 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 69.546 | 69.087 | 70.337 | 69.301 | 72.003 | 82.289 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 68.579 | 68.195 | 69.851 | 68.743 | 71.117 | 82.168 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 68.961 | 68.406 | 69.027 | 68.973 | 71.773 | 81.649 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 80.958 | 80.199 | 80.736 | 81.010 | 83.415 | 105.235 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 84.338 | 84.654 | 85.465 | 85.379 | 86.370 | 96.170 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 70.528 | 70.076 | 71.246 | 70.043 | 72.691 | 82.433 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.470 | 6.907 | 7.671 | 7.323 | 8.651 | 15.039 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.693 | 6.402 | 6.903 | 6.854 | 8.003 | 12.220 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 11.012 | 11.040 | 11.030 | 11.004 | 12.913 | 25.522 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.567 | 10.643 | 10.585 | 10.543 | 11.972 | 24.626 | 21.437 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.025 | 10.907 | 11.009 | 10.789 | 12.500 | 26.118 | 24.892 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.226 | 10.218 | 10.279 | 10.190 | 11.781 | 18.054 | 22.924 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.835 | 6.819 | 6.378 | 6.415 | 9.484 | 13.626 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.519 | 6.494 | 6.114 | 6.095 | 8.900 | 12.569 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.534 | 6.433 | 6.262 | 6.217 | 8.981 | 12.990 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.181 | 6.192 | 5.858 | 5.794 | 8.729 | 11.540 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 381.386 | 375.960 | 382.000 | 377.206 | 383.920 | 406.872 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 377.385 | 378.731 | 385.903 | 387.079 | 379.318 | 404.077 | 411.724 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 411.025 | 415.426 | 424.473 | 418.613 | 418.670 | 442.354 | 450.411 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 382.032 | 385.850 | 384.692 | 402.618 | 385.874 | 401.076 | 418.155 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 61.398 | 60.502 | 61.486 | 60.802 | 67.883 | 77.605 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 59.915 | 58.784 | 59.476 | 59.335 | 65.133 | 72.596 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 59.347 | 58.625 | 59.414 | 59.120 | 64.684 | 73.067 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 58.920 | 58.061 | 58.577 | 58.067 | 64.306 | 70.430 | — |
