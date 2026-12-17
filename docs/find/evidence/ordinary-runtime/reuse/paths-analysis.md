Of 37 previous losses, 23 now win. 14 still lose and 25 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -1.391708 | 0.970443 | 1.729492 | 8.702000 | -6 | 0 | -1264 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | -2.164232 | 0.047166 | 1.605038 | 8.567000 | -12 | 0 | -1824 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -1.496238 | 0.332751 | 0.943223 | 3.147000 | -2 | 0 | -504 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.452092 | 0.665464 | -2.957585 | 4.113000 | -34 | -6 | -1024 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.265779 | 1.844145 | 1.792379 | 3.312000 | -24 | -5 | -536 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 0.119744 | 8.963210 | 16.477075 | 54.491000 | -6 | 0 | -1280 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | -3.664309 | 0.182624 | -7.629099 | 36.574000 | -9 | 0 | -1080 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | -2.137920 | 0.660382 | 1.646794 | 2.533000 | -6 | 0 | -1280 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.396838 | 4.133977 | 3.209312 | 25.604000 | 50 | -11 | 80 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | -0.617792 | 0.153959 | -0.638672 | 24.775000 | 45 | -10 | -600 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | -2.384324 | 2.301032 | 1.392178 | 68.918000 | 55 | -5 | -160 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -2.015453 | 0.987605 | -1.621309 | 50.431000 | 82 | 5 | 608 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | -2.953997 | 0.778234 | -0.558934 | 50.452000 | 86 | 4 | -312 |
| Production warm | linux-6.12 | sorted | Kujo fd | 8 | 6.822837 | -5.574042 | 0.030466 | 130.851000 | -55 | -12 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 8 | 0.004523 | -0.090369 | -0.016411 | 0.840000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | 2.998092 | -0.075761 | -0.287913 | 60.641000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | 0.729294 | -0.336588 | -0.389998 | 60.382000 | 0 | 1 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 6.925194 | -7.457937 | -11.846709 | 250.777000 | -12 | 0 | -1384 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 27.748034 | -6.704335 | -3.503997 | 250.670000 | -7 | 0 | -1320 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -14.738678 | 4.029169 | 29.043807 | 768.295000 | -7 | -1 | -1000 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 3.708373 | 42.964753 | 24.853557 | 282.518000 | -7 | -1 | -1280 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 8.699355 | 21.055358 | 0.177664 | 283.103000 | -14 | 0 | -1848 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -19.996768 | 8.407153 | 20.230962 | 248.866000 | -2 | 0 | -512 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 17.595587 | -12.164129 | 17.408660 | 252.603000 | -9 | 0 | -1080 |
| Production cold | linux-6.12 | default | kujo find | 8 | -14.076271 | 8.059358 | 9.093295 | 324.852000 | -41 | 0 | -512 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | -4.829832 | 0.044431 | -8.913539 | 323.334000 | -44 | -3 | -1168 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | 1.245853 | -13.038011 | 10.860246 | 312.653000 | -16 | -17 | -1080 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 5.003355 | 10.068080 | 1.345929 | 307.695000 | -2 | -1 | -200 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 5.628495 | -2.568709 | -7.072464 | 301.215000 | -24 | -8 | -1088 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 0.502373 | 24.427729 | 1.743436 | 344.831000 | -23 | -15 | -160 |
| Production cold | linux-6.12 | first | kujo find | 8 | -1.992263 | 0.470780 | 2.216657 | 2.576000 | -5 | 0 | -1280 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 6.840114 | 42.657416 | 19.727952 | 217.865000 | 7 | 0 | 1560 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -12.019662 | 20.986840 | 4.126797 | 225.833000 | 0 | 0 | 936 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | -19.121963 | 36.709600 | 33.380835 | 200.496000 | -6 | 0 | -1280 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 7.045017 | -17.713327 | -19.364857 | 191.987000 | -8 | 0 | -1320 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 28.301329 | -21.946225 | 1.033958 | 183.778000 | -15 | -1 | -1864 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 3.408449 | -22.222059 | -30.216868 | 348.159000 | -11 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 47.242117 | -18.054902 | 21.013804 | 205.274000 | -7 | 0 | -1280 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 3.378789 | -33.353559 | -16.100521 | 208.644000 | -14 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 5.052559 | 19.626811 | 12.863144 | 185.651000 | -3 | 0 | -512 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -1.824197 | 14.986473 | -3.704507 | 189.556000 | -8 | 0 | -1080 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 3.679562 | 10.292367 | 11.151475 | 235.940000 | 2 | -9 | -160 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | 3.125850 | -1.071505 | -16.269500 | 235.158000 | 8 | 4 | -1080 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 2.647506 | -1.907904 | 10.854674 | 228.931000 | -11 | -4 | 96 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 2.179098 | -7.067526 | -19.944066 | 229.192000 | -3 | -2 | -200 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | -2.545887 | 8.785143 | -2.033875 | 232.281000 | -8 | -1 | -1096 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 6.303166 | -6.287543 | 9.977979 | 448.333000 | 0 | -20 | 120 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 6.076221 | -7.406494 | 1.232038 | 448.737000 | -1 | 3 | -800 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 2.866414 | 8.131483 | 7.637661 | 247.164000 | 3 | -19 | -160 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | -1.929367 | 11.883379 | -1.144892 | 230.947000 | 5 | -12 | 608 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 0.611988 | 2.619981 | 10.146986 | 228.952000 | 2 | -10 | -312 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -2.647029 | 0.479842 | -15.611627 | 166.439000 | -12 | 0 | -1384 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -17.643038 | 17.893835 | 0.597040 | 165.711000 | -19 | 0 | -1688 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 7.360108 | -25.202037 | -10.087916 | 163.467000 | -6 | 0 | -1280 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 2.925606 | 6.627839 | 0.088576 | 160.571000 | -13 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -1.333161 | 16.393052 | 5.359649 | 155.971000 | -5 | 1 | -1024 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -22.813938 | 7.254729 | 19.229417 | 163.713000 | -12 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -3.740554 | 12.575989 | 1.779909 | 168.017000 | -9 | 0 | -1080 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | 2.530399 | -6.102168 | -3.493986 | 198.109000 | 0 | -23 | -160 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | 17.904873 | -1.731915 | 6.797060 | 196.649000 | -10 | -36 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 0.241081 | -4.181273 | 23.587331 | 197.878000 | 1 | -13 | 96 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -23.966457 | 3.359771 | 15.157714 | 197.100000 | -8 | -9 | -824 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 14.879 | 3.888 | 10.177 | 10.991 | 12.434 |
| kujo-source | default | Kujo fd | 12.476 | 3.669 | 8.523 | 8.969 | 11.163 |
| kujo-source | default | Paired kujo find | 15.312 | 3.807 | 9.719 | 11.332 | 11.614 |
| kujo-source | default | Paired Kujo fd | 13.406 | 3.713 | 9.256 | 9.515 | 12.099 |
| kujo-source | default | Blood bfd | 17.038 | 4.030 | 10.305 | 13.081 | 13.329 |
| kujo-source | all | kujo find | 11.189 | 3.017 | 7.431 | 8.051 | 8.172 |
| kujo-source | all | Kujo fd | 9.190 | 2.808 | 6.098 | 6.358 | 7.123 |
| kujo-source | all | Paired kujo find | 9.953 | 2.879 | 6.823 | 7.179 | 7.689 |
| kujo-source | all | Paired Kujo fd | 9.064 | 2.725 | 6.171 | 6.364 | 7.262 |
| kujo-source | all | Blood bfd | 11.632 | 3.280 | 8.053 | 8.360 | 8.608 |
| kujo-source | extension | kujo find | 10.579 | 3.111 | 7.416 | 7.428 | 7.652 |
| kujo-source | extension | Kujo fd | 9.318 | 2.761 | 6.219 | 6.557 | 7.488 |
| kujo-source | extension | Paired kujo find | 10.886 | 3.086 | 7.285 | 7.887 | 8.188 |
| kujo-source | extension | Paired Kujo fd | 9.584 | 3.108 | 6.116 | 6.476 | 7.662 |
| kujo-source | extension | Blood bfd | 11.649 | 3.502 | 8.056 | 8.147 | 9.035 |
| kujo-source | regex | kujo find | 10.842 | 3.021 | 7.482 | 7.850 | 16.782 |
| kujo-source | regex | Kujo fd | 9.039 | 2.727 | 5.845 | 6.312 | 7.362 |
| kujo-source | regex | Paired kujo find | 9.395 | 2.978 | 6.319 | 6.355 | 7.049 |
| kujo-source | regex | Paired Kujo fd | 8.519 | 2.707 | 5.676 | 5.848 | 18.159 |
| kujo-source | regex | Blood bfd | 11.654 | 3.516 | 8.050 | 8.169 | 8.352 |
| kujo-source | metadata | kujo find | 11.042 | 3.964 | 6.880 | 6.966 | 7.615 |
| kujo-source | metadata | Kujo fd | 10.281 | 3.843 | 6.127 | 6.533 | 6.932 |
| kujo-source | metadata | Paired kujo find | 11.385 | 4.115 | 7.262 | 7.353 | 7.699 |
| kujo-source | metadata | Paired Kujo fd | 10.607 | 3.908 | 6.289 | 6.699 | 7.521 |
| kujo-source | metadata | Blood bfd | 12.702 | 4.390 | 8.051 | 8.312 | 10.343 |
| kujo-source | sorted | kujo find | 20.033 | 8.702 | 10.206 | 11.137 | 11.331 |
| kujo-source | sorted | Kujo fd | 19.110 | 8.567 | 9.367 | 10.229 | 11.447 |
| kujo-source | sorted | Paired kujo find | 18.304 | 8.119 | 9.114 | 10.200 | 19.095 |
| kujo-source | sorted | Paired Kujo fd | 17.505 | 8.063 | 9.235 | 9.442 | 9.512 |
| kujo-source | sorted | Blood bfd | 19.063 | 9.317 | 9.746 | 9.837 | 23.201 |
| kujo-source | traversal-only | kujo find | 12.433 | 3.147 | 8.335 | 9.286 | 15.749 |
| kujo-source | traversal-only | Kujo fd | 10.979 | 2.878 | 7.030 | 8.101 | 8.349 |
| kujo-source | traversal-only | Paired kujo find | 11.490 | 3.068 | 7.950 | 8.265 | 8.768 |
| kujo-source | traversal-only | Paired Kujo fd | 10.104 | 2.875 | 6.913 | 7.229 | 9.652 |
| kujo-source | traversal-only | Blood bfd | 12.100 | 3.573 | 8.461 | 8.513 | 9.412 |
| kujo-source | first | kujo find | 9.295 | 2.391 | 5.661 | 6.904 | 7.901 |
| kujo-source | first | Kujo fd | 7.017 | 2.265 | 4.388 | 4.718 | 5.231 |
| kujo-source | first | Paired kujo find | 8.154 | 2.512 | 5.586 | 5.709 | 7.249 |
| kujo-source | first | Paired Kujo fd | 6.732 | 2.231 | 4.062 | 4.526 | 4.529 |
| kujo-source | first | Blood bfd | 9.986 | 2.768 | 6.513 | 7.218 | 15.465 |
| kujo-source | startup | kujo find | 6.910 | 2.207 | 4.389 | 4.703 | 4.862 |
| kujo-source | startup | Kujo fd | 5.852 | 1.991 | 3.709 | 3.849 | 4.133 |
| kujo-source | startup | Paired kujo find | 6.779 | 2.166 | 4.385 | 4.613 | 5.040 |
| kujo-source | startup | Paired Kujo fd | 6.146 | 1.958 | 3.827 | 4.208 | 7.761 |
| kujo-source | startup | Blood bfd | 8.605 | 2.542 | 5.838 | 6.063 | 6.817 |
| generated-30000 | default | kujo find | 59.813 | 18.326 | 39.817 | 41.359 | 46.012 |
| generated-30000 | default | Kujo fd | 59.346 | 17.164 | 40.695 | 41.998 | 47.946 |
| generated-30000 | default | Paired kujo find | 61.714 | 17.284 | 40.802 | 44.546 | 49.221 |
| generated-30000 | default | Paired Kujo fd | 61.877 | 17.555 | 37.595 | 42.786 | 44.706 |
| generated-30000 | default | Blood bfd | 63.718 | 18.025 | 42.370 | 45.462 | 51.508 |
| generated-30000 | all | kujo find | 127.071 | 39.378 | 85.958 | 89.362 | 92.128 |
| generated-30000 | all | Kujo fd | 127.320 | 38.769 | 82.862 | 89.474 | 93.629 |
| generated-30000 | all | Paired kujo find | 126.959 | 40.733 | 85.722 | 87.347 | 88.955 |
| generated-30000 | all | Paired Kujo fd | 121.580 | 39.328 | 79.851 | 82.651 | 93.537 |
| generated-30000 | all | Blood bfd | 134.578 | 41.401 | 82.668 | 93.177 | 97.456 |
| generated-30000 | extension | kujo find | 123.622 | 36.952 | 83.433 | 86.670 | 89.554 |
| generated-30000 | extension | Kujo fd | 132.157 | 39.300 | 83.101 | 91.669 | 96.544 |
| generated-30000 | extension | Paired kujo find | 127.843 | 38.260 | 86.623 | 89.647 | 89.707 |
| generated-30000 | extension | Paired Kujo fd | 130.138 | 38.035 | 84.142 | 92.003 | 98.177 |
| generated-30000 | extension | Blood bfd | 135.223 | 39.853 | 93.023 | 93.616 | 110.055 |
| generated-30000 | regex | kujo find | 125.544 | 38.681 | 85.787 | 88.359 | 93.562 |
| generated-30000 | regex | Kujo fd | 129.073 | 37.644 | 81.149 | 91.429 | 95.112 |
| generated-30000 | regex | Paired kujo find | 134.397 | 39.035 | 93.121 | 93.201 | 102.884 |
| generated-30000 | regex | Paired Kujo fd | 130.608 | 38.616 | 83.569 | 92.164 | 93.972 |
| generated-30000 | regex | Blood bfd | 134.710 | 41.390 | 84.496 | 93.692 | 99.923 |
| generated-30000 | metadata | kujo find | 338.870 | 238.365 | 91.771 | 100.443 | 102.043 |
| generated-30000 | metadata | Kujo fd | 333.746 | 238.305 | 91.561 | 94.070 | 102.651 |
| generated-30000 | metadata | Paired kujo find | 345.241 | 237.891 | 105.364 | 107.489 | 115.000 |
| generated-30000 | metadata | Paired Kujo fd | 336.370 | 236.287 | 91.791 | 98.914 | 100.083 |
| generated-30000 | metadata | Blood bfd | 355.560 | 245.525 | 94.121 | 110.284 | 110.694 |
| generated-30000 | sorted | kujo find | 158.882 | 54.491 | 98.615 | 104.391 | 105.904 |
| generated-30000 | sorted | Kujo fd | 149.753 | 54.364 | 82.114 | 94.082 | 98.034 |
| generated-30000 | sorted | Paired kujo find | 142.405 | 55.264 | 86.690 | 88.250 | 96.262 |
| generated-30000 | sorted | Paired Kujo fd | 141.454 | 53.757 | 82.102 | 87.697 | 94.959 |
| generated-30000 | sorted | Blood bfd | 149.919 | 56.592 | 93.189 | 93.327 | 98.830 |
| generated-30000 | traversal-only | kujo find | 125.663 | 36.673 | 86.050 | 88.602 | 101.456 |
| generated-30000 | traversal-only | Kujo fd | 128.261 | 36.574 | 86.037 | 91.687 | 100.341 |
| generated-30000 | traversal-only | Paired kujo find | 139.565 | 37.880 | 82.359 | 102.620 | 104.333 |
| generated-30000 | traversal-only | Paired Kujo fd | 135.890 | 38.371 | 87.068 | 97.506 | 107.510 |
| generated-30000 | traversal-only | Blood bfd | 128.078 | 39.946 | 86.466 | 88.889 | 96.675 |
| generated-30000 | first | kujo find | 10.176 | 2.533 | 5.826 | 6.989 | 8.565 |
| generated-30000 | first | Kujo fd | 6.376 | 2.193 | 4.095 | 4.132 | 4.183 |
| generated-30000 | first | Paired kujo find | 8.529 | 2.385 | 5.700 | 6.144 | 9.763 |
| generated-30000 | first | Paired Kujo fd | 6.516 | 2.264 | 4.114 | 4.428 | 4.540 |
| generated-30000 | first | Blood bfd | 9.516 | 2.704 | 6.388 | 6.548 | 7.566 |
| generated-30000 | startup | kujo find | 6.566 | 2.107 | 4.411 | 4.431 | 4.459 |
| generated-30000 | startup | Kujo fd | 5.850 | 2.025 | 3.500 | 3.825 | 4.671 |
| generated-30000 | startup | Paired kujo find | 6.289 | 2.134 | 4.019 | 4.155 | 5.762 |
| generated-30000 | startup | Paired Kujo fd | 5.948 | 1.934 | 3.699 | 4.014 | 4.025 |
| generated-30000 | startup | Blood bfd | 8.341 | 2.458 | 5.740 | 5.883 | 12.642 |
| linux-6.12 | default | kujo find | 1075.059 | 250.777 | 807.265 | 824.282 | 835.599 |
| linux-6.12 | default | Kujo fd | 1076.371 | 257.847 | 791.634 | 819.445 | 877.121 |
| linux-6.12 | default | Paired kujo find | 1086.906 | 258.682 | 798.876 | 833.896 | 844.521 |
| linux-6.12 | default | Paired Kujo fd | 1105.748 | 263.959 | 793.813 | 847.435 | 867.679 |
| linux-6.12 | default | Blood bfd | 1082.517 | 253.907 | 808.168 | 828.610 | 863.912 |
| linux-6.12 | all | kujo find | 1056.861 | 246.012 | 790.028 | 807.573 | 851.201 |
| linux-6.12 | all | Kujo fd | 1066.227 | 253.091 | 803.170 | 816.288 | 833.122 |
| linux-6.12 | all | Paired kujo find | 1094.600 | 254.108 | 807.069 | 841.339 | 866.416 |
| linux-6.12 | all | Paired Kujo fd | 1048.297 | 245.026 | 780.348 | 803.686 | 829.999 |
| linux-6.12 | all | Blood bfd | 1097.734 | 249.303 | 820.631 | 848.285 | 848.785 |
| linux-6.12 | extension | kujo find | 1088.408 | 241.413 | 820.754 | 846.995 | 889.506 |
| linux-6.12 | extension | Kujo fd | 1082.821 | 248.243 | 813.341 | 838.244 | 870.512 |
| linux-6.12 | extension | Paired kujo find | 1095.801 | 245.790 | 825.868 | 856.229 | 916.680 |
| linux-6.12 | extension | Paired Kujo fd | 1070.383 | 248.143 | 801.645 | 825.690 | 833.775 |
| linux-6.12 | extension | Blood bfd | 1088.479 | 243.655 | 826.502 | 834.067 | 871.314 |
| linux-6.12 | regex | kujo find | 1097.194 | 250.670 | 804.493 | 850.160 | 935.715 |
| linux-6.12 | regex | Kujo fd | 1102.994 | 243.610 | 830.221 | 865.962 | 881.923 |
| linux-6.12 | regex | Paired kujo find | 1100.698 | 248.605 | 818.176 | 853.235 | 874.827 |
| linux-6.12 | regex | Paired Kujo fd | 1074.362 | 250.750 | 816.032 | 842.681 | 864.627 |
| linux-6.12 | regex | Blood bfd | 1103.898 | 258.001 | 831.209 | 844.893 | 877.212 |
| linux-6.12 | metadata | kujo find | 1666.764 | 768.295 | 857.370 | 883.258 | 925.936 |
| linux-6.12 | metadata | Kujo fd | 1642.386 | 755.172 | 858.803 | 871.955 | 894.393 |
| linux-6.12 | metadata | Paired kujo find | 1637.720 | 762.761 | 862.768 | 874.115 | 920.237 |
| linux-6.12 | metadata | Paired Kujo fd | 1666.503 | 772.382 | 856.267 | 894.062 | 908.495 |
| linux-6.12 | metadata | Blood bfd | 1662.735 | 782.609 | 840.289 | 873.211 | 895.080 |
| linux-6.12 | sorted | kujo find | 1132.779 | 282.518 | 813.021 | 844.611 | 853.978 |
| linux-6.12 | sorted | Kujo fd | 1110.870 | 283.103 | 823.190 | 833.237 | 859.732 |
| linux-6.12 | sorted | Paired kujo find | 1107.926 | 278.627 | 808.202 | 834.121 | 868.818 |
| linux-6.12 | sorted | Paired Kujo fd | 1110.692 | 281.304 | 783.766 | 836.628 | 893.429 |
| linux-6.12 | sorted | Blood bfd | 1089.815 | 291.999 | 792.427 | 796.753 | 835.608 |
| linux-6.12 | traversal-only | kujo find | 1084.161 | 248.866 | 785.651 | 834.959 | 869.273 |
| linux-6.12 | traversal-only | Kujo fd | 1063.590 | 252.603 | 779.616 | 815.940 | 859.748 |
| linux-6.12 | traversal-only | Paired kujo find | 1063.930 | 241.666 | 794.377 | 807.028 | 842.842 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1046.181 | 244.835 | 780.054 | 798.636 | 856.327 |
| linux-6.12 | traversal-only | Blood bfd | 1075.754 | 250.169 | 794.541 | 826.165 | 845.730 |
| linux-6.12 | first | kujo find | 8.099 | 2.484 | 5.595 | 5.618 | 6.453 |
| linux-6.12 | first | Kujo fd | 6.555 | 2.120 | 4.265 | 4.435 | 4.625 |
| linux-6.12 | first | Paired kujo find | 8.429 | 2.424 | 5.361 | 5.899 | 6.925 |
| linux-6.12 | first | Paired Kujo fd | 6.811 | 2.168 | 4.206 | 4.593 | 11.650 |
| linux-6.12 | first | Blood bfd | 9.882 | 2.788 | 6.835 | 7.182 | 10.106 |
| linux-6.12 | startup | kujo find | 6.849 | 2.162 | 4.528 | 4.737 | 5.815 |
| linux-6.12 | startup | Kujo fd | 6.185 | 1.983 | 3.817 | 4.202 | 4.653 |
| linux-6.12 | startup | Paired kujo find | 7.175 | 2.173 | 4.593 | 5.092 | 5.555 |
| linux-6.12 | startup | Paired Kujo fd | 6.346 | 2.103 | 3.933 | 4.296 | 5.903 |
| linux-6.12 | startup | Blood bfd | 8.327 | 2.443 | 5.600 | 5.878 | 7.912 |
| kubernetes-v1.32.0 | default | kujo find | 990.072 | 217.865 | 752.919 | 765.665 | 785.340 |
| kubernetes-v1.32.0 | default | Kujo fd | 968.401 | 225.833 | 739.673 | 745.130 | 791.581 |
| kubernetes-v1.32.0 | default | Paired kujo find | 970.344 | 217.944 | 729.139 | 747.864 | 783.761 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 964.275 | 217.844 | 719.452 | 758.583 | 784.690 |
| kubernetes-v1.32.0 | default | Blood bfd | 947.414 | 221.227 | 719.506 | 726.187 | 744.926 |
| kubernetes-v1.32.0 | all | kujo find | 949.526 | 200.496 | 709.663 | 749.030 | 795.281 |
| kubernetes-v1.32.0 | all | Kujo fd | 910.871 | 185.755 | 683.992 | 711.325 | 736.880 |
| kubernetes-v1.32.0 | all | Paired kujo find | 916.145 | 196.833 | 710.215 | 724.205 | 763.971 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 935.271 | 199.209 | 714.680 | 730.774 | 751.000 |
| kubernetes-v1.32.0 | all | Blood bfd | 912.817 | 188.131 | 711.908 | 713.219 | 738.388 |
| kubernetes-v1.32.0 | extension | kujo find | 916.721 | 186.170 | 711.718 | 725.617 | 742.638 |
| kubernetes-v1.32.0 | extension | Kujo fd | 926.075 | 195.098 | 693.127 | 732.734 | 770.162 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 919.576 | 194.080 | 720.676 | 725.496 | 756.374 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 909.628 | 186.201 | 697.820 | 723.427 | 727.541 |
| kubernetes-v1.32.0 | extension | Blood bfd | 927.827 | 189.941 | 715.628 | 744.092 | 753.347 |
| kubernetes-v1.32.0 | regex | kujo find | 906.219 | 191.987 | 704.903 | 716.018 | 745.149 |
| kubernetes-v1.32.0 | regex | Kujo fd | 901.986 | 183.778 | 695.113 | 720.631 | 784.159 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 925.583 | 195.738 | 712.114 | 730.572 | 739.051 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 900.952 | 186.172 | 702.593 | 714.638 | 741.189 |
| kubernetes-v1.32.0 | regex | Blood bfd | 923.932 | 194.937 | 686.249 | 731.520 | 747.160 |
| kubernetes-v1.32.0 | metadata | kujo find | 1086.592 | 340.992 | 722.167 | 745.939 | 763.373 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1064.646 | 348.159 | 704.292 | 731.023 | 760.410 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1079.505 | 347.842 | 714.184 | 731.663 | 744.032 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1094.863 | 343.654 | 693.007 | 749.349 | 770.145 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1086.868 | 346.185 | 730.983 | 736.602 | 775.260 |
| kubernetes-v1.32.0 | sorted | kujo find | 959.117 | 205.274 | 744.233 | 757.182 | 767.780 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 943.818 | 208.644 | 723.919 | 733.877 | 773.336 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 938.103 | 207.322 | 727.868 | 731.756 | 741.372 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 959.919 | 211.927 | 728.282 | 754.591 | 789.396 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 977.172 | 209.628 | 745.155 | 773.370 | 777.257 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 937.528 | 185.651 | 712.881 | 751.877 | 776.355 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 932.887 | 189.556 | 702.323 | 746.054 | 753.135 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 924.664 | 194.550 | 705.486 | 727.849 | 750.989 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 936.592 | 192.965 | 688.682 | 749.936 | 779.218 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 917.901 | 198.974 | 714.497 | 718.927 | 781.507 |
| kubernetes-v1.32.0 | first | kujo find | 9.477 | 2.529 | 5.756 | 6.959 | 16.841 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.260 | 2.248 | 4.578 | 4.956 | 5.812 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.083 | 2.448 | 5.319 | 5.635 | 6.550 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.046 | 2.177 | 4.323 | 4.837 | 6.146 |
| kubernetes-v1.32.0 | first | Blood bfd | 10.326 | 2.899 | 6.905 | 7.370 | 12.956 |
| kubernetes-v1.32.0 | startup | kujo find | 8.084 | 2.282 | 4.864 | 5.631 | 7.547 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.244 | 2.128 | 4.004 | 4.130 | 4.840 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.555 | 2.238 | 4.560 | 5.317 | 5.625 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.030 | 2.141 | 4.117 | 4.601 | 5.262 |
| kubernetes-v1.32.0 | startup | Blood bfd | 9.129 | 2.669 | 6.387 | 6.411 | 10.860 |
| generated-wide-16384 | default | kujo find | 725.740 | 166.439 | 5.547 | 559.301 | 597.879 |
| generated-wide-16384 | default | Kujo fd | 743.154 | 165.711 | 546.533 | 579.695 | 611.196 |
| generated-wide-16384 | default | Paired kujo find | 741.352 | 158.846 | 555.282 | 580.008 | 608.159 |
| generated-wide-16384 | default | Paired Kujo fd | 742.557 | 159.837 | 545.728 | 579.266 | 590.621 |
| generated-wide-16384 | default | Blood bfd | 725.261 | 168.431 | 547.011 | 559.428 | 592.569 |
| generated-wide-16384 | all | kujo find | 704.109 | 163.467 | 529.469 | 545.903 | 557.230 |
| generated-wide-16384 | all | Kujo fd | 735.939 | 160.571 | 535.388 | 575.415 | 591.019 |
| generated-wide-16384 | all | Paired kujo find | 714.197 | 160.297 | 532.225 | 553.298 | 579.986 |
| generated-wide-16384 | all | Paired Kujo fd | 735.850 | 163.785 | 551.518 | 567.396 | 593.764 |
| generated-wide-16384 | all | Blood bfd | 729.311 | 167.459 | 547.464 | 559.700 | 584.266 |
| generated-wide-16384 | extension | kujo find | 737.842 | 155.971 | 551.100 | 567.507 | 586.472 |
| generated-wide-16384 | extension | Kujo fd | 728.704 | 163.713 | 546.396 | 565.488 | 603.813 |
| generated-wide-16384 | extension | Paired kujo find | 732.482 | 170.903 | 541.121 | 559.226 | 594.920 |
| generated-wide-16384 | extension | Paired Kujo fd | 709.474 | 164.954 | 524.026 | 549.192 | 572.382 |
| generated-wide-16384 | extension | Blood bfd | 721.449 | 168.778 | 528.254 | 558.458 | 581.335 |
| generated-wide-16384 | traversal-only | kujo find | 702.040 | 163.505 | 530.622 | 544.515 | 588.117 |
| generated-wide-16384 | traversal-only | Kujo fd | 732.156 | 168.017 | 540.038 | 558.295 | 586.595 |
| generated-wide-16384 | traversal-only | Paired kujo find | 742.228 | 154.928 | 541.215 | 584.571 | 590.083 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 730.376 | 158.721 | 535.921 | 578.696 | 594.255 |
| generated-wide-16384 | traversal-only | Blood bfd | 719.580 | 167.096 | 545.432 | 552.568 | 566.008 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.855 | 0.914 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.123 | 0.871 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.284 | 0.876 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.538 | 0.781 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.930 | 0.809 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.659 | 0.443 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.656 | 0.433 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.661 | 0.402 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.670 | 0.409 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.820 | 0.490 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 5.365 | 0.890 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 2.871 | 0.846 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 10.297 | 3.264 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.865 | 0.825 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 3.691 | 1.595 | 5.235 |
| source | kujo | warm | 8 | 0 | 30 | 0.846 | 0.509 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.850 | 0.512 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.665 | 0.417 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.644 | 0.410 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 1.343 | 0.787 | 4.369 |
| wide | kujo | cold | 1 | 0 | 8210 | 912.888 | 164.074 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 881.948 | 161.521 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 857.420 | 158.943 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 842.747 | 156.747 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 908.407 | 151.138 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 174.097 | 87.539 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 181.171 | 90.963 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 178.833 | 89.207 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 178.670 | 89.300 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 177.477 | 89.834 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1107.951 | 273.668 | 9.818 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1062.202 | 270.123 | 5.765 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1177.447 | 278.981 | 7.700 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1134.281 | 270.829 | 6.442 |
| wide | bfd | cold | 8 | 7 | 8198 | 1146.280 | 272.910 | 10.528 |
| wide | kujo | warm | 8 | 7 | 8210 | 496.712 | 249.215 | 5.493 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 496.244 | 245.500 | 4.020 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 493.199 | 246.453 | 4.684 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 495.603 | 245.238 | 5.067 |
| wide | bfd | warm | 8 | 7 | 8198 | 511.259 | 254.767 | 8.501 |
| source-default | kujo | cold | 1 | 0 | 30 | 3.019 | 2.824 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.999 | 3.134 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.827 | 2.572 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.681 | 2.743 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.697 | 2.673 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.663 | 0.750 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.677 | 0.757 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.683 | 0.810 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.684 | 0.818 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.709 | 0.692 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 2.843 | 2.898 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 2.965 | 2.907 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 2.947 | 3.081 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 8.277 | 3.090 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.866 | 3.148 | 5.765 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.684 | 0.792 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.920 | 0.956 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.716 | 0.880 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.662 | 0.752 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.227 | 1.142 | 4.930 |
| generated-default | kujo | cold | 1 | 0 | 314 | 44.407 | 28.262 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 33.874 | 27.881 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 32.485 | 25.834 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 41.809 | 30.400 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 31.405 | 26.866 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.323 | 3.986 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.374 | 3.844 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.331 | 3.838 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.343 | 3.894 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 9.484 | 4.193 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 48.261 | 36.531 | 155.278 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 43.259 | 35.018 | 124.871 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 49.005 | 34.206 | 174.132 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 45.254 | 35.211 | 123.761 |
| generated-default | bfd | cold | 8 | 7 | 314 | 44.347 | 35.257 | 120.238 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.603 | 7.620 | 81.005 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 17.499 | 9.184 | 67.702 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.189 | 7.598 | 76.168 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 17.307 | 9.196 | 82.218 |
| generated-default | bfd | warm | 8 | 7 | 314 | 16.700 | 7.725 | 61.275 |
