Of 37 previous losses, 22 now win. 15 still lose and 34 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | generated-30000 | all | Kujo fd | 8 | -0.460128 | 0.029729 | 0.989123 | 20.804000 | 63 | 1 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.058676 | 0.238419 | 0.557221 | 2.796000 | -34 | -5 | -816 |
| Synthetic cold | kujo-source | all | kujo find | 8 | -0.881809 | 0.272934 | 0.802528 | 2.225000 | -38 | -5 | -1320 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.452092 | 0.303881 | -0.196211 | 3.119000 | -39 | -6 | -1048 |
| Synthetic cold | kujo-source | metadata | Kujo fd | 8 | -0.812033 | 0.480512 | 0.281847 | 2.760000 | -46 | -6 | -1600 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.265779 | -1.237196 | 0.388596 | 2.263000 | -29 | -5 | -552 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -1.260765 | 17.935362 | 12.376163 | 12.194000 | -6 | 0 | -800 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -5.028863 | 13.330107 | 76.639147 | 25.393000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -1.956919 | 1.266604 | -1.983527 | 24.615000 | -6 | 0 | -1040 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -3.923169 | 4.169255 | 3.126124 | 24.711000 | -13 | 0 | -1592 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 0.119744 | -1.391189 | -49.248788 | 37.211000 | -7 | 0 | -1296 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -2.087300 | 39.207032 | -48.117281 | 37.307000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -3.111162 | 19.796877 | 145.926539 | 24.670000 | -4 | 0 | -528 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.396838 | -7.826191 | -1.253128 | 17.049000 | 40 | -3 | 80 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -1.244309 | 1.033644 | 2.873324 | 34.148000 | 56 | 5 | 88 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 8 | -4.121563 | 46.077634 | 62.054405 | 34.597000 | 57 | 5 | -1096 |
| Synthetic cold | generated-30000 | metadata | kujo find | 8 | -4.514515 | 4.807764 | 19.489337 | 240.372000 | 17 | 2 | 104 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 8 | -5.801100 | 70.258677 | 85.988876 | 241.809000 | 22 | 14 | -800 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -15.115163 | 2.820429 | 23.932390 | 538.359000 | -87 | -68 | 0 |
| Production warm | linux-6.12 | sorted | Kujo fd | 1 | -4.105443 | 13.719802 | 5.394880 | 83.308000 | 4 | 0 | 0 |
| Production warm | linux-6.12 | sorted | Kujo fd | 8 | 6.822837 | -3.811332 | 0.371480 | 103.358000 | -54 | 5 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 8 | 0.004523 | -0.086909 | -0.006590 | 0.689000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | 2.998092 | -1.923996 | -0.309199 | 51.181000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | 0.729294 | -1.988713 | 0.220857 | 51.020000 | 0 | -1 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | kujo find | 8 | -0.782038 | 0.514915 | 2.024505 | 50.315000 | -46 | -20 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 6.925194 | 299.892946 | 250.142726 | 155.799000 | -9 | -1 | -1392 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -11.816251 | 356.041655 | 255.227295 | 156.667000 | -19 | -1 | -1680 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 27.748034 | 297.558261 | -231.820650 | 145.704000 | -5 | 0 | -1336 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | -7.373144 | 16.555177 | -984.821289 | 143.424000 | -12 | 0 | -1864 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 3.708373 | -68.207242 | 156.462762 | 171.922000 | -5 | 0 | -1296 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 8.699355 | -524.207524 | -265.221652 | 171.924000 | -12 | 0 | -1848 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -19.996768 | 400.590112 | 197.758157 | 145.539000 | -4 | 0 | -528 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 17.595587 | -21.163107 | -1403.468075 | 144.709000 | -13 | 0 | -1080 |
| Production cold | linux-6.12 | all | kujo find | 8 | -3.541906 | 117.682272 | -160.225910 | 189.840000 | -16 | -11 | -168 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | 1.245853 | 33.056394 | -96.190165 | 190.263000 | -22 | -5 | -1080 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 5.003355 | 123.537937 | 56.332042 | 185.712000 | -35 | -4 | -208 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 5.628495 | 341.615661 | 214.487975 | 183.808000 | -43 | -6 | -1096 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 0.502373 | -20.082702 | -11.948353 | 216.114000 | -28 | -14 | -168 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -1.034064 | 53.643733 | -6.344904 | 214.306000 | -39 | -12 | -1080 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -6.477226 | 19.685412 | 4.500427 | 184.960000 | -27 | 2 | -312 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 6.840114 | 298.186893 | 225.469097 | 122.929000 | 8 | 0 | 1560 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -12.019662 | 497.351918 | 97.615874 | 122.368000 | 0 | 0 | 968 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 7.045017 | -826.109745 | 56.275818 | 106.304000 | -9 | 0 | -1336 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 28.301329 | -466.434264 | 285.307732 | 106.583000 | -16 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 3.408449 | -50.620324 | 353.354295 | 232.341000 | -11 | 1 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 47.242117 | 483.125227 | -147.834793 | 121.029000 | -9 | 0 | -1296 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 3.378789 | -61.880906 | -241.091492 | 120.434000 | -15 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 5.052559 | 203.363189 | 32.304178 | 106.597000 | -4 | 0 | -528 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -15.584951 | 17.580031 | 25.027199 | 157.591000 | -6 | 1 | 2032 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -10.529979 | 11.219454 | -42.577566 | 158.913000 | -15 | 0 | 1112 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 3.679562 | 13.137205 | -37.391630 | 136.616000 | -12 | -8 | -168 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | 3.125850 | -26.243837 | -10.827143 | 135.404000 | -22 | -6 | -1080 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 2.647506 | 145.051573 | 139.466526 | 133.377000 | -14 | -9 | 88 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -2.318266 | 50.047448 | -44.568166 | 133.995000 | -28 | -6 | -824 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 2.179098 | -94.156752 | -91.752028 | 133.353000 | -7 | -6 | -208 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 6.303166 | 42.130211 | 44.857147 | 295.545000 | -4 | 7 | 112 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 6.076221 | -5.734420 | -58.069135 | 298.451000 | -10 | 2 | -800 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 2.866414 | -15.833352 | -50.211829 | 149.634000 | -25 | -9 | -168 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | -1.929367 | 17.567208 | 39.101593 | 133.788000 | -1 | -3 | 600 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 0.611988 | 18.479697 | 13.386134 | 134.200000 | -8 | -6 | -312 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 7.360108 | -132.114126 | -775.095983 | 94.788000 | -7 | 0 | -1296 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 2.925606 | 384.595100 | 94.075402 | 94.255000 | -14 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -1.333161 | 364.795789 | 397.728725 | 94.595000 | -6 | 0 | -1040 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -22.813938 | 100.571455 | 168.208072 | 94.042000 | -13 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -1.796619 | 25.882932 | -390.844031 | 94.046000 | -4 | 0 | -528 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | -17.865015 | 83.177683 | 88.152900 | 116.449000 | -5 | -3 | -512 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | -5.065385 | 16.847290 | -17.198197 | 115.340000 | -13 | -7 | -1160 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | 2.530399 | 31.237161 | 36.056904 | 117.019000 | 8 | -6 | -168 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | 17.904873 | -62.681957 | -80.615036 | 116.506000 | -2 | -1 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 0.241081 | -246.771668 | 95.707134 | 117.553000 | 6 | -1 | 88 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -9.223438 | 1.805115 | 66.528932 | 115.422000 | -2 | -1 | -312 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 10.614 | 2.947 | 7.473 | 7.799 | 14.756 |
| kujo-source | default | Kujo fd | 10.131 | 2.621 | 7.344 | 7.503 | 7.608 |
| kujo-source | default | Paired kujo find | 10.812 | 2.808 | 7.505 | 8.004 | 8.341 |
| kujo-source | default | Paired Kujo fd | 9.773 | 2.614 | 7.030 | 7.228 | 7.343 |
| kujo-source | default | Blood bfd | 13.031 | 2.967 | 8.870 | 10.100 | 13.498 |
| kujo-source | all | kujo find | 8.126 | 2.154 | 5.850 | 5.950 | 6.204 |
| kujo-source | all | Kujo fd | 6.754 | 1.959 | 4.696 | 4.795 | 5.224 |
| kujo-source | all | Paired kujo find | 7.661 | 2.198 | 5.461 | 5.492 | 5.587 |
| kujo-source | all | Paired Kujo fd | 7.078 | 2.004 | 4.981 | 5.074 | 5.132 |
| kujo-source | all | Blood bfd | 9.507 | 2.476 | 6.749 | 6.993 | 7.081 |
| kujo-source | extension | kujo find | 9.296 | 2.205 | 5.753 | 7.091 | 7.182 |
| kujo-source | extension | Kujo fd | 7.395 | 2.014 | 5.104 | 5.381 | 6.072 |
| kujo-source | extension | Paired kujo find | 7.937 | 2.212 | 5.644 | 5.692 | 5.770 |
| kujo-source | extension | Paired Kujo fd | 6.816 | 2.036 | 4.776 | 4.780 | 4.880 |
| kujo-source | extension | Blood bfd | 9.845 | 2.525 | 7.180 | 7.219 | 12.785 |
| kujo-source | regex | kujo find | 9.050 | 2.094 | 5.696 | 6.956 | 13.934 |
| kujo-source | regex | Kujo fd | 6.598 | 1.933 | 4.508 | 4.679 | 9.230 |
| kujo-source | regex | Paired kujo find | 7.909 | 2.298 | 5.597 | 5.697 | 52.564 |
| kujo-source | regex | Paired Kujo fd | 7.049 | 1.963 | 4.605 | 5.003 | 6.353 |
| kujo-source | regex | Blood bfd | 9.335 | 2.611 | 6.718 | 6.724 | 6.857 |
| kujo-source | metadata | kujo find | 8.803 | 3.011 | 5.724 | 5.773 | 6.218 |
| kujo-source | metadata | Kujo fd | 7.780 | 2.874 | 4.891 | 4.906 | 59.907 |
| kujo-source | metadata | Paired kujo find | 8.973 | 3.019 | 5.440 | 5.904 | 10.946 |
| kujo-source | metadata | Paired Kujo fd | 7.729 | 2.809 | 4.686 | 4.999 | 15.415 |
| kujo-source | metadata | Blood bfd | 9.869 | 3.256 | 6.252 | 6.613 | 35.733 |
| kujo-source | sorted | kujo find | 14.456 | 6.697 | 7.034 | 7.563 | 60.416 |
| kujo-source | sorted | Kujo fd | 12.907 | 6.168 | 6.446 | 6.857 | 119.950 |
| kujo-source | sorted | Paired kujo find | 12.801 | 6.226 | 6.404 | 6.575 | 6.908 |
| kujo-source | sorted | Paired Kujo fd | 13.074 | 6.023 | 6.998 | 7.103 | 11.444 |
| kujo-source | sorted | Blood bfd | 14.869 | 6.569 | 7.663 | 8.300 | 14.082 |
| kujo-source | traversal-only | kujo find | 8.498 | 2.210 | 5.967 | 6.248 | 10.583 |
| kujo-source | traversal-only | Kujo fd | 7.472 | 2.038 | 5.077 | 5.503 | 5.529 |
| kujo-source | traversal-only | Paired kujo find | 8.283 | 2.210 | 5.961 | 6.068 | 6.073 |
| kujo-source | traversal-only | Paired Kujo fd | 7.720 | 2.096 | 5.492 | 5.602 | 5.657 |
| kujo-source | traversal-only | Blood bfd | 9.969 | 2.683 | 7.029 | 7.286 | 8.089 |
| kujo-source | first | kujo find | 6.006 | 1.786 | 3.973 | 4.211 | 4.586 |
| kujo-source | first | Kujo fd | 4.658 | 1.621 | 2.856 | 3.037 | 3.123 |
| kujo-source | first | Paired kujo find | 5.536 | 1.818 | 3.679 | 3.703 | 3.773 |
| kujo-source | first | Paired Kujo fd | 4.736 | 1.634 | 3.038 | 3.095 | 3.222 |
| kujo-source | first | Blood bfd | 6.954 | 2.068 | 4.783 | 4.811 | 5.063 |
| kujo-source | startup | kujo find | 5.293 | 1.671 | 3.319 | 3.707 | 3.985 |
| kujo-source | startup | Kujo fd | 4.286 | 1.490 | 2.741 | 2.796 | 3.592 |
| kujo-source | startup | Paired kujo find | 4.769 | 1.605 | 3.036 | 3.164 | 3.769 |
| kujo-source | startup | Paired Kujo fd | 4.700 | 1.539 | 2.808 | 3.161 | 6.962 |
| kujo-source | startup | Blood bfd | 6.396 | 1.893 | 4.345 | 4.525 | 4.543 |
| generated-30000 | default | kujo find | 66.822 | 12.194 | 32.273 | 54.628 | 419.086 |
| generated-30000 | default | Kujo fd | 45.925 | 12.135 | 33.090 | 33.790 | 35.930 |
| generated-30000 | default | Paired kujo find | 54.446 | 12.217 | 39.742 | 42.401 | 77.910 |
| generated-30000 | default | Paired Kujo fd | 55.035 | 12.017 | 31.959 | 43.018 | 47.382 |
| generated-30000 | default | Blood bfd | 48.887 | 12.689 | 34.816 | 35.607 | 39.685 |
| generated-30000 | all | kujo find | 137.829 | 25.465 | 78.069 | 112.605 | 121.805 |
| generated-30000 | all | Kujo fd | 189.904 | 25.393 | 131.576 | 164.511 | 177.321 |
| generated-30000 | all | Paired kujo find | 139.794 | 25.570 | 91.899 | 113.574 | 158.784 |
| generated-30000 | all | Paired Kujo fd | 113.265 | 25.290 | 74.724 | 87.975 | 91.816 |
| generated-30000 | all | Blood bfd | 176.574 | 26.881 | 82.523 | 149.666 | 213.232 |
| generated-30000 | extension | kujo find | 102.103 | 24.615 | 71.882 | 76.990 | 86.593 |
| generated-30000 | extension | Kujo fd | 105.006 | 24.711 | 80.295 | 80.421 | 88.031 |
| generated-30000 | extension | Paired kujo find | 104.087 | 24.774 | 74.934 | 79.458 | 107.134 |
| generated-30000 | extension | Paired Kujo fd | 101.880 | 24.830 | 76.062 | 77.011 | 91.176 |
| generated-30000 | extension | Blood bfd | 100.837 | 25.716 | 72.278 | 75.029 | 80.133 |
| generated-30000 | regex | kujo find | 128.341 | 25.152 | 73.986 | 103.189 | 135.493 |
| generated-30000 | regex | Kujo fd | 105.857 | 24.816 | 71.114 | 81.241 | 151.910 |
| generated-30000 | regex | Paired kujo find | 279.178 | 25.280 | 72.915 | 253.893 | 363.160 |
| generated-30000 | regex | Paired Kujo fd | 254.237 | 24.902 | 69.662 | 229.335 | 237.841 |
| generated-30000 | regex | Blood bfd | 200.155 | 27.257 | 74.264 | 172.898 | 192.410 |
| generated-30000 | metadata | kujo find | 521.921 | 195.488 | 99.582 | 325.620 | 330.216 |
| generated-30000 | metadata | Kujo fd | 492.005 | 194.716 | 294.496 | 297.289 | 476.619 |
| generated-30000 | metadata | Paired kujo find | 318.225 | 194.739 | 113.581 | 123.486 | 413.688 |
| generated-30000 | metadata | Paired Kujo fd | 288.899 | 194.162 | 92.001 | 94.737 | 161.299 |
| generated-30000 | metadata | Blood bfd | 910.878 | 201.119 | 321.761 | 709.759 | 861.176 |
| generated-30000 | sorted | kujo find | 151.782 | 37.211 | 75.727 | 114.571 | 259.966 |
| generated-30000 | sorted | Kujo fd | 192.381 | 37.307 | 82.979 | 155.074 | 299.025 |
| generated-30000 | sorted | Paired kujo find | 201.031 | 37.500 | 116.705 | 163.531 | 280.872 |
| generated-30000 | sorted | Paired Kujo fd | 240.498 | 37.349 | 112.184 | 203.149 | 212.289 |
| generated-30000 | sorted | Blood bfd | 153.174 | 39.133 | 111.721 | 114.041 | 349.006 |
| generated-30000 | traversal-only | kujo find | 305.565 | 24.670 | 79.330 | 280.895 | 619.952 |
| generated-30000 | traversal-only | Kujo fd | 139.097 | 24.200 | 79.149 | 114.897 | 170.086 |
| generated-30000 | traversal-only | Paired kujo find | 159.638 | 24.293 | 84.709 | 134.974 | 149.014 |
| generated-30000 | traversal-only | Paired Kujo fd | 277.171 | 24.768 | 88.243 | 252.403 | 395.402 |
| generated-30000 | traversal-only | Blood bfd | 285.768 | 26.346 | 88.300 | 259.448 | 673.479 |
| generated-30000 | first | kujo find | 5.723 | 1.828 | 3.824 | 3.870 | 3.965 |
| generated-30000 | first | Kujo fd | 4.548 | 1.568 | 2.924 | 2.947 | 3.291 |
| generated-30000 | first | Paired kujo find | 5.476 | 1.737 | 3.658 | 3.698 | 3.817 |
| generated-30000 | first | Paired Kujo fd | 4.568 | 1.646 | 2.914 | 2.922 | 26.813 |
| generated-30000 | first | Blood bfd | 7.295 | 2.082 | 4.833 | 5.175 | 6.077 |
| generated-30000 | startup | kujo find | 5.064 | 1.666 | 3.272 | 3.388 | 3.540 |
| generated-30000 | startup | Kujo fd | 4.225 | 1.527 | 2.644 | 2.677 | 2.768 |
| generated-30000 | startup | Paired kujo find | 5.013 | 1.622 | 2.969 | 3.341 | 3.422 |
| generated-30000 | startup | Paired Kujo fd | 4.293 | 1.560 | 2.689 | 2.733 | 3.218 |
| generated-30000 | startup | Blood bfd | 6.276 | 1.966 | 4.111 | 4.310 | 4.455 |
| linux-6.12 | default | kujo find | 1852.428 | 155.799 | 1085.838 | 1696.436 | 2290.672 |
| linux-6.12 | default | Kujo fd | 1908.576 | 156.667 | 1132.409 | 1751.808 | 2199.114 |
| linux-6.12 | default | Paired kujo find | 1602.285 | 157.363 | 1053.494 | 1444.922 | 2132.537 |
| linux-6.12 | default | Paired Kujo fd | 1653.349 | 157.511 | 985.978 | 1495.838 | 4043.991 |
| linux-6.12 | default | Blood bfd | 1552.535 | 164.668 | 1294.530 | 1391.547 | 3302.064 |
| linux-6.12 | all | kujo find | 1645.004 | 147.101 | 1232.505 | 1498.484 | 3300.097 |
| linux-6.12 | all | Kujo fd | 1743.680 | 148.508 | 999.207 | 1596.434 | 2747.965 |
| linux-6.12 | all | Paired kujo find | 2033.211 | 151.096 | 1464.661 | 1885.330 | 3125.887 |
| linux-6.12 | all | Paired Kujo fd | 1767.629 | 149.014 | 1093.144 | 1618.973 | 1967.516 |
| linux-6.12 | all | Blood bfd | 1897.927 | 155.969 | 1512.695 | 1743.737 | 4378.273 |
| linux-6.12 | extension | kujo find | 1395.301 | 144.038 | 1016.113 | 1251.263 | 1973.155 |
| linux-6.12 | extension | Kujo fd | 1203.932 | 144.317 | 950.884 | 1059.615 | 1739.192 |
| linux-6.12 | extension | Paired kujo find | 1377.349 | 144.534 | 794.317 | 1232.512 | 1695.497 |
| linux-6.12 | extension | Paired Kujo fd | 1138.590 | 142.820 | 931.208 | 995.770 | 1707.719 |
| linux-6.12 | extension | Blood bfd | 1936.118 | 152.104 | 754.076 | 1786.502 | 4205.537 |
| linux-6.12 | regex | kujo find | 1658.157 | 145.704 | 906.366 | 1511.602 | 2414.971 |
| linux-6.12 | regex | Kujo fd | 1377.154 | 143.424 | 935.383 | 1234.277 | 4231.304 |
| linux-6.12 | regex | Paired kujo find | 1889.978 | 145.282 | 1038.602 | 1744.696 | 2201.248 |
| linux-6.12 | regex | Paired Kujo fd | 2361.975 | 145.496 | 973.016 | 2218.715 | 3191.424 |
| linux-6.12 | regex | Blood bfd | 1360.599 | 153.134 | 1075.429 | 1208.559 | 3769.850 |
| linux-6.12 | metadata | kujo find | 1822.416 | 578.776 | 907.568 | 1240.935 | 2555.305 |
| linux-6.12 | metadata | Kujo fd | 2048.348 | 578.685 | 1239.676 | 1468.192 | 1676.093 |
| linux-6.12 | metadata | Paired kujo find | 3484.571 | 581.509 | 949.995 | 2903.062 | 4652.781 |
| linux-6.12 | metadata | Paired Kujo fd | 2223.706 | 579.634 | 1471.357 | 1644.072 | 3503.162 |
| linux-6.12 | metadata | Blood bfd | 3074.166 | 598.094 | 1005.332 | 2478.058 | 3799.256 |
| linux-6.12 | sorted | kujo find | 1787.231 | 171.922 | 903.309 | 1614.993 | 1656.066 |
| linux-6.12 | sorted | Kujo fd | 1331.230 | 171.924 | 871.686 | 1159.306 | 2977.525 |
| linux-6.12 | sorted | Paired kujo find | 1630.768 | 172.902 | 1242.348 | 1457.866 | 1595.556 |
| linux-6.12 | sorted | Paired Kujo fd | 1596.452 | 171.013 | 1101.696 | 1425.784 | 2852.258 |
| linux-6.12 | sorted | Blood bfd | 1855.438 | 181.796 | 1175.544 | 1673.354 | 2689.258 |
| linux-6.12 | traversal-only | kujo find | 1542.049 | 145.539 | 1336.153 | 1394.803 | 2269.520 |
| linux-6.12 | traversal-only | Kujo fd | 1120.296 | 144.709 | 800.812 | 977.783 | 2899.939 |
| linux-6.12 | traversal-only | Paired kujo find | 1344.291 | 145.643 | 1044.332 | 1195.081 | 2508.258 |
| linux-6.12 | traversal-only | Paired Kujo fd | 2523.764 | 146.779 | 734.659 | 2375.856 | 3635.264 |
| linux-6.12 | traversal-only | Blood bfd | 1141.459 | 154.187 | 884.001 | 987.272 | 3055.421 |
| linux-6.12 | first | kujo find | 7.285 | 1.893 | 4.357 | 5.221 | 240.599 |
| linux-6.12 | first | Kujo fd | 8.300 | 1.690 | 3.272 | 6.369 | 247.039 |
| linux-6.12 | first | Paired kujo find | 6.037 | 1.835 | 4.056 | 4.258 | 6.538 |
| linux-6.12 | first | Paired Kujo fd | 4.963 | 1.724 | 3.180 | 3.239 | 3.584 |
| linux-6.12 | first | Blood bfd | 8.650 | 2.207 | 5.310 | 6.362 | 132.576 |
| linux-6.12 | startup | kujo find | 5.936 | 1.695 | 3.385 | 3.912 | 107.658 |
| linux-6.12 | startup | Kujo fd | 4.491 | 1.591 | 2.746 | 2.900 | 6.177 |
| linux-6.12 | startup | Paired kujo find | 5.093 | 1.704 | 3.105 | 3.425 | 6.196 |
| linux-6.12 | startup | Paired Kujo fd | 4.600 | 1.611 | 2.834 | 3.001 | 3.391 |
| linux-6.12 | startup | Blood bfd | 6.493 | 1.963 | 4.318 | 4.607 | 4.865 |
| kubernetes-v1.32.0 | default | kujo find | 1197.033 | 122.929 | 907.849 | 1074.767 | 3105.879 |
| kubernetes-v1.32.0 | default | Kujo fd | 1396.198 | 122.368 | 855.383 | 1274.484 | 1941.320 |
| kubernetes-v1.32.0 | default | Paired kujo find | 971.563 | 122.685 | 698.916 | 849.364 | 2512.277 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1298.582 | 122.915 | 678.611 | 1175.253 | 1251.665 |
| kubernetes-v1.32.0 | default | Blood bfd | 898.846 | 123.212 | 647.431 | 777.147 | 2164.297 |
| kubernetes-v1.32.0 | all | kujo find | 1889.270 | 108.558 | 734.125 | 1781.608 | 4502.743 |
| kubernetes-v1.32.0 | all | Kujo fd | 1484.125 | 109.019 | 844.014 | 1375.073 | 3567.280 |
| kubernetes-v1.32.0 | all | Paired kujo find | 1481.450 | 108.993 | 1294.775 | 1370.255 | 2552.559 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 1437.328 | 108.799 | 983.662 | 1328.529 | 2755.598 |
| kubernetes-v1.32.0 | all | Blood bfd | 3042.250 | 113.952 | 1102.944 | 2928.298 | 4286.730 |
| kubernetes-v1.32.0 | extension | kujo find | 1978.468 | 108.133 | 872.137 | 1870.396 | 2943.443 |
| kubernetes-v1.32.0 | extension | Kujo fd | 1292.705 | 106.982 | 795.566 | 1186.800 | 2936.812 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 1053.208 | 107.503 | 897.298 | 945.705 | 2032.032 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 1205.681 | 106.967 | 782.491 | 1096.699 | 1912.751 |
| kubernetes-v1.32.0 | extension | Blood bfd | 1988.701 | 111.125 | 866.390 | 1879.030 | 2914.915 |
| kubernetes-v1.32.0 | regex | kujo find | 1130.630 | 106.304 | 691.955 | 1024.886 | 1581.333 |
| kubernetes-v1.32.0 | regex | Kujo fd | 1490.305 | 106.583 | 1189.576 | 1384.982 | 1903.263 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 1074.354 | 105.228 | 814.834 | 967.817 | 3843.016 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 1204.998 | 105.369 | 762.209 | 1098.429 | 2005.890 |
| kubernetes-v1.32.0 | regex | Blood bfd | 1956.740 | 111.420 | 1047.666 | 1845.458 | 2795.004 |
| kubernetes-v1.32.0 | metadata | kujo find | 1729.408 | 232.565 | 1143.936 | 1497.702 | 3205.623 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1758.899 | 232.341 | 880.959 | 1526.772 | 3476.942 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1110.171 | 232.395 | 688.498 | 880.368 | 2386.541 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1405.544 | 234.916 | 839.221 | 1170.628 | 1629.435 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1809.519 | 238.179 | 693.047 | 1567.584 | 2348.992 |
| kubernetes-v1.32.0 | sorted | kujo find | 1644.413 | 121.029 | 865.118 | 1523.384 | 2093.873 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 1099.407 | 120.434 | 733.825 | 978.973 | 2332.725 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 1792.247 | 121.045 | 786.610 | 1671.811 | 2285.568 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1340.498 | 120.832 | 1074.453 | 1219.666 | 3049.550 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 1161.287 | 123.210 | 788.103 | 1038.277 | 6023.448 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 1274.914 | 106.597 | 651.157 | 1169.062 | 1705.031 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 999.093 | 105.757 | 716.405 | 893.336 | 1782.523 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 1242.610 | 106.961 | 618.778 | 1134.717 | 1859.974 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 1230.678 | 107.434 | 894.431 | 1124.242 | 2265.360 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 1071.551 | 110.286 | 775.944 | 962.080 | 2081.251 |
| kubernetes-v1.32.0 | first | kujo find | 6.533 | 1.899 | 4.083 | 4.644 | 7.415 |
| kubernetes-v1.32.0 | first | Kujo fd | 5.353 | 1.666 | 3.348 | 3.667 | 3.786 |
| kubernetes-v1.32.0 | first | Paired kujo find | 6.771 | 1.905 | 4.178 | 4.793 | 51.555 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.359 | 1.740 | 3.469 | 3.535 | 6.276 |
| kubernetes-v1.32.0 | first | Blood bfd | 7.891 | 2.157 | 5.301 | 5.775 | 6.578 |
| kubernetes-v1.32.0 | startup | kujo find | 6.093 | 1.678 | 3.503 | 4.415 | 6.795 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.594 | 1.603 | 2.885 | 3.058 | 4.756 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.208 | 1.819 | 3.667 | 4.452 | 17.091 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 4.832 | 1.722 | 3.029 | 3.073 | 47.997 |
| kubernetes-v1.32.0 | startup | Blood bfd | 6.827 | 1.974 | 4.584 | 4.853 | 5.448 |
| generated-wide-16384 | default | kujo find | 781.585 | 94.229 | 4.154 | 687.356 | 1569.140 |
| generated-wide-16384 | default | Kujo fd | 836.278 | 94.100 | 582.292 | 742.178 | 1134.725 |
| generated-wide-16384 | default | Paired kujo find | 1213.294 | 94.592 | 726.806 | 1118.702 | 3193.266 |
| generated-wide-16384 | default | Paired Kujo fd | 1324.641 | 94.325 | 534.739 | 1230.987 | 2076.206 |
| generated-wide-16384 | default | Blood bfd | 908.702 | 98.041 | 751.177 | 810.667 | 2041.055 |
| generated-wide-16384 | all | kujo find | 1474.585 | 94.788 | 824.288 | 1378.873 | 2256.739 |
| generated-wide-16384 | all | Kujo fd | 1991.294 | 94.255 | 549.248 | 1894.368 | 1992.656 |
| generated-wide-16384 | all | Paired kujo find | 2249.681 | 94.515 | 929.277 | 2154.367 | 2408.675 |
| generated-wide-16384 | all | Paired Kujo fd | 1897.219 | 93.744 | 1064.535 | 1803.475 | 2014.135 |
| generated-wide-16384 | all | Blood bfd | 1606.699 | 97.034 | 1000.871 | 1509.682 | 1957.027 |
| generated-wide-16384 | extension | kujo find | 1643.843 | 94.595 | 1421.682 | 1549.248 | 2141.529 |
| generated-wide-16384 | extension | Kujo fd | 1379.618 | 94.042 | 973.265 | 1285.234 | 2025.093 |
| generated-wide-16384 | extension | Paired kujo find | 1246.114 | 94.556 | 906.846 | 1151.464 | 1297.128 |
| generated-wide-16384 | extension | Paired Kujo fd | 1211.410 | 94.132 | 1033.772 | 1116.124 | 2189.043 |
| generated-wide-16384 | extension | Blood bfd | 1279.047 | 97.278 | 798.150 | 1180.223 | 2130.338 |
| generated-wide-16384 | traversal-only | kujo find | 1450.304 | 94.046 | 937.472 | 1355.534 | 2310.188 |
| generated-wide-16384 | traversal-only | Kujo fd | 994.873 | 92.964 | 787.109 | 901.797 | 1219.603 |
| generated-wide-16384 | traversal-only | Paired kujo find | 1841.148 | 93.337 | 1067.670 | 1747.130 | 2273.345 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 1264.479 | 95.169 | 759.042 | 1170.777 | 5688.530 |
| generated-wide-16384 | traversal-only | Blood bfd | 1424.421 | 97.090 | 844.467 | 1328.163 | 2338.339 |

Optional directory trace comparison omitted.
