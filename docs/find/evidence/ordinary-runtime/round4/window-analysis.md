Of 24 previous losses, 17 now win. 7 still lose and 31 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.037290 | 0.018855 | 1.461000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.078717 | 0.031900 | 1.136000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | -3.124870 | 0.199434 | 8.317000 | -8 | 0 | -1480 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -2.682133 | 0.884072 | 8.132000 | -15 | 0 | -1848 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | 2.227105 | 1.920813 | 5.792000 | -10 | -1 | -968 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.149847 | 0.590054 | 1.129882 | 6.123000 | 1 | -1 | -1064 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | 0.656167 | 0.106409 | 10.280000 | -2 | -3 | -1344 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -0.970176 | 0.954226 | 1.504673 | 16.874000 | -5 | 0 | -960 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -4.832906 | 4.884824 | 3.856791 | 37.512000 | -13 | 0 | -1848 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -2.515478 | 4.432167 | 6.533146 | 38.302000 | -5 | 0 | -1456 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -14.820461 | 6.744892 | -0.553535 | 50.312000 | -6 | 0 | -1480 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -6.749025 | -5.866315 | 52.180000 | -13 | 0 | -1848 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -6.439494 | -2.113388 | 36.383000 | -14 | 0 | -1864 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.127492 | 0.791049 | 0.740014 | 22.885000 | 10 | -6 | -984 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | -3.211755 | 0.744371 | 51.503000 | 61 | 16 | -1352 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | -3.382514 | -2.515544 | 50.528000 | 60 | 11 | -1352 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 8 | -2.749690 | 1.750632 | -0.461411 | 67.909000 | 27 | 18 | -1800 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -0.015736 | 0.379497 | 0.921583 | 49.227000 | 54 | 0 | -1368 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | -27.375749 | -0.202087 | 741.347000 | -99 | -26 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | -26.325656 | 0.579243 | 743.109000 | -109 | -25 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.087683 | 0.008666 | 0.894000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -13.193998 | 13.251789 | 15.847658 | 259.208000 | -17 | 0 | -2048 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | -9.531286 | 15.910301 | 240.615000 | -7 | 0 | -1480 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -27.567937 | -32.630514 | 234.338000 | -15 | -1 | -1864 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -1.843498 | 16.075759 | 12.601252 | 295.162000 | -45 | -2 | -1352 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -1.704468 | 2.548255 | -0.711986 | 295.240000 | -44 | 4 | -1800 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -3.192611 | 4.382655 | -0.582081 | 301.014000 | -44 | -27 | -1368 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -3.670941 | 5.259654 | 0.658224 | 298.881000 | -52 | -25 | -1816 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -1.281464 | 15.957876 | 2.993668 | 342.167000 | -29 | -14 | -1352 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -4.142767 | 4.029642 | -3.249679 | 344.493000 | -44 | -8 | -1800 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -1.716727 | 10.994991 | 4.357489 | 302.821000 | -25 | 7 | -1368 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -4.363665 | 4.890152 | 0.376087 | 301.069000 | -44 | -4 | -1816 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -15.693430 | 6.332388 | 11.761432 | 202.116000 | 8 | 0 | 1400 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -8.629735 | 11.923724 | 15.004650 | 198.759000 | 0 | 1 | 600 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | 14.811225 | -3.571313 | 177.839000 | -6 | 0 | -1480 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | 3.438798 | -1.789388 | 177.041000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -14.089490 | 32.298661 | 15.204289 | 188.124000 | -5 | 0 | -1456 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -81.020736 | 3.928966 | -4.920476 | 333.596000 | -10 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | 23.689491 | 22.083272 | 209.966000 | -6 | -1 | -1480 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | 1.871995 | -17.111661 | 192.764000 | -12 | -1 | -1848 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | 3.348842 | 9.946358 | 256.133000 | -26 | -9 | 1376 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -4.126065 | 0.459579 | 257.223000 | -32 | -11 | 576 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -18.549872 | -12.040611 | 226.105000 | -40 | -5 | -1816 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -5.376564 | 14.107027 | 12.998323 | 444.960000 | -34 | -34 | -1072 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -5.631414 | 7.778004 | -5.436684 | 442.164000 | -39 | -36 | -1520 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -13.635036 | -2.644511 | 245.530000 | -39 | -28 | -1800 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | -0.752993 | 0.922596 | 2.860424 | 226.207000 | -13 | -9 | -1368 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -17.066152 | 12.448925 | 160.998000 | -18 | 0 | -2048 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.967445 | 4.897158 | -0.535933 | 155.090000 | -13 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -2.786190 | 19.833336 | 15.706501 | 151.548000 | -6 | 0 | -1488 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -3.692460 | 3.725600 | 5.114421 | 148.281000 | -14 | 0 | -1864 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -5.908641 | 2.077517 | 3.591916 | 193.799000 | -36 | -29 | -1352 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -5.378509 | 2.198500 | 14.112329 | 193.334000 | -25 | -11 | -1352 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -5.721555 | 3.569284 | 5.916604 | 193.213000 | -19 | -18 | -1368 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -6.716864 | 0.670794 | -3.386983 | 192.260000 | -33 | -20 | -1816 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 13.741 | 3.935 | 9.537 | 9.832 | 10.525 |
| kujo-source | default | Kujo fd | 13.397 | 3.653 | 8.474 | 9.706 | 12.665 |
| kujo-source | default | Paired kujo find | 14.074 | 3.819 | 9.876 | 10.255 | 10.366 |
| kujo-source | default | Paired Kujo fd | 12.714 | 3.597 | 8.820 | 8.905 | 9.959 |
| kujo-source | default | Blood bfd | 14.337 | 3.978 | 10.214 | 10.359 | 11.138 |
| kujo-source | all | kujo find | 9.899 | 2.909 | 6.906 | 6.965 | 7.798 |
| kujo-source | all | Kujo fd | 9.404 | 2.718 | 6.231 | 6.658 | 8.632 |
| kujo-source | all | Paired kujo find | 9.452 | 2.832 | 6.605 | 6.673 | 10.989 |
| kujo-source | all | Paired Kujo fd | 8.965 | 2.799 | 5.706 | 6.318 | 6.385 |
| kujo-source | all | Blood bfd | 11.680 | 3.278 | 8.190 | 8.365 | 8.704 |
| kujo-source | extension | kujo find | 10.074 | 2.983 | 7.038 | 7.095 | 9.393 |
| kujo-source | extension | Kujo fd | 9.963 | 2.770 | 6.311 | 7.181 | 8.662 |
| kujo-source | extension | Paired kujo find | 10.526 | 2.896 | 7.397 | 7.630 | 8.964 |
| kujo-source | extension | Paired Kujo fd | 8.743 | 2.697 | 5.914 | 5.994 | 6.302 |
| kujo-source | extension | Blood bfd | 11.184 | 3.176 | 7.929 | 7.969 | 8.052 |
| kujo-source | regex | kujo find | 10.431 | 2.762 | 7.428 | 7.625 | 7.943 |
| kujo-source | regex | Kujo fd | 8.174 | 2.496 | 5.531 | 5.678 | 5.982 |
| kujo-source | regex | Paired kujo find | 10.620 | 2.866 | 6.903 | 7.685 | 9.334 |
| kujo-source | regex | Paired Kujo fd | 8.629 | 2.645 | 5.560 | 5.926 | 6.452 |
| kujo-source | regex | Blood bfd | 12.097 | 3.435 | 7.802 | 8.662 | 8.839 |
| kujo-source | metadata | kujo find | 10.757 | 3.867 | 6.633 | 6.916 | 6.980 |
| kujo-source | metadata | Kujo fd | 9.998 | 3.712 | 6.084 | 6.299 | 6.351 |
| kujo-source | metadata | Paired kujo find | 11.242 | 3.901 | 6.992 | 7.341 | 7.950 |
| kujo-source | metadata | Paired Kujo fd | 9.800 | 3.626 | 5.754 | 6.174 | 7.153 |
| kujo-source | metadata | Blood bfd | 12.086 | 4.221 | 7.750 | 7.931 | 8.303 |
| kujo-source | sorted | kujo find | 18.190 | 8.317 | 9.406 | 9.689 | 9.906 |
| kujo-source | sorted | Kujo fd | 18.633 | 8.132 | 9.568 | 10.718 | 12.396 |
| kujo-source | sorted | Paired kujo find | 17.991 | 8.185 | 9.098 | 9.806 | 9.852 |
| kujo-source | sorted | Paired Kujo fd | 17.749 | 7.971 | 9.639 | 9.793 | 9.864 |
| kujo-source | sorted | Blood bfd | 21.315 | 9.288 | 9.241 | 11.637 | 12.083 |
| kujo-source | traversal-only | kujo find | 9.921 | 2.834 | 7.068 | 7.209 | 8.019 |
| kujo-source | traversal-only | Kujo fd | 8.619 | 2.550 | 5.872 | 6.053 | 6.148 |
| kujo-source | traversal-only | Paired kujo find | 9.671 | 2.858 | 6.541 | 6.781 | 7.855 |
| kujo-source | traversal-only | Paired Kujo fd | 8.478 | 2.631 | 5.608 | 5.885 | 6.551 |
| kujo-source | traversal-only | Blood bfd | 12.435 | 3.338 | 8.109 | 9.162 | 10.696 |
| kujo-source | first | kujo find | 7.655 | 2.314 | 5.260 | 5.349 | 6.125 |
| kujo-source | first | Kujo fd | 6.465 | 2.153 | 4.109 | 4.349 | 4.366 |
| kujo-source | first | Paired kujo find | 7.263 | 2.352 | 4.835 | 4.977 | 5.421 |
| kujo-source | first | Paired Kujo fd | 6.224 | 2.090 | 3.911 | 4.167 | 4.481 |
| kujo-source | first | Blood bfd | 9.459 | 2.843 | 6.506 | 6.563 | 8.119 |
| kujo-source | startup | kujo find | 6.643 | 2.062 | 4.293 | 4.644 | 6.218 |
| kujo-source | startup | Kujo fd | 5.374 | 1.941 | 3.395 | 3.473 | 3.997 |
| kujo-source | startup | Paired kujo find | 6.048 | 1.997 | 4.010 | 4.083 | 6.062 |
| kujo-source | startup | Paired Kujo fd | 5.502 | 1.905 | 3.494 | 3.597 | 3.728 |
| kujo-source | startup | Blood bfd | 8.028 | 2.453 | 5.452 | 5.575 | 5.744 |
| generated-30000 | default | kujo find | 58.709 | 16.874 | 39.790 | 41.749 | 41.887 |
| generated-30000 | default | Kujo fd | 56.413 | 16.524 | 37.005 | 39.808 | 42.875 |
| generated-30000 | default | Paired kujo find | 57.204 | 16.632 | 39.601 | 40.572 | 44.585 |
| generated-30000 | default | Paired Kujo fd | 54.414 | 16.378 | 37.119 | 38.356 | 40.939 |
| generated-30000 | default | Blood bfd | 57.755 | 17.451 | 38.986 | 40.304 | 40.695 |
| generated-30000 | all | kujo find | 120.400 | 36.607 | 83.372 | 83.722 | 85.926 |
| generated-30000 | all | Kujo fd | 122.174 | 38.803 | 81.870 | 83.371 | 84.536 |
| generated-30000 | all | Paired kujo find | 125.510 | 36.856 | 83.373 | 88.767 | 96.658 |
| generated-30000 | all | Paired Kujo fd | 112.949 | 37.882 | 74.454 | 76.571 | 82.794 |
| generated-30000 | all | Blood bfd | 124.461 | 39.673 | 82.569 | 86.358 | 89.697 |
| generated-30000 | extension | kujo find | 122.360 | 36.636 | 84.188 | 85.143 | 89.213 |
| generated-30000 | extension | Kujo fd | 127.483 | 37.512 | 86.827 | 90.950 | 94.647 |
| generated-30000 | extension | Paired kujo find | 122.474 | 37.677 | 82.532 | 84.067 | 85.372 |
| generated-30000 | extension | Paired Kujo fd | 123.627 | 37.862 | 77.990 | 85.765 | 90.856 |
| generated-30000 | extension | Blood bfd | 122.599 | 38.533 | 82.170 | 83.302 | 89.857 |
| generated-30000 | regex | kujo find | 127.919 | 38.302 | 84.402 | 90.804 | 96.213 |
| generated-30000 | regex | Kujo fd | 121.696 | 38.179 | 79.278 | 83.404 | 84.489 |
| generated-30000 | regex | Paired kujo find | 121.386 | 37.151 | 80.671 | 85.301 | 92.075 |
| generated-30000 | regex | Paired Kujo fd | 117.841 | 36.372 | 75.936 | 81.001 | 81.469 |
| generated-30000 | regex | Blood bfd | 123.487 | 40.600 | 81.757 | 83.198 | 86.372 |
| generated-30000 | metadata | kujo find | 334.421 | 238.360 | 85.481 | 96.868 | 96.977 |
| generated-30000 | metadata | Kujo fd | 331.591 | 239.431 | 91.767 | 92.160 | 111.257 |
| generated-30000 | metadata | Paired kujo find | 338.216 | 239.380 | 86.237 | 98.477 | 113.060 |
| generated-30000 | metadata | Paired Kujo fd | 343.934 | 239.685 | 94.684 | 102.996 | 118.067 |
| generated-30000 | metadata | Blood bfd | 338.791 | 245.022 | 86.695 | 95.111 | 102.990 |
| generated-30000 | sorted | kujo find | 145.255 | 50.312 | 94.657 | 94.943 | 98.016 |
| generated-30000 | sorted | Kujo fd | 131.761 | 52.180 | 79.253 | 81.724 | 85.420 |
| generated-30000 | sorted | Paired kujo find | 145.809 | 52.910 | 84.159 | 92.372 | 100.083 |
| generated-30000 | sorted | Paired Kujo fd | 137.628 | 52.172 | 78.821 | 87.339 | 90.568 |
| generated-30000 | sorted | Blood bfd | 138.511 | 52.696 | 84.011 | 85.815 | 88.149 |
| generated-30000 | traversal-only | kujo find | 118.615 | 36.513 | 79.226 | 82.102 | 90.227 |
| generated-30000 | traversal-only | Kujo fd | 117.300 | 36.383 | 80.917 | 81.907 | 85.956 |
| generated-30000 | traversal-only | Paired kujo find | 117.409 | 35.844 | 80.101 | 82.058 | 91.904 |
| generated-30000 | traversal-only | Paired Kujo fd | 119.414 | 34.903 | 77.089 | 84.713 | 88.990 |
| generated-30000 | traversal-only | Blood bfd | 123.740 | 38.547 | 84.259 | 85.227 | 97.946 |
| generated-30000 | first | kujo find | 7.570 | 2.304 | 5.131 | 5.226 | 5.601 |
| generated-30000 | first | Kujo fd | 6.524 | 2.118 | 4.179 | 4.461 | 4.501 |
| generated-30000 | first | Paired kujo find | 7.892 | 2.292 | 4.854 | 5.496 | 5.686 |
| generated-30000 | first | Paired Kujo fd | 6.873 | 2.257 | 4.288 | 4.605 | 4.622 |
| generated-30000 | first | Blood bfd | 9.716 | 2.729 | 6.741 | 6.987 | 7.115 |
| generated-30000 | startup | kujo find | 6.132 | 2.056 | 3.849 | 3.976 | 4.422 |
| generated-30000 | startup | Kujo fd | 6.295 | 1.909 | 3.701 | 4.374 | 4.412 |
| generated-30000 | startup | Paired kujo find | 5.666 | 1.916 | 3.567 | 3.782 | 4.024 |
| generated-30000 | startup | Paired Kujo fd | 5.516 | 1.851 | 3.151 | 3.651 | 4.260 |
| generated-30000 | startup | Blood bfd | 8.281 | 2.513 | 5.634 | 5.768 | 5.947 |
| linux-6.12 | default | kujo find | 1056.796 | 245.980 | 794.935 | 803.667 | 814.102 |
| linux-6.12 | default | Kujo fd | 1076.088 | 259.208 | 787.324 | 816.880 | 838.219 |
| linux-6.12 | default | Paired kujo find | 1085.795 | 242.458 | 779.298 | 819.579 | 924.251 |
| linux-6.12 | default | Paired Kujo fd | 1060.241 | 253.061 | 776.550 | 807.180 | 826.424 |
| linux-6.12 | default | Blood bfd | 1062.836 | 249.522 | 798.037 | 812.462 | 974.759 |
| linux-6.12 | all | kujo find | 1044.742 | 240.615 | 784.789 | 804.127 | 822.866 |
| linux-6.12 | all | Kujo fd | 1030.940 | 242.494 | 775.194 | 787.560 | 810.877 |
| linux-6.12 | all | Paired kujo find | 1028.831 | 240.949 | 771.078 | 786.567 | 843.977 |
| linux-6.12 | all | Paired Kujo fd | 1055.765 | 245.472 | 786.533 | 810.293 | 825.876 |
| linux-6.12 | all | Blood bfd | 1054.273 | 243.350 | 796.622 | 809.984 | 818.483 |
| linux-6.12 | extension | kujo find | 1000.693 | 239.522 | 759.195 | 765.615 | 769.893 |
| linux-6.12 | extension | Kujo fd | 1008.719 | 231.205 | 765.920 | 781.115 | 793.356 |
| linux-6.12 | extension | Paired kujo find | 1018.061 | 236.875 | 769.193 | 781.208 | 811.226 |
| linux-6.12 | extension | Paired Kujo fd | 1022.041 | 229.826 | 761.917 | 788.265 | 816.445 |
| linux-6.12 | extension | Blood bfd | 1018.058 | 234.884 | 751.156 | 787.251 | 788.284 |
| linux-6.12 | regex | kujo find | 1025.813 | 231.447 | 761.978 | 779.925 | 799.835 |
| linux-6.12 | regex | Kujo fd | 1002.663 | 234.338 | 763.321 | 769.277 | 800.804 |
| linux-6.12 | regex | Paired kujo find | 1029.385 | 232.572 | 752.204 | 796.813 | 840.770 |
| linux-6.12 | regex | Paired Kujo fd | 1035.294 | 236.221 | 760.734 | 797.634 | 812.081 |
| linux-6.12 | regex | Blood bfd | 1030.231 | 252.639 | 773.805 | 779.852 | 842.785 |
| linux-6.12 | metadata | kujo find | 1569.854 | 753.312 | 799.565 | 816.542 | 840.895 |
| linux-6.12 | metadata | Kujo fd | 1575.474 | 755.632 | 797.624 | 819.842 | 883.345 |
| linux-6.12 | metadata | Paired kujo find | 1591.329 | 755.286 | 805.036 | 832.865 | 843.777 |
| linux-6.12 | metadata | Paired Kujo fd | 1573.897 | 761.827 | 790.300 | 825.896 | 843.498 |
| linux-6.12 | metadata | Blood bfd | 1599.912 | 776.851 | 801.081 | 820.205 | 845.029 |
| linux-6.12 | sorted | kujo find | 1054.353 | 269.245 | 747.266 | 780.240 | 809.436 |
| linux-6.12 | sorted | Kujo fd | 1030.007 | 264.247 | 756.272 | 772.572 | 782.881 |
| linux-6.12 | sorted | Paired kujo find | 1067.303 | 269.249 | 769.705 | 798.054 | 803.881 |
| linux-6.12 | sorted | Paired Kujo fd | 1048.584 | 273.179 | 761.892 | 773.029 | 788.111 |
| linux-6.12 | sorted | Blood bfd | 1057.279 | 265.047 | 772.614 | 792.560 | 801.835 |
| linux-6.12 | traversal-only | kujo find | 1036.236 | 231.501 | 775.395 | 804.615 | 842.425 |
| linux-6.12 | traversal-only | Kujo fd | 1049.381 | 245.032 | 773.700 | 795.381 | 831.556 |
| linux-6.12 | traversal-only | Paired kujo find | 1030.453 | 235.486 | 773.254 | 791.342 | 822.258 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1035.733 | 231.352 | 783.967 | 795.153 | 804.984 |
| linux-6.12 | traversal-only | Blood bfd | 1053.515 | 238.241 | 782.796 | 807.960 | 845.670 |
| linux-6.12 | first | kujo find | 7.921 | 2.424 | 5.348 | 5.478 | 6.208 |
| linux-6.12 | first | Kujo fd | 6.997 | 2.136 | 4.520 | 4.897 | 5.455 |
| linux-6.12 | first | Paired kujo find | 8.333 | 2.346 | 5.265 | 5.987 | 8.479 |
| linux-6.12 | first | Paired Kujo fd | 6.742 | 2.151 | 4.280 | 4.551 | 9.629 |
| linux-6.12 | first | Blood bfd | 9.992 | 2.786 | 6.999 | 7.206 | 7.793 |
| linux-6.12 | startup | kujo find | 6.010 | 2.064 | 3.862 | 4.008 | 4.188 |
| linux-6.12 | startup | Kujo fd | 5.704 | 1.884 | 3.592 | 3.838 | 4.052 |
| linux-6.12 | startup | Paired kujo find | 5.855 | 1.971 | 3.687 | 3.884 | 5.913 |
| linux-6.12 | startup | Paired Kujo fd | 6.094 | 1.918 | 3.637 | 4.174 | 4.937 |
| linux-6.12 | startup | Blood bfd | 8.166 | 2.441 | 5.650 | 5.803 | 9.414 |
| kubernetes-v1.32.0 | default | kujo find | 909.251 | 202.116 | 686.083 | 712.041 | 719.153 |
| kubernetes-v1.32.0 | default | Kujo fd | 914.843 | 198.759 | 690.595 | 719.685 | 728.836 |
| kubernetes-v1.32.0 | default | Paired kujo find | 897.490 | 198.312 | 685.823 | 697.716 | 703.803 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 899.838 | 201.956 | 671.097 | 702.896 | 715.509 |
| kubernetes-v1.32.0 | default | Blood bfd | 902.919 | 203.803 | 673.763 | 694.667 | 701.523 |
| kubernetes-v1.32.0 | all | kujo find | 888.534 | 177.839 | 686.866 | 710.695 | 722.188 |
| kubernetes-v1.32.0 | all | Kujo fd | 877.162 | 177.041 | 682.060 | 701.027 | 741.783 |
| kubernetes-v1.32.0 | all | Paired kujo find | 892.106 | 186.196 | 673.635 | 704.113 | 711.986 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 878.951 | 188.862 | 676.082 | 705.339 | 708.188 |
| kubernetes-v1.32.0 | all | Blood bfd | 873.723 | 189.238 | 662.146 | 688.769 | 720.878 |
| kubernetes-v1.32.0 | extension | kujo find | 874.161 | 176.862 | 694.018 | 700.889 | 728.594 |
| kubernetes-v1.32.0 | extension | Kujo fd | 860.529 | 178.260 | 659.830 | 682.269 | 718.120 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 891.880 | 176.466 | 673.474 | 715.414 | 746.792 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 887.950 | 179.936 | 674.798 | 701.886 | 718.526 |
| kubernetes-v1.32.0 | extension | Blood bfd | 874.797 | 178.850 | 684.032 | 695.582 | 713.972 |
| kubernetes-v1.32.0 | regex | kujo find | 902.249 | 188.124 | 680.515 | 707.363 | 741.038 |
| kubernetes-v1.32.0 | regex | Kujo fd | 861.201 | 181.714 | 667.420 | 683.967 | 721.241 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 887.045 | 186.493 | 685.381 | 698.574 | 707.897 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 895.117 | 177.374 | 689.258 | 720.061 | 740.748 |
| kubernetes-v1.32.0 | regex | Blood bfd | 869.951 | 184.204 | 679.909 | 685.747 | 692.512 |
| kubernetes-v1.32.0 | metadata | kujo find | 1030.005 | 336.923 | 692.003 | 694.615 | 706.736 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1039.637 | 333.596 | 703.257 | 706.616 | 722.661 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1041.449 | 331.115 | 682.476 | 702.393 | 733.766 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1044.558 | 331.784 | 702.292 | 714.687 | 771.239 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1035.708 | 335.087 | 680.253 | 700.637 | 728.901 |
| kubernetes-v1.32.0 | sorted | kujo find | 918.903 | 209.966 | 692.665 | 708.937 | 729.498 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 897.085 | 192.764 | 691.650 | 705.859 | 747.439 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 896.820 | 206.423 | 687.245 | 688.499 | 718.811 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 914.197 | 201.235 | 685.194 | 714.127 | 738.047 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 895.213 | 202.582 | 668.169 | 690.640 | 721.020 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 873.962 | 180.356 | 668.612 | 701.845 | 715.623 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 853.313 | 181.546 | 658.548 | 682.381 | 696.804 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 872.815 | 186.313 | 683.894 | 690.620 | 716.315 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 868.289 | 177.765 | 668.747 | 690.524 | 708.435 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 884.616 | 184.246 | 675.762 | 711.140 | 754.335 |
| kubernetes-v1.32.0 | first | kujo find | 8.265 | 2.380 | 5.362 | 5.908 | 8.459 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.197 | 2.238 | 4.736 | 5.011 | 8.439 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.894 | 2.369 | 5.401 | 5.530 | 6.275 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.403 | 2.249 | 4.944 | 5.062 | 5.565 |
| kubernetes-v1.32.0 | first | Blood bfd | 10.300 | 2.794 | 6.848 | 7.588 | 7.735 |
| kubernetes-v1.32.0 | startup | kujo find | 7.078 | 2.091 | 4.220 | 4.987 | 5.856 |
| kubernetes-v1.32.0 | startup | Kujo fd | 7.350 | 1.947 | 4.013 | 5.416 | 6.967 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.369 | 2.065 | 4.042 | 4.272 | 5.130 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 12.791 | 2.038 | 3.971 | 10.709 | 18.135 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.618 | 2.556 | 5.986 | 6.146 | 7.152 |
| generated-wide-16384 | default | kujo find | 677.999 | 160.032 | 5.623 | 522.415 | 551.524 |
| generated-wide-16384 | default | Kujo fd | 694.847 | 160.998 | 522.907 | 544.688 | 545.402 |
| generated-wide-16384 | default | Paired kujo find | 682.367 | 154.427 | 520.240 | 528.085 | 547.205 |
| generated-wide-16384 | default | Paired Kujo fd | 682.398 | 154.576 | 511.762 | 526.075 | 591.514 |
| generated-wide-16384 | default | Blood bfd | 711.913 | 162.689 | 537.304 | 543.427 | 575.496 |
| generated-wide-16384 | all | kujo find | 686.139 | 157.566 | 524.466 | 528.473 | 534.613 |
| generated-wide-16384 | all | Kujo fd | 695.709 | 150.221 | 523.533 | 548.277 | 558.639 |
| generated-wide-16384 | all | Paired kujo find | 686.815 | 153.833 | 526.737 | 531.230 | 547.911 |
| generated-wide-16384 | all | Paired Kujo fd | 667.406 | 148.047 | 516.495 | 519.984 | 536.549 |
| generated-wide-16384 | all | Blood bfd | 708.295 | 157.224 | 524.751 | 546.871 | 551.518 |
| generated-wide-16384 | extension | kujo find | 681.933 | 159.175 | 514.270 | 521.319 | 576.850 |
| generated-wide-16384 | extension | Kujo fd | 691.950 | 155.090 | 521.550 | 533.878 | 539.329 |
| generated-wide-16384 | extension | Paired kujo find | 686.090 | 159.071 | 523.602 | 528.501 | 549.161 |
| generated-wide-16384 | extension | Paired Kujo fd | 692.486 | 159.874 | 527.016 | 533.894 | 572.614 |
| generated-wide-16384 | extension | Blood bfd | 687.053 | 155.683 | 510.542 | 525.740 | 562.053 |
| generated-wide-16384 | traversal-only | kujo find | 700.089 | 151.548 | 543.345 | 548.258 | 569.114 |
| generated-wide-16384 | traversal-only | Kujo fd | 683.981 | 148.281 | 530.088 | 536.393 | 563.594 |
| generated-wide-16384 | traversal-only | Paired kujo find | 684.382 | 150.906 | 514.335 | 531.065 | 550.104 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 678.867 | 152.577 | 516.664 | 530.084 | 543.842 |
| generated-wide-16384 | traversal-only | Blood bfd | 680.255 | 158.601 | 507.587 | 521.867 | 558.687 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.897 | 0.877 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.829 | 0.818 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.998 | 0.926 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.100 | 0.899 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 3.174 | 0.836 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.839 | 0.526 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.644 | 0.401 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.787 | 0.459 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.654 | 0.414 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.642 | 0.386 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.680 | 1.071 | 6.256 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.706 | 1.290 | 1.790 |
| source | kujo-fd | cold | 8 | 7 | 30 | 6.406 | 3.212 | 3.718 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.631 | 1.210 | 3.467 |
| source | bfd | cold | 8 | 7 | 30 | 3.546 | 1.394 | 6.351 |
| source | kujo | warm | 8 | 7 | 30 | 2.474 | 0.927 | 6.304 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.504 | 0.882 | 3.590 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.495 | 0.832 | 5.782 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.489 | 0.754 | 2.503 |
| source | bfd | warm | 8 | 7 | 30 | 1.395 | 0.821 | 4.807 |
| wide | kujo | cold | 1 | 0 | 8198 | 834.753 | 158.957 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 826.982 | 152.815 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8198 | 815.879 | 150.647 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 861.680 | 156.729 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 849.621 | 154.549 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8198 | 172.815 | 87.726 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 171.162 | 86.585 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8198 | 169.729 | 84.795 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 169.404 | 85.608 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 164.344 | 82.951 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8198 | 1046.501 | 258.198 | 5.876 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1076.969 | 269.756 | 4.867 |
| wide | kujo-fd | cold | 8 | 7 | 8198 | 1096.644 | 278.555 | 3.969 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1033.830 | 269.700 | 5.140 |
| wide | bfd | cold | 8 | 7 | 8198 | 1049.803 | 265.539 | 10.797 |
| wide | kujo | warm | 8 | 7 | 8198 | 487.556 | 242.952 | 5.012 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 497.085 | 248.472 | 5.003 |
| wide | kujo-fd | warm | 8 | 7 | 8198 | 490.395 | 244.496 | 5.203 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 503.911 | 250.891 | 5.374 |
| wide | bfd | warm | 8 | 7 | 8198 | 491.473 | 250.587 | 6.485 |
| source-default | kujo | cold | 1 | 0 | 30 | 4.272 | 2.627 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.621 | 2.683 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.531 | 2.638 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.866 | 2.681 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 4.052 | 2.612 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.630 | 0.809 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.665 | 0.730 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.646 | 0.781 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.629 | 0.750 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.685 | 0.717 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.595 | 2.981 | 3.011 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.517 | 3.066 | 4.953 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 4.065 | 3.198 | 2.825 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.675 | 3.189 | 3.977 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.404 | 3.469 | 7.458 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.496 | 1.289 | 3.464 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.378 | 1.311 | 4.635 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.538 | 1.171 | 3.132 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 2.017 | 1.756 | 5.306 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.302 | 1.165 | 4.614 |
| generated-default | kujo | cold | 1 | 0 | 314 | 33.354 | 30.033 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 31.631 | 28.276 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 33.739 | 26.139 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 34.204 | 27.959 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 31.740 | 31.168 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 9.824 | 4.644 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.292 | 3.813 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.269 | 3.792 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.198 | 3.839 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.318 | 3.616 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 44.134 | 34.396 | 118.038 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 65.325 | 39.779 | 123.668 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 41.652 | 33.113 | 109.761 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 45.326 | 35.789 | 124.947 |
| generated-default | bfd | cold | 8 | 7 | 314 | 43.581 | 34.440 | 119.350 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.626 | 7.722 | 66.255 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 16.601 | 7.669 | 76.075 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.165 | 7.939 | 73.276 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 16.818 | 8.316 | 74.515 |
| generated-default | bfd | warm | 8 | 7 | 314 | 18.262 | 8.483 | 59.362 |
