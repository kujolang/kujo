Of 24 previous losses, 15 now win. 9 still lose and 45 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.007421 | 0.042906 | 1.254000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.110386 | -0.024508 | 0.906000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.433278 | 0.036315 | 0.002243 | 2.184000 | 0 | -1 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.446037 | 0.006440 | 0.026449 | 2.256000 | 5 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | -1.654708 | -0.532775 | 6.253000 | -8 | 0 | -1480 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -1.876212 | -0.375442 | 6.186000 | -14 | 0 | -1840 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | -1.383367 | -1.680486 | 4.186000 | -13 | -2 | -976 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | -0.607706 | 4.153880 | 6.178975 | 4.113000 | -14 | -1 | -1488 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.149847 | 0.183428 | -0.367194 | 4.411000 | -3 | 2 | -1064 |
| Synthetic cold | kujo-source | metadata | Kujo fd | 8 | -1.196087 | 4.712543 | 6.654454 | 4.340000 | -16 | 2 | -1512 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | 2.175493 | 2.574024 | 7.898000 | -12 | -3 | -1352 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.226530 | 0.051087 | 0.249437 | 7.655000 | -26 | -4 | -1800 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -0.970176 | 2.128252 | 1.761068 | 11.999000 | -6 | 0 | -968 |
| Synthetic cold | generated-30000 | default | Kujo fd | 1 | -0.672882 | 72.534174 | 65.315053 | 12.022000 | -12 | 0 | -1480 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -4.832906 | 55.630551 | 7.959062 | 24.821000 | -13 | -1 | -1848 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | -4.323021 | 5.779472 | 8.986543 | 24.728000 | -14 | 0 | -1864 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | -3.864597 | 109.500675 | 120.258811 | 194.252000 | -6 | 0 | -1208 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -14.820461 | 14.915962 | -10.397561 | 37.010000 | -7 | 0 | -1488 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -3.930542 | -10.349069 | 36.149000 | -13 | 0 | -1848 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | 26.156485 | 27.642939 | 24.123000 | -14 | 0 | -1864 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | 0.225630 | -2.940278 | 35.154000 | 45 | 2 | -1352 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | 5.534152 | 5.279107 | 33.997000 | 38 | -3 | -1352 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | -1.287828 | 18.921239 | -0.223792 | 33.375000 | 39 | -2 | -1368 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 8 | -2.069635 | 6.508724 | 9.597229 | 33.359000 | 55 | -7 | -1816 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -0.015736 | 6.672052 | 19.420513 | 32.364000 | 38 | 3 | -1368 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | -1.348430 | 13.552586 | 26.795092 | 32.444000 | 37 | -1 | -1816 |
| Million entries warm | generated-1000000 | all | kujo find | 1 | -30.906994 | 42.557164 | 85.687319 | 401.730000 | 11 | 1 | 0 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | -24.559096 | 14.487124 | 539.411000 | -145 | -1083 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | -34.033329 | 14.900864 | 541.779000 | -126 | -1086 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 1 | -0.020406 | 0.805101 | 0.875050 | 0.756000 | 1 | 0 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.093211 | -0.004888 | 0.751000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | -99.423115 | 59.422369 | 145.535000 | -6 | 0 | -1488 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -3.182178 | 93.586219 | -33.180907 | 143.177000 | -5 | 0 | -1464 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -13.537515 | 423.751985 | 376.535372 | 144.410000 | -11 | 0 | -1848 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -121.734657 | -87.987925 | 142.858000 | -14 | 0 | -1864 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -37.202758 | 87.340493 | 100.756135 | 576.501000 | -11 | 0 | -1568 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -24.363628 | 180.860168 | 235.255402 | 143.238000 | -4 | 0 | -1496 |
| Production cold | linux-6.12 | all | kujo find | 8 | -2.701226 | 10.783655 | 6.016639 | 187.645000 | -31 | -2 | -1352 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -2.842178 | 15.381484 | -16.830851 | 187.267000 | -37 | -8 | -1800 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -3.192611 | 46.254431 | 69.723567 | 181.278000 | -46 | -1 | -1368 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -3.670941 | 43.553891 | -83.208087 | 181.647000 | -63 | -6 | -1816 |
| Production cold | linux-6.12 | metadata | kujo find | 8 | -6.128280 | 28.219725 | 38.659448 | 727.272000 | -49 | -157 | -1072 |
| Production cold | linux-6.12 | metadata | Kujo fd | 8 | -4.700935 | 123.064130 | -137.351251 | 730.134000 | -46 | -231 | -1520 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -1.281464 | 2.881645 | 9.091922 | 212.881000 | -44 | -3 | -1352 |
| Production cold | linux-6.12 | first | kujo find | 8 | -1.109770 | 0.804468 | 2.526784 | 1.862000 | -7 | 0 | -1504 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | 21.178335 | 24.355510 | 107.285000 | -5 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | 87.559806 | 7.275667 | 106.723000 | -15 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -14.089490 | 6.434234 | 4.533484 | 104.998000 | -6 | 0 | -1464 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -20.730551 | 21.702403 | -57.272226 | 105.501000 | -14 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -106.786839 | 188.549494 | 191.661552 | 229.999000 | -4 | 0 | -1208 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -81.020736 | 308.624307 | 202.496499 | 229.197000 | -12 | 1 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | -201.659574 | -8.900817 | 118.710000 | -5 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | -82.540422 | 61.598810 | 118.512000 | -10 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -27.590557 | 41.571254 | -61.770966 | 105.601000 | -4 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -23.082079 | 244.542536 | 222.581806 | 105.162000 | -12 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | 21.866440 | 22.659336 | 153.538000 | -21 | -3 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -37.534706 | -43.273037 | 151.398000 | -34 | -7 | 576 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -1.240948 | 0.806858 | 36.730483 | 131.865000 | -23 | -7 | -1352 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | 11.283629 | -1.296035 | 132.139000 | -37 | 3 | -1816 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -64.837937 | -45.492263 | 146.467000 | -35 | -6 | -1800 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -85.471522 | 284.874611 | 55.385596 | 92.785000 | -12 | 0 | -1568 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | 108.444356 | 61.024894 | 92.911000 | -18 | 0 | -2048 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -7.595426 | 89.502764 | 95.638776 | 92.475000 | -7 | 0 | -1488 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -3.560507 | 50.127982 | 37.225404 | 93.241000 | -14 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -5.908641 | 13.933196 | -3.806924 | 115.818000 | -18 | -2 | -1352 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -7.058469 | 40.642106 | 16.409401 | 115.697000 | -33 | -5 | -1800 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -6.510845 | 27.430075 | -4.483956 | 115.646000 | -32 | 6 | -1800 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -5.721555 | 27.577660 | 10.456233 | 114.223000 | -15 | -3 | -1368 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -6.716864 | 9.555538 | -0.152280 | 115.427000 | -30 | -7 | -1816 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 12.057 | 2.955 | 8.806 | 9.180 | 27.455 |
| kujo-source | default | Kujo fd | 10.892 | 2.660 | 8.117 | 8.224 | 8.997 |
| kujo-source | default | Paired kujo find | 13.442 | 2.862 | 10.171 | 10.467 | 21.302 |
| kujo-source | default | Paired Kujo fd | 11.392 | 2.763 | 8.519 | 8.629 | 84.704 |
| kujo-source | default | Blood bfd | 13.322 | 2.985 | 9.967 | 10.318 | 18.505 |
| kujo-source | all | kujo find | 9.745 | 2.205 | 6.706 | 7.636 | 9.649 |
| kujo-source | all | Kujo fd | 7.941 | 1.991 | 5.837 | 5.950 | 6.168 |
| kujo-source | all | Paired kujo find | 9.516 | 2.267 | 7.232 | 7.318 | 17.930 |
| kujo-source | all | Paired Kujo fd | 8.444 | 2.041 | 6.127 | 6.413 | 6.691 |
| kujo-source | all | Blood bfd | 10.985 | 2.469 | 8.209 | 8.516 | 8.885 |
| kujo-source | extension | kujo find | 9.327 | 2.142 | 6.965 | 7.163 | 7.543 |
| kujo-source | extension | Kujo fd | 8.159 | 2.026 | 5.774 | 6.131 | 6.234 |
| kujo-source | extension | Paired kujo find | 10.434 | 2.296 | 8.120 | 8.166 | 8.766 |
| kujo-source | extension | Paired Kujo fd | 8.846 | 2.128 | 6.703 | 6.718 | 6.806 |
| kujo-source | extension | Blood bfd | 13.476 | 2.508 | 8.547 | 10.968 | 14.723 |
| kujo-source | regex | kujo find | 9.137 | 2.078 | 6.829 | 7.085 | 31.824 |
| kujo-source | regex | Kujo fd | 7.968 | 1.960 | 5.843 | 6.012 | 6.067 |
| kujo-source | regex | Paired kujo find | 9.628 | 2.221 | 7.320 | 7.407 | 8.115 |
| kujo-source | regex | Paired Kujo fd | 8.212 | 2.015 | 6.060 | 6.168 | 6.382 |
| kujo-source | regex | Blood bfd | 11.022 | 2.562 | 8.356 | 8.408 | 9.265 |
| kujo-source | metadata | kujo find | 9.919 | 2.942 | 6.914 | 6.965 | 7.225 |
| kujo-source | metadata | Kujo fd | 9.364 | 2.785 | 6.286 | 6.328 | 7.267 |
| kujo-source | metadata | Paired kujo find | 10.833 | 3.061 | 7.670 | 7.772 | 12.321 |
| kujo-source | metadata | Paired Kujo fd | 9.385 | 2.861 | 6.391 | 6.489 | 6.524 |
| kujo-source | metadata | Blood bfd | 11.280 | 3.282 | 7.993 | 8.000 | 8.714 |
| kujo-source | sorted | kujo find | 15.351 | 6.253 | 8.384 | 9.098 | 9.110 |
| kujo-source | sorted | Kujo fd | 15.129 | 6.186 | 8.876 | 8.941 | 9.169 |
| kujo-source | sorted | Paired kujo find | 15.884 | 6.372 | 9.054 | 9.574 | 37.598 |
| kujo-source | sorted | Paired Kujo fd | 15.505 | 6.231 | 9.138 | 9.265 | 11.584 |
| kujo-source | sorted | Blood bfd | 17.006 | 7.061 | 9.749 | 9.945 | 21.881 |
| kujo-source | traversal-only | kujo find | 9.267 | 2.072 | 6.750 | 7.211 | 10.221 |
| kujo-source | traversal-only | Kujo fd | 8.946 | 1.906 | 6.636 | 6.992 | 9.231 |
| kujo-source | traversal-only | Paired kujo find | 9.626 | 2.110 | 7.400 | 7.504 | 7.931 |
| kujo-source | traversal-only | Paired Kujo fd | 8.259 | 2.035 | 6.060 | 6.242 | 6.260 |
| kujo-source | traversal-only | Blood bfd | 11.240 | 2.614 | 8.612 | 8.629 | 9.124 |
| kujo-source | first | kujo find | 7.299 | 1.860 | 5.148 | 5.428 | 52.233 |
| kujo-source | first | Kujo fd | 6.095 | 1.661 | 4.096 | 4.434 | 4.924 |
| kujo-source | first | Paired kujo find | 7.484 | 1.885 | 5.527 | 5.606 | 5.658 |
| kujo-source | first | Paired Kujo fd | 6.705 | 1.753 | 4.598 | 4.910 | 10.632 |
| kujo-source | first | Blood bfd | 11.528 | 2.081 | 7.118 | 9.519 | 75.501 |
| kujo-source | startup | kujo find | 5.252 | 1.583 | 3.580 | 3.669 | 3.681 |
| kujo-source | startup | Kujo fd | 5.008 | 1.491 | 3.163 | 3.517 | 3.573 |
| kujo-source | startup | Paired kujo find | 6.221 | 1.614 | 3.851 | 4.575 | 4.973 |
| kujo-source | startup | Paired Kujo fd | 5.090 | 1.554 | 3.523 | 3.533 | 3.563 |
| kujo-source | startup | Blood bfd | 7.523 | 1.950 | 5.573 | 5.593 | 6.266 |
| generated-30000 | default | kujo find | 52.950 | 11.999 | 37.238 | 40.716 | 90.049 |
| generated-30000 | default | Kujo fd | 123.356 | 12.022 | 50.376 | 111.289 | 184.686 |
| generated-30000 | default | Paired kujo find | 51.189 | 11.926 | 36.354 | 39.107 | 41.231 |
| generated-30000 | default | Paired Kujo fd | 58.040 | 11.929 | 37.495 | 46.111 | 98.784 |
| generated-30000 | default | Blood bfd | 50.821 | 12.387 | 36.985 | 38.466 | 110.704 |
| generated-30000 | all | kujo find | 204.009 | 25.720 | 121.387 | 178.289 | 227.287 |
| generated-30000 | all | Kujo fd | 108.834 | 25.531 | 74.559 | 83.248 | 142.660 |
| generated-30000 | all | Paired kujo find | 124.747 | 25.823 | 84.577 | 98.924 | 125.359 |
| generated-30000 | all | Paired Kujo fd | 131.070 | 25.992 | 78.476 | 105.078 | 510.536 |
| generated-30000 | all | Blood bfd | 330.435 | 27.879 | 124.951 | 302.367 | 360.646 |
| generated-30000 | extension | kujo find | 112.990 | 24.541 | 87.580 | 88.814 | 95.689 |
| generated-30000 | extension | Kujo fd | 182.749 | 24.821 | 82.657 | 158.080 | 196.380 |
| generated-30000 | extension | Paired kujo find | 143.461 | 25.376 | 84.741 | 118.085 | 142.114 |
| generated-30000 | extension | Paired Kujo fd | 174.790 | 25.270 | 147.098 | 150.109 | 402.745 |
| generated-30000 | extension | Blood bfd | 127.118 | 25.915 | 81.360 | 101.216 | 121.875 |
| generated-30000 | regex | kujo find | 131.070 | 24.861 | 78.975 | 106.209 | 114.190 |
| generated-30000 | regex | Kujo fd | 151.452 | 24.728 | 102.954 | 126.549 | 146.972 |
| generated-30000 | regex | Paired kujo find | 129.373 | 24.807 | 97.511 | 104.566 | 107.808 |
| generated-30000 | regex | Paired Kujo fd | 142.465 | 24.870 | 80.938 | 117.774 | 169.844 |
| generated-30000 | regex | Blood bfd | 145.672 | 27.187 | 98.918 | 118.798 | 132.086 |
| generated-30000 | metadata | kujo find | 441.474 | 194.252 | 188.554 | 246.431 | 387.294 |
| generated-30000 | metadata | Kujo fd | 309.638 | 193.508 | 102.030 | 116.092 | 201.145 |
| generated-30000 | metadata | Paired kujo find | 321.215 | 193.992 | 124.450 | 127.110 | 232.169 |
| generated-30000 | metadata | Paired Kujo fd | 516.214 | 193.478 | 146.564 | 323.090 | 487.161 |
| generated-30000 | metadata | Blood bfd | 331.973 | 199.673 | 99.293 | 132.300 | 231.223 |
| generated-30000 | sorted | kujo find | 134.954 | 37.010 | 82.199 | 97.944 | 119.416 |
| generated-30000 | sorted | Kujo fd | 116.108 | 36.149 | 77.323 | 79.959 | 94.248 |
| generated-30000 | sorted | Paired kujo find | 145.352 | 37.029 | 84.894 | 108.323 | 117.448 |
| generated-30000 | sorted | Paired Kujo fd | 126.457 | 36.571 | 85.879 | 90.036 | 264.153 |
| generated-30000 | sorted | Blood bfd | 120.038 | 37.929 | 82.045 | 82.109 | 97.026 |
| generated-30000 | traversal-only | kujo find | 117.437 | 24.171 | 83.777 | 92.964 | 102.353 |
| generated-30000 | traversal-only | Kujo fd | 156.538 | 24.123 | 126.094 | 132.385 | 158.716 |
| generated-30000 | traversal-only | Paired kujo find | 127.336 | 24.561 | 102.343 | 102.591 | 153.110 |
| generated-30000 | traversal-only | Paired Kujo fd | 128.896 | 24.076 | 91.745 | 105.048 | 119.781 |
| generated-30000 | traversal-only | Blood bfd | 130.382 | 26.427 | 98.807 | 104.265 | 298.663 |
| generated-30000 | first | kujo find | 7.226 | 1.787 | 4.780 | 5.439 | 8.102 |
| generated-30000 | first | Kujo fd | 5.723 | 1.610 | 4.074 | 4.113 | 4.530 |
| generated-30000 | first | Paired kujo find | 7.158 | 1.796 | 5.297 | 5.362 | 5.780 |
| generated-30000 | first | Paired Kujo fd | 6.037 | 1.686 | 4.253 | 4.369 | 5.874 |
| generated-30000 | first | Blood bfd | 8.981 | 2.125 | 6.622 | 6.856 | 49.398 |
| generated-30000 | startup | kujo find | 7.540 | 1.608 | 3.197 | 5.637 | 5.932 |
| generated-30000 | startup | Kujo fd | 4.645 | 1.441 | 3.076 | 3.166 | 3.205 |
| generated-30000 | startup | Paired kujo find | 5.336 | 1.591 | 3.654 | 3.745 | 4.666 |
| generated-30000 | startup | Paired Kujo fd | 4.865 | 1.565 | 3.263 | 3.300 | 4.243 |
| generated-30000 | startup | Blood bfd | 8.362 | 1.871 | 5.505 | 6.491 | 7.095 |
| linux-6.12 | default | kujo find | 1024.799 | 153.952 | 716.028 | 870.847 | 1308.545 |
| linux-6.12 | default | Kujo fd | 942.652 | 154.481 | 754.805 | 789.413 | 1126.162 |
| linux-6.12 | default | Paired kujo find | 1097.179 | 154.518 | 843.216 | 943.166 | 1042.358 |
| linux-6.12 | default | Paired Kujo fd | 1380.563 | 154.280 | 995.150 | 1225.768 | 1298.163 |
| linux-6.12 | default | Blood bfd | 1331.524 | 158.458 | 829.448 | 1172.714 | 1396.043 |
| linux-6.12 | all | kujo find | 1099.641 | 145.535 | 784.521 | 955.561 | 1323.771 |
| linux-6.12 | all | Kujo fd | 1158.709 | 146.599 | 878.304 | 1011.543 | 1076.433 |
| linux-6.12 | all | Paired kujo find | 1040.219 | 147.594 | 761.419 | 892.625 | 1473.426 |
| linux-6.12 | all | Paired Kujo fd | 1077.591 | 146.448 | 781.675 | 930.227 | 1386.314 |
| linux-6.12 | all | Blood bfd | 1199.064 | 153.215 | 744.409 | 1045.887 | 1338.092 |
| linux-6.12 | extension | kujo find | 1019.821 | 143.177 | 783.101 | 876.525 | 1098.236 |
| linux-6.12 | extension | Kujo fd | 1349.987 | 144.410 | 763.045 | 1202.904 | 1751.008 |
| linux-6.12 | extension | Paired kujo find | 1053.002 | 143.637 | 741.360 | 909.365 | 1160.051 |
| linux-6.12 | extension | Paired Kujo fd | 973.452 | 141.922 | 749.623 | 831.530 | 997.514 |
| linux-6.12 | extension | Blood bfd | 926.235 | 147.994 | 745.397 | 778.241 | 801.815 |
| linux-6.12 | regex | kujo find | 1050.816 | 143.205 | 843.865 | 906.422 | 1130.129 |
| linux-6.12 | regex | Kujo fd | 935.869 | 142.858 | 765.303 | 791.897 | 970.198 |
| linux-6.12 | regex | Paired kujo find | 1023.215 | 142.874 | 747.014 | 880.360 | 1498.921 |
| linux-6.12 | regex | Paired Kujo fd | 1023.856 | 143.075 | 725.675 | 880.781 | 1722.429 |
| linux-6.12 | regex | Blood bfd | 1057.603 | 153.139 | 824.448 | 903.885 | 1152.785 |
| linux-6.12 | metadata | kujo find | 1439.617 | 576.567 | 837.481 | 863.029 | 1269.883 |
| linux-6.12 | metadata | Kujo fd | 1549.366 | 576.501 | 752.465 | 971.602 | 1050.192 |
| linux-6.12 | metadata | Paired kujo find | 1560.322 | 576.336 | 937.923 | 985.057 | 1347.396 |
| linux-6.12 | metadata | Paired Kujo fd | 1448.610 | 574.904 | 775.512 | 871.074 | 2468.624 |
| linux-6.12 | metadata | Blood bfd | 1462.025 | 593.370 | 816.805 | 869.264 | 1483.709 |
| linux-6.12 | sorted | kujo find | 1058.506 | 170.851 | 855.502 | 888.362 | 1065.565 |
| linux-6.12 | sorted | Kujo fd | 987.543 | 170.626 | 757.846 | 816.917 | 1301.559 |
| linux-6.12 | sorted | Paired kujo find | 1072.891 | 170.752 | 749.731 | 903.219 | 1108.184 |
| linux-6.12 | sorted | Paired Kujo fd | 1056.069 | 169.820 | 784.956 | 886.647 | 1288.114 |
| linux-6.12 | sorted | Blood bfd | 1425.982 | 177.770 | 881.664 | 1247.559 | 1371.094 |
| linux-6.12 | traversal-only | kujo find | 1187.502 | 143.238 | 840.271 | 1043.847 | 1191.163 |
| linux-6.12 | traversal-only | Kujo fd | 998.431 | 142.834 | 753.422 | 855.597 | 871.580 |
| linux-6.12 | traversal-only | Paired kujo find | 952.247 | 142.654 | 714.345 | 809.626 | 1030.265 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1044.745 | 142.153 | 767.323 | 902.245 | 1428.684 |
| linux-6.12 | traversal-only | Blood bfd | 1006.642 | 150.837 | 820.940 | 856.288 | 1182.026 |
| linux-6.12 | first | kujo find | 6.987 | 1.833 | 4.991 | 5.067 | 5.265 |
| linux-6.12 | first | Kujo fd | 6.032 | 1.658 | 4.212 | 4.395 | 9.128 |
| linux-6.12 | first | Paired kujo find | 7.738 | 1.892 | 5.656 | 5.938 | 6.654 |
| linux-6.12 | first | Paired Kujo fd | 6.261 | 1.759 | 4.403 | 4.492 | 7.741 |
| linux-6.12 | first | Blood bfd | 9.117 | 2.120 | 6.763 | 7.002 | 7.186 |
| linux-6.12 | startup | kujo find | 4.929 | 1.564 | 3.340 | 3.390 | 3.707 |
| linux-6.12 | startup | Kujo fd | 4.789 | 1.492 | 3.158 | 3.312 | 3.589 |
| linux-6.12 | startup | Paired kujo find | 5.460 | 1.660 | 3.728 | 3.867 | 4.024 |
| linux-6.12 | startup | Paired Kujo fd | 4.961 | 1.544 | 3.281 | 3.409 | 3.914 |
| linux-6.12 | startup | Blood bfd | 7.799 | 1.908 | 5.587 | 5.891 | 6.066 |
| kubernetes-v1.32.0 | default | kujo find | 800.183 | 118.450 | 624.500 | 681.733 | 813.148 |
| kubernetes-v1.32.0 | default | Kujo fd | 797.137 | 118.838 | 633.656 | 677.606 | 842.751 |
| kubernetes-v1.32.0 | default | Paired kujo find | 836.378 | 119.617 | 670.902 | 717.533 | 885.618 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 900.680 | 120.055 | 758.708 | 781.653 | 893.424 |
| kubernetes-v1.32.0 | default | Blood bfd | 831.961 | 122.039 | 690.489 | 710.306 | 866.415 |
| kubernetes-v1.32.0 | all | kujo find | 825.499 | 107.285 | 711.821 | 719.494 | 934.452 |
| kubernetes-v1.32.0 | all | Kujo fd | 891.881 | 106.723 | 657.710 | 784.787 | 823.540 |
| kubernetes-v1.32.0 | all | Paired kujo find | 801.144 | 106.862 | 668.904 | 694.282 | 834.184 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 884.605 | 106.683 | 640.028 | 778.068 | 988.883 |
| kubernetes-v1.32.0 | all | Blood bfd | 804.321 | 109.417 | 655.480 | 694.674 | 755.044 |
| kubernetes-v1.32.0 | extension | kujo find | 794.306 | 105.185 | 654.291 | 688.648 | 805.698 |
| kubernetes-v1.32.0 | extension | Kujo fd | 829.208 | 105.264 | 679.807 | 725.203 | 818.127 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 782.596 | 104.885 | 646.090 | 678.021 | 979.120 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 822.566 | 104.635 | 669.347 | 718.203 | 773.270 |
| kubernetes-v1.32.0 | extension | Blood bfd | 832.555 | 107.328 | 673.791 | 726.131 | 1003.007 |
| kubernetes-v1.32.0 | regex | kujo find | 779.240 | 104.998 | 625.583 | 674.242 | 877.538 |
| kubernetes-v1.32.0 | regex | Kujo fd | 794.508 | 105.501 | 638.290 | 689.007 | 1071.655 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 774.706 | 105.460 | 649.942 | 669.106 | 749.209 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 851.780 | 105.057 | 661.542 | 745.780 | 790.500 |
| kubernetes-v1.32.0 | regex | Blood bfd | 772.806 | 109.023 | 650.146 | 663.073 | 725.660 |
| kubernetes-v1.32.0 | metadata | kujo find | 1207.864 | 229.999 | 820.621 | 977.865 | 3305.932 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1327.939 | 229.197 | 739.851 | 1098.210 | 1465.191 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1016.202 | 228.512 | 641.355 | 788.452 | 994.341 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1125.442 | 229.551 | 675.156 | 895.936 | 1254.521 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1019.314 | 237.115 | 677.869 | 783.894 | 1127.242 |
| kubernetes-v1.32.0 | sorted | kujo find | 827.656 | 118.710 | 679.718 | 710.273 | 813.722 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 946.775 | 118.512 | 696.256 | 828.263 | 919.860 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 836.557 | 118.294 | 680.329 | 718.172 | 1100.665 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 885.176 | 118.628 | 646.869 | 766.548 | 1190.926 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 1029.315 | 122.190 | 697.322 | 907.536 | 1072.102 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 933.982 | 105.601 | 656.031 | 827.482 | 1404.937 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 1136.953 | 105.162 | 756.785 | 1031.791 | 1293.968 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 995.753 | 105.490 | 669.984 | 890.889 | 1340.515 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 914.371 | 105.012 | 742.565 | 809.359 | 956.737 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 892.411 | 109.183 | 700.092 | 783.228 | 989.960 |
| kubernetes-v1.32.0 | first | kujo find | 7.264 | 1.900 | 5.191 | 5.343 | 17.550 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.325 | 1.758 | 4.341 | 4.567 | 24.336 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.874 | 1.941 | 5.640 | 5.933 | 8.870 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.556 | 1.846 | 4.654 | 4.705 | 5.041 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.274 | 2.131 | 6.883 | 7.140 | 7.218 |
| kubernetes-v1.32.0 | startup | kujo find | 5.210 | 1.634 | 3.553 | 3.580 | 3.707 |
| kubernetes-v1.32.0 | startup | Kujo fd | 5.022 | 1.554 | 3.425 | 3.459 | 4.551 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.803 | 1.696 | 3.953 | 4.109 | 4.184 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 5.503 | 1.624 | 3.522 | 3.879 | 14.035 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.915 | 1.993 | 5.813 | 5.937 | 5.979 |
| generated-wide-16384 | default | kujo find | 940.276 | 92.785 | 5.426 | 847.491 | 1165.487 |
| generated-wide-16384 | default | Kujo fd | 763.846 | 92.911 | 494.694 | 669.723 | 919.611 |
| generated-wide-16384 | default | Paired kujo find | 884.891 | 93.656 | 506.172 | 792.030 | 1049.095 |
| generated-wide-16384 | default | Paired Kujo fd | 702.821 | 93.974 | 571.647 | 608.190 | 679.085 |
| generated-wide-16384 | default | Blood bfd | 655.402 | 97.116 | 516.115 | 558.687 | 729.498 |
| generated-wide-16384 | all | kujo find | 729.557 | 92.475 | 545.309 | 637.160 | 652.081 |
| generated-wide-16384 | all | Kujo fd | 690.182 | 93.241 | 551.104 | 597.815 | 812.444 |
| generated-wide-16384 | all | Paired kujo find | 633.918 | 92.967 | 517.558 | 540.427 | 665.930 |
| generated-wide-16384 | all | Paired Kujo fd | 652.957 | 93.079 | 514.697 | 559.990 | 723.060 |
| generated-wide-16384 | all | Blood bfd | 640.054 | 95.902 | 518.665 | 543.967 | 551.093 |
| generated-wide-16384 | extension | kujo find | 643.521 | 92.629 | 495.318 | 550.933 | 707.607 |
| generated-wide-16384 | extension | Kujo fd | 649.878 | 92.531 | 495.057 | 557.736 | 596.037 |
| generated-wide-16384 | extension | Paired kujo find | 693.384 | 92.994 | 517.863 | 599.956 | 665.154 |
| generated-wide-16384 | extension | Paired Kujo fd | 617.229 | 93.076 | 480.537 | 524.627 | 949.650 |
| generated-wide-16384 | extension | Blood bfd | 664.363 | 96.120 | 522.904 | 568.024 | 584.602 |
| generated-wide-16384 | traversal-only | kujo find | 632.724 | 91.742 | 521.042 | 541.206 | 727.207 |
| generated-wide-16384 | traversal-only | Kujo fd | 607.978 | 91.384 | 496.277 | 516.553 | 628.860 |
| generated-wide-16384 | traversal-only | Paired kujo find | 669.075 | 91.940 | 517.237 | 577.293 | 631.820 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 793.985 | 91.965 | 570.742 | 702.020 | 733.109 |
| generated-wide-16384 | traversal-only | Blood bfd | 672.755 | 95.636 | 517.053 | 576.834 | 796.137 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.008 | 0.855 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.187 | 0.783 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.402 | 0.638 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.534 | 0.633 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.216 | 0.785 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.641 | 0.390 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.528 | 0.320 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.525 | 0.322 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.530 | 0.322 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.527 | 0.310 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 2.918 | 0.988 | 4.658 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 18.934 | 0.936 | 48.383 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.221 | 1.140 | 1.885 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.948 | 0.916 | 2.513 |
| source | bfd | cold | 8 | 7 | 30 | 2.910 | 1.279 | 3.731 |
| source | kujo | warm | 8 | 7 | 30 | 1.831 | 0.590 | 12.389 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.188 | 0.573 | 3.567 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.325 | 0.657 | 3.024 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.079 | 0.602 | 3.307 |
| source | bfd | warm | 8 | 7 | 30 | 1.036 | 0.610 | 4.243 |
| wide | kujo | cold | 1 | 0 | 8210 | 1414.867 | 118.944 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 763.150 | 114.934 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 1329.465 | 148.208 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 843.164 | 122.874 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 994.926 | 124.281 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 135.893 | 67.591 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 145.232 | 72.092 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 140.959 | 70.068 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 137.076 | 68.211 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 139.607 | 69.436 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1609.029 | 203.586 | 4.413 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 923.303 | 234.900 | 4.247 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 860.089 | 199.982 | 4.500 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 880.377 | 199.849 | 4.153 |
| wide | bfd | cold | 8 | 7 | 8198 | 1073.796 | 203.807 | 7.361 |
| wide | kujo | warm | 8 | 7 | 8210 | 390.232 | 195.219 | 3.786 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 397.102 | 197.978 | 3.457 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 391.397 | 193.850 | 3.890 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 398.486 | 198.699 | 3.914 |
| wide | bfd | warm | 8 | 7 | 8198 | 389.625 | 193.378 | 5.970 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.207 | 2.788 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.585 | 2.303 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.213 | 2.419 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.372 | 2.399 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.503 | 2.223 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.629 | 0.716 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.520 | 0.599 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.519 | 0.584 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.539 | 0.592 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.522 | 0.550 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 7.305 | 2.718 | 4.415 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 9.302 | 2.534 | 4.561 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 2.971 | 2.556 | 3.030 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.970 | 2.655 | 2.529 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.123 | 3.019 | 3.636 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.088 | 0.894 | 2.478 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.120 | 0.950 | 3.262 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.055 | 0.959 | 3.519 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.196 | 0.917 | 2.935 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.133 | 0.954 | 3.996 |
| generated-default | kujo | cold | 1 | 0 | 314 | 77.900 | 22.384 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 24.212 | 20.880 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 24.246 | 22.391 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 24.430 | 21.736 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 39.890 | 21.592 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 6.560 | 3.096 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 7.212 | 3.357 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 6.589 | 3.012 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 6.618 | 3.047 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 7.533 | 3.340 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 41.831 | 45.192 | 86.202 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 31.379 | 28.908 | 87.529 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 31.209 | 28.214 | 82.447 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 39.349 | 28.933 | 89.807 |
| generated-default | bfd | cold | 8 | 7 | 314 | 33.992 | 28.115 | 85.238 |
| generated-default | kujo | warm | 8 | 7 | 314 | 12.990 | 6.383 | 58.274 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.345 | 6.328 | 62.831 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.792 | 6.703 | 56.436 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 13.379 | 6.411 | 61.073 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.016 | 5.799 | 51.026 |
