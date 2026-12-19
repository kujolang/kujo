Of 29 previous losses, 18 now win. 11 still lose and 40 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.006841 | 0.017157 | 0.005699 | 1.183000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.022000 | -0.080592 | 0.015934 | 3.102000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.042500 | -0.124969 | 0.007081 | 3.038000 | -1 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.379176 | 0.030486 | 0.011878 | 1.852000 | -1 | -5 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.392286 | 0.014292 | -0.022685 | 1.900000 | 4 | -1 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.015125 | -0.067542 | 0.046500 | 0.695000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.568648 | -1.743469 | 0.337050 | 5.355000 | -14 | 0 | -1592 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.256077 | 0.447509 | 0.899532 | 2.006000 | -1 | 0 | -440 |
| Synthetic cold | kujo-source | all | kujo find | 8 | -0.528142 | 0.000531 | 0.425845 | 2.988000 | -4 | 1 | -1328 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.056081 | -0.402007 | 0.003106 | 2.960000 | -2 | -1 | -1072 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.009829 | -0.326889 | -0.034958 | 6.529000 | 8 | -1 | -1336 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.360112 | -0.875115 | 0.573668 | 3.082000 | 10 | -2 | -560 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.226070 | 0.009234 | -0.947894 | 10.401000 | -3 | 0 | -712 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -2.863242 | 0.346264 | 0.490792 | 22.365000 | -6 | 0 | -1240 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -3.027384 | 0.750296 | 4.260188 | 22.572000 | -13 | 0 | -1600 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -3.310556 | 12.888508 | 12.243512 | 26.591000 | -6 | 0 | -1224 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -2.370760 | 0.518965 | 1.739079 | 31.770000 | -7 | 0 | -1240 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.534573 | 0.927904 | -1.143646 | 13.557000 | 12 | -3 | -992 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.079181 | 0.144260 | 0.960424 | 28.177000 | 52 | 17 | -1080 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.863664 | 1.145864 | 0.620950 | 27.006000 | 70 | 24 | -568 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 5.251013 | -14.117476 | 1.753851 | 468.132000 | -130 | -47 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 5.039045 | -7.138203 | 7.162667 | 483.891000 | -125 | -31 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | 0.118708 | -1.776699 | -0.655142 | 50.522000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -3.639711 | 1.069378 | -0.151169 | 44.447000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -4.106399 | 1.007705 | -0.793269 | 44.413000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | kujo find | 1 | -1.071187 | 1.836087 | 0.844407 | 35.949000 | 0 | -1 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -0.824444 | 1.529534 | 0.838188 | 35.721000 | 0 | -1 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 9.923195 | -30.198564 | -78.492638 | 137.332000 | -18 | 0 | -1800 |
| Production cold | linux-6.12 | all | kujo find | 1 | -7.807627 | 32.862238 | 23.221572 | 134.230000 | -7 | 0 | -1240 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.349713 | 15.645083 | 17.099987 | 132.409000 | -11 | 0 | -1600 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 25.168547 | 3.129018 | 20.290570 | 131.091000 | -5 | 0 | -960 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 8.396076 | -10.671181 | -59.005382 | 126.245000 | -7 | 0 | -1224 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.819544 | 2.758274 | 13.162645 | 128.133000 | -14 | 0 | -1616 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 10.332249 | 13.789149 | 19.740650 | 542.034000 | -8 | 0 | -960 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -0.317020 | 20.649863 | 44.465809 | 546.632000 | -12 | 0 | -1320 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 0.554505 | -1.899442 | -10.105960 | 147.249000 | -5 | 0 | -1240 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 11.576497 | 29.840254 | -16.722742 | 149.447000 | -12 | 0 | -1600 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 3.361906 | -30.789127 | 16.817740 | 127.823000 | -11 | 0 | -832 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | -6.690332 | 0.621782 | -8.932371 | 165.596000 | -45 | -7 | -2080 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -2.233038 | 1.995006 | 3.231962 | 150.701000 | -44 | -5 | -568 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -3.476551 | 0.401551 | 2.594130 | 152.277000 | -48 | 3 | -1040 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -10.799774 | 2.223376 | 12.450944 | 105.916000 | 8 | 0 | 1384 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -1.836810 | 12.149969 | 6.205163 | 106.830000 | -2 | 0 | 592 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 5.095188 | -5.929292 | 1.204602 | 94.782000 | -6 | 0 | -1240 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 19.261131 | 2.490198 | 13.280778 | 94.964000 | -2 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -15.902624 | 2.765464 | 9.993081 | 94.163000 | -12 | 0 | -1344 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -14.311547 | 36.149344 | 19.291750 | 93.409000 | -6 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -30.234290 | 32.831744 | 33.391734 | 94.000000 | -14 | 0 | -1616 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -5.201699 | 23.023603 | 11.799883 | 216.089000 | 0 | -1 | -960 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.247229 | -23.144456 | 6.662330 | 104.511000 | -15 | 0 | -1608 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 3.574320 | 15.713023 | 22.080474 | 95.943000 | -2 | 0 | -448 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -9.794022 | 13.101078 | 18.453816 | 95.500000 | -10 | 0 | -832 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.348473 | -3.785543 | -1.720346 | 129.559000 | -22 | -2 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.356177 | -2.899855 | 2.213447 | 129.697000 | -28 | -5 | 568 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -2.442148 | 0.025149 | 1.654208 | 113.956000 | -28 | -3 | -1344 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -2.359857 | 9.670920 | 1.256888 | 112.789000 | -35 | -1 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.049426 | 4.873670 | -1.038385 | 113.042000 | -22 | 0 | -1360 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -1.313923 | 14.675961 | 3.589154 | 258.594000 | -22 | -8 | -1064 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -2.561234 | 7.079419 | -2.528412 | 257.723000 | -47 | -8 | -1528 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -4.104378 | 8.302616 | 8.939004 | 83.583000 | -18 | 0 | -1800 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -7.035763 | 6.126525 | 9.108582 | 83.080000 | -6 | 0 | -1240 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.544254 | 19.654183 | 36.659085 | 82.682000 | -12 | 0 | -1344 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -1.154610 | 8.225813 | -13.322312 | 83.226000 | -2 | 0 | -448 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -4.127547 | 13.127046 | -3.977502 | 81.575000 | -10 | 0 | -832 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -4.691877 | 8.352234 | 2.576890 | 97.008000 | -27 | -7 | -1344 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -6.092750 | 34.010398 | 10.660759 | 97.726000 | -43 | -7 | -1808 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -6.489938 | 24.304064 | 0.059581 | 99.510000 | -43 | -14 | -1552 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -5.159432 | 0.108059 | 3.867681 | 98.327000 | -27 | -4 | -568 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -6.498065 | 25.518494 | 2.392699 | 97.403000 | -46 | -7 | -1040 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 12.509 | 2.509 | 9.065 | 10.000 | 10.429 |
| kujo-source | default | Kujo fd | 10.465 | 2.394 | 7.391 | 8.071 | 8.272 |
| kujo-source | default | Paired kujo find | 12.235 | 2.560 | 8.699 | 9.675 | 10.902 |
| kujo-source | default | Paired Kujo fd | 9.631 | 2.355 | 7.272 | 7.276 | 7.648 |
| kujo-source | default | Blood bfd | 13.720 | 2.622 | 8.951 | 11.098 | 11.337 |
| kujo-source | all | kujo find | 8.507 | 1.886 | 6.366 | 6.621 | 6.922 |
| kujo-source | all | Kujo fd | 7.722 | 1.788 | 5.526 | 5.934 | 6.785 |
| kujo-source | all | Paired kujo find | 8.498 | 1.894 | 6.221 | 6.556 | 6.888 |
| kujo-source | all | Paired Kujo fd | 7.731 | 1.765 | 5.148 | 5.929 | 6.326 |
| kujo-source | all | Blood bfd | 9.941 | 2.095 | 7.453 | 7.846 | 8.741 |
| kujo-source | extension | kujo find | 8.862 | 1.975 | 6.588 | 6.860 | 8.500 |
| kujo-source | extension | Kujo fd | 7.891 | 1.830 | 5.790 | 5.912 | 6.266 |
| kujo-source | extension | Paired kujo find | 8.928 | 1.992 | 6.580 | 6.895 | 7.895 |
| kujo-source | extension | Paired Kujo fd | 7.457 | 1.840 | 5.433 | 5.536 | 5.956 |
| kujo-source | extension | Blood bfd | 10.060 | 2.210 | 7.271 | 7.740 | 8.522 |
| kujo-source | regex | kujo find | 8.912 | 1.826 | 7.007 | 7.094 | 7.912 |
| kujo-source | regex | Kujo fd | 7.861 | 1.662 | 5.617 | 6.199 | 6.239 |
| kujo-source | regex | Paired kujo find | 8.627 | 1.894 | 6.512 | 6.707 | 6.852 |
| kujo-source | regex | Paired Kujo fd | 7.612 | 1.653 | 5.186 | 5.852 | 6.530 |
| kujo-source | regex | Blood bfd | 10.358 | 2.198 | 7.664 | 8.219 | 9.102 |
| kujo-source | metadata | kujo find | 9.720 | 2.645 | 6.585 | 7.071 | 7.563 |
| kujo-source | metadata | Kujo fd | 8.423 | 2.527 | 5.694 | 5.835 | 6.024 |
| kujo-source | metadata | Paired kujo find | 10.066 | 2.777 | 6.695 | 7.289 | 7.871 |
| kujo-source | metadata | Paired Kujo fd | 8.077 | 2.623 | 5.454 | 5.455 | 5.781 |
| kujo-source | metadata | Blood bfd | 10.343 | 2.887 | 7.314 | 7.475 | 7.557 |
| kujo-source | sorted | kujo find | 12.732 | 5.456 | 6.956 | 7.276 | 7.617 |
| kujo-source | sorted | Kujo fd | 12.671 | 5.355 | 7.217 | 7.348 | 7.407 |
| kujo-source | sorted | Paired kujo find | 12.638 | 5.514 | 7.011 | 7.196 | 7.381 |
| kujo-source | sorted | Paired Kujo fd | 12.333 | 5.376 | 6.580 | 6.957 | 7.344 |
| kujo-source | sorted | Blood bfd | 14.414 | 5.606 | 8.667 | 8.697 | 9.189 |
| kujo-source | traversal-only | kujo find | 10.239 | 2.006 | 7.415 | 8.209 | 8.322 |
| kujo-source | traversal-only | Kujo fd | 8.196 | 1.848 | 6.174 | 6.348 | 7.065 |
| kujo-source | traversal-only | Paired kujo find | 9.339 | 2.051 | 7.030 | 7.306 | 8.545 |
| kujo-source | traversal-only | Paired Kujo fd | 8.106 | 1.871 | 5.865 | 6.239 | 6.864 |
| kujo-source | traversal-only | Blood bfd | 9.791 | 2.246 | 7.423 | 7.556 | 7.859 |
| kujo-source | first | kujo find | 5.917 | 1.542 | 4.222 | 4.367 | 4.632 |
| kujo-source | first | Kujo fd | 5.009 | 1.407 | 3.499 | 3.591 | 3.850 |
| kujo-source | first | Paired kujo find | 6.285 | 1.566 | 4.571 | 4.770 | 5.513 |
| kujo-source | first | Paired Kujo fd | 5.223 | 1.435 | 3.672 | 3.780 | 4.525 |
| kujo-source | first | Blood bfd | 7.512 | 1.778 | 5.599 | 5.717 | 5.856 |
| kujo-source | startup | kujo find | 4.392 | 1.290 | 3.041 | 3.154 | 3.328 |
| kujo-source | startup | Kujo fd | 4.418 | 1.223 | 2.826 | 3.185 | 3.283 |
| kujo-source | startup | Paired kujo find | 4.665 | 1.334 | 3.268 | 3.302 | 3.708 |
| kujo-source | startup | Paired Kujo fd | 4.447 | 1.293 | 3.113 | 3.154 | 3.247 |
| kujo-source | startup | Blood bfd | 6.453 | 1.598 | 4.690 | 4.855 | 5.288 |
| generated-30000 | default | kujo find | 47.368 | 10.401 | 36.178 | 37.211 | 37.811 |
| generated-30000 | default | Kujo fd | 46.776 | 10.383 | 34.791 | 36.393 | 36.883 |
| generated-30000 | default | Paired kujo find | 48.316 | 10.835 | 37.108 | 37.785 | 43.511 |
| generated-30000 | default | Paired Kujo fd | 44.407 | 10.554 | 33.506 | 34.158 | 34.336 |
| generated-30000 | default | Blood bfd | 47.358 | 10.636 | 36.569 | 36.722 | 38.376 |
| generated-30000 | all | kujo find | 104.411 | 22.365 | 78.277 | 82.109 | 83.489 |
| generated-30000 | all | Kujo fd | 104.816 | 22.572 | 78.523 | 82.811 | 93.239 |
| generated-30000 | all | Paired kujo find | 103.921 | 22.534 | 79.713 | 81.022 | 83.133 |
| generated-30000 | all | Paired Kujo fd | 100.555 | 22.392 | 77.106 | 78.308 | 81.660 |
| generated-30000 | all | Blood bfd | 104.065 | 22.849 | 80.104 | 80.798 | 83.458 |
| generated-30000 | extension | kujo find | 103.933 | 21.997 | 80.627 | 82.260 | 85.110 |
| generated-30000 | extension | Kujo fd | 102.833 | 21.691 | 78.710 | 80.892 | 83.431 |
| generated-30000 | extension | Paired kujo find | 106.912 | 22.563 | 83.620 | 83.788 | 84.629 |
| generated-30000 | extension | Paired Kujo fd | 103.510 | 22.027 | 77.818 | 81.483 | 82.609 |
| generated-30000 | extension | Blood bfd | 105.559 | 23.399 | 80.809 | 83.345 | 85.588 |
| generated-30000 | regex | kujo find | 116.516 | 26.591 | 82.258 | 89.925 | 134.906 |
| generated-30000 | regex | Kujo fd | 101.151 | 21.419 | 78.306 | 79.539 | 79.732 |
| generated-30000 | regex | Paired kujo find | 104.272 | 22.627 | 80.723 | 81.645 | 92.250 |
| generated-30000 | regex | Paired Kujo fd | 100.274 | 21.605 | 77.409 | 78.669 | 79.050 |
| generated-30000 | regex | Blood bfd | 103.627 | 23.413 | 79.194 | 80.869 | 84.400 |
| generated-30000 | metadata | kujo find | 266.742 | 187.204 | 77.146 | 79.538 | 85.820 |
| generated-30000 | metadata | Kujo fd | 261.646 | 182.829 | 75.748 | 78.591 | 78.817 |
| generated-30000 | metadata | Paired kujo find | 273.456 | 193.539 | 77.337 | 79.917 | 96.010 |
| generated-30000 | metadata | Paired Kujo fd | 271.271 | 191.451 | 79.820 | 81.496 | 81.912 |
| generated-30000 | metadata | Blood bfd | 280.515 | 196.513 | 79.962 | 82.888 | 84.544 |
| generated-30000 | sorted | kujo find | 111.072 | 31.770 | 78.244 | 78.997 | 82.700 |
| generated-30000 | sorted | Kujo fd | 110.246 | 31.949 | 75.127 | 78.297 | 78.728 |
| generated-30000 | sorted | Paired kujo find | 109.333 | 31.495 | 76.405 | 77.838 | 82.614 |
| generated-30000 | sorted | Paired Kujo fd | 107.926 | 30.740 | 74.119 | 77.186 | 81.679 |
| generated-30000 | sorted | Blood bfd | 110.553 | 32.645 | 76.530 | 77.365 | 80.612 |
| generated-30000 | traversal-only | kujo find | 97.804 | 21.093 | 75.611 | 76.711 | 76.834 |
| generated-30000 | traversal-only | Kujo fd | 96.668 | 21.224 | 74.569 | 75.395 | 77.937 |
| generated-30000 | traversal-only | Paired kujo find | 99.364 | 21.558 | 76.617 | 77.835 | 80.537 |
| generated-30000 | traversal-only | Paired Kujo fd | 96.431 | 21.203 | 74.950 | 75.512 | 78.169 |
| generated-30000 | traversal-only | Blood bfd | 100.527 | 22.848 | 77.024 | 77.712 | 78.299 |
| generated-30000 | first | kujo find | 5.699 | 1.516 | 3.976 | 4.183 | 4.393 |
| generated-30000 | first | Kujo fd | 4.965 | 1.354 | 3.405 | 3.604 | 3.612 |
| generated-30000 | first | Paired kujo find | 5.879 | 1.585 | 4.278 | 4.285 | 4.409 |
| generated-30000 | first | Paired Kujo fd | 4.796 | 1.454 | 3.304 | 3.405 | 3.539 |
| generated-30000 | first | Blood bfd | 7.453 | 1.798 | 5.595 | 5.655 | 5.680 |
| generated-30000 | startup | kujo find | 4.252 | 1.295 | 2.868 | 2.875 | 2.969 |
| generated-30000 | startup | Kujo fd | 3.991 | 1.296 | 2.687 | 2.694 | 2.712 |
| generated-30000 | startup | Paired kujo find | 4.330 | 1.359 | 2.931 | 2.991 | 3.046 |
| generated-30000 | startup | Paired Kujo fd | 4.185 | 1.308 | 2.769 | 2.877 | 3.014 |
| generated-30000 | startup | Blood bfd | 6.258 | 1.621 | 4.633 | 4.658 | 4.692 |
| linux-6.12 | default | kujo find | 897.527 | 136.069 | 708.578 | 761.458 | 836.742 |
| linux-6.12 | default | Kujo fd | 887.032 | 137.332 | 733.258 | 745.038 | 773.280 |
| linux-6.12 | default | Paired kujo find | 911.824 | 136.804 | 743.441 | 778.405 | 886.025 |
| linux-6.12 | default | Paired Kujo fd | 965.525 | 140.586 | 795.412 | 827.064 | 853.233 |
| linux-6.12 | default | Blood bfd | 917.230 | 137.356 | 721.961 | 782.181 | 815.690 |
| linux-6.12 | all | kujo find | 922.424 | 134.230 | 741.212 | 786.135 | 823.221 |
| linux-6.12 | all | Kujo fd | 905.207 | 132.409 | 742.848 | 772.798 | 811.557 |
| linux-6.12 | all | Paired kujo find | 899.202 | 134.577 | 722.278 | 765.833 | 810.719 |
| linux-6.12 | all | Paired Kujo fd | 888.107 | 130.896 | 750.411 | 757.409 | 850.069 |
| linux-6.12 | all | Blood bfd | 889.561 | 134.695 | 740.656 | 754.866 | 842.279 |
| linux-6.12 | extension | kujo find | 890.013 | 131.091 | 735.579 | 758.922 | 788.502 |
| linux-6.12 | extension | Kujo fd | 886.135 | 133.212 | 725.685 | 755.723 | 805.450 |
| linux-6.12 | extension | Paired kujo find | 869.722 | 130.206 | 724.786 | 742.375 | 761.911 |
| linux-6.12 | extension | Paired Kujo fd | 871.882 | 128.822 | 731.225 | 746.326 | 776.782 |
| linux-6.12 | extension | Blood bfd | 886.884 | 134.151 | 746.527 | 756.019 | 782.558 |
| linux-6.12 | regex | kujo find | 885.932 | 126.245 | 739.068 | 760.324 | 783.842 |
| linux-6.12 | regex | Kujo fd | 899.362 | 128.133 | 751.153 | 770.292 | 824.580 |
| linux-6.12 | regex | Paired kujo find | 944.938 | 137.204 | 756.138 | 806.420 | 870.378 |
| linux-6.12 | regex | Paired Kujo fd | 886.199 | 128.326 | 747.649 | 756.028 | 821.900 |
| linux-6.12 | regex | Blood bfd | 896.604 | 133.733 | 745.168 | 763.216 | 782.777 |
| linux-6.12 | metadata | kujo find | 1325.618 | 542.034 | 743.196 | 780.736 | 858.991 |
| linux-6.12 | metadata | Kujo fd | 1332.478 | 546.632 | 753.453 | 781.536 | 795.424 |
| linux-6.12 | metadata | Paired kujo find | 1305.877 | 541.193 | 744.568 | 764.684 | 860.056 |
| linux-6.12 | metadata | Paired Kujo fd | 1288.012 | 536.558 | 728.848 | 748.398 | 786.372 |
| linux-6.12 | metadata | Blood bfd | 1311.828 | 554.877 | 733.989 | 760.164 | 798.882 |
| linux-6.12 | sorted | kujo find | 882.865 | 147.249 | 706.502 | 736.575 | 779.834 |
| linux-6.12 | sorted | Kujo fd | 914.605 | 149.447 | 712.887 | 764.093 | 779.750 |
| linux-6.12 | sorted | Paired kujo find | 892.971 | 145.944 | 728.444 | 748.735 | 780.815 |
| linux-6.12 | sorted | Paired Kujo fd | 931.328 | 152.138 | 707.488 | 775.748 | 794.365 |
| linux-6.12 | sorted | Blood bfd | 884.765 | 150.255 | 722.408 | 734.229 | 793.210 |
| linux-6.12 | traversal-only | kujo find | 899.373 | 128.882 | 740.993 | 768.205 | 777.019 |
| linux-6.12 | traversal-only | Kujo fd | 887.145 | 127.823 | 753.815 | 761.012 | 771.705 |
| linux-6.12 | traversal-only | Paired kujo find | 871.306 | 128.315 | 737.297 | 742.991 | 811.620 |
| linux-6.12 | traversal-only | Paired Kujo fd | 870.327 | 127.255 | 740.864 | 741.472 | 800.133 |
| linux-6.12 | traversal-only | Blood bfd | 917.934 | 133.012 | 742.149 | 784.922 | 847.305 |
| linux-6.12 | first | kujo find | 5.764 | 1.581 | 4.048 | 4.203 | 4.337 |
| linux-6.12 | first | Kujo fd | 4.944 | 1.431 | 3.466 | 3.473 | 3.568 |
| linux-6.12 | first | Paired kujo find | 6.392 | 1.774 | 4.333 | 4.497 | 4.744 |
| linux-6.12 | first | Paired Kujo fd | 5.173 | 1.697 | 3.433 | 3.525 | 3.614 |
| linux-6.12 | first | Blood bfd | 7.538 | 1.840 | 5.579 | 5.730 | 6.185 |
| linux-6.12 | startup | kujo find | 4.526 | 1.405 | 2.963 | 3.093 | 3.504 |
| linux-6.12 | startup | Kujo fd | 4.194 | 1.340 | 2.773 | 2.843 | 2.911 |
| linux-6.12 | startup | Paired kujo find | 4.562 | 1.415 | 2.982 | 3.147 | 3.348 |
| linux-6.12 | startup | Paired Kujo fd | 4.405 | 1.424 | 2.924 | 2.981 | 3.047 |
| linux-6.12 | startup | Blood bfd | 6.614 | 1.683 | 4.562 | 4.762 | 5.314 |
| kubernetes-v1.32.0 | default | kujo find | 782.443 | 105.916 | 647.636 | 676.257 | 699.932 |
| kubernetes-v1.32.0 | default | Kujo fd | 792.370 | 106.830 | 648.221 | 685.324 | 731.115 |
| kubernetes-v1.32.0 | default | Paired kujo find | 769.992 | 105.440 | 658.652 | 664.935 | 680.911 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 786.165 | 106.446 | 666.385 | 677.922 | 713.440 |
| kubernetes-v1.32.0 | default | Blood bfd | 780.220 | 103.520 | 647.322 | 679.406 | 686.634 |
| kubernetes-v1.32.0 | all | kujo find | 749.322 | 94.782 | 628.217 | 654.540 | 691.693 |
| kubernetes-v1.32.0 | all | Kujo fd | 746.879 | 94.035 | 631.257 | 652.949 | 707.896 |
| kubernetes-v1.32.0 | all | Paired kujo find | 748.118 | 95.506 | 636.322 | 651.435 | 674.276 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 747.897 | 94.617 | 646.260 | 653.280 | 664.701 |
| kubernetes-v1.32.0 | all | Blood bfd | 755.252 | 94.453 | 633.706 | 660.799 | 676.072 |
| kubernetes-v1.32.0 | extension | kujo find | 751.349 | 94.964 | 634.097 | 655.652 | 685.252 |
| kubernetes-v1.32.0 | extension | Kujo fd | 751.624 | 94.163 | 623.927 | 658.083 | 749.511 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 738.068 | 95.191 | 634.147 | 643.620 | 673.103 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 741.631 | 94.043 | 631.298 | 647.892 | 660.349 |
| kubernetes-v1.32.0 | extension | Blood bfd | 748.859 | 94.700 | 652.055 | 656.305 | 668.197 |
| kubernetes-v1.32.0 | regex | kujo find | 769.548 | 93.409 | 660.408 | 676.633 | 691.028 |
| kubernetes-v1.32.0 | regex | Kujo fd | 766.231 | 94.000 | 628.144 | 672.231 | 712.627 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 750.256 | 93.074 | 636.765 | 656.388 | 676.381 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 732.839 | 94.857 | 635.809 | 638.976 | 722.075 |
| kubernetes-v1.32.0 | regex | Blood bfd | 733.399 | 93.699 | 630.142 | 640.071 | 668.420 |
| kubernetes-v1.32.0 | metadata | kujo find | 883.476 | 216.089 | 651.782 | 667.328 | 761.017 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 854.878 | 211.255 | 623.181 | 644.742 | 676.173 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 871.676 | 215.445 | 634.863 | 654.907 | 677.439 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 865.354 | 214.029 | 629.652 | 650.568 | 686.679 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 860.453 | 215.749 | 625.607 | 646.979 | 674.948 |
| kubernetes-v1.32.0 | sorted | kujo find | 735.368 | 105.358 | 628.330 | 629.946 | 646.405 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 744.847 | 104.511 | 618.323 | 640.336 | 663.666 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 735.811 | 104.628 | 621.227 | 630.637 | 647.399 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 738.185 | 104.181 | 632.062 | 633.893 | 640.618 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 767.992 | 106.059 | 655.992 | 664.193 | 700.424 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 769.985 | 95.943 | 646.606 | 674.042 | 716.354 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 767.373 | 95.500 | 657.723 | 673.264 | 768.604 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 747.904 | 95.465 | 628.201 | 654.666 | 698.843 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 748.919 | 93.483 | 623.867 | 654.607 | 723.660 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 754.272 | 94.664 | 633.540 | 660.187 | 713.474 |
| kubernetes-v1.32.0 | first | kujo find | 6.043 | 1.732 | 4.248 | 4.339 | 4.639 |
| kubernetes-v1.32.0 | first | Kujo fd | 5.405 | 1.630 | 3.522 | 3.775 | 3.896 |
| kubernetes-v1.32.0 | first | Paired kujo find | 6.302 | 1.791 | 4.478 | 4.530 | 4.974 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.325 | 1.650 | 3.564 | 3.672 | 3.688 |
| kubernetes-v1.32.0 | first | Blood bfd | 7.829 | 2.007 | 5.596 | 5.704 | 5.935 |
| kubernetes-v1.32.0 | startup | kujo find | 4.725 | 1.544 | 3.131 | 3.181 | 3.289 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.521 | 1.460 | 2.967 | 3.056 | 3.238 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 4.834 | 1.567 | 3.203 | 3.266 | 3.378 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 4.643 | 1.553 | 3.029 | 3.079 | 3.341 |
| kubernetes-v1.32.0 | startup | Blood bfd | 6.756 | 1.830 | 4.783 | 5.004 | 5.191 |
| generated-wide-16384 | default | kujo find | 585.603 | 81.394 | 4.759 | 504.678 | 589.197 |
| generated-wide-16384 | default | Kujo fd | 594.242 | 83.583 | 503.248 | 510.279 | 526.077 |
| generated-wide-16384 | default | Paired kujo find | 584.818 | 83.681 | 495.986 | 501.137 | 642.950 |
| generated-wide-16384 | default | Paired Kujo fd | 585.303 | 82.567 | 497.759 | 502.531 | 616.251 |
| generated-wide-16384 | default | Blood bfd | 585.940 | 83.867 | 498.956 | 502.389 | 508.048 |
| generated-wide-16384 | all | kujo find | 609.446 | 83.080 | 516.274 | 528.118 | 574.528 |
| generated-wide-16384 | all | Kujo fd | 594.198 | 81.075 | 498.862 | 513.123 | 519.877 |
| generated-wide-16384 | all | Paired kujo find | 600.337 | 80.787 | 513.652 | 517.112 | 564.565 |
| generated-wide-16384 | all | Paired Kujo fd | 600.502 | 80.118 | 518.177 | 522.707 | 560.505 |
| generated-wide-16384 | all | Blood bfd | 603.319 | 83.949 | 507.603 | 519.588 | 581.994 |
| generated-wide-16384 | extension | kujo find | 607.050 | 81.437 | 518.965 | 524.793 | 554.379 |
| generated-wide-16384 | extension | Kujo fd | 634.728 | 82.682 | 507.227 | 552.673 | 574.799 |
| generated-wide-16384 | extension | Paired kujo find | 619.578 | 82.289 | 508.541 | 537.289 | 578.369 |
| generated-wide-16384 | extension | Paired Kujo fd | 598.069 | 82.962 | 509.065 | 518.113 | 565.747 |
| generated-wide-16384 | extension | Blood bfd | 615.074 | 81.828 | 511.061 | 533.493 | 549.402 |
| generated-wide-16384 | traversal-only | kujo find | 606.582 | 83.226 | 501.146 | 523.356 | 557.830 |
| generated-wide-16384 | traversal-only | Kujo fd | 611.483 | 81.575 | 498.155 | 531.487 | 566.688 |
| generated-wide-16384 | traversal-only | Paired kujo find | 619.905 | 85.038 | 518.288 | 534.867 | 598.097 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 615.461 | 83.333 | 501.459 | 532.095 | 555.277 |
| generated-wide-16384 | traversal-only | Blood bfd | 598.356 | 83.682 | 493.339 | 513.805 | 556.384 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.394 | 0.625 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.349 | 0.653 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.554 | 0.630 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.313 | 0.651 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.289 | 0.626 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.514 | 0.303 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.510 | 0.316 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.497 | 0.304 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.487 | 0.298 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.508 | 0.293 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 2.736 | 0.778 | 2.270 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 2.859 | 0.853 | 2.076 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.159 | 0.918 | 1.694 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.968 | 0.811 | 2.417 |
| source | bfd | cold | 8 | 7 | 30 | 3.024 | 0.972 | 5.159 |
| source | kujo | warm | 8 | 7 | 30 | 0.942 | 0.544 | 2.919 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.945 | 0.504 | 2.793 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.870 | 0.516 | 2.673 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.943 | 0.525 | 2.817 |
| source | bfd | warm | 8 | 7 | 30 | 0.970 | 0.552 | 3.498 |
| wide | kujo | cold | 1 | 0 | 8210 | 675.502 | 108.740 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 661.210 | 104.971 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 668.957 | 105.892 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 659.259 | 107.603 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 675.220 | 109.313 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 136.177 | 67.690 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 131.856 | 65.617 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 126.211 | 62.620 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 129.236 | 64.205 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 129.636 | 64.450 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 755.082 | 159.807 | 4.369 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 743.839 | 151.682 | 4.523 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 740.787 | 156.168 | 4.216 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 745.825 | 156.911 | 3.201 |
| wide | bfd | cold | 8 | 7 | 8198 | 759.163 | 166.581 | 5.490 |
| wide | kujo | warm | 8 | 7 | 8210 | 323.888 | 161.667 | 3.967 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 319.786 | 159.783 | 4.202 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 318.915 | 158.217 | 3.366 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 319.541 | 158.811 | 4.234 |
| wide | bfd | warm | 8 | 7 | 8198 | 335.884 | 167.690 | 4.765 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.563 | 2.183 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.581 | 2.111 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.408 | 2.084 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.453 | 2.124 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.421 | 2.116 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.554 | 0.634 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.489 | 0.563 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.507 | 0.537 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.502 | 0.565 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.526 | 0.548 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 2.840 | 2.312 | 1.919 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 2.878 | 2.305 | 1.562 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 2.824 | 2.282 | 1.753 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.963 | 2.427 | 1.927 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.013 | 2.700 | 5.655 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.916 | 0.868 | 2.902 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.913 | 0.748 | 3.068 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.973 | 0.848 | 2.786 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.978 | 0.798 | 2.836 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.008 | 0.813 | 3.334 |
| generated-default | kujo | cold | 1 | 0 | 314 | 28.924 | 18.635 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 26.305 | 18.886 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 25.664 | 18.320 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 25.775 | 18.371 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 26.852 | 19.897 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 6.370 | 3.040 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 6.165 | 2.928 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 6.170 | 2.887 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 6.176 | 2.830 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 6.617 | 2.877 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 30.047 | 22.471 | 89.800 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 35.145 | 33.829 | 96.120 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 31.518 | 22.571 | 84.848 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 58.727 | 31.972 | 99.762 |
| generated-default | bfd | cold | 8 | 7 | 314 | 57.814 | 32.703 | 86.271 |
| generated-default | kujo | warm | 8 | 7 | 314 | 11.614 | 5.472 | 58.064 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 10.974 | 5.163 | 58.251 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 12.116 | 5.105 | 51.451 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 11.122 | 5.587 | 53.857 |
| generated-default | bfd | warm | 8 | 7 | 314 | 12.272 | 5.678 | 53.650 |
