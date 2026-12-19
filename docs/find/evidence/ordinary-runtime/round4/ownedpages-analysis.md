Of 24 previous losses, 19 now win. 5 still lose and 24 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | 0.007493 | 0.076283 | 1.427000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.116919 | -0.013094 | 1.071000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.433278 | 0.123300 | 0.033843 | 2.801000 | 8 | -2 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.446037 | 0.058328 | 0.044793 | 2.774000 | 12 | -2 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | -1.633552 | -0.931623 | 7.988000 | -8 | 0 | -1480 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -1.778383 | 0.050914 | 7.866000 | -14 | 0 | -1840 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | -0.732529 | 0.442581 | 5.799000 | -2 | -2 | -968 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | -0.478247 | -0.393185 | 10.118000 | -4 | 1 | -1352 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -1.053254 | 2.625093 | 1.156666 | 36.005000 | -6 | 0 | -1464 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -4.832906 | 1.101236 | 2.498698 | 36.101000 | -13 | 0 | -1848 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -2.283243 | 4.699109 | 51.589000 | -13 | 0 | -1848 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -10.042184 | -3.834521 | 35.087000 | -14 | 0 | -1864 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | 0.502868 | -0.171661 | 52.597000 | 62 | -8 | -1360 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | -0.572106 | -2.969447 | 51.214000 | 53 | 0 | -1360 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -0.015736 | 0.382204 | 0.074049 | 50.119000 | 67 | 0 | -1376 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | -25.747682 | -0.215606 | 740.013000 | -117 | -47 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | -26.575576 | 0.305260 | 737.353000 | -96 | -23 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.081392 | -0.017903 | 0.885000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 1 | -1.701734 | 0.119924 | 0.606373 | 45.879000 | 0 | 1 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -13.193998 | 15.129867 | 3.229059 | 260.916000 | -19 | 0 | -2048 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | 9.381718 | 21.383798 | 244.065000 | -8 | -1 | -1488 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -6.187464 | 4.158372 | 46.871550 | 250.958000 | -14 | -1 | -1848 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -3.182178 | 14.099504 | 11.007762 | 232.325000 | -7 | 0 | -1464 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -13.537515 | 15.941401 | 12.277237 | 230.826000 | -13 | 0 | -1848 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -13.525646 | 16.722733 | 26.324268 | 246.559000 | -7 | 0 | -1464 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -9.043123 | -15.727546 | 240.796000 | -15 | 0 | -1864 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | -4.674172 | 9.508784 | 1.950596 | 321.946000 | -47 | 17 | -2072 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -3.192611 | 1.500303 | -8.634334 | 303.126000 | -54 | -3 | -1376 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | -14.430075 | 6.157042 | 180.203000 | -7 | -1 | -1488 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | 1.935037 | 18.345981 | 193.499000 | -13 | -1 | -1848 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -35.933268 | 0.211303 | 6.527709 | 183.737000 | -5 | 0 | -1464 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -106.786839 | 5.109632 | -15.237000 | 337.950000 | -3 | 1 | -1208 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -81.020736 | 0.125474 | -10.244963 | 328.673000 | -10 | 1 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | 6.847533 | 9.434854 | 204.997000 | -6 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | -9.087320 | -12.928775 | 193.456000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -27.590557 | 0.910182 | -4.228124 | 182.865000 | -7 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -23.082079 | 6.599841 | 6.562440 | 180.634000 | -14 | 1 | -1864 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | -0.420617 | 5.059010 | 257.362000 | -25 | -19 | 1368 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -13.826086 | -12.188549 | 254.407000 | -27 | -15 | 576 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -0.786890 | 7.597441 | 4.991283 | 225.699000 | -20 | 1 | -1376 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -6.628722 | -7.886752 | 224.857000 | -36 | -8 | -1816 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -5.376564 | 0.889801 | -0.600759 | 443.289000 | -29 | -53 | -1080 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -1.801721 | 5.581847 | -4.410528 | 247.212000 | -31 | 2 | -1360 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -8.498523 | -7.892995 | 243.011000 | -41 | -3 | -1800 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -15.851689 | -25.312789 | 149.975000 | -18 | 0 | -2048 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -2.628010 | 20.625066 | 19.190793 | 151.677000 | -6 | 0 | -1464 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.967445 | 1.833410 | 7.124909 | 150.102000 | -13 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -3.692460 | 19.743467 | 30.680129 | 155.317000 | -14 | 0 | -1864 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 16.851 | 3.768 | 13.069 | 13.083 | 15.461 |
| kujo-source | default | Kujo fd | 15.615 | 3.528 | 11.755 | 11.888 | 12.301 |
| kujo-source | default | Paired kujo find | 16.911 | 3.819 | 13.092 | 13.098 | 14.622 |
| kujo-source | default | Paired Kujo fd | 15.810 | 3.577 | 11.685 | 12.111 | 12.878 |
| kujo-source | default | Blood bfd | 19.878 | 4.189 | 13.698 | 15.845 | 17.476 |
| kujo-source | all | kujo find | 13.199 | 2.811 | 9.810 | 10.212 | 10.388 |
| kujo-source | all | Kujo fd | 11.183 | 2.766 | 7.772 | 8.417 | 8.452 |
| kujo-source | all | Paired kujo find | 12.183 | 2.881 | 9.228 | 9.302 | 9.533 |
| kujo-source | all | Paired Kujo fd | 10.749 | 2.686 | 7.925 | 8.027 | 8.111 |
| kujo-source | all | Blood bfd | 15.094 | 3.311 | 11.306 | 11.784 | 15.830 |
| kujo-source | extension | kujo find | 13.203 | 2.878 | 10.054 | 10.156 | 14.764 |
| kujo-source | extension | Kujo fd | 10.690 | 2.758 | 7.737 | 7.999 | 20.564 |
| kujo-source | extension | Paired kujo find | 13.111 | 2.905 | 10.078 | 10.205 | 10.223 |
| kujo-source | extension | Paired Kujo fd | 12.708 | 2.749 | 8.469 | 9.959 | 10.326 |
| kujo-source | extension | Blood bfd | 15.237 | 3.379 | 11.443 | 11.729 | 11.949 |
| kujo-source | regex | kujo find | 12.877 | 2.858 | 9.747 | 9.924 | 10.229 |
| kujo-source | regex | Kujo fd | 11.325 | 2.670 | 7.887 | 8.645 | 9.833 |
| kujo-source | regex | Paired kujo find | 12.021 | 2.812 | 9.007 | 9.027 | 9.336 |
| kujo-source | regex | Paired Kujo fd | 10.813 | 2.576 | 7.800 | 8.237 | 8.303 |
| kujo-source | regex | Blood bfd | 14.796 | 3.288 | 11.413 | 11.508 | 11.835 |
| kujo-source | metadata | kujo find | 13.922 | 3.823 | 9.821 | 9.914 | 15.478 |
| kujo-source | metadata | Kujo fd | 12.121 | 3.652 | 8.424 | 8.450 | 8.496 |
| kujo-source | metadata | Paired kujo find | 13.479 | 3.881 | 9.207 | 9.702 | 11.395 |
| kujo-source | metadata | Paired Kujo fd | 12.127 | 3.568 | 8.137 | 8.448 | 8.603 |
| kujo-source | metadata | Blood bfd | 15.780 | 4.145 | 11.063 | 11.374 | 12.524 |
| kujo-source | sorted | kujo find | 21.600 | 7.988 | 13.202 | 13.612 | 14.221 |
| kujo-source | sorted | Kujo fd | 21.455 | 7.866 | 13.224 | 13.589 | 14.435 |
| kujo-source | sorted | Paired kujo find | 22.531 | 8.229 | 13.258 | 14.302 | 14.364 |
| kujo-source | sorted | Paired Kujo fd | 21.404 | 7.852 | 12.975 | 13.552 | 13.665 |
| kujo-source | sorted | Blood bfd | 23.233 | 8.486 | 14.134 | 14.785 | 15.216 |
| kujo-source | traversal-only | kujo find | 12.589 | 2.843 | 9.391 | 9.723 | 9.877 |
| kujo-source | traversal-only | Kujo fd | 11.196 | 2.521 | 7.845 | 8.684 | 9.687 |
| kujo-source | traversal-only | Paired kujo find | 12.267 | 2.737 | 8.912 | 9.530 | 9.872 |
| kujo-source | traversal-only | Paired Kujo fd | 10.336 | 2.659 | 7.619 | 7.677 | 7.982 |
| kujo-source | traversal-only | Blood bfd | 15.620 | 3.467 | 11.327 | 12.265 | 12.267 |
| kujo-source | first | kujo find | 9.847 | 2.258 | 7.372 | 7.597 | 7.602 |
| kujo-source | first | Kujo fd | 8.001 | 2.096 | 5.867 | 5.889 | 6.165 |
| kujo-source | first | Paired kujo find | 9.109 | 2.262 | 6.785 | 6.881 | 8.500 |
| kujo-source | first | Paired Kujo fd | 8.538 | 2.314 | 6.094 | 6.273 | 6.872 |
| kujo-source | first | Blood bfd | 12.497 | 2.754 | 8.895 | 9.748 | 9.996 |
| kujo-source | startup | kujo find | 7.439 | 2.011 | 5.277 | 5.421 | 5.688 |
| kujo-source | startup | Kujo fd | 7.046 | 1.899 | 5.037 | 5.114 | 6.919 |
| kujo-source | startup | Paired kujo find | 7.202 | 1.941 | 5.078 | 5.196 | 5.388 |
| kujo-source | startup | Paired Kujo fd | 6.834 | 1.990 | 4.813 | 4.821 | 5.288 |
| kujo-source | startup | Blood bfd | 10.617 | 2.468 | 7.736 | 8.100 | 8.160 |
| generated-30000 | default | kujo find | 67.585 | 16.523 | 50.785 | 51.062 | 51.700 |
| generated-30000 | default | Kujo fd | 65.015 | 16.151 | 48.006 | 48.516 | 50.558 |
| generated-30000 | default | Paired kujo find | 68.552 | 16.773 | 50.100 | 51.712 | 56.206 |
| generated-30000 | default | Paired Kujo fd | 66.546 | 16.912 | 47.133 | 49.645 | 50.365 |
| generated-30000 | default | Blood bfd | 71.199 | 17.398 | 52.893 | 54.193 | 54.629 |
| generated-30000 | all | kujo find | 134.025 | 38.298 | 91.349 | 95.727 | 98.167 |
| generated-30000 | all | Kujo fd | 128.857 | 37.077 | 91.314 | 91.735 | 94.824 |
| generated-30000 | all | Paired kujo find | 132.077 | 36.768 | 95.015 | 95.309 | 108.713 |
| generated-30000 | all | Paired Kujo fd | 128.638 | 36.614 | 92.024 | 92.065 | 95.502 |
| generated-30000 | all | Blood bfd | 139.625 | 39.018 | 96.637 | 100.234 | 102.965 |
| generated-30000 | extension | kujo find | 136.689 | 36.005 | 97.651 | 100.684 | 101.264 |
| generated-30000 | extension | Kujo fd | 135.166 | 36.101 | 89.960 | 99.065 | 107.336 |
| generated-30000 | extension | Paired kujo find | 135.533 | 35.846 | 97.660 | 99.290 | 99.687 |
| generated-30000 | extension | Paired Kujo fd | 132.667 | 35.805 | 93.111 | 97.476 | 98.066 |
| generated-30000 | extension | Blood bfd | 134.064 | 39.216 | 94.848 | 94.872 | 102.817 |
| generated-30000 | regex | kujo find | 133.920 | 36.315 | 95.098 | 97.854 | 99.550 |
| generated-30000 | regex | Kujo fd | 135.923 | 36.291 | 98.600 | 99.594 | 100.295 |
| generated-30000 | regex | Paired kujo find | 134.419 | 36.312 | 96.864 | 97.963 | 99.731 |
| generated-30000 | regex | Paired Kujo fd | 131.871 | 37.439 | 91.577 | 94.432 | 97.766 |
| generated-30000 | regex | Blood bfd | 136.166 | 40.759 | 95.387 | 95.407 | 103.157 |
| generated-30000 | metadata | kujo find | 340.854 | 237.175 | 102.174 | 103.679 | 109.694 |
| generated-30000 | metadata | Kujo fd | 338.335 | 237.109 | 96.908 | 101.226 | 107.319 |
| generated-30000 | metadata | Paired kujo find | 342.757 | 236.911 | 103.148 | 105.846 | 111.648 |
| generated-30000 | metadata | Paired Kujo fd | 338.271 | 236.668 | 99.862 | 101.603 | 110.897 |
| generated-30000 | metadata | Blood bfd | 349.648 | 243.034 | 105.487 | 106.564 | 106.614 |
| generated-30000 | sorted | kujo find | 151.618 | 53.093 | 95.769 | 98.424 | 99.366 |
| generated-30000 | sorted | Kujo fd | 149.441 | 51.589 | 92.236 | 95.865 | 99.311 |
| generated-30000 | sorted | Paired kujo find | 148.792 | 52.352 | 95.916 | 96.232 | 98.119 |
| generated-30000 | sorted | Paired Kujo fd | 144.742 | 53.342 | 91.122 | 92.589 | 97.062 |
| generated-30000 | sorted | Blood bfd | 151.724 | 55.094 | 95.849 | 96.630 | 102.077 |
| generated-30000 | traversal-only | kujo find | 137.198 | 36.989 | 93.692 | 100.453 | 101.302 |
| generated-30000 | traversal-only | Kujo fd | 129.984 | 35.087 | 93.665 | 94.849 | 95.551 |
| generated-30000 | traversal-only | Paired kujo find | 135.814 | 36.140 | 93.912 | 99.973 | 101.410 |
| generated-30000 | traversal-only | Paired Kujo fd | 133.819 | 35.610 | 96.096 | 98.181 | 102.216 |
| generated-30000 | traversal-only | Blood bfd | 140.026 | 39.092 | 99.714 | 99.974 | 100.934 |
| generated-30000 | first | kujo find | 9.353 | 2.224 | 6.920 | 7.003 | 7.190 |
| generated-30000 | first | Kujo fd | 7.853 | 2.026 | 5.795 | 5.827 | 5.979 |
| generated-30000 | first | Paired kujo find | 9.035 | 2.290 | 6.635 | 6.725 | 6.771 |
| generated-30000 | first | Paired Kujo fd | 8.245 | 2.162 | 5.960 | 6.044 | 6.440 |
| generated-30000 | first | Blood bfd | 12.295 | 2.711 | 9.570 | 9.620 | 21.208 |
| generated-30000 | startup | kujo find | 7.116 | 1.887 | 5.181 | 5.232 | 5.807 |
| generated-30000 | startup | Kujo fd | 6.509 | 1.880 | 4.629 | 4.729 | 5.020 |
| generated-30000 | startup | Paired kujo find | 6.786 | 1.947 | 4.792 | 4.828 | 5.333 |
| generated-30000 | startup | Paired Kujo fd | 7.110 | 1.987 | 4.898 | 4.993 | 6.512 |
| generated-30000 | startup | Blood bfd | 10.476 | 2.462 | 7.984 | 8.014 | 8.031 |
| linux-6.12 | default | kujo find | 1103.945 | 260.360 | 824.741 | 848.151 | 876.176 |
| linux-6.12 | default | Kujo fd | 1127.704 | 260.916 | 855.137 | 862.948 | 896.409 |
| linux-6.12 | default | Paired kujo find | 1086.252 | 243.498 | 830.484 | 842.789 | 916.522 |
| linux-6.12 | default | Paired Kujo fd | 1124.474 | 255.531 | 837.782 | 869.124 | 886.289 |
| linux-6.12 | default | Blood bfd | 1112.574 | 254.448 | 834.993 | 858.126 | 903.397 |
| linux-6.12 | all | kujo find | 1110.316 | 244.065 | 811.900 | 859.575 | 879.342 |
| linux-6.12 | all | Kujo fd | 1105.093 | 250.958 | 846.004 | 852.797 | 869.210 |
| linux-6.12 | all | Paired kujo find | 1088.933 | 238.730 | 824.654 | 849.704 | 860.986 |
| linux-6.12 | all | Paired Kujo fd | 1058.222 | 230.057 | 827.975 | 830.352 | 870.409 |
| linux-6.12 | all | Blood bfd | 1100.935 | 244.147 | 842.663 | 850.161 | 867.565 |
| linux-6.12 | extension | kujo find | 1084.101 | 232.325 | 833.281 | 845.059 | 894.223 |
| linux-6.12 | extension | Kujo fd | 1085.943 | 230.826 | 834.688 | 847.931 | 859.508 |
| linux-6.12 | extension | Paired kujo find | 1073.093 | 233.574 | 829.378 | 842.766 | 849.431 |
| linux-6.12 | extension | Paired Kujo fd | 1073.665 | 236.849 | 823.600 | 836.816 | 862.506 |
| linux-6.12 | extension | Blood bfd | 1070.001 | 235.190 | 816.424 | 826.972 | 888.328 |
| linux-6.12 | regex | kujo find | 1092.222 | 246.559 | 815.614 | 841.393 | 854.534 |
| linux-6.12 | regex | Kujo fd | 1066.456 | 240.796 | 804.460 | 826.868 | 844.211 |
| linux-6.12 | regex | Paired kujo find | 1065.898 | 226.588 | 819.599 | 841.144 | 851.224 |
| linux-6.12 | regex | Paired Kujo fd | 1082.183 | 245.044 | 804.871 | 836.404 | 857.059 |
| linux-6.12 | regex | Blood bfd | 1075.499 | 241.600 | 816.269 | 831.146 | 852.267 |
| linux-6.12 | metadata | kujo find | 1626.287 | 762.973 | 848.747 | 862.449 | 894.128 |
| linux-6.12 | metadata | Kujo fd | 1615.760 | 762.646 | 841.737 | 862.709 | 914.694 |
| linux-6.12 | metadata | Paired kujo find | 1638.321 | 758.777 | 847.998 | 868.667 | 901.791 |
| linux-6.12 | metadata | Paired Kujo fd | 1611.038 | 765.965 | 829.199 | 852.785 | 923.291 |
| linux-6.12 | metadata | Blood bfd | 1666.375 | 787.782 | 826.088 | 878.593 | 997.978 |
| linux-6.12 | sorted | kujo find | 1118.650 | 275.157 | 818.098 | 844.435 | 882.643 |
| linux-6.12 | sorted | Kujo fd | 1107.993 | 274.358 | 812.916 | 833.635 | 869.584 |
| linux-6.12 | sorted | Paired kujo find | 1130.929 | 272.403 | 815.422 | 862.135 | 899.357 |
| linux-6.12 | sorted | Paired Kujo fd | 1109.786 | 270.040 | 814.226 | 848.273 | 870.497 |
| linux-6.12 | sorted | Blood bfd | 1131.396 | 276.479 | 831.501 | 854.831 | 896.537 |
| linux-6.12 | traversal-only | kujo find | 1092.711 | 230.953 | 826.374 | 861.603 | 899.151 |
| linux-6.12 | traversal-only | Kujo fd | 1085.867 | 242.672 | 821.985 | 858.038 | 881.766 |
| linux-6.12 | traversal-only | Paired kujo find | 1085.368 | 238.882 | 837.242 | 844.336 | 892.605 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1100.372 | 240.154 | 851.254 | 859.360 | 887.066 |
| linux-6.12 | traversal-only | Blood bfd | 1130.388 | 248.708 | 847.574 | 879.506 | 890.570 |
| linux-6.12 | first | kujo find | 9.920 | 2.335 | 7.147 | 7.587 | 8.013 |
| linux-6.12 | first | Kujo fd | 8.242 | 2.140 | 5.866 | 6.137 | 6.728 |
| linux-6.12 | first | Paired kujo find | 9.388 | 2.371 | 6.901 | 7.059 | 7.562 |
| linux-6.12 | first | Paired Kujo fd | 8.646 | 2.286 | 6.234 | 6.325 | 7.092 |
| linux-6.12 | first | Blood bfd | 12.538 | 2.804 | 9.276 | 9.732 | 10.980 |
| linux-6.12 | startup | kujo find | 7.659 | 2.034 | 5.298 | 5.625 | 6.049 |
| linux-6.12 | startup | Kujo fd | 7.309 | 1.915 | 4.994 | 5.383 | 5.466 |
| linux-6.12 | startup | Paired kujo find | 7.167 | 1.998 | 4.782 | 5.211 | 7.178 |
| linux-6.12 | startup | Paired Kujo fd | 7.337 | 2.045 | 4.870 | 5.292 | 5.386 |
| linux-6.12 | startup | Blood bfd | 10.816 | 2.516 | 7.864 | 8.300 | 8.484 |
| kubernetes-v1.32.0 | default | kujo find | 957.185 | 199.352 | 730.612 | 752.136 | 772.474 |
| kubernetes-v1.32.0 | default | Kujo fd | 975.279 | 207.969 | 726.856 | 764.817 | 802.430 |
| kubernetes-v1.32.0 | default | Paired kujo find | 990.545 | 219.149 | 761.261 | 771.100 | 821.918 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1010.702 | 208.870 | 730.317 | 801.832 | 867.943 |
| kubernetes-v1.32.0 | default | Blood bfd | 990.734 | 214.778 | 722.091 | 769.159 | 806.860 |
| kubernetes-v1.32.0 | all | kujo find | 910.794 | 180.203 | 726.073 | 733.674 | 741.120 |
| kubernetes-v1.32.0 | all | Kujo fd | 927.159 | 193.499 | 717.013 | 731.024 | 764.208 |
| kubernetes-v1.32.0 | all | Paired kujo find | 904.637 | 184.592 | 711.599 | 719.969 | 756.784 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 908.813 | 185.198 | 718.313 | 723.376 | 734.080 |
| kubernetes-v1.32.0 | all | Blood bfd | 925.224 | 185.100 | 722.999 | 740.124 | 751.819 |
| kubernetes-v1.32.0 | extension | kujo find | 907.354 | 183.737 | 712.335 | 723.617 | 755.598 |
| kubernetes-v1.32.0 | extension | Kujo fd | 903.150 | 185.609 | 706.641 | 722.334 | 744.004 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 900.826 | 186.098 | 710.539 | 712.569 | 769.584 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 924.523 | 188.203 | 711.351 | 733.951 | 753.593 |
| kubernetes-v1.32.0 | extension | Blood bfd | 907.142 | 181.602 | 711.051 | 722.561 | 760.332 |
| kubernetes-v1.32.0 | regex | kujo find | 905.445 | 188.047 | 693.027 | 721.420 | 731.344 |
| kubernetes-v1.32.0 | regex | Kujo fd | 895.250 | 183.135 | 700.233 | 718.230 | 726.532 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 904.094 | 183.678 | 697.657 | 716.176 | 733.308 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 916.667 | 183.152 | 698.647 | 740.833 | 767.850 |
| kubernetes-v1.32.0 | regex | Blood bfd | 907.034 | 184.527 | 709.618 | 724.322 | 763.221 |
| kubernetes-v1.32.0 | metadata | kujo find | 1083.736 | 337.950 | 741.175 | 756.954 | 766.825 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1078.752 | 328.673 | 730.388 | 735.488 | 750.079 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1098.973 | 331.907 | 744.500 | 767.066 | 787.156 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1088.997 | 330.153 | 740.927 | 746.241 | 779.935 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1078.626 | 341.807 | 720.958 | 741.673 | 764.988 |
| kubernetes-v1.32.0 | sorted | kujo find | 923.885 | 204.997 | 691.533 | 723.212 | 749.505 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 907.950 | 193.456 | 693.153 | 714.554 | 726.264 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 914.450 | 202.628 | 694.419 | 725.209 | 728.386 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 920.879 | 201.279 | 709.266 | 719.265 | 753.365 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 917.037 | 199.438 | 708.727 | 719.561 | 734.368 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 922.585 | 182.865 | 699.444 | 737.977 | 776.750 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 928.275 | 180.634 | 713.518 | 748.503 | 755.880 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 926.813 | 183.779 | 732.367 | 742.907 | 765.901 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 921.712 | 178.432 | 736.282 | 743.280 | 795.167 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 921.675 | 183.303 | 716.977 | 745.957 | 796.101 |
| kubernetes-v1.32.0 | first | kujo find | 10.381 | 2.382 | 7.852 | 7.985 | 10.052 |
| kubernetes-v1.32.0 | first | Kujo fd | 8.758 | 2.211 | 6.321 | 6.547 | 6.923 |
| kubernetes-v1.32.0 | first | Paired kujo find | 10.115 | 2.332 | 7.295 | 7.783 | 8.063 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 9.805 | 2.304 | 6.633 | 7.399 | 8.355 |
| kubernetes-v1.32.0 | first | Blood bfd | 13.031 | 2.786 | 9.913 | 10.315 | 11.418 |
| kubernetes-v1.32.0 | startup | kujo find | 7.832 | 2.022 | 5.609 | 5.815 | 6.280 |
| kubernetes-v1.32.0 | startup | Kujo fd | 9.164 | 1.927 | 5.127 | 7.218 | 15.698 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 8.039 | 2.014 | 5.529 | 6.006 | 10.396 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.532 | 2.039 | 5.291 | 5.469 | 6.274 |
| kubernetes-v1.32.0 | startup | Blood bfd | 11.327 | 2.523 | 8.423 | 8.804 | 9.749 |
| generated-wide-16384 | default | kujo find | 703.878 | 151.162 | 11.803 | 552.892 | 582.921 |
| generated-wide-16384 | default | Kujo fd | 706.417 | 149.975 | 550.839 | 563.871 | 588.024 |
| generated-wide-16384 | default | Paired kujo find | 726.311 | 153.717 | 557.642 | 570.717 | 682.971 |
| generated-wide-16384 | default | Paired Kujo fd | 731.730 | 151.502 | 555.427 | 578.148 | 649.569 |
| generated-wide-16384 | default | Blood bfd | 722.269 | 153.855 | 544.954 | 570.194 | 644.047 |
| generated-wide-16384 | all | kujo find | 706.983 | 153.068 | 544.891 | 551.612 | 566.367 |
| generated-wide-16384 | all | Kujo fd | 709.132 | 156.752 | 549.573 | 553.888 | 562.451 |
| generated-wide-16384 | all | Paired kujo find | 717.291 | 151.510 | 547.432 | 560.417 | 586.361 |
| generated-wide-16384 | all | Paired Kujo fd | 715.197 | 151.487 | 544.888 | 556.869 | 587.685 |
| generated-wide-16384 | all | Blood bfd | 720.362 | 152.944 | 552.400 | 569.429 | 582.971 |
| generated-wide-16384 | extension | kujo find | 735.410 | 151.677 | 542.211 | 578.052 | 608.636 |
| generated-wide-16384 | extension | Kujo fd | 716.619 | 150.102 | 547.030 | 565.216 | 585.852 |
| generated-wide-16384 | extension | Paired kujo find | 716.219 | 155.084 | 545.776 | 561.135 | 569.563 |
| generated-wide-16384 | extension | Paired Kujo fd | 709.494 | 149.674 | 549.616 | 559.829 | 566.855 |
| generated-wide-16384 | extension | Blood bfd | 714.785 | 154.214 | 536.581 | 557.540 | 595.113 |
| generated-wide-16384 | traversal-only | kujo find | 708.087 | 151.655 | 547.493 | 561.466 | 574.437 |
| generated-wide-16384 | traversal-only | Kujo fd | 738.056 | 155.317 | 552.391 | 582.739 | 614.085 |
| generated-wide-16384 | traversal-only | Paired kujo find | 715.047 | 149.602 | 549.760 | 567.589 | 579.894 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 707.376 | 149.244 | 520.777 | 558.132 | 576.635 |
| generated-wide-16384 | traversal-only | Blood bfd | 718.313 | 155.722 | 552.895 | 561.575 | 584.959 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.683 | 0.943 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.090 | 0.909 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.850 | 0.849 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.966 | 0.841 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 3.039 | 0.860 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.840 | 0.545 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.643 | 0.404 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.655 | 0.407 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.664 | 0.468 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.656 | 0.418 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 4.306 | 1.272 | 6.040 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.932 | 1.452 | 2.253 |
| source | kujo-fd | cold | 8 | 7 | 30 | 4.711 | 1.387 | 3.291 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.804 | 1.396 | 2.947 |
| source | bfd | cold | 8 | 7 | 30 | 4.558 | 10.936 | 7.457 |
| source | kujo | warm | 8 | 7 | 30 | 1.918 | 0.913 | 4.468 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.561 | 0.827 | 3.351 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.671 | 0.873 | 3.950 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.842 | 0.968 | 2.895 |
| source | bfd | warm | 8 | 7 | 30 | 1.366 | 0.852 | 4.864 |
| wide | kujo | cold | 1 | 0 | 8198 | 849.099 | 158.464 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 801.477 | 150.693 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8198 | 823.123 | 153.203 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 823.443 | 160.399 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 831.993 | 165.649 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8198 | 170.913 | 86.845 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 176.476 | 89.443 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8198 | 166.334 | 84.443 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 167.212 | 84.556 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 183.499 | 92.754 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8198 | 1070.219 | 280.919 | 5.680 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1069.493 | 273.259 | 5.476 |
| wide | kujo-fd | cold | 8 | 7 | 8198 | 1038.247 | 269.498 | 5.573 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1075.470 | 279.159 | 6.272 |
| wide | bfd | cold | 8 | 7 | 8198 | 1058.504 | 272.470 | 10.763 |
| wide | kujo | warm | 8 | 7 | 8198 | 499.445 | 248.494 | 4.060 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 509.532 | 255.882 | 4.859 |
| wide | kujo-fd | warm | 8 | 7 | 8198 | 499.127 | 248.000 | 4.162 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 503.732 | 252.980 | 14.061 |
| wide | bfd | warm | 8 | 7 | 8198 | 500.282 | 251.348 | 6.442 |
| source-default | kujo | cold | 1 | 0 | 30 | 4.895 | 2.993 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.817 | 2.956 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 5.345 | 3.032 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.098 | 3.303 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 3.021 | 2.898 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.652 | 0.800 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.649 | 0.773 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.647 | 0.766 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.667 | 0.737 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.682 | 0.696 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 4.058 | 4.806 | 2.950 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.897 | 3.546 | 3.297 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.895 | 3.679 | 3.425 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.882 | 3.532 | 3.331 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.615 | 3.894 | 6.559 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.791 | 1.379 | 3.410 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.379 | 1.173 | 3.829 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.779 | 1.414 | 3.579 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.846 | 1.212 | 3.372 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.432 | 1.189 | 5.301 |
| generated-default | kujo | cold | 1 | 0 | 314 | 34.997 | 30.889 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 36.364 | 30.734 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 34.363 | 31.966 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 36.691 | 32.357 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 32.183 | 31.176 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.529 | 3.997 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.341 | 3.905 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.373 | 3.929 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.345 | 3.841 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 10.127 | 4.467 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 47.316 | 40.632 | 139.074 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 43.383 | 40.458 | 112.905 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 41.647 | 39.351 | 121.863 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 43.905 | 39.888 | 115.619 |
| generated-default | bfd | cold | 8 | 7 | 314 | 48.190 | 48.557 | 110.314 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.421 | 8.389 | 74.702 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 16.777 | 7.807 | 79.590 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.461 | 7.756 | 74.854 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 17.573 | 8.101 | 73.429 |
| generated-default | bfd | warm | 8 | 7 | 314 | 17.076 | 7.870 | 78.236 |
