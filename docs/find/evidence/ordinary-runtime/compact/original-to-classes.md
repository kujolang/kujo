Of 36 previous losses, 31 now win. 5 still lose and 12 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.163147 | -1.479941 | 0.054850 | 3.442000 | -5 | 0 | -968 |
| Synthetic cold | kujo-source | all | kujo find | 1 | 0.046410 | -2.145380 | -0.089735 | 2.717000 | -7 | 0 | -1408 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.072218 | -1.142208 | 0.267143 | 5.383000 | -13 | -1 | -984 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -0.038769 | 0.422154 | 0.071114 | 9.275000 | -8 | -2 | -1328 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.349427 | 0.937102 | 0.266275 | 9.286000 | -11 | -1 | -1800 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | 4.636637 | -4.778826 | -1.283792 | 25.683000 | -8 | 0 | -1424 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.084298 | -0.368255 | -0.533110 | 19.040000 | 23 | -3 | -1008 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | -1.135224 | 0.852332 | 0.926295 | 18.611000 | 13 | -3 | -1520 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | 0.614844 | -8.973881 | -0.359053 | 34.023000 | 26 | -5 | -1552 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 1.241028 | -3.947569 | -0.803880 | 34.930000 | 43 | 0 | -568 |
| Production cold | linux-6.12 | default | kujo find | 1 | 9.540089 | -35.760522 | -39.007192 | 165.692000 | -13 | 1 | -1568 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.662996 | -8.359846 | -12.577638 | 168.271000 | -16 | 0 | -2048 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -22.760925 | 2.007461 | 1.053327 | 159.267000 | -6 | 0 | -1152 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 3.198743 | -19.481730 | -11.288847 | 157.365000 | -10 | 0 | -1600 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 12.524530 | -10.245314 | 11.259064 | 154.132000 | -8 | -1 | -1424 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 19.967983 | -15.613379 | 5.492849 | 154.806000 | -12 | -1 | -1872 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -18.111453 | 7.094313 | 8.169389 | 414.200000 | -5 | -1 | -1128 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -26.689179 | 1.484119 | 3.867352 | 416.514000 | -10 | 1 | -1576 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 7.396717 | -7.493812 | 12.083817 | 161.285000 | -4 | 0 | -640 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 7.026706 | -5.479381 | -1.558101 | 182.825000 | -36 | -4 | -2072 |
| Production cold | linux-6.12 | all | kujo find | 8 | 2.178110 | -4.555511 | 0.033273 | 174.489000 | -60 | -10 | -1336 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 9.334334 | -2.366951 | 0.295806 | 164.351000 | -47 | 1 | -1080 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | 20.242181 | -3.729645 | 0.953602 | 164.431000 | -49 | -2 | -1552 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -5.779872 | 0.040266 | -0.064390 | 169.069000 | -31 | -6 | -568 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | 0.426987 | -1.364707 | 2.466225 | 166.514000 | -38 | -7 | -1040 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 2.545537 | -8.420918 | -5.669502 | 139.065000 | 6 | 0 | 1376 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 2.695289 | 17.165414 | -0.601873 | 120.430000 | -7 | 0 | -1408 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 16.651862 | 19.117117 | 18.693252 | 119.814000 | -11 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 9.153298 | -9.394348 | -4.229249 | 118.870000 | -10 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -5.864932 | 16.077044 | -29.838340 | 195.946000 | -6 | 0 | -1576 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -5.737533 | 35.558767 | 20.442978 | 134.285000 | -9 | 1 | -1408 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 19.063272 | 12.572759 | -2.263555 | 138.589000 | -13 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 21.319733 | -36.154841 | -13.378929 | 118.349000 | -8 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 26.090113 | 4.697636 | -0.393460 | 148.620000 | -24 | -3 | 1352 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 17.529590 | 2.481257 | -0.687123 | 145.761000 | -19 | -2 | 560 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 3.720713 | -0.269441 | 1.387345 | 117.539000 | -40 | -2 | -1080 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 2.261553 | -3.771539 | -2.918210 | 118.194000 | -40 | -2 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 7.482391 | -3.245153 | -0.937598 | 118.857000 | -36 | -1 | -1352 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 0.002970 | -5.252487 | 0.809324 | 115.790000 | -42 | -1 | -1824 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 6.878364 | -2.214836 | -0.318297 | 237.194000 | -31 | -2 | -1056 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 15.215686 | -3.189825 | -1.336035 | 234.912000 | -29 | -5 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.214564 | -2.358537 | 7.134325 | 132.897000 | -45 | -2 | -1336 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 3.900818 | -4.298285 | -0.313888 | 134.637000 | -47 | -2 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 0.936420 | -1.029067 | -0.040597 | 113.766000 | -42 | 0 | -568 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 1.545964 | -1.638084 | -0.238320 | 114.272000 | -33 | 0 | -1040 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -5.879344 | 4.605703 | -23.855313 | 98.930000 | -11 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -28.392621 | 4.405955 | 1.536636 | 98.866000 | -33 | -6 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -9.117554 | 1.705404 | -0.889126 | 97.837000 | -32 | -4 | -1552 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 18.190 | 3.442 | 14.303 | 14.958 | 15.307 |
| kujo-source | default | Kujo fd | 17.059 | 3.221 | 13.634 | 13.896 | 14.001 |
| kujo-source | default | Paired kujo find | 18.135 | 3.565 | 14.273 | 14.629 | 14.777 |
| kujo-source | default | Paired Kujo fd | 17.223 | 3.463 | 13.484 | 13.760 | 15.084 |
| kujo-source | default | Blood bfd | 19.670 | 3.864 | 15.664 | 15.806 | 16.058 |
| kujo-source | all | kujo find | 13.569 | 2.717 | 10.431 | 11.006 | 11.027 |
| kujo-source | all | Kujo fd | 12.392 | 2.429 | 9.400 | 9.968 | 10.237 |
| kujo-source | all | Paired kujo find | 13.659 | 2.648 | 11.011 | 11.025 | 11.774 |
| kujo-source | all | Paired Kujo fd | 12.659 | 2.533 | 9.760 | 10.126 | 10.215 |
| kujo-source | all | Blood bfd | 15.714 | 2.996 | 12.566 | 12.596 | 13.197 |
| kujo-source | extension | kujo find | 13.700 | 2.655 | 11.024 | 11.086 | 11.207 |
| kujo-source | extension | Kujo fd | 12.489 | 2.573 | 9.916 | 9.926 | 9.948 |
| kujo-source | extension | Paired kujo find | 13.755 | 2.702 | 11.053 | 11.080 | 11.540 |
| kujo-source | extension | Paired Kujo fd | 12.693 | 2.484 | 10.209 | 10.218 | 10.219 |
| kujo-source | extension | Blood bfd | 15.327 | 3.022 | 12.260 | 12.262 | 12.515 |
| kujo-source | regex | kujo find | 12.974 | 2.445 | 10.417 | 10.561 | 10.823 |
| kujo-source | regex | Kujo fd | 11.914 | 2.349 | 9.284 | 9.610 | 10.204 |
| kujo-source | regex | Paired kujo find | 13.399 | 2.566 | 10.549 | 10.734 | 10.833 |
| kujo-source | regex | Paired Kujo fd | 12.349 | 2.435 | 9.585 | 9.914 | 10.040 |
| kujo-source | regex | Blood bfd | 15.493 | 3.092 | 12.248 | 12.478 | 12.698 |
| kujo-source | metadata | kujo find | 14.815 | 3.418 | 11.388 | 11.588 | 11.672 |
| kujo-source | metadata | Kujo fd | 13.053 | 3.217 | 9.835 | 9.842 | 10.151 |
| kujo-source | metadata | Paired kujo find | 15.120 | 3.433 | 11.186 | 11.687 | 12.045 |
| kujo-source | metadata | Paired Kujo fd | 14.546 | 3.217 | 10.650 | 11.322 | 13.178 |
| kujo-source | metadata | Blood bfd | 15.751 | 3.510 | 12.001 | 12.024 | 12.241 |
| kujo-source | sorted | kujo find | 22.947 | 8.033 | 14.258 | 14.914 | 15.439 |
| kujo-source | sorted | Kujo fd | 22.774 | 7.550 | 14.912 | 15.204 | 16.607 |
| kujo-source | sorted | Paired kujo find | 21.931 | 8.211 | 13.720 | 13.816 | 14.074 |
| kujo-source | sorted | Paired Kujo fd | 22.756 | 7.615 | 14.064 | 15.141 | 15.511 |
| kujo-source | sorted | Blood bfd | 24.104 | 8.247 | 15.335 | 15.857 | 15.950 |
| kujo-source | traversal-only | kujo find | 14.830 | 2.609 | 12.036 | 12.047 | 14.691 |
| kujo-source | traversal-only | Kujo fd | 13.217 | 2.555 | 10.556 | 10.662 | 11.557 |
| kujo-source | traversal-only | Paired kujo find | 15.721 | 2.798 | 12.380 | 12.923 | 13.011 |
| kujo-source | traversal-only | Paired Kujo fd | 13.600 | 2.630 | 10.836 | 11.009 | 11.406 |
| kujo-source | traversal-only | Blood bfd | 15.742 | 3.051 | 12.541 | 12.691 | 13.422 |
| kujo-source | first | kujo find | 10.010 | 2.118 | 7.832 | 7.892 | 7.997 |
| kujo-source | first | Kujo fd | 8.934 | 1.922 | 6.682 | 7.068 | 7.278 |
| kujo-source | first | Paired kujo find | 10.471 | 2.262 | 8.021 | 8.209 | 8.319 |
| kujo-source | first | Paired Kujo fd | 9.582 | 2.102 | 7.341 | 7.397 | 7.745 |
| kujo-source | first | Blood bfd | 12.158 | 2.526 | 9.384 | 9.632 | 9.634 |
| kujo-source | startup | kujo find | 8.284 | 1.744 | 6.199 | 6.571 | 7.035 |
| kujo-source | startup | Kujo fd | 8.010 | 1.856 | 5.754 | 6.154 | 6.386 |
| kujo-source | startup | Paired kujo find | 8.364 | 1.952 | 6.379 | 6.408 | 6.412 |
| kujo-source | startup | Paired Kujo fd | 7.920 | 1.911 | 5.777 | 6.009 | 6.071 |
| kujo-source | startup | Blood bfd | 10.614 | 2.246 | 8.312 | 8.349 | 8.368 |
| generated-30000 | default | kujo find | 80.128 | 12.527 | 64.214 | 67.595 | 68.928 |
| generated-30000 | default | Kujo fd | 75.881 | 12.027 | 63.525 | 63.847 | 64.515 |
| generated-30000 | default | Paired kujo find | 78.001 | 12.291 | 65.305 | 65.718 | 66.168 |
| generated-30000 | default | Paired Kujo fd | 77.663 | 12.511 | 64.716 | 65.152 | 68.517 |
| generated-30000 | default | Blood bfd | 81.391 | 13.231 | 66.526 | 67.655 | 68.752 |
| generated-30000 | all | kujo find | 150.748 | 25.363 | 123.671 | 125.369 | 125.676 |
| generated-30000 | all | Kujo fd | 147.917 | 25.449 | 119.186 | 122.468 | 123.562 |
| generated-30000 | all | Paired kujo find | 154.771 | 26.574 | 123.137 | 128.022 | 129.407 |
| generated-30000 | all | Paired Kujo fd | 149.390 | 26.140 | 120.838 | 122.552 | 123.935 |
| generated-30000 | all | Blood bfd | 156.132 | 27.969 | 127.177 | 128.426 | 134.571 |
| generated-30000 | extension | kujo find | 149.397 | 25.766 | 123.603 | 123.652 | 124.987 |
| generated-30000 | extension | Kujo fd | 151.542 | 25.862 | 121.998 | 125.660 | 142.767 |
| generated-30000 | extension | Paired kujo find | 151.569 | 25.664 | 119.355 | 124.487 | 129.493 |
| generated-30000 | extension | Paired Kujo fd | 150.446 | 25.928 | 121.118 | 124.345 | 127.640 |
| generated-30000 | extension | Blood bfd | 151.611 | 27.000 | 120.997 | 124.813 | 125.571 |
| generated-30000 | regex | kujo find | 145.839 | 25.683 | 119.706 | 120.156 | 120.354 |
| generated-30000 | regex | Kujo fd | 143.924 | 25.509 | 118.415 | 118.457 | 120.302 |
| generated-30000 | regex | Paired kujo find | 147.123 | 25.559 | 119.846 | 121.564 | 122.668 |
| generated-30000 | regex | Paired Kujo fd | 149.020 | 25.868 | 119.726 | 122.825 | 123.470 |
| generated-30000 | regex | Blood bfd | 150.618 | 27.376 | 121.325 | 123.242 | 123.813 |
| generated-30000 | metadata | kujo find | 254.504 | 128.415 | 122.264 | 126.089 | 126.147 |
| generated-30000 | metadata | Kujo fd | 249.694 | 128.858 | 118.306 | 121.218 | 125.335 |
| generated-30000 | metadata | Paired kujo find | 254.098 | 129.020 | 121.371 | 124.128 | 126.274 |
| generated-30000 | metadata | Paired Kujo fd | 251.616 | 128.172 | 119.210 | 123.444 | 123.708 |
| generated-30000 | metadata | Blood bfd | 256.630 | 132.800 | 123.445 | 123.735 | 125.101 |
| generated-30000 | sorted | kujo find | 159.866 | 39.173 | 119.510 | 120.725 | 122.276 |
| generated-30000 | sorted | Kujo fd | 160.240 | 38.802 | 121.322 | 121.876 | 122.735 |
| generated-30000 | sorted | Paired kujo find | 161.886 | 38.350 | 120.028 | 123.540 | 125.014 |
| generated-30000 | sorted | Paired Kujo fd | 158.483 | 39.246 | 117.469 | 120.404 | 121.391 |
| generated-30000 | sorted | Blood bfd | 166.935 | 41.411 | 125.121 | 125.524 | 125.713 |
| generated-30000 | traversal-only | kujo find | 145.363 | 24.480 | 119.111 | 120.755 | 122.749 |
| generated-30000 | traversal-only | Kujo fd | 143.257 | 24.100 | 117.820 | 119.154 | 121.551 |
| generated-30000 | traversal-only | Paired kujo find | 149.302 | 24.736 | 118.912 | 124.578 | 124.950 |
| generated-30000 | traversal-only | Paired Kujo fd | 141.485 | 24.490 | 114.847 | 117.213 | 118.625 |
| generated-30000 | traversal-only | Blood bfd | 149.633 | 26.013 | 119.224 | 123.655 | 124.892 |
| generated-30000 | first | kujo find | 9.416 | 2.116 | 7.044 | 7.461 | 7.480 |
| generated-30000 | first | Kujo fd | 8.498 | 1.882 | 6.090 | 6.517 | 6.661 |
| generated-30000 | first | Paired kujo find | 9.675 | 2.086 | 7.188 | 7.585 | 7.685 |
| generated-30000 | first | Paired Kujo fd | 8.549 | 2.038 | 6.375 | 6.511 | 7.196 |
| generated-30000 | first | Blood bfd | 11.433 | 2.469 | 8.568 | 8.883 | 9.018 |
| generated-30000 | startup | kujo find | 7.790 | 1.710 | 6.054 | 6.080 | 6.155 |
| generated-30000 | startup | Kujo fd | 7.140 | 1.782 | 5.352 | 5.516 | 6.369 |
| generated-30000 | startup | Paired kujo find | 8.207 | 1.932 | 6.236 | 6.236 | 6.454 |
| generated-30000 | startup | Paired Kujo fd | 7.803 | 1.833 | 5.823 | 5.833 | 6.173 |
| generated-30000 | startup | Blood bfd | 10.442 | 2.082 | 7.866 | 8.437 | 8.852 |
| linux-6.12 | default | kujo find | 1252.746 | 165.692 | 1037.150 | 1086.032 | 1093.046 |
| linux-6.12 | default | Kujo fd | 1280.146 | 168.271 | 1102.054 | 1110.754 | 1122.111 |
| linux-6.12 | default | Paired kujo find | 1291.753 | 168.019 | 1088.941 | 1122.107 | 1136.358 |
| linux-6.12 | default | Paired Kujo fd | 1292.724 | 169.530 | 1095.996 | 1121.006 | 1128.136 |
| linux-6.12 | default | Blood bfd | 1288.506 | 170.461 | 1090.690 | 1119.416 | 1186.261 |
| linux-6.12 | all | kujo find | 1253.353 | 158.159 | 1079.648 | 1095.824 | 1165.779 |
| linux-6.12 | all | Kujo fd | 1266.303 | 161.001 | 1068.638 | 1106.960 | 1208.371 |
| linux-6.12 | all | Paired kujo find | 1272.300 | 160.084 | 1058.939 | 1112.932 | 1119.840 |
| linux-6.12 | all | Paired Kujo fd | 1252.659 | 158.180 | 1078.112 | 1092.889 | 1145.587 |
| linux-6.12 | all | Blood bfd | 1282.693 | 164.866 | 1064.482 | 1109.360 | 1140.736 |
| linux-6.12 | extension | kujo find | 1259.181 | 159.267 | 1038.683 | 1094.719 | 1117.101 |
| linux-6.12 | extension | Kujo fd | 1237.692 | 157.365 | 1049.893 | 1080.327 | 1245.724 |
| linux-6.12 | extension | Paired kujo find | 1258.128 | 158.671 | 1075.022 | 1097.916 | 1120.494 |
| linux-6.12 | extension | Paired Kujo fd | 1248.981 | 161.593 | 1055.021 | 1085.853 | 1099.482 |
| linux-6.12 | extension | Blood bfd | 1257.173 | 161.588 | 1073.689 | 1098.053 | 1122.692 |
| linux-6.12 | regex | kujo find | 1194.712 | 154.132 | 1030.483 | 1041.354 | 1080.615 |
| linux-6.12 | regex | Kujo fd | 1189.344 | 154.806 | 1021.976 | 1036.406 | 1081.803 |
| linux-6.12 | regex | Paired kujo find | 1183.453 | 155.582 | 1020.828 | 1027.863 | 1051.407 |
| linux-6.12 | regex | Paired Kujo fd | 1183.851 | 155.264 | 1012.900 | 1029.961 | 1065.790 |
| linux-6.12 | regex | Blood bfd | 1204.958 | 163.084 | 1035.329 | 1041.874 | 1149.768 |
| linux-6.12 | metadata | kujo find | 1439.707 | 414.200 | 998.637 | 1022.096 | 1044.362 |
| linux-6.12 | metadata | Kujo fd | 1434.097 | 416.514 | 998.257 | 1018.711 | 1024.125 |
| linux-6.12 | metadata | Paired kujo find | 1431.538 | 418.746 | 983.339 | 1012.792 | 1091.295 |
| linux-6.12 | metadata | Paired Kujo fd | 1430.229 | 420.492 | 1003.464 | 1009.760 | 1131.699 |
| linux-6.12 | metadata | Blood bfd | 1432.613 | 428.843 | 994.897 | 1003.770 | 1038.573 |
| linux-6.12 | sorted | kujo find | 1302.654 | 190.395 | 1079.252 | 1112.259 | 1139.114 |
| linux-6.12 | sorted | Kujo fd | 1292.911 | 187.593 | 1085.572 | 1105.486 | 1131.543 |
| linux-6.12 | sorted | Paired kujo find | 1299.128 | 187.764 | 1095.865 | 1111.341 | 1137.559 |
| linux-6.12 | sorted | Paired Kujo fd | 1308.588 | 190.384 | 1100.607 | 1121.025 | 1154.348 |
| linux-6.12 | sorted | Blood bfd | 1318.542 | 193.378 | 1083.898 | 1124.165 | 1149.507 |
| linux-6.12 | traversal-only | kujo find | 1280.079 | 161.285 | 1084.105 | 1124.010 | 1155.243 |
| linux-6.12 | traversal-only | Kujo fd | 1268.222 | 157.724 | 1089.207 | 1110.498 | 1137.780 |
| linux-6.12 | traversal-only | Paired kujo find | 1267.995 | 156.842 | 1091.268 | 1109.782 | 1120.731 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1258.607 | 156.761 | 1088.736 | 1101.846 | 1110.694 |
| linux-6.12 | traversal-only | Blood bfd | 1287.572 | 163.360 | 1102.704 | 1123.593 | 1147.101 |
| linux-6.12 | first | kujo find | 10.074 | 2.118 | 7.494 | 7.894 | 7.956 |
| linux-6.12 | first | Kujo fd | 8.608 | 1.918 | 6.590 | 6.690 | 6.765 |
| linux-6.12 | first | Paired kujo find | 10.318 | 2.183 | 7.916 | 8.137 | 8.272 |
| linux-6.12 | first | Paired Kujo fd | 9.250 | 2.072 | 6.830 | 7.146 | 7.399 |
| linux-6.12 | first | Blood bfd | 12.590 | 2.629 | 9.555 | 9.961 | 10.216 |
| linux-6.12 | startup | kujo find | 8.031 | 1.847 | 5.891 | 6.177 | 6.538 |
| linux-6.12 | startup | Kujo fd | 7.620 | 1.823 | 5.572 | 5.797 | 5.873 |
| linux-6.12 | startup | Paired kujo find | 8.438 | 1.901 | 6.286 | 6.430 | 6.537 |
| linux-6.12 | startup | Paired Kujo fd | 7.904 | 1.781 | 5.729 | 6.123 | 6.576 |
| linux-6.12 | startup | Blood bfd | 10.938 | 2.228 | 8.011 | 8.772 | 9.648 |
| kubernetes-v1.32.0 | default | kujo find | 1009.038 | 139.065 | 865.571 | 871.570 | 882.091 |
| kubernetes-v1.32.0 | default | Kujo fd | 1006.939 | 137.901 | 860.711 | 869.616 | 881.318 |
| kubernetes-v1.32.0 | default | Paired kujo find | 1014.707 | 137.745 | 860.100 | 872.458 | 886.449 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1025.680 | 140.775 | 855.369 | 886.956 | 894.871 |
| kubernetes-v1.32.0 | default | Blood bfd | 1017.458 | 136.724 | 870.638 | 880.734 | 886.940 |
| kubernetes-v1.32.0 | all | kujo find | 1017.886 | 120.430 | 845.600 | 897.456 | 918.186 |
| kubernetes-v1.32.0 | all | Kujo fd | 1019.837 | 119.814 | 845.178 | 900.189 | 913.626 |
| kubernetes-v1.32.0 | all | Paired kujo find | 1018.488 | 119.412 | 862.607 | 898.371 | 915.888 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 1001.144 | 121.099 | 845.106 | 880.045 | 943.792 |
| kubernetes-v1.32.0 | all | Blood bfd | 1000.720 | 123.726 | 866.817 | 879.318 | 930.636 |
| kubernetes-v1.32.0 | extension | kujo find | 1155.218 | 118.786 | 916.198 | 1036.432 | 1063.506 |
| kubernetes-v1.32.0 | extension | Kujo fd | 1149.697 | 118.870 | 907.006 | 1032.128 | 1075.002 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 1169.341 | 120.629 | 929.624 | 1049.993 | 1078.326 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 1153.926 | 119.890 | 912.574 | 1034.036 | 1051.596 |
| kubernetes-v1.32.0 | extension | Blood bfd | 1159.091 | 121.250 | 920.557 | 1036.723 | 1092.538 |
| kubernetes-v1.32.0 | regex | kujo find | 1100.236 | 118.556 | 955.906 | 983.259 | 995.237 |
| kubernetes-v1.32.0 | regex | Kujo fd | 1085.718 | 118.376 | 954.906 | 964.276 | 976.271 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 1099.411 | 119.388 | 959.670 | 980.679 | 1005.647 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 1102.101 | 121.262 | 971.683 | 979.924 | 1013.989 |
| kubernetes-v1.32.0 | regex | Blood bfd | 1103.148 | 122.746 | 964.303 | 979.649 | 981.961 |
| kubernetes-v1.32.0 | metadata | kujo find | 1152.008 | 192.460 | 939.023 | 960.224 | 1012.024 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1169.111 | 195.946 | 962.392 | 973.194 | 1123.311 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1181.945 | 195.385 | 970.847 | 987.780 | 1019.664 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1198.950 | 196.623 | 991.329 | 1004.498 | 1017.254 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1153.034 | 199.052 | 947.517 | 953.971 | 1013.461 |
| kubernetes-v1.32.0 | sorted | kujo find | 1137.509 | 134.285 | 949.688 | 1003.224 | 1020.393 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 1114.523 | 138.589 | 966.510 | 974.533 | 1004.984 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 1117.066 | 137.849 | 944.958 | 979.217 | 1030.189 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1116.786 | 139.291 | 957.029 | 977.495 | 1027.958 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 1101.950 | 137.476 | 940.321 | 968.273 | 973.775 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 1112.395 | 121.048 | 952.013 | 992.963 | 1012.480 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 1098.603 | 118.349 | 946.339 | 980.254 | 996.134 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 1113.005 | 121.285 | 957.238 | 993.844 | 1019.395 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 1111.982 | 121.955 | 967.859 | 992.637 | 996.535 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 1134.758 | 123.073 | 969.508 | 1011.465 | 1038.241 |
| kubernetes-v1.32.0 | first | kujo find | 10.523 | 2.097 | 8.095 | 8.449 | 8.920 |
| kubernetes-v1.32.0 | first | Kujo fd | 9.500 | 2.040 | 6.937 | 7.596 | 8.260 |
| kubernetes-v1.32.0 | first | Paired kujo find | 10.592 | 2.154 | 8.343 | 8.462 | 8.734 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 9.733 | 2.054 | 6.674 | 7.705 | 8.103 |
| kubernetes-v1.32.0 | first | Blood bfd | 13.034 | 2.566 | 10.228 | 10.512 | 11.381 |
| kubernetes-v1.32.0 | startup | kujo find | 8.731 | 1.904 | 6.577 | 6.777 | 7.646 |
| kubernetes-v1.32.0 | startup | Kujo fd | 8.176 | 1.834 | 6.203 | 6.356 | 7.513 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 9.038 | 2.002 | 6.930 | 6.998 | 8.628 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 8.602 | 1.930 | 6.611 | 6.670 | 7.579 |
| kubernetes-v1.32.0 | startup | Blood bfd | 12.837 | 2.349 | 8.834 | 10.430 | 11.694 |
| generated-wide-16384 | default | kujo find | 822.928 | 98.745 | 7.293 | 723.169 | 736.381 |
| generated-wide-16384 | default | Kujo fd | 813.736 | 99.571 | 705.544 | 715.383 | 732.816 |
| generated-wide-16384 | default | Paired kujo find | 822.503 | 99.996 | 698.260 | 720.977 | 726.873 |
| generated-wide-16384 | default | Paired Kujo fd | 817.509 | 100.085 | 698.836 | 716.954 | 740.604 |
| generated-wide-16384 | default | Blood bfd | 832.195 | 101.725 | 700.922 | 730.714 | 738.857 |
| generated-wide-16384 | all | kujo find | 815.186 | 97.942 | 708.745 | 719.357 | 798.199 |
| generated-wide-16384 | all | Kujo fd | 822.320 | 98.930 | 708.077 | 723.737 | 738.807 |
| generated-wide-16384 | all | Paired kujo find | 835.691 | 98.871 | 724.955 | 736.464 | 748.208 |
| generated-wide-16384 | all | Paired Kujo fd | 846.176 | 97.337 | 718.389 | 744.364 | 753.404 |
| generated-wide-16384 | all | Blood bfd | 817.715 | 100.250 | 713.975 | 717.465 | 747.766 |
| generated-wide-16384 | extension | kujo find | 847.794 | 101.005 | 730.329 | 746.327 | 763.781 |
| generated-wide-16384 | extension | Kujo fd | 843.043 | 100.996 | 738.603 | 742.327 | 775.780 |
| generated-wide-16384 | extension | Paired kujo find | 834.951 | 99.940 | 707.227 | 736.731 | 766.393 |
| generated-wide-16384 | extension | Paired Kujo fd | 841.690 | 101.069 | 719.498 | 739.604 | 749.960 |
| generated-wide-16384 | extension | Blood bfd | 861.072 | 102.505 | 741.009 | 760.839 | 903.313 |
| generated-wide-16384 | traversal-only | kujo find | 801.828 | 98.192 | 666.403 | 705.046 | 732.399 |
| generated-wide-16384 | traversal-only | Kujo fd | 814.964 | 97.893 | 658.194 | 711.171 | 740.503 |
| generated-wide-16384 | traversal-only | Paired kujo find | 806.284 | 98.524 | 676.887 | 707.520 | 727.016 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 809.341 | 98.666 | 683.863 | 710.675 | 721.929 |
| generated-wide-16384 | traversal-only | Blood bfd | 816.144 | 99.166 | 660.834 | 716.827 | 766.189 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.308 | 1.502 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.511 | 1.512 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.634 | 1.633 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.902 | 1.604 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 3.932 | 1.747 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.923 | 0.539 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.770 | 0.486 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.782 | 0.502 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 1.199 | 0.656 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.827 | 0.501 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 4.693 | 2.223 | 3.141 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 4.964 | 2.506 | 3.205 |
| source | kujo-fd | cold | 8 | 7 | 30 | 5.059 | 2.494 | 3.783 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 5.222 | 1.805 | 2.594 |
| source | bfd | cold | 8 | 7 | 30 | 4.799 | 2.636 | 8.068 |
| source | kujo | warm | 8 | 7 | 30 | 1.375 | 0.790 | 3.834 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.323 | 0.803 | 2.371 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.399 | 0.670 | 3.953 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.371 | 0.691 | 2.965 |
| source | bfd | warm | 8 | 7 | 30 | 1.178 | 0.702 | 6.828 |
| wide | kujo | cold | 1 | 0 | 8210 | 940.065 | 148.765 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 1002.304 | 155.588 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 892.081 | 140.685 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 1021.130 | 151.006 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 1002.300 | 148.865 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 211.306 | 105.813 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 215.595 | 107.794 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 207.002 | 102.610 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 221.349 | 109.787 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 213.169 | 106.619 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1274.842 | 212.719 | 5.217 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1340.937 | 203.585 | 4.911 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1286.132 | 212.566 | 4.912 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1278.909 | 201.698 | 5.079 |
| wide | bfd | cold | 8 | 7 | 8198 | 1264.999 | 197.142 | 7.880 |
| wide | kujo | warm | 8 | 7 | 8210 | 371.223 | 184.521 | 4.101 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 368.242 | 189.845 | 3.513 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 374.871 | 187.310 | 4.793 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 379.111 | 186.144 | 4.404 |
| wide | bfd | warm | 8 | 7 | 8198 | 370.764 | 184.150 | 6.542 |
| source-default | kujo | cold | 1 | 0 | 30 | 3.502 | 3.882 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 3.878 | 4.188 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 4.182 | 4.132 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 4.138 | 4.065 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 3.730 | 3.941 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.812 | 0.864 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.771 | 0.890 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.841 | 1.192 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 1.046 | 1.161 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.892 | 0.916 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 4.915 | 4.670 | 3.405 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 5.173 | 5.269 | 3.389 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 4.651 | 4.505 | 3.767 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 5.164 | 5.080 | 3.065 |
| source-default | bfd | cold | 8 | 7 | 30 | 4.961 | 5.304 | 8.415 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.366 | 1.139 | 3.866 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.627 | 1.169 | 4.143 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.329 | 1.201 | 3.738 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.343 | 1.102 | 3.016 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.382 | 1.073 | 5.635 |
| generated-default | kujo | cold | 1 | 0 | 314 | 39.619 | 33.937 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 40.699 | 36.668 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 38.096 | 33.146 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 38.542 | 34.413 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 43.921 | 37.396 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 9.421 | 4.619 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 10.283 | 4.888 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 9.044 | 4.471 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 10.900 | 5.246 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 9.145 | 4.444 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 129.412 | 79.470 | 162.023 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 130.754 | 63.079 | 152.923 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 101.987 | 86.342 | 141.316 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 107.471 | 104.217 | 154.415 |
| generated-default | bfd | cold | 8 | 7 | 314 | 122.532 | 102.166 | 154.721 |
| generated-default | kujo | warm | 8 | 7 | 314 | 14.345 | 7.301 | 85.881 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 15.645 | 7.915 | 88.487 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 14.576 | 7.364 | 88.192 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 14.805 | 6.985 | 78.710 |
| generated-default | bfd | warm | 8 | 7 | 314 | 15.386 | 6.483 | 77.330 |
