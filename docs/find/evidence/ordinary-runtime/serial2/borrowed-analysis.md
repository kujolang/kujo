Of 24 previous losses, 17 now win. 7 still lose and 41 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.048574 | -0.019850 | 0.029293 | 1.284000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.020381 | -0.113230 | -0.021002 | 3.447000 | -1 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.542405 | 0.049003 | 0.048062 | 2.317000 | 5 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.569447 | 0.008658 | 0.011533 | 2.229000 | 4 | -1 | 0 |
| Synthetic cold | kujo-source | extension | Kujo fd | 1 | -2.659562 | 8.542306 | 11.800709 | 2.303000 | -12 | 0 | -1584 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.380981 | -0.443097 | -1.733087 | 2.532000 | -1 | 0 | -656 |
| Synthetic cold | kujo-source | extension | Kujo fd | 8 | -2.203944 | 0.304999 | 1.803434 | 4.102000 | -24 | -1 | -1544 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.642428 | 0.697710 | -3.121447 | 4.794000 | -12 | 2 | -1088 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.504371 | 0.234663 | 3.064677 | 8.440000 | -6 | -1 | -1360 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | -0.068720 | 0.757399 | -0.440884 | 4.158000 | -2 | 0 | -584 |
| Synthetic cold | kujo-source | first | Kujo fd | 8 | -2.871218 | 8.690506 | 10.746490 | 1.845000 | -12 | 0 | -1840 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -2.742421 | 8.295852 | 15.648044 | 13.027000 | -5 | 0 | -976 |
| Synthetic cold | generated-30000 | default | Kujo fd | 1 | -4.083348 | 0.400778 | 8.631603 | 12.357000 | -13 | 0 | -1464 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | 3.690669 | -11.698727 | -22.298876 | 26.290000 | -6 | 0 | -1456 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | 2.040053 | -6.529365 | -0.373778 | 26.198000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -4.617281 | 5.977435 | 0.709017 | 25.299000 | -3 | 0 | -1176 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -1.161144 | 8.961294 | -7.773869 | 25.029000 | -13 | 0 | -1592 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | -3.498469 | 31.374837 | 41.717914 | 195.658000 | -2 | -2 | -1176 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | -5.024922 | 1.189940 | -17.428492 | 195.263000 | -11 | -1 | -1568 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -5.110886 | 2.446569 | -17.284995 | 37.670000 | -6 | 0 | -1456 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -3.178091 | 1.212875 | 1.029905 | 36.717000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -2.485126 | 4.362254 | 3.042604 | 25.302000 | -2 | 0 | -664 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -2.262757 | 3.580052 | 2.263210 | 17.613000 | 24 | -2 | -1000 |
| Production warm | linux-6.12 | startup | kujo find | 1 | 4.370594 | -0.078367 | -0.026379 | 0.737000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 1 | 0.202702 | -0.093631 | -0.002885 | 0.726000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 28.530943 | -67.210817 | -116.389090 | 154.832000 | -12 | 0 | -1576 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 30.817882 | -107.894089 | 7.837038 | 156.732000 | -19 | 0 | -2040 |
| Production cold | linux-6.12 | all | kujo find | 1 | 8.624190 | 160.370391 | 9.664179 | 148.637000 | -5 | 0 | -1456 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -2.095825 | 335.333251 | 387.644365 | 149.741000 | -13 | 0 | -1848 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 0.300939 | -59.753730 | 54.914930 | 146.583000 | -14 | 0 | -1592 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 1.849340 | 93.183190 | 119.545589 | 149.006000 | -6 | 0 | -1472 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -21.613096 | 70.277726 | 134.677770 | 589.844000 | -9 | 1 | -1176 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -29.246764 | 9.904226 | -49.603828 | 589.161000 | -15 | -1 | -1568 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 18.809175 | 22.075028 | -6.826782 | 177.145000 | -8 | -1 | -1456 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -38.729459 | 64.014382 | -20.050094 | 179.176000 | -14 | -1 | -1848 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -11.939536 | 49.917010 | 8.815650 | 149.124000 | -1 | 0 | -664 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -17.004134 | 29.658579 | -17.353161 | 148.966000 | -11 | 0 | -1080 |
| Production cold | linux-6.12 | all | kujo find | 8 | -1.639054 | 2.736831 | 5.457743 | 200.085000 | -54 | -4 | -1368 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | 5.454705 | -10.782097 | -2.600684 | 196.817000 | -69 | -12 | -1800 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 2.810282 | -3.897646 | -0.391650 | 193.286000 | -52 | -9 | -1104 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 2.761505 | -4.643744 | -0.686193 | 192.304000 | -41 | -7 | -1384 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -10.319433 | 1.069629 | -3.608383 | 189.298000 | -40 | -9 | -592 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 3.628084 | 2.550467 | 7.776855 | 108.702000 | -14 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 3.163046 | -56.890948 | 53.298274 | 107.961000 | -4 | 0 | -1176 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -9.668809 | 21.827721 | 3.198802 | 108.722000 | -7 | 0 | -1472 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -4.667550 | 60.902072 | 46.259070 | 108.124000 | -14 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -19.493382 | 1.273096 | 73.969773 | 237.429000 | -2 | 0 | -1176 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 2.456096 | -24.416143 | -37.787164 | 121.395000 | -6 | 0 | -1456 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -8.970388 | 1.390341 | -9.489607 | 159.713000 | -18 | -10 | 1352 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -9.995847 | 6.276828 | -6.062357 | 160.890000 | -31 | -16 | 576 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -2.795696 | 3.341988 | 7.643530 | 140.618000 | -14 | -6 | -1104 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -3.152129 | 9.911042 | 6.694393 | 304.647000 | -30 | -13 | -1088 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -5.501280 | 6.959771 | 15.573164 | 305.019000 | -51 | -32 | -1520 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -0.130280 | 6.457172 | 2.069032 | 143.367000 | -26 | 1 | -1032 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -3.648684 | 205.296251 | 307.022014 | 96.570000 | -19 | 0 | -2040 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -13.310179 | 43.947271 | 20.089992 | 97.401000 | -6 | 0 | -1456 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -8.811322 | 62.084243 | -18.227130 | 96.250000 | -14 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -9.822491 | 22.957748 | 11.188933 | 95.176000 | -11 | 0 | -1080 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | 0.569505 | -24.603699 | -2.431297 | 120.064000 | -22 | -3 | -1600 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | 20.416300 | -16.023573 | -6.182920 | 119.079000 | -38 | -11 | -2064 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | 6.517906 | 37.053948 | 13.234120 | 119.035000 | -11 | -4 | -1368 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -12.397725 | 37.952625 | -8.995250 | 120.282000 | -29 | -7 | -1800 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 0.287949 | 0.265308 | -3.133610 | 121.543000 | -13 | -9 | -1104 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -19.075274 | 7.436889 | 45.078399 | 121.683000 | -25 | -10 | -1544 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -18.348904 | 9.761673 | -0.918854 | 119.227000 | -29 | -8 | -1032 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.521 | 3.270 | 7.822 | 8.251 | 8.293 |
| kujo-source | default | Kujo fd | 10.493 | 2.988 | 7.234 | 7.382 | 8.011 |
| kujo-source | default | Paired kujo find | 11.463 | 3.091 | 8.297 | 8.372 | 9.240 |
| kujo-source | default | Paired Kujo fd | 10.365 | 3.023 | 7.078 | 7.400 | 14.252 |
| kujo-source | default | Blood bfd | 14.245 | 3.562 | 8.593 | 10.640 | 11.947 |
| kujo-source | all | kujo find | 9.144 | 2.400 | 6.018 | 6.744 | 17.698 |
| kujo-source | all | Kujo fd | 7.433 | 2.238 | 4.951 | 5.195 | 5.299 |
| kujo-source | all | Paired kujo find | 9.940 | 2.508 | 6.261 | 7.420 | 7.444 |
| kujo-source | all | Paired Kujo fd | 7.495 | 2.268 | 5.165 | 5.227 | 5.511 |
| kujo-source | all | Blood bfd | 10.101 | 2.746 | 6.837 | 7.355 | 7.665 |
| kujo-source | extension | kujo find | 8.917 | 2.499 | 6.287 | 6.388 | 10.654 |
| kujo-source | extension | Kujo fd | 19.961 | 2.303 | 5.243 | 17.658 | 38.681 |
| kujo-source | extension | Paired kujo find | 9.357 | 2.431 | 6.867 | 6.900 | 6.936 |
| kujo-source | extension | Paired Kujo fd | 8.161 | 2.334 | 5.706 | 5.827 | 6.136 |
| kujo-source | extension | Blood bfd | 11.419 | 2.698 | 6.995 | 8.685 | 12.760 |
| kujo-source | regex | kujo find | 8.604 | 2.437 | 6.117 | 6.130 | 6.562 |
| kujo-source | regex | Kujo fd | 7.630 | 2.406 | 5.169 | 5.224 | 5.608 |
| kujo-source | regex | Paired kujo find | 9.244 | 2.402 | 6.710 | 6.842 | 14.587 |
| kujo-source | regex | Paired Kujo fd | 7.890 | 2.115 | 5.352 | 5.775 | 19.153 |
| kujo-source | regex | Blood bfd | 10.734 | 2.942 | 7.029 | 7.792 | 16.060 |
| kujo-source | metadata | kujo find | 9.718 | 3.337 | 6.173 | 6.381 | 7.718 |
| kujo-source | metadata | Kujo fd | 8.219 | 3.034 | 5.049 | 5.068 | 11.909 |
| kujo-source | metadata | Paired kujo find | 9.904 | 3.357 | 6.405 | 6.590 | 6.989 |
| kujo-source | metadata | Paired Kujo fd | 9.142 | 3.230 | 5.255 | 5.907 | 11.560 |
| kujo-source | metadata | Blood bfd | 10.362 | 3.538 | 6.704 | 6.839 | 15.092 |
| kujo-source | sorted | kujo find | 13.133 | 6.925 | 6.069 | 6.230 | 6.726 |
| kujo-source | sorted | Kujo fd | 12.936 | 7.035 | 5.769 | 5.901 | 6.081 |
| kujo-source | sorted | Paired kujo find | 65.117 | 7.352 | 8.494 | 57.211 | 91.133 |
| kujo-source | sorted | Paired Kujo fd | 14.328 | 7.060 | 6.755 | 7.536 | 15.614 |
| kujo-source | sorted | Blood bfd | 14.838 | 7.538 | 6.977 | 7.300 | 9.171 |
| kujo-source | traversal-only | kujo find | 9.932 | 2.532 | 6.529 | 7.378 | 9.954 |
| kujo-source | traversal-only | Kujo fd | 8.057 | 2.188 | 5.626 | 5.881 | 5.944 |
| kujo-source | traversal-only | Paired kujo find | 11.665 | 2.551 | 6.920 | 8.901 | 9.827 |
| kujo-source | traversal-only | Paired Kujo fd | 8.036 | 2.238 | 5.623 | 5.798 | 6.050 |
| kujo-source | traversal-only | Blood bfd | 10.375 | 2.732 | 6.628 | 7.643 | 13.610 |
| kujo-source | first | kujo find | 5.872 | 1.823 | 3.943 | 4.099 | 6.030 |
| kujo-source | first | Kujo fd | 4.903 | 1.654 | 3.107 | 3.311 | 3.360 |
| kujo-source | first | Paired kujo find | 6.513 | 1.921 | 4.109 | 4.592 | 4.617 |
| kujo-source | first | Paired Kujo fd | 7.667 | 1.795 | 3.443 | 5.872 | 15.889 |
| kujo-source | first | Blood bfd | 7.610 | 2.123 | 5.057 | 5.499 | 5.514 |
| kujo-source | startup | kujo find | 4.627 | 1.495 | 3.050 | 3.132 | 4.506 |
| kujo-source | startup | Kujo fd | 4.148 | 1.433 | 2.685 | 2.737 | 3.458 |
| kujo-source | startup | Paired kujo find | 4.851 | 1.618 | 3.233 | 3.239 | 3.986 |
| kujo-source | startup | Paired Kujo fd | 4.432 | 1.576 | 2.747 | 2.856 | 2.856 |
| kujo-source | startup | Blood bfd | 6.902 | 1.912 | 4.496 | 4.947 | 6.897 |
| generated-30000 | default | kujo find | 62.011 | 13.027 | 33.074 | 48.984 | 56.228 |
| generated-30000 | default | Kujo fd | 54.116 | 12.357 | 36.003 | 41.759 | 47.305 |
| generated-30000 | default | Paired kujo find | 46.363 | 12.408 | 32.309 | 33.955 | 48.844 |
| generated-30000 | default | Paired Kujo fd | 45.484 | 12.790 | 31.633 | 32.694 | 37.341 |
| generated-30000 | default | Blood bfd | 53.715 | 13.277 | 38.872 | 40.438 | 45.241 |
| generated-30000 | all | kujo find | 95.583 | 26.290 | 68.131 | 69.427 | 74.569 |
| generated-30000 | all | Kujo fd | 100.753 | 26.198 | 67.618 | 74.964 | 96.735 |
| generated-30000 | all | Paired kujo find | 117.882 | 26.539 | 69.478 | 90.793 | 104.078 |
| generated-30000 | all | Paired Kujo fd | 101.126 | 26.033 | 69.995 | 75.093 | 77.093 |
| generated-30000 | all | Blood bfd | 107.282 | 28.008 | 72.149 | 78.759 | 85.079 |
| generated-30000 | extension | kujo find | 103.369 | 25.299 | 74.794 | 78.070 | 102.022 |
| generated-30000 | extension | Kujo fd | 106.352 | 25.029 | 68.632 | 81.397 | 84.066 |
| generated-30000 | extension | Paired kujo find | 102.660 | 25.862 | 71.502 | 76.798 | 97.275 |
| generated-30000 | extension | Paired Kujo fd | 114.126 | 25.412 | 80.639 | 88.913 | 101.656 |
| generated-30000 | extension | Blood bfd | 97.391 | 26.461 | 70.276 | 70.930 | 73.077 |
| generated-30000 | regex | kujo find | 97.843 | 25.236 | 72.263 | 72.876 | 100.691 |
| generated-30000 | regex | Kujo fd | 98.332 | 25.170 | 71.444 | 72.965 | 77.534 |
| generated-30000 | regex | Paired kujo find | 97.765 | 25.311 | 69.591 | 72.454 | 80.814 |
| generated-30000 | regex | Paired Kujo fd | 98.909 | 25.184 | 69.177 | 72.924 | 108.862 |
| generated-30000 | regex | Blood bfd | 117.358 | 27.542 | 81.270 | 89.816 | 95.779 |
| generated-30000 | metadata | kujo find | 314.979 | 195.658 | 101.957 | 117.282 | 153.915 |
| generated-30000 | metadata | Kujo fd | 284.794 | 195.263 | 78.199 | 90.124 | 257.542 |
| generated-30000 | metadata | Paired kujo find | 273.261 | 196.067 | 72.415 | 77.194 | 132.896 |
| generated-30000 | metadata | Paired Kujo fd | 302.223 | 196.182 | 84.922 | 105.292 | 285.288 |
| generated-30000 | metadata | Blood bfd | 283.604 | 199.950 | 74.267 | 82.981 | 135.591 |
| generated-30000 | sorted | kujo find | 123.931 | 37.670 | 74.342 | 85.752 | 105.314 |
| generated-30000 | sorted | Kujo fd | 122.697 | 36.717 | 70.333 | 86.054 | 87.270 |
| generated-30000 | sorted | Paired kujo find | 141.216 | 37.417 | 71.883 | 103.799 | 130.922 |
| generated-30000 | sorted | Paired Kujo fd | 121.667 | 37.660 | 80.224 | 84.007 | 282.894 |
| generated-30000 | sorted | Blood bfd | 121.484 | 38.888 | 75.047 | 81.837 | 113.596 |
| generated-30000 | traversal-only | kujo find | 114.513 | 25.302 | 76.467 | 89.985 | 282.947 |
| generated-30000 | traversal-only | Kujo fd | 95.992 | 24.692 | 69.979 | 71.027 | 72.792 |
| generated-30000 | traversal-only | Paired kujo find | 111.470 | 25.263 | 82.597 | 86.719 | 139.286 |
| generated-30000 | traversal-only | Paired Kujo fd | 122.679 | 24.509 | 80.445 | 98.170 | 330.971 |
| generated-30000 | traversal-only | Blood bfd | 110.150 | 26.552 | 70.232 | 84.234 | 167.698 |
| generated-30000 | first | kujo find | 6.320 | 1.800 | 4.194 | 4.460 | 16.671 |
| generated-30000 | first | Kujo fd | 5.711 | 1.673 | 3.418 | 4.051 | 5.886 |
| generated-30000 | first | Paired kujo find | 6.633 | 1.977 | 4.251 | 4.656 | 5.075 |
| generated-30000 | first | Paired Kujo fd | 5.138 | 1.783 | 3.131 | 3.344 | 3.642 |
| generated-30000 | first | Blood bfd | 7.659 | 2.140 | 5.178 | 5.519 | 6.248 |
| generated-30000 | startup | kujo find | 4.784 | 1.588 | 3.044 | 3.212 | 3.859 |
| generated-30000 | startup | Kujo fd | 4.504 | 1.529 | 2.742 | 2.924 | 5.294 |
| generated-30000 | startup | Paired kujo find | 5.091 | 1.669 | 3.293 | 3.423 | 3.606 |
| generated-30000 | startup | Paired Kujo fd | 4.766 | 1.564 | 2.711 | 3.092 | 4.013 |
| generated-30000 | startup | Blood bfd | 7.559 | 1.955 | 4.631 | 5.611 | 10.638 |
| linux-6.12 | default | kujo find | 964.863 | 154.832 | 727.471 | 810.795 | 1362.431 |
| linux-6.12 | default | Kujo fd | 924.179 | 156.732 | 725.225 | 767.447 | 857.033 |
| linux-6.12 | default | Paired kujo find | 1081.252 | 158.348 | 750.461 | 922.904 | 1134.726 |
| linux-6.12 | default | Paired Kujo fd | 916.342 | 158.630 | 703.657 | 760.507 | 937.459 |
| linux-6.12 | default | Blood bfd | 1032.073 | 158.997 | 757.007 | 873.779 | 965.187 |
| linux-6.12 | all | kujo find | 1188.546 | 148.637 | 793.377 | 1038.208 | 1277.552 |
| linux-6.12 | all | Kujo fd | 1363.509 | 149.741 | 903.646 | 1211.555 | 1645.302 |
| linux-6.12 | all | Paired kujo find | 1178.882 | 150.422 | 883.168 | 1030.952 | 1397.643 |
| linux-6.12 | all | Paired Kujo fd | 975.865 | 150.181 | 709.109 | 827.193 | 1261.489 |
| linux-6.12 | all | Blood bfd | 1028.176 | 155.429 | 741.610 | 872.313 | 1142.588 |
| linux-6.12 | extension | kujo find | 937.579 | 147.722 | 716.492 | 789.857 | 903.253 |
| linux-6.12 | extension | Kujo fd | 950.002 | 146.583 | 753.291 | 801.242 | 828.469 |
| linux-6.12 | extension | Paired kujo find | 919.256 | 147.575 | 746.712 | 771.570 | 870.062 |
| linux-6.12 | extension | Paired Kujo fd | 895.087 | 147.714 | 744.606 | 747.172 | 938.265 |
| linux-6.12 | extension | Blood bfd | 1009.756 | 151.813 | 701.369 | 857.783 | 2786.607 |
| linux-6.12 | regex | kujo find | 1028.376 | 149.006 | 754.055 | 880.263 | 1031.589 |
| linux-6.12 | regex | Kujo fd | 929.215 | 148.444 | 710.153 | 781.257 | 929.739 |
| linux-6.12 | regex | Paired kujo find | 908.831 | 148.827 | 746.152 | 758.903 | 1108.841 |
| linux-6.12 | regex | Paired Kujo fd | 958.153 | 148.921 | 749.780 | 808.733 | 1198.305 |
| linux-6.12 | regex | Blood bfd | 935.193 | 158.558 | 720.250 | 774.746 | 1783.977 |
| linux-6.12 | metadata | kujo find | 1517.155 | 589.844 | 762.467 | 928.823 | 2007.287 |
| linux-6.12 | metadata | Kujo fd | 1456.782 | 589.161 | 825.333 | 867.621 | 1980.057 |
| linux-6.12 | metadata | Paired kujo find | 1382.477 | 586.408 | 768.002 | 803.400 | 1268.446 |
| linux-6.12 | metadata | Paired Kujo fd | 1506.386 | 587.314 | 823.638 | 911.639 | 1249.726 |
| linux-6.12 | metadata | Blood bfd | 1446.878 | 603.203 | 802.035 | 849.524 | 1510.999 |
| linux-6.12 | sorted | kujo find | 985.444 | 177.145 | 726.164 | 809.094 | 1274.660 |
| linux-6.12 | sorted | Kujo fd | 1027.383 | 179.176 | 770.662 | 848.985 | 1102.051 |
| linux-6.12 | sorted | Paired kujo find | 992.270 | 177.006 | 688.295 | 813.875 | 1007.035 |
| linux-6.12 | sorted | Paired Kujo fd | 1047.433 | 177.682 | 740.389 | 870.672 | 964.971 |
| linux-6.12 | sorted | Blood bfd | 963.369 | 182.879 | 754.092 | 780.702 | 823.283 |
| linux-6.12 | traversal-only | kujo find | 952.146 | 149.124 | 744.980 | 802.801 | 824.292 |
| linux-6.12 | traversal-only | Kujo fd | 931.888 | 148.966 | 701.425 | 782.502 | 855.972 |
| linux-6.12 | traversal-only | Paired kujo find | 943.331 | 148.944 | 730.132 | 792.567 | 987.628 |
| linux-6.12 | traversal-only | Paired Kujo fd | 949.241 | 148.205 | 761.554 | 800.376 | 801.036 |
| linux-6.12 | traversal-only | Blood bfd | 902.229 | 155.898 | 716.374 | 746.331 | 940.839 |
| linux-6.12 | first | kujo find | 5.966 | 1.971 | 3.928 | 4.016 | 11.879 |
| linux-6.12 | first | Kujo fd | 4.964 | 1.783 | 3.072 | 3.184 | 3.767 |
| linux-6.12 | first | Paired kujo find | 6.493 | 2.042 | 4.248 | 4.451 | 5.610 |
| linux-6.12 | first | Paired Kujo fd | 5.163 | 1.868 | 3.178 | 3.285 | 4.101 |
| linux-6.12 | first | Blood bfd | 7.543 | 2.271 | 5.045 | 5.262 | 6.499 |
| linux-6.12 | startup | kujo find | 4.729 | 1.743 | 2.816 | 3.040 | 3.205 |
| linux-6.12 | startup | Kujo fd | 4.410 | 1.637 | 2.580 | 2.760 | 5.625 |
| linux-6.12 | startup | Paired kujo find | 4.999 | 1.748 | 2.950 | 3.251 | 3.427 |
| linux-6.12 | startup | Paired Kujo fd | 4.634 | 1.729 | 2.775 | 2.884 | 10.133 |
| linux-6.12 | startup | Blood bfd | 6.670 | 2.050 | 4.404 | 4.620 | 7.288 |
| kubernetes-v1.32.0 | default | kujo find | 775.146 | 123.310 | 629.090 | 654.260 | 674.839 |
| kubernetes-v1.32.0 | default | Kujo fd | 777.200 | 121.473 | 620.037 | 655.772 | 692.013 |
| kubernetes-v1.32.0 | default | Paired kujo find | 776.017 | 122.088 | 629.340 | 655.567 | 761.067 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 769.780 | 120.294 | 638.292 | 649.765 | 717.851 |
| kubernetes-v1.32.0 | default | Blood bfd | 830.929 | 125.719 | 635.965 | 707.816 | 806.015 |
| kubernetes-v1.32.0 | all | kujo find | 745.104 | 108.155 | 628.672 | 636.179 | 647.726 |
| kubernetes-v1.32.0 | all | Kujo fd | 753.092 | 108.702 | 639.941 | 644.390 | 676.430 |
| kubernetes-v1.32.0 | all | Paired kujo find | 774.167 | 109.526 | 612.631 | 664.738 | 698.768 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 745.315 | 108.055 | 606.924 | 638.006 | 683.953 |
| kubernetes-v1.32.0 | all | Blood bfd | 750.541 | 111.953 | 611.939 | 639.728 | 719.211 |
| kubernetes-v1.32.0 | extension | kujo find | 853.460 | 107.961 | 653.580 | 745.953 | 910.339 |
| kubernetes-v1.32.0 | extension | Kujo fd | 816.011 | 108.139 | 626.299 | 707.669 | 800.723 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 800.162 | 107.995 | 653.469 | 692.167 | 788.309 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 852.683 | 108.250 | 665.565 | 744.150 | 825.646 |
| kubernetes-v1.32.0 | extension | Blood bfd | 910.351 | 110.131 | 644.948 | 800.220 | 977.073 |
| kubernetes-v1.32.0 | regex | kujo find | 798.715 | 108.722 | 653.956 | 690.092 | 771.666 |
| kubernetes-v1.32.0 | regex | Kujo fd | 837.790 | 108.124 | 659.270 | 727.876 | 766.149 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 795.516 | 107.598 | 643.558 | 688.129 | 701.208 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 791.531 | 107.655 | 629.084 | 684.480 | 730.367 |
| kubernetes-v1.32.0 | regex | Blood bfd | 776.888 | 110.828 | 657.617 | 666.060 | 735.890 |
| kubernetes-v1.32.0 | metadata | kujo find | 994.784 | 237.429 | 677.936 | 756.477 | 831.423 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 949.080 | 236.113 | 621.713 | 711.267 | 743.357 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 920.814 | 238.948 | 660.583 | 679.024 | 768.675 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 948.871 | 238.173 | 642.646 | 707.844 | 722.281 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 993.511 | 244.354 | 660.616 | 753.156 | 797.629 |
| kubernetes-v1.32.0 | sorted | kujo find | 767.157 | 121.395 | 610.249 | 645.755 | 729.873 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 774.066 | 122.114 | 631.161 | 653.962 | 661.529 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 804.945 | 121.991 | 646.254 | 682.376 | 728.726 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 794.570 | 123.292 | 616.609 | 671.278 | 787.057 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 791.574 | 124.413 | 631.880 | 667.161 | 688.170 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 779.815 | 107.856 | 623.782 | 674.280 | 813.000 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 758.958 | 108.111 | 615.088 | 650.542 | 805.371 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 810.451 | 110.760 | 683.689 | 699.691 | 722.907 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 761.478 | 108.849 | 635.070 | 652.629 | 918.504 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 797.364 | 112.771 | 664.506 | 683.387 | 739.788 |
| kubernetes-v1.32.0 | first | kujo find | 6.209 | 2.141 | 3.984 | 4.083 | 4.280 |
| kubernetes-v1.32.0 | first | Kujo fd | 5.298 | 2.017 | 3.164 | 3.340 | 4.523 |
| kubernetes-v1.32.0 | first | Paired kujo find | 6.890 | 2.221 | 4.443 | 4.766 | 8.521 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.340 | 2.043 | 3.223 | 3.329 | 3.560 |
| kubernetes-v1.32.0 | first | Blood bfd | 7.773 | 2.536 | 5.179 | 5.194 | 5.758 |
| kubernetes-v1.32.0 | startup | kujo find | 4.948 | 1.867 | 2.978 | 3.008 | 4.427 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.909 | 1.759 | 2.836 | 3.188 | 6.270 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.306 | 1.914 | 3.112 | 3.382 | 3.516 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 4.719 | 1.837 | 2.772 | 2.882 | 3.138 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.062 | 2.171 | 4.320 | 4.700 | 6.082 |
| generated-wide-16384 | default | kujo find | 693.744 | 96.628 | 4.460 | 596.928 | 1804.016 |
| generated-wide-16384 | default | Kujo fd | 1039.026 | 96.570 | 843.730 | 941.522 | 1412.571 |
| generated-wide-16384 | default | Paired kujo find | 744.371 | 96.934 | 614.207 | 647.064 | 844.926 |
| generated-wide-16384 | default | Paired Kujo fd | 732.004 | 97.141 | 559.330 | 636.100 | 760.422 |
| generated-wide-16384 | default | Blood bfd | 833.730 | 100.685 | 590.465 | 733.891 | 1933.522 |
| generated-wide-16384 | all | kujo find | 677.823 | 97.401 | 533.055 | 580.559 | 644.339 |
| generated-wide-16384 | all | Kujo fd | 695.960 | 96.250 | 547.271 | 598.234 | 924.387 |
| generated-wide-16384 | all | Paired kujo find | 657.733 | 96.191 | 529.197 | 561.685 | 674.759 |
| generated-wide-16384 | all | Paired Kujo fd | 714.188 | 96.061 | 544.014 | 617.408 | 675.529 |
| generated-wide-16384 | all | Blood bfd | 633.876 | 99.865 | 507.741 | 534.003 | 692.073 |
| generated-wide-16384 | extension | kujo find | 664.184 | 96.833 | 528.400 | 567.418 | 709.376 |
| generated-wide-16384 | extension | Kujo fd | 669.290 | 95.867 | 497.048 | 571.271 | 639.486 |
| generated-wide-16384 | extension | Paired kujo find | 659.328 | 97.280 | 521.564 | 561.188 | 726.963 |
| generated-wide-16384 | extension | Paired Kujo fd | 666.912 | 97.534 | 539.547 | 567.982 | 859.022 |
| generated-wide-16384 | extension | Blood bfd | 705.629 | 99.141 | 591.288 | 606.488 | 1158.114 |
| generated-wide-16384 | traversal-only | kujo find | 686.686 | 95.793 | 554.557 | 592.982 | 717.314 |
| generated-wide-16384 | traversal-only | Kujo fd | 754.316 | 95.176 | 570.834 | 657.385 | 708.606 |
| generated-wide-16384 | traversal-only | Paired kujo find | 676.776 | 94.626 | 557.137 | 582.150 | 658.342 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 743.127 | 95.483 | 533.009 | 647.151 | 690.447 |
| generated-wide-16384 | traversal-only | Blood bfd | 731.358 | 98.925 | 577.451 | 634.042 | 1194.098 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.930 | 0.625 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.725 | 0.618 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.507 | 0.604 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.923 | 0.644 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.609 | 0.619 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.536 | 0.337 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.544 | 0.365 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.538 | 0.362 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.649 | 0.373 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.600 | 0.382 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.201 | 0.948 | 2.154 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.355 | 0.951 | 1.418 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.323 | 1.039 | 2.301 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.171 | 0.926 | 3.320 |
| source | bfd | cold | 8 | 7 | 30 | 3.301 | 1.043 | 4.755 |
| source | kujo | warm | 8 | 7 | 30 | 1.346 | 0.678 | 2.862 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.244 | 0.657 | 3.562 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.107 | 0.638 | 2.959 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.231 | 0.633 | 2.869 |
| source | bfd | warm | 8 | 7 | 30 | 1.178 | 0.603 | 4.249 |
| wide | kujo | cold | 1 | 0 | 8210 | 826.413 | 113.885 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 803.058 | 111.357 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 796.007 | 120.932 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 807.602 | 115.904 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 779.814 | 113.514 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 141.012 | 69.841 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 140.694 | 69.601 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 138.886 | 68.652 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 145.767 | 72.135 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 141.120 | 70.176 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 992.067 | 208.157 | 4.318 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 888.463 | 208.991 | 5.166 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 947.116 | 206.760 | 4.308 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1020.724 | 203.750 | 4.710 |
| wide | bfd | cold | 8 | 7 | 8198 | 963.738 | 203.341 | 7.990 |
| wide | kujo | warm | 8 | 7 | 8210 | 392.884 | 194.932 | 4.470 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 394.470 | 196.164 | 4.134 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 393.851 | 195.226 | 4.915 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 393.894 | 195.942 | 3.954 |
| wide | bfd | warm | 8 | 7 | 8198 | 395.559 | 196.211 | 6.590 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.659 | 2.411 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 4.142 | 2.319 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.769 | 2.158 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.417 | 2.363 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 3.123 | 2.210 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.546 | 0.663 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.557 | 0.629 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.539 | 0.634 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.610 | 0.663 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.571 | 0.619 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.220 | 2.617 | 2.135 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.551 | 2.696 | 2.428 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.657 | 2.513 | 2.316 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 5.352 | 2.668 | 5.340 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.538 | 2.829 | 4.610 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.062 | 0.845 | 5.616 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.140 | 1.024 | 2.942 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.161 | 1.057 | 2.796 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.051 | 0.855 | 5.333 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.170 | 0.941 | 4.225 |
| generated-default | kujo | cold | 1 | 0 | 314 | 38.324 | 17.954 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 30.159 | 19.496 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 35.389 | 17.943 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 30.901 | 19.669 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 28.934 | 18.766 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 6.686 | 3.065 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 6.687 | 3.103 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 7.343 | 3.486 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 7.530 | 3.539 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 7.163 | 3.126 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 54.172 | 38.186 | 100.414 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 56.423 | 40.072 | 102.831 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 59.979 | 37.433 | 152.757 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 56.877 | 36.076 | 104.623 |
| generated-default | bfd | cold | 8 | 7 | 314 | 54.277 | 40.659 | 95.253 |
| generated-default | kujo | warm | 8 | 7 | 314 | 13.108 | 6.228 | 59.935 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.441 | 6.293 | 61.118 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.499 | 6.373 | 60.843 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 13.183 | 6.359 | 62.225 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.654 | 6.379 | 57.644 |
