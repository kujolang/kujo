Of 39 previous losses, 22 now win. 17 still lose and 22 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.047639 | 0.009385 | 0.044879 | 0.980000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 1 | -0.055965 | 0.027611 | 0.046329 | 0.624000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.970443 | 1.207525 | 1.359172 | 5.051000 | -5 | 0 | -1032 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.047166 | 0.396143 | -0.011011 | 4.913000 | -10 | 0 | -1584 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.332751 | 0.169840 | 0.306308 | 1.751000 | -2 | 0 | -264 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.560237 | 0.047363 | -0.251743 | 2.250000 | -44 | -6 | -816 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.665464 | 0.072395 | 0.072749 | 1.917000 | -38 | -6 | -1040 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -0.365944 | 0.235001 | -0.270208 | 4.551000 | -38 | -5 | -1320 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.042680 | 0.610660 | -0.499339 | 4.327000 | -43 | -5 | -1872 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.844145 | -0.470509 | -0.359270 | 1.542000 | -34 | -7 | -552 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -3.905068 | 1.138301 | 1.962414 | 7.161000 | -6 | 0 | -544 |
| Synthetic cold | generated-30000 | default | Kujo fd | 1 | -4.371650 | 0.816092 | 1.250907 | 7.182000 | -11 | 0 | -856 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 8.963210 | 2.410203 | 1.140113 | 24.162000 | -6 | 0 | -1040 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 0.182624 | -1.678625 | 4.551953 | 16.035000 | -8 | 0 | -824 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | 0.660382 | -0.956037 | -0.137675 | 1.220000 | -7 | 0 | -1296 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 4.133977 | 0.218862 | 1.048105 | 12.934000 | 50 | -3 | 72 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.153959 | -0.520517 | 0.800835 | 12.327000 | 39 | -5 | -600 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -4.965037 | 0.237081 | -0.284095 | 25.148000 | 62 | 19 | 80 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | 2.301032 | -1.952632 | 0.296530 | 36.003000 | 53 | 6 | -176 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.987605 | 0.288734 | 0.376832 | 24.454000 | 90 | 20 | 592 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.778234 | -0.277011 | 0.221157 | 23.023000 | 71 | 9 | -320 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -26.363175 | 101.432060 | 116.276592 | 384.364000 | -152 | -96 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -26.626988 | 106.553151 | 121.090087 | 384.931000 | -152 | -81 | 0 |
| Production warm | kubernetes-v1.32.0 | startup | kujo find | 8 | -0.051386 | 0.009060 | 0.026619 | 0.591000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 4.029169 | -16.810086 | -2.516960 | 267.235000 | -3 | 2 | -760 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 42.964753 | 7.487843 | 10.269736 | 112.076000 | -5 | -1 | -1040 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 21.055358 | 9.913080 | 6.455589 | 112.264000 | -13 | -1 | -1592 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 8.407153 | 20.690529 | 21.716298 | 91.920000 | -3 | 0 | -272 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -12.164129 | 12.398661 | -9.654165 | 95.279000 | -8 | 0 | -824 |
| Production cold | linux-6.12 | default | kujo find | 8 | 8.059358 | -3.412210 | 0.044128 | 151.853000 | -45 | -17 | -528 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 0.044431 | -4.999119 | -1.025072 | 151.185000 | -51 | -29 | -1160 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -3.103452 | 0.172307 | 1.118599 | 142.294000 | -47 | -20 | 72 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -2.394097 | 1.283132 | 2.212026 | 141.233000 | -54 | -22 | -840 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 10.068080 | -1.403374 | 0.519809 | 140.592000 | -45 | -25 | -216 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 24.427729 | -0.753333 | 1.686090 | 166.312000 | -34 | -22 | -176 |
| Production cold | linux-6.12 | first | kujo find | 8 | 0.470780 | -1.240993 | 0.003581 | 1.455000 | -6 | 0 | -1296 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 42.657416 | 43.554634 | 46.794088 | 78.453000 | 8 | 0 | 1560 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 20.986840 | 36.649198 | 24.088832 | 78.403000 | 5 | 1 | 976 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 36.709600 | 32.139956 | 4.033699 | 66.444000 | -6 | 0 | -1040 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.945694 | 13.679698 | 6.067140 | 65.443000 | -10 | 0 | -1592 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -11.105617 | 0.728776 | -0.766629 | 65.186000 | -5 | 0 | -784 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -1.751869 | 5.031114 | -8.211674 | 67.671000 | -10 | 0 | -1336 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -0.275693 | 1.524560 | 5.137213 | 116.076000 | -3 | 0 | -760 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 19.626811 | 30.804015 | 28.776821 | 63.519000 | -4 | 0 | -272 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 14.986473 | -3.506765 | -0.484179 | 62.920000 | -8 | 0 | -824 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -3.473331 | 2.103835 | 1.031943 | 127.813000 | -5 | 6 | 2024 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -2.886464 | 1.320503 | 0.869354 | 127.060000 | -9 | 4 | 1120 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 10.292367 | -0.503406 | 0.409824 | 109.812000 | -11 | -8 | -176 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -1.907904 | 0.435688 | -0.040126 | 106.136000 | -1 | -6 | 80 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 8.785143 | -2.039014 | -0.874617 | 107.246000 | -18 | 1 | -1104 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 8.131483 | -0.198045 | 0.287002 | 118.566000 | 2 | 4 | -176 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 11.883379 | -0.364008 | 0.277178 | 107.231000 | 4 | -7 | 592 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 2.619981 | -1.156197 | 0.216331 | 108.121000 | 0 | -4 | -320 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 0.479842 | -5.462991 | -0.407238 | 58.321000 | -12 | 0 | -1144 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 17.893835 | -5.458776 | 0.303305 | 58.149000 | -16 | 0 | -1416 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 6.627839 | -4.999537 | -2.117936 | 58.117000 | -11 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 16.393052 | 11.446989 | 3.032720 | 53.488000 | -5 | 0 | -784 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | 7.254729 | 7.786026 | 1.355872 | 54.658000 | -10 | 0 | -1336 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -17.540159 | 10.137644 | 0.038515 | 53.667000 | -3 | 0 | -272 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 12.575989 | 2.837249 | 4.047801 | 54.805000 | -8 | 0 | -824 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 3.359771 | -4.633248 | 0.414236 | 89.476000 | -19 | 0 | -832 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.291 | 2.224 | 8.612 | 9.067 | 9.636 |
| kujo-source | default | Kujo fd | 10.907 | 2.084 | 8.635 | 8.768 | 9.183 |
| kujo-source | default | Paired kujo find | 11.153 | 2.154 | 8.908 | 8.964 | 9.598 |
| kujo-source | default | Paired Kujo fd | 10.874 | 2.006 | 8.182 | 8.898 | 9.122 |
| kujo-source | default | Blood bfd | 12.059 | 2.323 | 9.177 | 9.736 | 9.961 |
| kujo-source | all | kujo find | 8.852 | 1.606 | 6.278 | 7.296 | 7.785 |
| kujo-source | all | Kujo fd | 8.216 | 1.522 | 6.006 | 6.686 | 6.884 |
| kujo-source | all | Paired kujo find | 7.900 | 1.581 | 5.902 | 6.319 | 7.061 |
| kujo-source | all | Paired Kujo fd | 7.973 | 1.464 | 5.699 | 6.509 | 6.952 |
| kujo-source | all | Blood bfd | 9.052 | 1.746 | 6.844 | 7.121 | 7.499 |
| kujo-source | extension | kujo find | 8.947 | 1.562 | 7.050 | 7.382 | 7.603 |
| kujo-source | extension | Kujo fd | 8.650 | 1.552 | 6.849 | 7.037 | 7.098 |
| kujo-source | extension | Paired kujo find | 8.953 | 1.696 | 7.159 | 7.181 | 7.406 |
| kujo-source | extension | Paired Kujo fd | 8.202 | 1.575 | 6.207 | 6.627 | 6.744 |
| kujo-source | extension | Blood bfd | 9.640 | 1.843 | 7.775 | 7.885 | 7.958 |
| kujo-source | regex | kujo find | 8.812 | 1.688 | 7.090 | 7.214 | 7.273 |
| kujo-source | regex | Kujo fd | 8.297 | 1.561 | 6.679 | 6.692 | 6.981 |
| kujo-source | regex | Paired kujo find | 8.342 | 1.541 | 6.684 | 6.899 | 6.947 |
| kujo-source | regex | Paired Kujo fd | 7.796 | 1.408 | 6.297 | 6.391 | 6.767 |
| kujo-source | regex | Blood bfd | 9.688 | 1.948 | 7.557 | 7.725 | 7.882 |
| kujo-source | metadata | kujo find | 9.360 | 2.046 | 7.289 | 7.366 | 7.583 |
| kujo-source | metadata | Kujo fd | 8.984 | 1.853 | 6.688 | 7.131 | 7.378 |
| kujo-source | metadata | Paired kujo find | 9.286 | 1.844 | 6.981 | 7.442 | 7.649 |
| kujo-source | metadata | Paired Kujo fd | 8.421 | 1.761 | 6.562 | 6.660 | 7.096 |
| kujo-source | metadata | Blood bfd | 9.658 | 2.153 | 7.404 | 7.439 | 7.538 |
| kujo-source | sorted | kujo find | 32.708 | 5.051 | 26.856 | 27.050 | 28.169 |
| kujo-source | sorted | Kujo fd | 31.897 | 4.913 | 26.647 | 27.001 | 29.071 |
| kujo-source | sorted | Paired kujo find | 31.349 | 4.983 | 25.994 | 26.366 | 26.747 |
| kujo-source | sorted | Paired Kujo fd | 31.908 | 5.004 | 26.701 | 26.904 | 26.913 |
| kujo-source | sorted | Blood bfd | 31.500 | 5.079 | 25.997 | 26.530 | 26.582 |
| kujo-source | traversal-only | kujo find | 9.843 | 1.751 | 7.862 | 8.092 | 8.389 |
| kujo-source | traversal-only | Kujo fd | 9.316 | 1.693 | 6.766 | 7.740 | 7.774 |
| kujo-source | traversal-only | Paired kujo find | 9.536 | 1.733 | 7.243 | 7.737 | 8.868 |
| kujo-source | traversal-only | Paired Kujo fd | 8.758 | 1.638 | 6.831 | 7.088 | 7.392 |
| kujo-source | traversal-only | Blood bfd | 9.673 | 1.965 | 7.631 | 7.797 | 8.114 |
| kujo-source | first | kujo find | 7.508 | 1.309 | 6.156 | 6.178 | 6.834 |
| kujo-source | first | Kujo fd | 7.507 | 1.281 | 5.761 | 6.263 | 7.027 |
| kujo-source | first | Paired kujo find | 7.958 | 1.386 | 6.435 | 6.572 | 6.811 |
| kujo-source | first | Paired Kujo fd | 7.191 | 1.343 | 5.550 | 5.848 | 6.201 |
| kujo-source | first | Blood bfd | 9.069 | 1.638 | 7.216 | 7.398 | 7.890 |
| kujo-source | startup | kujo find | 6.772 | 1.298 | 5.440 | 5.445 | 5.801 |
| kujo-source | startup | Kujo fd | 7.021 | 1.285 | 5.667 | 5.708 | 5.844 |
| kujo-source | startup | Paired kujo find | 6.708 | 1.270 | 5.433 | 5.472 | 5.740 |
| kujo-source | startup | Paired Kujo fd | 6.612 | 1.199 | 5.320 | 5.332 | 5.660 |
| kujo-source | startup | Blood bfd | 7.487 | 1.521 | 5.866 | 5.966 | 7.033 |
| generated-30000 | default | kujo find | 33.705 | 7.161 | 24.834 | 26.188 | 26.715 |
| generated-30000 | default | Kujo fd | 33.383 | 7.182 | 24.498 | 26.127 | 26.201 |
| generated-30000 | default | Paired kujo find | 31.743 | 6.950 | 24.793 | 24.881 | 25.572 |
| generated-30000 | default | Paired Kujo fd | 32.132 | 7.365 | 24.764 | 24.767 | 24.957 |
| generated-30000 | default | Blood bfd | 32.567 | 7.112 | 25.291 | 25.455 | 25.765 |
| generated-30000 | all | kujo find | 63.875 | 15.375 | 46.148 | 48.193 | 48.805 |
| generated-30000 | all | Kujo fd | 62.761 | 15.486 | 45.720 | 46.979 | 47.950 |
| generated-30000 | all | Paired kujo find | 62.828 | 15.603 | 47.156 | 47.616 | 49.157 |
| generated-30000 | all | Paired Kujo fd | 63.200 | 15.552 | 46.371 | 47.495 | 48.127 |
| generated-30000 | all | Blood bfd | 64.421 | 16.502 | 46.498 | 47.760 | 47.919 |
| generated-30000 | extension | kujo find | 63.875 | 15.286 | 47.353 | 48.589 | 51.911 |
| generated-30000 | extension | Kujo fd | 62.404 | 15.464 | 46.511 | 46.940 | 47.482 |
| generated-30000 | extension | Paired kujo find | 66.745 | 15.977 | 48.507 | 50.768 | 50.919 |
| generated-30000 | extension | Paired Kujo fd | 64.614 | 15.581 | 48.089 | 49.033 | 52.055 |
| generated-30000 | extension | Blood bfd | 65.913 | 16.071 | 48.904 | 49.910 | 51.867 |
| generated-30000 | regex | kujo find | 66.278 | 15.481 | 50.581 | 50.797 | 53.242 |
| generated-30000 | regex | Kujo fd | 65.988 | 15.771 | 49.251 | 51.040 | 52.564 |
| generated-30000 | regex | Paired kujo find | 67.883 | 15.525 | 50.186 | 52.515 | 52.964 |
| generated-30000 | regex | Paired Kujo fd | 66.222 | 15.460 | 49.770 | 50.762 | 51.692 |
| generated-30000 | regex | Blood bfd | 69.149 | 16.820 | 50.368 | 52.449 | 54.265 |
| generated-30000 | metadata | kujo find | 133.035 | 80.620 | 52.415 | 52.577 | 52.822 |
| generated-30000 | metadata | Kujo fd | 133.628 | 81.682 | 51.946 | 52.617 | 52.669 |
| generated-30000 | metadata | Paired kujo find | 136.874 | 83.401 | 53.412 | 53.446 | 53.473 |
| generated-30000 | metadata | Paired Kujo fd | 136.150 | 84.022 | 51.401 | 51.402 | 52.782 |
| generated-30000 | metadata | Blood bfd | 140.083 | 85.276 | 53.617 | 54.437 | 54.807 |
| generated-30000 | sorted | kujo find | 88.000 | 24.162 | 63.304 | 63.838 | 65.646 |
| generated-30000 | sorted | Kujo fd | 85.341 | 23.596 | 60.751 | 61.745 | 64.091 |
| generated-30000 | sorted | Paired kujo find | 86.860 | 24.016 | 62.439 | 62.483 | 64.348 |
| generated-30000 | sorted | Paired Kujo fd | 85.541 | 23.319 | 58.834 | 62.644 | 63.196 |
| generated-30000 | sorted | Blood bfd | 85.590 | 23.881 | 60.483 | 61.815 | 66.486 |
| generated-30000 | traversal-only | kujo find | 70.283 | 15.526 | 53.873 | 54.757 | 70.402 |
| generated-30000 | traversal-only | Kujo fd | 71.204 | 16.035 | 53.389 | 55.169 | 61.164 |
| generated-30000 | traversal-only | Paired kujo find | 69.526 | 14.645 | 53.490 | 54.279 | 58.618 |
| generated-30000 | traversal-only | Paired Kujo fd | 66.652 | 14.334 | 48.578 | 52.420 | 53.566 |
| generated-30000 | traversal-only | Blood bfd | 72.882 | 16.878 | 54.516 | 56.004 | 59.669 |
| generated-30000 | first | kujo find | 7.050 | 1.220 | 5.691 | 5.753 | 5.973 |
| generated-30000 | first | Kujo fd | 6.851 | 1.153 | 5.408 | 5.714 | 5.751 |
| generated-30000 | first | Paired kujo find | 7.188 | 1.248 | 5.869 | 5.920 | 6.006 |
| generated-30000 | first | Paired Kujo fd | 6.601 | 1.176 | 5.197 | 5.425 | 5.475 |
| generated-30000 | first | Blood bfd | 8.006 | 1.518 | 6.455 | 6.534 | 6.571 |
| generated-30000 | startup | kujo find | 6.508 | 1.173 | 5.193 | 5.379 | 5.416 |
| generated-30000 | startup | Kujo fd | 6.360 | 1.064 | 5.263 | 5.296 | 5.820 |
| generated-30000 | startup | Paired kujo find | 6.369 | 1.121 | 5.234 | 5.298 | 5.569 |
| generated-30000 | startup | Paired Kujo fd | 6.127 | 1.061 | 5.058 | 5.062 | 5.165 |
| generated-30000 | startup | Blood bfd | 7.526 | 1.340 | 6.186 | 6.198 | 6.505 |
| linux-6.12 | default | kujo find | 489.098 | 95.231 | 376.975 | 393.666 | 401.280 |
| linux-6.12 | default | Kujo fd | 484.849 | 94.160 | 386.946 | 390.069 | 396.191 |
| linux-6.12 | default | Paired kujo find | 491.510 | 95.265 | 390.121 | 396.245 | 400.537 |
| linux-6.12 | default | Paired Kujo fd | 485.743 | 93.914 | 390.164 | 391.333 | 398.393 |
| linux-6.12 | default | Blood bfd | 495.526 | 97.530 | 387.270 | 397.115 | 398.949 |
| linux-6.12 | all | kujo find | 481.445 | 89.944 | 385.824 | 391.501 | 398.798 |
| linux-6.12 | all | Kujo fd | 483.453 | 91.384 | 388.301 | 392.069 | 394.308 |
| linux-6.12 | all | Paired kujo find | 477.865 | 87.242 | 385.601 | 391.612 | 393.492 |
| linux-6.12 | all | Paired Kujo fd | 475.715 | 87.675 | 386.168 | 388.503 | 395.100 |
| linux-6.12 | all | Blood bfd | 484.241 | 93.421 | 387.521 | 391.859 | 399.286 |
| linux-6.12 | extension | kujo find | 481.670 | 88.652 | 391.901 | 392.209 | 402.885 |
| linux-6.12 | extension | Kujo fd | 484.874 | 89.388 | 390.556 | 395.144 | 398.040 |
| linux-6.12 | extension | Paired kujo find | 473.498 | 86.270 | 385.241 | 387.400 | 396.111 |
| linux-6.12 | extension | Paired Kujo fd | 485.189 | 88.864 | 386.159 | 394.873 | 401.697 |
| linux-6.12 | extension | Blood bfd | 486.855 | 92.002 | 391.937 | 394.853 | 397.443 |
| linux-6.12 | regex | kujo find | 476.736 | 87.591 | 385.668 | 389.145 | 397.198 |
| linux-6.12 | regex | Kujo fd | 472.694 | 86.056 | 384.414 | 388.019 | 394.792 |
| linux-6.12 | regex | Paired kujo find | 472.589 | 85.006 | 385.338 | 387.048 | 390.959 |
| linux-6.12 | regex | Paired Kujo fd | 477.007 | 86.897 | 386.084 | 389.957 | 396.894 |
| linux-6.12 | regex | Blood bfd | 479.719 | 91.932 | 385.766 | 389.445 | 402.926 |
| linux-6.12 | metadata | kujo find | 658.378 | 267.235 | 387.346 | 391.936 | 420.659 |
| linux-6.12 | metadata | Kujo fd | 659.970 | 266.555 | 386.769 | 391.017 | 411.438 |
| linux-6.12 | metadata | Paired kujo find | 660.895 | 268.744 | 386.787 | 393.505 | 416.516 |
| linux-6.12 | metadata | Paired Kujo fd | 655.474 | 267.211 | 386.401 | 387.851 | 411.446 |
| linux-6.12 | metadata | Blood bfd | 675.188 | 274.149 | 387.484 | 401.039 | 418.270 |
| linux-6.12 | sorted | kujo find | 517.066 | 112.076 | 395.983 | 404.813 | 406.715 |
| linux-6.12 | sorted | Kujo fd | 519.492 | 112.264 | 396.333 | 405.854 | 410.641 |
| linux-6.12 | sorted | Paired kujo find | 506.797 | 109.750 | 395.754 | 397.047 | 414.466 |
| linux-6.12 | sorted | Paired Kujo fd | 513.036 | 111.725 | 396.221 | 401.311 | 406.758 |
| linux-6.12 | sorted | Blood bfd | 509.579 | 113.378 | 395.423 | 395.745 | 400.886 |
| linux-6.12 | traversal-only | kujo find | 557.731 | 91.920 | 397.932 | 461.358 | 483.319 |
| linux-6.12 | traversal-only | Kujo fd | 549.439 | 95.279 | 386.643 | 453.850 | 513.256 |
| linux-6.12 | traversal-only | Paired kujo find | 536.015 | 91.210 | 396.477 | 445.344 | 475.261 |
| linux-6.12 | traversal-only | Paired Kujo fd | 559.093 | 90.468 | 392.169 | 465.130 | 473.652 |
| linux-6.12 | traversal-only | Blood bfd | 537.041 | 96.830 | 397.572 | 440.211 | 500.943 |
| linux-6.12 | first | kujo find | 7.840 | 1.365 | 5.879 | 6.501 | 6.867 |
| linux-6.12 | first | Kujo fd | 7.604 | 1.231 | 5.915 | 6.334 | 6.539 |
| linux-6.12 | first | Paired kujo find | 8.743 | 1.342 | 5.984 | 7.401 | 7.860 |
| linux-6.12 | first | Paired Kujo fd | 7.401 | 1.290 | 5.724 | 6.071 | 7.823 |
| linux-6.12 | first | Blood bfd | 8.397 | 1.506 | 5.927 | 6.849 | 7.856 |
| linux-6.12 | startup | kujo find | 7.082 | 1.245 | 5.661 | 5.837 | 6.531 |
| linux-6.12 | startup | Kujo fd | 6.961 | 1.189 | 5.568 | 5.705 | 6.051 |
| linux-6.12 | startup | Paired kujo find | 6.855 | 1.224 | 4.789 | 5.631 | 5.914 |
| linux-6.12 | startup | Paired Kujo fd | 6.633 | 1.169 | 4.654 | 5.548 | 6.914 |
| linux-6.12 | startup | Blood bfd | 8.044 | 1.457 | 5.696 | 6.562 | 7.290 |
| kubernetes-v1.32.0 | default | kujo find | 481.251 | 78.453 | 340.290 | 400.824 | 430.982 |
| kubernetes-v1.32.0 | default | Kujo fd | 474.346 | 78.403 | 340.241 | 397.535 | 431.165 |
| kubernetes-v1.32.0 | default | Paired kujo find | 434.457 | 77.895 | 339.253 | 358.160 | 449.254 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 450.257 | 78.175 | 339.355 | 369.555 | 423.599 |
| kubernetes-v1.32.0 | default | Blood bfd | 437.697 | 77.818 | 338.189 | 360.576 | 504.816 |
| kubernetes-v1.32.0 | all | kujo find | 427.285 | 66.444 | 334.029 | 359.958 | 428.602 |
| kubernetes-v1.32.0 | all | Kujo fd | 408.825 | 65.443 | 328.822 | 343.382 | 371.963 |
| kubernetes-v1.32.0 | all | Paired kujo find | 423.251 | 67.765 | 328.526 | 356.946 | 399.508 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 402.758 | 66.156 | 329.857 | 336.602 | 359.896 |
| kubernetes-v1.32.0 | all | Blood bfd | 395.145 | 66.866 | 326.770 | 328.279 | 379.042 |
| kubernetes-v1.32.0 | extension | kujo find | 400.594 | 65.186 | 332.801 | 336.195 | 344.610 |
| kubernetes-v1.32.0 | extension | Kujo fd | 404.897 | 67.671 | 333.212 | 337.226 | 378.513 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 401.361 | 64.558 | 327.782 | 337.914 | 419.866 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 413.108 | 67.316 | 329.536 | 344.523 | 384.699 |
| kubernetes-v1.32.0 | extension | Blood bfd | 399.866 | 66.825 | 326.113 | 331.539 | 390.137 |
| kubernetes-v1.32.0 | regex | kujo find | 394.011 | 62.804 | 329.118 | 331.284 | 332.164 |
| kubernetes-v1.32.0 | regex | Kujo fd | 393.352 | 64.019 | 327.938 | 330.452 | 331.852 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 405.090 | 65.469 | 330.967 | 339.621 | 341.876 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 391.125 | 63.775 | 326.890 | 327.888 | 351.141 |
| kubernetes-v1.32.0 | regex | Blood bfd | 427.771 | 68.765 | 326.507 | 361.471 | 369.177 |
| kubernetes-v1.32.0 | metadata | kujo find | 449.967 | 116.076 | 328.868 | 333.602 | 338.524 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 445.448 | 116.047 | 327.788 | 329.583 | 380.700 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 444.830 | 115.406 | 329.424 | 330.068 | 438.481 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 450.644 | 114.779 | 330.867 | 335.438 | 375.457 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 448.442 | 118.434 | 327.167 | 329.888 | 343.265 |
| kubernetes-v1.32.0 | sorted | kujo find | 420.922 | 77.018 | 338.871 | 343.324 | 348.500 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 416.248 | 75.886 | 334.676 | 340.362 | 369.593 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 415.260 | 76.421 | 336.231 | 338.778 | 365.342 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 428.066 | 76.465 | 337.502 | 349.905 | 382.851 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 421.054 | 79.341 | 335.660 | 342.100 | 344.719 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 430.054 | 63.519 | 334.253 | 366.991 | 380.816 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 395.743 | 62.920 | 329.271 | 333.785 | 390.552 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 401.277 | 64.459 | 329.073 | 336.567 | 387.468 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 396.228 | 64.498 | 328.617 | 331.730 | 358.779 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 399.250 | 66.289 | 330.730 | 333.245 | 375.781 |
| kubernetes-v1.32.0 | first | kujo find | 7.746 | 1.405 | 5.982 | 6.332 | 6.427 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.127 | 1.286 | 5.620 | 5.841 | 5.899 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.570 | 1.393 | 5.858 | 6.218 | 6.351 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.002 | 1.302 | 5.591 | 5.700 | 5.867 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.488 | 1.604 | 6.700 | 6.884 | 7.170 |
| kubernetes-v1.32.0 | startup | kujo find | 7.014 | 1.308 | 5.438 | 5.706 | 5.977 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.940 | 1.284 | 5.407 | 5.665 | 5.733 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.937 | 1.266 | 5.385 | 5.633 | 6.049 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.879 | 1.233 | 4.341 | 5.646 | 6.121 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.785 | 1.487 | 6.221 | 6.279 | 6.677 |
| generated-wide-16384 | default | kujo find | 398.497 | 58.321 | 58.521 | 340.176 | 344.468 |
| generated-wide-16384 | default | Kujo fd | 398.501 | 58.149 | 335.385 | 340.352 | 344.828 |
| generated-wide-16384 | default | Paired kujo find | 398.904 | 57.110 | 336.610 | 341.061 | 346.792 |
| generated-wide-16384 | default | Paired Kujo fd | 398.198 | 57.396 | 334.668 | 340.437 | 369.942 |
| generated-wide-16384 | default | Blood bfd | 403.960 | 60.351 | 341.873 | 343.552 | 346.684 |
| generated-wide-16384 | all | kujo find | 416.992 | 59.032 | 342.928 | 358.724 | 365.597 |
| generated-wide-16384 | all | Kujo fd | 416.078 | 58.117 | 333.950 | 360.836 | 408.434 |
| generated-wide-16384 | all | Paired kujo find | 417.592 | 56.773 | 339.979 | 360.819 | 371.782 |
| generated-wide-16384 | all | Paired Kujo fd | 418.196 | 57.316 | 343.459 | 359.810 | 365.843 |
| generated-wide-16384 | all | Blood bfd | 421.078 | 58.772 | 330.257 | 361.821 | 395.742 |
| generated-wide-16384 | extension | kujo find | 395.924 | 53.488 | 330.085 | 341.817 | 364.034 |
| generated-wide-16384 | extension | Kujo fd | 392.263 | 54.658 | 330.216 | 337.663 | 343.375 |
| generated-wide-16384 | extension | Paired kujo find | 392.891 | 54.564 | 328.957 | 338.327 | 353.310 |
| generated-wide-16384 | extension | Paired Kujo fd | 390.907 | 53.730 | 329.342 | 337.390 | 364.500 |
| generated-wide-16384 | extension | Blood bfd | 384.477 | 55.466 | 329.011 | 330.769 | 345.711 |
| generated-wide-16384 | traversal-only | kujo find | 397.587 | 53.667 | 332.676 | 341.531 | 385.317 |
| generated-wide-16384 | traversal-only | Kujo fd | 390.286 | 54.805 | 329.389 | 335.716 | 341.666 |
| generated-wide-16384 | traversal-only | Paired kujo find | 397.548 | 54.990 | 331.662 | 343.156 | 354.631 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 386.238 | 54.163 | 329.157 | 330.940 | 378.313 |
| generated-wide-16384 | traversal-only | Blood bfd | 387.449 | 55.675 | 329.227 | 331.825 | 348.116 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.604 | 0.708 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.729 | 0.646 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.741 | 0.643 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.672 | 0.661 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.796 | 0.703 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.176 | 0.148 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.180 | 0.154 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.157 | 0.132 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.376 | 0.291 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.231 | 0.142 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 1.686 | 0.646 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 1.506 | 0.609 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 1.821 | 0.755 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.645 | 0.624 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.437 | 0.662 | 2.111 |
| source | kujo | warm | 8 | 0 | 30 | 0.194 | 0.171 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.198 | 0.179 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.224 | 0.149 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.188 | 0.169 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.471 | 0.285 | 1.235 |
| wide | kujo | cold | 1 | 0 | 8210 | 408.925 | 80.862 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 406.254 | 82.543 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 429.813 | 90.394 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 391.914 | 74.562 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 420.774 | 86.401 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 39.372 | 19.458 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 42.785 | 21.214 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 33.973 | 16.615 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 41.159 | 20.453 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 39.372 | 19.403 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 432.677 | 91.069 | 1.983 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 435.253 | 92.069 | 1.856 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 432.151 | 92.512 | 2.541 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 481.003 | 92.189 | 3.760 |
| wide | bfd | cold | 8 | 7 | 8198 | 433.401 | 92.057 | 3.740 |
| wide | kujo | warm | 8 | 7 | 8210 | 148.585 | 74.577 | 1.780 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 148.100 | 75.450 | 1.986 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 146.708 | 72.932 | 1.821 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 148.027 | 74.978 | 1.771 |
| wide | bfd | warm | 8 | 7 | 8198 | 149.032 | 74.376 | 2.747 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.727 | 3.486 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.594 | 3.245 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.130 | 2.793 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.732 | 3.411 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.155 | 2.547 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.435 | 0.352 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.186 | 0.293 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.167 | 0.198 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.371 | 0.449 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.247 | 0.224 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 1.884 | 3.456 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 1.679 | 3.214 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 1.552 | 3.495 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.858 | 3.403 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.551 | 3.131 | 2.075 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.311 | 0.464 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.202 | 0.274 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.277 | 0.292 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.187 | 0.244 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.452 | 0.380 | 1.380 |
| generated-default | kujo | cold | 1 | 0 | 314 | 18.193 | 12.712 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 13.209 | 10.037 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 14.906 | 10.841 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 18.844 | 13.391 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 17.277 | 12.819 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.577 | 1.051 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.533 | 0.999 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.181 | 0.861 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.469 | 1.047 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 3.212 | 1.191 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.680 | 15.310 | 43.228 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 19.014 | 14.435 | 47.489 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 19.232 | 14.280 | 44.978 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 18.608 | 14.419 | 42.691 |
| generated-default | bfd | cold | 8 | 7 | 314 | 21.286 | 15.530 | 85.901 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.932 | 2.612 | 18.157 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.877 | 2.621 | 17.126 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.836 | 2.720 | 19.044 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.939 | 2.461 | 16.831 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.810 | 2.545 | 16.527 |
