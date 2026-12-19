Of 36 previous losses, 20 now win. 16 still lose and 25 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.163147 | -0.404598 | 0.863537 | 3.952000 | -6 | 0 | -1048 |
| Synthetic cold | kujo-source | all | kujo find | 1 | 0.046410 | -1.651312 | 0.006645 | 2.971000 | -6 | 0 | -1400 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.497141 | 0.579704 | 1.482632 | 3.213000 | -2 | 0 | -632 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.072218 | 0.394460 | -3.818475 | 3.903000 | -39 | -4 | -1072 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | -0.451191 | 0.580014 | 1.522526 | 3.227000 | -44 | -4 | -1176 |
| Synthetic cold | kujo-source | extension | Kujo fd | 8 | -2.076967 | 0.778665 | 2.196976 | 3.052000 | -49 | -4 | -1632 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -0.038769 | 0.586282 | 1.010224 | 8.495000 | -38 | -8 | -1432 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.349427 | 1.008364 | 0.872774 | 8.443000 | -43 | -8 | -1888 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | -0.549010 | 0.029847 | 0.063509 | 3.255000 | -28 | -6 | -664 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -4.588741 | 15.215937 | 19.288711 | 39.899000 | -7 | 0 | -1408 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | 4.636637 | -5.508001 | 1.658483 | 38.658000 | -8 | 0 | -1424 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -1.013336 | 5.398471 | 18.230617 | 38.433000 | -3 | 0 | -640 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.084298 | 1.911219 | 1.437845 | 24.415000 | 51 | -4 | -184 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | -0.282767 | 0.063028 | -0.119693 | 53.025000 | 59 | 7 | -520 |
| Synthetic cold | generated-30000 | all | Kujo fd | 8 | -1.098960 | 0.422098 | -1.659240 | 52.548000 | 44 | -4 | -1336 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -0.035804 | 4.447939 | 3.977169 | 52.408000 | 75 | 3 | -264 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | 0.614844 | 0.625058 | 1.599453 | 52.181000 | 84 | 4 | -1080 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 1.241028 | 0.201657 | 1.190563 | 51.831000 | 87 | 6 | 248 |
| Production warm | kubernetes-v1.32.0 | extension | kujo find | 1 | -1.613776 | 0.374899 | 0.049743 | 45.775000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -1.640577 | 0.416767 | -0.005050 | 45.803000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 9.540089 | -3.498788 | 32.966434 | 272.667000 | -13 | 0 | -1656 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.662996 | -6.509591 | -8.893496 | 263.802000 | -17 | 0 | -2112 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -22.760925 | 32.112217 | 22.009684 | 259.379000 | -7 | -1 | -1152 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 3.198743 | -5.160788 | -19.259182 | 246.419000 | -12 | -1 | -1608 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 12.524530 | -28.431843 | -14.729574 | 234.749000 | -8 | -1 | -1424 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 19.967983 | -9.544325 | -7.341782 | 240.161000 | -13 | 0 | -1880 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 7.396717 | -36.009791 | -16.419076 | 240.042000 | -3 | 0 | -640 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -2.313308 | 5.101684 | 33.057377 | 240.833000 | -9 | 0 | -1096 |
| Production cold | linux-6.12 | default | kujo find | 8 | -4.020699 | 2.849892 | 12.691207 | 323.384000 | -18 | 16 | -784 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 7.026706 | -6.758535 | -1.010018 | 321.067000 | -25 | 23 | -1600 |
| Production cold | linux-6.12 | all | kujo find | 8 | 2.178110 | -3.468684 | 7.265453 | 306.723000 | -30 | -19 | -520 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 9.334334 | -3.089767 | 5.277769 | 301.424000 | -22 | 3 | -264 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | 20.242181 | -7.635232 | 0.741603 | 301.357000 | -24 | 17 | -1080 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -21.362156 | 6.805782 | -0.910201 | 338.414000 | -15 | -15 | -520 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | 0.426987 | 2.122744 | 5.826290 | 300.193000 | -26 | -36 | -568 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 2.545537 | 39.269201 | 40.782489 | 219.264000 | 8 | 0 | 1312 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -12.694831 | 17.075295 | -37.673705 | 217.661000 | 3 | 1 | 536 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 2.695289 | -13.477269 | -13.778937 | 185.997000 | -7 | 1 | -1408 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 16.651862 | -37.207497 | -16.820679 | 185.496000 | -12 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -3.831448 | 21.225217 | 12.870180 | 192.010000 | -6 | 0 | -1152 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 9.153298 | 0.068492 | 5.608257 | 180.541000 | -11 | 0 | -1608 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -20.324276 | 3.434181 | 11.460248 | 188.676000 | -12 | 0 | -1880 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 19.063272 | -34.151900 | 25.067919 | 204.299000 | -12 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 21.319733 | -7.121113 | -5.897275 | 188.463000 | -9 | 1 | -1096 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 26.090113 | 0.481138 | -8.313305 | 272.043000 | -11 | 0 | 1776 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 17.529590 | -3.033488 | 11.675943 | 268.132000 | -16 | 11 | 680 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 3.720713 | 13.821103 | 13.974216 | 229.838000 | -6 | -2 | -272 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 2.261553 | 8.188354 | 16.100675 | 226.981000 | -17 | 6 | -1088 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 7.482391 | 5.097612 | 4.291977 | 224.701000 | -11 | -15 | -536 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 0.002970 | 0.247383 | -2.784028 | 226.068000 | -11 | -9 | -1352 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 6.878364 | 4.582638 | 4.140367 | 445.953000 | -13 | -39 | -240 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 15.215686 | -4.735588 | -4.196136 | 443.664000 | -19 | -48 | -1056 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.214564 | 7.923715 | -4.364579 | 243.619000 | -3 | 5 | -520 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 3.900818 | 14.627171 | -4.860225 | 246.360000 | -3 | -5 | -1336 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 0.936420 | 1.593214 | 9.006518 | 225.203000 | -10 | -2 | 248 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 1.545964 | -1.164857 | 3.539430 | 225.505000 | -17 | -9 | -568 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -5.879344 | 3.189787 | 24.887488 | 165.897000 | -12 | 0 | -1864 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -14.645383 | 50.153717 | 44.163097 | 166.501000 | -11 | 0 | -1608 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -30.693823 | 0.150593 | -1.000178 | 193.887000 | -11 | 1 | -520 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -33.484345 | 2.572750 | 4.633294 | 194.177000 | 11 | -32 | 248 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -4.500856 | 1.646640 | -0.066045 | 193.688000 | 10 | -25 | -568 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 14.825 | 3.952 | 10.554 | 11.032 | 13.597 |
| kujo-source | default | Kujo fd | 13.048 | 3.744 | 9.155 | 9.434 | 9.822 |
| kujo-source | default | Paired kujo find | 13.961 | 3.935 | 9.770 | 10.002 | 10.325 |
| kujo-source | default | Paired Kujo fd | 13.396 | 3.822 | 9.570 | 9.630 | 10.113 |
| kujo-source | default | Blood bfd | 15.229 | 4.070 | 11.070 | 11.111 | 11.190 |
| kujo-source | all | kujo find | 10.788 | 2.971 | 7.787 | 7.813 | 7.817 |
| kujo-source | all | Kujo fd | 10.467 | 2.855 | 6.681 | 7.639 | 8.391 |
| kujo-source | all | Paired kujo find | 10.782 | 3.117 | 7.492 | 7.565 | 12.471 |
| kujo-source | all | Paired Kujo fd | 10.148 | 2.882 | 7.192 | 7.219 | 7.494 |
| kujo-source | all | Blood bfd | 12.440 | 3.316 | 9.044 | 9.111 | 9.329 |
| kujo-source | extension | kujo find | 11.880 | 3.021 | 7.460 | 8.859 | 9.401 |
| kujo-source | extension | Kujo fd | 9.832 | 2.802 | 6.756 | 6.901 | 8.134 |
| kujo-source | extension | Paired kujo find | 13.078 | 3.280 | 8.654 | 9.911 | 10.022 |
| kujo-source | extension | Paired Kujo fd | 10.166 | 2.923 | 6.815 | 7.184 | 10.072 |
| kujo-source | extension | Blood bfd | 12.606 | 3.390 | 8.155 | 9.247 | 11.832 |
| kujo-source | regex | kujo find | 13.006 | 2.859 | 9.437 | 10.183 | 12.409 |
| kujo-source | regex | Kujo fd | 12.962 | 2.767 | 7.697 | 10.195 | 13.028 |
| kujo-source | regex | Paired kujo find | 11.461 | 3.090 | 7.902 | 8.371 | 8.737 |
| kujo-source | regex | Paired Kujo fd | 10.523 | 2.871 | 7.062 | 7.709 | 11.360 |
| kujo-source | regex | Blood bfd | 14.358 | 3.517 | 10.473 | 10.728 | 13.647 |
| kujo-source | metadata | kujo find | 12.706 | 3.984 | 8.218 | 8.722 | 9.318 |
| kujo-source | metadata | Kujo fd | 11.632 | 3.794 | 6.548 | 7.126 | 9.100 |
| kujo-source | metadata | Paired kujo find | 12.184 | 4.203 | 7.633 | 7.981 | 8.932 |
| kujo-source | metadata | Paired Kujo fd | 11.543 | 3.830 | 6.965 | 7.713 | 10.754 |
| kujo-source | metadata | Blood bfd | 13.959 | 4.346 | 8.679 | 9.613 | 9.955 |
| kujo-source | sorted | kujo find | 18.826 | 8.407 | 9.349 | 10.473 | 11.455 |
| kujo-source | sorted | Kujo fd | 18.598 | 8.091 | 9.927 | 10.158 | 10.966 |
| kujo-source | sorted | Paired kujo find | 19.065 | 8.459 | 10.570 | 10.670 | 11.555 |
| kujo-source | sorted | Paired Kujo fd | 18.114 | 8.236 | 9.863 | 9.878 | 12.000 |
| kujo-source | sorted | Blood bfd | 19.471 | 9.090 | 10.381 | 10.489 | 13.292 |
| kujo-source | traversal-only | kujo find | 13.209 | 3.213 | 8.513 | 10.153 | 15.534 |
| kujo-source | traversal-only | Kujo fd | 10.357 | 2.901 | 7.226 | 7.456 | 7.633 |
| kujo-source | traversal-only | Paired kujo find | 11.726 | 3.154 | 7.924 | 8.608 | 12.963 |
| kujo-source | traversal-only | Paired Kujo fd | 10.310 | 3.004 | 7.257 | 7.316 | 7.571 |
| kujo-source | traversal-only | Blood bfd | 12.629 | 3.651 | 8.813 | 9.156 | 9.352 |
| kujo-source | first | kujo find | 8.160 | 2.283 | 5.559 | 5.941 | 6.460 |
| kujo-source | first | Kujo fd | 6.783 | 2.147 | 4.518 | 4.672 | 4.939 |
| kujo-source | first | Paired kujo find | 8.747 | 2.444 | 5.526 | 6.318 | 7.031 |
| kujo-source | first | Paired Kujo fd | 7.029 | 2.200 | 4.672 | 4.829 | 4.940 |
| kujo-source | first | Blood bfd | 9.879 | 2.783 | 6.926 | 7.210 | 9.209 |
| kujo-source | startup | kujo find | 6.949 | 2.287 | 4.400 | 4.635 | 4.958 |
| kujo-source | startup | Kujo fd | 6.235 | 2.082 | 3.858 | 4.275 | 4.513 |
| kujo-source | startup | Paired kujo find | 7.084 | 2.267 | 4.601 | 4.905 | 5.747 |
| kujo-source | startup | Paired Kujo fd | 6.461 | 2.115 | 4.156 | 4.277 | 7.859 |
| kujo-source | startup | Blood bfd | 8.484 | 2.392 | 5.946 | 5.998 | 7.251 |
| generated-30000 | default | kujo find | 57.487 | 16.731 | 39.701 | 40.756 | 48.287 |
| generated-30000 | default | Kujo fd | 61.081 | 17.230 | 43.220 | 44.530 | 47.686 |
| generated-30000 | default | Paired kujo find | 62.202 | 17.119 | 40.616 | 45.795 | 50.305 |
| generated-30000 | default | Paired Kujo fd | 60.019 | 17.705 | 40.377 | 42.554 | 44.562 |
| generated-30000 | default | Blood bfd | 65.448 | 17.096 | 41.924 | 48.352 | 48.929 |
| generated-30000 | all | kujo find | 145.339 | 39.899 | 87.047 | 103.181 | 105.440 |
| generated-30000 | all | Kujo fd | 125.362 | 38.719 | 82.735 | 86.643 | 91.124 |
| generated-30000 | all | Paired kujo find | 126.050 | 39.875 | 85.693 | 86.274 | 90.694 |
| generated-30000 | all | Paired Kujo fd | 126.035 | 38.711 | 80.468 | 88.050 | 93.172 |
| generated-30000 | all | Blood bfd | 130.123 | 41.514 | 88.234 | 88.609 | 89.242 |
| generated-30000 | extension | kujo find | 122.625 | 38.823 | 82.548 | 83.355 | 92.120 |
| generated-30000 | extension | Kujo fd | 129.543 | 39.175 | 82.195 | 91.241 | 94.318 |
| generated-30000 | extension | Paired kujo find | 125.544 | 39.330 | 85.808 | 88.662 | 91.461 |
| generated-30000 | extension | Paired Kujo fd | 128.225 | 38.992 | 87.061 | 89.233 | 94.431 |
| generated-30000 | extension | Blood bfd | 133.987 | 41.378 | 90.912 | 92.609 | 99.942 |
| generated-30000 | regex | kujo find | 128.093 | 38.658 | 86.922 | 88.670 | 90.441 |
| generated-30000 | regex | Kujo fd | 132.528 | 39.286 | 86.621 | 93.912 | 94.488 |
| generated-30000 | regex | Paired kujo find | 126.434 | 39.207 | 84.092 | 87.096 | 88.423 |
| generated-30000 | regex | Paired Kujo fd | 134.882 | 37.747 | 78.755 | 94.606 | 100.326 |
| generated-30000 | regex | Blood bfd | 133.601 | 41.271 | 87.075 | 92.330 | 95.569 |
| generated-30000 | metadata | kujo find | 343.993 | 238.144 | 95.625 | 103.948 | 108.683 |
| generated-30000 | metadata | Kujo fd | 338.219 | 238.044 | 93.741 | 97.435 | 103.035 |
| generated-30000 | metadata | Paired kujo find | 344.855 | 239.641 | 89.961 | 105.797 | 107.327 |
| generated-30000 | metadata | Paired Kujo fd | 335.881 | 237.516 | 94.795 | 96.084 | 98.365 |
| generated-30000 | metadata | Blood bfd | 357.248 | 245.372 | 98.661 | 110.441 | 118.908 |
| generated-30000 | sorted | kujo find | 141.585 | 51.603 | 82.573 | 88.055 | 93.509 |
| generated-30000 | sorted | Kujo fd | 144.715 | 52.113 | 87.476 | 92.602 | 98.282 |
| generated-30000 | sorted | Paired kujo find | 145.043 | 53.147 | 87.580 | 93.826 | 94.143 |
| generated-30000 | sorted | Paired Kujo fd | 139.946 | 53.118 | 85.004 | 86.694 | 103.825 |
| generated-30000 | sorted | Blood bfd | 149.817 | 55.087 | 92.434 | 93.447 | 94.730 |
| generated-30000 | traversal-only | kujo find | 138.972 | 38.433 | 99.675 | 100.539 | 119.191 |
| generated-30000 | traversal-only | Kujo fd | 127.763 | 38.791 | 86.226 | 89.957 | 96.325 |
| generated-30000 | traversal-only | Paired kujo find | 120.741 | 37.859 | 80.877 | 84.329 | 89.393 |
| generated-30000 | traversal-only | Paired Kujo fd | 131.410 | 39.306 | 90.806 | 91.364 | 105.897 |
| generated-30000 | traversal-only | Blood bfd | 133.573 | 40.612 | 90.566 | 94.865 | 97.296 |
| generated-30000 | first | kujo find | 8.405 | 2.349 | 5.416 | 6.056 | 6.074 |
| generated-30000 | first | Kujo fd | 7.028 | 2.185 | 4.339 | 4.839 | 4.843 |
| generated-30000 | first | Paired kujo find | 8.486 | 2.604 | 5.728 | 5.977 | 6.023 |
| generated-30000 | first | Paired Kujo fd | 7.338 | 2.251 | 4.662 | 4.965 | 5.671 |
| generated-30000 | first | Blood bfd | 9.843 | 2.823 | 6.752 | 6.978 | 7.414 |
| generated-30000 | startup | kujo find | 7.188 | 2.318 | 4.535 | 4.870 | 5.622 |
| generated-30000 | startup | Kujo fd | 6.650 | 2.114 | 4.234 | 4.536 | 4.692 |
| generated-30000 | startup | Paired kujo find | 7.005 | 2.284 | 4.214 | 4.721 | 5.003 |
| generated-30000 | startup | Paired Kujo fd | 6.524 | 2.141 | 3.914 | 4.383 | 4.845 |
| generated-30000 | startup | Blood bfd | 11.607 | 2.582 | 5.777 | 9.025 | 10.990 |
| linux-6.12 | default | kujo find | 1081.050 | 272.667 | 792.962 | 814.906 | 851.933 |
| linux-6.12 | default | Kujo fd | 1078.039 | 263.802 | 761.536 | 816.523 | 828.252 |
| linux-6.12 | default | Paired kujo find | 1048.084 | 262.607 | 779.655 | 781.949 | 815.129 |
| linux-6.12 | default | Paired Kujo fd | 1086.933 | 262.742 | 790.835 | 833.800 | 848.079 |
| linux-6.12 | default | Blood bfd | 1084.549 | 258.426 | 801.471 | 823.939 | 829.243 |
| linux-6.12 | all | kujo find | 1073.002 | 260.203 | 797.609 | 824.887 | 858.927 |
| linux-6.12 | all | Kujo fd | 1070.334 | 248.553 | 806.537 | 820.763 | 830.380 |
| linux-6.12 | all | Paired kujo find | 1077.383 | 247.505 | 769.262 | 831.006 | 841.420 |
| linux-6.12 | all | Paired Kujo fd | 1093.557 | 246.521 | 780.735 | 847.036 | 883.001 |
| linux-6.12 | all | Blood bfd | 1079.956 | 252.617 | 814.368 | 830.070 | 854.615 |
| linux-6.12 | extension | kujo find | 1094.690 | 259.379 | 809.857 | 835.053 | 861.401 |
| linux-6.12 | extension | Kujo fd | 1057.417 | 246.419 | 802.992 | 815.232 | 828.978 |
| linux-6.12 | extension | Paired kujo find | 1072.680 | 252.639 | 809.585 | 818.133 | 848.867 |
| linux-6.12 | extension | Paired Kujo fd | 1076.676 | 249.189 | 824.766 | 829.263 | 842.500 |
| linux-6.12 | extension | Blood bfd | 1062.578 | 249.495 | 808.634 | 810.427 | 900.381 |
| linux-6.12 | regex | kujo find | 1021.227 | 234.749 | 762.781 | 786.899 | 817.654 |
| linux-6.12 | regex | Kujo fd | 1040.114 | 240.161 | 760.652 | 794.757 | 818.041 |
| linux-6.12 | regex | Paired kujo find | 1035.956 | 236.473 | 766.272 | 790.970 | 819.382 |
| linux-6.12 | regex | Paired Kujo fd | 1047.456 | 250.126 | 783.450 | 800.753 | 817.363 |
| linux-6.12 | regex | Blood bfd | 1049.659 | 246.343 | 792.981 | 803.193 | 814.156 |
| linux-6.12 | metadata | kujo find | 1610.450 | 757.257 | 832.266 | 839.739 | 874.120 |
| linux-6.12 | metadata | Kujo fd | 1619.339 | 766.874 | 830.138 | 852.274 | 872.031 |
| linux-6.12 | metadata | Paired kujo find | 1616.863 | 760.741 | 784.739 | 856.589 | 909.191 |
| linux-6.12 | metadata | Paired Kujo fd | 1635.463 | 776.817 | 806.363 | 858.646 | 958.706 |
| linux-6.12 | metadata | Blood bfd | 1646.507 | 790.964 | 846.072 | 861.900 | 876.574 |
| linux-6.12 | sorted | kujo find | 1075.448 | 275.413 | 777.534 | 800.859 | 831.276 |
| linux-6.12 | sorted | Kujo fd | 1065.375 | 275.561 | 776.823 | 789.806 | 820.218 |
| linux-6.12 | sorted | Paired kujo find | 1072.012 | 277.649 | 791.298 | 794.443 | 799.520 |
| linux-6.12 | sorted | Paired Kujo fd | 1055.804 | 269.482 | 777.608 | 780.887 | 799.272 |
| linux-6.12 | sorted | Blood bfd | 1103.727 | 289.497 | 772.591 | 801.442 | 849.013 |
| linux-6.12 | traversal-only | kujo find | 1047.997 | 240.042 | 797.820 | 812.007 | 901.218 |
| linux-6.12 | traversal-only | Kujo fd | 1089.108 | 240.833 | 802.022 | 840.434 | 860.261 |
| linux-6.12 | traversal-only | Paired kujo find | 1064.416 | 239.796 | 822.067 | 823.343 | 865.584 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1056.051 | 238.215 | 796.069 | 810.265 | 846.226 |
| linux-6.12 | traversal-only | Blood bfd | 1084.007 | 254.910 | 786.287 | 834.407 | 864.938 |
| linux-6.12 | first | kujo find | 8.511 | 2.413 | 5.397 | 6.155 | 9.394 |
| linux-6.12 | first | Kujo fd | 7.020 | 2.212 | 4.723 | 4.899 | 5.208 |
| linux-6.12 | first | Paired kujo find | 8.702 | 2.467 | 5.969 | 6.216 | 6.809 |
| linux-6.12 | first | Paired Kujo fd | 7.234 | 2.169 | 4.889 | 5.094 | 6.029 |
| linux-6.12 | first | Blood bfd | 11.066 | 2.750 | 7.370 | 8.129 | 10.628 |
| linux-6.12 | startup | kujo find | 6.887 | 2.131 | 4.666 | 4.756 | 6.504 |
| linux-6.12 | startup | Kujo fd | 6.386 | 1.995 | 3.989 | 4.362 | 4.501 |
| linux-6.12 | startup | Paired kujo find | 7.050 | 2.203 | 4.621 | 4.847 | 4.938 |
| linux-6.12 | startup | Paired Kujo fd | 6.356 | 2.077 | 4.187 | 4.216 | 5.574 |
| linux-6.12 | startup | Blood bfd | 8.886 | 2.518 | 5.972 | 6.478 | 6.524 |
| kubernetes-v1.32.0 | default | kujo find | 972.379 | 219.264 | 741.421 | 746.834 | 764.011 |
| kubernetes-v1.32.0 | default | Kujo fd | 950.185 | 217.661 | 709.939 | 733.429 | 822.554 |
| kubernetes-v1.32.0 | default | Paired kujo find | 931.596 | 217.148 | 707.067 | 715.114 | 802.167 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 987.859 | 223.074 | 698.197 | 760.035 | 812.805 |
| kubernetes-v1.32.0 | default | Blood bfd | 933.110 | 212.222 | 706.252 | 713.560 | 776.755 |
| kubernetes-v1.32.0 | all | kujo find | 905.943 | 185.997 | 703.325 | 719.771 | 723.193 |
| kubernetes-v1.32.0 | all | Kujo fd | 882.213 | 185.496 | 684.155 | 695.615 | 765.892 |
| kubernetes-v1.32.0 | all | Paired kujo find | 919.722 | 190.777 | 698.848 | 720.223 | 736.103 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 899.034 | 184.223 | 706.318 | 711.243 | 732.344 |
| kubernetes-v1.32.0 | all | Blood bfd | 919.420 | 196.130 | 688.037 | 730.804 | 820.080 |
| kubernetes-v1.32.0 | extension | kujo find | 909.202 | 192.010 | 695.414 | 717.192 | 739.951 |
| kubernetes-v1.32.0 | extension | Kujo fd | 888.046 | 180.541 | 700.557 | 703.488 | 735.238 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 896.332 | 189.034 | 701.849 | 707.236 | 783.025 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 882.437 | 193.480 | 675.095 | 700.623 | 739.389 |
| kubernetes-v1.32.0 | extension | Blood bfd | 887.977 | 185.764 | 695.613 | 696.366 | 838.538 |
| kubernetes-v1.32.0 | regex | kujo find | 888.043 | 186.642 | 694.353 | 705.221 | 843.356 |
| kubernetes-v1.32.0 | regex | Kujo fd | 928.296 | 188.676 | 693.942 | 719.708 | 869.864 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 916.975 | 188.107 | 714.184 | 725.294 | 747.954 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 916.835 | 196.316 | 715.065 | 720.519 | 742.986 |
| kubernetes-v1.32.0 | regex | Blood bfd | 924.861 | 191.311 | 713.553 | 731.891 | 749.953 |
| kubernetes-v1.32.0 | metadata | kujo find | 1078.044 | 340.755 | 734.357 | 739.957 | 753.617 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1074.728 | 335.394 | 732.311 | 740.526 | 810.440 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1094.798 | 338.578 | 698.071 | 756.866 | 808.096 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1093.915 | 345.491 | 739.820 | 762.443 | 841.467 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1095.015 | 341.473 | 731.216 | 747.584 | 796.636 |
| kubernetes-v1.32.0 | sorted | kujo find | 955.274 | 211.645 | 724.169 | 737.101 | 839.111 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 934.493 | 204.299 | 696.541 | 732.244 | 753.779 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 960.434 | 207.476 | 718.961 | 738.830 | 859.340 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 909.425 | 215.989 | 671.991 | 700.034 | 734.014 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 968.645 | 220.604 | 727.094 | 744.433 | 826.085 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 929.555 | 189.438 | 719.076 | 736.591 | 742.604 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 923.483 | 188.463 | 707.061 | 729.836 | 739.357 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 955.342 | 191.693 | 690.321 | 760.938 | 815.654 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 929.380 | 186.513 | 705.678 | 746.157 | 884.253 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 930.604 | 188.262 | 713.266 | 736.514 | 756.606 |
| kubernetes-v1.32.0 | first | kujo find | 8.906 | 2.491 | 5.850 | 6.502 | 7.776 |
| kubernetes-v1.32.0 | first | Kujo fd | 8.778 | 2.281 | 5.459 | 6.490 | 9.079 |
| kubernetes-v1.32.0 | first | Paired kujo find | 9.043 | 2.542 | 5.825 | 6.489 | 7.498 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 10.023 | 2.374 | 5.191 | 7.678 | 10.981 |
| kubernetes-v1.32.0 | first | Blood bfd | 12.178 | 2.853 | 7.446 | 9.325 | 11.172 |
| kubernetes-v1.32.0 | startup | kujo find | 7.063 | 2.266 | 4.593 | 4.862 | 5.598 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.595 | 2.070 | 4.148 | 4.527 | 4.822 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.326 | 2.353 | 4.675 | 4.969 | 6.909 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.732 | 2.115 | 4.184 | 4.595 | 5.051 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.814 | 2.618 | 6.122 | 6.223 | 6.800 |
| generated-wide-16384 | default | kujo find | 702.531 | 160.633 | 6.603 | 541.898 | 582.195 |
| generated-wide-16384 | default | Kujo fd | 704.625 | 163.097 | 541.528 | 545.713 | 550.809 |
| generated-wide-16384 | default | Paired kujo find | 717.593 | 172.962 | 542.218 | 553.543 | 584.436 |
| generated-wide-16384 | default | Paired Kujo fd | 714.964 | 170.707 | 538.347 | 544.257 | 557.330 |
| generated-wide-16384 | default | Blood bfd | 723.899 | 175.324 | 531.512 | 548.559 | 577.443 |
| generated-wide-16384 | all | kujo find | 712.074 | 164.486 | 528.324 | 547.588 | 559.913 |
| generated-wide-16384 | all | Kujo fd | 728.756 | 165.897 | 523.522 | 562.859 | 583.565 |
| generated-wide-16384 | all | Paired kujo find | 737.716 | 165.444 | 536.513 | 579.611 | 619.010 |
| generated-wide-16384 | all | Paired Kujo fd | 703.868 | 160.889 | 531.208 | 544.611 | 588.944 |
| generated-wide-16384 | all | Blood bfd | 725.566 | 161.172 | 541.780 | 563.053 | 606.256 |
| generated-wide-16384 | extension | kujo find | 696.146 | 166.215 | 521.654 | 529.822 | 556.275 |
| generated-wide-16384 | extension | Kujo fd | 750.717 | 166.501 | 515.893 | 575.809 | 609.017 |
| generated-wide-16384 | extension | Paired kujo find | 737.694 | 159.115 | 542.656 | 581.857 | 592.320 |
| generated-wide-16384 | extension | Paired Kujo fd | 706.554 | 162.214 | 523.993 | 544.862 | 587.826 |
| generated-wide-16384 | extension | Blood bfd | 700.563 | 157.429 | 514.552 | 544.337 | 570.219 |
| generated-wide-16384 | traversal-only | kujo find | 710.910 | 160.938 | 520.973 | 546.843 | 582.156 |
| generated-wide-16384 | traversal-only | Kujo fd | 700.395 | 153.562 | 538.146 | 547.690 | 580.608 |
| generated-wide-16384 | traversal-only | Paired kujo find | 732.500 | 160.784 | 552.935 | 565.072 | 574.404 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 707.588 | 156.751 | 527.979 | 557.860 | 599.200 |
| generated-wide-16384 | traversal-only | Blood bfd | 720.632 | 160.112 | 552.866 | 556.934 | 583.976 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.436 | 1.413 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.719 | 1.195 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.835 | 1.186 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.965 | 1.218 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.883 | 1.085 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.873 | 0.526 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.666 | 0.407 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.664 | 0.436 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.658 | 0.443 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.671 | 0.445 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 3.430 | 1.317 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 2.825 | 1.161 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 3.237 | 1.220 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.849 | 1.165 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 3.887 | 2.180 | 6.657 |
| source | kujo | warm | 8 | 0 | 30 | 0.850 | 0.502 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.658 | 0.406 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.680 | 0.417 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.671 | 0.411 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 1.327 | 0.777 | 5.748 |
| wide | kujo | cold | 1 | 0 | 8210 | 889.559 | 167.683 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 853.186 | 159.654 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 876.005 | 162.575 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 856.408 | 155.103 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 875.646 | 161.245 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 196.678 | 98.687 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 195.079 | 97.855 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 179.935 | 90.236 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 179.001 | 89.860 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 174.583 | 87.669 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1087.819 | 279.381 | 5.037 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1123.342 | 269.732 | 7.216 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1186.314 | 277.755 | 6.833 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1092.615 | 278.793 | 6.632 |
| wide | bfd | cold | 8 | 7 | 8198 | 1136.151 | 264.116 | 10.468 |
| wide | kujo | warm | 8 | 7 | 8210 | 493.733 | 246.402 | 4.216 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 501.889 | 249.322 | 5.085 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 495.127 | 247.820 | 3.833 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 497.516 | 248.873 | 4.831 |
| wide | bfd | warm | 8 | 7 | 8198 | 495.872 | 248.573 | 6.477 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.629 | 2.921 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.845 | 3.018 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.772 | 3.476 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.931 | 3.459 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 3.084 | 3.416 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.690 | 0.762 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.651 | 0.753 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.699 | 0.806 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.690 | 0.759 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.702 | 0.709 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 3.482 | 3.090 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 3.006 | 3.372 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 3.081 | 3.049 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 3.154 | 3.540 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 4.533 | 4.914 | 6.405 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.663 | 0.757 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.660 | 0.772 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.660 | 0.819 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.853 | 0.934 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.300 | 1.013 | 4.082 |
| generated-default | kujo | cold | 1 | 0 | 314 | 43.858 | 28.601 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 34.077 | 27.094 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 34.712 | 30.453 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 39.806 | 26.646 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 44.462 | 29.575 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.549 | 3.996 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 9.599 | 4.561 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.326 | 3.887 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.434 | 3.970 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.934 | 3.964 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 44.279 | 34.481 | 128.331 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 43.288 | 33.481 | 124.134 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 46.238 | 37.741 | 128.291 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 43.905 | 33.947 | 134.955 |
| generated-default | bfd | cold | 8 | 7 | 314 | 53.336 | 40.984 | 142.072 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.449 | 7.475 | 82.716 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 16.819 | 8.270 | 74.744 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 17.015 | 7.846 | 78.988 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 16.471 | 7.990 | 77.625 |
| generated-default | bfd | warm | 8 | 7 | 314 | 17.598 | 8.048 | 64.017 |
