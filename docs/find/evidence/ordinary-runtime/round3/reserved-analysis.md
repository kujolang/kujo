Of 29 previous losses, 19 now win. 10 still lose and 14 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.006841 | 0.039256 | 0.073645 | 1.013000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | -0.040793 | 0.153490 | 0.206160 | 0.881000 | 0 | 1 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.022000 | -0.068868 | -0.021611 | 2.710000 | -1 | -1 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.042500 | -0.083412 | -0.010894 | 2.666000 | 0 | -1 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.015125 | -0.007246 | 0.009833 | 0.592000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -0.808591 | 0.612551 | 0.069941 | 5.145000 | -7 | 0 | -1496 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.568648 | 0.444043 | 0.248911 | 5.011000 | -13 | 0 | -1840 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.460960 | 0.058370 | -0.260400 | 3.418000 | -14 | 0 | -1000 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.056081 | -0.345193 | -0.241934 | 3.083000 | -1 | -2 | -1072 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.009829 | 0.432177 | 0.466461 | 6.809000 | 6 | -1 | -1344 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.360112 | -0.926492 | -1.294861 | 2.933000 | 7 | 1 | -1352 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.226070 | -0.970176 | 0.349356 | 8.114000 | -5 | 0 | -976 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -2.436979 | 3.621377 | 14.167932 | 27.389000 | -12 | 0 | -1840 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | -3.837887 | 5.653307 | 6.224862 | 15.914000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | -0.592640 | 0.979631 | 2.703890 | 26.282000 | 47 | -3 | -1344 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.079181 | 0.664388 | -0.329209 | 24.661000 | 46 | 1 | -1080 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.863664 | -0.015736 | -1.251785 | 24.412000 | 60 | -6 | -1360 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 5.251013 | 96.623007 | 108.234881 | 390.273000 | -136 | -50 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 5.039045 | 78.482659 | 103.112070 | 383.850000 | -144 | -59 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | 0.118708 | -3.247450 | -1.040014 | 33.848000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | -0.051188 | 0.052413 | 0.014866 | 0.721000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 9.923195 | -13.193998 | -27.989937 | 98.689000 | -18 | 0 | -2040 |
| Production cold | linux-6.12 | all | kujo find | 1 | -7.807627 | 36.681112 | 88.179997 | 99.618000 | -6 | -1 | -1496 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.349713 | -6.187464 | 36.315623 | 99.045000 | -14 | -1 | -1840 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 25.168547 | -3.182178 | -13.335019 | 94.492000 | -6 | 0 | -1216 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 8.396076 | -13.525646 | 13.112680 | 94.444000 | -8 | 0 | -1488 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.819544 | 10.526187 | 39.268166 | 93.428000 | -12 | 0 | -1864 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 10.332249 | -31.404893 | -4.302004 | 277.888000 | -4 | 0 | -1216 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 0.554505 | -6.105057 | -10.466356 | 116.179000 | -6 | 0 | -1496 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 11.576497 | -0.449571 | 4.832888 | 115.279000 | -12 | 0 | -1840 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 3.361906 | -24.027126 | 9.044496 | 87.838000 | -14 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 5.095188 | 9.259499 | 11.217703 | 67.782000 | -7 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -2.303712 | 6.858518 | -0.431295 | 68.357000 | -14 | 0 | -1840 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 19.261131 | -35.933268 | -52.383735 | 68.000000 | -3 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -12.318734 | 21.557749 | -20.315733 | 80.250000 | -7 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.247229 | 40.456485 | -5.417934 | 80.160000 | -11 | 0 | -1840 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 3.574320 | -27.590557 | -9.830033 | 67.185000 | -7 | 0 | -1512 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.348473 | 1.071358 | -0.028811 | 126.160000 | -15 | -8 | 1344 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.356177 | 0.297011 | 0.341827 | 124.921000 | -32 | -13 | 576 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.049426 | -0.786890 | -2.487439 | 108.215000 | -25 | 0 | -1360 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | -2.631420 | 2.014935 | 1.464401 | 106.953000 | -41 | -14 | -1808 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | -1.954412 | 0.159193 | 2.888476 | 121.282000 | -28 | -10 | -1792 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -4.104378 | 14.052001 | 26.944425 | 62.095000 | -18 | 0 | -2040 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 12.273 | 2.414 | 9.169 | 9.859 | 9.980 |
| kujo-source | default | Kujo fd | 10.857 | 2.221 | 8.147 | 8.636 | 9.156 |
| kujo-source | default | Paired kujo find | 12.217 | 2.338 | 9.101 | 9.984 | 10.922 |
| kujo-source | default | Paired Kujo fd | 11.194 | 2.165 | 8.353 | 9.029 | 9.630 |
| kujo-source | default | Blood bfd | 13.438 | 2.583 | 9.501 | 11.096 | 11.103 |
| kujo-source | all | kujo find | 10.128 | 1.833 | 7.082 | 8.295 | 8.990 |
| kujo-source | all | Kujo fd | 9.423 | 1.781 | 7.414 | 7.719 | 8.014 |
| kujo-source | all | Paired kujo find | 10.431 | 1.868 | 8.099 | 8.458 | 8.563 |
| kujo-source | all | Paired Kujo fd | 9.314 | 1.789 | 7.237 | 7.586 | 7.608 |
| kujo-source | all | Blood bfd | 11.339 | 2.126 | 8.996 | 9.267 | 9.283 |
| kujo-source | extension | kujo find | 10.629 | 1.830 | 8.500 | 8.742 | 9.609 |
| kujo-source | extension | Kujo fd | 9.340 | 1.695 | 7.632 | 7.674 | 7.875 |
| kujo-source | extension | Paired kujo find | 10.533 | 1.905 | 8.480 | 8.551 | 9.448 |
| kujo-source | extension | Paired Kujo fd | 9.650 | 1.745 | 7.641 | 7.905 | 8.461 |
| kujo-source | extension | Blood bfd | 11.741 | 2.109 | 9.121 | 9.565 | 9.674 |
| kujo-source | regex | kujo find | 10.028 | 1.679 | 8.349 | 8.354 | 8.381 |
| kujo-source | regex | Kujo fd | 9.135 | 1.595 | 7.440 | 7.513 | 7.550 |
| kujo-source | regex | Paired kujo find | 10.419 | 1.776 | 8.380 | 8.643 | 9.903 |
| kujo-source | regex | Paired Kujo fd | 9.271 | 1.652 | 7.453 | 7.619 | 8.685 |
| kujo-source | regex | Blood bfd | 11.517 | 2.034 | 8.984 | 9.373 | 9.954 |
| kujo-source | metadata | kujo find | 11.258 | 2.082 | 8.205 | 9.167 | 9.444 |
| kujo-source | metadata | Kujo fd | 9.602 | 2.008 | 7.393 | 7.666 | 7.798 |
| kujo-source | metadata | Paired kujo find | 11.071 | 2.252 | 8.804 | 8.811 | 10.123 |
| kujo-source | metadata | Paired Kujo fd | 10.866 | 2.054 | 7.392 | 8.711 | 8.812 |
| kujo-source | metadata | Blood bfd | 11.353 | 2.315 | 8.209 | 8.936 | 9.853 |
| kujo-source | sorted | kujo find | 32.825 | 5.145 | 25.855 | 27.647 | 27.812 |
| kujo-source | sorted | Kujo fd | 32.657 | 5.011 | 27.463 | 27.575 | 27.952 |
| kujo-source | sorted | Paired kujo find | 32.755 | 5.133 | 27.566 | 27.622 | 27.698 |
| kujo-source | sorted | Paired Kujo fd | 32.408 | 5.194 | 26.443 | 27.395 | 27.704 |
| kujo-source | sorted | Blood bfd | 32.213 | 5.317 | 26.896 | 27.067 | 27.975 |
| kujo-source | traversal-only | kujo find | 9.345 | 1.673 | 7.556 | 7.648 | 7.712 |
| kujo-source | traversal-only | Kujo fd | 8.635 | 1.582 | 6.966 | 7.085 | 7.133 |
| kujo-source | traversal-only | Paired kujo find | 10.502 | 1.912 | 8.323 | 8.590 | 9.246 |
| kujo-source | traversal-only | Paired Kujo fd | 9.223 | 1.718 | 7.480 | 7.505 | 7.528 |
| kujo-source | traversal-only | Blood bfd | 10.564 | 2.027 | 8.347 | 8.537 | 8.574 |
| kujo-source | first | kujo find | 8.072 | 1.424 | 6.335 | 6.659 | 7.020 |
| kujo-source | first | Kujo fd | 7.394 | 1.327 | 5.923 | 6.067 | 7.211 |
| kujo-source | first | Paired kujo find | 8.421 | 1.459 | 6.595 | 6.962 | 10.576 |
| kujo-source | first | Paired Kujo fd | 7.564 | 1.343 | 6.201 | 6.263 | 6.559 |
| kujo-source | first | Blood bfd | 9.167 | 1.699 | 7.263 | 7.463 | 8.046 |
| kujo-source | startup | kujo find | 6.669 | 1.182 | 5.443 | 5.482 | 5.747 |
| kujo-source | startup | Kujo fd | 6.557 | 1.217 | 5.340 | 5.395 | 5.849 |
| kujo-source | startup | Paired kujo find | 7.125 | 1.328 | 5.750 | 5.771 | 6.656 |
| kujo-source | startup | Paired Kujo fd | 6.727 | 1.225 | 5.429 | 5.502 | 5.715 |
| kujo-source | startup | Blood bfd | 8.224 | 1.451 | 6.603 | 6.684 | 7.604 |
| generated-30000 | default | kujo find | 39.996 | 8.114 | 31.313 | 31.710 | 35.624 |
| generated-30000 | default | Kujo fd | 40.293 | 8.112 | 31.181 | 32.840 | 34.554 |
| generated-30000 | default | Paired kujo find | 39.647 | 8.028 | 29.846 | 31.619 | 33.272 |
| generated-30000 | default | Paired Kujo fd | 41.429 | 8.180 | 31.026 | 33.249 | 33.536 |
| generated-30000 | default | Blood bfd | 40.966 | 8.500 | 31.749 | 32.466 | 33.251 |
| generated-30000 | all | kujo find | 80.977 | 16.484 | 64.102 | 64.402 | 72.156 |
| generated-30000 | all | Kujo fd | 82.511 | 15.968 | 64.548 | 66.543 | 70.094 |
| generated-30000 | all | Paired kujo find | 85.033 | 16.481 | 68.232 | 68.398 | 69.313 |
| generated-30000 | all | Paired Kujo fd | 79.874 | 16.627 | 59.057 | 63.247 | 68.067 |
| generated-30000 | all | Blood bfd | 82.752 | 17.413 | 62.645 | 64.988 | 72.202 |
| generated-30000 | extension | kujo find | 82.895 | 15.794 | 61.241 | 66.520 | 68.438 |
| generated-30000 | extension | Kujo fd | 79.115 | 15.760 | 63.095 | 63.377 | 65.168 |
| generated-30000 | extension | Paired kujo find | 82.813 | 16.508 | 65.911 | 65.972 | 74.687 |
| generated-30000 | extension | Paired Kujo fd | 82.605 | 15.840 | 64.915 | 66.901 | 67.473 |
| generated-30000 | extension | Blood bfd | 83.948 | 17.098 | 62.629 | 66.850 | 70.454 |
| generated-30000 | regex | kujo find | 84.354 | 15.835 | 64.325 | 68.519 | 85.833 |
| generated-30000 | regex | Kujo fd | 82.546 | 15.748 | 65.779 | 66.163 | 68.376 |
| generated-30000 | regex | Paired kujo find | 79.127 | 15.950 | 62.333 | 63.177 | 83.290 |
| generated-30000 | regex | Paired Kujo fd | 82.596 | 16.186 | 63.721 | 66.338 | 70.419 |
| generated-30000 | regex | Blood bfd | 86.869 | 17.269 | 63.049 | 69.235 | 70.184 |
| generated-30000 | metadata | kujo find | 156.536 | 88.540 | 66.177 | 67.996 | 75.137 |
| generated-30000 | metadata | Kujo fd | 156.301 | 89.062 | 65.283 | 69.553 | 73.793 |
| generated-30000 | metadata | Paired kujo find | 159.639 | 88.289 | 68.322 | 71.350 | 78.235 |
| generated-30000 | metadata | Paired Kujo fd | 160.030 | 88.947 | 67.701 | 71.158 | 75.147 |
| generated-30000 | metadata | Blood bfd | 160.401 | 91.172 | 67.629 | 70.051 | 84.555 |
| generated-30000 | sorted | kujo find | 100.274 | 26.333 | 72.605 | 74.277 | 79.867 |
| generated-30000 | sorted | Kujo fd | 118.715 | 27.389 | 73.783 | 91.326 | 91.803 |
| generated-30000 | sorted | Paired kujo find | 102.502 | 26.604 | 75.387 | 75.898 | 82.914 |
| generated-30000 | sorted | Paired Kujo fd | 104.548 | 26.687 | 77.549 | 77.989 | 80.316 |
| generated-30000 | sorted | Blood bfd | 115.094 | 28.365 | 77.346 | 86.729 | 87.629 |
| generated-30000 | traversal-only | kujo find | 81.714 | 15.928 | 62.230 | 65.551 | 69.614 |
| generated-30000 | traversal-only | Kujo fd | 87.892 | 15.914 | 60.973 | 71.900 | 74.463 |
| generated-30000 | traversal-only | Paired kujo find | 82.071 | 15.676 | 61.725 | 66.588 | 66.889 |
| generated-30000 | traversal-only | Paired Kujo fd | 81.667 | 15.984 | 65.513 | 66.328 | 74.064 |
| generated-30000 | traversal-only | Blood bfd | 82.238 | 16.669 | 61.589 | 65.722 | 74.770 |
| generated-30000 | first | kujo find | 8.931 | 1.413 | 7.041 | 7.479 | 7.738 |
| generated-30000 | first | Kujo fd | 8.449 | 1.328 | 6.565 | 7.121 | 7.393 |
| generated-30000 | first | Paired kujo find | 9.350 | 1.508 | 7.171 | 7.780 | 7.967 |
| generated-30000 | first | Paired Kujo fd | 7.974 | 1.375 | 6.489 | 6.594 | 6.802 |
| generated-30000 | first | Blood bfd | 11.134 | 1.729 | 8.303 | 9.405 | 10.492 |
| generated-30000 | startup | kujo find | 7.202 | 1.261 | 5.938 | 6.011 | 6.058 |
| generated-30000 | startup | Kujo fd | 6.663 | 1.222 | 5.415 | 5.449 | 5.775 |
| generated-30000 | startup | Paired kujo find | 7.401 | 1.358 | 5.966 | 6.078 | 6.623 |
| generated-30000 | startup | Paired Kujo fd | 7.243 | 1.298 | 5.742 | 5.885 | 6.621 |
| generated-30000 | startup | Blood bfd | 8.759 | 1.594 | 7.145 | 7.146 | 8.285 |
| linux-6.12 | default | kujo find | 673.225 | 99.555 | 506.158 | 575.020 | 640.290 |
| linux-6.12 | default | Kujo fd | 689.810 | 98.689 | 518.458 | 592.422 | 606.050 |
| linux-6.12 | default | Paired kujo find | 666.742 | 105.936 | 546.491 | 564.082 | 627.369 |
| linux-6.12 | default | Paired Kujo fd | 717.800 | 102.605 | 540.121 | 611.316 | 629.640 |
| linux-6.12 | default | Blood bfd | 703.004 | 102.711 | 542.119 | 594.041 | 615.093 |
| linux-6.12 | all | kujo find | 745.138 | 99.618 | 547.522 | 642.995 | 675.342 |
| linux-6.12 | all | Kujo fd | 702.269 | 99.045 | 522.758 | 603.224 | 724.881 |
| linux-6.12 | all | Paired kujo find | 656.958 | 97.148 | 554.360 | 559.810 | 589.048 |
| linux-6.12 | all | Paired Kujo fd | 665.953 | 97.860 | 535.659 | 568.093 | 589.045 |
| linux-6.12 | all | Blood bfd | 708.457 | 102.595 | 520.831 | 605.862 | 688.237 |
| linux-6.12 | extension | kujo find | 656.866 | 94.492 | 523.633 | 562.374 | 604.208 |
| linux-6.12 | extension | Kujo fd | 646.511 | 95.157 | 537.768 | 549.841 | 586.727 |
| linux-6.12 | extension | Paired kujo find | 670.201 | 95.039 | 554.697 | 577.494 | 589.038 |
| linux-6.12 | extension | Paired Kujo fd | 662.423 | 91.550 | 520.896 | 566.348 | 617.649 |
| linux-6.12 | extension | Blood bfd | 660.048 | 93.787 | 538.963 | 564.129 | 600.961 |
| linux-6.12 | regex | kujo find | 636.813 | 94.444 | 527.060 | 546.472 | 585.321 |
| linux-6.12 | regex | Kujo fd | 660.865 | 93.428 | 522.333 | 564.533 | 600.500 |
| linux-6.12 | regex | Paired kujo find | 623.700 | 94.298 | 519.420 | 529.818 | 621.072 |
| linux-6.12 | regex | Paired Kujo fd | 621.597 | 91.010 | 511.311 | 530.333 | 656.208 |
| linux-6.12 | regex | Blood bfd | 650.339 | 103.325 | 540.801 | 552.179 | 675.459 |
| linux-6.12 | metadata | kujo find | 803.796 | 277.888 | 517.057 | 527.319 | 573.275 |
| linux-6.12 | metadata | Kujo fd | 797.998 | 278.583 | 512.910 | 519.415 | 623.354 |
| linux-6.12 | metadata | Paired kujo find | 808.098 | 278.130 | 514.933 | 532.536 | 543.747 |
| linux-6.12 | metadata | Paired Kujo fd | 799.089 | 278.877 | 510.575 | 519.712 | 533.448 |
| linux-6.12 | metadata | Blood bfd | 835.201 | 286.424 | 508.510 | 548.777 | 606.881 |
| linux-6.12 | sorted | kujo find | 649.945 | 116.179 | 526.035 | 530.777 | 575.943 |
| linux-6.12 | sorted | Kujo fd | 655.600 | 115.279 | 519.505 | 537.873 | 541.742 |
| linux-6.12 | sorted | Paired kujo find | 660.411 | 117.788 | 540.297 | 543.498 | 558.009 |
| linux-6.12 | sorted | Paired Kujo fd | 650.767 | 116.393 | 524.484 | 537.496 | 551.839 |
| linux-6.12 | sorted | Blood bfd | 656.050 | 119.730 | 496.143 | 532.543 | 548.060 |
| linux-6.12 | traversal-only | kujo find | 614.990 | 87.733 | 513.860 | 526.069 | 531.655 |
| linux-6.12 | traversal-only | Kujo fd | 615.326 | 87.838 | 520.455 | 526.588 | 553.184 |
| linux-6.12 | traversal-only | Paired kujo find | 618.291 | 89.843 | 504.100 | 526.400 | 536.402 |
| linux-6.12 | traversal-only | Paired Kujo fd | 606.282 | 88.341 | 513.316 | 517.941 | 535.098 |
| linux-6.12 | traversal-only | Blood bfd | 639.353 | 95.148 | 517.908 | 539.406 | 549.629 |
| linux-6.12 | first | kujo find | 7.999 | 1.410 | 6.464 | 6.589 | 6.749 |
| linux-6.12 | first | Kujo fd | 7.202 | 1.277 | 5.817 | 5.935 | 6.104 |
| linux-6.12 | first | Paired kujo find | 8.231 | 1.460 | 6.739 | 6.789 | 7.009 |
| linux-6.12 | first | Paired Kujo fd | 7.356 | 1.382 | 5.841 | 5.958 | 6.200 |
| linux-6.12 | first | Blood bfd | 9.301 | 1.722 | 7.518 | 7.565 | 7.648 |
| linux-6.12 | startup | kujo find | 6.982 | 1.271 | 5.543 | 5.713 | 6.166 |
| linux-6.12 | startup | Kujo fd | 6.620 | 1.220 | 5.327 | 5.415 | 5.485 |
| linux-6.12 | startup | Paired kujo find | 7.023 | 1.278 | 5.492 | 5.708 | 5.968 |
| linux-6.12 | startup | Paired Kujo fd | 6.803 | 1.272 | 5.356 | 5.531 | 5.830 |
| linux-6.12 | startup | Blood bfd | 8.575 | 1.553 | 6.672 | 6.954 | 7.100 |
| kubernetes-v1.32.0 | default | kujo find | 545.741 | 74.776 | 464.613 | 471.680 | 516.462 |
| kubernetes-v1.32.0 | default | Kujo fd | 552.805 | 76.309 | 470.061 | 478.931 | 521.932 |
| kubernetes-v1.32.0 | default | Paired kujo find | 558.715 | 76.160 | 471.326 | 482.555 | 483.517 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 553.084 | 76.529 | 472.515 | 475.996 | 483.588 |
| kubernetes-v1.32.0 | default | Blood bfd | 561.434 | 79.580 | 475.178 | 480.460 | 491.371 |
| kubernetes-v1.32.0 | all | kujo find | 535.131 | 67.782 | 449.932 | 467.349 | 489.876 |
| kubernetes-v1.32.0 | all | Kujo fd | 532.730 | 68.357 | 450.421 | 462.041 | 478.337 |
| kubernetes-v1.32.0 | all | Paired kujo find | 523.913 | 67.755 | 450.687 | 456.067 | 529.463 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 533.161 | 69.802 | 449.493 | 465.273 | 506.826 |
| kubernetes-v1.32.0 | all | Blood bfd | 525.871 | 67.866 | 452.689 | 458.226 | 486.983 |
| kubernetes-v1.32.0 | extension | kujo find | 608.579 | 68.000 | 507.982 | 540.579 | 588.025 |
| kubernetes-v1.32.0 | extension | Kujo fd | 644.049 | 72.139 | 509.720 | 571.910 | 689.073 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 660.963 | 68.992 | 461.586 | 591.971 | 622.460 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 667.356 | 76.128 | 485.038 | 595.614 | 706.162 |
| kubernetes-v1.32.0 | extension | Blood bfd | 644.512 | 71.697 | 499.713 | 572.926 | 670.484 |
| kubernetes-v1.32.0 | regex | kujo find | 675.960 | 73.248 | 553.817 | 603.218 | 662.501 |
| kubernetes-v1.32.0 | regex | Kujo fd | 669.319 | 72.832 | 531.939 | 596.487 | 691.790 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 651.574 | 68.385 | 542.337 | 583.762 | 645.628 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 644.945 | 70.776 | 508.453 | 574.169 | 650.706 |
| kubernetes-v1.32.0 | regex | Blood bfd | 690.049 | 76.150 | 532.960 | 611.589 | 696.714 |
| kubernetes-v1.32.0 | metadata | kujo find | 681.598 | 124.338 | 497.203 | 556.870 | 711.226 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 707.364 | 123.316 | 464.715 | 584.048 | 663.364 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 692.950 | 122.347 | 485.285 | 570.603 | 759.908 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 739.590 | 125.762 | 485.277 | 613.828 | 690.627 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 788.385 | 131.524 | 536.785 | 656.861 | 757.524 |
| kubernetes-v1.32.0 | sorted | kujo find | 597.185 | 80.250 | 496.128 | 516.935 | 592.919 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 616.084 | 80.160 | 463.005 | 533.144 | 550.765 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 617.501 | 79.358 | 463.547 | 538.536 | 617.877 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 621.502 | 80.715 | 457.683 | 538.543 | 597.301 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 575.628 | 80.747 | 462.499 | 497.201 | 554.383 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 523.111 | 67.185 | 449.612 | 455.481 | 464.877 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 527.620 | 66.252 | 444.788 | 462.586 | 490.591 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 532.941 | 68.146 | 453.800 | 464.795 | 492.898 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 528.408 | 67.115 | 449.931 | 461.293 | 471.655 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 550.702 | 69.367 | 458.884 | 482.051 | 497.126 |
| kubernetes-v1.32.0 | first | kujo find | 8.273 | 1.637 | 6.476 | 6.649 | 7.105 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.674 | 1.536 | 5.866 | 6.131 | 6.565 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.486 | 1.674 | 6.658 | 6.801 | 6.889 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.624 | 1.585 | 6.015 | 6.061 | 6.123 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.620 | 1.878 | 7.461 | 7.689 | 8.843 |
| kubernetes-v1.32.0 | startup | kujo find | 7.232 | 1.423 | 5.722 | 5.810 | 5.823 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.846 | 1.423 | 5.408 | 5.448 | 5.589 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.267 | 1.506 | 5.669 | 5.761 | 5.846 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.151 | 1.522 | 5.494 | 5.599 | 5.851 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.809 | 1.680 | 6.858 | 7.046 | 7.227 |
| generated-wide-16384 | default | kujo find | 390.632 | 54.576 | 5.360 | 336.056 | 449.007 |
| generated-wide-16384 | default | Kujo fd | 490.155 | 62.095 | 334.155 | 428.060 | 470.108 |
| generated-wide-16384 | default | Paired kujo find | 493.003 | 61.407 | 354.775 | 429.202 | 540.504 |
| generated-wide-16384 | default | Paired Kujo fd | 463.211 | 57.331 | 365.390 | 405.880 | 515.816 |
| generated-wide-16384 | default | Blood bfd | 476.103 | 62.817 | 367.168 | 413.286 | 565.668 |
| generated-wide-16384 | all | kujo find | 395.201 | 56.279 | 338.062 | 338.956 | 507.614 |
| generated-wide-16384 | all | Kujo fd | 399.236 | 56.656 | 337.649 | 342.690 | 505.939 |
| generated-wide-16384 | all | Paired kujo find | 424.748 | 57.939 | 329.873 | 367.603 | 483.808 |
| generated-wide-16384 | all | Paired Kujo fd | 425.588 | 56.664 | 329.751 | 368.913 | 371.486 |
| generated-wide-16384 | all | Blood bfd | 402.797 | 59.458 | 338.205 | 343.339 | 504.146 |
| generated-wide-16384 | extension | kujo find | 398.476 | 55.775 | 333.339 | 342.705 | 384.409 |
| generated-wide-16384 | extension | Kujo fd | 395.136 | 54.183 | 333.000 | 341.808 | 381.020 |
| generated-wide-16384 | extension | Paired kujo find | 390.808 | 56.664 | 332.147 | 334.144 | 359.580 |
| generated-wide-16384 | extension | Paired Kujo fd | 396.774 | 55.572 | 331.228 | 341.871 | 347.931 |
| generated-wide-16384 | extension | Blood bfd | 401.104 | 57.385 | 332.299 | 343.883 | 384.844 |
| generated-wide-16384 | traversal-only | kujo find | 398.430 | 55.294 | 328.723 | 342.756 | 346.162 |
| generated-wide-16384 | traversal-only | Kujo fd | 397.523 | 54.435 | 328.535 | 343.170 | 344.849 |
| generated-wide-16384 | traversal-only | Paired kujo find | 400.819 | 55.343 | 330.485 | 345.040 | 356.208 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 397.594 | 54.903 | 332.859 | 343.062 | 350.659 |
| generated-wide-16384 | traversal-only | Blood bfd | 401.216 | 56.884 | 332.245 | 343.961 | 346.133 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.242 | 0.843 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.105 | 0.790 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.186 | 0.749 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.263 | 0.785 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.248 | 0.822 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.164 | 0.142 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.297 | 0.245 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.367 | 0.242 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.279 | 0.212 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.163 | 0.085 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 2.301 | 0.820 | 2.702 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.876 | 1.019 | 1.394 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.970 | 0.897 | 1.786 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.479 | 1.153 | 2.019 |
| source | bfd | cold | 8 | 7 | 30 | 1.949 | 1.138 | 2.492 |
| source | kujo | warm | 8 | 7 | 30 | 0.581 | 0.350 | 1.441 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.393 | 0.248 | 1.595 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.546 | 0.406 | 2.016 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.376 | 0.179 | 1.571 |
| source | bfd | warm | 8 | 7 | 30 | 0.528 | 0.280 | 1.528 |
| wide | kujo | cold | 1 | 0 | 8210 | 426.940 | 60.325 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 463.392 | 61.936 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 455.775 | 57.002 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 496.036 | 61.495 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 511.057 | 81.757 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 41.658 | 20.295 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 35.200 | 17.212 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 40.753 | 20.098 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 35.167 | 17.260 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 45.375 | 22.347 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 520.952 | 90.316 | 2.015 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 538.356 | 91.250 | 3.658 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 526.868 | 86.203 | 2.231 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 481.200 | 92.407 | 3.096 |
| wide | bfd | cold | 8 | 7 | 8198 | 509.207 | 87.628 | 4.471 |
| wide | kujo | warm | 8 | 7 | 8210 | 153.902 | 76.909 | 4.729 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 157.581 | 78.200 | 2.376 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 157.966 | 78.368 | 3.553 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 157.419 | 78.246 | 2.108 |
| wide | bfd | warm | 8 | 7 | 8198 | 157.254 | 79.134 | 3.535 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.820 | 3.327 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.471 | 3.660 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.392 | 3.713 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.018 | 3.660 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.039 | 3.466 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.461 | 0.646 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.356 | 0.352 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.236 | 0.326 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.417 | 0.409 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.292 | 0.294 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.937 | 3.764 | 1.564 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.862 | 3.373 | 2.096 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 2.058 | 3.972 | 2.166 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.873 | 3.776 | 1.903 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.846 | 3.782 | 2.835 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.575 | 0.632 | 1.263 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.532 | 0.834 | 1.464 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.557 | 0.463 | 1.946 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.551 | 0.477 | 1.419 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.472 | 0.366 | 1.579 |
| generated-default | kujo | cold | 1 | 0 | 314 | 16.576 | 12.105 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 21.839 | 15.249 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 23.975 | 15.244 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 21.778 | 14.866 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 17.825 | 12.487 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 3.533 | 1.479 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 3.564 | 1.574 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 3.744 | 1.671 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.428 | 1.040 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 5.079 | 2.079 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 22.390 | 17.744 | 50.281 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 22.622 | 16.653 | 50.399 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 22.576 | 16.905 | 52.064 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 23.072 | 17.898 | 49.243 |
| generated-default | bfd | cold | 8 | 7 | 314 | 26.171 | 20.951 | 47.591 |
| generated-default | kujo | warm | 8 | 7 | 314 | 6.157 | 2.831 | 18.976 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.980 | 2.724 | 19.052 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 6.032 | 2.634 | 18.134 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.024 | 2.865 | 18.399 |
| generated-default | bfd | warm | 8 | 7 | 314 | 6.650 | 2.866 | 17.899 |
