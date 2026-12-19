| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 35/36 | 36/36 | 35/36 | 36/36 |
| Synthetic cold | 30/36 | 35/36 | 30/36 | 32/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 34/36 | 34/36 | 35/36 | 36/36 |
| Production cold | 25/36 | 30/36 | 30/36 | 33/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 8/8 | 7/8 | 7/8 | 7/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 0.961 | 0.937 | 0.974 | 0.944 | 0.968 | 3.256 | — |
| Synthetic warm | kujo-source | all | 1 | 0.741 | 0.719 | 0.752 | 0.713 | 0.773 | 1.752 | 0.897 |
| Synthetic warm | kujo-source | extension | 1 | 0.757 | 0.731 | 0.748 | 0.704 | 0.810 | 2.021 | 0.940 |
| Synthetic warm | kujo-source | regex | 1 | 0.744 | 0.692 | 0.687 | 0.653 | 0.794 | 1.791 | — |
| Synthetic warm | kujo-source | metadata | 1 | 0.830 | 0.787 | 0.823 | 0.817 | 0.875 | 2.200 | 0.964 |
| Synthetic warm | kujo-source | sorted | 1 | 1.893 | 1.910 | 1.908 | 1.877 | 1.935 | 2.930 | 1.919 |
| Synthetic warm | kujo-source | traversal-only | 1 | 0.734 | 0.703 | 0.740 | 0.675 | 0.843 | 1.611 | 0.847 |
| Synthetic warm | kujo-source | first | 1 | 0.632 | 0.603 | 0.633 | 0.607 | 0.662 | 1.420 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.606 | 0.583 | 0.596 | 0.589 | 0.623 | 0.965 | — |
| Synthetic warm | kujo-source | default | 8 | 1.003 | 0.961 | 0.993 | 0.952 | 1.345 | 5.520 | — |
| Synthetic warm | kujo-source | all | 8 | 0.767 | 0.735 | 0.742 | 0.703 | 1.195 | 3.199 | — |
| Synthetic warm | kujo-source | extension | 8 | 0.746 | 0.728 | 0.798 | 0.720 | 1.198 | 4.681 | — |
| Synthetic warm | kujo-source | regex | 8 | 0.702 | 0.684 | 0.696 | 0.687 | 1.203 | 4.142 | — |
| Synthetic warm | kujo-source | metadata | 8 | 0.831 | 0.819 | 0.843 | 0.818 | 1.260 | 3.768 | — |
| Synthetic warm | kujo-source | sorted | 8 | 1.902 | 1.896 | 1.934 | 1.880 | 2.295 | 4.321 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 0.728 | 0.699 | 0.747 | 0.694 | 1.197 | 3.032 | — |
| Synthetic warm | kujo-source | first | 8 | 0.640 | 0.628 | 0.644 | 0.599 | 0.680 | 1.834 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.612 | 0.594 | 0.600 | 0.598 | 0.623 | 0.980 | — |
| Synthetic warm | generated-30000 | default | 1 | 2.432 | 2.401 | 2.407 | 2.395 | 2.623 | 7.545 | — |
| Synthetic warm | generated-30000 | all | 1 | 7.581 | 7.543 | 7.609 | 7.576 | 8.422 | 18.368 | 10.875 |
| Synthetic warm | generated-30000 | extension | 1 | 7.183 | 7.103 | 7.188 | 7.090 | 7.712 | 16.784 | 16.676 |
| Synthetic warm | generated-30000 | regex | 1 | 7.186 | 7.106 | 7.263 | 7.098 | 8.515 | 17.241 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 26.036 | 25.927 | 24.329 | 24.388 | 26.828 | 51.703 | 28.016 |
| Synthetic warm | generated-30000 | sorted | 1 | 13.708 | 13.617 | 13.747 | 13.808 | 14.558 | 23.099 | 15.722 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 6.839 | 6.769 | 6.879 | 6.789 | 7.953 | 13.926 | 14.063 |
| Synthetic warm | generated-30000 | first | 1 | 0.687 | 0.614 | 0.643 | 0.622 | 0.668 | 1.533 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.606 | 0.606 | 0.607 | 0.596 | 0.619 | 1.011 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.114 | 2.128 | 2.120 | 2.009 | 2.284 | 6.110 | — |
| Synthetic warm | generated-30000 | all | 8 | 4.305 | 4.309 | 4.352 | 4.351 | 4.854 | 10.334 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.047 | 3.939 | 3.993 | 4.241 | 4.427 | 9.524 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.036 | 3.948 | 4.049 | 3.971 | 4.781 | 10.198 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 8.629 | 8.584 | 8.600 | 8.462 | 9.582 | 20.991 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 10.948 | 10.329 | 10.320 | 10.432 | 11.115 | 16.274 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 3.663 | 3.686 | 3.722 | 3.674 | 4.293 | 9.099 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.607 | 0.615 | 0.635 | 0.598 | 0.672 | 1.939 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.600 | 0.585 | 0.619 | 0.593 | 0.622 | 0.992 | — |
| Synthetic cold | kujo-source | default | 1 | 12.192 | 11.878 | 12.676 | 12.292 | 12.527 | 21.123 | — |
| Synthetic cold | kujo-source | all | 1 | 9.138 | 8.368 | 8.771 | 8.231 | 9.570 | 15.396 | 18.095 |
| Synthetic cold | kujo-source | extension | 1 | 9.314 | 8.725 | 9.182 | 8.401 | 9.953 | 16.549 | 19.031 |
| Synthetic cold | kujo-source | regex | 1 | 9.145 | 8.836 | 9.252 | 8.349 | 9.668 | 16.594 | — |
| Synthetic cold | kujo-source | metadata | 1 | 9.643 | 9.506 | 9.741 | 8.866 | 10.129 | 17.163 | 18.941 |
| Synthetic cold | kujo-source | sorted | 1 | 33.415 | 33.310 | 32.942 | 33.898 | 33.457 | 33.402 | 32.146 |
| Synthetic cold | kujo-source | traversal-only | 1 | 10.028 | 9.129 | 9.477 | 9.111 | 10.370 | 15.693 | 19.511 |
| Synthetic cold | kujo-source | first | 1 | 7.291 | 7.025 | 7.408 | 6.950 | 8.218 | 13.776 | — |
| Synthetic cold | kujo-source | startup | 1 | 6.515 | 6.292 | 6.411 | 6.142 | 7.528 | 11.763 | — |
| Synthetic cold | kujo-source | default | 8 | 12.216 | 11.613 | 12.000 | 12.186 | 12.282 | 21.974 | — |
| Synthetic cold | kujo-source | all | 8 | 8.489 | 7.856 | 8.518 | 7.774 | 9.264 | 16.113 | — |
| Synthetic cold | kujo-source | extension | 8 | 8.700 | 8.093 | 8.696 | 7.945 | 9.167 | 18.047 | — |
| Synthetic cold | kujo-source | regex | 8 | 8.592 | 7.846 | 8.539 | 7.908 | 9.426 | 17.923 | — |
| Synthetic cold | kujo-source | metadata | 8 | 8.831 | 8.349 | 9.036 | 8.455 | 9.509 | 18.058 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.504 | 33.142 | 33.448 | 33.642 | 33.200 | 33.184 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 9.263 | 8.509 | 9.030 | 8.622 | 9.075 | 16.023 | — |
| Synthetic cold | kujo-source | first | 8 | 7.285 | 6.719 | 7.210 | 7.032 | 8.149 | 14.864 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.567 | 6.671 | 6.613 | 6.611 | 8.135 | 14.105 | — |
| Synthetic cold | generated-30000 | default | 1 | 34.505 | 33.857 | 35.065 | 34.168 | 35.449 | 47.721 | — |
| Synthetic cold | generated-30000 | all | 1 | 68.213 | 65.845 | 71.623 | 68.633 | 68.583 | 83.652 | 82.401 |
| Synthetic cold | generated-30000 | extension | 1 | 67.336 | 64.014 | 65.492 | 69.130 | 65.272 | 79.608 | 84.729 |
| Synthetic cold | generated-30000 | regex | 1 | 64.615 | 65.553 | 65.622 | 63.448 | 67.264 | 81.242 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 136.678 | 135.907 | 137.110 | 135.346 | 141.577 | 175.499 | 149.788 |
| Synthetic cold | generated-30000 | sorted | 1 | 89.450 | 90.641 | 88.489 | 88.639 | 88.775 | 101.110 | 88.027 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 66.517 | 66.324 | 68.885 | 63.681 | 72.275 | 81.387 | 86.825 |
| Synthetic cold | generated-30000 | first | 1 | 7.398 | 6.892 | 7.260 | 6.717 | 8.995 | 14.239 | — |
| Synthetic cold | generated-30000 | startup | 1 | 6.672 | 6.148 | 6.278 | 6.064 | 8.100 | 12.787 | — |
| Synthetic cold | generated-30000 | default | 8 | 19.330 | 19.021 | 19.304 | 18.300 | 19.274 | 31.234 | — |
| Synthetic cold | generated-30000 | all | 8 | 18.423 | 17.849 | 18.317 | 17.566 | 19.575 | 30.019 | — |
| Synthetic cold | generated-30000 | extension | 8 | 18.518 | 17.401 | 17.769 | 16.900 | 18.170 | 29.523 | — |
| Synthetic cold | generated-30000 | regex | 8 | 17.492 | 17.172 | 17.283 | 16.790 | 19.239 | 30.415 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 43.307 | 43.976 | 44.446 | 43.643 | 45.178 | 65.296 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 41.330 | 41.546 | 43.806 | 41.560 | 42.878 | 48.404 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 17.649 | 17.369 | 17.538 | 17.055 | 18.102 | 27.940 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.161 | 6.591 | 6.993 | 6.312 | 8.208 | 14.456 | — |
| Synthetic cold | generated-30000 | startup | 8 | 6.220 | 6.198 | 6.300 | 6.007 | 7.616 | 12.005 | — |
| Million entries warm | generated-1000000 | default | 1 | 52.950 | 52.775 | 53.332 | 53.304 | 60.558 | 172.907 | — |
| Million entries warm | generated-1000000 | all | 1 | 238.430 | 237.653 | 238.691 | 238.528 | 265.665 | 523.423 | 337.456 |
| Million entries warm | generated-1000000 | extension | 1 | 225.489 | 225.630 | 224.863 | 225.372 | 242.067 | 486.207 | 529.026 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 216.430 | 215.651 | 215.175 | 215.416 | 246.694 | 397.953 | 441.488 |
| Million entries warm | generated-1000000 | default | 8 | 23.130 | 23.220 | 23.487 | 22.988 | 27.064 | 77.137 | — |
| Million entries warm | generated-1000000 | all | 8 | 225.167 | 224.160 | 104.262 | 104.304 | 120.930 | 220.645 | — |
| Million entries warm | generated-1000000 | extension | 8 | 94.171 | 94.724 | 95.323 | 94.190 | 104.077 | 195.364 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 88.874 | 88.208 | 89.426 | 88.994 | 104.335 | 162.632 | — |
| Production warm | linux-6.12 | default | 1 | 39.636 | 39.243 | 39.012 | 38.495 | 41.470 | 85.053 | — |
| Production warm | linux-6.12 | all | 1 | 34.280 | 34.288 | 33.823 | 33.879 | 37.277 | 76.049 | 53.223 |
| Production warm | linux-6.12 | extension | 1 | 29.317 | 28.795 | 29.827 | 29.979 | 31.841 | 54.212 | 67.763 |
| Production warm | linux-6.12 | regex | 1 | 30.379 | 29.958 | 29.624 | 29.807 | 35.334 | 56.273 | — |
| Production warm | linux-6.12 | metadata | 1 | 115.015 | 114.503 | 113.796 | 114.245 | 121.241 | 221.113 | 135.608 |
| Production warm | linux-6.12 | sorted | 1 | 49.504 | 49.733 | 48.822 | 48.617 | 53.153 | 91.381 | 67.432 |
| Production warm | linux-6.12 | traversal-only | 1 | 30.209 | 29.228 | 29.821 | 29.029 | 34.523 | 52.608 | 62.221 |
| Production warm | linux-6.12 | first | 1 | 0.643 | 0.632 | 0.632 | 0.609 | 0.676 | 1.467 | — |
| Production warm | linux-6.12 | startup | 1 | 0.612 | 0.595 | 0.604 | 0.597 | 0.627 | 0.992 | — |
| Production warm | linux-6.12 | default | 8 | 14.904 | 14.546 | 14.683 | 14.631 | 16.285 | 33.540 | — |
| Production warm | linux-6.12 | all | 8 | 13.039 | 12.941 | 13.081 | 13.009 | 15.270 | 28.057 | — |
| Production warm | linux-6.12 | extension | 8 | 11.898 | 11.883 | 11.875 | 11.865 | 13.871 | 25.920 | — |
| Production warm | linux-6.12 | regex | 8 | 12.271 | 11.933 | 12.087 | 12.007 | 14.678 | 27.197 | — |
| Production warm | linux-6.12 | metadata | 8 | 33.924 | 34.131 | 35.013 | 35.405 | 38.290 | 69.239 | — |
| Production warm | linux-6.12 | sorted | 8 | 29.251 | 30.764 | 30.366 | 29.516 | 32.033 | 43.069 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 11.826 | 11.642 | 11.761 | 12.045 | 14.400 | 22.793 | — |
| Production warm | linux-6.12 | first | 8 | 0.620 | 0.617 | 0.633 | 0.603 | 0.663 | 2.759 | — |
| Production warm | linux-6.12 | startup | 8 | 0.606 | 0.598 | 0.594 | 0.588 | 0.631 | 0.976 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 29.109 | 27.913 | 28.365 | 27.645 | 27.860 | 52.558 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 24.063 | 26.565 | 21.991 | 21.950 | 25.017 | 45.488 | 33.908 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 16.596 | 16.662 | 16.660 | 16.601 | 17.146 | 28.628 | 39.298 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 16.417 | 16.446 | 16.442 | 16.370 | 18.217 | 28.603 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 35.527 | 34.728 | 34.507 | 32.018 | 36.198 | 77.872 | 48.557 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 23.652 | 23.635 | 23.480 | 23.467 | 24.959 | 40.882 | 36.097 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 16.619 | 16.621 | 16.712 | 16.623 | 18.012 | 27.554 | 35.384 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.716 | 0.747 | 0.700 | 0.704 | 0.748 | 1.670 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.644 | 0.735 | 0.716 | 0.671 | 0.792 | 1.352 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 12.316 | 12.365 | 12.475 | 12.293 | 13.073 | 25.813 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 8.478 | 8.359 | 8.488 | 8.383 | 9.594 | 16.655 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 7.847 | 7.532 | 7.797 | 7.525 | 9.045 | 15.322 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 7.616 | 7.550 | 7.600 | 7.754 | 8.934 | 15.663 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 13.176 | 13.240 | 13.325 | 13.153 | 15.201 | 28.522 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 15.244 | 14.627 | 15.024 | 14.866 | 16.676 | 22.218 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 7.595 | 7.648 | 7.596 | 7.656 | 8.682 | 14.850 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.667 | 0.620 | 0.626 | 0.600 | 0.688 | 1.871 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.635 | 0.610 | 0.622 | 0.607 | 0.627 | 1.024 | — |
| Production cold | linux-6.12 | default | 1 | 515.130 | 526.710 | 492.904 | 500.119 | 514.029 | 614.877 | — |
| Production cold | linux-6.12 | all | 1 | 500.599 | 499.010 | 496.541 | 491.902 | 505.368 | 550.156 | 532.451 |
| Production cold | linux-6.12 | extension | 1 | 501.332 | 493.053 | 485.573 | 484.318 | 513.138 | 537.838 | 540.137 |
| Production cold | linux-6.12 | regex | 1 | 520.999 | 489.132 | 485.042 | 486.105 | 492.417 | 527.597 | — |
| Production cold | linux-6.12 | metadata | 1 | 671.146 | 668.219 | 673.250 | 671.183 | 684.686 | 828.092 | 710.629 |
| Production cold | linux-6.12 | sorted | 1 | 538.429 | 530.133 | 530.905 | 526.443 | 526.446 | 566.235 | 539.872 |
| Production cold | linux-6.12 | traversal-only | 1 | 493.543 | 493.952 | 487.678 | 493.080 | 503.752 | 525.755 | 544.759 |
| Production cold | linux-6.12 | first | 1 | 7.407 | 6.983 | 7.661 | 6.830 | 8.503 | 13.748 | — |
| Production cold | linux-6.12 | startup | 1 | 6.661 | 6.871 | 6.662 | 6.440 | 8.342 | 12.391 | — |
| Production cold | linux-6.12 | default | 8 | 88.566 | 87.399 | 88.368 | 88.753 | 90.877 | 116.242 | — |
| Production cold | linux-6.12 | all | 8 | 86.763 | 86.690 | 85.920 | 86.034 | 87.922 | 103.203 | — |
| Production cold | linux-6.12 | extension | 8 | 85.980 | 84.971 | 85.595 | 84.959 | 85.725 | 102.808 | — |
| Production cold | linux-6.12 | regex | 8 | 86.406 | 84.651 | 85.669 | 84.193 | 87.059 | 103.235 | — |
| Production cold | linux-6.12 | metadata | 8 | 145.759 | 142.958 | 143.665 | 142.809 | 148.022 | 191.639 | — |
| Production cold | linux-6.12 | sorted | 8 | 111.416 | 110.259 | 109.258 | 108.538 | 114.059 | 130.519 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 88.484 | 85.508 | 87.556 | 84.614 | 86.045 | 100.650 | — |
| Production cold | linux-6.12 | first | 8 | 7.420 | 6.968 | 7.520 | 6.961 | 8.350 | 15.213 | — |
| Production cold | linux-6.12 | startup | 8 | 6.729 | 6.643 | 6.535 | 6.409 | 7.932 | 12.275 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 468.120 | 473.853 | 482.639 | 541.516 | 461.526 | 511.808 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 471.371 | 481.685 | 467.875 | 469.823 | 449.647 | 480.133 | 472.303 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 507.656 | 507.462 | 499.653 | 487.869 | 504.710 | 512.127 | 560.887 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 464.434 | 445.009 | 457.154 | 455.963 | 482.614 | 471.190 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 506.204 | 499.554 | 519.690 | 489.409 | 504.305 | 567.681 | 537.377 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 459.613 | 454.729 | 454.953 | 450.819 | 463.261 | 479.340 | 471.974 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 461.324 | 441.674 | 439.590 | 450.160 | 459.866 | 465.951 | 509.299 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.016 | 7.454 | 7.835 | 7.327 | 8.632 | 14.237 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 7.031 | 7.151 | 6.938 | 6.790 | 8.204 | 12.543 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 81.112 | 80.960 | 81.633 | 81.425 | 80.554 | 95.803 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 73.990 | 73.207 | 74.200 | 73.301 | 75.991 | 86.149 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 74.514 | 74.099 | 73.300 | 72.581 | 74.949 | 85.685 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 77.101 | 75.903 | 76.856 | 76.373 | 78.504 | 90.593 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 87.967 | 89.096 | 88.050 | 88.873 | 91.027 | 109.801 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 88.378 | 87.802 | 88.420 | 87.875 | 89.224 | 100.862 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 73.410 | 72.718 | 73.681 | 72.542 | 74.997 | 85.274 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 7.872 | 7.458 | 7.947 | 7.413 | 8.663 | 15.239 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 7.101 | 6.727 | 6.904 | 6.816 | 8.240 | 12.471 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 10.896 | 10.820 | 10.818 | 10.783 | 12.604 | 24.498 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 10.469 | 10.479 | 10.483 | 10.463 | 11.715 | 23.487 | 20.875 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 10.800 | 10.792 | 10.839 | 10.773 | 12.052 | 25.028 | 24.443 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 10.226 | 10.234 | 10.267 | 10.198 | 11.599 | 17.888 | 22.694 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 6.376 | 6.511 | 6.359 | 6.410 | 9.392 | 13.135 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 6.171 | 6.206 | 6.168 | 6.188 | 8.911 | 12.303 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 6.274 | 6.173 | 6.149 | 6.234 | 8.861 | 13.330 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 5.804 | 5.940 | 5.928 | 5.861 | 8.730 | 11.687 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 401.021 | 398.395 | 398.016 | 399.697 | 404.897 | 422.572 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 399.098 | 402.433 | 398.755 | 396.614 | 400.134 | 417.492 | 425.911 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 394.592 | 396.015 | 400.195 | 396.510 | 396.978 | 419.748 | 431.322 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 393.827 | 392.397 | 392.195 | 396.871 | 396.514 | 404.663 | 415.173 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 66.176 | 65.105 | 66.100 | 65.102 | 73.649 | 82.458 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 62.687 | 61.589 | 62.154 | 61.553 | 67.585 | 75.334 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 62.489 | 62.240 | 62.719 | 61.833 | 67.755 | 77.210 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 62.189 | 62.146 | 62.546 | 61.894 | 68.721 | 74.115 | — |
