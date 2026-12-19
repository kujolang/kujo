Of 17 previous losses, 11 now win. 6 still lose and 16 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | kujo find | 8 | -0.045254 | 0.010429 | 0.026964 | 0.610000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | -0.089154 | 0.077033 | 0.020267 | 4.723000 | 14 | 2 | 0 |
| Synthetic warm | generated-30000 | default | Kujo fd | 8 | -0.071211 | 0.069816 | 0.100364 | 4.899000 | 37 | 8 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -1.142208 | 0.637114 | 0.532031 | 3.215000 | -17 | 0 | -1008 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -1.506779 | 0.119168 | 0.318055 | 3.201000 | -7 | -1 | -1040 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.422154 | 0.662543 | 0.877845 | 6.323000 | -9 | -1 | -1328 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.937102 | 1.021467 | 0.973733 | 6.206000 | -6 | -2 | -1808 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.852332 | -0.765916 | 0.611370 | 12.791000 | 11 | -5 | -1528 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -6.822662 | 0.092404 | 0.552935 | 25.069000 | 28 | -4 | -1080 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -1.487151 | 105.360184 | 118.613660 | 383.357000 | -122 | -61 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -3.625757 | 101.760782 | 116.063401 | 384.472000 | -99 | -67 | 0 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 2.007461 | -1.859441 | -18.210273 | 88.848000 | -5 | 0 | -1152 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 7.094313 | -56.493645 | -57.053278 | 272.131000 | -7 | -2 | -1128 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 1.484119 | -48.628389 | -78.782388 | 270.202000 | -11 | -1 | -1584 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | 0.040266 | 0.788768 | 0.506784 | 144.804000 | -52 | -25 | -568 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -10.519406 | 16.672423 | 12.961252 | 78.115000 | 1 | 1 | 576 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 17.165414 | -1.884797 | 1.549176 | 65.410000 | -8 | 0 | -1408 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 19.117117 | 0.746224 | -4.361093 | 66.663000 | -11 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -3.873437 | 0.146225 | -7.287203 | 64.811000 | -7 | 0 | -1152 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -9.394348 | 4.778751 | -11.967146 | 65.791000 | -10 | 0 | -1608 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 16.077044 | -15.236722 | -21.295301 | 114.792000 | -8 | 0 | -1584 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 35.558767 | -30.696229 | -46.357002 | 73.402000 | -8 | 0 | -1408 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 12.572759 | -20.190181 | 1.790183 | 74.302000 | -13 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -22.362766 | 6.575729 | 7.430060 | 65.902000 | -5 | 0 | -640 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -36.154841 | 4.533742 | -0.659737 | 64.410000 | -7 | 0 | -1096 |
| Production cold | kubernetes-v1.32.0 | startup | Kujo fd | 1 | -4.660235 | 0.043911 | 1.203369 | 1.122000 | -11 | 0 | -1696 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 4.697636 | 1.780178 | -0.118390 | 126.823000 | -23 | -11 | 1336 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 2.481257 | 1.251130 | 0.244938 | 126.742000 | -24 | -5 | 552 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -2.528410 | 3.086526 | 11.601897 | 58.410000 | -8 | 0 | -1408 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.605703 | -3.929818 | 4.999910 | 57.436000 | -12 | 0 | -1864 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -18.028526 | 12.710262 | 6.403505 | 59.262000 | -11 | 0 | -1608 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 4.405955 | -5.169551 | -0.244308 | 91.927000 | -27 | -9 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 1.705404 | -5.411949 | 0.155289 | 90.687000 | -34 | -10 | -1560 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.703 | 2.068 | 9.394 | 9.602 | 11.601 |
| kujo-source | default | Kujo fd | 11.622 | 1.978 | 9.287 | 9.644 | 10.314 |
| kujo-source | default | Paired kujo find | 11.602 | 2.088 | 9.436 | 9.536 | 10.198 |
| kujo-source | default | Paired Kujo fd | 11.131 | 2.025 | 9.077 | 9.170 | 9.481 |
| kujo-source | default | Blood bfd | 12.093 | 2.256 | 9.540 | 9.837 | 10.093 |
| kujo-source | all | kujo find | 8.174 | 1.569 | 6.472 | 6.633 | 7.304 |
| kujo-source | all | Kujo fd | 7.839 | 1.441 | 6.183 | 6.346 | 6.631 |
| kujo-source | all | Paired kujo find | 7.737 | 1.483 | 6.188 | 6.254 | 8.234 |
| kujo-source | all | Paired Kujo fd | 7.562 | 1.482 | 5.967 | 6.134 | 6.537 |
| kujo-source | all | Blood bfd | 8.636 | 1.775 | 6.790 | 6.901 | 6.922 |
| kujo-source | extension | kujo find | 8.282 | 1.577 | 6.432 | 6.541 | 6.990 |
| kujo-source | extension | Kujo fd | 7.895 | 1.470 | 6.139 | 6.401 | 6.542 |
| kujo-source | extension | Paired kujo find | 9.183 | 1.569 | 7.041 | 7.614 | 7.614 |
| kujo-source | extension | Paired Kujo fd | 8.083 | 1.485 | 6.195 | 6.569 | 6.964 |
| kujo-source | extension | Blood bfd | 9.068 | 1.825 | 6.880 | 7.333 | 7.435 |
| kujo-source | regex | kujo find | 7.678 | 1.446 | 6.174 | 6.232 | 6.311 |
| kujo-source | regex | Kujo fd | 7.831 | 1.372 | 5.831 | 6.433 | 6.764 |
| kujo-source | regex | Paired kujo find | 7.739 | 1.512 | 6.125 | 6.335 | 7.046 |
| kujo-source | regex | Paired Kujo fd | 7.327 | 1.384 | 5.941 | 5.945 | 6.947 |
| kujo-source | regex | Blood bfd | 8.676 | 1.838 | 6.768 | 6.978 | 7.324 |
| kujo-source | metadata | kujo find | 9.288 | 1.835 | 6.355 | 7.316 | 7.838 |
| kujo-source | metadata | Kujo fd | 8.187 | 1.852 | 6.335 | 6.409 | 6.494 |
| kujo-source | metadata | Paired kujo find | 9.262 | 1.871 | 6.404 | 7.388 | 7.391 |
| kujo-source | metadata | Paired Kujo fd | 8.249 | 1.837 | 5.897 | 6.434 | 6.727 |
| kujo-source | metadata | Blood bfd | 9.469 | 2.127 | 7.207 | 7.332 | 7.770 |
| kujo-source | sorted | kujo find | 29.906 | 4.935 | 24.839 | 24.847 | 26.527 |
| kujo-source | sorted | Kujo fd | 29.071 | 4.880 | 24.034 | 24.399 | 26.529 |
| kujo-source | sorted | Paired kujo find | 29.719 | 5.023 | 24.026 | 24.930 | 25.074 |
| kujo-source | sorted | Paired Kujo fd | 29.155 | 4.869 | 24.158 | 24.486 | 24.666 |
| kujo-source | sorted | Blood bfd | 30.255 | 5.174 | 24.515 | 25.256 | 27.252 |
| kujo-source | traversal-only | kujo find | 8.331 | 1.660 | 6.609 | 6.733 | 7.507 |
| kujo-source | traversal-only | Kujo fd | 8.088 | 1.576 | 6.440 | 6.540 | 6.557 |
| kujo-source | traversal-only | Paired kujo find | 8.596 | 1.583 | 6.743 | 7.011 | 7.066 |
| kujo-source | traversal-only | Paired Kujo fd | 8.122 | 1.532 | 6.531 | 6.594 | 7.095 |
| kujo-source | traversal-only | Blood bfd | 9.090 | 1.853 | 6.790 | 7.163 | 7.516 |
| kujo-source | first | kujo find | 6.553 | 1.291 | 5.262 | 5.286 | 5.922 |
| kujo-source | first | Kujo fd | 6.306 | 1.211 | 5.073 | 5.137 | 5.428 |
| kujo-source | first | Paired kujo find | 7.249 | 1.341 | 5.451 | 5.957 | 6.912 |
| kujo-source | first | Paired Kujo fd | 6.444 | 1.167 | 4.835 | 5.249 | 5.364 |
| kujo-source | first | Blood bfd | 8.296 | 1.571 | 5.904 | 6.774 | 7.217 |
| kujo-source | startup | kujo find | 6.186 | 1.112 | 4.911 | 5.140 | 6.101 |
| kujo-source | startup | Kujo fd | 5.942 | 1.095 | 4.740 | 4.864 | 4.903 |
| kujo-source | startup | Paired kujo find | 6.485 | 1.222 | 4.923 | 5.263 | 5.758 |
| kujo-source | startup | Paired Kujo fd | 6.038 | 1.103 | 4.894 | 4.912 | 5.022 |
| kujo-source | startup | Blood bfd | 7.343 | 1.452 | 5.577 | 5.926 | 6.118 |
| generated-30000 | default | kujo find | 31.696 | 8.210 | 23.278 | 23.486 | 24.570 |
| generated-30000 | default | Kujo fd | 30.270 | 7.733 | 22.280 | 22.625 | 23.222 |
| generated-30000 | default | Paired kujo find | 31.234 | 8.065 | 22.987 | 23.274 | 23.366 |
| generated-30000 | default | Paired Kujo fd | 31.231 | 7.976 | 22.826 | 23.255 | 24.196 |
| generated-30000 | default | Blood bfd | 32.178 | 8.354 | 23.063 | 23.689 | 27.158 |
| generated-30000 | all | kujo find | 61.865 | 16.201 | 43.690 | 45.385 | 46.267 |
| generated-30000 | all | Kujo fd | 62.542 | 15.906 | 46.436 | 46.488 | 46.636 |
| generated-30000 | all | Paired kujo find | 60.757 | 16.221 | 43.692 | 44.536 | 45.717 |
| generated-30000 | all | Paired Kujo fd | 62.680 | 16.210 | 44.370 | 46.470 | 47.377 |
| generated-30000 | all | Blood bfd | 63.641 | 17.562 | 44.815 | 45.570 | 46.491 |
| generated-30000 | extension | kujo find | 60.661 | 15.512 | 44.048 | 45.127 | 47.156 |
| generated-30000 | extension | Kujo fd | 60.617 | 15.507 | 43.570 | 45.110 | 47.584 |
| generated-30000 | extension | Paired kujo find | 61.179 | 16.008 | 44.783 | 45.171 | 45.249 |
| generated-30000 | extension | Paired Kujo fd | 60.706 | 15.755 | 43.388 | 44.951 | 46.213 |
| generated-30000 | extension | Blood bfd | 62.089 | 16.248 | 45.085 | 45.841 | 51.449 |
| generated-30000 | regex | kujo find | 59.422 | 15.495 | 43.762 | 43.998 | 44.923 |
| generated-30000 | regex | Kujo fd | 59.572 | 15.454 | 43.083 | 44.118 | 45.319 |
| generated-30000 | regex | Paired kujo find | 61.888 | 15.475 | 44.186 | 46.323 | 47.328 |
| generated-30000 | regex | Paired Kujo fd | 60.681 | 15.130 | 43.945 | 45.677 | 48.017 |
| generated-30000 | regex | Blood bfd | 61.696 | 16.662 | 44.534 | 45.034 | 47.071 |
| generated-30000 | metadata | kujo find | 131.598 | 86.096 | 45.502 | 45.652 | 48.395 |
| generated-30000 | metadata | Kujo fd | 131.213 | 85.760 | 44.695 | 45.719 | 47.422 |
| generated-30000 | metadata | Paired kujo find | 131.354 | 86.223 | 44.440 | 46.415 | 47.974 |
| generated-30000 | metadata | Paired Kujo fd | 133.856 | 87.233 | 41.652 | 45.931 | 48.477 |
| generated-30000 | metadata | Blood bfd | 133.761 | 87.949 | 44.837 | 45.199 | 47.088 |
| generated-30000 | sorted | kujo find | 86.063 | 27.069 | 57.390 | 58.953 | 63.697 |
| generated-30000 | sorted | Kujo fd | 84.563 | 25.477 | 57.863 | 59.552 | 60.931 |
| generated-30000 | sorted | Paired kujo find | 84.012 | 25.194 | 57.765 | 58.818 | 59.180 |
| generated-30000 | sorted | Paired Kujo fd | 83.578 | 24.830 | 57.043 | 58.343 | 58.850 |
| generated-30000 | sorted | Blood bfd | 86.506 | 27.297 | 57.860 | 59.561 | 60.143 |
| generated-30000 | traversal-only | kujo find | 60.641 | 15.030 | 44.295 | 45.715 | 47.722 |
| generated-30000 | traversal-only | Kujo fd | 59.519 | 15.265 | 43.821 | 44.530 | 45.942 |
| generated-30000 | traversal-only | Paired kujo find | 59.583 | 14.839 | 44.224 | 44.744 | 48.795 |
| generated-30000 | traversal-only | Paired Kujo fd | 61.663 | 15.040 | 45.250 | 46.237 | 48.396 |
| generated-30000 | traversal-only | Blood bfd | 62.639 | 17.020 | 45.197 | 45.619 | 48.529 |
| generated-30000 | first | kujo find | 6.924 | 1.198 | 5.176 | 5.675 | 6.529 |
| generated-30000 | first | Kujo fd | 6.442 | 1.086 | 5.231 | 5.359 | 5.533 |
| generated-30000 | first | Paired kujo find | 6.578 | 1.199 | 5.325 | 5.370 | 5.393 |
| generated-30000 | first | Paired Kujo fd | 6.206 | 1.123 | 4.972 | 5.083 | 5.693 |
| generated-30000 | first | Blood bfd | 7.820 | 1.493 | 5.682 | 6.363 | 6.456 |
| generated-30000 | startup | kujo find | 6.205 | 1.032 | 4.787 | 5.180 | 5.417 |
| generated-30000 | startup | Kujo fd | 5.931 | 0.999 | 4.553 | 4.913 | 4.958 |
| generated-30000 | startup | Paired kujo find | 5.986 | 1.020 | 4.496 | 4.966 | 5.009 |
| generated-30000 | startup | Paired Kujo fd | 6.232 | 1.003 | 4.491 | 5.231 | 6.112 |
| generated-30000 | startup | Blood bfd | 8.286 | 1.344 | 6.145 | 6.942 | 7.436 |
| linux-6.12 | default | kujo find | 488.021 | 94.530 | 374.831 | 394.039 | 424.329 |
| linux-6.12 | default | Kujo fd | 490.073 | 96.098 | 392.957 | 393.975 | 409.916 |
| linux-6.12 | default | Paired kujo find | 489.883 | 94.525 | 389.297 | 395.590 | 411.405 |
| linux-6.12 | default | Paired Kujo fd | 496.912 | 98.052 | 384.667 | 398.860 | 418.530 |
| linux-6.12 | default | Blood bfd | 496.507 | 97.017 | 385.434 | 394.897 | 427.302 |
| linux-6.12 | all | kujo find | 499.876 | 90.368 | 401.806 | 410.728 | 418.739 |
| linux-6.12 | all | Kujo fd | 503.455 | 90.584 | 393.966 | 411.616 | 418.809 |
| linux-6.12 | all | Paired kujo find | 499.255 | 91.074 | 384.848 | 408.181 | 421.856 |
| linux-6.12 | all | Paired Kujo fd | 493.267 | 89.721 | 387.631 | 403.546 | 419.391 |
| linux-6.12 | all | Blood bfd | 503.886 | 95.632 | 391.478 | 408.254 | 426.526 |
| linux-6.12 | extension | kujo find | 496.296 | 88.848 | 389.527 | 405.174 | 437.276 |
| linux-6.12 | extension | Kujo fd | 484.313 | 88.206 | 386.145 | 396.107 | 421.582 |
| linux-6.12 | extension | Paired kujo find | 514.507 | 92.930 | 398.710 | 428.219 | 477.434 |
| linux-6.12 | extension | Paired Kujo fd | 488.362 | 89.923 | 388.295 | 397.750 | 458.593 |
| linux-6.12 | extension | Blood bfd | 498.156 | 92.330 | 391.152 | 405.826 | 463.802 |
| linux-6.12 | regex | kujo find | 473.492 | 85.925 | 382.647 | 388.269 | 395.073 |
| linux-6.12 | regex | Kujo fd | 482.623 | 88.875 | 390.130 | 393.758 | 394.927 |
| linux-6.12 | regex | Paired kujo find | 483.099 | 88.784 | 385.275 | 392.026 | 396.883 |
| linux-6.12 | regex | Paired Kujo fd | 483.165 | 89.549 | 384.965 | 393.616 | 404.609 |
| linux-6.12 | regex | Blood bfd | 485.216 | 93.328 | 389.338 | 393.107 | 403.687 |
| linux-6.12 | metadata | kujo find | 663.327 | 272.131 | 385.351 | 393.363 | 470.173 |
| linux-6.12 | metadata | Kujo fd | 671.192 | 270.202 | 390.191 | 401.536 | 490.933 |
| linux-6.12 | metadata | Paired kujo find | 720.380 | 270.814 | 391.388 | 448.648 | 474.884 |
| linux-6.12 | metadata | Paired Kujo fd | 749.974 | 271.865 | 387.401 | 478.109 | 494.683 |
| linux-6.12 | metadata | Blood bfd | 719.820 | 281.360 | 392.181 | 439.740 | 506.607 |
| linux-6.12 | sorted | kujo find | 516.419 | 112.958 | 395.270 | 404.645 | 499.682 |
| linux-6.12 | sorted | Kujo fd | 521.575 | 112.395 | 403.394 | 409.547 | 515.611 |
| linux-6.12 | sorted | Paired kujo find | 532.334 | 111.319 | 400.053 | 421.117 | 481.320 |
| linux-6.12 | sorted | Paired Kujo fd | 525.653 | 111.535 | 400.472 | 414.118 | 465.964 |
| linux-6.12 | sorted | Blood bfd | 592.908 | 120.216 | 400.297 | 472.692 | 498.810 |
| linux-6.12 | traversal-only | kujo find | 486.589 | 89.445 | 381.858 | 397.676 | 432.485 |
| linux-6.12 | traversal-only | Kujo fd | 474.597 | 87.081 | 386.343 | 387.516 | 390.624 |
| linux-6.12 | traversal-only | Paired kujo find | 483.850 | 87.704 | 392.120 | 394.429 | 400.023 |
| linux-6.12 | traversal-only | Paired Kujo fd | 477.693 | 87.109 | 384.345 | 389.718 | 397.969 |
| linux-6.12 | traversal-only | Blood bfd | 489.029 | 92.844 | 389.793 | 395.638 | 414.189 |
| linux-6.12 | first | kujo find | 7.481 | 1.401 | 5.723 | 6.063 | 6.649 |
| linux-6.12 | first | Kujo fd | 7.020 | 1.226 | 5.302 | 5.794 | 6.383 |
| linux-6.12 | first | Paired kujo find | 6.817 | 1.330 | 5.362 | 5.511 | 6.485 |
| linux-6.12 | first | Paired Kujo fd | 6.839 | 1.260 | 5.119 | 5.722 | 7.210 |
| linux-6.12 | first | Blood bfd | 8.134 | 1.580 | 6.014 | 6.554 | 8.839 |
| linux-6.12 | startup | kujo find | 7.085 | 1.244 | 5.045 | 5.779 | 6.033 |
| linux-6.12 | startup | Kujo fd | 6.978 | 1.220 | 4.727 | 5.721 | 6.469 |
| linux-6.12 | startup | Paired kujo find | 6.473 | 1.234 | 4.896 | 5.227 | 5.418 |
| linux-6.12 | startup | Paired Kujo fd | 6.358 | 1.173 | 4.955 | 5.185 | 5.466 |
| linux-6.12 | startup | Blood bfd | 7.470 | 1.494 | 5.825 | 5.985 | 6.808 |
| kubernetes-v1.32.0 | default | kujo find | 442.334 | 79.913 | 356.041 | 360.951 | 369.190 |
| kubernetes-v1.32.0 | default | Kujo fd | 459.524 | 78.115 | 345.365 | 378.692 | 416.604 |
| kubernetes-v1.32.0 | default | Paired kujo find | 443.004 | 79.586 | 348.966 | 360.666 | 381.074 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 446.563 | 79.133 | 348.011 | 367.430 | 380.425 |
| kubernetes-v1.32.0 | default | Blood bfd | 442.852 | 79.375 | 351.473 | 362.562 | 375.237 |
| kubernetes-v1.32.0 | all | kujo find | 409.532 | 65.410 | 339.850 | 344.593 | 356.946 |
| kubernetes-v1.32.0 | all | Kujo fd | 412.163 | 66.663 | 342.596 | 347.275 | 359.735 |
| kubernetes-v1.32.0 | all | Paired kujo find | 407.983 | 65.068 | 337.836 | 342.605 | 422.780 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 416.524 | 66.631 | 337.756 | 352.853 | 357.116 |
| kubernetes-v1.32.0 | all | Blood bfd | 411.417 | 67.704 | 341.597 | 343.345 | 371.798 |
| kubernetes-v1.32.0 | extension | kujo find | 413.607 | 64.811 | 345.521 | 347.130 | 366.180 |
| kubernetes-v1.32.0 | extension | Kujo fd | 418.239 | 65.791 | 339.525 | 352.112 | 380.675 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 420.894 | 66.906 | 349.775 | 352.635 | 372.169 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 430.207 | 67.070 | 341.662 | 361.901 | 371.217 |
| kubernetes-v1.32.0 | extension | Blood bfd | 413.461 | 66.393 | 341.059 | 346.395 | 369.052 |
| kubernetes-v1.32.0 | regex | kujo find | 424.773 | 64.835 | 348.775 | 361.074 | 433.601 |
| kubernetes-v1.32.0 | regex | Kujo fd | 427.631 | 64.618 | 358.297 | 361.634 | 388.626 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 431.118 | 66.037 | 352.316 | 365.081 | 372.878 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 436.813 | 66.206 | 349.604 | 370.607 | 371.670 |
| kubernetes-v1.32.0 | regex | Blood bfd | 433.987 | 69.242 | 352.685 | 364.745 | 400.364 |
| kubernetes-v1.32.0 | metadata | kujo find | 467.122 | 115.123 | 348.034 | 350.708 | 391.543 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 475.080 | 114.792 | 335.823 | 357.572 | 387.979 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 495.948 | 114.888 | 338.734 | 383.284 | 412.230 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 496.375 | 116.709 | 350.360 | 387.189 | 415.365 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 490.317 | 116.928 | 349.967 | 376.405 | 407.140 |
| kubernetes-v1.32.0 | sorted | kujo find | 422.264 | 73.402 | 342.845 | 348.862 | 395.371 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 432.770 | 74.302 | 355.561 | 359.910 | 386.728 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 468.621 | 77.154 | 372.032 | 391.467 | 424.937 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 430.980 | 75.257 | 352.272 | 354.791 | 395.340 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 452.960 | 74.732 | 351.104 | 378.228 | 397.235 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 429.300 | 65.902 | 347.499 | 362.355 | 371.177 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 427.258 | 64.410 | 340.626 | 363.378 | 374.435 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 421.870 | 65.704 | 341.513 | 354.774 | 374.870 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 427.918 | 65.611 | 353.556 | 362.307 | 392.395 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 422.724 | 67.212 | 350.200 | 359.661 | 371.573 |
| kubernetes-v1.32.0 | first | kujo find | 7.283 | 1.315 | 5.748 | 5.964 | 6.828 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.212 | 1.205 | 5.557 | 6.016 | 6.049 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.257 | 1.301 | 5.624 | 5.956 | 6.185 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.292 | 1.240 | 5.528 | 6.052 | 6.675 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.268 | 1.567 | 6.356 | 6.724 | 7.037 |
| kubernetes-v1.32.0 | startup | kujo find | 7.038 | 1.154 | 5.333 | 5.799 | 6.495 |
| kubernetes-v1.32.0 | startup | Kujo fd | 7.680 | 1.122 | 5.275 | 6.470 | 6.763 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.751 | 1.192 | 5.366 | 5.577 | 6.282 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.476 | 1.152 | 5.189 | 5.324 | 5.642 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.636 | 1.444 | 6.031 | 6.137 | 6.951 |
| generated-wide-16384 | default | kujo find | 402.642 | 56.738 | 73.345 | 343.952 | 363.740 |
| generated-wide-16384 | default | Kujo fd | 406.093 | 58.756 | 344.348 | 347.712 | 365.486 |
| generated-wide-16384 | default | Paired kujo find | 411.982 | 56.634 | 333.694 | 355.348 | 373.378 |
| generated-wide-16384 | default | Paired Kujo fd | 400.662 | 57.211 | 336.588 | 342.938 | 403.273 |
| generated-wide-16384 | default | Blood bfd | 412.538 | 61.107 | 345.400 | 349.985 | 387.156 |
| generated-wide-16384 | all | kujo find | 418.840 | 58.410 | 345.955 | 360.872 | 371.520 |
| generated-wide-16384 | all | Kujo fd | 411.824 | 57.436 | 344.894 | 354.388 | 365.314 |
| generated-wide-16384 | all | Paired kujo find | 407.238 | 57.264 | 342.528 | 349.735 | 366.107 |
| generated-wide-16384 | all | Paired Kujo fd | 406.824 | 57.411 | 343.460 | 348.774 | 369.776 |
| generated-wide-16384 | all | Blood bfd | 415.754 | 61.595 | 346.518 | 354.925 | 373.749 |
| generated-wide-16384 | extension | kujo find | 394.060 | 58.379 | 335.681 | 339.393 | 357.081 |
| generated-wide-16384 | extension | Kujo fd | 411.487 | 59.262 | 336.707 | 352.695 | 377.979 |
| generated-wide-16384 | extension | Paired kujo find | 409.390 | 58.006 | 334.996 | 351.542 | 401.785 |
| generated-wide-16384 | extension | Paired Kujo fd | 405.084 | 57.620 | 339.027 | 347.239 | 355.048 |
| generated-wide-16384 | extension | Blood bfd | 398.777 | 58.830 | 331.695 | 342.348 | 351.086 |
| generated-wide-16384 | traversal-only | kujo find | 392.198 | 55.992 | 334.565 | 336.206 | 351.519 |
| generated-wide-16384 | traversal-only | Kujo fd | 395.406 | 57.048 | 334.775 | 338.358 | 350.417 |
| generated-wide-16384 | traversal-only | Paired kujo find | 389.185 | 54.752 | 328.285 | 334.433 | 343.488 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 389.719 | 54.738 | 329.846 | 335.259 | 340.616 |
| generated-wide-16384 | traversal-only | Blood bfd | 399.932 | 59.990 | 336.407 | 339.668 | 362.556 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.209 | 0.292 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.807 | 0.714 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.621 | 0.561 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.833 | 0.744 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.718 | 0.629 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.401 | 0.249 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.240 | 0.182 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.205 | 0.163 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.212 | 0.209 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.274 | 0.175 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.561 | 0.573 | 1.706 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.562 | 0.500 | 1.782 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.532 | 0.540 | 1.829 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.534 | 0.576 | 1.688 |
| source | bfd | cold | 8 | 7 | 30 | 1.468 | 0.546 | 2.795 |
| source | kujo | warm | 8 | 7 | 30 | 0.460 | 0.837 | 1.193 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.480 | 0.295 | 1.236 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.574 | 0.352 | 1.186 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.600 | 0.393 | 1.353 |
| source | bfd | warm | 8 | 7 | 30 | 0.481 | 0.309 | 1.250 |
| wide | kujo | cold | 1 | 0 | 8210 | 456.186 | 88.217 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 450.302 | 86.162 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 441.207 | 80.905 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 433.308 | 78.840 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 409.400 | 69.211 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 38.339 | 19.030 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 40.666 | 20.593 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 42.515 | 21.154 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 33.919 | 16.913 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 41.352 | 20.389 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 440.385 | 85.929 | 1.830 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 450.071 | 86.196 | 2.114 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 440.652 | 86.189 | 1.942 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 439.789 | 86.136 | 2.237 |
| wide | bfd | cold | 8 | 7 | 8198 | 447.292 | 86.231 | 4.306 |
| wide | kujo | warm | 8 | 7 | 8210 | 152.236 | 75.772 | 1.751 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 151.005 | 75.558 | 1.425 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 149.550 | 74.637 | 1.664 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 151.552 | 75.613 | 1.781 |
| wide | bfd | warm | 8 | 7 | 8198 | 150.915 | 74.808 | 2.651 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.686 | 3.164 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.757 | 3.366 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.834 | 3.254 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.768 | 3.289 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.804 | 2.875 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.254 | 0.284 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.243 | 0.276 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.307 | 0.311 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.207 | 0.275 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.216 | 0.246 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.406 | 3.103 | 2.104 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.479 | 3.141 | 1.641 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.426 | 2.950 | 1.982 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.504 | 3.150 | 2.577 |
| source-default | bfd | cold | 8 | 7 | 30 | 2.076 | 2.984 | 4.390 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.402 | 0.288 | 1.623 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.413 | 0.364 | 1.602 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.567 | 0.434 | 1.129 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.558 | 0.545 | 1.677 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.545 | 0.415 | 1.132 |
| generated-default | kujo | cold | 1 | 0 | 314 | 18.476 | 12.633 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 17.422 | 11.713 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 19.644 | 12.966 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 12.849 | 9.357 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 15.793 | 10.547 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.460 | 1.063 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.167 | 0.848 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.543 | 1.053 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.499 | 1.021 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.565 | 1.057 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.986 | 13.738 | 39.898 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 20.320 | 14.610 | 41.853 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 27.218 | 16.939 | 55.788 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 19.491 | 14.591 | 40.581 |
| generated-default | bfd | cold | 8 | 7 | 314 | 20.203 | 15.252 | 53.206 |
| generated-default | kujo | warm | 8 | 7 | 314 | 6.236 | 2.661 | 19.275 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.837 | 2.801 | 19.160 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.811 | 2.670 | 19.611 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.137 | 2.631 | 20.291 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.698 | 2.496 | 12.741 |
