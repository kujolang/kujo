Of 27 previous losses, 17 now win. 10 still lose and 42 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | kujo find | 1 | 0.015852 | -0.066449 | 0.007491 | 0.703000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | default | kujo find | 8 | -0.284885 | 0.118656 | 0.462265 | 2.369000 | 6 | -5 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.388085 | 0.067489 | 0.041802 | 2.211000 | 0 | 2 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.430485 | 0.015302 | 0.004997 | 2.109000 | -11 | 2 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.178993 | 3.211477 | 3.146602 | 2.915000 | -4 | 0 | -968 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.021021 | 4.891592 | 6.923747 | 6.394000 | -15 | 0 | -1848 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.122260 | 7.292691 | 7.151201 | 2.491000 | -1 | 0 | -656 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.444748 | -0.673741 | 0.037209 | 4.506000 | -7 | -1 | -984 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.112000 | 0.066131 | -0.103564 | 4.477000 | -8 | -4 | -1080 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.054786 | -0.563093 | 0.336260 | 7.426000 | -15 | -1 | -1800 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.266510 | 0.285665 | 0.426965 | 3.694000 | 3 | -1 | -584 |
| Synthetic cold | kujo-source | startup | kujo find | 8 | -0.864895 | 0.558455 | 2.342993 | 1.518000 | -11 | 0 | -1888 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.282329 | 27.960981 | 27.123287 | 11.877000 | -5 | 0 | -976 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -0.882375 | 37.127846 | 27.123876 | 25.326000 | -6 | 0 | -1456 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -1.836839 | 17.024414 | 20.729294 | 25.082000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -0.968686 | 6.999322 | 9.220675 | 24.894000 | -3 | 0 | -1176 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -0.950151 | 3.863945 | 16.623301 | 24.970000 | -7 | 0 | -1472 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | -5.323908 | 2.093157 | -24.004263 | 193.597000 | -12 | 0 | -1576 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.501371 | -0.993404 | -3.055829 | 16.840000 | 14 | -4 | -1000 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | -0.556556 | 3.240847 | 4.149906 | 16.840000 | 12 | -4 | -1504 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.278634 | -2.155208 | 0.756981 | 34.578000 | 56 | -2 | -1104 |
| Synthetic cold | generated-30000 | metadata | kujo find | 8 | -1.241527 | 8.712932 | 14.521667 | 239.810000 | 8 | 23 | -1088 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | -1.693610 | 10.212559 | 14.995417 | 49.662000 | 70 | 6 | -1368 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.260588 | -2.078613 | 0.549779 | 33.593000 | 62 | 7 | -592 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 0.202015 | -22.282410 | 0.133268 | 542.032000 | -123 | -46 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.741678 | 1.295793 | -1.604372 | 52.524000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.629903 | 1.550411 | -1.435380 | 52.819000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.871696 | -3.184042 | -0.224988 | 61.487000 | -57 | -24 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -5.456428 | 13.103593 | 9.448410 | 153.428000 | -12 | -1 | -1576 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.877154 | 20.502770 | 35.191800 | 153.262000 | -20 | -1 | -2048 |
| Production cold | linux-6.12 | all | kujo find | 1 | 3.293697 | -11.371259 | 10.874121 | 145.692000 | -6 | 0 | -1456 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 3.216668 | -0.436225 | 48.008614 | 146.208000 | -15 | 0 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -1.787259 | 106.223982 | 107.847232 | 145.348000 | -4 | 0 | -1176 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -7.476833 | 65.197912 | 14.667694 | 143.404000 | -14 | 0 | -1600 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -15.015362 | 67.508735 | 28.970945 | 577.555000 | -14 | -1 | -1576 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 1.727104 | -17.111012 | 8.454442 | 171.075000 | -5 | -1 | -1456 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -1.515145 | 99.966840 | 76.928833 | 171.231000 | -14 | 0 | -1856 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -6.616843 | 123.107360 | 93.289806 | 143.692000 | -11 | 0 | -1088 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -1.326356 | 26.677759 | 30.028910 | 189.925000 | -53 | -15 | -1808 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.135545 | -3.668484 | -11.858091 | 186.388000 | -40 | -12 | -1104 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -1.535701 | 0.241867 | -1.426046 | 186.022000 | -61 | -8 | -1824 |
| Production cold | linux-6.12 | metadata | kujo find | 8 | -0.536149 | 0.300275 | 0.961589 | 729.758000 | -22 | -143 | -1088 |
| Production cold | linux-6.12 | metadata | Kujo fd | 8 | -3.467812 | 88.834804 | -4.599021 | 728.650000 | -39 | -215 | -1528 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -6.945784 | 83.608622 | 79.747104 | 125.826000 | 7 | 0 | 1376 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -3.129702 | 96.194007 | 75.454616 | 125.133000 | -1 | 0 | 600 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -2.367082 | 64.403581 | 53.316584 | 106.406000 | -2 | 0 | -1176 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -2.313666 | 23.519944 | -27.978872 | 106.064000 | -13 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 1.928244 | 255.007595 | 33.007906 | 105.641000 | -7 | 0 | -1472 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.226545 | 44.076133 | 61.825847 | 230.998000 | -6 | -1 | -1176 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -14.092929 | 63.966189 | 118.458288 | 119.301000 | -15 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 6.153514 | 31.342766 | 56.444474 | 106.129000 | -3 | 0 | -664 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 3.632279 | -24.956080 | 23.927097 | 104.978000 | -13 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -0.455351 | 15.724323 | -23.234897 | 161.949000 | -53 | -13 | 1352 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -2.010447 | 16.936323 | 50.854007 | 138.007000 | -38 | -8 | -1808 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -2.707921 | 2.726551 | 8.520798 | 138.550000 | -62 | -1 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -2.344432 | 3.634902 | -2.333311 | 136.291000 | -46 | -3 | -1384 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | -3.396902 | 9.141812 | 16.854538 | 136.653000 | -47 | -2 | -1824 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -3.632332 | 13.024438 | 6.533820 | 295.055000 | -34 | -20 | -1088 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | -2.414007 | 9.419945 | 5.154397 | 149.673000 | -42 | -4 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -2.503934 | 13.811108 | -0.765030 | 135.878000 | -31 | -5 | -1040 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 6.471078 | -41.201293 | -117.642641 | 93.696000 | -11 | 0 | -1576 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 0.799775 | 155.110283 | -55.633040 | 94.488000 | -19 | 0 | -2048 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 9.942311 | -18.727823 | -90.886912 | 93.622000 | -6 | 0 | -1456 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.833713 | 2.115339 | 50.388200 | 93.341000 | -14 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 0.339569 | -3.889839 | 10.639520 | 93.765000 | -3 | 0 | -1176 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.398973 | -90.210638 | -89.476247 | 92.535000 | -11 | 0 | -1088 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | -7.489100 | 5.273095 | -5.610514 | 118.818000 | -40 | -6 | -2072 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -4.672657 | 10.797726 | 16.995755 | 116.371000 | -20 | -5 | -592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -5.368812 | 13.452153 | -26.835804 | 115.483000 | -33 | -3 | -1040 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 14.297 | 2.915 | 10.247 | 11.528 | 33.118 |
| kujo-source | default | Kujo fd | 10.366 | 2.674 | 7.483 | 7.748 | 8.590 |
| kujo-source | default | Paired kujo find | 11.150 | 2.934 | 7.829 | 8.276 | 8.292 |
| kujo-source | default | Paired Kujo fd | 10.093 | 2.693 | 7.041 | 7.172 | 14.228 |
| kujo-source | default | Blood bfd | 11.085 | 2.976 | 7.945 | 8.109 | 18.299 |
| kujo-source | all | kujo find | 8.011 | 2.186 | 5.825 | 5.887 | 6.190 |
| kujo-source | all | Kujo fd | 7.398 | 2.000 | 4.979 | 5.398 | 11.147 |
| kujo-source | all | Paired kujo find | 9.247 | 2.326 | 6.059 | 6.888 | 7.282 |
| kujo-source | all | Paired Kujo fd | 8.517 | 2.070 | 5.457 | 6.323 | 8.242 |
| kujo-source | all | Blood bfd | 9.310 | 2.590 | 6.305 | 6.780 | 32.524 |
| kujo-source | extension | kujo find | 8.808 | 2.294 | 6.234 | 6.536 | 10.199 |
| kujo-source | extension | Kujo fd | 8.351 | 2.078 | 5.005 | 6.307 | 6.480 |
| kujo-source | extension | Paired kujo find | 12.010 | 2.347 | 6.376 | 9.663 | 20.185 |
| kujo-source | extension | Paired Kujo fd | 10.297 | 2.174 | 6.040 | 8.123 | 13.366 |
| kujo-source | extension | Blood bfd | 8.992 | 2.484 | 6.380 | 6.508 | 6.872 |
| kujo-source | regex | kujo find | 7.953 | 2.163 | 5.790 | 5.834 | 6.120 |
| kujo-source | regex | Kujo fd | 6.937 | 1.994 | 4.805 | 4.943 | 81.115 |
| kujo-source | regex | Paired kujo find | 8.210 | 2.270 | 5.839 | 5.925 | 6.225 |
| kujo-source | regex | Paired Kujo fd | 7.462 | 2.032 | 5.399 | 5.432 | 5.724 |
| kujo-source | regex | Blood bfd | 10.093 | 2.568 | 6.893 | 7.509 | 8.840 |
| kujo-source | metadata | kujo find | 10.125 | 3.066 | 6.472 | 7.059 | 28.699 |
| kujo-source | metadata | Kujo fd | 8.731 | 2.850 | 5.187 | 5.881 | 8.505 |
| kujo-source | metadata | Paired kujo find | 9.410 | 3.137 | 6.106 | 6.273 | 72.490 |
| kujo-source | metadata | Paired Kujo fd | 8.495 | 2.897 | 5.468 | 5.614 | 6.369 |
| kujo-source | metadata | Blood bfd | 14.848 | 3.435 | 7.055 | 11.413 | 74.364 |
| kujo-source | sorted | kujo find | 13.795 | 6.596 | 6.506 | 7.034 | 7.199 |
| kujo-source | sorted | Kujo fd | 19.126 | 6.394 | 6.187 | 12.886 | 126.753 |
| kujo-source | sorted | Paired kujo find | 16.884 | 6.830 | 6.594 | 10.420 | 150.795 |
| kujo-source | sorted | Paired Kujo fd | 12.202 | 6.349 | 5.585 | 5.941 | 6.229 |
| kujo-source | sorted | Blood bfd | 14.234 | 6.743 | 7.179 | 7.313 | 13.564 |
| kujo-source | traversal-only | kujo find | 17.345 | 2.491 | 6.798 | 14.854 | 15.858 |
| kujo-source | traversal-only | Kujo fd | 7.736 | 2.250 | 5.298 | 5.486 | 5.806 |
| kujo-source | traversal-only | Paired kujo find | 10.193 | 2.537 | 7.331 | 7.505 | 23.751 |
| kujo-source | traversal-only | Paired Kujo fd | 8.947 | 2.355 | 6.017 | 6.616 | 11.583 |
| kujo-source | traversal-only | Blood bfd | 10.052 | 2.749 | 6.560 | 7.303 | 351.397 |
| kujo-source | first | kujo find | 6.161 | 1.830 | 4.256 | 4.268 | 4.472 |
| kujo-source | first | Kujo fd | 5.193 | 1.718 | 3.203 | 3.365 | 5.557 |
| kujo-source | first | Paired kujo find | 6.430 | 1.970 | 4.216 | 4.252 | 4.832 |
| kujo-source | first | Paired Kujo fd | 5.263 | 1.783 | 3.404 | 3.488 | 3.579 |
| kujo-source | first | Blood bfd | 10.231 | 2.224 | 5.179 | 8.007 | 95.350 |
| kujo-source | startup | kujo find | 4.560 | 1.600 | 2.768 | 2.869 | 9.310 |
| kujo-source | startup | Kujo fd | 4.105 | 1.508 | 2.597 | 2.616 | 2.910 |
| kujo-source | startup | Paired kujo find | 4.659 | 1.723 | 2.741 | 2.859 | 2.936 |
| kujo-source | startup | Paired Kujo fd | 4.266 | 1.549 | 2.603 | 2.717 | 6.324 |
| kujo-source | startup | Blood bfd | 5.997 | 1.959 | 4.038 | 4.120 | 4.265 |
| generated-30000 | default | kujo find | 89.812 | 11.877 | 34.688 | 77.935 | 193.461 |
| generated-30000 | default | Kujo fd | 57.431 | 11.894 | 34.899 | 45.537 | 270.895 |
| generated-30000 | default | Paired kujo find | 62.688 | 11.985 | 41.196 | 50.706 | 333.834 |
| generated-30000 | default | Paired Kujo fd | 45.833 | 11.828 | 33.120 | 34.337 | 38.338 |
| generated-30000 | default | Blood bfd | 61.851 | 12.472 | 36.724 | 49.379 | 113.453 |
| generated-30000 | all | kujo find | 137.817 | 25.326 | 102.243 | 112.295 | 115.612 |
| generated-30000 | all | Kujo fd | 117.714 | 25.082 | 71.750 | 92.326 | 148.147 |
| generated-30000 | all | Paired kujo find | 110.693 | 25.875 | 82.740 | 85.618 | 131.637 |
| generated-30000 | all | Paired Kujo fd | 96.984 | 25.104 | 68.290 | 71.625 | 107.170 |
| generated-30000 | all | Blood bfd | 100.689 | 26.923 | 73.538 | 73.971 | 89.101 |
| generated-30000 | extension | kujo find | 108.376 | 24.894 | 80.054 | 83.656 | 93.846 |
| generated-30000 | extension | Kujo fd | 96.419 | 24.522 | 70.869 | 72.034 | 105.600 |
| generated-30000 | extension | Paired kujo find | 99.156 | 24.769 | 71.002 | 74.268 | 74.832 |
| generated-30000 | extension | Paired Kujo fd | 127.405 | 24.734 | 72.965 | 102.648 | 134.127 |
| generated-30000 | extension | Blood bfd | 101.377 | 25.426 | 73.740 | 76.078 | 93.565 |
| generated-30000 | regex | kujo find | 119.531 | 24.970 | 87.712 | 94.954 | 105.099 |
| generated-30000 | regex | Kujo fd | 104.691 | 24.392 | 72.244 | 80.299 | 117.834 |
| generated-30000 | regex | Paired kujo find | 102.908 | 24.680 | 77.354 | 78.228 | 106.520 |
| generated-30000 | regex | Paired Kujo fd | 106.276 | 24.441 | 75.332 | 81.835 | 85.288 |
| generated-30000 | regex | Blood bfd | 115.667 | 26.880 | 72.937 | 88.787 | 120.412 |
| generated-30000 | metadata | kujo find | 271.819 | 193.720 | 75.913 | 77.155 | 78.445 |
| generated-30000 | metadata | Kujo fd | 277.432 | 193.597 | 71.828 | 83.996 | 99.633 |
| generated-30000 | metadata | Paired kujo find | 279.055 | 194.773 | 78.392 | 84.282 | 496.248 |
| generated-30000 | metadata | Paired Kujo fd | 301.436 | 194.202 | 92.002 | 107.234 | 148.294 |
| generated-30000 | metadata | Blood bfd | 275.339 | 198.217 | 74.407 | 77.143 | 142.498 |
| generated-30000 | sorted | kujo find | 109.142 | 36.574 | 69.401 | 72.358 | 79.287 |
| generated-30000 | sorted | Kujo fd | 109.383 | 36.524 | 68.169 | 72.512 | 83.406 |
| generated-30000 | sorted | Paired kujo find | 109.724 | 36.114 | 72.036 | 73.962 | 393.680 |
| generated-30000 | sorted | Paired Kujo fd | 115.089 | 35.921 | 74.555 | 79.168 | 102.888 |
| generated-30000 | sorted | Blood bfd | 115.156 | 37.777 | 75.968 | 77.382 | 78.353 |
| generated-30000 | traversal-only | kujo find | 94.051 | 24.071 | 68.763 | 70.154 | 328.729 |
| generated-30000 | traversal-only | Kujo fd | 105.810 | 23.996 | 74.706 | 81.814 | 127.413 |
| generated-30000 | traversal-only | Paired kujo find | 198.444 | 24.721 | 101.664 | 173.723 | 188.961 |
| generated-30000 | traversal-only | Paired Kujo fd | 184.245 | 24.467 | 117.939 | 159.778 | 238.596 |
| generated-30000 | traversal-only | Blood bfd | 165.734 | 26.162 | 78.731 | 139.572 | 431.191 |
| generated-30000 | first | kujo find | 5.921 | 1.734 | 4.028 | 4.178 | 6.126 |
| generated-30000 | first | Kujo fd | 4.610 | 1.584 | 3.018 | 3.037 | 8.092 |
| generated-30000 | first | Paired kujo find | 5.679 | 1.813 | 3.866 | 3.870 | 4.110 |
| generated-30000 | first | Paired Kujo fd | 5.148 | 1.651 | 3.389 | 3.508 | 3.985 |
| generated-30000 | first | Blood bfd | 7.091 | 2.028 | 4.865 | 5.063 | 5.328 |
| generated-30000 | startup | kujo find | 4.392 | 1.508 | 2.674 | 2.890 | 2.900 |
| generated-30000 | startup | Kujo fd | 4.759 | 1.444 | 2.587 | 3.315 | 4.219 |
| generated-30000 | startup | Paired kujo find | 4.534 | 1.561 | 2.641 | 2.965 | 2.973 |
| generated-30000 | startup | Paired Kujo fd | 4.521 | 1.515 | 2.578 | 3.007 | 17.343 |
| generated-30000 | startup | Blood bfd | 6.673 | 1.831 | 4.475 | 4.843 | 5.612 |
| linux-6.12 | default | kujo find | 891.287 | 153.428 | 704.731 | 737.859 | 812.405 |
| linux-6.12 | default | Kujo fd | 898.686 | 153.262 | 676.302 | 745.831 | 788.930 |
| linux-6.12 | default | Paired kujo find | 881.838 | 153.481 | 681.632 | 728.156 | 798.104 |
| linux-6.12 | default | Paired Kujo fd | 863.494 | 153.233 | 704.582 | 710.141 | 798.973 |
| linux-6.12 | default | Blood bfd | 878.183 | 156.163 | 714.204 | 722.843 | 770.200 |
| linux-6.12 | all | kujo find | 870.534 | 145.692 | 685.356 | 724.842 | 764.402 |
| linux-6.12 | all | Kujo fd | 881.469 | 146.208 | 674.684 | 735.261 | 753.571 |
| linux-6.12 | all | Paired kujo find | 859.660 | 146.733 | 684.155 | 711.600 | 773.432 |
| linux-6.12 | all | Paired Kujo fd | 833.460 | 145.741 | 677.555 | 687.199 | 780.151 |
| linux-6.12 | all | Blood bfd | 881.905 | 152.306 | 705.323 | 729.290 | 829.522 |
| linux-6.12 | extension | kujo find | 971.926 | 145.348 | 720.632 | 826.578 | 1562.189 |
| linux-6.12 | extension | Kujo fd | 930.900 | 143.404 | 665.415 | 788.412 | 867.979 |
| linux-6.12 | extension | Paired kujo find | 864.078 | 144.958 | 680.466 | 719.680 | 1536.918 |
| linux-6.12 | extension | Paired Kujo fd | 916.232 | 143.962 | 691.570 | 771.931 | 1095.200 |
| linux-6.12 | extension | Blood bfd | 865.702 | 147.406 | 665.305 | 718.296 | 1196.972 |
| linux-6.12 | regex | kujo find | 834.989 | 144.961 | 661.188 | 689.706 | 1011.021 |
| linux-6.12 | regex | Kujo fd | 847.866 | 143.686 | 669.602 | 704.802 | 990.303 |
| linux-6.12 | regex | Paired kujo find | 880.695 | 145.830 | 718.844 | 734.865 | 1783.154 |
| linux-6.12 | regex | Paired Kujo fd | 890.384 | 144.413 | 662.303 | 745.749 | 969.311 |
| linux-6.12 | regex | Blood bfd | 906.299 | 153.523 | 691.224 | 754.319 | 805.370 |
| linux-6.12 | metadata | kujo find | 1321.587 | 575.884 | 709.453 | 740.804 | 857.056 |
| linux-6.12 | metadata | Kujo fd | 1407.514 | 577.555 | 741.200 | 828.678 | 1431.635 |
| linux-6.12 | metadata | Paired kujo find | 1367.315 | 578.070 | 721.347 | 789.245 | 1105.829 |
| linux-6.12 | metadata | Paired Kujo fd | 1378.543 | 577.678 | 722.037 | 800.940 | 976.360 |
| linux-6.12 | metadata | Blood bfd | 1340.005 | 595.750 | 720.901 | 742.476 | 869.777 |
| linux-6.12 | sorted | kujo find | 951.056 | 171.075 | 719.049 | 779.335 | 1015.767 |
| linux-6.12 | sorted | Kujo fd | 1068.134 | 171.231 | 695.963 | 895.596 | 1751.522 |
| linux-6.12 | sorted | Paired kujo find | 942.602 | 171.298 | 653.326 | 772.545 | 1239.788 |
| linux-6.12 | sorted | Paired Kujo fd | 991.205 | 170.834 | 734.687 | 820.478 | 1097.602 |
| linux-6.12 | sorted | Blood bfd | 968.167 | 178.163 | 691.621 | 786.819 | 1360.415 |
| linux-6.12 | traversal-only | kujo find | 843.515 | 143.501 | 669.159 | 700.014 | 1361.609 |
| linux-6.12 | traversal-only | Kujo fd | 997.241 | 143.692 | 724.981 | 854.571 | 1145.155 |
| linux-6.12 | traversal-only | Paired kujo find | 917.037 | 144.037 | 688.615 | 772.949 | 976.612 |
| linux-6.12 | traversal-only | Paired Kujo fd | 903.951 | 143.994 | 686.403 | 761.084 | 1592.115 |
| linux-6.12 | traversal-only | Blood bfd | 874.134 | 149.776 | 708.942 | 724.640 | 828.530 |
| linux-6.12 | first | kujo find | 6.001 | 1.845 | 3.942 | 4.145 | 22.524 |
| linux-6.12 | first | Kujo fd | 4.676 | 1.658 | 2.905 | 3.005 | 3.130 |
| linux-6.12 | first | Paired kujo find | 5.744 | 1.885 | 3.795 | 3.901 | 4.521 |
| linux-6.12 | first | Paired Kujo fd | 5.028 | 1.668 | 3.195 | 3.365 | 3.508 |
| linux-6.12 | first | Blood bfd | 6.908 | 2.097 | 4.724 | 4.741 | 15.864 |
| linux-6.12 | startup | kujo find | 4.369 | 1.524 | 2.700 | 2.856 | 3.139 |
| linux-6.12 | startup | Kujo fd | 3.951 | 1.495 | 2.358 | 2.491 | 2.823 |
| linux-6.12 | startup | Paired kujo find | 4.418 | 1.603 | 2.724 | 2.766 | 2.919 |
| linux-6.12 | startup | Paired Kujo fd | 4.270 | 1.517 | 2.653 | 2.687 | 2.862 |
| linux-6.12 | startup | Blood bfd | 6.131 | 1.977 | 4.138 | 4.185 | 5.206 |
| kubernetes-v1.32.0 | default | kujo find | 869.690 | 125.826 | 639.012 | 735.578 | 789.356 |
| kubernetes-v1.32.0 | default | Kujo fd | 882.276 | 125.133 | 594.919 | 757.129 | 936.785 |
| kubernetes-v1.32.0 | default | Paired kujo find | 789.943 | 127.149 | 640.491 | 663.138 | 867.366 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 806.821 | 127.213 | 609.789 | 679.893 | 835.339 |
| kubernetes-v1.32.0 | default | Blood bfd | 786.082 | 122.242 | 627.328 | 663.840 | 931.245 |
| kubernetes-v1.32.0 | all | kujo find | 780.688 | 107.536 | 647.956 | 673.152 | 706.773 |
| kubernetes-v1.32.0 | all | Kujo fd | 753.543 | 107.066 | 610.437 | 646.477 | 673.463 |
| kubernetes-v1.32.0 | all | Paired kujo find | 821.424 | 108.407 | 630.503 | 713.017 | 1287.314 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 758.237 | 107.242 | 598.609 | 651.566 | 673.888 |
| kubernetes-v1.32.0 | all | Blood bfd | 934.380 | 109.814 | 621.508 | 824.596 | 981.349 |
| kubernetes-v1.32.0 | extension | kujo find | 833.205 | 106.406 | 616.944 | 726.799 | 839.520 |
| kubernetes-v1.32.0 | extension | Kujo fd | 792.321 | 106.064 | 611.630 | 685.383 | 704.456 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 779.888 | 106.160 | 632.574 | 674.447 | 1573.311 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 820.300 | 105.472 | 592.248 | 714.852 | 1282.192 |
| kubernetes-v1.32.0 | extension | Blood bfd | 768.801 | 107.331 | 604.017 | 661.470 | 784.887 |
| kubernetes-v1.32.0 | regex | kujo find | 1068.040 | 105.641 | 951.346 | 962.406 | 1504.975 |
| kubernetes-v1.32.0 | regex | Kujo fd | 738.676 | 105.411 | 623.476 | 634.301 | 1709.623 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 1035.032 | 105.914 | 793.938 | 929.118 | 1013.079 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 959.570 | 106.660 | 616.711 | 853.061 | 975.691 |
| kubernetes-v1.32.0 | regex | Blood bfd | 813.033 | 109.675 | 625.066 | 703.423 | 938.312 |
| kubernetes-v1.32.0 | metadata | kujo find | 917.190 | 230.998 | 642.935 | 685.765 | 1928.664 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 871.366 | 229.724 | 631.552 | 641.438 | 1268.481 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 855.364 | 230.613 | 611.689 | 623.282 | 656.997 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 875.632 | 229.896 | 606.814 | 645.736 | 844.476 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 873.114 | 235.848 | 595.042 | 637.266 | 723.230 |
| kubernetes-v1.32.0 | sorted | kujo find | 788.045 | 118.966 | 599.489 | 668.003 | 738.734 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 873.766 | 119.301 | 598.738 | 754.375 | 846.014 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 857.604 | 119.229 | 610.571 | 738.375 | 879.819 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 755.308 | 118.553 | 625.911 | 636.459 | 683.806 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 809.800 | 121.281 | 591.143 | 688.734 | 808.867 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 849.329 | 106.129 | 612.012 | 743.965 | 918.618 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 793.030 | 104.978 | 582.045 | 688.052 | 879.979 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 792.885 | 105.936 | 648.054 | 686.949 | 710.816 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 769.103 | 105.366 | 621.925 | 661.744 | 1091.772 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 817.986 | 108.724 | 617.988 | 708.346 | 826.154 |
| kubernetes-v1.32.0 | first | kujo find | 6.200 | 1.924 | 4.080 | 4.205 | 53.076 |
| kubernetes-v1.32.0 | first | Kujo fd | 4.814 | 1.735 | 2.941 | 2.991 | 3.160 |
| kubernetes-v1.32.0 | first | Paired kujo find | 5.903 | 1.969 | 3.916 | 3.963 | 4.177 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.150 | 1.831 | 3.306 | 3.405 | 3.727 |
| kubernetes-v1.32.0 | first | Blood bfd | 7.113 | 2.140 | 4.808 | 4.880 | 5.598 |
| kubernetes-v1.32.0 | startup | kujo find | 4.523 | 1.628 | 2.846 | 2.874 | 2.940 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.187 | 1.577 | 2.432 | 2.629 | 2.836 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 4.471 | 1.659 | 2.745 | 2.802 | 2.948 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 4.446 | 1.601 | 2.705 | 2.798 | 2.964 |
| kubernetes-v1.32.0 | startup | Blood bfd | 6.291 | 1.941 | 4.106 | 4.353 | 4.622 |
| generated-wide-16384 | default | kujo find | 604.164 | 93.696 | 100.348 | 510.495 | 624.337 |
| generated-wide-16384 | default | Kujo fd | 800.476 | 94.488 | 478.848 | 703.540 | 883.353 |
| generated-wide-16384 | default | Paired kujo find | 721.807 | 94.140 | 530.563 | 628.357 | 3324.147 |
| generated-wide-16384 | default | Paired Kujo fd | 856.109 | 94.362 | 493.064 | 758.830 | 888.548 |
| generated-wide-16384 | default | Blood bfd | 645.366 | 97.401 | 490.311 | 547.643 | 1470.085 |
| generated-wide-16384 | all | kujo find | 657.358 | 93.622 | 513.710 | 562.676 | 794.083 |
| generated-wide-16384 | all | Kujo fd | 678.201 | 93.341 | 514.566 | 584.860 | 623.269 |
| generated-wide-16384 | all | Paired kujo find | 748.245 | 93.043 | 508.582 | 655.600 | 1062.629 |
| generated-wide-16384 | all | Paired Kujo fd | 627.813 | 93.914 | 516.307 | 533.899 | 1466.906 |
| generated-wide-16384 | all | Blood bfd | 676.086 | 95.844 | 526.847 | 580.242 | 749.937 |
| generated-wide-16384 | extension | kujo find | 668.344 | 93.765 | 513.516 | 574.579 | 1149.998 |
| generated-wide-16384 | extension | Kujo fd | 654.837 | 93.033 | 544.590 | 562.268 | 973.273 |
| generated-wide-16384 | extension | Paired kujo find | 657.704 | 93.621 | 502.867 | 564.083 | 1540.483 |
| generated-wide-16384 | extension | Paired Kujo fd | 728.897 | 93.464 | 578.200 | 635.433 | 933.736 |
| generated-wide-16384 | extension | Blood bfd | 672.233 | 96.494 | 508.591 | 576.211 | 608.069 |
| generated-wide-16384 | traversal-only | kujo find | 681.878 | 91.933 | 485.584 | 589.326 | 709.662 |
| generated-wide-16384 | traversal-only | Kujo fd | 723.541 | 92.535 | 508.132 | 627.939 | 1332.812 |
| generated-wide-16384 | traversal-only | Paired kujo find | 699.237 | 92.926 | 480.434 | 606.311 | 1120.657 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 813.017 | 92.027 | 492.039 | 721.102 | 1595.064 |
| generated-wide-16384 | traversal-only | Blood bfd | 813.752 | 96.387 | 493.366 | 716.464 | 1250.470 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.880 | 0.917 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.423 | 0.856 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.404 | 0.801 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.748 | 0.930 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.622 | 0.824 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.585 | 0.360 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.522 | 0.319 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.524 | 0.321 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.553 | 0.332 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.555 | 0.312 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.171 | 1.324 | 2.538 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.615 | 1.417 | 2.543 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.202 | 1.368 | 2.384 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.404 | 1.386 | 2.791 |
| source | bfd | cold | 8 | 7 | 30 | 3.572 | 1.682 | 8.115 |
| source | kujo | warm | 8 | 7 | 30 | 1.125 | 0.600 | 3.087 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.143 | 0.593 | 3.683 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.170 | 0.557 | 3.160 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.196 | 0.609 | 3.067 |
| source | bfd | warm | 8 | 7 | 30 | 1.214 | 0.656 | 3.333 |
| wide | kujo | cold | 1 | 0 | 8210 | 948.926 | 115.739 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 895.713 | 118.306 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 1218.720 | 115.962 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 793.174 | 113.072 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 728.568 | 111.479 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 140.294 | 69.717 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 142.007 | 70.822 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 133.412 | 66.111 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 141.702 | 70.164 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 136.800 | 68.147 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 919.119 | 205.747 | 4.611 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1029.139 | 231.809 | 4.398 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 942.204 | 202.216 | 4.698 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 905.585 | 212.400 | 3.137 |
| wide | bfd | cold | 8 | 7 | 8198 | 834.155 | 209.850 | 6.644 |
| wide | kujo | warm | 8 | 7 | 8210 | 394.080 | 197.462 | 4.606 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 393.174 | 193.390 | 3.303 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 396.179 | 197.180 | 3.884 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 399.117 | 195.454 | 3.826 |
| wide | bfd | warm | 8 | 7 | 8198 | 394.893 | 196.704 | 6.280 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.514 | 2.496 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.676 | 2.504 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.800 | 2.505 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 9.729 | 2.564 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.478 | 2.292 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.524 | 0.598 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.536 | 0.613 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.608 | 0.648 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.534 | 0.609 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.552 | 0.567 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.273 | 2.945 | 2.704 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.371 | 2.930 | 2.890 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.215 | 2.760 | 3.068 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.502 | 6.985 | 2.349 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.477 | 2.907 | 4.000 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.201 | 0.912 | 2.944 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.243 | 1.039 | 2.720 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.263 | 1.000 | 2.935 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.238 | 0.945 | 3.065 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.086 | 0.903 | 4.316 |
| generated-default | kujo | cold | 1 | 0 | 314 | 34.577 | 20.552 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 28.063 | 19.089 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 40.019 | 19.888 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 25.347 | 17.315 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 26.071 | 18.096 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 7.532 | 3.607 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 6.943 | 3.269 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 7.262 | 3.399 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 6.677 | 3.078 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 6.791 | 2.983 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 58.556 | 33.785 | 121.940 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 52.783 | 39.041 | 97.003 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 68.726 | 43.727 | 81.323 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 83.815 | 37.723 | 309.852 |
| generated-default | bfd | cold | 8 | 7 | 314 | 58.729 | 34.194 | 105.722 |
| generated-default | kujo | warm | 8 | 7 | 314 | 12.933 | 6.411 | 58.753 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.309 | 6.415 | 58.536 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.513 | 6.412 | 55.172 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 13.408 | 6.444 | 59.407 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.088 | 6.028 | 55.248 |
