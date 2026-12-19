| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 3/36 | 26/36 | 3/36 | 30/36 |
| Synthetic cold | 3/36 | 6/36 | 1/36 | 7/36 |
| Million entries warm | 7/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 25/36 | 30/36 | 24/36 | 32/36 |
| Production cold | 5/36 | 13/36 | 4/36 | 19/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 0/8 | 6/8 | 1/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 2.014 | 1.123 | 1.977 | 1.060 | 1.018 | 3.495 | — |
| Synthetic warm | kujo-source | all | 1 | 1.682 | 0.828 | 1.644 | 0.809 | 0.842 | 1.918 | 0.952 |
| Synthetic warm | kujo-source | extension | 1 | 1.623 | 0.807 | 1.625 | 0.794 | 0.846 | 2.175 | 1.006 |
| Synthetic warm | kujo-source | regex | 1 | 1.684 | 0.829 | 1.683 | 0.760 | 0.872 | 1.888 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.742 | 0.918 | 1.783 | 0.886 | 0.882 | 2.383 | 1.024 |
| Synthetic warm | kujo-source | sorted | 1 | 2.741 | 1.906 | 2.859 | 1.909 | 1.959 | 3.044 | 1.908 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.569 | 0.792 | 1.629 | 0.774 | 0.892 | 1.683 | 0.882 |
| Synthetic warm | kujo-source | first | 1 | 1.502 | 0.721 | 1.557 | 0.683 | 0.713 | 1.526 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.474 | 0.659 | 1.481 | 0.661 | 0.666 | 1.085 | — |
| Synthetic warm | kujo-source | default | 8 | 2.537 | 1.525 | 2.573 | 1.511 | 1.432 | 6.114 | — |
| Synthetic warm | kujo-source | all | 8 | 2.301 | 1.228 | 2.259 | 1.192 | 1.276 | 3.434 | — |
| Synthetic warm | kujo-source | extension | 8 | 2.193 | 1.274 | 2.212 | 1.245 | 1.240 | 4.450 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.259 | 1.273 | 2.234 | 1.169 | 1.240 | 4.295 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.206 | 1.240 | 2.227 | 1.211 | 1.302 | 3.686 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.170 | 2.311 | 3.360 | 2.334 | 2.411 | 4.476 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 2.204 | 1.237 | 2.078 | 1.135 | 1.275 | 4.268 | — |
| Synthetic warm | kujo-source | first | 8 | 1.618 | 0.716 | 1.620 | 0.717 | 0.718 | 2.908 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.422 | 0.666 | 1.522 | 0.673 | 0.659 | 1.089 | — |
| Synthetic warm | generated-30000 | default | 1 | 3.639 | 2.593 | 3.646 | 2.554 | 2.853 | 8.061 | — |
| Synthetic warm | generated-30000 | all | 1 | 9.609 | 8.568 | 9.706 | 8.595 | 9.605 | 19.440 | 11.892 |
| Synthetic warm | generated-30000 | extension | 1 | 8.429 | 7.466 | 8.532 | 7.588 | 8.028 | 17.245 | 17.342 |
| Synthetic warm | generated-30000 | regex | 1 | 8.598 | 7.562 | 8.680 | 7.529 | 9.045 | 17.875 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 37.695 | 36.752 | 38.401 | 37.057 | 39.326 | 62.914 | 40.293 |
| Synthetic warm | generated-30000 | sorted | 1 | 15.971 | 14.762 | 15.967 | 14.813 | 16.065 | 25.006 | 16.909 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 8.485 | 7.379 | 8.422 | 7.273 | 8.417 | 14.645 | 14.431 |
| Synthetic warm | generated-30000 | first | 1 | 1.501 | 0.686 | 1.464 | 0.650 | 0.691 | 1.555 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.384 | 0.648 | 1.377 | 0.648 | 0.653 | 1.034 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.156 | 2.131 | 3.122 | 2.042 | 2.126 | 6.361 | — |
| Synthetic warm | generated-30000 | all | 8 | 5.720 | 4.530 | 5.649 | 4.707 | 5.054 | 11.452 | — |
| Synthetic warm | generated-30000 | extension | 8 | 5.316 | 4.159 | 5.294 | 4.217 | 4.940 | 9.968 | — |
| Synthetic warm | generated-30000 | regex | 8 | 5.609 | 4.116 | 5.396 | 4.189 | 5.020 | 11.348 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 13.124 | 12.582 | 13.396 | 12.227 | 12.925 | 23.973 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 12.149 | 11.292 | 12.274 | 11.224 | 11.659 | 17.646 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 4.905 | 3.836 | 4.974 | 3.950 | 4.621 | 8.644 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.578 | 0.715 | 1.562 | 0.685 | 0.700 | 3.169 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.430 | 0.661 | 1.470 | 0.652 | 0.652 | 1.094 | — |
| Synthetic cold | kujo-source | default | 1 | 20.944 | 13.598 | 23.071 | 13.320 | 12.145 | 20.226 | — |
| Synthetic cold | kujo-source | all | 1 | 16.905 | 10.265 | 18.284 | 10.113 | 8.972 | 15.396 | 15.112 |
| Synthetic cold | kujo-source | extension | 1 | 18.093 | 11.145 | 22.410 | 10.804 | 10.402 | 16.745 | 18.087 |
| Synthetic cold | kujo-source | regex | 1 | 18.465 | 11.310 | 20.612 | 11.267 | 9.970 | 16.648 | — |
| Synthetic cold | kujo-source | metadata | 1 | 18.113 | 11.040 | 19.819 | 11.201 | 10.138 | 16.677 | 18.156 |
| Synthetic cold | kujo-source | sorted | 1 | 32.686 | 33.129 | 34.055 | 33.072 | 33.083 | 33.681 | 31.610 |
| Synthetic cold | kujo-source | traversal-only | 1 | 19.242 | 11.447 | 20.739 | 11.219 | 10.146 | 16.019 | 19.058 |
| Synthetic cold | kujo-source | first | 1 | 16.744 | 9.733 | 18.316 | 9.406 | 8.824 | 14.246 | — |
| Synthetic cold | kujo-source | startup | 1 | 12.682 | 8.889 | 14.803 | 9.020 | 8.132 | 12.457 | — |
| Synthetic cold | kujo-source | default | 8 | 24.522 | 15.128 | 25.767 | 14.699 | 13.235 | 23.323 | — |
| Synthetic cold | kujo-source | all | 8 | 17.776 | 10.704 | 20.408 | 10.250 | 9.804 | 16.400 | — |
| Synthetic cold | kujo-source | extension | 8 | 17.709 | 11.970 | 20.538 | 11.077 | 9.568 | 17.691 | — |
| Synthetic cold | kujo-source | regex | 8 | 18.766 | 11.013 | 21.433 | 10.690 | 9.730 | 17.853 | — |
| Synthetic cold | kujo-source | metadata | 8 | 18.023 | 10.738 | 20.459 | 10.518 | 10.128 | 17.853 | — |
| Synthetic cold | kujo-source | sorted | 8 | 33.201 | 32.848 | 32.077 | 33.163 | 33.438 | 33.391 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 19.695 | 11.592 | 20.641 | 10.593 | 9.708 | 16.683 | — |
| Synthetic cold | kujo-source | first | 8 | 17.560 | 9.755 | 19.461 | 9.336 | 8.715 | 15.299 | — |
| Synthetic cold | kujo-source | startup | 8 | 12.521 | 8.196 | 15.042 | 8.056 | 8.661 | 12.221 | — |
| Synthetic cold | generated-30000 | default | 1 | 42.882 | 34.946 | 46.389 | 35.060 | 33.982 | 44.644 | — |
| Synthetic cold | generated-30000 | all | 1 | 71.353 | 63.925 | 75.599 | 67.717 | 64.096 | 80.117 | 76.022 |
| Synthetic cold | generated-30000 | extension | 1 | 73.151 | 67.908 | 75.039 | 64.652 | 63.537 | 80.400 | 83.919 |
| Synthetic cold | generated-30000 | regex | 1 | 76.315 | 74.253 | 85.370 | 72.751 | 69.237 | 87.558 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 162.501 | 156.473 | 155.772 | 146.291 | 150.829 | 180.713 | 159.022 |
| Synthetic cold | generated-30000 | sorted | 1 | 98.760 | 92.981 | 100.217 | 96.607 | 99.240 | 110.758 | 92.419 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 80.769 | 72.635 | 79.485 | 71.054 | 72.672 | 81.024 | 92.454 |
| Synthetic cold | generated-30000 | first | 1 | 17.558 | 10.577 | 19.570 | 9.716 | 8.585 | 14.974 | — |
| Synthetic cold | generated-30000 | startup | 1 | 12.886 | 8.259 | 15.020 | 8.058 | 8.182 | 13.037 | — |
| Synthetic cold | generated-30000 | default | 8 | 32.363 | 21.004 | 31.858 | 20.715 | 20.480 | 30.598 | — |
| Synthetic cold | generated-30000 | all | 8 | 29.668 | 21.477 | 30.971 | 21.235 | 20.421 | 29.911 | — |
| Synthetic cold | generated-30000 | extension | 8 | 27.825 | 20.274 | 30.132 | 19.808 | 18.726 | 31.006 | — |
| Synthetic cold | generated-30000 | regex | 8 | 28.361 | 21.407 | 30.390 | 20.525 | 19.515 | 31.377 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 56.541 | 48.521 | 58.560 | 48.813 | 48.387 | 65.652 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 45.467 | 44.655 | 45.067 | 46.167 | 44.877 | 48.719 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 27.026 | 19.476 | 28.913 | 19.250 | 18.567 | 27.791 | — |
| Synthetic cold | generated-30000 | first | 8 | 16.557 | 9.406 | 18.651 | 9.025 | 8.784 | 15.091 | — |
| Synthetic cold | generated-30000 | startup | 8 | 12.268 | 8.092 | 14.484 | 8.170 | 7.867 | 12.402 | — |
| Million entries warm | generated-1000000 | default | 1 | 56.274 | 55.141 | 55.317 | 54.286 | 61.897 | 174.643 | — |
| Million entries warm | generated-1000000 | all | 1 | 241.996 | 241.664 | 243.392 | 241.374 | 272.330 | 536.017 | 341.434 |
| Million entries warm | generated-1000000 | extension | 1 | 228.375 | 228.393 | 229.536 | 226.862 | 246.637 | 485.991 | 528.914 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 217.041 | 215.816 | 218.425 | 215.945 | 247.166 | 400.999 | 442.810 |
| Million entries warm | generated-1000000 | default | 8 | 25.370 | 23.846 | 24.866 | 23.743 | 27.775 | 78.583 | — |
| Million entries warm | generated-1000000 | all | 8 | 241.353 | 103.981 | 107.195 | 105.226 | 120.155 | 203.528 | — |
| Million entries warm | generated-1000000 | extension | 8 | 94.497 | 93.114 | 95.358 | 94.457 | 105.085 | 190.230 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 87.900 | 86.532 | 89.927 | 87.398 | 104.018 | 162.223 | — |
| Production warm | linux-6.12 | default | 1 | 42.261 | 41.040 | 42.079 | 41.370 | 43.574 | 87.360 | — |
| Production warm | linux-6.12 | all | 1 | 37.362 | 36.581 | 37.380 | 36.505 | 40.452 | 78.919 | 56.790 |
| Production warm | linux-6.12 | extension | 1 | 35.559 | 34.915 | 35.580 | 34.322 | 36.841 | 60.108 | 73.072 |
| Production warm | linux-6.12 | regex | 1 | 35.631 | 34.217 | 35.164 | 33.672 | 39.912 | 61.808 | — |
| Production warm | linux-6.12 | metadata | 1 | 118.360 | 117.303 | 118.612 | 117.651 | 124.009 | 222.061 | 138.942 |
| Production warm | linux-6.12 | sorted | 1 | 53.851 | 52.921 | 53.505 | 52.091 | 56.787 | 93.130 | 70.036 |
| Production warm | linux-6.12 | traversal-only | 1 | 35.659 | 34.159 | 35.209 | 33.360 | 38.306 | 60.953 | 67.011 |
| Production warm | linux-6.12 | first | 1 | 1.350 | 0.651 | 1.366 | 0.640 | 0.678 | 1.410 | — |
| Production warm | linux-6.12 | startup | 1 | 1.202 | 0.618 | 1.217 | 0.633 | 0.615 | 0.985 | — |
| Production warm | linux-6.12 | default | 8 | 16.245 | 15.707 | 16.370 | 15.657 | 17.361 | 34.018 | — |
| Production warm | linux-6.12 | all | 8 | 14.660 | 14.103 | 15.011 | 13.912 | 15.831 | 29.682 | — |
| Production warm | linux-6.12 | extension | 8 | 13.296 | 12.362 | 13.336 | 12.336 | 14.504 | 26.692 | — |
| Production warm | linux-6.12 | regex | 8 | 13.201 | 12.389 | 13.235 | 12.205 | 15.148 | 27.147 | — |
| Production warm | linux-6.12 | metadata | 8 | 37.686 | 37.184 | 37.855 | 36.420 | 40.612 | 71.291 | — |
| Production warm | linux-6.12 | sorted | 8 | 33.315 | 32.913 | 33.397 | 31.687 | 33.938 | 44.460 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 12.727 | 12.002 | 12.870 | 12.046 | 14.172 | 24.937 | — |
| Production warm | linux-6.12 | first | 8 | 1.380 | 0.685 | 1.422 | 0.652 | 0.671 | 2.762 | — |
| Production warm | linux-6.12 | startup | 8 | 1.242 | 0.618 | 1.250 | 0.607 | 0.627 | 0.985 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 32.322 | 31.106 | 31.711 | 30.869 | 32.147 | 57.202 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 31.023 | 31.553 | 33.506 | 28.617 | 35.995 | 52.636 | 45.227 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 20.194 | 19.644 | 20.471 | 19.416 | 19.392 | 30.768 | 40.960 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 18.943 | 18.282 | 18.971 | 18.253 | 19.822 | 30.297 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 49.393 | 48.399 | 49.500 | 48.538 | 50.263 | 89.584 | 62.590 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 31.604 | 30.519 | 31.463 | 30.364 | 31.855 | 47.989 | 42.759 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 24.334 | 23.320 | 24.607 | 23.219 | 24.611 | 34.163 | 41.498 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.358 | 0.668 | 1.376 | 0.648 | 0.655 | 1.408 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.257 | 0.620 | 1.277 | 0.615 | 0.635 | 1.064 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 14.816 | 13.693 | 14.820 | 13.876 | 14.265 | 26.659 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 10.490 | 9.706 | 10.561 | 9.595 | 10.830 | 18.265 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 9.131 | 8.467 | 9.299 | 8.312 | 9.262 | 16.127 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 8.762 | 7.785 | 8.875 | 7.782 | 9.491 | 15.923 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 17.093 | 15.784 | 17.248 | 15.971 | 17.558 | 30.917 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 16.441 | 15.825 | 16.439 | 15.432 | 17.257 | 22.638 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 8.804 | 8.039 | 8.922 | 7.839 | 8.893 | 15.065 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.334 | 0.650 | 1.426 | 0.667 | 0.634 | 2.618 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.264 | 0.630 | 1.261 | 0.629 | 0.617 | 0.996 | — |
| Production cold | linux-6.12 | default | 1 | 599.062 | 559.934 | 580.116 | 545.272 | 596.663 | 632.480 | — |
| Production cold | linux-6.12 | all | 1 | 552.425 | 551.133 | 562.090 | 541.331 | 549.679 | 629.238 | 544.864 |
| Production cold | linux-6.12 | extension | 1 | 512.602 | 505.784 | 520.401 | 513.913 | 523.807 | 543.272 | 565.489 |
| Production cold | linux-6.12 | regex | 1 | 512.929 | 509.625 | 514.752 | 500.923 | 503.127 | 529.923 | — |
| Production cold | linux-6.12 | metadata | 1 | 695.576 | 706.613 | 718.855 | 695.897 | 704.089 | 856.272 | 740.689 |
| Production cold | linux-6.12 | sorted | 1 | 552.352 | 568.131 | 557.396 | 556.517 | 566.003 | 622.471 | 564.534 |
| Production cold | linux-6.12 | traversal-only | 1 | 542.483 | 551.897 | 525.326 | 534.063 | 534.579 | 575.639 | 560.568 |
| Production cold | linux-6.12 | first | 1 | 16.689 | 9.760 | 19.111 | 9.852 | 9.091 | 14.703 | — |
| Production cold | linux-6.12 | startup | 1 | 12.501 | 8.393 | 14.420 | 8.366 | 8.317 | 12.879 | — |
| Production cold | linux-6.12 | default | 8 | 104.160 | 94.162 | 101.517 | 94.260 | 93.334 | 118.257 | — |
| Production cold | linux-6.12 | all | 8 | 98.172 | 91.659 | 102.239 | 98.497 | 91.645 | 107.013 | — |
| Production cold | linux-6.12 | extension | 8 | 98.951 | 93.812 | 103.843 | 92.392 | 94.962 | 107.201 | — |
| Production cold | linux-6.12 | regex | 8 | 96.383 | 88.105 | 98.173 | 87.882 | 88.510 | 103.102 | — |
| Production cold | linux-6.12 | metadata | 8 | 152.209 | 145.917 | 155.572 | 145.606 | 148.136 | 194.148 | — |
| Production cold | linux-6.12 | sorted | 8 | 119.074 | 113.373 | 121.039 | 112.376 | 112.643 | 131.803 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 99.661 | 92.888 | 100.902 | 92.604 | 91.505 | 104.304 | — |
| Production cold | linux-6.12 | first | 8 | 16.525 | 9.961 | 18.930 | 9.387 | 8.973 | 15.461 | — |
| Production cold | linux-6.12 | startup | 8 | 12.392 | 8.621 | 14.597 | 8.280 | 8.353 | 12.841 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 470.146 | 464.616 | 484.302 | 479.456 | 471.465 | 497.345 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 444.760 | 443.263 | 483.695 | 468.141 | 436.732 | 470.117 | 469.894 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 486.553 | 465.329 | 477.865 | 459.764 | 465.912 | 467.172 | 501.867 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 450.716 | 438.190 | 451.077 | 458.403 | 440.342 | 448.874 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 502.365 | 508.346 | 505.850 | 496.219 | 495.817 | 556.511 | 535.988 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 471.193 | 474.863 | 487.541 | 466.811 | 476.428 | 480.101 | 488.475 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 444.942 | 439.521 | 469.219 | 438.015 | 441.326 | 457.718 | 475.001 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 16.617 | 9.896 | 18.778 | 9.472 | 8.993 | 14.473 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 12.675 | 8.524 | 14.689 | 8.193 | 8.446 | 12.772 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 89.925 | 81.686 | 93.960 | 82.518 | 81.638 | 96.748 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 80.750 | 74.899 | 84.056 | 73.642 | 74.948 | 86.136 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 79.703 | 74.526 | 82.797 | 74.109 | 73.662 | 85.118 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 80.486 | 74.788 | 90.415 | 82.518 | 74.431 | 84.104 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 93.856 | 86.117 | 96.281 | 85.279 | 87.282 | 107.367 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 97.159 | 88.882 | 96.759 | 89.953 | 89.340 | 101.634 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 81.122 | 73.932 | 85.255 | 73.063 | 73.861 | 82.658 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 16.578 | 9.921 | 18.544 | 9.453 | 8.978 | 15.449 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 12.824 | 8.571 | 14.996 | 8.511 | 8.416 | 12.742 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 14.963 | 14.163 | 15.728 | 14.559 | 16.791 | 29.164 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 16.383 | 15.471 | 16.766 | 15.559 | 16.897 | 30.269 | 26.031 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 15.085 | 14.273 | 15.263 | 13.789 | 15.635 | 29.732 | 27.656 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 14.412 | 13.507 | 14.389 | 13.290 | 14.765 | 20.939 | 25.598 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 7.941 | 7.075 | 8.129 | 6.862 | 10.043 | 14.361 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 7.583 | 6.713 | 7.726 | 6.595 | 9.422 | 12.895 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 7.573 | 6.675 | 7.696 | 6.715 | 9.637 | 14.170 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 6.833 | 6.089 | 6.963 | 5.866 | 9.040 | 11.836 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 416.424 | 409.856 | 428.231 | 414.296 | 413.513 | 431.976 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 421.552 | 418.838 | 410.789 | 407.494 | 407.386 | 439.115 | 423.009 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 461.075 | 404.205 | 425.060 | 401.641 | 426.045 | 426.463 | 424.868 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 453.207 | 425.650 | 442.049 | 418.882 | 415.618 | 438.005 | 450.794 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 71.798 | 64.190 | 74.373 | 64.745 | 69.954 | 79.040 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 69.877 | 63.064 | 72.385 | 63.813 | 66.464 | 75.296 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 69.693 | 63.658 | 72.511 | 63.487 | 66.420 | 75.665 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 71.346 | 63.492 | 72.664 | 62.726 | 66.519 | 73.444 | — |
