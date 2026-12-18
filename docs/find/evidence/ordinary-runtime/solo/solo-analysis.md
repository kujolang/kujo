Of 39 previous losses, 24 now win. 15 still lose and 26 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.047639 | 0.006293 | 0.016162 | 0.929000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | -0.052077 | 0.000044 | 0.013632 | 0.585000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | -0.199492 | 0.047139 | 0.009270 | 4.751000 | 9 | -2 | 0 |
| Synthetic warm | generated-30000 | default | Kujo fd | 8 | -0.050925 | 0.033187 | 0.028444 | 4.656000 | 13 | 2 | 0 |
| Synthetic warm | generated-30000 | first | kujo find | 8 | -0.092042 | 0.001596 | 0.012119 | 0.606000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.970443 | 2.062946 | 0.380251 | 4.529000 | -6 | 0 | -1280 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.047166 | 1.907693 | -0.417763 | 4.343000 | -12 | 0 | -1840 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.332751 | -0.426739 | -0.095994 | 1.452000 | -3 | 0 | -512 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.560237 | 1.140952 | 0.169915 | 1.928000 | -42 | -5 | -824 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.665464 | 0.221749 | -0.470679 | 1.855000 | -42 | -7 | -1032 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.844145 | 0.362131 | -0.075709 | 1.545000 | -28 | -6 | -544 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -7.506646 | 1.117106 | 3.182102 | 15.423000 | -7 | 0 | -1288 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -3.066555 | 0.572902 | 1.649752 | 14.635000 | -12 | 0 | -1592 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -9.166660 | 0.812515 | 1.697969 | 15.396000 | -8 | 0 | -1328 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 8.963210 | 2.526265 | -0.348115 | 26.279000 | -9 | 0 | -1288 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -0.165587 | 1.150522 | -0.875144 | 25.480000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 0.182624 | -3.880311 | -1.475050 | 14.521000 | -10 | 0 | -1088 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | 0.660382 | -1.326214 | -0.626743 | 1.214000 | -7 | 0 | -1288 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 4.133977 | 0.256673 | -0.805754 | 13.349000 | 4 | -5 | 64 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.153959 | -0.535637 | -0.363167 | 12.802000 | -8 | -5 | -608 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | -0.230997 | 0.623269 | 0.526111 | 26.482000 | 54 | 4 | -168 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -4.965037 | 1.165388 | 0.929953 | 25.458000 | 70 | -4 | 88 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | -5.417823 | 0.329471 | 0.117657 | 24.245000 | 55 | 0 | -824 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | 2.301032 | -1.634519 | -0.202666 | 34.048000 | 52 | 17 | -168 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.987605 | 0.448454 | 0.372877 | 23.367000 | 49 | 1 | 600 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.778234 | 0.268817 | 0.770634 | 23.466000 | 68 | -2 | -320 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -26.363175 | 3.388179 | 0.089314 | 378.398000 | -170 | -51 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -26.626988 | 2.606428 | -1.275194 | 378.363000 | -140 | -47 | 0 |
| Production warm | kubernetes-v1.32.0 | metadata | kujo find | 1 | -4.479889 | 1.704844 | 5.241683 | 30.725000 | 2 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -4.527959 | 1.942162 | 1.157289 | 30.809000 | 2 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | first | kujo find | 8 | -0.091681 | 0.014241 | 0.048235 | 0.638000 | 0 | 1 | 0 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 4.029169 | -29.373374 | -15.616066 | 264.308000 | -52 | -1 | -1008 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 42.964753 | 3.007788 | 14.781731 | 111.385000 | 0 | 0 | -1288 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 21.055358 | -8.092850 | -5.833638 | 108.819000 | -8 | -2 | -1848 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 8.407153 | -8.159192 | 4.434620 | 86.775000 | -1 | 0 | -520 |
| Production cold | linux-6.12 | default | kujo find | 8 | 8.059358 | -2.931805 | -0.143580 | 149.929000 | -49 | -12 | -520 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 0.044431 | -3.826880 | 0.489833 | 147.578000 | -53 | -11 | -1160 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 10.068080 | -1.442146 | 1.309042 | 136.820000 | -33 | -10 | -208 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 24.427729 | -1.672284 | 0.251164 | 161.419000 | -28 | 15 | -168 |
| Production cold | linux-6.12 | first | kujo find | 8 | 0.470780 | -0.642153 | 0.190207 | 1.310000 | -6 | 0 | -1288 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 42.657416 | 16.637050 | 7.158206 | 79.918000 | 5 | 0 | 1544 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 20.986840 | 7.441665 | -0.506777 | 77.327000 | 0 | 1 | 936 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 36.709600 | -15.792485 | -20.542470 | 66.354000 | -9 | 2 | -1288 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.945694 | 7.573445 | -23.447079 | 69.121000 | -11 | 2 | -1848 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -11.105617 | 39.154143 | 40.217262 | 66.483000 | -6 | 0 | -1032 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -1.751869 | 19.114695 | 20.100897 | 67.153000 | -12 | 0 | -1592 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -17.713327 | 2.861190 | 3.612692 | 67.877000 | -8 | 0 | -1328 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 19.626811 | -10.182676 | -6.256189 | 63.661000 | -4 | 0 | -520 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 14.986473 | -7.356177 | -8.882475 | 64.274000 | -9 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -3.473331 | 4.032743 | 0.646122 | 125.828000 | -16 | -18 | 2016 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -2.886464 | 1.740360 | -1.244676 | 125.822000 | -16 | -11 | 1088 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 10.292367 | -0.521002 | 0.038584 | 104.671000 | -16 | -4 | -168 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -1.907904 | 0.485531 | -0.324466 | 104.105000 | -12 | -6 | 88 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 8.785143 | -1.090437 | 1.274295 | 102.656000 | -11 | -13 | -1096 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 8.131483 | 0.672319 | 0.066303 | 116.481000 | -6 | -7 | -168 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | -1.403474 | 0.205536 | 0.730792 | 114.895000 | -27 | -6 | -1080 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 11.883379 | 1.673677 | 0.754290 | 100.173000 | -7 | -16 | 600 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 2.619981 | 1.230968 | 0.845065 | 102.370000 | -18 | -10 | -320 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 0.479842 | -5.141554 | 3.384471 | 52.398000 | -13 | 0 | -1392 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 17.893835 | -5.111643 | 3.433027 | 52.089000 | -18 | 0 | -1680 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 6.627839 | -0.536257 | 1.578179 | 51.620000 | -13 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 16.393052 | 1.595866 | 9.538352 | 50.279000 | -6 | 0 | -1032 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | 7.254729 | -2.228280 | 4.132789 | 50.918000 | -12 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 12.575989 | -2.581342 | 3.258571 | 49.921000 | -10 | 0 | -1088 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 3.359771 | -5.964316 | 0.439469 | 82.675000 | -24 | -5 | -824 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.954 | 1.913 | 9.833 | 9.995 | 10.365 |
| kujo-source | default | Kujo fd | 11.032 | 1.769 | 9.085 | 9.305 | 10.458 |
| kujo-source | default | Paired kujo find | 12.221 | 1.904 | 9.930 | 10.321 | 10.428 |
| kujo-source | default | Paired Kujo fd | 11.578 | 1.791 | 9.683 | 9.696 | 10.537 |
| kujo-source | default | Blood bfd | 12.745 | 2.025 | 9.981 | 10.752 | 11.231 |
| kujo-source | all | kujo find | 8.618 | 1.378 | 7.089 | 7.233 | 7.561 |
| kujo-source | all | Kujo fd | 7.924 | 1.355 | 6.410 | 6.568 | 6.588 |
| kujo-source | all | Paired kujo find | 8.905 | 1.406 | 6.708 | 7.535 | 7.982 |
| kujo-source | all | Paired Kujo fd | 7.503 | 1.342 | 6.134 | 6.147 | 6.204 |
| kujo-source | all | Blood bfd | 9.245 | 1.632 | 7.390 | 7.613 | 7.918 |
| kujo-source | extension | kujo find | 8.978 | 1.508 | 6.980 | 7.435 | 7.804 |
| kujo-source | extension | Kujo fd | 7.559 | 1.421 | 6.118 | 6.129 | 6.262 |
| kujo-source | extension | Paired kujo find | 8.591 | 1.476 | 7.002 | 7.115 | 7.338 |
| kujo-source | extension | Paired Kujo fd | 8.162 | 1.383 | 6.549 | 6.803 | 6.956 |
| kujo-source | extension | Blood bfd | 9.825 | 1.663 | 7.732 | 8.204 | 8.507 |
| kujo-source | regex | kujo find | 8.290 | 1.397 | 6.680 | 6.913 | 7.044 |
| kujo-source | regex | Kujo fd | 7.914 | 1.296 | 6.316 | 6.571 | 6.618 |
| kujo-source | regex | Paired kujo find | 8.369 | 1.404 | 6.784 | 6.965 | 7.841 |
| kujo-source | regex | Paired Kujo fd | 7.997 | 1.335 | 6.606 | 6.716 | 6.799 |
| kujo-source | regex | Blood bfd | 9.429 | 1.686 | 7.557 | 7.743 | 8.198 |
| kujo-source | metadata | kujo find | 9.814 | 1.844 | 7.844 | 7.932 | 8.035 |
| kujo-source | metadata | Kujo fd | 8.589 | 1.727 | 6.819 | 6.911 | 7.854 |
| kujo-source | metadata | Paired kujo find | 9.323 | 1.811 | 7.244 | 7.500 | 8.222 |
| kujo-source | metadata | Paired Kujo fd | 8.529 | 1.646 | 6.793 | 6.967 | 7.470 |
| kujo-source | metadata | Blood bfd | 10.209 | 1.877 | 7.931 | 8.365 | 8.372 |
| kujo-source | sorted | kujo find | 32.102 | 4.529 | 26.521 | 27.605 | 27.701 |
| kujo-source | sorted | Kujo fd | 31.947 | 4.343 | 27.213 | 27.604 | 28.392 |
| kujo-source | sorted | Paired kujo find | 31.722 | 4.384 | 27.201 | 27.277 | 28.379 |
| kujo-source | sorted | Paired Kujo fd | 32.364 | 4.422 | 27.851 | 27.882 | 29.149 |
| kujo-source | sorted | Blood bfd | 30.039 | 4.649 | 24.923 | 25.390 | 26.017 |
| kujo-source | traversal-only | kujo find | 9.332 | 1.452 | 7.851 | 7.857 | 8.246 |
| kujo-source | traversal-only | Kujo fd | 8.803 | 1.352 | 7.236 | 7.386 | 8.631 |
| kujo-source | traversal-only | Paired kujo find | 9.428 | 1.523 | 7.803 | 7.899 | 8.611 |
| kujo-source | traversal-only | Paired Kujo fd | 8.737 | 1.420 | 6.879 | 7.243 | 7.942 |
| kujo-source | traversal-only | Blood bfd | 9.758 | 1.664 | 7.898 | 8.110 | 8.568 |
| kujo-source | first | kujo find | 7.904 | 1.210 | 6.618 | 6.715 | 6.850 |
| kujo-source | first | Kujo fd | 6.856 | 1.117 | 5.729 | 5.770 | 6.143 |
| kujo-source | first | Paired kujo find | 7.689 | 1.221 | 6.075 | 6.468 | 6.682 |
| kujo-source | first | Paired Kujo fd | 6.809 | 1.113 | 5.611 | 5.756 | 6.016 |
| kujo-source | first | Blood bfd | 8.674 | 1.342 | 7.211 | 7.350 | 7.357 |
| kujo-source | startup | kujo find | 7.095 | 1.066 | 5.613 | 6.029 | 6.179 |
| kujo-source | startup | Kujo fd | 6.708 | 1.091 | 5.442 | 5.651 | 5.987 |
| kujo-source | startup | Paired kujo find | 6.862 | 1.074 | 5.516 | 5.788 | 5.991 |
| kujo-source | startup | Paired Kujo fd | 6.323 | 1.012 | 5.059 | 5.327 | 5.568 |
| kujo-source | startup | Blood bfd | 8.068 | 1.216 | 6.748 | 6.759 | 7.250 |
| generated-30000 | default | kujo find | 34.162 | 7.092 | 26.944 | 27.276 | 27.660 |
| generated-30000 | default | Kujo fd | 33.851 | 7.236 | 26.615 | 26.639 | 26.908 |
| generated-30000 | default | Paired kujo find | 34.499 | 7.161 | 27.102 | 27.338 | 27.716 |
| generated-30000 | default | Paired Kujo fd | 33.596 | 6.928 | 26.110 | 26.712 | 27.150 |
| generated-30000 | default | Blood bfd | 34.565 | 7.472 | 26.792 | 27.466 | 27.565 |
| generated-30000 | all | kujo find | 73.193 | 15.423 | 55.384 | 57.770 | 58.659 |
| generated-30000 | all | Kujo fd | 71.119 | 16.027 | 55.092 | 55.185 | 59.932 |
| generated-30000 | all | Paired kujo find | 70.011 | 14.207 | 55.367 | 55.804 | 56.688 |
| generated-30000 | all | Paired Kujo fd | 70.266 | 14.698 | 55.264 | 55.568 | 56.297 |
| generated-30000 | all | Blood bfd | 72.076 | 15.448 | 56.263 | 56.628 | 57.702 |
| generated-30000 | extension | kujo find | 70.229 | 14.766 | 54.373 | 55.326 | 56.325 |
| generated-30000 | extension | Kujo fd | 70.978 | 14.635 | 54.592 | 56.016 | 56.348 |
| generated-30000 | extension | Paired kujo find | 69.299 | 14.059 | 53.869 | 55.519 | 55.855 |
| generated-30000 | extension | Paired Kujo fd | 69.328 | 14.076 | 54.768 | 55.185 | 55.650 |
| generated-30000 | extension | Blood bfd | 70.405 | 15.042 | 55.164 | 55.363 | 56.730 |
| generated-30000 | regex | kujo find | 72.651 | 15.396 | 54.931 | 57.255 | 58.395 |
| generated-30000 | regex | Kujo fd | 70.914 | 15.271 | 54.871 | 55.643 | 58.800 |
| generated-30000 | regex | Paired kujo find | 70.953 | 15.043 | 54.500 | 55.910 | 59.982 |
| generated-30000 | regex | Paired Kujo fd | 71.249 | 15.120 | 55.625 | 56.129 | 56.468 |
| generated-30000 | regex | Blood bfd | 71.839 | 16.200 | 54.950 | 55.673 | 56.173 |
| generated-30000 | metadata | kujo find | 139.711 | 82.980 | 56.015 | 56.403 | 61.002 |
| generated-30000 | metadata | Kujo fd | 138.278 | 82.744 | 55.306 | 55.534 | 55.666 |
| generated-30000 | metadata | Paired kujo find | 139.322 | 81.130 | 57.727 | 57.872 | 58.648 |
| generated-30000 | metadata | Paired Kujo fd | 139.014 | 82.343 | 55.525 | 56.182 | 57.265 |
| generated-30000 | metadata | Blood bfd | 141.804 | 84.657 | 56.621 | 57.147 | 62.447 |
| generated-30000 | sorted | kujo find | 99.850 | 26.279 | 69.008 | 73.314 | 73.839 |
| generated-30000 | sorted | Kujo fd | 98.474 | 25.480 | 70.672 | 72.879 | 73.278 |
| generated-30000 | sorted | Paired kujo find | 100.198 | 25.985 | 71.657 | 74.213 | 76.631 |
| generated-30000 | sorted | Paired Kujo fd | 99.349 | 24.824 | 69.807 | 73.280 | 74.761 |
| generated-30000 | sorted | Blood bfd | 97.323 | 26.620 | 69.874 | 70.627 | 73.668 |
| generated-30000 | traversal-only | kujo find | 71.396 | 14.912 | 55.261 | 56.484 | 62.207 |
| generated-30000 | traversal-only | Kujo fd | 69.714 | 14.521 | 54.957 | 55.193 | 64.626 |
| generated-30000 | traversal-only | Paired kujo find | 69.938 | 14.446 | 54.618 | 55.492 | 67.224 |
| generated-30000 | traversal-only | Paired Kujo fd | 71.189 | 15.026 | 54.191 | 56.163 | 56.978 |
| generated-30000 | traversal-only | Blood bfd | 73.594 | 16.655 | 56.484 | 56.945 | 57.384 |
| generated-30000 | first | kujo find | 7.529 | 1.214 | 5.966 | 6.315 | 6.471 |
| generated-30000 | first | Kujo fd | 7.346 | 1.180 | 5.750 | 6.108 | 7.101 |
| generated-30000 | first | Paired kujo find | 8.156 | 1.240 | 6.632 | 6.838 | 7.024 |
| generated-30000 | first | Paired Kujo fd | 7.028 | 1.125 | 5.477 | 5.903 | 6.351 |
| generated-30000 | first | Blood bfd | 8.855 | 1.460 | 7.372 | 7.477 | 7.766 |
| generated-30000 | startup | kujo find | 7.037 | 1.140 | 5.663 | 5.905 | 6.305 |
| generated-30000 | startup | Kujo fd | 6.372 | 1.111 | 5.223 | 5.248 | 5.432 |
| generated-30000 | startup | Paired kujo find | 6.712 | 1.190 | 5.320 | 5.555 | 5.889 |
| generated-30000 | startup | Paired Kujo fd | 6.519 | 1.140 | 5.253 | 5.465 | 6.434 |
| generated-30000 | startup | Blood bfd | 8.092 | 1.391 | 6.653 | 6.693 | 7.049 |
| linux-6.12 | default | kujo find | 618.679 | 93.984 | 498.480 | 518.188 | 533.249 |
| linux-6.12 | default | Kujo fd | 625.401 | 98.352 | 496.163 | 525.458 | 570.883 |
| linux-6.12 | default | Paired kujo find | 619.427 | 99.436 | 497.349 | 522.300 | 558.258 |
| linux-6.12 | default | Paired Kujo fd | 614.519 | 98.853 | 508.763 | 517.251 | 536.252 |
| linux-6.12 | default | Blood bfd | 630.455 | 101.054 | 509.978 | 532.483 | 555.536 |
| linux-6.12 | all | kujo find | 602.752 | 93.017 | 500.190 | 510.942 | 522.682 |
| linux-6.12 | all | Kujo fd | 612.177 | 93.532 | 511.088 | 517.601 | 546.402 |
| linux-6.12 | all | Paired kujo find | 614.924 | 92.700 | 516.572 | 520.503 | 554.064 |
| linux-6.12 | all | Paired Kujo fd | 622.254 | 93.986 | 506.589 | 528.708 | 541.919 |
| linux-6.12 | all | Blood bfd | 645.094 | 98.034 | 516.804 | 546.878 | 584.205 |
| linux-6.12 | extension | kujo find | 602.159 | 90.548 | 508.531 | 510.917 | 525.589 |
| linux-6.12 | extension | Kujo fd | 603.464 | 87.289 | 495.943 | 517.370 | 582.783 |
| linux-6.12 | extension | Paired kujo find | 595.463 | 89.998 | 496.649 | 505.465 | 585.948 |
| linux-6.12 | extension | Paired Kujo fd | 620.884 | 89.773 | 503.874 | 533.539 | 552.859 |
| linux-6.12 | extension | Blood bfd | 605.334 | 93.884 | 500.381 | 510.881 | 523.166 |
| linux-6.12 | regex | kujo find | 598.814 | 90.059 | 497.914 | 507.847 | 511.911 |
| linux-6.12 | regex | Kujo fd | 596.143 | 89.482 | 500.583 | 506.643 | 567.874 |
| linux-6.12 | regex | Paired kujo find | 601.606 | 92.143 | 496.165 | 509.637 | 530.880 |
| linux-6.12 | regex | Paired Kujo fd | 597.868 | 92.316 | 501.453 | 505.892 | 520.746 |
| linux-6.12 | regex | Blood bfd | 609.012 | 97.867 | 494.244 | 514.981 | 525.470 |
| linux-6.12 | metadata | kujo find | 764.484 | 264.308 | 499.487 | 506.699 | 523.036 |
| linux-6.12 | metadata | Kujo fd | 767.539 | 264.097 | 498.901 | 501.423 | 515.881 |
| linux-6.12 | metadata | Paired kujo find | 780.101 | 266.939 | 499.158 | 513.162 | 536.303 |
| linux-6.12 | metadata | Paired Kujo fd | 765.485 | 266.945 | 498.540 | 501.442 | 514.343 |
| linux-6.12 | metadata | Blood bfd | 793.858 | 274.186 | 515.151 | 517.163 | 530.057 |
| linux-6.12 | sorted | kujo find | 634.213 | 111.385 | 500.431 | 520.252 | 538.565 |
| linux-6.12 | sorted | Kujo fd | 623.112 | 108.819 | 506.366 | 512.853 | 517.888 |
| linux-6.12 | sorted | Paired kujo find | 619.431 | 107.991 | 503.824 | 511.923 | 519.638 |
| linux-6.12 | sorted | Paired Kujo fd | 628.946 | 109.000 | 505.062 | 516.643 | 538.611 |
| linux-6.12 | sorted | Blood bfd | 631.205 | 112.134 | 508.559 | 517.031 | 524.360 |
| linux-6.12 | traversal-only | kujo find | 590.005 | 86.775 | 494.648 | 502.689 | 520.657 |
| linux-6.12 | traversal-only | Kujo fd | 582.411 | 85.402 | 494.970 | 497.467 | 501.752 |
| linux-6.12 | traversal-only | Paired kujo find | 585.571 | 85.486 | 495.966 | 500.085 | 505.763 |
| linux-6.12 | traversal-only | Paired Kujo fd | 599.039 | 88.028 | 497.420 | 513.535 | 521.713 |
| linux-6.12 | traversal-only | Blood bfd | 598.165 | 89.936 | 500.270 | 506.262 | 520.313 |
| linux-6.12 | first | kujo find | 7.949 | 1.236 | 6.065 | 6.713 | 6.841 |
| linux-6.12 | first | Kujo fd | 7.270 | 1.204 | 5.589 | 6.000 | 6.516 |
| linux-6.12 | first | Paired kujo find | 8.147 | 1.242 | 6.143 | 6.782 | 7.454 |
| linux-6.12 | first | Paired Kujo fd | 7.096 | 1.142 | 5.423 | 5.914 | 7.330 |
| linux-6.12 | first | Blood bfd | 9.045 | 1.574 | 7.280 | 7.525 | 7.967 |
| linux-6.12 | startup | kujo find | 7.341 | 1.257 | 5.639 | 6.169 | 6.569 |
| linux-6.12 | startup | Kujo fd | 6.731 | 1.146 | 5.332 | 5.659 | 7.033 |
| linux-6.12 | startup | Paired kujo find | 6.955 | 1.169 | 5.715 | 5.791 | 6.124 |
| linux-6.12 | startup | Paired Kujo fd | 6.864 | 1.108 | 5.318 | 5.765 | 6.112 |
| linux-6.12 | startup | Blood bfd | 8.610 | 1.416 | 6.139 | 7.132 | 7.229 |
| kubernetes-v1.32.0 | default | kujo find | 579.821 | 79.918 | 492.328 | 499.903 | 504.160 |
| kubernetes-v1.32.0 | default | Kujo fd | 570.626 | 77.327 | 486.043 | 490.406 | 507.498 |
| kubernetes-v1.32.0 | default | Paired kujo find | 572.663 | 77.981 | 481.759 | 493.832 | 505.439 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 571.132 | 76.595 | 480.488 | 493.741 | 506.537 |
| kubernetes-v1.32.0 | default | Blood bfd | 563.184 | 76.917 | 481.826 | 488.057 | 498.361 |
| kubernetes-v1.32.0 | all | kujo find | 553.040 | 66.354 | 465.179 | 487.785 | 505.301 |
| kubernetes-v1.32.0 | all | Kujo fd | 576.406 | 69.121 | 463.972 | 506.512 | 519.997 |
| kubernetes-v1.32.0 | all | Paired kujo find | 573.582 | 66.711 | 462.752 | 506.871 | 557.397 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 599.853 | 70.496 | 492.723 | 526.827 | 544.867 |
| kubernetes-v1.32.0 | all | Blood bfd | 568.832 | 68.298 | 485.809 | 498.983 | 524.909 |
| kubernetes-v1.32.0 | extension | kujo find | 572.532 | 66.483 | 469.465 | 506.049 | 518.528 |
| kubernetes-v1.32.0 | extension | Kujo fd | 552.492 | 67.153 | 464.884 | 488.637 | 529.611 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 532.314 | 64.976 | 461.659 | 469.749 | 482.389 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 532.391 | 63.798 | 454.419 | 467.140 | 478.073 |
| kubernetes-v1.32.0 | extension | Blood bfd | 533.377 | 63.940 | 446.708 | 469.437 | 484.645 |
| kubernetes-v1.32.0 | regex | kujo find | 545.836 | 67.877 | 476.208 | 477.848 | 483.852 |
| kubernetes-v1.32.0 | regex | Kujo fd | 538.181 | 65.586 | 463.946 | 471.604 | 475.891 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 542.223 | 67.019 | 467.296 | 475.204 | 483.473 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 530.236 | 64.746 | 462.508 | 465.490 | 476.271 |
| kubernetes-v1.32.0 | regex | Blood bfd | 542.975 | 68.312 | 468.814 | 474.663 | 508.207 |
| kubernetes-v1.32.0 | metadata | kujo find | 581.438 | 115.547 | 461.966 | 465.713 | 470.912 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 581.356 | 115.025 | 462.711 | 466.331 | 482.877 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 584.348 | 116.345 | 465.092 | 468.224 | 471.806 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 579.784 | 114.841 | 455.034 | 464.391 | 476.435 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 585.641 | 118.516 | 461.358 | 467.125 | 470.013 |
| kubernetes-v1.32.0 | sorted | kujo find | 555.537 | 75.152 | 471.984 | 481.143 | 488.260 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 556.987 | 77.050 | 477.654 | 482.885 | 486.001 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 561.147 | 76.916 | 478.922 | 485.498 | 500.855 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 567.229 | 77.413 | 473.383 | 490.000 | 498.191 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 568.546 | 78.547 | 483.510 | 491.717 | 503.812 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 538.917 | 63.661 | 457.085 | 474.859 | 516.011 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 541.744 | 64.274 | 449.061 | 478.135 | 481.740 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 545.173 | 66.627 | 476.228 | 478.981 | 495.416 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 550.626 | 67.180 | 469.655 | 483.446 | 488.354 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 549.100 | 67.505 | 480.020 | 481.595 | 502.406 |
| kubernetes-v1.32.0 | first | kujo find | 8.637 | 1.462 | 6.091 | 7.163 | 7.929 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.511 | 1.369 | 5.917 | 6.142 | 6.664 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.258 | 1.482 | 6.430 | 6.793 | 6.930 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.487 | 1.446 | 5.688 | 6.080 | 6.952 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.426 | 1.707 | 7.451 | 7.734 | 8.165 |
| kubernetes-v1.32.0 | startup | kujo find | 7.908 | 1.377 | 6.269 | 6.478 | 8.710 |
| kubernetes-v1.32.0 | startup | Kujo fd | 7.163 | 1.282 | 5.704 | 5.781 | 6.393 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.297 | 1.337 | 5.815 | 5.960 | 7.613 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.344 | 1.272 | 5.925 | 6.107 | 6.735 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.756 | 1.628 | 6.717 | 7.125 | 7.467 |
| generated-wide-16384 | default | kujo find | 401.843 | 52.398 | 103.539 | 349.210 | 371.573 |
| generated-wide-16384 | default | Kujo fd | 401.873 | 52.089 | 342.467 | 348.546 | 365.435 |
| generated-wide-16384 | default | Paired kujo find | 398.459 | 50.978 | 344.090 | 346.355 | 349.589 |
| generated-wide-16384 | default | Paired Kujo fd | 398.440 | 51.179 | 345.938 | 347.682 | 361.193 |
| generated-wide-16384 | default | Blood bfd | 406.985 | 53.284 | 349.833 | 354.251 | 394.525 |
| generated-wide-16384 | all | kujo find | 404.562 | 52.001 | 346.128 | 350.640 | 357.651 |
| generated-wide-16384 | all | Kujo fd | 406.010 | 51.620 | 344.248 | 354.390 | 357.105 |
| generated-wide-16384 | all | Paired kujo find | 407.120 | 51.898 | 340.294 | 354.522 | 360.823 |
| generated-wide-16384 | all | Paired Kujo fd | 404.432 | 52.063 | 344.245 | 352.369 | 360.298 |
| generated-wide-16384 | all | Blood bfd | 406.547 | 52.478 | 344.537 | 354.606 | 357.561 |
| generated-wide-16384 | extension | kujo find | 397.820 | 50.279 | 337.438 | 347.841 | 364.966 |
| generated-wide-16384 | extension | Kujo fd | 393.996 | 50.918 | 335.890 | 344.927 | 373.299 |
| generated-wide-16384 | extension | Paired kujo find | 388.282 | 50.213 | 335.587 | 338.101 | 355.959 |
| generated-wide-16384 | extension | Paired Kujo fd | 389.863 | 50.203 | 335.293 | 339.660 | 354.811 |
| generated-wide-16384 | extension | Blood bfd | 396.224 | 52.491 | 338.656 | 344.958 | 358.436 |
| generated-wide-16384 | traversal-only | kujo find | 394.711 | 50.271 | 339.203 | 344.434 | 350.463 |
| generated-wide-16384 | traversal-only | Kujo fd | 394.823 | 49.921 | 335.068 | 344.817 | 346.800 |
| generated-wide-16384 | traversal-only | Paired kujo find | 395.142 | 50.582 | 341.764 | 344.560 | 347.446 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 391.565 | 49.625 | 338.926 | 342.059 | 347.818 |
| generated-wide-16384 | traversal-only | Blood bfd | 397.405 | 51.688 | 337.115 | 344.765 | 359.623 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.020 | 0.484 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.352 | 0.583 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.637 | 0.483 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.167 | 0.659 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.216 | 0.645 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.213 | 0.137 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.181 | 0.168 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.239 | 0.252 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.155 | 0.157 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.217 | 0.162 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 1.755 | 0.419 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 1.620 | 0.382 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 2.038 | 0.607 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.379 | 0.617 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.742 | 0.694 | 2.441 |
| source | kujo | warm | 8 | 0 | 30 | 0.221 | 0.178 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.304 | 0.234 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.200 | 0.156 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.200 | 0.180 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.455 | 0.251 | 1.624 |
| wide | kujo | cold | 1 | 0 | 8210 | 445.247 | 69.091 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 418.510 | 65.687 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 419.891 | 61.887 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 423.950 | 69.409 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 408.449 | 64.744 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 40.315 | 20.013 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 34.113 | 17.096 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 44.597 | 22.290 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 34.088 | 17.011 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 41.903 | 20.808 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 452.773 | 93.345 | 3.160 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 446.531 | 93.703 | 2.432 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 463.667 | 92.468 | 2.013 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 447.472 | 93.369 | 2.194 |
| wide | bfd | cold | 8 | 7 | 8198 | 441.527 | 94.441 | 3.653 |
| wide | kujo | warm | 8 | 7 | 8210 | 149.934 | 75.128 | 1.642 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 149.768 | 74.054 | 1.766 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 148.928 | 74.120 | 1.247 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 150.511 | 74.482 | 1.849 |
| wide | bfd | warm | 8 | 7 | 8198 | 151.286 | 74.584 | 2.662 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.912 | 2.871 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.825 | 3.035 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.740 | 2.870 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.706 | 2.946 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.581 | 3.075 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.450 | 0.416 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.529 | 0.440 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.284 | 0.277 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.325 | 0.366 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.190 | 0.232 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 2.355 | 2.950 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 1.921 | 3.043 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 1.552 | 2.896 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.539 | 3.025 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.639 | 3.318 | 2.601 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.245 | 0.449 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.307 | 0.313 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.298 | 0.280 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.237 | 0.318 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.489 | 0.407 | 1.590 |
| generated-default | kujo | cold | 1 | 0 | 314 | 15.864 | 11.264 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 18.920 | 13.616 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 13.568 | 10.378 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 13.899 | 10.774 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 20.065 | 14.707 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 3.662 | 1.614 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.524 | 1.034 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.129 | 0.804 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.475 | 1.058 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.441 | 0.912 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.881 | 14.676 | 38.708 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 19.611 | 15.643 | 40.732 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 19.981 | 15.820 | 41.915 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 18.956 | 14.915 | 40.570 |
| generated-default | bfd | cold | 8 | 7 | 314 | 18.618 | 15.315 | 34.247 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.755 | 2.555 | 14.046 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.827 | 2.794 | 17.952 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.864 | 2.491 | 13.562 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.211 | 2.686 | 17.764 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.730 | 2.655 | 12.842 |
