Of 24 previous losses, 21 now win. 3 still lose and 26 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.107455 | -0.017485 | 1.139000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.082736 | 0.000733 | 0.828000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | sorted | Kujo fd | 8 | -0.483981 | 0.479589 | 1.538852 | 26.883000 | -12 | -8 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | -0.695922 | -0.079799 | 6.211000 | -5 | 0 | -1456 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -0.821591 | -0.147886 | 5.881000 | -12 | 0 | -1832 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | -0.548318 | -0.861595 | 4.384000 | 0 | -1 | -976 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | -0.684737 | 0.000462 | 8.258000 | 0 | 0 | -1336 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -0.970176 | 0.982923 | -2.626170 | 11.881000 | -5 | 0 | -968 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -1.774392 | 0.455299 | 2.211714 | 24.731000 | -6 | 0 | -1480 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -14.820461 | 1.866140 | 1.163045 | 34.555000 | -6 | 0 | -1480 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -1.484174 | 1.104048 | 33.915000 | -13 | 0 | -1856 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -4.415541 | 0.694399 | 22.407000 | -14 | 0 | -1872 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | -0.437131 | 0.143031 | 34.690000 | 51 | 0 | -1352 |
| Synthetic cold | generated-30000 | all | Kujo fd | 8 | -1.162686 | 2.798891 | 4.000878 | 34.204000 | 43 | -9 | -1808 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | 0.213769 | -0.546516 | 32.476000 | 55 | -7 | -1352 |
| Million entries warm | generated-1000000 | default | kujo find | 1 | -7.284913 | 13.781518 | 25.804753 | 72.778000 | 3 | 1 | 0 |
| Million entries warm | generated-1000000 | default | Kujo fd | 1 | -6.965980 | 19.323467 | -2.968555 | 71.360000 | 1 | 2 | 0 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | -28.390692 | 0.789879 | 525.048000 | -74 | -65 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | -28.486179 | 0.917908 | 522.522000 | -103 | -74 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | -3.247450 | 4.127853 | 4.834435 | 43.951000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.080669 | -0.018668 | 0.697000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -29.778516 | 7.425822 | -2.670887 | 141.825000 | -12 | 0 | -1568 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | 0.998699 | -14.727764 | 146.641000 | -5 | 0 | -1480 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -15.614981 | -0.757968 | 130.068000 | -13 | 0 | -1872 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -24.363628 | 3.072685 | 15.770037 | 138.098000 | -5 | -1 | -1488 |
| Production cold | linux-6.12 | default | kujo find | 8 | -3.678930 | 23.133486 | 13.180390 | 206.150000 | -62 | -13 | -1592 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | -4.674172 | 0.599415 | 5.123291 | 206.345000 | -71 | -21 | -2080 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -1.281464 | 1.735609 | -4.064817 | 224.834000 | -46 | 0 | -1352 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -4.142767 | 1.924650 | -0.057475 | 221.867000 | -56 | -9 | -1808 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -1.716727 | 7.443743 | -7.568277 | 186.761000 | -33 | -12 | -1368 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | -3.385695 | 11.957117 | 100.710000 | -6 | 0 | -1480 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | -1.647062 | -9.089789 | 98.580000 | -13 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -0.463645 | 2.304984 | 0.332442 | 107.963000 | -13 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | -17.174376 | -8.232981 | 114.215000 | -6 | 0 | -1480 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | -9.577452 | -30.732427 | 118.104000 | -11 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -27.590557 | 9.284306 | 25.138907 | 98.500000 | -7 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | -8.401712 | -3.372751 | 168.087000 | -32 | -10 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -11.029833 | -6.061607 | 169.855000 | -39 | -10 | 576 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -0.747677 | 26.301254 | 6.315988 | 144.402000 | -11 | 5 | -1352 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -0.405649 | 36.691115 | 12.385256 | 143.695000 | -21 | 4 | -1808 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -0.887705 | 17.663973 | 141.729000 | -47 | -4 | -1824 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -5.376564 | 13.244490 | 18.403514 | 265.944000 | -20 | -9 | -1072 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -5.631414 | 15.672549 | -3.591372 | 265.455000 | -34 | -36 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -1.801721 | 5.629704 | 12.249850 | 155.371000 | -12 | 3 | -1352 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | 0.776922 | 13.349643 | 155.146000 | -30 | 20 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -2.868808 | 8.444435 | -3.447149 | 141.846000 | -27 | -11 | -1824 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -7.231664 | 6.546561 | 82.330000 | -18 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -2.628010 | 1.987075 | -6.541163 | 80.776000 | -5 | 0 | -1456 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.967445 | 7.082512 | 9.299973 | 80.134000 | -13 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -6.716864 | 2.086117 | 3.474878 | 120.252000 | -40 | -6 | -1824 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 12.278 | 3.162 | 8.801 | 9.116 | 9.610 |
| kujo-source | default | Kujo fd | 10.413 | 2.566 | 7.574 | 7.865 | 7.961 |
| kujo-source | default | Paired kujo find | 12.087 | 3.055 | 8.973 | 9.032 | 9.369 |
| kujo-source | default | Paired Kujo fd | 10.643 | 2.809 | 7.834 | 7.959 | 12.507 |
| kujo-source | default | Blood bfd | 12.561 | 3.157 | 9.357 | 9.382 | 9.404 |
| kujo-source | all | kujo find | 8.567 | 2.268 | 6.222 | 6.303 | 6.336 |
| kujo-source | all | Kujo fd | 7.543 | 1.948 | 5.010 | 5.477 | 5.603 |
| kujo-source | all | Paired kujo find | 8.095 | 2.059 | 6.035 | 6.043 | 6.270 |
| kujo-source | all | Paired Kujo fd | 7.627 | 2.006 | 5.417 | 5.516 | 5.660 |
| kujo-source | all | Blood bfd | 9.965 | 2.595 | 7.217 | 7.351 | 7.440 |
| kujo-source | extension | kujo find | 8.542 | 2.109 | 6.216 | 6.437 | 6.484 |
| kujo-source | extension | Kujo fd | 7.726 | 1.914 | 5.437 | 5.812 | 8.538 |
| kujo-source | extension | Paired kujo find | 8.877 | 2.119 | 6.603 | 6.682 | 6.828 |
| kujo-source | extension | Paired Kujo fd | 7.420 | 1.970 | 5.437 | 5.441 | 5.743 |
| kujo-source | extension | Blood bfd | 9.818 | 2.472 | 7.192 | 7.386 | 8.096 |
| kujo-source | regex | kujo find | 8.685 | 1.987 | 6.221 | 6.698 | 6.943 |
| kujo-source | regex | Kujo fd | 7.154 | 1.855 | 5.232 | 5.299 | 5.470 |
| kujo-source | regex | Paired kujo find | 8.509 | 1.965 | 6.256 | 6.563 | 6.674 |
| kujo-source | regex | Paired Kujo fd | 7.119 | 1.771 | 5.219 | 5.287 | 5.876 |
| kujo-source | regex | Blood bfd | 9.950 | 2.379 | 7.491 | 7.594 | 7.769 |
| kujo-source | metadata | kujo find | 9.342 | 2.690 | 6.327 | 6.588 | 6.697 |
| kujo-source | metadata | Kujo fd | 8.155 | 2.479 | 5.581 | 5.676 | 5.826 |
| kujo-source | metadata | Paired kujo find | 9.054 | 2.535 | 6.330 | 6.519 | 10.590 |
| kujo-source | metadata | Paired Kujo fd | 7.965 | 2.385 | 5.454 | 5.575 | 5.975 |
| kujo-source | metadata | Blood bfd | 9.878 | 2.776 | 7.017 | 7.019 | 7.119 |
| kujo-source | sorted | kujo find | 14.825 | 6.211 | 8.535 | 8.614 | 9.095 |
| kujo-source | sorted | Kujo fd | 14.700 | 5.881 | 8.660 | 8.819 | 8.885 |
| kujo-source | sorted | Paired kujo find | 14.905 | 6.161 | 8.443 | 8.744 | 9.392 |
| kujo-source | sorted | Paired Kujo fd | 14.848 | 5.986 | 8.817 | 8.862 | 9.534 |
| kujo-source | sorted | Blood bfd | 15.521 | 6.611 | 8.612 | 8.823 | 8.910 |
| kujo-source | traversal-only | kujo find | 8.486 | 2.103 | 6.379 | 6.497 | 6.619 |
| kujo-source | traversal-only | Kujo fd | 7.215 | 1.942 | 5.228 | 5.384 | 5.407 |
| kujo-source | traversal-only | Paired kujo find | 8.390 | 2.060 | 6.249 | 6.255 | 6.389 |
| kujo-source | traversal-only | Paired Kujo fd | 7.434 | 1.925 | 5.428 | 5.463 | 5.509 |
| kujo-source | traversal-only | Blood bfd | 10.034 | 2.615 | 7.278 | 7.433 | 7.452 |
| kujo-source | first | kujo find | 6.462 | 1.761 | 4.575 | 4.759 | 4.830 |
| kujo-source | first | Kujo fd | 5.536 | 1.596 | 3.601 | 4.017 | 4.044 |
| kujo-source | first | Paired kujo find | 6.823 | 1.935 | 4.811 | 4.841 | 5.186 |
| kujo-source | first | Paired Kujo fd | 5.608 | 1.746 | 3.862 | 3.984 | 4.256 |
| kujo-source | first | Blood bfd | 8.047 | 2.100 | 5.774 | 5.947 | 6.164 |
| kujo-source | startup | kujo find | 5.288 | 1.645 | 3.496 | 3.586 | 3.646 |
| kujo-source | startup | Kujo fd | 5.100 | 1.609 | 3.415 | 3.446 | 4.351 |
| kujo-source | startup | Paired kujo find | 5.322 | 1.654 | 3.645 | 3.668 | 3.774 |
| kujo-source | startup | Paired Kujo fd | 4.674 | 1.513 | 3.161 | 3.179 | 3.259 |
| kujo-source | startup | Blood bfd | 7.401 | 2.076 | 5.119 | 5.322 | 5.325 |
| generated-30000 | default | kujo find | 47.556 | 11.881 | 35.675 | 36.267 | 37.623 |
| generated-30000 | default | Kujo fd | 45.379 | 10.664 | 33.409 | 34.554 | 34.899 |
| generated-30000 | default | Paired kujo find | 50.182 | 11.346 | 36.761 | 38.543 | 38.836 |
| generated-30000 | default | Paired Kujo fd | 47.657 | 11.777 | 32.309 | 35.880 | 37.555 |
| generated-30000 | default | Blood bfd | 46.573 | 11.528 | 34.866 | 35.045 | 36.330 |
| generated-30000 | all | kujo find | 95.493 | 24.731 | 67.477 | 70.310 | 73.500 |
| generated-30000 | all | Kujo fd | 92.495 | 23.225 | 68.356 | 69.270 | 69.548 |
| generated-30000 | all | Paired kujo find | 93.281 | 23.078 | 66.889 | 71.031 | 72.994 |
| generated-30000 | all | Paired Kujo fd | 90.955 | 23.232 | 67.723 | 68.234 | 72.345 |
| generated-30000 | all | Blood bfd | 95.037 | 24.904 | 69.107 | 71.181 | 71.913 |
| generated-30000 | extension | kujo find | 89.671 | 21.022 | 68.529 | 68.688 | 71.277 |
| generated-30000 | extension | Kujo fd | 89.999 | 21.471 | 67.675 | 68.347 | 71.289 |
| generated-30000 | extension | Paired kujo find | 89.453 | 21.619 | 66.902 | 67.448 | 71.756 |
| generated-30000 | extension | Paired Kujo fd | 87.872 | 21.667 | 65.975 | 66.205 | 69.554 |
| generated-30000 | extension | Blood bfd | 96.906 | 23.020 | 69.959 | 73.904 | 74.050 |
| generated-30000 | regex | kujo find | 91.458 | 21.496 | 69.170 | 69.382 | 70.527 |
| generated-30000 | regex | Kujo fd | 90.311 | 21.484 | 67.439 | 68.522 | 69.076 |
| generated-30000 | regex | Paired kujo find | 90.679 | 21.952 | 67.195 | 69.268 | 69.371 |
| generated-30000 | regex | Paired Kujo fd | 86.994 | 21.435 | 64.537 | 65.399 | 73.491 |
| generated-30000 | regex | Blood bfd | 92.911 | 24.571 | 66.848 | 67.941 | 72.603 |
| generated-30000 | metadata | kujo find | 190.204 | 118.296 | 70.852 | 71.908 | 73.922 |
| generated-30000 | metadata | Kujo fd | 190.837 | 118.740 | 68.099 | 70.486 | 72.097 |
| generated-30000 | metadata | Paired kujo find | 191.545 | 118.999 | 71.663 | 72.605 | 73.771 |
| generated-30000 | metadata | Paired Kujo fd | 191.823 | 118.809 | 70.566 | 73.014 | 75.166 |
| generated-30000 | metadata | Blood bfd | 196.119 | 125.848 | 68.182 | 70.271 | 73.193 |
| generated-30000 | sorted | kujo find | 105.476 | 34.555 | 65.977 | 69.307 | 73.420 |
| generated-30000 | sorted | Kujo fd | 102.126 | 33.915 | 67.574 | 68.385 | 68.844 |
| generated-30000 | sorted | Paired kujo find | 104.313 | 35.059 | 65.853 | 69.254 | 69.482 |
| generated-30000 | sorted | Paired Kujo fd | 101.022 | 34.461 | 66.216 | 67.571 | 70.856 |
| generated-30000 | sorted | Blood bfd | 103.610 | 36.030 | 67.437 | 67.585 | 69.907 |
| generated-30000 | traversal-only | kujo find | 88.391 | 21.078 | 66.595 | 67.273 | 69.355 |
| generated-30000 | traversal-only | Kujo fd | 89.969 | 22.407 | 67.562 | 67.631 | 68.391 |
| generated-30000 | traversal-only | Paired kujo find | 89.788 | 20.925 | 68.595 | 68.907 | 69.131 |
| generated-30000 | traversal-only | Paired Kujo fd | 89.274 | 20.485 | 66.774 | 68.618 | 68.950 |
| generated-30000 | traversal-only | Blood bfd | 94.384 | 22.908 | 70.650 | 71.476 | 71.983 |
| generated-30000 | first | kujo find | 6.249 | 1.691 | 4.522 | 4.558 | 4.628 |
| generated-30000 | first | Kujo fd | 5.280 | 1.513 | 3.644 | 3.659 | 3.819 |
| generated-30000 | first | Paired kujo find | 6.194 | 1.705 | 4.489 | 4.507 | 4.948 |
| generated-30000 | first | Paired Kujo fd | 5.461 | 1.504 | 3.673 | 3.957 | 4.134 |
| generated-30000 | first | Blood bfd | 7.885 | 2.013 | 5.833 | 5.872 | 6.114 |
| generated-30000 | startup | kujo find | 4.748 | 1.410 | 3.269 | 3.338 | 3.553 |
| generated-30000 | startup | Kujo fd | 4.526 | 1.383 | 2.996 | 3.143 | 3.169 |
| generated-30000 | startup | Paired kujo find | 4.867 | 1.481 | 3.350 | 3.386 | 3.680 |
| generated-30000 | startup | Paired Kujo fd | 4.377 | 1.354 | 2.965 | 2.995 | 3.184 |
| generated-30000 | startup | Blood bfd | 6.792 | 1.784 | 4.942 | 5.077 | 5.092 |
| linux-6.12 | default | kujo find | 791.704 | 141.825 | 632.771 | 652.067 | 657.402 |
| linux-6.12 | default | Kujo fd | 780.570 | 140.474 | 624.572 | 640.096 | 653.987 |
| linux-6.12 | default | Paired kujo find | 794.375 | 138.778 | 644.840 | 653.798 | 662.746 |
| linux-6.12 | default | Paired Kujo fd | 814.144 | 157.692 | 643.195 | 652.854 | 665.090 |
| linux-6.12 | default | Blood bfd | 784.279 | 145.571 | 616.006 | 637.251 | 658.061 |
| linux-6.12 | all | kujo find | 808.819 | 146.641 | 657.008 | 664.200 | 729.743 |
| linux-6.12 | all | Kujo fd | 795.373 | 137.991 | 647.712 | 660.613 | 716.166 |
| linux-6.12 | all | Paired kujo find | 823.547 | 136.160 | 653.505 | 685.275 | 756.611 |
| linux-6.12 | all | Paired Kujo fd | 809.618 | 135.738 | 642.249 | 676.731 | 730.201 |
| linux-6.12 | all | Blood bfd | 807.821 | 143.140 | 653.252 | 658.303 | 665.427 |
| linux-6.12 | extension | kujo find | 825.156 | 130.355 | 637.150 | 695.179 | 713.828 |
| linux-6.12 | extension | Kujo fd | 814.046 | 129.898 | 658.299 | 679.792 | 705.810 |
| linux-6.12 | extension | Paired kujo find | 823.653 | 129.351 | 684.007 | 692.627 | 699.590 |
| linux-6.12 | extension | Paired Kujo fd | 831.817 | 127.488 | 640.370 | 705.645 | 730.802 |
| linux-6.12 | extension | Blood bfd | 834.661 | 135.907 | 676.528 | 699.032 | 706.069 |
| linux-6.12 | regex | kujo find | 774.680 | 129.483 | 623.790 | 644.629 | 647.190 |
| linux-6.12 | regex | Kujo fd | 773.296 | 130.068 | 632.616 | 644.014 | 648.188 |
| linux-6.12 | regex | Paired kujo find | 767.673 | 130.986 | 626.343 | 637.995 | 659.806 |
| linux-6.12 | regex | Paired Kujo fd | 774.054 | 130.873 | 624.699 | 641.352 | 658.371 |
| linux-6.12 | regex | Blood bfd | 788.911 | 144.588 | 632.618 | 648.193 | 660.485 |
| linux-6.12 | metadata | kujo find | 1049.206 | 384.917 | 650.906 | 666.747 | 679.313 |
| linux-6.12 | metadata | Kujo fd | 1037.655 | 381.956 | 644.890 | 647.665 | 664.036 |
| linux-6.12 | metadata | Paired kujo find | 1039.775 | 386.094 | 639.307 | 661.624 | 681.390 |
| linux-6.12 | metadata | Paired Kujo fd | 1035.980 | 381.881 | 641.973 | 657.735 | 672.265 |
| linux-6.12 | metadata | Blood bfd | 1062.578 | 405.848 | 630.955 | 656.730 | 672.187 |
| linux-6.12 | sorted | kujo find | 813.814 | 160.724 | 629.906 | 654.682 | 660.525 |
| linux-6.12 | sorted | Kujo fd | 800.147 | 159.553 | 628.806 | 642.793 | 662.987 |
| linux-6.12 | sorted | Paired kujo find | 812.439 | 166.308 | 637.136 | 650.629 | 664.193 |
| linux-6.12 | sorted | Paired Kujo fd | 812.373 | 166.169 | 623.229 | 645.845 | 654.730 |
| linux-6.12 | sorted | Blood bfd | 821.554 | 169.759 | 636.526 | 645.920 | 652.382 |
| linux-6.12 | traversal-only | kujo find | 791.715 | 138.098 | 644.833 | 656.746 | 659.501 |
| linux-6.12 | traversal-only | Kujo fd | 776.564 | 130.122 | 639.123 | 645.818 | 659.578 |
| linux-6.12 | traversal-only | Paired kujo find | 775.945 | 131.309 | 623.762 | 647.203 | 651.400 |
| linux-6.12 | traversal-only | Paired Kujo fd | 772.142 | 135.312 | 630.866 | 639.283 | 651.378 |
| linux-6.12 | traversal-only | Blood bfd | 788.642 | 138.604 | 637.382 | 650.038 | 656.990 |
| linux-6.12 | first | kujo find | 6.492 | 1.734 | 4.730 | 4.780 | 5.568 |
| linux-6.12 | first | Kujo fd | 5.691 | 1.588 | 3.633 | 3.954 | 4.231 |
| linux-6.12 | first | Paired kujo find | 6.542 | 1.741 | 4.737 | 4.906 | 5.252 |
| linux-6.12 | first | Paired Kujo fd | 5.533 | 1.577 | 3.830 | 3.939 | 4.036 |
| linux-6.12 | first | Blood bfd | 8.271 | 2.082 | 6.033 | 6.187 | 6.912 |
| linux-6.12 | startup | kujo find | 5.253 | 1.624 | 3.454 | 3.660 | 3.726 |
| linux-6.12 | startup | Kujo fd | 4.829 | 1.563 | 3.042 | 3.230 | 3.585 |
| linux-6.12 | startup | Paired kujo find | 5.125 | 1.545 | 3.475 | 3.586 | 3.693 |
| linux-6.12 | startup | Paired Kujo fd | 4.718 | 1.502 | 3.017 | 3.270 | 3.870 |
| linux-6.12 | startup | Blood bfd | 7.528 | 1.995 | 5.371 | 5.407 | 5.615 |
| kubernetes-v1.32.0 | default | kujo find | 692.778 | 111.298 | 568.009 | 579.892 | 585.974 |
| kubernetes-v1.32.0 | default | Kujo fd | 689.314 | 110.950 | 560.859 | 573.956 | 583.667 |
| kubernetes-v1.32.0 | default | Paired kujo find | 689.598 | 108.821 | 555.787 | 581.174 | 587.695 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 690.549 | 112.113 | 563.497 | 575.916 | 587.221 |
| kubernetes-v1.32.0 | default | Blood bfd | 696.569 | 118.925 | 568.964 | 579.421 | 585.317 |
| kubernetes-v1.32.0 | all | kujo find | 674.197 | 100.710 | 566.533 | 576.492 | 582.201 |
| kubernetes-v1.32.0 | all | Kujo fd | 675.935 | 98.580 | 558.342 | 573.646 | 581.110 |
| kubernetes-v1.32.0 | all | Paired kujo find | 662.239 | 100.111 | 553.297 | 562.128 | 578.767 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 685.025 | 109.653 | 541.005 | 574.373 | 580.499 |
| kubernetes-v1.32.0 | all | Blood bfd | 677.582 | 106.786 | 568.284 | 570.796 | 580.749 |
| kubernetes-v1.32.0 | extension | kujo find | 661.855 | 103.307 | 555.693 | 558.125 | 576.010 |
| kubernetes-v1.32.0 | extension | Kujo fd | 673.830 | 107.963 | 558.269 | 563.593 | 582.090 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 667.655 | 99.817 | 565.215 | 571.702 | 580.495 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 673.497 | 96.597 | 549.654 | 577.739 | 582.586 |
| kubernetes-v1.32.0 | extension | Blood bfd | 671.525 | 102.982 | 562.887 | 570.448 | 584.086 |
| kubernetes-v1.32.0 | regex | kujo find | 673.768 | 102.200 | 566.955 | 571.568 | 585.814 |
| kubernetes-v1.32.0 | regex | Kujo fd | 668.154 | 97.452 | 560.950 | 570.702 | 576.290 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 657.322 | 100.589 | 550.000 | 554.622 | 585.884 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 671.551 | 100.991 | 548.031 | 559.403 | 573.637 |
| kubernetes-v1.32.0 | regex | Blood bfd | 682.181 | 102.871 | 559.171 | 581.223 | 593.168 |
| kubernetes-v1.32.0 | metadata | kujo find | 736.466 | 170.089 | 548.382 | 562.807 | 573.128 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 727.090 | 171.590 | 543.946 | 555.500 | 578.397 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 751.869 | 177.330 | 566.267 | 578.491 | 584.302 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 746.986 | 172.265 | 550.486 | 579.781 | 583.290 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 760.088 | 175.465 | 569.479 | 581.972 | 586.831 |
| kubernetes-v1.32.0 | sorted | kujo find | 693.388 | 114.215 | 560.264 | 580.345 | 587.664 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 700.985 | 118.104 | 574.770 | 583.569 | 590.992 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 701.621 | 115.441 | 569.853 | 582.761 | 630.066 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 731.718 | 127.984 | 587.380 | 597.397 | 687.484 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 710.563 | 115.553 | 579.810 | 590.292 | 601.623 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 700.585 | 98.500 | 571.094 | 593.771 | 604.759 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 681.785 | 97.609 | 568.080 | 584.956 | 591.225 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 675.446 | 99.897 | 569.201 | 578.582 | 598.913 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 673.349 | 96.981 | 559.792 | 576.368 | 588.405 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 691.301 | 101.974 | 575.827 | 587.312 | 593.851 |
| kubernetes-v1.32.0 | first | kujo find | 6.844 | 1.864 | 4.714 | 4.980 | 5.436 |
| kubernetes-v1.32.0 | first | Kujo fd | 5.671 | 1.704 | 3.911 | 3.975 | 4.444 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.098 | 1.840 | 4.842 | 5.186 | 5.661 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.004 | 1.680 | 4.055 | 4.215 | 5.308 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.390 | 2.183 | 6.022 | 6.250 | 7.412 |
| kubernetes-v1.32.0 | startup | kujo find | 5.290 | 1.587 | 3.666 | 3.709 | 3.832 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.854 | 1.484 | 3.220 | 3.344 | 3.562 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.425 | 1.600 | 3.624 | 3.802 | 4.030 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 5.087 | 1.535 | 3.329 | 3.545 | 3.636 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.534 | 1.950 | 5.333 | 5.583 | 6.177 |
| generated-wide-16384 | default | kujo find | 521.798 | 84.196 | 436.334 | 440.659 | 492.986 |
| generated-wide-16384 | default | Kujo fd | 525.747 | 82.330 | 429.189 | 444.546 | 501.794 |
| generated-wide-16384 | default | Paired kujo find | 522.939 | 82.341 | 435.083 | 441.414 | 449.023 |
| generated-wide-16384 | default | Paired Kujo fd | 519.200 | 83.431 | 424.394 | 436.437 | 447.623 |
| generated-wide-16384 | default | Blood bfd | 532.978 | 87.909 | 420.335 | 445.686 | 451.766 |
| generated-wide-16384 | all | kujo find | 516.747 | 86.046 | 416.436 | 436.006 | 479.562 |
| generated-wide-16384 | all | Kujo fd | 527.765 | 83.456 | 419.064 | 439.912 | 451.992 |
| generated-wide-16384 | all | Paired kujo find | 521.595 | 83.655 | 428.055 | 437.342 | 446.221 |
| generated-wide-16384 | all | Paired Kujo fd | 520.217 | 83.771 | 421.324 | 435.509 | 453.827 |
| generated-wide-16384 | all | Blood bfd | 528.213 | 85.594 | 427.482 | 442.608 | 446.607 |
| generated-wide-16384 | extension | kujo find | 520.176 | 80.776 | 414.891 | 440.863 | 454.875 |
| generated-wide-16384 | extension | Kujo fd | 525.272 | 80.134 | 418.881 | 445.591 | 449.924 |
| generated-wide-16384 | extension | Paired kujo find | 526.718 | 82.684 | 427.276 | 445.329 | 452.814 |
| generated-wide-16384 | extension | Paired Kujo fd | 515.972 | 83.445 | 420.969 | 432.186 | 449.045 |
| generated-wide-16384 | extension | Blood bfd | 518.189 | 83.891 | 423.073 | 433.745 | 443.770 |
| generated-wide-16384 | traversal-only | kujo find | 518.475 | 81.027 | 425.305 | 437.448 | 443.558 |
| generated-wide-16384 | traversal-only | Kujo fd | 518.965 | 85.740 | 422.833 | 433.225 | 441.427 |
| generated-wide-16384 | traversal-only | Paired kujo find | 512.307 | 81.786 | 421.166 | 430.724 | 431.090 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 521.772 | 80.898 | 438.526 | 442.299 | 449.199 |
| generated-wide-16384 | traversal-only | Blood bfd | 523.437 | 83.178 | 423.467 | 441.892 | 446.106 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.545 | 0.767 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.319 | 0.638 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.361 | 0.637 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.960 | 0.864 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.332 | 0.612 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.889 | 0.546 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.617 | 0.378 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.602 | 0.371 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.652 | 0.407 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.635 | 0.373 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 2.773 | 0.970 | 4.402 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 2.859 | 0.869 | 2.507 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.023 | 1.058 | 5.445 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.260 | 0.928 | 3.125 |
| source | bfd | cold | 8 | 7 | 30 | 3.001 | 1.104 | 6.537 |
| source | kujo | warm | 8 | 7 | 30 | 1.041 | 0.607 | 3.938 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.211 | 0.720 | 3.308 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.356 | 0.771 | 3.781 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.238 | 0.582 | 2.975 |
| source | bfd | warm | 8 | 7 | 30 | 1.060 | 0.548 | 5.424 |
| wide | kujo | cold | 1 | 0 | 8210 | 671.232 | 122.162 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 662.748 | 124.431 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 658.367 | 118.240 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 671.082 | 125.180 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 650.168 | 118.076 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 164.592 | 81.273 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 164.319 | 80.886 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 160.393 | 79.313 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 157.210 | 77.863 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 160.178 | 79.264 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 825.944 | 171.402 | 4.576 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 785.124 | 179.148 | 3.824 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 779.061 | 177.921 | 4.230 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 890.815 | 180.846 | 3.573 |
| wide | bfd | cold | 8 | 7 | 8198 | 803.041 | 183.047 | 7.866 |
| wide | kujo | warm | 8 | 7 | 8210 | 337.971 | 169.528 | 3.231 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 340.837 | 170.967 | 3.748 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 341.310 | 170.430 | 3.878 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 345.654 | 171.217 | 4.622 |
| wide | bfd | warm | 8 | 7 | 8198 | 341.170 | 168.934 | 7.775 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.547 | 2.171 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.468 | 2.345 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.313 | 2.261 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.467 | 2.246 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.337 | 2.421 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.599 | 0.668 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.888 | 0.818 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.601 | 0.666 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.645 | 0.728 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.580 | 0.661 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.058 | 2.439 | 5.454 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.137 | 2.709 | 2.990 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.080 | 2.553 | 7.144 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.879 | 2.550 | 2.591 |
| source-default | bfd | cold | 8 | 7 | 30 | 2.943 | 2.568 | 5.454 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.357 | 0.900 | 4.526 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.208 | 1.087 | 3.056 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.219 | 1.236 | 4.302 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.414 | 0.979 | 3.013 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.142 | 1.064 | 4.297 |
| generated-default | kujo | cold | 1 | 0 | 314 | 28.212 | 21.735 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 25.567 | 20.310 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 24.980 | 19.433 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 27.018 | 20.530 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 26.690 | 21.339 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.040 | 4.287 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 7.913 | 3.835 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 7.201 | 3.481 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 7.330 | 3.579 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 7.337 | 3.375 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 33.974 | 26.284 | 114.745 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 34.368 | 26.706 | 101.559 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 33.703 | 26.677 | 105.436 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 32.636 | 25.877 | 106.393 |
| generated-default | bfd | cold | 8 | 7 | 314 | 33.991 | 27.207 | 117.129 |
| generated-default | kujo | warm | 8 | 7 | 314 | 12.356 | 5.957 | 76.265 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.223 | 6.058 | 73.443 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 12.505 | 5.906 | 75.703 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 13.111 | 5.983 | 75.497 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.273 | 5.740 | 58.161 |
