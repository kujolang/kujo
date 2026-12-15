| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 3/36 | 30/36 | 3/36 | 29/36 |
| Synthetic cold | 2/36 | 8/36 | 1/36 | 11/36 |
| Million entries warm | 7/8 | 7/8 | 8/8 | 8/8 |
| Production warm | 23/36 | 31/36 | 22/36 | 33/36 |
| Production cold | 4/36 | 21/36 | 7/36 | 20/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 1/8 | 5/8 | 1/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.831 | 1.066 | 1.812 | 1.049 | 0.982 | 3.380 | — |
| Synthetic warm | kujo-source | all | 1 | 1.449 | 0.778 | 1.455 | 0.770 | 0.805 | 1.823 | 0.937 |
| Synthetic warm | kujo-source | extension | 1 | 1.403 | 0.784 | 1.451 | 0.771 | 0.786 | 1.983 | 0.973 |
| Synthetic warm | kujo-source | regex | 1 | 1.367 | 0.779 | 1.391 | 0.736 | 0.797 | 1.808 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.474 | 0.852 | 1.495 | 0.844 | 0.873 | 2.199 | 0.998 |
| Synthetic warm | kujo-source | sorted | 1 | 2.495 | 1.898 | 2.522 | 1.899 | 1.910 | 2.898 | 1.937 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.340 | 0.751 | 1.450 | 0.750 | 0.843 | 1.600 | 0.878 |
| Synthetic warm | kujo-source | first | 1 | 1.275 | 0.662 | 1.298 | 0.657 | 0.672 | 1.418 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.182 | 0.644 | 1.225 | 0.626 | 0.636 | 0.983 | — |
| Synthetic warm | kujo-source | default | 8 | 2.036 | 1.323 | 2.035 | 1.436 | 1.340 | 4.651 | — |
| Synthetic warm | kujo-source | all | 8 | 1.811 | 1.161 | 1.812 | 1.172 | 1.168 | 3.255 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.876 | 1.195 | 1.930 | 1.205 | 1.212 | 4.358 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.928 | 1.200 | 2.003 | 1.184 | 1.228 | 3.314 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.004 | 1.202 | 1.963 | 1.278 | 1.215 | 3.581 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.899 | 2.258 | 3.024 | 2.297 | 2.245 | 4.385 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.902 | 1.123 | 1.860 | 1.175 | 1.191 | 3.128 | — |
| Synthetic warm | kujo-source | first | 8 | 1.275 | 0.661 | 1.326 | 0.657 | 0.676 | 2.869 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.210 | 0.645 | 1.291 | 0.642 | 0.637 | 1.057 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.267 | 2.466 | 3.199 | 2.503 | 2.653 | 7.604 | — |
| Synthetic warm | generated-30000 | all | 1 | 8.511 | 7.670 | 8.618 | 7.629 | 8.409 | 18.505 | 10.891 |
| Synthetic warm | generated-30000 | extension | 1 | 7.981 | 7.175 | 7.993 | 7.144 | 7.692 | 16.716 | 16.710 |
| Synthetic warm | generated-30000 | regex | 1 | 8.113 | 7.270 | 8.163 | 7.206 | 8.572 | 17.531 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 30.459 | 29.419 | 35.704 | 34.444 | 35.470 | 55.747 | 37.339 |
| Synthetic warm | generated-30000 | sorted | 1 | 14.850 | 13.821 | 14.858 | 13.969 | 14.705 | 23.953 | 15.748 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 7.709 | 6.788 | 7.834 | 6.853 | 7.933 | 13.995 | 14.054 |
| Synthetic warm | generated-30000 | first | 1 | 1.418 | 0.657 | 1.452 | 0.673 | 0.703 | 1.568 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.198 | 0.638 | 1.269 | 0.627 | 0.627 | 0.983 | — |
| Synthetic warm | generated-30000 | default | 8 | 2.890 | 2.005 | 3.037 | 2.043 | 2.285 | 7.283 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.273 | 4.405 | 5.265 | 4.365 | 4.842 | 11.424 | — |
| Synthetic warm | generated-30000 | extension | 8 | 4.981 | 4.080 | 5.128 | 4.173 | 4.414 | 9.538 | — |
| Synthetic warm | generated-30000 | regex | 8 | 4.860 | 4.371 | 5.035 | 4.122 | 4.690 | 11.222 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 10.188 | 8.891 | 9.872 | 8.841 | 9.883 | 21.363 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 11.246 | 10.429 | 11.129 | 10.587 | 11.071 | 15.979 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.510 | 4.027 | 4.558 | 3.724 | 4.269 | 9.079 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.308 | 0.671 | 1.411 | 0.645 | 0.665 | 3.026 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.184 | 0.601 | 1.250 | 0.615 | 0.650 | 0.995 | — |
| Synthetic cold | kujo-source | default | 1 | 20.747 | 13.488 | 20.615 | 13.353 | 12.047 | 20.053 | — |
| Synthetic cold | kujo-source | all | 1 | 16.032 | 9.440 | 15.987 | 9.487 | 8.985 | 14.174 | 15.783 |
| Synthetic cold | kujo-source | extension | 1 | 17.051 | 10.208 | 16.879 | 10.095 | 9.706 | 15.605 | 17.115 |
| Synthetic cold | kujo-source | regex | 1 | 16.944 | 10.109 | 17.318 | 10.080 | 9.122 | 15.330 | — |
| Synthetic cold | kujo-source | metadata | 1 | 16.333 | 10.004 | 16.501 | 10.220 | 9.405 | 15.562 | 16.245 |
| Synthetic cold | kujo-source | sorted | 1 | 29.810 | 29.035 | 28.538 | 28.431 | 28.939 | 28.636 | 27.619 |
| Synthetic cold | kujo-source | traversal-only | 1 | 17.082 | 10.533 | 18.311 | 10.673 | 9.721 | 15.772 | 17.834 |
| Synthetic cold | kujo-source | first | 1 | 15.464 | 8.874 | 15.274 | 8.922 | 8.424 | 13.313 | — |
| Synthetic cold | kujo-source | startup | 1 | 11.608 | 7.558 | 11.855 | 7.375 | 7.687 | 11.608 | — |
| Synthetic cold | kujo-source | default | 8 | 21.317 | 13.716 | 20.802 | 13.149 | 11.919 | 22.148 | — |
| Synthetic cold | kujo-source | all | 8 | 16.109 | 9.390 | 15.923 | 9.374 | 9.064 | 15.586 | — |
| Synthetic cold | kujo-source | extension | 8 | 16.247 | 9.667 | 16.181 | 9.534 | 8.981 | 16.126 | — |
| Synthetic cold | kujo-source | regex | 8 | 17.331 | 9.726 | 16.799 | 9.929 | 8.963 | 16.086 | — |
| Synthetic cold | kujo-source | metadata | 8 | 16.320 | 9.272 | 16.390 | 9.566 | 9.225 | 16.153 | — |
| Synthetic cold | kujo-source | sorted | 8 | 30.673 | 29.801 | 31.697 | 31.162 | 31.339 | 30.999 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 16.569 | 9.545 | 16.784 | 9.703 | 9.262 | 15.542 | — |
| Synthetic cold | kujo-source | first | 8 | 15.099 | 8.488 | 14.973 | 8.804 | 8.251 | 14.051 | — |
| Synthetic cold | kujo-source | startup | 8 | 11.781 | 7.577 | 11.753 | 7.643 | 7.824 | 11.389 | — |
| Synthetic cold | generated-30000 | default | 1 | 40.117 | 32.515 | 39.715 | 32.970 | 31.929 | 42.932 | — |
| Synthetic cold | generated-30000 | all | 1 | 68.980 | 63.238 | 70.438 | 63.465 | 63.063 | 85.595 | 75.023 |
| Synthetic cold | generated-30000 | extension | 1 | 72.092 | 62.528 | 72.824 | 64.504 | 63.804 | 79.427 | 83.266 |
| Synthetic cold | generated-30000 | regex | 1 | 72.471 | 66.548 | 71.616 | 63.272 | 64.919 | 80.307 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 143.860 | 135.302 | 139.203 | 134.916 | 135.133 | 167.712 | 147.237 |
| Synthetic cold | generated-30000 | sorted | 1 | 83.517 | 82.848 | 86.867 | 83.610 | 85.721 | 94.510 | 85.682 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 70.535 | 60.718 | 70.442 | 62.092 | 63.843 | 74.103 | 79.626 |
| Synthetic cold | generated-30000 | first | 1 | 15.048 | 8.238 | 14.680 | 8.299 | 7.999 | 13.395 | — |
| Synthetic cold | generated-30000 | startup | 1 | 11.554 | 7.465 | 11.265 | 7.080 | 7.639 | 11.403 | — |
| Synthetic cold | generated-30000 | default | 8 | 25.928 | 17.903 | 25.769 | 17.686 | 17.055 | 29.288 | — |
| Synthetic cold | generated-30000 | all | 8 | 25.628 | 18.689 | 24.538 | 19.368 | 17.898 | 28.666 | — |
| Synthetic cold | generated-30000 | extension | 8 | 25.085 | 18.642 | 24.833 | 18.471 | 18.238 | 27.844 | — |
| Synthetic cold | generated-30000 | regex | 8 | 26.139 | 20.018 | 25.866 | 18.640 | 18.111 | 30.301 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 51.775 | 45.356 | 50.962 | 44.423 | 45.627 | 61.504 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 42.162 | 42.573 | 42.072 | 40.887 | 40.835 | 46.843 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 24.900 | 18.508 | 26.303 | 18.343 | 17.869 | 27.399 | — |
| Synthetic cold | generated-30000 | first | 8 | 15.013 | 8.541 | 14.745 | 8.403 | 8.095 | 17.421 | — |
| Synthetic cold | generated-30000 | startup | 8 | 11.673 | 7.771 | 11.227 | 7.186 | 7.470 | 11.376 | — |
| Million entries warm | generated-1000000 | default | 1 | 54.451 | 53.288 | 54.250 | 53.239 | 59.864 | 177.588 | — |
| Million entries warm | generated-1000000 | all | 1 | 240.083 | 238.341 | 239.802 | 238.843 | 265.994 | 542.712 | 339.933 |
| Million entries warm | generated-1000000 | extension | 1 | 227.133 | 226.636 | 226.863 | 227.922 | 245.723 | 489.570 | 527.877 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 216.249 | 214.527 | 216.838 | 215.641 | 246.913 | 400.728 | 444.201 |
| Million entries warm | generated-1000000 | default | 8 | 25.188 | 23.684 | 24.656 | 23.818 | 27.845 | 81.527 | — |
| Million entries warm | generated-1000000 | all | 8 | 221.400 | 220.441 | 108.275 | 105.368 | 119.356 | 221.113 | — |
| Million entries warm | generated-1000000 | extension | 8 | 96.677 | 93.012 | 96.058 | 95.548 | 105.182 | 191.765 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 89.978 | 88.918 | 91.172 | 88.158 | 104.863 | 162.561 | — |
| Production warm | linux-6.12 | default | 1 | 41.426 | 40.275 | 41.156 | 40.150 | 42.689 | 87.038 | — |
| Production warm | linux-6.12 | all | 1 | 37.152 | 36.201 | 36.992 | 35.879 | 39.946 | 79.164 | 56.426 |
| Production warm | linux-6.12 | extension | 1 | 37.133 | 35.116 | 37.398 | 35.919 | 39.262 | 63.615 | 74.400 |
| Production warm | linux-6.12 | regex | 1 | 36.124 | 37.016 | 36.418 | 35.800 | 40.857 | 62.995 | — |
| Production warm | linux-6.12 | metadata | 1 | 119.492 | 118.054 | 119.048 | 118.344 | 124.224 | 227.548 | 138.932 |
| Production warm | linux-6.12 | sorted | 1 | 52.296 | 51.688 | 53.146 | 52.350 | 56.234 | 93.739 | 70.336 |
| Production warm | linux-6.12 | traversal-only | 1 | 35.300 | 34.578 | 35.607 | 35.122 | 38.694 | 59.027 | 66.856 |
| Production warm | linux-6.12 | first | 1 | 1.395 | 0.680 | 1.388 | 0.669 | 0.695 | 1.470 | — |
| Production warm | linux-6.12 | startup | 1 | 1.196 | 0.641 | 1.275 | 0.638 | 0.639 | 1.019 | — |
| Production warm | linux-6.12 | default | 8 | 16.626 | 15.711 | 16.736 | 15.477 | 17.448 | 35.776 | — |
| Production warm | linux-6.12 | all | 8 | 14.773 | 13.806 | 14.520 | 13.577 | 15.683 | 28.361 | — |
| Production warm | linux-6.12 | extension | 8 | 13.140 | 12.236 | 13.305 | 12.236 | 13.911 | 25.887 | — |
| Production warm | linux-6.12 | regex | 8 | 13.287 | 12.415 | 13.456 | 12.481 | 15.281 | 28.182 | — |
| Production warm | linux-6.12 | metadata | 8 | 37.718 | 36.519 | 36.997 | 36.138 | 39.768 | 70.929 | — |
| Production warm | linux-6.12 | sorted | 8 | 32.873 | 32.007 | 33.047 | 32.328 | 34.313 | 44.983 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 13.258 | 12.396 | 13.563 | 12.582 | 15.436 | 24.211 | — |
| Production warm | linux-6.12 | first | 8 | 1.403 | 0.689 | 1.477 | 0.693 | 0.682 | 2.693 | — |
| Production warm | linux-6.12 | startup | 8 | 1.224 | 0.627 | 1.300 | 0.635 | 0.652 | 1.007 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 31.309 | 30.027 | 31.019 | 30.322 | 30.647 | 55.875 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 20.069 | 19.512 | 19.367 | 18.749 | 19.542 | 39.059 | 32.328 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 19.343 | 18.447 | 20.401 | 19.062 | 19.974 | 30.449 | 41.210 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 19.876 | 18.746 | 20.327 | 18.839 | 21.016 | 31.238 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 48.353 | 47.420 | 48.831 | 47.683 | 49.792 | 91.310 | 61.481 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 30.877 | 29.617 | 30.876 | 28.893 | 30.712 | 48.813 | 41.576 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 22.877 | 20.547 | 22.746 | 21.810 | 22.701 | 32.034 | 40.307 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.395 | 0.680 | 1.390 | 0.706 | 0.694 | 1.497 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.292 | 0.658 | 1.354 | 0.653 | 0.654 | 1.045 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.836 | 13.928 | 14.561 | 13.672 | 13.778 | 27.544 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 9.805 | 8.988 | 9.950 | 9.142 | 10.068 | 17.383 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 8.558 | 7.982 | 8.780 | 7.925 | 8.830 | 15.822 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.909 | 7.772 | 8.927 | 7.869 | 9.200 | 15.811 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 16.271 | 15.398 | 16.334 | 15.613 | 17.101 | 31.076 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 17.905 | 17.182 | 18.246 | 16.965 | 18.130 | 24.039 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 9.047 | 8.103 | 9.366 | 8.302 | 9.387 | 15.136 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.436 | 0.674 | 1.485 | 0.676 | 0.687 | 2.651 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.233 | 0.642 | 1.266 | 0.636 | 0.623 | 1.039 | — |
| Production cold | linux-6.12 | default | 1 | 524.264 | 533.988 | 507.028 | 510.677 | 519.326 | 605.033 | — |
| Production cold | linux-6.12 | all | 1 | 511.787 | 505.720 | 502.181 | 499.167 | 511.513 | 555.989 | 544.461 |
| Production cold | linux-6.12 | extension | 1 | 499.972 | 498.524 | 510.486 | 492.702 | 500.608 | 526.675 | 554.232 |
| Production cold | linux-6.12 | regex | 1 | 504.106 | 491.549 | 492.930 | 493.142 | 490.610 | 529.696 | — |
| Production cold | linux-6.12 | metadata | 1 | 778.070 | 734.986 | 682.931 | 728.259 | 690.476 | 833.568 | 766.844 |
| Production cold | linux-6.12 | sorted | 1 | 533.112 | 513.056 | 519.061 | 518.901 | 519.831 | 551.578 | 531.326 |
| Production cold | linux-6.12 | traversal-only | 1 | 513.223 | 529.825 | 536.792 | 500.743 | 521.485 | 540.291 | 562.998 |
| Production cold | linux-6.12 | first | 1 | 16.237 | 9.247 | 15.337 | 8.884 | 8.613 | 13.968 | — |
| Production cold | linux-6.12 | startup | 1 | 11.730 | 7.826 | 12.067 | 7.692 | 7.875 | 11.775 | — |
| Production cold | linux-6.12 | default | 8 | 97.635 | 90.565 | 97.108 | 90.589 | 91.544 | 116.482 | — |
| Production cold | linux-6.12 | all | 8 | 95.425 | 87.479 | 96.016 | 88.743 | 88.119 | 103.983 | — |
| Production cold | linux-6.12 | extension | 8 | 97.709 | 86.162 | 94.063 | 87.411 | 87.243 | 99.967 | — |
| Production cold | linux-6.12 | regex | 8 | 93.786 | 87.099 | 94.200 | 87.050 | 86.852 | 103.153 | — |
| Production cold | linux-6.12 | metadata | 8 | 152.993 | 147.921 | 153.996 | 147.114 | 148.565 | 191.792 | — |
| Production cold | linux-6.12 | sorted | 8 | 120.870 | 116.190 | 118.491 | 113.835 | 115.083 | 132.962 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 95.290 | 87.110 | 94.078 | 86.736 | 87.973 | 99.015 | — |
| Production cold | linux-6.12 | first | 8 | 15.357 | 8.752 | 15.008 | 8.798 | 8.327 | 14.655 | — |
| Production cold | linux-6.12 | startup | 8 | 11.495 | 7.507 | 11.970 | 7.737 | 7.838 | 11.535 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 452.577 | 425.898 | 433.861 | 422.760 | 419.723 | 458.869 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 411.211 | 409.940 | 408.852 | 405.040 | 417.356 | 429.126 | 426.527 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 424.165 | 407.409 | 431.684 | 419.869 | 402.588 | 431.182 | 457.376 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 422.431 | 407.392 | 430.131 | 415.307 | 411.228 | 427.000 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 480.185 | 484.343 | 491.423 | 485.859 | 475.367 | 542.146 | 511.654 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 448.631 | 460.985 | 432.536 | 430.995 | 439.749 | 480.118 | 449.634 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 419.370 | 422.204 | 416.276 | 415.344 | 477.534 | 448.754 | 452.407 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 15.422 | 8.960 | 15.095 | 8.922 | 8.397 | 13.634 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 11.459 | 7.660 | 12.000 | 7.962 | 7.994 | 12.026 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 87.807 | 83.040 | 90.946 | 85.227 | 78.411 | 101.571 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 83.002 | 71.976 | 78.010 | 72.904 | 73.032 | 82.042 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 83.067 | 74.461 | 80.138 | 73.310 | 77.049 | 87.104 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 77.710 | 71.120 | 78.121 | 73.888 | 72.845 | 82.757 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 91.869 | 85.051 | 90.976 | 84.000 | 86.855 | 108.221 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 91.004 | 85.439 | 91.107 | 92.768 | 86.212 | 95.202 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 77.758 | 70.902 | 79.182 | 70.856 | 71.716 | 80.717 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 14.793 | 8.720 | 14.858 | 8.682 | 8.541 | 14.250 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 11.480 | 7.479 | 11.610 | 7.251 | 7.768 | 11.283 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 12.241 | 11.294 | 12.331 | 11.175 | 13.011 | 25.864 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 11.847 | 11.063 | 11.842 | 10.875 | 12.260 | 24.917 | 21.769 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 11.949 | 11.098 | 11.895 | 10.988 | 12.254 | 25.853 | 24.690 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 11.415 | 10.541 | 11.512 | 10.562 | 11.932 | 18.423 | 23.293 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.450 | 6.745 | 7.745 | 6.844 | 9.746 | 13.847 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.363 | 6.591 | 7.641 | 6.548 | 9.218 | 13.069 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.363 | 6.635 | 7.403 | 6.573 | 9.351 | 13.722 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 7.004 | 6.130 | 6.949 | 6.004 | 8.983 | 11.805 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 441.546 | 440.220 | 441.205 | 437.653 | 435.016 | 464.003 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 444.789 | 453.205 | 428.919 | 424.250 | 474.821 | 465.285 | 460.927 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 401.785 | 392.120 | 399.178 | 385.839 | 387.689 | 412.241 | 411.161 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 405.394 | 397.142 | 403.238 | 391.663 | 391.057 | 402.983 | 415.032 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 70.774 | 63.332 | 70.168 | 63.387 | 69.255 | 77.920 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 69.490 | 62.698 | 70.367 | 62.461 | 67.733 | 73.548 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 69.776 | 62.502 | 69.308 | 62.649 | 66.328 | 76.335 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 69.430 | 61.014 | 68.302 | 61.149 | 65.384 | 71.835 | — |
