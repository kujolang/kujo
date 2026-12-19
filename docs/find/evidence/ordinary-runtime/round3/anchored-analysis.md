Of 29 previous losses, 25 now win. 4 still lose and 19 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.022000 | -0.110757 | 0.018168 | 3.363000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.042500 | -0.136846 | 0.038389 | 3.335000 | -1 | -1 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.379176 | 0.021151 | -0.005098 | 2.222000 | -2 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.015125 | -0.027503 | 0.007661 | 0.721000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.568648 | -1.014930 | 0.317498 | 6.009000 | -14 | 0 | -1840 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.056081 | 0.099269 | 0.554195 | 3.531000 | -7 | -1 | -848 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.009829 | -0.021974 | -0.030867 | 7.636000 | -7 | -2 | -1368 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.230798 | 0.834206 | 0.820270 | 7.337000 | -19 | -3 | -1784 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.360112 | -1.058015 | -0.567176 | 3.534000 | -1 | -4 | -872 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.226070 | -2.358375 | -0.276085 | 12.027000 | -4 | 0 | -984 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.079181 | -3.348857 | -0.335845 | 33.753000 | 59 | -1 | -864 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.863664 | -4.469526 | -1.271115 | 32.878000 | 48 | 11 | -888 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 5.251013 | -19.284278 | -1.136294 | 538.313000 | -75 | -79 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 5.039045 | -22.014953 | -0.177217 | 540.999000 | -61 | -56 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | 0.118708 | -5.059471 | -1.355061 | 56.899000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 1 | -0.037907 | 0.047489 | 0.044917 | 0.722000 | -1 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 9.923195 | -17.290056 | -4.368874 | 152.677000 | -19 | 1 | -2040 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.349713 | -24.290420 | 11.663807 | 146.117000 | -14 | 0 | -1848 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 25.168547 | -0.077598 | 25.643214 | 142.651000 | -5 | 0 | -960 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 8.396076 | -13.973623 | 15.014673 | 142.782000 | -7 | 0 | -1224 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.819544 | -49.392129 | 5.536932 | 142.681000 | -14 | 0 | -1608 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 10.332249 | -5.532542 | 10.573283 | 574.236000 | -10 | -1 | -1216 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 0.554505 | 2.892824 | 19.147115 | 169.320000 | -9 | -1 | -1496 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 11.576497 | -17.294047 | 1.502579 | 169.710000 | -15 | -1 | -1848 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 3.361906 | 3.065815 | 18.426140 | 142.235000 | -14 | 0 | -1352 |
| Production cold | linux-6.12 | default | kujo find | 8 | -5.649981 | 3.162705 | 2.597353 | 200.384000 | -48 | -3 | -1600 |
| Production cold | linux-6.12 | all | kujo find | 8 | -2.465735 | 0.541111 | 2.374469 | 191.183000 | -36 | -5 | -1376 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -0.717395 | 1.522504 | -1.950220 | 185.385000 | -42 | -15 | -856 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -2.987298 | 1.635666 | -0.261122 | 186.273000 | -47 | -10 | -1280 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -2.683213 | 4.768926 | 1.519040 | 216.726000 | -43 | -7 | -1376 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 5.095188 | -16.749198 | -10.387473 | 106.767000 | -7 | 1 | -1496 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -2.303712 | 6.483158 | 15.728296 | 107.495000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 19.261131 | 5.455905 | 11.055330 | 105.237000 | -3 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -14.311547 | 4.022062 | -10.808810 | 106.642000 | -6 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -5.201699 | 4.728092 | 3.177815 | 228.687000 | -4 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.247229 | -6.123258 | 19.020251 | 118.254000 | -11 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 3.574320 | -6.059818 | -14.965500 | 104.700000 | -6 | 0 | -1000 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.348473 | -1.216533 | -4.644981 | 157.418000 | -19 | -22 | 1344 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.356177 | -3.175773 | -7.173569 | 155.558000 | -33 | -14 | 584 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.049426 | -0.895972 | -0.778535 | 134.511000 | -25 | -4 | -1136 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -1.313923 | 6.215759 | 3.984245 | 294.646000 | -19 | -25 | -1096 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -2.561234 | 5.858351 | 4.356187 | 294.529000 | -35 | -32 | -1512 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -1.574676 | 5.267879 | 2.808603 | 149.219000 | -20 | -2 | -1376 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -7.035763 | 4.266152 | 16.791239 | 92.940000 | -7 | 0 | -1496 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -6.588821 | 0.410479 | -5.209592 | 92.894000 | -13 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -1.154610 | 5.721230 | -13.000062 | 91.536000 | -6 | 0 | -1000 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | -8.230780 | 3.903816 | -3.807499 | 117.853000 | -32 | -8 | -2064 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -6.092750 | 12.433466 | 3.365012 | 117.433000 | -28 | -6 | -1792 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 10.250 | 3.011 | 7.239 | 7.343 | 7.805 |
| kujo-source | default | Kujo fd | 9.278 | 2.645 | 6.570 | 6.612 | 6.670 |
| kujo-source | default | Paired kujo find | 10.530 | 2.888 | 7.642 | 7.694 | 8.335 |
| kujo-source | default | Paired Kujo fd | 9.165 | 2.776 | 6.389 | 6.416 | 6.730 |
| kujo-source | default | Blood bfd | 11.213 | 2.980 | 7.984 | 8.238 | 8.532 |
| kujo-source | all | kujo find | 7.458 | 2.185 | 5.092 | 5.273 | 5.337 |
| kujo-source | all | Kujo fd | 6.754 | 1.896 | 4.838 | 4.841 | 4.992 |
| kujo-source | all | Paired kujo find | 7.571 | 2.157 | 5.272 | 5.414 | 5.419 |
| kujo-source | all | Paired Kujo fd | 6.525 | 1.979 | 4.457 | 4.505 | 4.547 |
| kujo-source | all | Blood bfd | 8.988 | 2.435 | 6.157 | 6.535 | 6.553 |
| kujo-source | extension | kujo find | 7.977 | 2.177 | 5.705 | 5.713 | 5.800 |
| kujo-source | extension | Kujo fd | 6.899 | 2.091 | 4.781 | 4.812 | 5.020 |
| kujo-source | extension | Paired kujo find | 7.858 | 2.140 | 5.718 | 5.729 | 5.739 |
| kujo-source | extension | Paired Kujo fd | 7.124 | 2.094 | 4.839 | 5.030 | 5.166 |
| kujo-source | extension | Blood bfd | 8.700 | 2.430 | 6.201 | 6.244 | 6.377 |
| kujo-source | regex | kujo find | 7.570 | 2.109 | 5.288 | 5.426 | 5.517 |
| kujo-source | regex | Kujo fd | 6.601 | 1.976 | 4.566 | 4.606 | 4.625 |
| kujo-source | regex | Paired kujo find | 7.567 | 2.031 | 5.319 | 5.536 | 5.662 |
| kujo-source | regex | Paired Kujo fd | 6.732 | 1.987 | 4.686 | 4.745 | 4.936 |
| kujo-source | regex | Blood bfd | 9.124 | 2.532 | 6.431 | 6.598 | 6.786 |
| kujo-source | metadata | kujo find | 8.517 | 2.867 | 5.407 | 5.597 | 7.595 |
| kujo-source | metadata | Kujo fd | 7.450 | 2.824 | 4.626 | 4.635 | 4.853 |
| kujo-source | metadata | Paired kujo find | 8.595 | 2.885 | 5.372 | 5.408 | 5.841 |
| kujo-source | metadata | Paired Kujo fd | 7.650 | 2.841 | 4.679 | 4.858 | 6.045 |
| kujo-source | metadata | Blood bfd | 10.015 | 3.227 | 6.285 | 6.833 | 8.012 |
| kujo-source | sorted | kujo find | 11.753 | 6.089 | 5.452 | 5.752 | 5.762 |
| kujo-source | sorted | Kujo fd | 12.012 | 6.009 | 5.647 | 5.954 | 6.003 |
| kujo-source | sorted | Paired kujo find | 11.852 | 6.089 | 5.626 | 5.677 | 5.778 |
| kujo-source | sorted | Paired Kujo fd | 11.694 | 6.251 | 5.307 | 5.543 | 6.122 |
| kujo-source | sorted | Blood bfd | 13.027 | 6.423 | 6.528 | 6.585 | 10.256 |
| kujo-source | traversal-only | kujo find | 7.770 | 2.173 | 5.405 | 5.516 | 5.634 |
| kujo-source | traversal-only | Kujo fd | 6.741 | 1.967 | 4.738 | 4.782 | 4.808 |
| kujo-source | traversal-only | Paired kujo find | 8.134 | 2.266 | 5.809 | 5.868 | 6.136 |
| kujo-source | traversal-only | Paired Kujo fd | 7.387 | 2.116 | 5.147 | 5.271 | 5.405 |
| kujo-source | traversal-only | Blood bfd | 8.884 | 2.579 | 6.285 | 6.355 | 6.420 |
| kujo-source | first | kujo find | 5.595 | 1.714 | 3.634 | 3.881 | 3.995 |
| kujo-source | first | Kujo fd | 4.643 | 1.595 | 3.003 | 3.030 | 3.355 |
| kujo-source | first | Paired kujo find | 5.360 | 1.680 | 3.592 | 3.680 | 3.691 |
| kujo-source | first | Paired Kujo fd | 4.593 | 1.660 | 2.920 | 2.933 | 2.976 |
| kujo-source | first | Blood bfd | 6.820 | 2.009 | 4.712 | 4.786 | 4.811 |
| kujo-source | startup | kujo find | 4.247 | 1.510 | 2.638 | 2.735 | 2.944 |
| kujo-source | startup | Kujo fd | 3.783 | 1.457 | 2.323 | 2.379 | 2.530 |
| kujo-source | startup | Paired kujo find | 4.267 | 1.494 | 2.610 | 2.785 | 2.859 |
| kujo-source | startup | Paired Kujo fd | 3.984 | 1.519 | 2.455 | 2.461 | 2.465 |
| kujo-source | startup | Blood bfd | 5.931 | 1.845 | 3.973 | 4.029 | 4.366 |
| generated-30000 | default | kujo find | 42.174 | 12.027 | 29.998 | 30.147 | 33.823 |
| generated-30000 | default | Kujo fd | 40.897 | 11.562 | 29.034 | 29.237 | 29.433 |
| generated-30000 | default | Paired kujo find | 42.450 | 11.607 | 30.182 | 30.908 | 35.305 |
| generated-30000 | default | Paired Kujo fd | 42.368 | 11.701 | 28.930 | 30.667 | 31.486 |
| generated-30000 | default | Blood bfd | 44.533 | 12.235 | 30.675 | 32.652 | 38.854 |
| generated-30000 | all | kujo find | 94.833 | 25.246 | 68.815 | 69.742 | 70.638 |
| generated-30000 | all | Kujo fd | 90.872 | 25.379 | 64.822 | 65.701 | 66.294 |
| generated-30000 | all | Paired kujo find | 93.374 | 25.253 | 66.633 | 68.083 | 71.048 |
| generated-30000 | all | Paired Kujo fd | 92.634 | 25.032 | 65.350 | 66.854 | 68.066 |
| generated-30000 | all | Blood bfd | 95.575 | 26.866 | 67.851 | 68.772 | 85.257 |
| generated-30000 | extension | kujo find | 93.374 | 24.659 | 65.846 | 68.715 | 70.360 |
| generated-30000 | extension | Kujo fd | 95.390 | 24.622 | 64.976 | 70.768 | 72.621 |
| generated-30000 | extension | Paired kujo find | 92.617 | 24.729 | 66.766 | 67.888 | 68.809 |
| generated-30000 | extension | Paired Kujo fd | 88.678 | 24.451 | 64.204 | 64.384 | 70.570 |
| generated-30000 | extension | Blood bfd | 95.848 | 25.670 | 66.063 | 70.151 | 75.552 |
| generated-30000 | regex | kujo find | 90.989 | 24.707 | 65.847 | 66.282 | 71.185 |
| generated-30000 | regex | Kujo fd | 89.931 | 24.441 | 64.704 | 65.279 | 66.366 |
| generated-30000 | regex | Paired kujo find | 91.298 | 24.681 | 65.945 | 66.583 | 68.865 |
| generated-30000 | regex | Paired Kujo fd | 92.487 | 24.435 | 65.784 | 68.052 | 77.038 |
| generated-30000 | regex | Blood bfd | 93.664 | 26.778 | 66.434 | 67.012 | 77.892 |
| generated-30000 | metadata | kujo find | 270.420 | 193.349 | 75.697 | 77.008 | 78.607 |
| generated-30000 | metadata | Kujo fd | 270.206 | 193.441 | 73.318 | 76.765 | 102.063 |
| generated-30000 | metadata | Paired kujo find | 271.407 | 193.006 | 74.791 | 78.401 | 79.651 |
| generated-30000 | metadata | Paired Kujo fd | 264.722 | 193.468 | 71.254 | 72.699 | 76.357 |
| generated-30000 | metadata | Blood bfd | 277.391 | 198.039 | 72.978 | 79.352 | 83.532 |
| generated-30000 | sorted | kujo find | 104.375 | 36.221 | 65.876 | 67.394 | 70.304 |
| generated-30000 | sorted | Kujo fd | 103.315 | 36.130 | 64.528 | 66.169 | 68.750 |
| generated-30000 | sorted | Paired kujo find | 104.540 | 36.224 | 66.609 | 68.316 | 72.425 |
| generated-30000 | sorted | Paired Kujo fd | 101.321 | 36.161 | 64.657 | 65.017 | 65.160 |
| generated-30000 | sorted | Blood bfd | 104.389 | 37.772 | 65.752 | 67.462 | 69.428 |
| generated-30000 | traversal-only | kujo find | 90.936 | 23.904 | 65.898 | 67.110 | 69.759 |
| generated-30000 | traversal-only | Kujo fd | 88.804 | 23.927 | 64.380 | 64.877 | 66.302 |
| generated-30000 | traversal-only | Paired kujo find | 91.038 | 24.188 | 65.620 | 66.775 | 69.957 |
| generated-30000 | traversal-only | Paired Kujo fd | 92.952 | 24.102 | 66.890 | 68.702 | 69.728 |
| generated-30000 | traversal-only | Blood bfd | 93.063 | 25.964 | 66.709 | 66.905 | 68.347 |
| generated-30000 | first | kujo find | 5.305 | 1.734 | 3.512 | 3.552 | 3.606 |
| generated-30000 | first | Kujo fd | 4.446 | 1.531 | 2.872 | 2.876 | 3.178 |
| generated-30000 | first | Paired kujo find | 5.352 | 1.751 | 3.563 | 3.601 | 3.659 |
| generated-30000 | first | Paired Kujo fd | 4.720 | 1.634 | 2.881 | 3.086 | 3.304 |
| generated-30000 | first | Blood bfd | 6.766 | 2.029 | 4.728 | 4.756 | 4.757 |
| generated-30000 | startup | kujo find | 4.321 | 1.507 | 2.651 | 2.814 | 3.013 |
| generated-30000 | startup | Kujo fd | 3.763 | 1.411 | 2.268 | 2.342 | 2.357 |
| generated-30000 | startup | Paired kujo find | 4.208 | 1.489 | 2.605 | 2.606 | 2.775 |
| generated-30000 | startup | Paired Kujo fd | 4.089 | 1.477 | 2.437 | 2.653 | 2.700 |
| generated-30000 | startup | Blood bfd | 5.881 | 1.834 | 4.047 | 4.055 | 4.060 |
| linux-6.12 | default | kujo find | 809.452 | 152.523 | 640.915 | 656.827 | 712.265 |
| linux-6.12 | default | Kujo fd | 813.765 | 152.677 | 657.180 | 661.808 | 666.397 |
| linux-6.12 | default | Paired kujo find | 810.263 | 153.470 | 647.487 | 656.905 | 737.545 |
| linux-6.12 | default | Paired Kujo fd | 818.134 | 153.107 | 643.801 | 665.014 | 692.547 |
| linux-6.12 | default | Blood bfd | 831.055 | 157.684 | 666.381 | 672.441 | 697.570 |
| linux-6.12 | all | kujo find | 815.424 | 146.128 | 658.879 | 668.715 | 676.725 |
| linux-6.12 | all | Kujo fd | 810.200 | 146.117 | 649.681 | 664.975 | 690.447 |
| linux-6.12 | all | Paired kujo find | 807.484 | 145.745 | 650.896 | 661.739 | 672.233 |
| linux-6.12 | all | Paired Kujo fd | 798.537 | 146.409 | 643.746 | 652.921 | 665.847 |
| linux-6.12 | all | Blood bfd | 834.491 | 152.289 | 657.266 | 681.497 | 701.960 |
| linux-6.12 | extension | kujo find | 817.306 | 142.651 | 665.549 | 674.655 | 679.295 |
| linux-6.12 | extension | Kujo fd | 799.518 | 142.559 | 653.478 | 656.452 | 708.885 |
| linux-6.12 | extension | Paired kujo find | 791.662 | 143.922 | 638.764 | 649.566 | 662.905 |
| linux-6.12 | extension | Paired Kujo fd | 803.896 | 143.493 | 647.536 | 661.270 | 677.112 |
| linux-6.12 | extension | Blood bfd | 817.383 | 147.393 | 661.557 | 669.990 | 690.931 |
| linux-6.12 | regex | kujo find | 832.498 | 142.782 | 652.156 | 688.965 | 731.055 |
| linux-6.12 | regex | Kujo fd | 797.080 | 142.681 | 653.560 | 654.399 | 694.931 |
| linux-6.12 | regex | Paired kujo find | 817.484 | 143.095 | 649.846 | 673.150 | 679.543 |
| linux-6.12 | regex | Paired Kujo fd | 791.543 | 143.116 | 645.398 | 649.460 | 704.196 |
| linux-6.12 | regex | Blood bfd | 846.472 | 151.929 | 659.396 | 694.527 | 719.504 |
| linux-6.12 | metadata | kujo find | 1263.403 | 574.236 | 685.035 | 688.722 | 722.942 |
| linux-6.12 | metadata | Kujo fd | 1246.072 | 574.094 | 666.929 | 671.978 | 696.239 |
| linux-6.12 | metadata | Paired kujo find | 1252.830 | 573.262 | 666.133 | 679.568 | 708.641 |
| linux-6.12 | metadata | Paired Kujo fd | 1256.086 | 572.205 | 674.478 | 681.839 | 699.774 |
| linux-6.12 | metadata | Blood bfd | 1268.936 | 591.165 | 667.216 | 677.651 | 719.199 |
| linux-6.12 | sorted | kujo find | 846.625 | 169.320 | 666.137 | 676.496 | 721.344 |
| linux-6.12 | sorted | Kujo fd | 826.438 | 169.710 | 640.909 | 656.728 | 684.743 |
| linux-6.12 | sorted | Paired kujo find | 827.478 | 170.279 | 646.345 | 657.632 | 688.840 |
| linux-6.12 | sorted | Paired Kujo fd | 824.936 | 170.370 | 638.835 | 654.521 | 671.359 |
| linux-6.12 | sorted | Blood bfd | 843.732 | 175.732 | 656.735 | 667.048 | 691.191 |
| linux-6.12 | traversal-only | kujo find | 795.729 | 142.101 | 644.389 | 653.628 | 670.817 |
| linux-6.12 | traversal-only | Kujo fd | 813.978 | 142.235 | 655.875 | 671.794 | 683.171 |
| linux-6.12 | traversal-only | Paired kujo find | 794.588 | 142.639 | 643.933 | 653.037 | 702.561 |
| linux-6.12 | traversal-only | Paired Kujo fd | 795.552 | 142.657 | 645.524 | 653.072 | 660.201 |
| linux-6.12 | traversal-only | Blood bfd | 810.912 | 150.446 | 649.100 | 661.473 | 685.157 |
| linux-6.12 | first | kujo find | 5.382 | 1.766 | 3.527 | 3.613 | 3.997 |
| linux-6.12 | first | Kujo fd | 4.640 | 1.659 | 2.902 | 2.981 | 3.063 |
| linux-6.12 | first | Paired kujo find | 5.518 | 1.772 | 3.695 | 3.727 | 18.276 |
| linux-6.12 | first | Paired Kujo fd | 4.803 | 1.684 | 3.019 | 3.087 | 3.364 |
| linux-6.12 | first | Blood bfd | 7.005 | 2.098 | 4.828 | 4.879 | 5.701 |
| linux-6.12 | startup | kujo find | 4.247 | 1.546 | 2.607 | 2.690 | 2.945 |
| linux-6.12 | startup | Kujo fd | 4.005 | 1.502 | 2.381 | 2.497 | 2.528 |
| linux-6.12 | startup | Paired kujo find | 4.300 | 1.546 | 2.718 | 2.845 | 2.877 |
| linux-6.12 | startup | Paired Kujo fd | 4.271 | 1.581 | 2.490 | 2.645 | 2.734 |
| linux-6.12 | startup | Blood bfd | 6.191 | 1.945 | 4.083 | 4.263 | 4.542 |
| kubernetes-v1.32.0 | default | kujo find | 729.609 | 120.310 | 601.866 | 610.638 | 613.981 |
| kubernetes-v1.32.0 | default | Kujo fd | 723.464 | 118.761 | 598.862 | 604.703 | 630.073 |
| kubernetes-v1.32.0 | default | Paired kujo find | 728.520 | 119.068 | 594.013 | 610.520 | 623.140 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 729.734 | 119.000 | 604.007 | 611.128 | 649.313 |
| kubernetes-v1.32.0 | default | Blood bfd | 729.985 | 122.277 | 591.526 | 608.711 | 631.026 |
| kubernetes-v1.32.0 | all | kujo find | 691.578 | 106.767 | 582.787 | 584.950 | 607.660 |
| kubernetes-v1.32.0 | all | Kujo fd | 714.811 | 107.495 | 589.377 | 607.166 | 617.611 |
| kubernetes-v1.32.0 | all | Paired kujo find | 701.966 | 107.829 | 578.591 | 594.069 | 638.516 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 699.082 | 106.501 | 587.579 | 592.867 | 603.451 |
| kubernetes-v1.32.0 | all | Blood bfd | 708.328 | 109.458 | 587.399 | 599.016 | 613.300 |
| kubernetes-v1.32.0 | extension | kujo find | 709.047 | 105.237 | 579.915 | 604.371 | 624.887 |
| kubernetes-v1.32.0 | extension | Kujo fd | 694.534 | 105.422 | 587.966 | 589.756 | 625.337 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 697.992 | 105.669 | 587.263 | 592.927 | 623.503 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 727.354 | 105.769 | 591.253 | 621.224 | 647.397 |
| kubernetes-v1.32.0 | extension | Blood bfd | 703.591 | 107.356 | 579.250 | 596.235 | 628.102 |
| kubernetes-v1.32.0 | regex | kujo find | 715.687 | 106.642 | 588.889 | 609.045 | 628.215 |
| kubernetes-v1.32.0 | regex | Kujo fd | 707.648 | 105.128 | 594.630 | 602.569 | 645.067 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 726.496 | 105.392 | 614.102 | 620.239 | 637.837 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 725.968 | 105.981 | 593.547 | 619.429 | 631.475 |
| kubernetes-v1.32.0 | regex | Blood bfd | 711.665 | 109.308 | 586.712 | 602.593 | 643.674 |
| kubernetes-v1.32.0 | metadata | kujo find | 839.329 | 228.687 | 605.105 | 611.309 | 619.251 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 831.624 | 229.345 | 587.634 | 602.795 | 615.584 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 836.151 | 228.610 | 589.925 | 608.076 | 610.022 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 827.729 | 228.093 | 591.184 | 599.480 | 609.003 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 834.601 | 235.862 | 589.103 | 599.947 | 627.508 |
| kubernetes-v1.32.0 | sorted | kujo find | 719.375 | 118.705 | 583.295 | 600.446 | 616.247 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 730.656 | 118.254 | 592.081 | 612.505 | 641.056 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 719.534 | 118.757 | 594.570 | 601.391 | 605.422 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 711.636 | 118.612 | 584.144 | 593.367 | 597.655 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 736.779 | 121.205 | 597.033 | 616.549 | 623.581 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 698.481 | 104.700 | 583.406 | 593.541 | 601.782 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 698.114 | 105.153 | 587.350 | 592.961 | 624.456 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 713.447 | 105.848 | 581.888 | 607.355 | 614.656 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 710.059 | 105.867 | 578.687 | 605.033 | 624.562 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 704.541 | 108.423 | 582.461 | 595.897 | 617.831 |
| kubernetes-v1.32.0 | first | kujo find | 5.458 | 1.794 | 3.610 | 3.648 | 3.714 |
| kubernetes-v1.32.0 | first | Kujo fd | 4.796 | 1.694 | 3.057 | 3.095 | 3.399 |
| kubernetes-v1.32.0 | first | Paired kujo find | 5.659 | 1.796 | 3.721 | 3.820 | 3.953 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 4.930 | 1.724 | 3.118 | 3.165 | 4.078 |
| kubernetes-v1.32.0 | first | Blood bfd | 7.150 | 2.089 | 4.967 | 5.040 | 5.189 |
| kubernetes-v1.32.0 | startup | kujo find | 4.408 | 1.612 | 2.763 | 2.801 | 2.957 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.081 | 1.530 | 2.513 | 2.551 | 2.617 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 4.492 | 1.588 | 2.823 | 2.889 | 3.340 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 4.352 | 1.617 | 2.665 | 2.702 | 2.762 |
| kubernetes-v1.32.0 | startup | Blood bfd | 6.241 | 1.942 | 4.228 | 4.262 | 4.310 |
| generated-wide-16384 | default | kujo find | 584.599 | 93.553 | 479.886 | 491.046 | 515.433 |
| generated-wide-16384 | default | Kujo fd | 582.899 | 93.265 | 475.863 | 489.634 | 512.677 |
| generated-wide-16384 | default | Paired kujo find | 580.347 | 93.742 | 475.715 | 486.773 | 490.242 |
| generated-wide-16384 | default | Paired Kujo fd | 596.220 | 93.176 | 473.256 | 503.531 | 526.612 |
| generated-wide-16384 | default | Blood bfd | 600.881 | 96.877 | 475.271 | 504.192 | 505.350 |
| generated-wide-16384 | all | kujo find | 582.338 | 92.940 | 477.344 | 489.706 | 503.711 |
| generated-wide-16384 | all | Kujo fd | 578.483 | 92.894 | 480.453 | 485.589 | 520.973 |
| generated-wide-16384 | all | Paired kujo find | 565.547 | 92.611 | 471.553 | 473.236 | 480.434 |
| generated-wide-16384 | all | Paired Kujo fd | 583.692 | 92.484 | 478.557 | 491.337 | 525.127 |
| generated-wide-16384 | all | Blood bfd | 578.072 | 96.303 | 468.265 | 481.475 | 522.903 |
| generated-wide-16384 | extension | kujo find | 580.323 | 92.509 | 470.705 | 487.063 | 489.871 |
| generated-wide-16384 | extension | Kujo fd | 581.269 | 93.064 | 473.106 | 488.615 | 509.430 |
| generated-wide-16384 | extension | Paired kujo find | 573.349 | 92.592 | 467.942 | 481.210 | 507.312 |
| generated-wide-16384 | extension | Paired Kujo fd | 578.812 | 93.450 | 474.016 | 483.828 | 507.744 |
| generated-wide-16384 | extension | Blood bfd | 587.654 | 96.678 | 478.866 | 490.472 | 505.829 |
| generated-wide-16384 | traversal-only | kujo find | 581.237 | 91.536 | 485.134 | 489.298 | 491.030 |
| generated-wide-16384 | traversal-only | Kujo fd | 574.405 | 91.755 | 475.706 | 482.493 | 499.874 |
| generated-wide-16384 | traversal-only | Paired kujo find | 594.237 | 92.130 | 480.228 | 502.600 | 512.868 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 583.553 | 92.063 | 479.137 | 491.771 | 508.609 |
| generated-wide-16384 | traversal-only | Blood bfd | 575.516 | 95.676 | 475.378 | 480.098 | 502.192 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.568 | 0.668 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.428 | 0.680 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.338 | 0.641 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.479 | 0.568 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.301 | 0.668 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.535 | 0.318 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.542 | 0.320 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.535 | 0.346 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.550 | 0.320 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.560 | 0.309 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.455 | 0.959 | 3.483 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.220 | 0.825 | 1.595 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.213 | 0.993 | 2.052 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 33.095 | 0.934 | 1.895 |
| source | bfd | cold | 8 | 7 | 30 | 2.961 | 1.039 | 4.942 |
| source | kujo | warm | 8 | 7 | 30 | 1.231 | 0.609 | 3.536 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.152 | 0.694 | 2.538 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.984 | 0.584 | 4.323 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.073 | 0.593 | 3.095 |
| source | bfd | warm | 8 | 7 | 30 | 1.155 | 0.609 | 4.380 |
| wide | kujo | cold | 1 | 0 | 8210 | 681.892 | 114.488 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 685.634 | 116.678 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 668.566 | 115.460 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 664.963 | 110.710 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 693.260 | 113.237 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 146.353 | 71.752 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 144.538 | 71.625 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 139.585 | 69.161 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 134.151 | 66.521 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 136.471 | 67.911 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 846.053 | 209.470 | 4.840 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 991.192 | 212.000 | 5.229 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 833.134 | 208.096 | 4.918 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 954.925 | 208.148 | 3.942 |
| wide | bfd | cold | 8 | 7 | 8198 | 828.206 | 208.008 | 7.686 |
| wide | kujo | warm | 8 | 7 | 8210 | 398.032 | 197.684 | 3.954 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 392.589 | 194.785 | 4.243 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 393.548 | 198.215 | 4.229 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 394.333 | 196.193 | 3.906 |
| wide | bfd | warm | 8 | 7 | 8198 | 395.212 | 195.431 | 7.120 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.448 | 2.111 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.500 | 2.157 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.373 | 2.017 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.314 | 1.890 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.513 | 1.929 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.602 | 0.739 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.562 | 0.616 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.540 | 0.618 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.510 | 0.593 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.589 | 0.592 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.080 | 2.365 | 3.243 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.053 | 2.428 | 2.208 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.111 | 2.176 | 1.745 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.894 | 2.118 | 1.872 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.150 | 2.232 | 4.901 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.171 | 0.984 | 3.198 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.133 | 0.883 | 3.392 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.276 | 0.921 | 3.500 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.102 | 0.894 | 6.009 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.031 | 0.837 | 4.295 |
| generated-default | kujo | cold | 1 | 0 | 314 | 26.892 | 16.902 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 25.318 | 16.371 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 26.907 | 17.129 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 30.177 | 16.580 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 27.531 | 16.881 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 6.529 | 2.996 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 7.452 | 3.401 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 6.751 | 3.129 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 6.670 | 3.080 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 6.730 | 2.987 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 60.543 | 37.103 | 147.266 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 55.534 | 36.973 | 96.521 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 51.945 | 35.259 | 97.987 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 52.969 | 38.303 | 91.952 |
| generated-default | bfd | cold | 8 | 7 | 314 | 54.289 | 39.417 | 90.321 |
| generated-default | kujo | warm | 8 | 7 | 314 | 13.286 | 6.747 | 55.896 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.488 | 6.614 | 59.061 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.210 | 5.922 | 57.994 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 13.883 | 6.076 | 60.635 |
| generated-default | bfd | warm | 8 | 7 | 314 | 14.718 | 5.907 | 51.833 |
