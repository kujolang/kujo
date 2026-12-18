Of 17 previous losses, 9 now win. 8 still lose and 31 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.565731 | 0.108703 | 0.007467 | 2.758000 | 5 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.576122 | 0.085710 | -0.000080 | 2.685000 | 4 | -2 | 0 |
| Synthetic warm | generated-30000 | default | Kujo fd | 8 | -0.071211 | 0.009330 | 0.083475 | 8.626000 | 12 | 2 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -1.157733 | 0.466278 | 0.581291 | 8.380000 | -5 | 0 | -1432 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.422154 | -0.096972 | 0.666205 | 10.338000 | 1 | -2 | -1352 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.937102 | 0.050564 | 0.263354 | 9.744000 | -23 | -1 | -1800 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -0.068791 | 0.587546 | 2.846298 | 35.972000 | -12 | 0 | -1600 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.852332 | -2.229618 | -0.045174 | 23.173000 | 16 | -4 | -1600 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -6.822662 | 0.278379 | 0.438457 | 52.132000 | 63 | -3 | -1112 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | -6.097900 | 1.627577 | 1.554383 | 67.145000 | 38 | 11 | -1368 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -3.947569 | 0.107051 | -0.150459 | 49.528000 | 68 | 12 | -600 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.115480 | 0.371072 | -0.032771 | 61.180000 | 0 | -1 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.186398 | 0.316600 | 0.005580 | 61.080000 | 0 | -1 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -35.760522 | 0.165075 | 18.840533 | 248.561000 | -13 | 0 | -1776 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 2.007461 | 16.778807 | 9.792618 | 238.440000 | -5 | 0 | -1192 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 7.094313 | -19.897650 | 8.767489 | 762.318000 | -8 | 0 | -1168 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 1.484119 | -2.443085 | 30.186485 | 747.630000 | -14 | -1 | -1568 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | -15.887186 | 10.108938 | 17.584512 | 277.193000 | -5 | 1 | -1448 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -7.493812 | 31.359678 | 25.439048 | 241.019000 | -2 | 0 | -680 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -19.349905 | 30.252964 | 8.853450 | 241.130000 | -9 | 0 | -1072 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -2.366951 | 8.798865 | 9.422027 | 300.067000 | -40 | -7 | -1112 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -3.729645 | 2.147835 | 1.496931 | 297.509000 | -57 | -13 | -1560 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -2.499780 | 4.825148 | -9.103582 | 310.424000 | -36 | -19 | -1376 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -0.990539 | 1.921892 | 1.201912 | 305.259000 | -36 | -32 | -1824 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -2.353278 | 10.455162 | -0.216417 | 339.645000 | -24 | -40 | -1360 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -4.825457 | 6.875285 | 14.397670 | 342.972000 | -38 | -17 | -1808 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | 0.040266 | 0.133247 | 6.526188 | 298.801000 | -25 | -11 | -592 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -8.420918 | 3.299112 | -9.108425 | 210.276000 | 9 | -1 | 1296 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -10.519406 | 8.333735 | -1.143176 | 209.737000 | 0 | -1 | 544 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 17.165414 | 8.839288 | 21.135611 | 181.776000 | -5 | 0 | -1448 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 19.117117 | -8.472482 | 8.980412 | 175.402000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -3.873437 | 3.902128 | 2.758524 | 185.567000 | -4 | 0 | -1192 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -1.025766 | 5.788912 | -1.374770 | 325.999000 | -2 | -1 | -1168 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 16.077044 | 5.435940 | -5.918560 | 322.378000 | -10 | -1 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 35.558767 | -3.980409 | -12.066971 | 195.305000 | -5 | 1 | -1448 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 12.572759 | -2.692450 | 11.381227 | 199.295000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 4.697636 | 16.405387 | 5.588355 | 266.693000 | -19 | 20 | 1272 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 2.481257 | 3.062370 | 1.555115 | 265.331000 | -28 | 33 | 512 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -1.450860 | 3.741296 | -0.201894 | 228.435000 | -33 | -2 | -1360 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | -3.531365 | 5.124585 | 4.259123 | 227.341000 | -39 | -9 | -1808 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -2.358537 | 6.010262 | -8.843043 | 246.461000 | -24 | 3 | -1360 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | -4.298285 | 10.016681 | 7.932216 | 247.533000 | -32 | 10 | -1808 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -9.266314 | 10.648760 | 7.873288 | 160.990000 | -13 | 0 | -1776 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -18.459019 | 17.041685 | 11.976935 | 159.920000 | -19 | 0 | -2184 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -2.528410 | 0.113657 | 0.524428 | 154.228000 | -5 | 0 | -1448 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.605703 | -11.994288 | -6.174893 | 149.526000 | -13 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 4.405955 | 6.491791 | 3.991344 | 197.003000 | -23 | -5 | -1104 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 1.705404 | -0.232252 | -2.012607 | 197.076000 | -34 | -23 | -1552 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 15.048 | 4.197 | 10.554 | 10.942 | 13.510 |
| kujo-source | default | Kujo fd | 12.575 | 3.638 | 8.825 | 8.937 | 8.981 |
| kujo-source | default | Paired kujo find | 14.086 | 3.989 | 9.817 | 10.149 | 11.389 |
| kujo-source | default | Paired Kujo fd | 13.472 | 3.677 | 9.426 | 9.725 | 10.837 |
| kujo-source | default | Blood bfd | 15.376 | 4.292 | 10.776 | 11.105 | 11.512 |
| kujo-source | all | kujo find | 11.487 | 3.028 | 7.451 | 8.200 | 8.778 |
| kujo-source | all | Kujo fd | 9.068 | 2.808 | 6.215 | 6.239 | 6.410 |
| kujo-source | all | Paired kujo find | 10.341 | 2.868 | 7.069 | 7.441 | 8.648 |
| kujo-source | all | Paired Kujo fd | 9.669 | 2.956 | 6.477 | 6.713 | 6.877 |
| kujo-source | all | Blood bfd | 12.017 | 3.791 | 8.156 | 8.159 | 8.850 |
| kujo-source | extension | kujo find | 11.393 | 2.975 | 7.238 | 8.418 | 8.779 |
| kujo-source | extension | Kujo fd | 9.163 | 2.720 | 6.282 | 6.443 | 6.451 |
| kujo-source | extension | Paired kujo find | 10.547 | 3.015 | 7.454 | 7.584 | 9.053 |
| kujo-source | extension | Paired Kujo fd | 9.800 | 2.845 | 6.772 | 6.958 | 7.325 |
| kujo-source | extension | Blood bfd | 11.685 | 3.282 | 8.137 | 8.334 | 10.255 |
| kujo-source | regex | kujo find | 10.414 | 3.018 | 7.135 | 7.635 | 7.898 |
| kujo-source | regex | Kujo fd | 8.588 | 2.612 | 5.870 | 6.029 | 7.860 |
| kujo-source | regex | Paired kujo find | 10.137 | 2.930 | 7.146 | 7.201 | 7.245 |
| kujo-source | regex | Paired Kujo fd | 8.905 | 2.719 | 6.177 | 6.200 | 6.430 |
| kujo-source | regex | Blood bfd | 12.867 | 3.407 | 8.701 | 9.460 | 10.072 |
| kujo-source | metadata | kujo find | 12.090 | 4.052 | 7.738 | 8.038 | 10.217 |
| kujo-source | metadata | Kujo fd | 10.442 | 3.741 | 6.446 | 6.701 | 8.339 |
| kujo-source | metadata | Paired kujo find | 11.206 | 3.921 | 7.207 | 7.359 | 8.277 |
| kujo-source | metadata | Paired Kujo fd | 11.599 | 3.825 | 6.972 | 7.596 | 8.061 |
| kujo-source | metadata | Blood bfd | 12.792 | 4.331 | 8.352 | 8.529 | 8.582 |
| kujo-source | sorted | kujo find | 20.179 | 8.380 | 9.182 | 11.799 | 24.389 |
| kujo-source | sorted | Kujo fd | 18.439 | 8.085 | 9.296 | 10.354 | 10.994 |
| kujo-source | sorted | Paired kujo find | 19.598 | 8.608 | 9.709 | 10.990 | 11.270 |
| kujo-source | sorted | Paired Kujo fd | 17.213 | 8.024 | 8.623 | 9.189 | 9.715 |
| kujo-source | sorted | Blood bfd | 19.713 | 8.945 | 9.060 | 9.936 | 10.768 |
| kujo-source | traversal-only | kujo find | 11.427 | 3.176 | 8.146 | 8.379 | 9.794 |
| kujo-source | traversal-only | Kujo fd | 9.881 | 2.936 | 6.902 | 6.931 | 9.141 |
| kujo-source | traversal-only | Paired kujo find | 11.503 | 2.972 | 7.526 | 8.365 | 9.308 |
| kujo-source | traversal-only | Paired Kujo fd | 10.528 | 2.900 | 7.486 | 7.670 | 9.566 |
| kujo-source | traversal-only | Blood bfd | 12.197 | 3.619 | 8.279 | 8.431 | 9.008 |
| kujo-source | first | kujo find | 7.946 | 2.375 | 5.571 | 5.669 | 5.909 |
| kujo-source | first | Kujo fd | 6.640 | 2.080 | 4.364 | 4.560 | 4.648 |
| kujo-source | first | Paired kujo find | 7.734 | 2.338 | 5.210 | 5.396 | 7.965 |
| kujo-source | first | Paired Kujo fd | 6.867 | 2.104 | 4.552 | 4.763 | 7.482 |
| kujo-source | first | Blood bfd | 9.566 | 2.685 | 6.680 | 6.781 | 7.165 |
| kujo-source | startup | kujo find | 6.367 | 1.984 | 4.128 | 4.359 | 4.409 |
| kujo-source | startup | Kujo fd | 5.504 | 1.821 | 3.492 | 3.715 | 4.062 |
| kujo-source | startup | Paired kujo find | 6.051 | 2.002 | 3.981 | 4.049 | 4.102 |
| kujo-source | startup | Paired Kujo fd | 5.680 | 1.878 | 3.792 | 3.823 | 3.920 |
| kujo-source | startup | Blood bfd | 8.188 | 2.368 | 5.542 | 5.790 | 6.245 |
| generated-30000 | default | kujo find | 56.193 | 16.212 | 38.741 | 39.792 | 40.045 |
| generated-30000 | default | Kujo fd | 56.289 | 16.332 | 38.011 | 39.825 | 39.957 |
| generated-30000 | default | Paired kujo find | 57.257 | 16.614 | 39.802 | 40.831 | 42.023 |
| generated-30000 | default | Paired Kujo fd | 55.792 | 16.295 | 38.785 | 39.091 | 39.789 |
| generated-30000 | default | Blood bfd | 57.586 | 16.800 | 40.408 | 40.786 | 43.471 |
| generated-30000 | all | kujo find | 119.862 | 38.243 | 81.619 | 83.006 | 88.860 |
| generated-30000 | all | Kujo fd | 118.892 | 38.273 | 78.163 | 80.619 | 85.835 |
| generated-30000 | all | Paired kujo find | 123.281 | 37.433 | 83.899 | 85.848 | 89.663 |
| generated-30000 | all | Paired Kujo fd | 125.270 | 37.499 | 77.417 | 87.771 | 97.960 |
| generated-30000 | all | Blood bfd | 123.879 | 39.102 | 83.628 | 85.535 | 89.773 |
| generated-30000 | extension | kujo find | 118.098 | 37.444 | 79.706 | 80.927 | 82.516 |
| generated-30000 | extension | Kujo fd | 120.251 | 35.972 | 81.196 | 84.279 | 86.726 |
| generated-30000 | extension | Paired kujo find | 118.022 | 35.785 | 81.972 | 82.596 | 83.392 |
| generated-30000 | extension | Paired Kujo fd | 117.404 | 36.998 | 79.330 | 81.925 | 82.262 |
| generated-30000 | extension | Blood bfd | 119.663 | 37.097 | 81.200 | 82.566 | 84.941 |
| generated-30000 | regex | kujo find | 118.000 | 36.316 | 79.249 | 81.684 | 93.911 |
| generated-30000 | regex | Kujo fd | 119.860 | 35.488 | 79.310 | 81.210 | 89.194 |
| generated-30000 | regex | Paired kujo find | 119.602 | 36.419 | 80.465 | 80.632 | 84.134 |
| generated-30000 | regex | Paired Kujo fd | 116.214 | 36.815 | 79.399 | 79.956 | 81.503 |
| generated-30000 | regex | Blood bfd | 126.913 | 41.274 | 84.601 | 86.030 | 95.756 |
| generated-30000 | metadata | kujo find | 320.725 | 235.727 | 84.998 | 86.446 | 92.980 |
| generated-30000 | metadata | Kujo fd | 324.593 | 236.915 | 83.150 | 87.239 | 88.382 |
| generated-30000 | metadata | Paired kujo find | 320.157 | 234.229 | 84.887 | 85.928 | 91.179 |
| generated-30000 | metadata | Paired Kujo fd | 325.625 | 234.443 | 89.469 | 90.086 | 97.913 |
| generated-30000 | metadata | Blood bfd | 331.195 | 241.245 | 88.130 | 89.570 | 97.373 |
| generated-30000 | sorted | kujo find | 132.849 | 51.872 | 80.676 | 80.740 | 83.507 |
| generated-30000 | sorted | Kujo fd | 135.539 | 52.139 | 82.317 | 83.400 | 87.157 |
| generated-30000 | sorted | Paired kujo find | 137.086 | 52.204 | 82.513 | 84.053 | 84.882 |
| generated-30000 | sorted | Paired Kujo fd | 130.533 | 51.396 | 78.008 | 79.375 | 80.580 |
| generated-30000 | sorted | Blood bfd | 136.832 | 52.186 | 82.470 | 84.693 | 85.582 |
| generated-30000 | traversal-only | kujo find | 118.983 | 35.343 | 83.445 | 83.640 | 87.873 |
| generated-30000 | traversal-only | Kujo fd | 122.020 | 36.602 | 81.441 | 83.911 | 88.080 |
| generated-30000 | traversal-only | Paired kujo find | 122.725 | 35.396 | 82.445 | 84.652 | 92.984 |
| generated-30000 | traversal-only | Paired Kujo fd | 119.924 | 35.824 | 82.261 | 83.176 | 87.497 |
| generated-30000 | traversal-only | Blood bfd | 129.468 | 38.962 | 82.498 | 90.506 | 93.680 |
| generated-30000 | first | kujo find | 7.692 | 2.232 | 5.372 | 5.432 | 5.714 |
| generated-30000 | first | Kujo fd | 8.252 | 2.038 | 4.633 | 6.214 | 6.490 |
| generated-30000 | first | Paired kujo find | 7.512 | 2.306 | 5.206 | 5.250 | 5.571 |
| generated-30000 | first | Paired Kujo fd | 6.478 | 2.032 | 4.192 | 4.409 | 5.117 |
| generated-30000 | first | Blood bfd | 9.131 | 2.574 | 6.400 | 6.560 | 6.743 |
| generated-30000 | startup | kujo find | 5.980 | 1.979 | 3.854 | 4.001 | 4.190 |
| generated-30000 | startup | Kujo fd | 5.446 | 1.864 | 3.402 | 3.501 | 3.582 |
| generated-30000 | startup | Paired kujo find | 5.835 | 2.007 | 3.800 | 3.917 | 3.946 |
| generated-30000 | startup | Paired Kujo fd | 5.582 | 1.919 | 3.511 | 3.636 | 4.059 |
| generated-30000 | startup | Blood bfd | 8.000 | 2.320 | 5.372 | 5.710 | 10.751 |
| linux-6.12 | default | kujo find | 1038.117 | 248.561 | 732.768 | 787.505 | 817.656 |
| linux-6.12 | default | Kujo fd | 1028.529 | 245.281 | 754.126 | 782.143 | 806.396 |
| linux-6.12 | default | Paired kujo find | 1019.276 | 247.565 | 756.178 | 777.133 | 797.248 |
| linux-6.12 | default | Paired Kujo fd | 1056.770 | 263.380 | 768.409 | 789.427 | 824.435 |
| linux-6.12 | default | Blood bfd | 1037.952 | 255.777 | 765.454 | 784.459 | 819.709 |
| linux-6.12 | all | kujo find | 1009.405 | 238.261 | 760.329 | 777.858 | 838.393 |
| linux-6.12 | all | Kujo fd | 1014.120 | 236.656 | 768.376 | 778.631 | 808.449 |
| linux-6.12 | all | Paired kujo find | 1005.926 | 234.388 | 750.761 | 776.105 | 800.242 |
| linux-6.12 | all | Paired Kujo fd | 1036.898 | 254.676 | 771.411 | 782.222 | 840.028 |
| linux-6.12 | all | Blood bfd | 1039.188 | 243.688 | 766.326 | 787.349 | 805.635 |
| linux-6.12 | extension | kujo find | 1017.652 | 238.440 | 759.491 | 771.276 | 793.906 |
| linux-6.12 | extension | Kujo fd | 1000.544 | 238.748 | 751.382 | 763.190 | 795.474 |
| linux-6.12 | extension | Paired kujo find | 1007.859 | 236.784 | 761.613 | 773.010 | 791.961 |
| linux-6.12 | extension | Paired Kujo fd | 999.307 | 243.939 | 755.368 | 762.319 | 844.808 |
| linux-6.12 | extension | Blood bfd | 1000.873 | 239.710 | 742.876 | 773.212 | 786.138 |
| linux-6.12 | regex | kujo find | 988.923 | 240.988 | 738.379 | 757.902 | 767.057 |
| linux-6.12 | regex | Kujo fd | 991.638 | 236.989 | 752.201 | 755.175 | 765.735 |
| linux-6.12 | regex | Paired kujo find | 1002.639 | 236.324 | 737.961 | 770.685 | 783.835 |
| linux-6.12 | regex | Paired Kujo fd | 999.146 | 236.392 | 739.662 | 767.857 | 783.714 |
| linux-6.12 | regex | Blood bfd | 1005.693 | 241.472 | 755.377 | 763.089 | 772.862 |
| linux-6.12 | metadata | kujo find | 1523.324 | 762.318 | 750.062 | 761.006 | 798.854 |
| linux-6.12 | metadata | Kujo fd | 1540.779 | 747.630 | 772.753 | 793.149 | 806.513 |
| linux-6.12 | metadata | Paired kujo find | 1514.557 | 738.919 | 764.930 | 775.686 | 790.770 |
| linux-6.12 | metadata | Paired Kujo fd | 1510.592 | 745.866 | 763.663 | 773.116 | 793.104 |
| linux-6.12 | metadata | Blood bfd | 1543.222 | 774.662 | 757.810 | 771.614 | 783.729 |
| linux-6.12 | sorted | kujo find | 1041.650 | 277.193 | 749.625 | 757.743 | 788.662 |
| linux-6.12 | sorted | Kujo fd | 1022.206 | 280.430 | 738.579 | 741.946 | 775.984 |
| linux-6.12 | sorted | Paired kujo find | 1024.065 | 265.288 | 738.311 | 757.594 | 760.698 |
| linux-6.12 | sorted | Paired Kujo fd | 1042.931 | 284.251 | 738.140 | 761.761 | 781.768 |
| linux-6.12 | sorted | Blood bfd | 1031.541 | 277.104 | 754.437 | 756.088 | 797.549 |
| linux-6.12 | traversal-only | kujo find | 1016.956 | 241.019 | 761.284 | 769.282 | 792.529 |
| linux-6.12 | traversal-only | Kujo fd | 1015.850 | 241.130 | 753.247 | 773.092 | 777.460 |
| linux-6.12 | traversal-only | Paired kujo find | 991.517 | 242.840 | 720.274 | 754.706 | 760.694 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1006.996 | 239.432 | 754.124 | 774.538 | 789.866 |
| linux-6.12 | traversal-only | Blood bfd | 985.597 | 235.473 | 750.124 | 754.173 | 763.858 |
| linux-6.12 | first | kujo find | 8.258 | 2.631 | 5.323 | 5.627 | 7.033 |
| linux-6.12 | first | Kujo fd | 7.704 | 2.325 | 4.283 | 5.431 | 5.745 |
| linux-6.12 | first | Paired kujo find | 7.977 | 2.494 | 5.305 | 5.420 | 7.864 |
| linux-6.12 | first | Paired Kujo fd | 6.806 | 2.256 | 4.401 | 4.602 | 5.534 |
| linux-6.12 | first | Blood bfd | 10.128 | 2.958 | 6.593 | 7.158 | 8.321 |
| linux-6.12 | startup | kujo find | 6.343 | 2.207 | 4.032 | 4.136 | 5.098 |
| linux-6.12 | startup | Kujo fd | 5.724 | 2.119 | 3.512 | 3.647 | 6.683 |
| linux-6.12 | startup | Paired kujo find | 6.382 | 2.265 | 3.928 | 4.126 | 4.658 |
| linux-6.12 | startup | Paired Kujo fd | 6.027 | 2.164 | 3.731 | 3.892 | 4.277 |
| linux-6.12 | startup | Blood bfd | 8.705 | 2.615 | 5.752 | 6.090 | 6.552 |
| kubernetes-v1.32.0 | default | kujo find | 888.364 | 210.276 | 667.384 | 681.078 | 693.619 |
| kubernetes-v1.32.0 | default | Kujo fd | 893.399 | 209.737 | 658.183 | 689.463 | 708.769 |
| kubernetes-v1.32.0 | default | Paired kujo find | 897.473 | 206.636 | 672.200 | 687.849 | 718.257 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 894.542 | 211.617 | 660.154 | 685.150 | 702.000 |
| kubernetes-v1.32.0 | default | Blood bfd | 885.065 | 207.731 | 659.258 | 674.185 | 686.942 |
| kubernetes-v1.32.0 | all | kujo find | 871.589 | 181.776 | 661.602 | 677.942 | 714.343 |
| kubernetes-v1.32.0 | all | Kujo fd | 854.277 | 175.402 | 667.307 | 679.833 | 704.849 |
| kubernetes-v1.32.0 | all | Paired kujo find | 850.453 | 182.541 | 665.346 | 669.489 | 671.339 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 845.297 | 185.330 | 649.613 | 669.737 | 693.269 |
| kubernetes-v1.32.0 | all | Blood bfd | 862.750 | 179.758 | 655.333 | 682.992 | 698.906 |
| kubernetes-v1.32.0 | extension | kujo find | 858.803 | 185.567 | 658.489 | 673.236 | 716.057 |
| kubernetes-v1.32.0 | extension | Kujo fd | 836.996 | 177.080 | 654.699 | 663.303 | 682.404 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 856.044 | 183.103 | 655.721 | 680.198 | 700.629 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 850.927 | 175.852 | 661.872 | 669.420 | 733.295 |
| kubernetes-v1.32.0 | extension | Blood bfd | 854.900 | 176.771 | 665.158 | 675.322 | 678.838 |
| kubernetes-v1.32.0 | regex | kujo find | 847.433 | 175.354 | 654.372 | 675.162 | 677.862 |
| kubernetes-v1.32.0 | regex | Kujo fd | 846.971 | 182.805 | 633.842 | 666.770 | 674.579 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 847.699 | 184.600 | 656.891 | 673.028 | 697.237 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 844.827 | 177.863 | 660.242 | 669.848 | 679.695 |
| kubernetes-v1.32.0 | regex | Blood bfd | 852.532 | 180.042 | 655.280 | 672.415 | 681.486 |
| kubernetes-v1.32.0 | metadata | kujo find | 1004.134 | 325.999 | 669.525 | 679.435 | 682.931 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1003.781 | 322.378 | 674.342 | 681.403 | 698.792 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1005.508 | 325.169 | 670.119 | 678.927 | 689.065 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1009.699 | 329.392 | 665.956 | 680.307 | 706.007 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 998.345 | 337.853 | 656.540 | 663.245 | 701.374 |
| kubernetes-v1.32.0 | sorted | kujo find | 870.289 | 195.305 | 660.540 | 667.756 | 682.199 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 871.577 | 199.295 | 655.268 | 672.523 | 681.919 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 882.356 | 199.058 | 654.414 | 683.298 | 692.085 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 860.196 | 197.045 | 650.223 | 663.237 | 683.324 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 874.269 | 191.779 | 671.576 | 682.490 | 705.805 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 840.395 | 176.389 | 657.123 | 666.597 | 672.161 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 848.906 | 182.649 | 647.545 | 673.089 | 700.411 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 861.273 | 181.774 | 655.259 | 681.783 | 696.472 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 842.796 | 178.716 | 652.709 | 661.720 | 693.716 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 852.518 | 179.129 | 661.611 | 672.486 | 681.356 |
| kubernetes-v1.32.0 | first | kujo find | 8.661 | 2.430 | 5.693 | 6.064 | 7.270 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.788 | 2.219 | 4.383 | 4.569 | 4.670 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.798 | 2.411 | 5.205 | 5.391 | 7.387 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.955 | 2.216 | 4.659 | 4.743 | 4.956 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.793 | 2.805 | 6.651 | 6.944 | 7.067 |
| kubernetes-v1.32.0 | startup | kujo find | 6.603 | 2.100 | 4.273 | 4.432 | 5.319 |
| kubernetes-v1.32.0 | startup | Kujo fd | 5.649 | 1.989 | 3.550 | 3.702 | 4.118 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.612 | 2.133 | 4.326 | 4.450 | 5.253 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 5.866 | 1.942 | 3.847 | 3.924 | 4.237 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.544 | 2.564 | 5.805 | 5.980 | 6.610 |
| generated-wide-16384 | default | kujo find | 709.737 | 160.990 | 521.245 | 559.556 | 588.051 |
| generated-wide-16384 | default | Kujo fd | 716.130 | 159.920 | 511.306 | 546.060 | 568.093 |
| generated-wide-16384 | default | Paired kujo find | 701.864 | 163.346 | 502.508 | 534.281 | 596.786 |
| generated-wide-16384 | default | Paired Kujo fd | 704.153 | 149.050 | 521.997 | 551.580 | 565.099 |
| generated-wide-16384 | default | Blood bfd | 699.088 | 167.947 | 511.038 | 531.589 | 613.487 |
| generated-wide-16384 | all | kujo find | 674.408 | 154.228 | 512.449 | 518.252 | 550.347 |
| generated-wide-16384 | all | Kujo fd | 662.300 | 149.526 | 504.151 | 508.763 | 533.284 |
| generated-wide-16384 | all | Paired kujo find | 673.884 | 153.149 | 509.357 | 518.971 | 526.615 |
| generated-wide-16384 | all | Paired Kujo fd | 668.475 | 147.071 | 498.691 | 522.168 | 530.030 |
| generated-wide-16384 | all | Blood bfd | 674.294 | 158.092 | 506.367 | 516.202 | 527.573 |
| generated-wide-16384 | extension | kujo find | 665.606 | 154.244 | 499.406 | 513.397 | 525.361 |
| generated-wide-16384 | extension | Kujo fd | 669.955 | 151.487 | 500.504 | 519.408 | 523.978 |
| generated-wide-16384 | extension | Paired kujo find | 668.550 | 150.720 | 497.747 | 517.830 | 552.685 |
| generated-wide-16384 | extension | Paired Kujo fd | 669.021 | 157.614 | 506.125 | 511.407 | 535.940 |
| generated-wide-16384 | extension | Blood bfd | 671.242 | 158.888 | 502.602 | 521.173 | 526.790 |
| generated-wide-16384 | traversal-only | kujo find | 678.391 | 150.506 | 513.723 | 525.174 | 538.514 |
| generated-wide-16384 | traversal-only | Kujo fd | 673.571 | 152.350 | 514.068 | 520.150 | 539.389 |
| generated-wide-16384 | traversal-only | Paired kujo find | 667.949 | 147.307 | 501.011 | 518.014 | 558.725 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 672.397 | 149.412 | 505.394 | 526.400 | 550.626 |
| generated-wide-16384 | traversal-only | Blood bfd | 681.303 | 152.193 | 515.408 | 529.560 | 531.388 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.746 | 1.050 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.866 | 1.145 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.663 | 1.089 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 4.240 | 1.005 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 4.206 | 1.904 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.830 | 0.505 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.649 | 0.406 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.668 | 0.399 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.655 | 0.398 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.671 | 0.404 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.757 | 1.865 | 3.370 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.904 | 1.723 | 2.719 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.469 | 1.687 | 3.074 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.546 | 1.512 | 3.716 |
| source | bfd | cold | 8 | 7 | 30 | 3.492 | 2.425 | 6.715 |
| source | kujo | warm | 8 | 7 | 30 | 1.533 | 0.859 | 3.111 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.637 | 0.949 | 3.693 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.515 | 0.915 | 3.833 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.549 | 0.849 | 2.962 |
| source | bfd | warm | 8 | 7 | 30 | 1.565 | 0.822 | 5.747 |
| wide | kujo | cold | 1 | 0 | 8210 | 796.125 | 155.151 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 805.626 | 151.446 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 786.921 | 155.391 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 791.250 | 152.542 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 787.618 | 152.159 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 176.258 | 88.643 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 172.702 | 86.535 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 167.659 | 83.756 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 184.615 | 92.880 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 177.571 | 88.789 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1036.873 | 278.283 | 4.969 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1016.931 | 264.294 | 5.488 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1026.873 | 267.542 | 6.058 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1022.730 | 264.264 | 4.418 |
| wide | bfd | cold | 8 | 7 | 8198 | 1032.671 | 280.313 | 11.462 |
| wide | kujo | warm | 8 | 7 | 8210 | 492.301 | 243.715 | 4.932 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 484.516 | 240.924 | 5.459 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 485.080 | 241.756 | 5.301 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 483.061 | 240.158 | 4.348 |
| wide | bfd | warm | 8 | 7 | 8198 | 493.320 | 245.591 | 7.197 |
| source-default | kujo | cold | 1 | 0 | 30 | 3.131 | 3.022 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.491 | 2.891 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.626 | 2.850 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.054 | 3.202 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.757 | 2.776 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.675 | 0.740 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.644 | 0.749 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.673 | 0.743 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.665 | 0.738 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.806 | 0.844 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.433 | 5.790 | 2.624 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.491 | 3.767 | 3.728 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.417 | 3.718 | 3.002 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.782 | 3.824 | 2.483 |
| source-default | bfd | cold | 8 | 7 | 30 | 4.090 | 4.249 | 6.632 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.584 | 1.265 | 3.671 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.401 | 1.072 | 3.444 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.535 | 1.073 | 3.962 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.456 | 1.149 | 4.667 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.326 | 1.029 | 6.045 |
| generated-default | kujo | cold | 1 | 0 | 314 | 32.791 | 23.990 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 30.406 | 24.087 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 30.699 | 24.024 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 30.118 | 24.512 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 29.904 | 24.723 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.241 | 3.728 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.231 | 3.755 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 9.983 | 4.695 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.169 | 3.800 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.276 | 3.541 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 44.234 | 32.639 | 122.819 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 45.834 | 32.576 | 135.559 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 40.889 | 32.041 | 123.382 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 42.378 | 31.955 | 132.969 |
| generated-default | bfd | cold | 8 | 7 | 314 | 41.148 | 31.975 | 105.213 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.509 | 7.796 | 78.871 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 16.651 | 7.844 | 77.127 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.412 | 7.791 | 69.966 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 16.136 | 7.826 | 67.718 |
| generated-default | bfd | warm | 8 | 7 | 314 | 15.358 | 7.151 | 60.509 |
