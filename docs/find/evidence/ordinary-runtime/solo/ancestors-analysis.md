Of 39 previous losses, 25 now win. 14 still lose and 23 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.047639 | 0.028724 | 0.029807 | 0.947000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 1 | -0.055965 | 0.028801 | 0.030577 | 0.608000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | default | Kujo fd | 8 | -0.050925 | 0.022165 | 0.155672 | 4.861000 | 3 | -5 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -2.158893 | 0.047154 | -0.289624 | 1.934000 | -6 | 0 | -552 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.970443 | 0.167862 | -0.042985 | 5.000000 | -5 | 0 | -1032 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.047166 | -0.088892 | 0.095977 | 5.082000 | -11 | 0 | -1584 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | 0.332751 | 0.196405 | 0.148022 | 1.715000 | -1 | 0 | -256 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.560237 | 1.014647 | 0.046330 | 2.101000 | -43 | -4 | -832 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | -2.083793 | 0.226240 | -0.991525 | 2.094000 | -47 | -4 | -1128 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | -6.849929 | 0.100059 | -0.039300 | 1.654000 | -39 | -5 | -1064 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.665464 | 0.299740 | 0.044168 | 2.018000 | -38 | -7 | -1040 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.042680 | 0.124787 | 0.008100 | 5.048000 | -41 | -5 | -1872 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.844145 | 0.515612 | -0.304568 | 1.646000 | -29 | -6 | -544 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -3.905068 | 0.349247 | 0.200140 | 7.922000 | -7 | 0 | -560 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 8.963210 | 1.844722 | 1.602159 | 26.282000 | -6 | 0 | -1040 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -0.165587 | 2.590892 | 1.222236 | 25.984000 | -13 | 0 | -1592 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 0.182624 | -1.480202 | 0.155528 | 15.082000 | -9 | 0 | -824 |
| Synthetic cold | generated-30000 | first | kujo find | 1 | 0.660382 | -0.565614 | 0.026916 | 1.313000 | -7 | 0 | -1296 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 4.133977 | 0.687423 | -0.031657 | 13.276000 | 37 | -1 | 72 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.153959 | -0.200874 | -0.309277 | 13.287000 | 31 | 5 | -600 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | -0.230997 | 0.099578 | -0.351680 | 26.537000 | 54 | 16 | -160 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -4.965037 | 0.517777 | -0.094355 | 25.443000 | 75 | 6 | 96 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | -0.296514 | 0.273073 | -0.140153 | 25.189000 | 46 | -2 | -200 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | 2.301032 | -1.479817 | 0.741157 | 36.358000 | 56 | -5 | -160 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.987605 | 0.766044 | 0.358968 | 25.440000 | 54 | 6 | 616 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.778234 | -0.109539 | -0.553776 | 24.113000 | 39 | 3 | -312 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -26.363175 | 105.456180 | 120.494675 | 382.984000 | -106 | -46 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -26.626988 | 105.155596 | 121.008745 | 381.842000 | -104 | -50 | 0 |
| Production warm | kubernetes-v1.32.0 | startup | kujo find | 8 | -0.051386 | 0.013047 | 0.029735 | 0.595000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 4.029169 | 7.263011 | -4.105985 | 270.485000 | -8 | -1 | -760 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 42.964753 | -5.852252 | 2.733768 | 113.709000 | -4 | -1 | -1040 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 21.055358 | -7.575331 | -4.395771 | 113.687000 | -10 | -1 | -1592 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 8.407153 | 31.569511 | 7.856264 | 93.032000 | -2 | 0 | -264 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -12.164129 | 12.141968 | 11.916884 | 93.907000 | -9 | 0 | -824 |
| Production cold | linux-6.12 | default | kujo find | 8 | 8.059358 | -1.565538 | 0.612973 | 155.132000 | -39 | -9 | -512 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 0.044431 | -2.720697 | -0.299276 | 154.944000 | -52 | -13 | -1160 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 10.068080 | -1.243196 | -0.063926 | 143.494000 | -34 | -26 | -200 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 24.427729 | -1.798072 | -0.377888 | 166.856000 | -30 | -9 | -160 |
| Production cold | linux-6.12 | first | kujo find | 8 | 0.470780 | -0.480879 | 0.081138 | 1.388000 | -6 | 0 | -1296 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 42.657416 | 0.087023 | -1.817862 | 75.708000 | 8 | 0 | 1544 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 20.986840 | 0.317184 | -2.112211 | 75.908000 | 2 | 0 | 968 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 36.709600 | 12.036318 | 6.863812 | 65.492000 | -6 | 0 | -1040 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.945694 | 5.521581 | 0.995305 | 64.634000 | -12 | 0 | -1592 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -11.105617 | 8.881140 | 9.653687 | 63.810000 | -6 | 0 | -784 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -1.751869 | 2.468349 | -1.103296 | 63.338000 | -12 | 0 | -1336 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -17.713327 | 5.691285 | 6.458751 | 64.989000 | -7 | 0 | -1080 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 19.626811 | -4.525771 | -4.353976 | 62.659000 | -1 | 0 | -264 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 14.986473 | -3.574848 | -2.185374 | 62.941000 | -9 | 0 | -824 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -3.473331 | 2.140905 | 1.125393 | 129.941000 | -1 | 10 | 2024 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -2.886464 | 1.078144 | -0.019483 | 128.660000 | -13 | 4 | 1112 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 10.292367 | -1.535234 | -0.280857 | 111.002000 | -6 | -3 | -160 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 8.785143 | -2.362754 | -0.085225 | 108.516000 | -8 | -8 | -1096 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 8.131483 | -0.903628 | 0.250764 | 118.920000 | 3 | -10 | -160 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 11.883379 | -0.925628 | -0.088188 | 109.732000 | -5 | -7 | 616 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 2.619981 | -0.870993 | 0.074617 | 109.606000 | -3 | 2 | -312 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 0.479842 | -12.025623 | -0.690725 | 57.497000 | -12 | 0 | -1144 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 17.893835 | -1.396734 | -8.825199 | 59.080000 | -17 | 0 | -1424 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 6.627839 | -2.332463 | 18.090385 | 56.516000 | -12 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 16.393052 | 2.319111 | 12.346351 | 55.510000 | -5 | 0 | -784 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | 7.254729 | -8.498628 | 2.466408 | 55.405000 | -11 | 0 | -1336 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 12.575989 | 3.874236 | 10.460336 | 56.355000 | -9 | 0 | -824 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 3.359771 | -5.483927 | -0.218284 | 90.843000 | -13 | 2 | -824 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 10.406 | 1.934 | 8.414 | 8.484 | 8.684 |
| kujo-source | default | Kujo fd | 9.991 | 2.015 | 7.976 | 8.038 | 8.117 |
| kujo-source | default | Paired kujo find | 10.696 | 1.944 | 8.142 | 8.694 | 8.781 |
| kujo-source | default | Paired Kujo fd | 10.131 | 1.922 | 8.011 | 8.214 | 8.347 |
| kujo-source | default | Blood bfd | 10.359 | 2.119 | 8.207 | 8.246 | 8.279 |
| kujo-source | all | kujo find | 9.288 | 1.584 | 7.387 | 7.699 | 7.758 |
| kujo-source | all | Kujo fd | 8.254 | 1.477 | 6.777 | 6.799 | 6.950 |
| kujo-source | all | Paired kujo find | 9.117 | 1.565 | 7.551 | 7.555 | 8.214 |
| kujo-source | all | Paired Kujo fd | 8.380 | 1.394 | 6.852 | 6.974 | 7.750 |
| kujo-source | all | Blood bfd | 10.227 | 1.851 | 7.703 | 8.376 | 8.556 |
| kujo-source | extension | kujo find | 9.402 | 1.618 | 7.334 | 7.784 | 8.259 |
| kujo-source | extension | Kujo fd | 8.216 | 1.459 | 6.722 | 6.757 | 6.759 |
| kujo-source | extension | Paired kujo find | 8.927 | 1.521 | 7.278 | 7.421 | 7.980 |
| kujo-source | extension | Paired Kujo fd | 8.888 | 1.436 | 7.064 | 7.452 | 7.481 |
| kujo-source | extension | Blood bfd | 9.442 | 1.730 | 7.503 | 7.577 | 7.895 |
| kujo-source | regex | kujo find | 8.893 | 1.525 | 7.324 | 7.413 | 7.531 |
| kujo-source | regex | Kujo fd | 8.179 | 1.410 | 6.713 | 6.769 | 6.787 |
| kujo-source | regex | Paired kujo find | 8.716 | 1.514 | 7.202 | 7.207 | 7.258 |
| kujo-source | regex | Paired Kujo fd | 8.202 | 1.377 | 6.745 | 6.825 | 7.469 |
| kujo-source | regex | Blood bfd | 9.408 | 1.810 | 7.550 | 7.557 | 7.638 |
| kujo-source | metadata | kujo find | 9.674 | 1.973 | 7.395 | 7.694 | 7.723 |
| kujo-source | metadata | Kujo fd | 8.802 | 1.898 | 6.763 | 6.950 | 6.980 |
| kujo-source | metadata | Paired kujo find | 9.296 | 1.970 | 7.110 | 7.326 | 7.449 |
| kujo-source | metadata | Paired Kujo fd | 8.955 | 1.846 | 7.099 | 7.109 | 7.121 |
| kujo-source | metadata | Blood bfd | 9.800 | 2.122 | 7.611 | 7.620 | 7.678 |
| kujo-source | sorted | kujo find | 32.566 | 5.000 | 26.940 | 27.566 | 27.863 |
| kujo-source | sorted | Kujo fd | 32.309 | 5.082 | 27.073 | 27.436 | 27.559 |
| kujo-source | sorted | Paired kujo find | 32.609 | 4.979 | 26.188 | 27.630 | 28.359 |
| kujo-source | sorted | Paired Kujo fd | 32.213 | 4.864 | 27.152 | 27.395 | 28.056 |
| kujo-source | sorted | Blood bfd | 32.398 | 5.296 | 25.949 | 27.206 | 27.240 |
| kujo-source | traversal-only | kujo find | 9.749 | 1.715 | 7.791 | 8.015 | 8.634 |
| kujo-source | traversal-only | Kujo fd | 8.561 | 1.538 | 7.016 | 7.023 | 7.075 |
| kujo-source | traversal-only | Paired kujo find | 9.601 | 1.606 | 7.734 | 8.015 | 8.368 |
| kujo-source | traversal-only | Paired Kujo fd | 9.074 | 1.587 | 7.471 | 7.487 | 7.612 |
| kujo-source | traversal-only | Blood bfd | 9.552 | 1.931 | 7.442 | 7.651 | 7.813 |
| kujo-source | first | kujo find | 7.611 | 1.365 | 6.057 | 6.198 | 6.714 |
| kujo-source | first | Kujo fd | 6.720 | 1.245 | 5.475 | 5.476 | 5.523 |
| kujo-source | first | Paired kujo find | 7.410 | 1.398 | 5.921 | 6.026 | 6.195 |
| kujo-source | first | Paired Kujo fd | 6.960 | 1.256 | 5.613 | 5.660 | 5.776 |
| kujo-source | first | Blood bfd | 7.880 | 1.599 | 6.248 | 6.281 | 6.374 |
| kujo-source | startup | kujo find | 6.724 | 1.216 | 5.480 | 5.528 | 5.538 |
| kujo-source | startup | Kujo fd | 6.456 | 1.171 | 5.191 | 5.285 | 6.086 |
| kujo-source | startup | Paired kujo find | 6.886 | 1.216 | 4.752 | 5.560 | 5.688 |
| kujo-source | startup | Paired Kujo fd | 6.488 | 1.193 | 5.295 | 5.320 | 5.474 |
| kujo-source | startup | Blood bfd | 7.575 | 1.518 | 5.968 | 6.005 | 6.207 |
| generated-30000 | default | kujo find | 32.663 | 7.922 | 24.368 | 24.446 | 24.741 |
| generated-30000 | default | Kujo fd | 31.749 | 7.910 | 23.824 | 23.839 | 23.847 |
| generated-30000 | default | Paired kujo find | 32.463 | 8.383 | 23.786 | 24.234 | 24.299 |
| generated-30000 | default | Paired Kujo fd | 32.037 | 7.917 | 24.006 | 24.120 | 25.549 |
| generated-30000 | default | Blood bfd | 32.314 | 8.267 | 23.774 | 24.047 | 24.255 |
| generated-30000 | all | kujo find | 62.115 | 16.428 | 44.812 | 45.687 | 45.973 |
| generated-30000 | all | Kujo fd | 61.473 | 16.500 | 44.412 | 44.973 | 45.943 |
| generated-30000 | all | Paired kujo find | 61.740 | 16.403 | 44.747 | 45.337 | 46.683 |
| generated-30000 | all | Paired Kujo fd | 60.932 | 16.161 | 44.482 | 44.625 | 45.423 |
| generated-30000 | all | Blood bfd | 63.319 | 17.832 | 45.377 | 45.846 | 46.027 |
| generated-30000 | extension | kujo find | 62.284 | 16.040 | 46.206 | 46.348 | 46.554 |
| generated-30000 | extension | Kujo fd | 62.700 | 16.329 | 46.004 | 46.371 | 46.904 |
| generated-30000 | extension | Paired kujo find | 62.901 | 16.327 | 46.408 | 47.148 | 48.099 |
| generated-30000 | extension | Paired Kujo fd | 60.321 | 15.344 | 44.634 | 44.986 | 48.903 |
| generated-30000 | extension | Blood bfd | 65.435 | 17.229 | 46.462 | 48.089 | 53.330 |
| generated-30000 | regex | kujo find | 67.229 | 16.800 | 48.884 | 50.429 | 54.219 |
| generated-30000 | regex | Kujo fd | 64.663 | 16.310 | 47.722 | 48.073 | 49.637 |
| generated-30000 | regex | Paired kujo find | 66.115 | 16.174 | 49.711 | 49.775 | 67.228 |
| generated-30000 | regex | Paired Kujo fd | 66.103 | 16.017 | 48.609 | 50.086 | 51.030 |
| generated-30000 | regex | Blood bfd | 71.702 | 18.150 | 50.191 | 53.088 | 68.693 |
| generated-30000 | metadata | kujo find | 141.244 | 87.387 | 52.494 | 54.087 | 54.137 |
| generated-30000 | metadata | Kujo fd | 140.140 | 87.520 | 52.620 | 52.709 | 52.894 |
| generated-30000 | metadata | Paired kujo find | 140.121 | 86.585 | 52.583 | 53.376 | 53.536 |
| generated-30000 | metadata | Paired Kujo fd | 138.625 | 86.548 | 52.077 | 52.415 | 53.104 |
| generated-30000 | metadata | Blood bfd | 144.134 | 90.441 | 53.052 | 53.207 | 53.855 |
| generated-30000 | sorted | kujo find | 90.570 | 26.282 | 63.649 | 64.288 | 65.366 |
| generated-30000 | sorted | Kujo fd | 91.316 | 25.984 | 63.701 | 65.332 | 66.440 |
| generated-30000 | sorted | Paired kujo find | 88.968 | 25.639 | 60.876 | 63.379 | 64.453 |
| generated-30000 | sorted | Paired Kujo fd | 90.094 | 25.944 | 62.815 | 64.150 | 66.872 |
| generated-30000 | sorted | Blood bfd | 88.726 | 26.694 | 61.515 | 61.739 | 62.032 |
| generated-30000 | traversal-only | kujo find | 60.486 | 14.977 | 45.424 | 45.509 | 50.701 |
| generated-30000 | traversal-only | Kujo fd | 61.195 | 15.082 | 44.952 | 46.113 | 51.652 |
| generated-30000 | traversal-only | Paired kujo find | 61.174 | 15.033 | 45.534 | 46.141 | 50.011 |
| generated-30000 | traversal-only | Paired Kujo fd | 61.039 | 14.967 | 44.741 | 46.203 | 47.930 |
| generated-30000 | traversal-only | Blood bfd | 62.675 | 16.425 | 45.643 | 46.537 | 53.268 |
| generated-30000 | first | kujo find | 7.359 | 1.313 | 5.909 | 6.046 | 6.167 |
| generated-30000 | first | Kujo fd | 6.666 | 1.204 | 5.444 | 5.456 | 5.530 |
| generated-30000 | first | Paired kujo find | 7.332 | 1.285 | 6.036 | 6.038 | 6.156 |
| generated-30000 | first | Paired Kujo fd | 6.886 | 1.181 | 5.665 | 5.682 | 5.705 |
| generated-30000 | first | Blood bfd | 7.924 | 1.473 | 6.361 | 6.451 | 6.550 |
| generated-30000 | startup | kujo find | 6.716 | 1.159 | 5.487 | 5.504 | 5.739 |
| generated-30000 | startup | Kujo fd | 6.199 | 1.114 | 5.043 | 5.085 | 5.316 |
| generated-30000 | startup | Paired kujo find | 6.833 | 1.191 | 5.558 | 5.642 | 5.652 |
| generated-30000 | startup | Paired Kujo fd | 6.486 | 1.200 | 5.159 | 5.303 | 5.340 |
| generated-30000 | startup | Blood bfd | 7.675 | 1.394 | 6.153 | 6.281 | 6.283 |
| linux-6.12 | default | kujo find | 504.407 | 98.656 | 386.974 | 405.751 | 413.564 |
| linux-6.12 | default | Kujo fd | 504.563 | 97.606 | 398.926 | 409.085 | 420.196 |
| linux-6.12 | default | Paired kujo find | 494.450 | 93.589 | 397.785 | 400.861 | 409.119 |
| linux-6.12 | default | Paired Kujo fd | 508.610 | 97.520 | 403.091 | 410.338 | 413.076 |
| linux-6.12 | default | Blood bfd | 508.338 | 99.405 | 401.173 | 408.904 | 417.531 |
| linux-6.12 | all | kujo find | 487.965 | 87.853 | 398.348 | 399.618 | 404.892 |
| linux-6.12 | all | Kujo fd | 487.256 | 88.849 | 397.502 | 398.231 | 401.035 |
| linux-6.12 | all | Paired kujo find | 492.929 | 90.330 | 398.742 | 402.599 | 412.338 |
| linux-6.12 | all | Paired Kujo fd | 488.964 | 88.953 | 397.795 | 400.011 | 403.397 |
| linux-6.12 | all | Blood bfd | 494.424 | 93.374 | 398.608 | 402.074 | 410.435 |
| linux-6.12 | extension | kujo find | 485.132 | 86.257 | 398.737 | 398.875 | 401.775 |
| linux-6.12 | extension | Kujo fd | 486.404 | 87.116 | 397.065 | 400.089 | 432.998 |
| linux-6.12 | extension | Paired kujo find | 489.156 | 86.300 | 398.875 | 402.871 | 412.315 |
| linux-6.12 | extension | Paired Kujo fd | 494.973 | 89.493 | 397.264 | 405.480 | 442.427 |
| linux-6.12 | extension | Blood bfd | 488.452 | 89.009 | 398.737 | 399.443 | 406.625 |
| linux-6.12 | regex | kujo find | 497.139 | 89.324 | 401.190 | 407.815 | 414.177 |
| linux-6.12 | regex | Kujo fd | 495.700 | 89.744 | 400.892 | 405.956 | 411.397 |
| linux-6.12 | regex | Paired kujo find | 495.461 | 90.371 | 404.168 | 405.090 | 413.737 |
| linux-6.12 | regex | Paired Kujo fd | 496.953 | 89.773 | 399.076 | 406.489 | 415.881 |
| linux-6.12 | regex | Blood bfd | 497.919 | 93.917 | 398.547 | 404.156 | 405.456 |
| linux-6.12 | metadata | kujo find | 689.014 | 270.485 | 399.508 | 419.333 | 473.272 |
| linux-6.12 | metadata | Kujo fd | 672.430 | 270.216 | 399.609 | 402.697 | 432.576 |
| linux-6.12 | metadata | Paired kujo find | 693.120 | 269.837 | 398.092 | 422.779 | 429.548 |
| linux-6.12 | metadata | Paired Kujo fd | 676.208 | 269.568 | 400.282 | 406.605 | 425.428 |
| linux-6.12 | metadata | Blood bfd | 681.751 | 278.485 | 401.209 | 403.266 | 446.931 |
| linux-6.12 | sorted | kujo find | 532.161 | 113.709 | 408.157 | 418.919 | 448.084 |
| linux-6.12 | sorted | Kujo fd | 530.438 | 113.687 | 415.216 | 419.653 | 431.103 |
| linux-6.12 | sorted | Paired kujo find | 529.427 | 113.704 | 412.700 | 415.723 | 490.154 |
| linux-6.12 | sorted | Paired Kujo fd | 534.834 | 112.831 | 414.412 | 421.808 | 486.863 |
| linux-6.12 | sorted | Blood bfd | 538.013 | 119.173 | 415.368 | 417.747 | 455.459 |
| linux-6.12 | traversal-only | kujo find | 554.413 | 93.032 | 420.755 | 461.381 | 474.926 |
| linux-6.12 | traversal-only | Kujo fd | 534.985 | 93.907 | 408.520 | 441.078 | 469.940 |
| linux-6.12 | traversal-only | Paired kujo find | 546.556 | 92.017 | 413.168 | 451.759 | 459.295 |
| linux-6.12 | traversal-only | Paired Kujo fd | 523.068 | 93.500 | 399.798 | 429.568 | 471.525 |
| linux-6.12 | traversal-only | Blood bfd | 522.843 | 93.441 | 404.673 | 424.850 | 476.075 |
| linux-6.12 | first | kujo find | 7.603 | 1.358 | 5.851 | 6.197 | 6.420 |
| linux-6.12 | first | Kujo fd | 6.947 | 1.288 | 5.482 | 5.607 | 5.705 |
| linux-6.12 | first | Paired kujo find | 7.689 | 1.386 | 5.986 | 6.367 | 8.133 |
| linux-6.12 | first | Paired Kujo fd | 7.259 | 1.283 | 5.222 | 5.954 | 6.037 |
| linux-6.12 | first | Blood bfd | 8.344 | 1.595 | 6.633 | 6.700 | 6.759 |
| linux-6.12 | startup | kujo find | 6.792 | 1.241 | 5.228 | 5.567 | 5.734 |
| linux-6.12 | startup | Kujo fd | 6.604 | 1.191 | 5.311 | 5.420 | 6.400 |
| linux-6.12 | startup | Paired kujo find | 7.078 | 1.281 | 5.717 | 5.760 | 5.797 |
| linux-6.12 | startup | Paired Kujo fd | 6.733 | 1.214 | 5.255 | 5.502 | 5.770 |
| linux-6.12 | startup | Blood bfd | 7.836 | 1.464 | 6.187 | 6.373 | 7.203 |
| kubernetes-v1.32.0 | default | kujo find | 404.005 | 75.708 | 327.442 | 328.046 | 331.097 |
| kubernetes-v1.32.0 | default | Kujo fd | 404.236 | 75.908 | 326.284 | 328.526 | 341.652 |
| kubernetes-v1.32.0 | default | Paired kujo find | 405.823 | 76.142 | 324.979 | 329.681 | 334.023 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 406.348 | 76.900 | 328.838 | 330.249 | 337.512 |
| kubernetes-v1.32.0 | default | Blood bfd | 403.918 | 76.833 | 323.734 | 326.390 | 329.578 |
| kubernetes-v1.32.0 | all | kujo find | 389.925 | 65.492 | 319.295 | 324.433 | 329.237 |
| kubernetes-v1.32.0 | all | Kujo fd | 383.410 | 64.634 | 316.659 | 318.776 | 331.439 |
| kubernetes-v1.32.0 | all | Paired kujo find | 383.061 | 63.539 | 315.709 | 318.518 | 321.042 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 382.415 | 64.435 | 313.591 | 317.912 | 327.084 |
| kubernetes-v1.32.0 | all | Blood bfd | 377.888 | 64.037 | 312.452 | 314.024 | 331.890 |
| kubernetes-v1.32.0 | extension | kujo find | 390.222 | 63.810 | 313.994 | 325.381 | 332.595 |
| kubernetes-v1.32.0 | extension | Kujo fd | 383.809 | 63.338 | 312.727 | 320.199 | 323.322 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 380.568 | 62.510 | 314.238 | 318.058 | 320.899 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 384.912 | 64.484 | 319.059 | 321.011 | 322.573 |
| kubernetes-v1.32.0 | extension | Blood bfd | 381.341 | 63.726 | 313.359 | 317.615 | 327.621 |
| kubernetes-v1.32.0 | regex | kujo find | 388.916 | 64.989 | 314.470 | 323.927 | 376.447 |
| kubernetes-v1.32.0 | regex | Kujo fd | 379.747 | 61.924 | 313.386 | 317.823 | 411.830 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 382.458 | 63.543 | 316.742 | 318.915 | 323.950 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 388.758 | 64.687 | 318.228 | 323.215 | 331.121 |
| kubernetes-v1.32.0 | regex | Blood bfd | 383.225 | 65.645 | 314.527 | 316.932 | 331.161 |
| kubernetes-v1.32.0 | metadata | kujo find | 426.410 | 111.100 | 314.157 | 316.188 | 317.498 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 426.244 | 110.770 | 313.813 | 315.792 | 317.266 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 427.824 | 111.219 | 315.685 | 316.608 | 317.505 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 429.348 | 112.070 | 315.976 | 317.278 | 319.456 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 430.949 | 112.982 | 315.350 | 316.914 | 320.417 |
| kubernetes-v1.32.0 | sorted | kujo find | 399.098 | 74.012 | 323.402 | 323.950 | 328.539 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 397.325 | 73.807 | 322.228 | 323.876 | 327.384 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 398.309 | 73.731 | 323.600 | 325.349 | 336.870 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 401.488 | 73.651 | 322.629 | 326.774 | 330.293 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 400.238 | 75.848 | 322.502 | 323.964 | 332.626 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 380.628 | 62.659 | 314.615 | 317.969 | 321.190 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 381.579 | 62.941 | 314.545 | 318.508 | 319.880 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 384.982 | 64.747 | 314.534 | 321.630 | 323.170 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 383.764 | 63.736 | 313.667 | 319.923 | 321.005 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 385.154 | 65.483 | 312.825 | 319.671 | 321.187 |
| kubernetes-v1.32.0 | first | kujo find | 7.746 | 1.366 | 6.263 | 6.328 | 6.476 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.933 | 1.313 | 5.589 | 5.723 | 5.785 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.600 | 1.366 | 6.157 | 6.292 | 6.498 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.176 | 1.250 | 5.711 | 5.926 | 6.062 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.206 | 1.592 | 6.563 | 6.580 | 6.718 |
| kubernetes-v1.32.0 | startup | kujo find | 6.893 | 1.221 | 5.565 | 5.647 | 6.750 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.563 | 1.144 | 5.267 | 5.364 | 5.478 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.111 | 1.208 | 5.458 | 5.853 | 5.903 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.801 | 1.181 | 5.392 | 5.620 | 5.803 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.725 | 1.410 | 6.136 | 6.307 | 6.481 |
| generated-wide-16384 | default | kujo find | 392.188 | 57.497 | 23.723 | 335.079 | 339.310 |
| generated-wide-16384 | default | Kujo fd | 402.817 | 59.080 | 335.261 | 343.446 | 347.890 |
| generated-wide-16384 | default | Paired kujo find | 392.879 | 57.282 | 332.018 | 335.597 | 374.150 |
| generated-wide-16384 | default | Paired Kujo fd | 411.643 | 58.433 | 336.852 | 351.182 | 364.109 |
| generated-wide-16384 | default | Blood bfd | 404.214 | 61.839 | 334.548 | 342.375 | 373.728 |
| generated-wide-16384 | all | kujo find | 410.011 | 56.424 | 332.418 | 354.307 | 368.339 |
| generated-wide-16384 | all | Kujo fd | 408.678 | 56.516 | 332.880 | 352.373 | 356.519 |
| generated-wide-16384 | all | Paired kujo find | 409.781 | 57.031 | 331.977 | 353.026 | 361.915 |
| generated-wide-16384 | all | Paired Kujo fd | 390.588 | 56.092 | 332.311 | 334.496 | 356.845 |
| generated-wide-16384 | all | Blood bfd | 411.011 | 57.502 | 331.980 | 353.869 | 370.216 |
| generated-wide-16384 | extension | kujo find | 400.158 | 55.510 | 331.501 | 344.944 | 370.369 |
| generated-wide-16384 | extension | Kujo fd | 389.341 | 55.405 | 332.408 | 334.843 | 371.934 |
| generated-wide-16384 | extension | Paired kujo find | 387.812 | 54.876 | 332.510 | 332.936 | 336.000 |
| generated-wide-16384 | extension | Paired Kujo fd | 386.874 | 54.966 | 330.800 | 331.928 | 340.317 |
| generated-wide-16384 | extension | Blood bfd | 397.839 | 57.320 | 332.655 | 341.798 | 383.611 |
| generated-wide-16384 | traversal-only | kujo find | 393.394 | 56.081 | 333.906 | 337.738 | 339.729 |
| generated-wide-16384 | traversal-only | Kujo fd | 398.138 | 56.355 | 334.017 | 340.084 | 387.977 |
| generated-wide-16384 | traversal-only | Paired kujo find | 390.224 | 54.984 | 332.310 | 335.472 | 342.314 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 387.678 | 54.752 | 331.956 | 332.620 | 342.499 |
| generated-wide-16384 | traversal-only | Blood bfd | 394.264 | 57.829 | 334.153 | 336.608 | 341.133 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.315 | 0.249 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.690 | 0.562 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.912 | 0.531 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.919 | 0.599 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.297 | 0.334 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.153 | 0.115 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.182 | 0.188 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.285 | 0.227 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.177 | 0.146 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.278 | 0.196 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 1.843 | 0.614 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 1.838 | 0.581 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 1.806 | 0.626 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.873 | 0.597 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.646 | 0.781 | 2.721 |
| source | kujo | warm | 8 | 0 | 30 | 0.222 | 0.160 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.266 | 0.218 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.260 | 0.244 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.204 | 0.116 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.440 | 0.258 | 1.385 |
| wide | kujo | cold | 1 | 0 | 8210 | 392.066 | 70.016 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 453.391 | 99.411 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 396.754 | 71.330 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 426.413 | 85.307 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 410.664 | 78.523 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 41.075 | 20.532 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 38.487 | 19.170 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 42.701 | 21.508 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 36.392 | 17.900 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 34.493 | 17.002 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 433.660 | 86.676 | 2.787 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 432.312 | 87.030 | 2.741 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 438.567 | 88.940 | 2.614 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 432.923 | 86.825 | 4.483 |
| wide | bfd | cold | 8 | 7 | 8198 | 433.497 | 87.506 | 4.005 |
| wide | kujo | warm | 8 | 7 | 8210 | 147.355 | 75.158 | 1.746 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 144.234 | 71.488 | 4.263 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 148.950 | 74.328 | 1.552 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 148.174 | 73.859 | 1.835 |
| wide | bfd | warm | 8 | 7 | 8198 | 146.804 | 73.739 | 2.825 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.296 | 2.755 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.996 | 3.533 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.269 | 2.769 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.282 | 2.857 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.351 | 2.905 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.336 | 0.356 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.183 | 0.269 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.167 | 0.232 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.152 | 0.224 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.191 | 0.216 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 2.020 | 3.510 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 1.309 | 3.012 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 1.961 | 3.483 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.292 | 2.886 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.696 | 3.203 | 3.141 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.240 | 0.307 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.208 | 0.253 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.267 | 0.275 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.276 | 0.263 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.502 | 0.338 | 1.491 |
| generated-default | kujo | cold | 1 | 0 | 314 | 14.057 | 10.534 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 15.310 | 10.840 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 19.184 | 13.547 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 16.809 | 12.190 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 19.902 | 14.116 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.435 | 1.043 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.621 | 1.243 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.606 | 1.098 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.474 | 0.991 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 3.612 | 1.394 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.412 | 14.442 | 41.371 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 18.606 | 14.886 | 34.706 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 18.441 | 14.517 | 38.207 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 18.612 | 14.268 | 48.052 |
| generated-default | bfd | cold | 8 | 7 | 314 | 19.313 | 15.677 | 32.980 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.934 | 2.621 | 19.198 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.830 | 2.602 | 18.128 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.957 | 2.662 | 19.164 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.903 | 2.757 | 17.880 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.774 | 2.505 | 16.351 |
