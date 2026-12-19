Of 24 previous losses, 18 now win. 6 still lose and 23 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.048574 | -0.006841 | 0.014815 | 0.920000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.020381 | 0.022000 | -0.023399 | 2.623000 | 0 | -1 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | -0.031066 | 0.042500 | 0.033366 | 2.640000 | 0 | -1 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | -0.048222 | 0.015125 | 0.032155 | 0.605000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | -1.825943 | 0.568648 | -0.182190 | 4.802000 | -14 | 0 | -1848 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.380981 | -0.256077 | 0.138383 | 1.639000 | -2 | 0 | -688 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | -0.066737 | 0.056081 | -0.033985 | 2.991000 | -1 | 1 | -1088 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.504371 | 0.009829 | -0.176899 | 6.351000 | -6 | 0 | -1360 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | -0.068720 | 0.360112 | 0.139513 | 2.983000 | 3 | -2 | -584 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -2.742421 | 0.226070 | 0.539497 | 7.905000 | -6 | 0 | -984 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | 3.690669 | -2.863242 | -0.482060 | 15.177000 | -7 | 0 | -1488 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | 2.040053 | -3.027384 | -0.383102 | 15.025000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -2.806191 | 0.079181 | -0.263031 | 24.203000 | 51 | 9 | -1104 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -3.519268 | 0.863664 | 0.795542 | 24.592000 | 79 | -4 | -592 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -18.451600 | 5.251013 | 90.916820 | 382.159000 | -75 | -49 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -15.408826 | 5.039045 | 119.734832 | 382.162000 | -99 | -54 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | -2.418582 | 0.118708 | 2.864831 | 35.250000 | 1 | -1 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 1 | 4.370594 | -0.037907 | -0.023781 | 0.577000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 1 | 0.202702 | -0.049337 | -0.020891 | 0.566000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 28.530943 | -25.674996 | -8.895336 | 99.046000 | -12 | 0 | -1576 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 30.817882 | 9.923195 | 18.839093 | 100.201000 | -19 | 0 | -2040 |
| Production cold | linux-6.12 | all | kujo find | 1 | 8.624190 | -7.807627 | -11.130830 | 96.916000 | -6 | -1 | -1488 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -2.095825 | 10.349713 | -2.790988 | 97.163000 | -12 | -1 | -1848 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -19.600747 | 25.168547 | 38.550961 | 93.504000 | -4 | 0 | -1208 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 0.300939 | -1.991524 | 13.129352 | 93.297000 | -11 | 0 | -1592 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 1.849340 | 8.396076 | 8.986537 | 95.095000 | -6 | 0 | -1472 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | -6.969715 | 0.819544 | 23.409037 | 94.916000 | -15 | 0 | -1864 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -21.613096 | 10.332249 | 12.087340 | 275.872000 | -9 | -1 | -1208 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 18.809175 | 0.554505 | 8.314110 | 114.509000 | -5 | 0 | -1488 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -38.729459 | 11.576497 | 23.033803 | 116.462000 | -13 | 0 | -1848 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -17.004134 | 3.361906 | -2.579552 | 91.176000 | -11 | 0 | -1080 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | 5.454705 | -3.140736 | 0.291748 | 144.853000 | -55 | -21 | -1800 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 2.810282 | -0.717395 | 0.421394 | 140.019000 | -50 | -9 | -1104 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 2.761505 | -2.497258 | 0.293549 | 139.918000 | -37 | -20 | -1384 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | -0.465264 | 5.095188 | 4.294978 | 70.680000 | -6 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 3.628084 | -2.303712 | 12.120050 | 67.844000 | -14 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 3.163046 | 19.261131 | 39.646913 | 68.673000 | -4 | 0 | -1208 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 2.456096 | -12.318734 | -8.277999 | 78.080000 | -9 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -21.649694 | 0.247229 | 7.308225 | 77.779000 | -16 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -43.152431 | 3.574320 | 2.556113 | 66.162000 | -3 | 0 | -696 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -8.970388 | 1.348473 | -0.958756 | 120.038000 | -9 | -10 | 1344 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -9.995847 | 0.356177 | 0.157430 | 118.163000 | -20 | -10 | 568 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -6.902763 | 0.049426 | 1.121199 | 104.023000 | -19 | -14 | -1384 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | 0.569505 | -7.724660 | 0.405009 | 84.975000 | -42 | -6 | -1600 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | 20.416300 | -8.230780 | 0.638161 | 85.181000 | -49 | -13 | -2064 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | 6.517906 | -4.691877 | 0.512638 | 86.042000 | -31 | 11 | -1368 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 0.287949 | -5.453054 | -0.414483 | 85.354000 | -37 | -9 | -1104 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.006 | 1.999 | 8.780 | 9.052 | 10.052 |
| kujo-source | default | Kujo fd | 10.276 | 1.827 | 8.134 | 8.474 | 8.817 |
| kujo-source | default | Paired kujo find | 11.455 | 2.068 | 9.127 | 9.286 | 9.547 |
| kujo-source | default | Paired Kujo fd | 10.370 | 1.875 | 8.346 | 8.406 | 8.537 |
| kujo-source | default | Blood bfd | 11.833 | 2.240 | 8.974 | 9.542 | 9.796 |
| kujo-source | all | kujo find | 9.266 | 1.518 | 6.412 | 7.748 | 8.019 |
| kujo-source | all | Kujo fd | 8.629 | 1.444 | 6.047 | 7.117 | 7.244 |
| kujo-source | all | Paired kujo find | 9.342 | 1.542 | 7.597 | 7.800 | 8.510 |
| kujo-source | all | Paired Kujo fd | 8.266 | 1.378 | 6.741 | 6.742 | 7.208 |
| kujo-source | all | Blood bfd | 10.505 | 1.829 | 8.496 | 8.560 | 9.351 |
| kujo-source | extension | kujo find | 9.657 | 1.651 | 7.702 | 8.006 | 8.244 |
| kujo-source | extension | Kujo fd | 8.652 | 1.602 | 6.984 | 7.115 | 7.183 |
| kujo-source | extension | Paired kujo find | 9.925 | 1.706 | 8.082 | 8.404 | 8.972 |
| kujo-source | extension | Paired Kujo fd | 8.474 | 1.433 | 6.836 | 6.933 | 7.044 |
| kujo-source | extension | Blood bfd | 10.418 | 1.867 | 8.328 | 8.452 | 8.569 |
| kujo-source | regex | kujo find | 9.365 | 1.640 | 7.725 | 7.794 | 7.893 |
| kujo-source | regex | Kujo fd | 8.362 | 1.475 | 6.862 | 6.969 | 6.986 |
| kujo-source | regex | Paired kujo find | 9.588 | 1.653 | 7.788 | 7.921 | 8.023 |
| kujo-source | regex | Paired Kujo fd | 8.295 | 1.522 | 6.692 | 6.773 | 7.043 |
| kujo-source | regex | Blood bfd | 10.456 | 1.886 | 8.495 | 8.557 | 8.604 |
| kujo-source | metadata | kujo find | 9.810 | 2.007 | 7.682 | 7.706 | 7.908 |
| kujo-source | metadata | Kujo fd | 9.144 | 1.837 | 7.152 | 7.345 | 7.461 |
| kujo-source | metadata | Paired kujo find | 10.130 | 1.999 | 7.799 | 8.112 | 8.134 |
| kujo-source | metadata | Paired Kujo fd | 8.920 | 1.882 | 6.887 | 6.904 | 7.038 |
| kujo-source | metadata | Blood bfd | 10.334 | 2.208 | 8.114 | 8.179 | 8.426 |
| kujo-source | sorted | kujo find | 31.148 | 5.062 | 25.829 | 26.086 | 27.055 |
| kujo-source | sorted | Kujo fd | 32.525 | 4.802 | 27.289 | 27.723 | 28.346 |
| kujo-source | sorted | Paired kujo find | 33.314 | 5.190 | 27.591 | 28.026 | 28.167 |
| kujo-source | sorted | Paired Kujo fd | 32.707 | 5.115 | 26.493 | 27.592 | 28.008 |
| kujo-source | sorted | Blood bfd | 31.957 | 5.265 | 26.348 | 26.838 | 27.109 |
| kujo-source | traversal-only | kujo find | 10.272 | 1.639 | 8.278 | 8.516 | 9.038 |
| kujo-source | traversal-only | Kujo fd | 8.989 | 1.472 | 7.351 | 7.517 | 7.689 |
| kujo-source | traversal-only | Paired kujo find | 10.133 | 1.746 | 8.103 | 8.400 | 8.456 |
| kujo-source | traversal-only | Paired Kujo fd | 9.351 | 1.555 | 7.175 | 7.753 | 7.907 |
| kujo-source | traversal-only | Blood bfd | 10.528 | 2.060 | 8.167 | 8.468 | 8.552 |
| kujo-source | first | kujo find | 7.776 | 1.342 | 6.201 | 6.368 | 6.517 |
| kujo-source | first | Kujo fd | 7.070 | 1.287 | 5.776 | 5.783 | 5.820 |
| kujo-source | first | Paired kujo find | 7.915 | 1.340 | 6.252 | 6.575 | 6.611 |
| kujo-source | first | Paired Kujo fd | 6.829 | 1.202 | 5.537 | 5.695 | 5.785 |
| kujo-source | first | Blood bfd | 8.847 | 1.625 | 7.076 | 7.154 | 7.398 |
| kujo-source | startup | kujo find | 6.680 | 1.149 | 5.176 | 5.512 | 5.735 |
| kujo-source | startup | Kujo fd | 6.293 | 1.080 | 5.206 | 5.229 | 5.247 |
| kujo-source | startup | Paired kujo find | 6.500 | 1.184 | 5.310 | 5.311 | 5.609 |
| kujo-source | startup | Paired Kujo fd | 6.117 | 1.071 | 4.951 | 5.048 | 5.340 |
| kujo-source | startup | Blood bfd | 8.136 | 1.344 | 6.418 | 6.773 | 6.794 |
| generated-30000 | default | kujo find | 35.822 | 7.905 | 27.374 | 27.917 | 28.369 |
| generated-30000 | default | Kujo fd | 34.984 | 7.793 | 26.395 | 27.191 | 27.599 |
| generated-30000 | default | Paired kujo find | 35.282 | 7.693 | 26.678 | 27.661 | 27.935 |
| generated-30000 | default | Paired Kujo fd | 34.998 | 7.946 | 26.492 | 26.845 | 28.618 |
| generated-30000 | default | Blood bfd | 35.596 | 7.931 | 27.527 | 27.685 | 28.446 |
| generated-30000 | all | kujo find | 72.751 | 15.177 | 57.260 | 57.574 | 58.555 |
| generated-30000 | all | Kujo fd | 72.587 | 15.025 | 57.276 | 57.347 | 58.565 |
| generated-30000 | all | Paired kujo find | 73.234 | 15.604 | 56.563 | 57.630 | 58.255 |
| generated-30000 | all | Paired Kujo fd | 72.970 | 15.383 | 57.127 | 57.297 | 57.587 |
| generated-30000 | all | Blood bfd | 75.615 | 16.516 | 58.270 | 59.442 | 59.905 |
| generated-30000 | extension | kujo find | 74.702 | 15.358 | 58.253 | 59.188 | 59.473 |
| generated-30000 | extension | Kujo fd | 72.936 | 15.125 | 57.600 | 58.090 | 58.141 |
| generated-30000 | extension | Paired kujo find | 73.635 | 14.954 | 58.401 | 58.944 | 61.427 |
| generated-30000 | extension | Paired Kujo fd | 73.034 | 15.000 | 57.676 | 58.396 | 59.433 |
| generated-30000 | extension | Blood bfd | 75.914 | 15.899 | 58.477 | 59.430 | 61.598 |
| generated-30000 | regex | kujo find | 75.409 | 15.355 | 60.042 | 60.271 | 60.923 |
| generated-30000 | regex | Kujo fd | 74.616 | 15.031 | 58.835 | 59.375 | 60.028 |
| generated-30000 | regex | Paired kujo find | 75.286 | 15.231 | 59.966 | 60.055 | 60.502 |
| generated-30000 | regex | Paired Kujo fd | 73.099 | 14.758 | 57.633 | 58.225 | 58.847 |
| generated-30000 | regex | Blood bfd | 78.720 | 17.092 | 60.210 | 61.320 | 61.628 |
| generated-30000 | metadata | kujo find | 146.320 | 85.011 | 59.951 | 61.031 | 61.309 |
| generated-30000 | metadata | Kujo fd | 145.822 | 85.643 | 58.990 | 59.542 | 60.585 |
| generated-30000 | metadata | Paired kujo find | 144.832 | 83.955 | 59.653 | 60.818 | 62.135 |
| generated-30000 | metadata | Paired Kujo fd | 143.450 | 84.219 | 58.710 | 59.190 | 60.461 |
| generated-30000 | metadata | Blood bfd | 148.837 | 88.296 | 60.173 | 61.365 | 62.317 |
| generated-30000 | sorted | kujo find | 96.273 | 25.195 | 70.494 | 71.078 | 71.813 |
| generated-30000 | sorted | Kujo fd | 96.207 | 25.345 | 69.629 | 71.054 | 73.208 |
| generated-30000 | sorted | Paired kujo find | 96.835 | 25.196 | 71.387 | 71.639 | 72.188 |
| generated-30000 | sorted | Paired Kujo fd | 96.443 | 25.018 | 71.266 | 71.371 | 74.292 |
| generated-30000 | sorted | Blood bfd | 98.644 | 26.794 | 69.918 | 71.654 | 72.265 |
| generated-30000 | traversal-only | kujo find | 75.319 | 14.528 | 58.641 | 60.618 | 60.835 |
| generated-30000 | traversal-only | Kujo fd | 74.346 | 14.418 | 59.012 | 59.669 | 60.241 |
| generated-30000 | traversal-only | Paired kujo find | 74.911 | 14.400 | 60.410 | 60.511 | 61.166 |
| generated-30000 | traversal-only | Paired Kujo fd | 74.061 | 15.147 | 58.306 | 58.854 | 59.810 |
| generated-30000 | traversal-only | Blood bfd | 78.184 | 16.493 | 60.958 | 61.691 | 64.589 |
| generated-30000 | first | kujo find | 7.509 | 1.207 | 6.209 | 6.302 | 6.525 |
| generated-30000 | first | Kujo fd | 6.828 | 1.103 | 5.662 | 5.761 | 5.774 |
| generated-30000 | first | Paired kujo find | 7.813 | 1.152 | 6.571 | 6.580 | 7.249 |
| generated-30000 | first | Paired Kujo fd | 6.813 | 1.047 | 5.417 | 5.534 | 5.875 |
| generated-30000 | first | Blood bfd | 8.918 | 1.454 | 7.211 | 7.431 | 7.473 |
| generated-30000 | startup | kujo find | 6.419 | 1.070 | 5.229 | 5.439 | 5.611 |
| generated-30000 | startup | Kujo fd | 6.293 | 0.984 | 5.118 | 5.275 | 5.311 |
| generated-30000 | startup | Paired kujo find | 6.259 | 1.005 | 5.133 | 5.233 | 5.362 |
| generated-30000 | startup | Paired Kujo fd | 6.127 | 1.006 | 5.038 | 5.181 | 5.224 |
| generated-30000 | startup | Blood bfd | 7.893 | 1.327 | 6.310 | 6.568 | 6.610 |
| linux-6.12 | default | kujo find | 631.633 | 99.046 | 503.630 | 533.621 | 565.145 |
| linux-6.12 | default | Kujo fd | 667.231 | 100.201 | 526.138 | 563.049 | 585.725 |
| linux-6.12 | default | Paired kujo find | 640.528 | 97.736 | 533.674 | 541.077 | 556.353 |
| linux-6.12 | default | Paired Kujo fd | 648.392 | 98.176 | 530.232 | 550.216 | 552.205 |
| linux-6.12 | default | Blood bfd | 657.308 | 100.846 | 537.793 | 556.462 | 581.095 |
| linux-6.12 | all | kujo find | 640.105 | 96.916 | 531.875 | 542.209 | 642.436 |
| linux-6.12 | all | Kujo fd | 658.263 | 97.163 | 523.975 | 560.150 | 614.278 |
| linux-6.12 | all | Paired kujo find | 651.236 | 96.139 | 519.652 | 554.146 | 580.885 |
| linux-6.12 | all | Paired Kujo fd | 661.054 | 97.329 | 554.487 | 564.344 | 573.953 |
| linux-6.12 | all | Blood bfd | 647.913 | 99.334 | 537.697 | 548.579 | 598.237 |
| linux-6.12 | extension | kujo find | 674.666 | 93.504 | 536.824 | 581.162 | 590.428 |
| linux-6.12 | extension | Kujo fd | 647.506 | 93.297 | 550.300 | 554.020 | 586.591 |
| linux-6.12 | extension | Paired kujo find | 636.115 | 92.060 | 534.975 | 544.556 | 619.512 |
| linux-6.12 | extension | Paired Kujo fd | 634.376 | 92.170 | 533.292 | 539.524 | 588.585 |
| linux-6.12 | extension | Blood bfd | 649.497 | 95.144 | 508.006 | 557.271 | 557.923 |
| linux-6.12 | regex | kujo find | 660.967 | 95.095 | 553.221 | 570.710 | 599.361 |
| linux-6.12 | regex | Kujo fd | 653.390 | 94.916 | 544.573 | 561.620 | 579.973 |
| linux-6.12 | regex | Paired kujo find | 651.980 | 90.452 | 530.936 | 561.528 | 578.783 |
| linux-6.12 | regex | Paired Kujo fd | 629.981 | 89.564 | 532.371 | 542.747 | 564.734 |
| linux-6.12 | regex | Blood bfd | 652.571 | 98.489 | 536.460 | 553.738 | 574.460 |
| linux-6.12 | metadata | kujo find | 843.392 | 275.872 | 553.051 | 567.520 | 586.020 |
| linux-6.12 | metadata | Kujo fd | 832.743 | 276.631 | 552.320 | 556.112 | 583.832 |
| linux-6.12 | metadata | Paired kujo find | 831.305 | 275.485 | 544.182 | 555.728 | 580.187 |
| linux-6.12 | metadata | Paired Kujo fd | 848.664 | 276.902 | 543.043 | 570.248 | 595.889 |
| linux-6.12 | metadata | Blood bfd | 833.060 | 284.172 | 526.196 | 550.997 | 576.594 |
| linux-6.12 | sorted | kujo find | 678.513 | 114.509 | 544.882 | 565.428 | 573.901 |
| linux-6.12 | sorted | Kujo fd | 689.535 | 116.462 | 553.648 | 573.073 | 592.193 |
| linux-6.12 | sorted | Paired kujo find | 670.199 | 117.694 | 545.369 | 557.005 | 576.316 |
| linux-6.12 | sorted | Paired Kujo fd | 666.501 | 112.986 | 545.212 | 556.512 | 562.842 |
| linux-6.12 | sorted | Blood bfd | 677.959 | 121.027 | 541.022 | 556.898 | 584.204 |
| linux-6.12 | traversal-only | kujo find | 627.317 | 90.029 | 533.022 | 537.288 | 566.041 |
| linux-6.12 | traversal-only | Kujo fd | 632.012 | 91.176 | 529.476 | 539.361 | 559.184 |
| linux-6.12 | traversal-only | Paired kujo find | 635.487 | 91.918 | 540.316 | 545.487 | 557.673 |
| linux-6.12 | traversal-only | Paired Kujo fd | 634.592 | 90.946 | 535.783 | 543.368 | 552.388 |
| linux-6.12 | traversal-only | Blood bfd | 628.650 | 98.618 | 523.421 | 534.115 | 556.927 |
| linux-6.12 | first | kujo find | 8.084 | 1.401 | 6.561 | 6.714 | 6.921 |
| linux-6.12 | first | Kujo fd | 7.436 | 1.305 | 6.030 | 6.118 | 6.411 |
| linux-6.12 | first | Paired kujo find | 8.366 | 1.446 | 6.647 | 6.888 | 7.110 |
| linux-6.12 | first | Paired Kujo fd | 7.166 | 1.298 | 5.704 | 5.857 | 6.139 |
| linux-6.12 | first | Blood bfd | 9.298 | 1.681 | 7.350 | 7.609 | 7.869 |
| linux-6.12 | startup | kujo find | 7.013 | 1.235 | 5.670 | 5.778 | 5.936 |
| linux-6.12 | startup | Kujo fd | 6.813 | 1.221 | 5.451 | 5.578 | 5.843 |
| linux-6.12 | startup | Paired kujo find | 7.019 | 1.256 | 5.749 | 5.795 | 6.040 |
| linux-6.12 | startup | Paired Kujo fd | 6.814 | 1.174 | 5.327 | 5.632 | 5.811 |
| linux-6.12 | startup | Blood bfd | 8.630 | 1.589 | 6.841 | 7.041 | 7.374 |
| kubernetes-v1.32.0 | default | kujo find | 575.712 | 77.714 | 485.209 | 498.317 | 553.376 |
| kubernetes-v1.32.0 | default | Kujo fd | 584.675 | 78.663 | 491.975 | 509.213 | 535.447 |
| kubernetes-v1.32.0 | default | Paired kujo find | 587.494 | 78.473 | 477.921 | 508.807 | 515.067 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 603.058 | 76.637 | 495.306 | 520.605 | 551.607 |
| kubernetes-v1.32.0 | default | Blood bfd | 586.512 | 82.764 | 487.463 | 503.748 | 544.655 |
| kubernetes-v1.32.0 | all | kujo find | 578.943 | 70.680 | 488.867 | 506.798 | 546.475 |
| kubernetes-v1.32.0 | all | Kujo fd | 571.544 | 67.844 | 490.916 | 504.597 | 554.441 |
| kubernetes-v1.32.0 | all | Paired kujo find | 574.648 | 71.707 | 477.744 | 507.427 | 533.597 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 559.424 | 68.899 | 467.077 | 489.156 | 500.990 |
| kubernetes-v1.32.0 | all | Blood bfd | 573.847 | 70.959 | 482.416 | 505.267 | 527.016 |
| kubernetes-v1.32.0 | extension | kujo find | 584.117 | 68.673 | 467.046 | 515.444 | 535.156 |
| kubernetes-v1.32.0 | extension | Kujo fd | 548.953 | 69.303 | 469.835 | 479.650 | 488.834 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 544.470 | 66.674 | 458.235 | 479.275 | 529.246 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 571.892 | 67.941 | 482.745 | 505.694 | 512.037 |
| kubernetes-v1.32.0 | extension | Blood bfd | 564.855 | 70.138 | 492.026 | 499.333 | 527.458 |
| kubernetes-v1.32.0 | regex | kujo find | 565.887 | 69.396 | 468.897 | 493.391 | 514.986 |
| kubernetes-v1.32.0 | regex | Kujo fd | 549.965 | 67.894 | 470.056 | 481.867 | 492.013 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 548.590 | 70.135 | 472.493 | 482.035 | 551.427 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 564.213 | 67.924 | 459.498 | 497.065 | 542.109 |
| kubernetes-v1.32.0 | regex | Blood bfd | 580.199 | 70.318 | 483.207 | 510.657 | 530.485 |
| kubernetes-v1.32.0 | metadata | kujo find | 596.270 | 117.596 | 465.647 | 478.449 | 503.491 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 600.530 | 118.561 | 459.063 | 480.886 | 514.207 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 596.927 | 118.888 | 455.878 | 477.594 | 485.646 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 582.858 | 118.728 | 461.475 | 466.374 | 482.559 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 601.471 | 121.155 | 477.792 | 482.112 | 542.435 |
| kubernetes-v1.32.0 | sorted | kujo find | 576.542 | 78.080 | 490.487 | 498.228 | 528.257 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 589.108 | 77.779 | 474.741 | 511.329 | 524.694 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 584.820 | 78.865 | 483.839 | 503.784 | 536.558 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 581.800 | 78.335 | 492.450 | 503.465 | 506.743 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 588.861 | 79.543 | 491.075 | 509.291 | 526.992 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 569.269 | 66.162 | 494.109 | 501.961 | 510.376 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 555.901 | 66.318 | 476.150 | 488.621 | 528.652 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 566.713 | 67.232 | 479.005 | 498.910 | 505.356 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 597.820 | 71.617 | 478.484 | 523.641 | 633.141 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 565.695 | 70.101 | 468.840 | 495.594 | 543.951 |
| kubernetes-v1.32.0 | first | kujo find | 8.305 | 1.513 | 6.714 | 6.792 | 7.121 |
| kubernetes-v1.32.0 | first | Kujo fd | 8.198 | 1.430 | 6.062 | 6.754 | 8.543 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.776 | 1.562 | 6.969 | 7.112 | 7.501 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.745 | 1.404 | 5.920 | 6.395 | 7.119 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.797 | 1.751 | 7.744 | 8.046 | 8.313 |
| kubernetes-v1.32.0 | startup | kujo find | 7.402 | 1.402 | 5.967 | 5.988 | 6.200 |
| kubernetes-v1.32.0 | startup | Kujo fd | 7.308 | 1.315 | 5.771 | 5.846 | 6.150 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.415 | 1.448 | 5.755 | 5.992 | 6.158 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.017 | 1.334 | 5.627 | 5.685 | 6.007 |
| kubernetes-v1.32.0 | startup | Blood bfd | 9.005 | 1.645 | 7.162 | 7.301 | 7.789 |
| generated-wide-16384 | default | kujo find | 410.887 | 54.417 | 131.349 | 356.108 | 414.242 |
| generated-wide-16384 | default | Kujo fd | 416.307 | 54.430 | 353.981 | 361.877 | 382.358 |
| generated-wide-16384 | default | Paired kujo find | 413.991 | 54.862 | 353.152 | 359.452 | 371.161 |
| generated-wide-16384 | default | Paired Kujo fd | 409.761 | 54.180 | 350.027 | 355.978 | 371.968 |
| generated-wide-16384 | default | Blood bfd | 420.411 | 57.490 | 358.675 | 363.427 | 372.407 |
| generated-wide-16384 | all | kujo find | 406.656 | 55.141 | 346.586 | 350.897 | 375.832 |
| generated-wide-16384 | all | Kujo fd | 407.103 | 54.359 | 344.468 | 351.963 | 364.967 |
| generated-wide-16384 | all | Paired kujo find | 421.129 | 55.443 | 348.015 | 366.847 | 379.233 |
| generated-wide-16384 | all | Paired Kujo fd | 403.364 | 54.607 | 342.954 | 349.707 | 370.723 |
| generated-wide-16384 | all | Blood bfd | 413.692 | 55.959 | 344.620 | 356.124 | 368.835 |
| generated-wide-16384 | extension | kujo find | 408.901 | 55.593 | 349.610 | 353.308 | 371.715 |
| generated-wide-16384 | extension | Kujo fd | 407.220 | 54.943 | 349.391 | 352.277 | 386.912 |
| generated-wide-16384 | extension | Paired kujo find | 407.806 | 55.220 | 348.977 | 351.915 | 356.003 |
| generated-wide-16384 | extension | Paired Kujo fd | 413.712 | 56.213 | 354.434 | 357.086 | 358.695 |
| generated-wide-16384 | extension | Blood bfd | 412.764 | 57.516 | 349.417 | 355.448 | 401.380 |
| generated-wide-16384 | traversal-only | kujo find | 410.019 | 54.836 | 347.254 | 353.045 | 362.290 |
| generated-wide-16384 | traversal-only | Kujo fd | 407.046 | 54.375 | 346.100 | 354.120 | 361.124 |
| generated-wide-16384 | traversal-only | Paired kujo find | 408.146 | 54.053 | 348.701 | 354.898 | 368.840 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 405.449 | 53.246 | 344.620 | 352.203 | 353.064 |
| generated-wide-16384 | traversal-only | Blood bfd | 411.174 | 56.170 | 346.994 | 355.837 | 371.063 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.892 | 0.643 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 5.067 | 0.786 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.574 | 0.490 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.389 | 0.665 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.222 | 0.571 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.220 | 0.155 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.196 | 0.147 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.173 | 0.142 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.220 | 0.144 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.169 | 0.114 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.997 | 0.772 | 1.750 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 2.711 | 0.809 | 1.796 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.963 | 0.811 | 1.732 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.957 | 0.741 | 2.294 |
| source | bfd | cold | 8 | 7 | 30 | 1.922 | 0.710 | 2.557 |
| source | kujo | warm | 8 | 7 | 30 | 0.541 | 0.277 | 1.172 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.401 | 0.263 | 1.525 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.535 | 0.341 | 1.158 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.500 | 0.313 | 1.248 |
| source | bfd | warm | 8 | 7 | 30 | 0.510 | 0.317 | 1.562 |
| wide | kujo | cold | 1 | 0 | 8210 | 430.465 | 63.006 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 444.405 | 60.664 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 433.664 | 63.567 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 435.871 | 59.542 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 445.740 | 63.653 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 35.818 | 17.348 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 45.316 | 21.864 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 47.704 | 23.104 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 39.370 | 19.415 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 42.725 | 21.264 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 456.523 | 90.768 | 2.857 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 457.014 | 86.800 | 2.233 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 464.865 | 93.333 | 3.031 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 455.220 | 85.289 | 2.222 |
| wide | bfd | cold | 8 | 7 | 8198 | 460.473 | 86.629 | 3.574 |
| wide | kujo | warm | 8 | 7 | 8210 | 155.662 | 77.228 | 2.339 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 152.695 | 76.804 | 2.136 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 164.710 | 80.340 | 4.970 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 154.808 | 76.328 | 3.549 |
| wide | bfd | warm | 8 | 7 | 8198 | 154.494 | 77.420 | 3.000 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.747 | 3.426 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.679 | 3.059 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.353 | 2.930 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.036 | 3.478 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.314 | 3.546 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.217 | 0.327 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.279 | 0.318 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.251 | 0.385 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.211 | 0.282 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.208 | 0.247 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.762 | 3.586 | 1.969 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.715 | 3.251 | 1.812 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.837 | 3.260 | 2.053 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.860 | 3.476 | 1.940 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.734 | 3.947 | 2.246 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.439 | 0.331 | 1.616 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.527 | 0.401 | 1.645 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.538 | 0.669 | 1.121 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.426 | 0.315 | 1.392 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.498 | 0.491 | 1.598 |
| generated-default | kujo | cold | 1 | 0 | 314 | 15.393 | 11.679 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 19.518 | 12.926 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 16.042 | 11.622 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 18.497 | 12.417 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 21.754 | 15.133 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 3.120 | 1.378 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 3.254 | 1.336 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.620 | 1.070 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.664 | 1.169 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.391 | 0.955 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 21.689 | 17.079 | 43.563 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 21.474 | 17.394 | 50.506 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 21.122 | 17.932 | 43.238 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 21.894 | 17.341 | 43.378 |
| generated-default | bfd | cold | 8 | 7 | 314 | 21.016 | 17.184 | 34.961 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.892 | 2.592 | 19.971 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.864 | 2.828 | 19.813 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 6.059 | 2.720 | 19.678 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.101 | 2.610 | 18.623 |
| generated-default | bfd | warm | 8 | 7 | 314 | 6.045 | 2.676 | 12.418 |
