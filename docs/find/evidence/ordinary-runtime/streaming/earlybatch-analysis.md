Of 17 previous losses, 10 now win. 7 still lose and 36 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.565731 | 0.013080 | -0.090277 | 2.821000 | 2 | 1 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | -0.089154 | 0.006204 | 0.117983 | 8.468000 | 11 | 0 | 0 |
| Synthetic warm | generated-30000 | default | Kujo fd | 8 | -0.071211 | 0.005378 | 0.065590 | 8.244000 | 17 | 1 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -1.479941 | 0.335769 | 0.440948 | 3.883000 | -7 | 0 | -968 |
| Synthetic cold | kujo-source | metadata | kujo find | 1 | -0.936401 | 0.516191 | 0.950048 | 4.062000 | -3 | 0 | -1120 |
| Synthetic cold | kujo-source | first | kujo find | 1 | -2.148311 | 0.487793 | 0.971605 | 2.420000 | -6 | 0 | -1392 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -1.142208 | 0.309689 | 0.000701 | 5.974000 | -14 | -1 | -984 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.422154 | 0.531059 | 0.960144 | 10.979000 | -9 | -2 | -1320 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.937102 | -0.229713 | -0.068223 | 10.532000 | -10 | 0 | -1808 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | -1.121940 | 0.148470 | 0.462851 | 5.119000 | 6 | 0 | -552 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -2.214407 | 1.603596 | 1.433489 | 35.257000 | -6 | 0 | -1144 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -7.069608 | 7.592871 | 10.211916 | 59.025000 | -6 | 0 | -1400 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -6.695560 | 4.425338 | 11.636473 | 57.753000 | -11 | 0 | -1864 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.852332 | -2.520725 | -3.483332 | 23.638000 | 16 | -6 | -1520 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -6.822662 | 0.821224 | 0.824489 | 49.926000 | 36 | -20 | -1072 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -3.947569 | 1.021256 | 0.627129 | 47.075000 | 68 | 4 | -560 |
| Production cold | linux-6.12 | all | kujo find | 1 | -29.339533 | 11.198787 | 39.250484 | 223.965000 | -7 | 0 | -1400 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 2.007461 | -10.015570 | 8.675601 | 208.717000 | -6 | 1 | -1144 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -10.245314 | 6.433622 | 31.052226 | 209.936000 | -8 | 0 | -1416 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | -15.613379 | 0.074080 | 25.171276 | 211.116000 | -13 | 0 | -1880 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 7.094313 | -47.755482 | -39.304623 | 763.698000 | -4 | 0 | -1120 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 1.484119 | -41.749291 | -8.039828 | 769.386000 | -9 | 0 | -1584 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -7.493812 | 23.161468 | 14.664570 | 218.427000 | -3 | 0 | -632 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -4.825457 | 0.029964 | -3.582676 | 329.106000 | -40 | -39 | -1816 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | 0.040266 | 5.548299 | -1.746437 | 281.342000 | -50 | -58 | -560 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -1.364707 | 9.239981 | 2.335583 | 282.313000 | -52 | -49 | -1040 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -8.420918 | 25.819619 | 11.715984 | 180.138000 | 7 | 0 | 1384 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -10.519406 | 23.062850 | 24.410141 | 187.966000 | 1 | 0 | 584 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 17.165414 | -22.508012 | -15.253949 | 157.843000 | -7 | 0 | -1400 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 19.117117 | -33.642665 | -13.240050 | 158.544000 | -11 | 1 | -1864 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -3.873437 | 2.192410 | -19.754388 | 156.163000 | -6 | 0 | -1144 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -9.394348 | 15.438533 | -14.990860 | 155.544000 | -10 | 0 | -1608 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -2.911961 | 26.499477 | 9.437572 | 156.573000 | -8 | -1 | -1416 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -17.429687 | 12.896170 | -18.707809 | 158.070000 | -13 | -1 | -1880 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 16.077044 | 38.044913 | 42.073042 | 320.467000 | -8 | 0 | -1584 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 35.558767 | -0.013721 | 3.652874 | 176.251000 | -5 | -1 | -1400 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 12.572759 | 13.146925 | 35.622762 | 179.126000 | -10 | -1 | -1864 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -36.154841 | 2.054884 | 31.318286 | 159.145000 | -6 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 4.697636 | 23.641401 | 22.686947 | 242.744000 | -14 | -1 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 2.481257 | 9.608741 | 7.880466 | 244.041000 | -25 | 2 | 560 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -1.450860 | 5.103510 | 7.913562 | 213.876000 | -17 | -9 | -1328 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -0.269441 | 0.955510 | 2.692086 | 208.699000 | -35 | 4 | -1072 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -3.771539 | 0.402015 | -1.041910 | 208.715000 | -46 | -6 | -1560 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -3.245153 | 7.011969 | 0.328308 | 208.768000 | -27 | -19 | -1344 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | -5.252487 | 5.954538 | -1.640703 | 209.459000 | -24 | -20 | -1832 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -2.358537 | 7.705450 | 9.241700 | 228.582000 | -29 | 1 | -1328 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | -1.029067 | 6.299685 | 3.361907 | 207.865000 | -24 | -16 | -560 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -1.638084 | 2.258620 | -1.376976 | 210.292000 | -19 | 8 | -1040 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.605703 | 12.342084 | 12.435605 | 139.363000 | -12 | -1 | -1864 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -13.277364 | 20.059559 | 22.401388 | 140.959000 | -6 | 0 | -1144 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -18.028526 | 4.308597 | -4.548747 | 136.118000 | -10 | 0 | -1608 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 4.405955 | -8.201557 | 0.922656 | 179.596000 | -31 | -7 | -1072 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 1.705404 | -10.276528 | -0.168559 | 180.144000 | -34 | 0 | -1560 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.656 | 3.883 | 7.587 | 7.745 | 7.861 |
| kujo-source | default | Kujo fd | 11.258 | 3.728 | 7.236 | 7.541 | 8.471 |
| kujo-source | default | Paired kujo find | 11.215 | 3.940 | 6.785 | 7.283 | 7.943 |
| kujo-source | default | Paired Kujo fd | 11.094 | 4.000 | 6.527 | 7.094 | 7.753 |
| kujo-source | default | Blood bfd | 11.320 | 4.158 | 7.118 | 7.196 | 7.881 |
| kujo-source | all | kujo find | 8.717 | 3.106 | 5.057 | 5.611 | 5.774 |
| kujo-source | all | Kujo fd | 7.334 | 2.857 | 4.046 | 4.477 | 4.574 |
| kujo-source | all | Paired kujo find | 8.579 | 3.112 | 5.150 | 5.467 | 5.693 |
| kujo-source | all | Paired Kujo fd | 7.774 | 2.907 | 4.332 | 4.867 | 5.342 |
| kujo-source | all | Blood bfd | 8.733 | 3.486 | 5.133 | 5.282 | 5.955 |
| kujo-source | extension | kujo find | 8.858 | 3.093 | 5.055 | 5.805 | 6.048 |
| kujo-source | extension | Kujo fd | 7.578 | 2.938 | 4.324 | 4.527 | 4.930 |
| kujo-source | extension | Paired kujo find | 8.615 | 3.138 | 5.222 | 5.391 | 6.206 |
| kujo-source | extension | Paired Kujo fd | 8.016 | 3.010 | 4.655 | 5.074 | 6.283 |
| kujo-source | extension | Blood bfd | 8.951 | 3.517 | 4.953 | 5.434 | 5.805 |
| kujo-source | regex | kujo find | 8.889 | 2.995 | 5.094 | 5.820 | 6.966 |
| kujo-source | regex | Kujo fd | 7.816 | 2.814 | 4.315 | 4.496 | 5.377 |
| kujo-source | regex | Paired kujo find | 8.047 | 3.050 | 4.623 | 5.176 | 6.122 |
| kujo-source | regex | Paired Kujo fd | 7.848 | 2.901 | 4.341 | 4.947 | 5.140 |
| kujo-source | regex | Blood bfd | 9.246 | 3.542 | 5.386 | 5.659 | 6.065 |
| kujo-source | metadata | kujo find | 10.477 | 4.062 | 5.406 | 6.356 | 6.681 |
| kujo-source | metadata | Kujo fd | 8.689 | 3.854 | 4.549 | 4.693 | 5.044 |
| kujo-source | metadata | Paired kujo find | 9.527 | 4.218 | 5.117 | 5.423 | 7.288 |
| kujo-source | metadata | Paired Kujo fd | 9.435 | 4.027 | 4.931 | 5.408 | 6.832 |
| kujo-source | metadata | Blood bfd | 9.961 | 4.506 | 5.300 | 5.533 | 5.772 |
| kujo-source | sorted | kujo find | 14.199 | 8.269 | 5.361 | 5.622 | 6.206 |
| kujo-source | sorted | Kujo fd | 13.657 | 8.252 | 5.297 | 5.405 | 6.380 |
| kujo-source | sorted | Paired kujo find | 14.021 | 8.449 | 5.134 | 5.417 | 5.879 |
| kujo-source | sorted | Paired Kujo fd | 14.286 | 8.474 | 5.276 | 5.666 | 6.538 |
| kujo-source | sorted | Blood bfd | 14.921 | 8.906 | 5.810 | 6.015 | 6.462 |
| kujo-source | traversal-only | kujo find | 8.692 | 3.102 | 5.590 | 5.592 | 5.829 |
| kujo-source | traversal-only | Kujo fd | 8.563 | 3.040 | 5.058 | 5.548 | 5.569 |
| kujo-source | traversal-only | Paired kujo find | 9.195 | 3.278 | 5.444 | 5.751 | 6.352 |
| kujo-source | traversal-only | Paired Kujo fd | 8.306 | 3.011 | 4.989 | 5.424 | 5.611 |
| kujo-source | traversal-only | Blood bfd | 9.010 | 3.531 | 5.405 | 5.468 | 8.296 |
| kujo-source | first | kujo find | 7.235 | 2.420 | 4.231 | 4.774 | 4.902 |
| kujo-source | first | Kujo fd | 5.329 | 2.164 | 2.882 | 3.051 | 3.633 |
| kujo-source | first | Paired kujo find | 6.263 | 2.442 | 3.616 | 3.734 | 3.856 |
| kujo-source | first | Paired Kujo fd | 6.100 | 2.337 | 3.668 | 3.766 | 4.288 |
| kujo-source | first | Blood bfd | 6.747 | 2.735 | 3.880 | 4.012 | 4.500 |
| kujo-source | startup | kujo find | 5.234 | 2.149 | 2.796 | 3.166 | 5.275 |
| kujo-source | startup | Kujo fd | 5.194 | 1.977 | 2.624 | 3.217 | 3.673 |
| kujo-source | startup | Paired kujo find | 5.244 | 2.160 | 2.847 | 3.076 | 3.084 |
| kujo-source | startup | Paired Kujo fd | 4.805 | 2.119 | 2.559 | 2.686 | 2.760 |
| kujo-source | startup | Blood bfd | 6.188 | 2.457 | 3.621 | 3.665 | 3.778 |
| generated-30000 | default | kujo find | 45.651 | 16.120 | 29.531 | 29.830 | 30.277 |
| generated-30000 | default | Kujo fd | 44.681 | 16.301 | 28.269 | 28.380 | 28.885 |
| generated-30000 | default | Paired kujo find | 45.518 | 16.263 | 29.180 | 29.503 | 30.357 |
| generated-30000 | default | Paired Kujo fd | 44.987 | 16.415 | 27.982 | 28.572 | 30.123 |
| generated-30000 | default | Blood bfd | 46.631 | 16.920 | 29.204 | 30.103 | 30.533 |
| generated-30000 | all | kujo find | 102.672 | 36.993 | 63.626 | 67.735 | 68.049 |
| generated-30000 | all | Kujo fd | 103.491 | 34.908 | 61.701 | 68.963 | 69.288 |
| generated-30000 | all | Paired kujo find | 104.274 | 37.287 | 62.492 | 66.987 | 69.598 |
| generated-30000 | all | Paired Kujo fd | 108.315 | 37.528 | 58.041 | 70.265 | 71.089 |
| generated-30000 | all | Blood bfd | 106.461 | 39.327 | 63.819 | 67.134 | 89.406 |
| generated-30000 | extension | kujo find | 100.278 | 35.257 | 59.468 | 65.186 | 75.566 |
| generated-30000 | extension | Kujo fd | 95.374 | 34.632 | 57.152 | 62.082 | 66.094 |
| generated-30000 | extension | Paired kujo find | 98.845 | 34.318 | 60.610 | 64.527 | 66.489 |
| generated-30000 | extension | Paired Kujo fd | 99.921 | 34.487 | 65.434 | 66.090 | 67.602 |
| generated-30000 | extension | Blood bfd | 98.675 | 35.793 | 61.124 | 63.991 | 64.908 |
| generated-30000 | regex | kujo find | 98.265 | 35.304 | 59.159 | 63.469 | 74.765 |
| generated-30000 | regex | Kujo fd | 102.374 | 34.087 | 66.183 | 68.575 | 69.351 |
| generated-30000 | regex | Paired kujo find | 98.552 | 35.420 | 62.412 | 64.764 | 65.282 |
| generated-30000 | regex | Paired Kujo fd | 99.888 | 33.767 | 63.426 | 65.724 | 67.753 |
| generated-30000 | regex | Blood bfd | 103.167 | 37.957 | 61.947 | 65.210 | 71.718 |
| generated-30000 | metadata | kujo find | 318.598 | 250.583 | 67.771 | 70.301 | 81.491 |
| generated-30000 | metadata | Kujo fd | 320.347 | 248.735 | 70.160 | 71.612 | 77.402 |
| generated-30000 | metadata | Paired kujo find | 324.568 | 250.190 | 72.582 | 74.526 | 74.948 |
| generated-30000 | metadata | Paired Kujo fd | 321.377 | 249.220 | 68.138 | 72.423 | 73.779 |
| generated-30000 | metadata | Blood bfd | 333.242 | 256.645 | 76.074 | 76.330 | 97.719 |
| generated-30000 | sorted | kujo find | 127.227 | 59.025 | 60.668 | 63.702 | 113.142 |
| generated-30000 | sorted | Kujo fd | 124.060 | 57.753 | 61.505 | 62.769 | 67.040 |
| generated-30000 | sorted | Paired kujo find | 117.015 | 52.123 | 55.260 | 63.992 | 64.892 |
| generated-30000 | sorted | Paired Kujo fd | 112.423 | 52.850 | 53.375 | 56.656 | 65.769 |
| generated-30000 | sorted | Blood bfd | 119.634 | 53.044 | 60.692 | 64.822 | 68.728 |
| generated-30000 | traversal-only | kujo find | 96.378 | 34.226 | 61.063 | 62.112 | 66.295 |
| generated-30000 | traversal-only | Kujo fd | 93.571 | 33.387 | 58.651 | 60.194 | 69.071 |
| generated-30000 | traversal-only | Paired kujo find | 96.551 | 34.907 | 58.344 | 60.485 | 64.138 |
| generated-30000 | traversal-only | Paired Kujo fd | 100.615 | 35.194 | 61.190 | 65.519 | 66.586 |
| generated-30000 | traversal-only | Blood bfd | 96.842 | 37.564 | 59.278 | 59.506 | 66.301 |
| generated-30000 | first | kujo find | 6.161 | 2.361 | 3.631 | 3.831 | 3.852 |
| generated-30000 | first | Kujo fd | 5.187 | 2.258 | 2.871 | 2.886 | 3.973 |
| generated-30000 | first | Paired kujo find | 6.047 | 2.562 | 3.462 | 3.485 | 3.609 |
| generated-30000 | first | Paired Kujo fd | 5.583 | 2.365 | 3.086 | 3.218 | 3.637 |
| generated-30000 | first | Blood bfd | 8.126 | 2.927 | 4.099 | 5.275 | 5.419 |
| generated-30000 | startup | kujo find | 5.484 | 2.535 | 2.880 | 2.949 | 3.080 |
| generated-30000 | startup | Kujo fd | 5.962 | 2.632 | 2.624 | 3.352 | 3.605 |
| generated-30000 | startup | Paired kujo find | 6.277 | 2.828 | 3.163 | 3.290 | 3.717 |
| generated-30000 | startup | Paired Kujo fd | 5.839 | 2.773 | 2.640 | 3.066 | 3.227 |
| generated-30000 | startup | Blood bfd | 8.593 | 3.391 | 3.865 | 3.944 | 5.202 |
| linux-6.12 | default | kujo find | 813.339 | 229.594 | 558.096 | 581.823 | 607.057 |
| linux-6.12 | default | Kujo fd | 802.001 | 221.882 | 561.518 | 580.500 | 619.521 |
| linux-6.12 | default | Paired kujo find | 816.526 | 221.774 | 569.484 | 592.901 | 616.553 |
| linux-6.12 | default | Paired Kujo fd | 797.899 | 219.305 | 572.790 | 579.928 | 684.194 |
| linux-6.12 | default | Blood bfd | 817.344 | 222.158 | 569.843 | 590.318 | 622.196 |
| linux-6.12 | all | kujo find | 854.941 | 223.965 | 596.705 | 630.976 | 847.574 |
| linux-6.12 | all | Kujo fd | 816.881 | 218.620 | 587.251 | 598.261 | 725.814 |
| linux-6.12 | all | Paired kujo find | 815.691 | 212.127 | 588.109 | 598.343 | 638.843 |
| linux-6.12 | all | Paired Kujo fd | 799.752 | 207.245 | 584.809 | 592.507 | 613.072 |
| linux-6.12 | all | Blood bfd | 843.742 | 229.729 | 599.045 | 612.505 | 640.271 |
| linux-6.12 | extension | kujo find | 906.521 | 208.717 | 612.942 | 694.525 | 742.703 |
| linux-6.12 | extension | Kujo fd | 907.606 | 211.329 | 635.806 | 696.277 | 733.783 |
| linux-6.12 | extension | Paired kujo find | 897.845 | 212.125 | 608.826 | 686.505 | 749.065 |
| linux-6.12 | extension | Paired Kujo fd | 905.489 | 219.149 | 656.882 | 685.011 | 738.310 |
| linux-6.12 | extension | Blood bfd | 916.536 | 222.048 | 593.187 | 697.237 | 811.019 |
| linux-6.12 | regex | kujo find | 862.667 | 209.936 | 606.535 | 652.731 | 671.359 |
| linux-6.12 | regex | Kujo fd | 856.307 | 211.116 | 613.916 | 641.552 | 657.641 |
| linux-6.12 | regex | Paired kujo find | 831.615 | 209.097 | 599.964 | 626.708 | 664.915 |
| linux-6.12 | regex | Paired Kujo fd | 831.136 | 206.251 | 606.190 | 626.700 | 632.784 |
| linux-6.12 | regex | Blood bfd | 856.233 | 220.862 | 570.902 | 626.764 | 652.213 |
| linux-6.12 | metadata | kujo find | 1398.331 | 763.698 | 608.121 | 641.779 | 668.597 |
| linux-6.12 | metadata | Kujo fd | 1404.337 | 769.386 | 596.744 | 649.334 | 694.796 |
| linux-6.12 | metadata | Paired kujo find | 1437.635 | 764.007 | 641.172 | 673.628 | 816.601 |
| linux-6.12 | metadata | Paired Kujo fd | 1412.377 | 767.375 | 595.859 | 643.796 | 672.181 |
| linux-6.12 | metadata | Blood bfd | 1446.086 | 783.406 | 609.297 | 667.256 | 687.537 |
| linux-6.12 | sorted | kujo find | 843.307 | 252.548 | 559.678 | 602.313 | 640.663 |
| linux-6.12 | sorted | Kujo fd | 849.271 | 247.838 | 581.781 | 607.485 | 647.308 |
| linux-6.12 | sorted | Paired kujo find | 850.723 | 249.146 | 579.212 | 601.577 | 641.663 |
| linux-6.12 | sorted | Paired Kujo fd | 876.942 | 253.129 | 593.496 | 621.143 | 640.080 |
| linux-6.12 | sorted | Blood bfd | 868.894 | 252.635 | 555.579 | 618.955 | 643.404 |
| linux-6.12 | traversal-only | kujo find | 830.085 | 218.427 | 572.886 | 609.933 | 657.760 |
| linux-6.12 | traversal-only | Kujo fd | 797.064 | 213.766 | 576.970 | 584.903 | 636.301 |
| linux-6.12 | traversal-only | Paired kujo find | 815.420 | 217.316 | 577.069 | 598.104 | 683.214 |
| linux-6.12 | traversal-only | Paired Kujo fd | 811.569 | 210.375 | 585.744 | 603.173 | 689.094 |
| linux-6.12 | traversal-only | Blood bfd | 806.924 | 225.232 | 578.638 | 592.022 | 613.570 |
| linux-6.12 | first | kujo find | 6.926 | 2.781 | 4.104 | 4.172 | 10.577 |
| linux-6.12 | first | Kujo fd | 6.705 | 2.642 | 3.272 | 4.063 | 5.294 |
| linux-6.12 | first | Paired kujo find | 6.663 | 2.839 | 3.564 | 3.819 | 4.303 |
| linux-6.12 | first | Paired Kujo fd | 6.166 | 2.619 | 3.119 | 3.543 | 4.489 |
| linux-6.12 | first | Blood bfd | 7.665 | 3.313 | 4.070 | 4.430 | 5.230 |
| linux-6.12 | startup | kujo find | 5.709 | 2.311 | 2.979 | 3.398 | 4.138 |
| linux-6.12 | startup | Kujo fd | 5.008 | 2.100 | 2.662 | 2.920 | 3.286 |
| linux-6.12 | startup | Paired kujo find | 5.321 | 2.213 | 2.894 | 3.080 | 3.684 |
| linux-6.12 | startup | Paired Kujo fd | 4.885 | 2.175 | 2.557 | 2.702 | 2.867 |
| linux-6.12 | startup | Blood bfd | 6.902 | 2.620 | 3.913 | 4.292 | 4.644 |
| kubernetes-v1.32.0 | default | kujo find | 758.565 | 180.138 | 559.926 | 578.427 | 605.351 |
| kubernetes-v1.32.0 | default | Kujo fd | 755.808 | 187.966 | 550.701 | 575.073 | 618.289 |
| kubernetes-v1.32.0 | default | Paired kujo find | 746.849 | 179.228 | 554.494 | 561.987 | 599.717 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 731.398 | 179.806 | 543.353 | 550.748 | 605.541 |
| kubernetes-v1.32.0 | default | Blood bfd | 732.745 | 180.227 | 546.115 | 547.238 | 556.938 |
| kubernetes-v1.32.0 | all | kujo find | 690.943 | 157.843 | 510.983 | 527.810 | 547.149 |
| kubernetes-v1.32.0 | all | Kujo fd | 679.808 | 158.544 | 515.662 | 523.249 | 537.133 |
| kubernetes-v1.32.0 | all | Paired kujo find | 706.197 | 162.509 | 501.211 | 545.398 | 575.822 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 693.048 | 162.674 | 519.616 | 530.374 | 584.251 |
| kubernetes-v1.32.0 | all | Blood bfd | 713.451 | 162.604 | 524.037 | 551.800 | 581.179 |
| kubernetes-v1.32.0 | extension | kujo find | 699.910 | 156.163 | 519.804 | 543.747 | 579.156 |
| kubernetes-v1.32.0 | extension | Kujo fd | 713.156 | 155.544 | 518.579 | 558.989 | 569.758 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 719.664 | 161.605 | 529.616 | 561.350 | 573.910 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 728.147 | 163.368 | 533.546 | 563.664 | 592.389 |
| kubernetes-v1.32.0 | extension | Blood bfd | 697.717 | 163.041 | 507.010 | 533.411 | 584.756 |
| kubernetes-v1.32.0 | regex | kujo find | 719.382 | 156.573 | 543.462 | 556.829 | 580.629 |
| kubernetes-v1.32.0 | regex | Kujo fd | 705.779 | 158.070 | 537.129 | 547.709 | 601.665 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 709.945 | 162.009 | 516.723 | 549.720 | 589.105 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 724.487 | 162.969 | 528.902 | 560.126 | 579.437 |
| kubernetes-v1.32.0 | regex | Blood bfd | 692.883 | 164.969 | 512.436 | 527.914 | 632.278 |
| kubernetes-v1.32.0 | metadata | kujo find | 879.523 | 316.916 | 552.583 | 565.108 | 576.295 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 933.130 | 320.467 | 545.849 | 612.663 | 636.434 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 923.436 | 325.768 | 567.149 | 597.668 | 626.567 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 891.057 | 314.082 | 557.485 | 579.097 | 606.363 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 895.086 | 328.991 | 548.752 | 561.662 | 647.717 |
| kubernetes-v1.32.0 | sorted | kujo find | 751.739 | 176.251 | 546.637 | 572.241 | 600.146 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 764.900 | 179.126 | 534.941 | 577.056 | 602.848 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 748.086 | 176.294 | 558.402 | 576.153 | 625.650 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 729.277 | 172.300 | 540.174 | 550.481 | 650.923 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 751.753 | 187.963 | 543.900 | 569.173 | 584.042 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 758.935 | 162.552 | 575.660 | 604.160 | 726.180 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 767.021 | 159.145 | 594.083 | 609.613 | 614.856 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 752.163 | 161.494 | 544.606 | 586.579 | 625.514 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 735.703 | 162.857 | 534.619 | 573.893 | 593.427 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 764.966 | 167.336 | 567.507 | 603.741 | 624.107 |
| kubernetes-v1.32.0 | first | kujo find | 6.965 | 2.586 | 4.075 | 4.379 | 5.494 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.065 | 2.437 | 3.179 | 3.539 | 4.101 |
| kubernetes-v1.32.0 | first | Paired kujo find | 6.925 | 2.629 | 3.724 | 4.296 | 5.790 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.373 | 2.473 | 3.493 | 3.706 | 3.939 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.144 | 3.013 | 4.483 | 5.158 | 5.462 |
| kubernetes-v1.32.0 | startup | kujo find | 5.566 | 2.421 | 3.071 | 3.072 | 3.938 |
| kubernetes-v1.32.0 | startup | Kujo fd | 5.426 | 2.312 | 2.730 | 3.122 | 4.103 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.875 | 2.469 | 2.935 | 3.173 | 4.071 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 5.216 | 2.416 | 2.698 | 2.898 | 2.932 |
| kubernetes-v1.32.0 | startup | Blood bfd | 6.940 | 2.895 | 3.854 | 4.150 | 5.135 |
| generated-wide-16384 | default | kujo find | 567.498 | 133.525 | 3.702 | 433.973 | 480.893 |
| generated-wide-16384 | default | Kujo fd | 562.002 | 136.228 | 404.785 | 426.388 | 490.821 |
| generated-wide-16384 | default | Paired kujo find | 549.008 | 137.959 | 399.828 | 410.968 | 439.158 |
| generated-wide-16384 | default | Paired Kujo fd | 559.417 | 138.592 | 396.443 | 421.710 | 479.521 |
| generated-wide-16384 | default | Blood bfd | 589.864 | 144.024 | 419.017 | 449.185 | 460.705 |
| generated-wide-16384 | all | kujo find | 561.737 | 139.543 | 410.890 | 420.964 | 431.280 |
| generated-wide-16384 | all | Kujo fd | 582.428 | 139.363 | 407.818 | 440.465 | 446.343 |
| generated-wide-16384 | all | Paired kujo find | 557.960 | 140.257 | 408.719 | 424.400 | 431.330 |
| generated-wide-16384 | all | Paired Kujo fd | 569.992 | 139.693 | 405.120 | 427.380 | 448.319 |
| generated-wide-16384 | all | Blood bfd | 570.086 | 143.507 | 397.373 | 428.591 | 498.381 |
| generated-wide-16384 | extension | kujo find | 588.374 | 140.959 | 439.593 | 447.213 | 459.670 |
| generated-wide-16384 | extension | Kujo fd | 572.623 | 136.118 | 422.204 | 439.144 | 448.640 |
| generated-wide-16384 | extension | Paired kujo find | 565.972 | 136.553 | 420.324 | 429.419 | 494.553 |
| generated-wide-16384 | extension | Paired Kujo fd | 577.172 | 141.686 | 433.590 | 439.281 | 446.219 |
| generated-wide-16384 | extension | Blood bfd | 568.314 | 141.089 | 397.792 | 429.130 | 457.470 |
| generated-wide-16384 | traversal-only | kujo find | 563.938 | 136.630 | 415.651 | 427.308 | 485.776 |
| generated-wide-16384 | traversal-only | Kujo fd | 563.605 | 136.375 | 421.387 | 427.046 | 452.593 |
| generated-wide-16384 | traversal-only | Paired kujo find | 567.442 | 134.051 | 425.553 | 433.942 | 440.417 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 553.806 | 133.020 | 418.466 | 420.786 | 441.363 |
| generated-wide-16384 | traversal-only | Blood bfd | 574.112 | 141.316 | 423.752 | 431.439 | 467.572 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.189 | 0.938 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.237 | 0.968 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.830 | 1.205 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.229 | 0.923 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.573 | 1.110 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.661 | 0.426 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.793 | 0.467 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.680 | 0.433 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.724 | 0.459 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.670 | 0.398 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.419 | 1.587 | 3.696 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 4.166 | 2.056 | 3.668 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.723 | 1.587 | 2.900 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.059 | 1.685 | 2.169 |
| source | bfd | cold | 8 | 7 | 30 | 3.281 | 2.119 | 7.409 |
| source | kujo | warm | 8 | 7 | 30 | 1.612 | 0.830 | 3.689 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.560 | 0.835 | 4.366 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.347 | 0.798 | 4.654 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.597 | 0.777 | 3.951 |
| source | bfd | warm | 8 | 7 | 30 | 1.255 | 0.743 | 4.907 |
| wide | kujo | cold | 1 | 0 | 8210 | 708.170 | 141.503 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 705.082 | 139.238 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 754.637 | 147.723 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 714.320 | 140.377 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 724.305 | 143.376 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 181.363 | 90.795 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 181.763 | 90.084 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 180.715 | 89.535 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 187.017 | 92.446 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 188.332 | 93.740 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 993.197 | 286.546 | 5.176 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 966.944 | 283.588 | 5.605 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 954.048 | 265.361 | 6.323 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 996.345 | 263.151 | 5.101 |
| wide | bfd | cold | 8 | 7 | 8198 | 997.223 | 289.696 | 11.093 |
| wide | kujo | warm | 8 | 7 | 8210 | 505.955 | 250.822 | 4.855 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 514.036 | 254.250 | 4.532 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 504.130 | 250.046 | 4.956 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 505.719 | 251.520 | 5.717 |
| wide | bfd | warm | 8 | 7 | 8198 | 492.906 | 245.725 | 8.427 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.540 | 2.640 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.239 | 2.651 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.849 | 2.563 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.328 | 2.778 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.355 | 2.589 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.664 | 0.797 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.690 | 0.754 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.688 | 0.756 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.794 | 0.866 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.706 | 0.704 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.254 | 3.388 | 2.667 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.260 | 3.133 | 2.365 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.313 | 3.687 | 2.645 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.485 | 3.268 | 3.586 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.072 | 3.423 | 6.730 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.480 | 1.319 | 3.861 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.497 | 1.156 | 4.776 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.673 | 1.234 | 3.650 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.701 | 1.201 | 4.079 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.276 | 1.107 | 5.172 |
| generated-default | kujo | cold | 1 | 0 | 314 | 32.725 | 19.451 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 29.835 | 20.261 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 30.357 | 19.582 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 31.664 | 21.024 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 28.090 | 19.145 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.368 | 3.883 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 9.408 | 4.490 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 9.293 | 4.475 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 8.402 | 3.849 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.332 | 3.691 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 38.185 | 26.508 | 117.749 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 40.954 | 26.822 | 133.722 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 37.440 | 26.443 | 110.919 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 41.840 | 28.086 | 109.326 |
| generated-default | bfd | cold | 8 | 7 | 314 | 42.122 | 31.487 | 100.854 |
| generated-default | kujo | warm | 8 | 7 | 314 | 17.686 | 8.129 | 86.965 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 16.522 | 7.742 | 75.350 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 17.447 | 7.835 | 74.979 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 17.241 | 7.998 | 80.544 |
| generated-default | bfd | warm | 8 | 7 | 314 | 17.077 | 7.610 | 76.654 |
