Of 24 previous losses, 20 now win. 4 still lose and 14 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.038998 | -0.015825 | 0.918000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.130289 | -0.027815 | 0.677000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | first | kujo find | 8 | -0.078591 | 0.009566 | 0.044595 | 0.620000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | -0.007246 | 0.021611 | 0.025156 | 0.587000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -1.165310 | 0.194793 | -0.113123 | 2.257000 | -5 | 0 | -960 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | -0.272494 | -0.068978 | 5.044000 | -7 | 0 | -1488 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -0.098768 | 0.275058 | 4.923000 | -14 | 0 | -1848 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | -0.111991 | -0.395398 | 3.386000 | -15 | -1 | -984 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | 0.019780 | 0.615536 | 6.271000 | -4 | 0 | -1352 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -0.970176 | 0.321938 | -0.751269 | 8.092000 | -7 | 0 | -976 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -1.774392 | 4.571092 | 5.853088 | 16.586000 | -7 | 0 | -1488 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -0.240634 | 0.643100 | 0.564654 | 15.714000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -14.820461 | 0.333772 | 0.758904 | 25.357000 | -9 | 0 | -1488 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | 0.132055 | -0.636147 | 25.191000 | -15 | 0 | -1848 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -1.008695 | 3.899035 | 14.530000 | -15 | 0 | -1864 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | -1.026532 | 0.055835 | 26.167000 | 22 | -2 | -1360 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | -0.618705 | -1.232180 | 24.354000 | 23 | 0 | -1360 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | 94.621298 | 119.540168 | 382.235000 | -124 | -131 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | 87.819522 | 114.994828 | 388.468000 | -135 | -109 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.050413 | -0.004424 | 0.600000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 1 | -1.701734 | 4.749578 | 6.265989 | 21.883000 | 10 | 1 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | -5.162875 | -3.653735 | 91.518000 | -8 | 0 | -1488 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -9.959715 | -3.532638 | 89.579000 | -15 | 0 | -1864 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -31.404893 | 1.557159 | -9.820151 | 266.399000 | -9 | -1 | -1208 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -37.202758 | 1.543646 | 3.245280 | 269.127000 | -16 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | -15.309516 | -20.786691 | 64.414000 | -8 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | -5.467428 | 6.855509 | 65.264000 | -15 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -14.089490 | 12.138584 | 17.428282 | 65.747000 | -6 | 0 | -1464 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -106.786839 | 0.219177 | -0.178898 | 106.074000 | -4 | 0 | -1208 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -81.020736 | 6.757428 | 6.920165 | 107.233000 | -11 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | -2.524891 | 3.567575 | 72.380000 | -7 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | -8.907752 | -2.034102 | 71.590000 | -14 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -27.590557 | 16.620019 | 15.166722 | 63.380000 | -7 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | -1.128961 | -0.352200 | 120.391000 | -21 | 4 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -1.432464 | -0.162105 | 119.211000 | -25 | -1 | 568 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -3.367439 | -0.566909 | 105.146000 | -42 | -9 | -1816 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -1.715999 | -0.725035 | 114.478000 | -40 | -15 | -1800 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -7.959893 | -1.245505 | 52.134000 | -19 | 0 | -2048 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 10.443 | 2.257 | 7.964 | 8.139 | 8.432 |
| kujo-source | default | Kujo fd | 9.640 | 2.005 | 7.604 | 7.706 | 7.907 |
| kujo-source | default | Paired kujo find | 10.556 | 2.202 | 8.065 | 8.254 | 11.205 |
| kujo-source | default | Paired Kujo fd | 10.027 | 2.109 | 7.698 | 7.889 | 10.606 |
| kujo-source | default | Blood bfd | 10.248 | 2.270 | 7.813 | 7.869 | 8.195 |
| kujo-source | all | kujo find | 8.794 | 1.581 | 7.123 | 7.224 | 7.230 |
| kujo-source | all | Kujo fd | 8.302 | 1.528 | 6.697 | 6.785 | 6.797 |
| kujo-source | all | Paired kujo find | 8.984 | 1.671 | 7.313 | 7.327 | 7.401 |
| kujo-source | all | Paired Kujo fd | 8.684 | 1.577 | 6.882 | 7.102 | 7.383 |
| kujo-source | all | Blood bfd | 10.049 | 1.925 | 8.045 | 8.124 | 8.726 |
| kujo-source | extension | kujo find | 8.781 | 1.703 | 7.049 | 7.050 | 7.095 |
| kujo-source | extension | Kujo fd | 8.252 | 1.526 | 6.591 | 6.726 | 6.898 |
| kujo-source | extension | Paired kujo find | 9.355 | 1.680 | 6.358 | 7.675 | 8.014 |
| kujo-source | extension | Paired Kujo fd | 8.619 | 1.594 | 7.014 | 7.149 | 7.598 |
| kujo-source | extension | Blood bfd | 9.726 | 1.856 | 7.790 | 7.796 | 8.082 |
| kujo-source | regex | kujo find | 8.708 | 1.598 | 7.092 | 7.102 | 7.163 |
| kujo-source | regex | Kujo fd | 8.201 | 1.508 | 6.605 | 6.693 | 6.777 |
| kujo-source | regex | Paired kujo find | 9.054 | 1.708 | 7.301 | 7.332 | 7.669 |
| kujo-source | regex | Paired Kujo fd | 8.640 | 1.571 | 6.980 | 7.069 | 7.364 |
| kujo-source | regex | Blood bfd | 9.656 | 1.927 | 7.681 | 7.729 | 8.016 |
| kujo-source | metadata | kujo find | 9.623 | 2.009 | 7.445 | 7.621 | 7.639 |
| kujo-source | metadata | Kujo fd | 8.751 | 1.888 | 6.737 | 6.842 | 7.147 |
| kujo-source | metadata | Paired kujo find | 9.683 | 2.178 | 7.328 | 7.497 | 7.562 |
| kujo-source | metadata | Paired Kujo fd | 9.262 | 1.973 | 7.056 | 7.289 | 7.417 |
| kujo-source | metadata | Blood bfd | 10.417 | 2.151 | 8.017 | 8.266 | 10.867 |
| kujo-source | sorted | kujo find | 32.465 | 5.044 | 26.581 | 27.673 | 27.941 |
| kujo-source | sorted | Kujo fd | 32.639 | 4.923 | 27.710 | 27.713 | 28.058 |
| kujo-source | sorted | Paired kujo find | 32.534 | 5.097 | 27.053 | 27.576 | 27.895 |
| kujo-source | sorted | Paired Kujo fd | 32.364 | 5.021 | 26.631 | 27.290 | 27.744 |
| kujo-source | sorted | Blood bfd | 32.738 | 5.425 | 26.100 | 27.172 | 27.456 |
| kujo-source | traversal-only | kujo find | 8.712 | 1.603 | 6.915 | 7.109 | 7.436 |
| kujo-source | traversal-only | Kujo fd | 8.389 | 1.411 | 6.870 | 6.991 | 7.020 |
| kujo-source | traversal-only | Paired kujo find | 8.839 | 1.627 | 7.203 | 7.212 | 7.304 |
| kujo-source | traversal-only | Paired Kujo fd | 8.525 | 1.578 | 6.859 | 6.927 | 7.032 |
| kujo-source | traversal-only | Blood bfd | 10.074 | 2.002 | 8.040 | 8.076 | 8.109 |
| kujo-source | first | kujo find | 7.224 | 1.327 | 5.897 | 5.920 | 5.934 |
| kujo-source | first | Kujo fd | 6.901 | 1.295 | 5.502 | 5.606 | 6.429 |
| kujo-source | first | Paired kujo find | 7.504 | 1.369 | 6.030 | 6.103 | 6.693 |
| kujo-source | first | Paired Kujo fd | 7.217 | 1.342 | 5.812 | 5.875 | 7.101 |
| kujo-source | first | Blood bfd | 8.337 | 1.594 | 6.501 | 6.624 | 7.333 |
| kujo-source | startup | kujo find | 6.560 | 1.174 | 5.229 | 5.386 | 5.417 |
| kujo-source | startup | Kujo fd | 6.226 | 1.144 | 4.922 | 5.082 | 5.094 |
| kujo-source | startup | Paired kujo find | 6.754 | 1.229 | 5.477 | 5.505 | 5.527 |
| kujo-source | startup | Paired Kujo fd | 6.603 | 1.243 | 5.265 | 5.344 | 5.413 |
| kujo-source | startup | Blood bfd | 7.807 | 1.586 | 6.218 | 6.292 | 6.491 |
| generated-30000 | default | kujo find | 35.469 | 8.092 | 25.287 | 27.033 | 28.579 |
| generated-30000 | default | Kujo fd | 33.814 | 7.803 | 25.792 | 26.042 | 27.613 |
| generated-30000 | default | Paired kujo find | 36.220 | 8.022 | 27.223 | 28.198 | 28.785 |
| generated-30000 | default | Paired Kujo fd | 33.237 | 7.689 | 25.142 | 25.747 | 26.559 |
| generated-30000 | default | Blood bfd | 35.147 | 8.277 | 26.624 | 26.870 | 27.036 |
| generated-30000 | all | kujo find | 71.707 | 16.586 | 49.549 | 55.077 | 55.217 |
| generated-30000 | all | Kujo fd | 67.779 | 15.714 | 51.520 | 52.065 | 53.016 |
| generated-30000 | all | Paired kujo find | 65.854 | 15.584 | 48.383 | 50.353 | 51.979 |
| generated-30000 | all | Paired Kujo fd | 67.214 | 15.910 | 51.056 | 51.454 | 51.638 |
| generated-30000 | all | Blood bfd | 67.136 | 17.513 | 49.567 | 49.580 | 53.594 |
| generated-30000 | extension | kujo find | 66.961 | 15.531 | 50.417 | 51.290 | 52.483 |
| generated-30000 | extension | Kujo fd | 66.843 | 15.635 | 49.985 | 51.423 | 56.747 |
| generated-30000 | extension | Paired kujo find | 66.535 | 15.956 | 50.046 | 51.069 | 53.369 |
| generated-30000 | extension | Paired Kujo fd | 70.532 | 15.496 | 49.449 | 55.101 | 55.397 |
| generated-30000 | extension | Blood bfd | 68.707 | 16.153 | 51.362 | 52.554 | 55.854 |
| generated-30000 | regex | kujo find | 68.946 | 16.148 | 49.849 | 52.653 | 53.222 |
| generated-30000 | regex | Kujo fd | 66.501 | 15.797 | 49.872 | 50.704 | 52.170 |
| generated-30000 | regex | Paired kujo find | 67.033 | 16.124 | 50.715 | 50.813 | 51.470 |
| generated-30000 | regex | Paired Kujo fd | 67.041 | 15.907 | 49.151 | 51.134 | 53.979 |
| generated-30000 | regex | Blood bfd | 69.970 | 17.142 | 50.091 | 52.099 | 56.519 |
| generated-30000 | metadata | kujo find | 144.415 | 85.078 | 55.980 | 59.337 | 62.570 |
| generated-30000 | metadata | Kujo fd | 141.325 | 85.380 | 55.284 | 55.575 | 55.945 |
| generated-30000 | metadata | Paired kujo find | 142.407 | 85.264 | 56.117 | 57.143 | 58.812 |
| generated-30000 | metadata | Paired Kujo fd | 144.329 | 85.505 | 57.698 | 59.553 | 59.726 |
| generated-30000 | metadata | Blood bfd | 145.972 | 87.744 | 56.746 | 57.555 | 58.718 |
| generated-30000 | sorted | kujo find | 93.769 | 25.357 | 65.079 | 68.023 | 72.586 |
| generated-30000 | sorted | Kujo fd | 93.567 | 25.191 | 67.203 | 68.161 | 68.726 |
| generated-30000 | sorted | Paired kujo find | 93.010 | 25.594 | 66.535 | 67.416 | 73.159 |
| generated-30000 | sorted | Paired Kujo fd | 94.204 | 25.838 | 65.959 | 68.366 | 70.156 |
| generated-30000 | sorted | Blood bfd | 93.435 | 26.623 | 66.086 | 66.812 | 71.398 |
| generated-30000 | traversal-only | kujo find | 68.130 | 15.490 | 51.179 | 51.885 | 53.997 |
| generated-30000 | traversal-only | Kujo fd | 69.385 | 14.530 | 53.065 | 54.339 | 55.160 |
| generated-30000 | traversal-only | Paired kujo find | 68.148 | 14.877 | 50.980 | 52.478 | 53.271 |
| generated-30000 | traversal-only | Paired Kujo fd | 65.486 | 15.293 | 49.757 | 49.940 | 52.269 |
| generated-30000 | traversal-only | Blood bfd | 70.394 | 16.471 | 53.179 | 54.040 | 54.538 |
| generated-30000 | first | kujo find | 7.552 | 1.316 | 5.938 | 6.236 | 6.341 |
| generated-30000 | first | Kujo fd | 6.999 | 1.244 | 5.585 | 5.707 | 5.884 |
| generated-30000 | first | Paired kujo find | 7.715 | 1.437 | 6.249 | 6.252 | 6.375 |
| generated-30000 | first | Paired Kujo fd | 7.354 | 1.259 | 5.914 | 6.077 | 6.237 |
| generated-30000 | first | Blood bfd | 8.900 | 1.586 | 7.154 | 7.363 | 7.500 |
| generated-30000 | startup | kujo find | 6.786 | 1.190 | 5.572 | 5.589 | 5.948 |
| generated-30000 | startup | Kujo fd | 6.319 | 1.152 | 5.113 | 5.183 | 5.281 |
| generated-30000 | startup | Paired kujo find | 7.001 | 1.204 | 5.655 | 5.797 | 6.151 |
| generated-30000 | startup | Paired Kujo fd | 6.680 | 1.169 | 5.444 | 5.538 | 5.561 |
| generated-30000 | startup | Blood bfd | 8.388 | 1.438 | 6.717 | 6.945 | 7.421 |
| linux-6.12 | default | kujo find | 495.732 | 99.782 | 376.369 | 396.386 | 399.954 |
| linux-6.12 | default | Kujo fd | 489.227 | 96.489 | 387.472 | 392.738 | 402.040 |
| linux-6.12 | default | Paired kujo find | 499.369 | 99.659 | 386.376 | 399.710 | 484.211 |
| linux-6.12 | default | Paired Kujo fd | 497.920 | 98.917 | 389.720 | 399.003 | 409.213 |
| linux-6.12 | default | Blood bfd | 496.647 | 100.354 | 393.489 | 396.658 | 408.944 |
| linux-6.12 | all | kujo find | 481.673 | 91.518 | 384.878 | 390.155 | 393.328 |
| linux-6.12 | all | Kujo fd | 483.453 | 88.694 | 385.052 | 392.450 | 394.759 |
| linux-6.12 | all | Paired kujo find | 485.327 | 90.030 | 385.308 | 395.297 | 459.273 |
| linux-6.12 | all | Paired Kujo fd | 480.365 | 90.865 | 384.720 | 389.500 | 443.435 |
| linux-6.12 | all | Blood bfd | 486.836 | 94.374 | 382.803 | 391.063 | 406.055 |
| linux-6.12 | extension | kujo find | 491.156 | 86.147 | 391.280 | 405.296 | 420.648 |
| linux-6.12 | extension | Kujo fd | 482.375 | 89.574 | 392.427 | 392.801 | 422.174 |
| linux-6.12 | extension | Paired kujo find | 483.096 | 86.765 | 387.476 | 395.117 | 401.033 |
| linux-6.12 | extension | Paired Kujo fd | 471.708 | 84.121 | 385.014 | 386.483 | 404.480 |
| linux-6.12 | extension | Blood bfd | 492.397 | 90.603 | 388.800 | 399.126 | 408.512 |
| linux-6.12 | regex | kujo find | 486.937 | 87.512 | 393.274 | 402.904 | 415.466 |
| linux-6.12 | regex | Kujo fd | 488.068 | 89.579 | 391.431 | 399.715 | 418.754 |
| linux-6.12 | regex | Paired kujo find | 496.808 | 87.568 | 392.727 | 408.188 | 451.740 |
| linux-6.12 | regex | Paired Kujo fd | 491.601 | 85.589 | 389.591 | 406.012 | 497.451 |
| linux-6.12 | regex | Blood bfd | 498.028 | 94.307 | 386.645 | 404.541 | 423.561 |
| linux-6.12 | metadata | kujo find | 663.266 | 266.399 | 384.771 | 396.216 | 415.677 |
| linux-6.12 | metadata | Kujo fd | 663.252 | 269.127 | 385.485 | 394.125 | 413.155 |
| linux-6.12 | metadata | Paired kujo find | 673.086 | 264.345 | 385.620 | 404.893 | 448.445 |
| linux-6.12 | metadata | Paired Kujo fd | 660.007 | 262.187 | 390.085 | 395.427 | 418.896 |
| linux-6.12 | metadata | Blood bfd | 661.709 | 275.974 | 385.284 | 385.494 | 424.061 |
| linux-6.12 | sorted | kujo find | 515.135 | 110.847 | 394.636 | 403.749 | 407.195 |
| linux-6.12 | sorted | Kujo fd | 505.037 | 107.940 | 393.850 | 398.022 | 406.468 |
| linux-6.12 | sorted | Paired kujo find | 505.003 | 108.130 | 396.748 | 398.594 | 406.041 |
| linux-6.12 | sorted | Paired Kujo fd | 510.337 | 108.609 | 399.405 | 401.238 | 425.395 |
| linux-6.12 | sorted | Blood bfd | 515.409 | 113.626 | 394.196 | 401.429 | 407.036 |
| linux-6.12 | traversal-only | kujo find | 475.815 | 84.760 | 385.129 | 389.202 | 423.269 |
| linux-6.12 | traversal-only | Kujo fd | 474.416 | 86.017 | 383.903 | 388.871 | 396.123 |
| linux-6.12 | traversal-only | Paired kujo find | 484.111 | 87.122 | 385.319 | 395.308 | 403.212 |
| linux-6.12 | traversal-only | Paired Kujo fd | 472.540 | 85.433 | 386.515 | 387.601 | 396.391 |
| linux-6.12 | traversal-only | Blood bfd | 481.827 | 90.734 | 384.088 | 391.093 | 393.692 |
| linux-6.12 | first | kujo find | 7.188 | 1.288 | 5.773 | 5.911 | 7.053 |
| linux-6.12 | first | Kujo fd | 6.666 | 1.212 | 5.207 | 5.484 | 5.634 |
| linux-6.12 | first | Paired kujo find | 7.544 | 1.394 | 6.002 | 6.179 | 6.300 |
| linux-6.12 | first | Paired Kujo fd | 7.053 | 1.292 | 5.734 | 5.804 | 5.902 |
| linux-6.12 | first | Blood bfd | 8.360 | 1.486 | 6.506 | 6.828 | 6.874 |
| linux-6.12 | startup | kujo find | 6.344 | 1.082 | 5.228 | 5.247 | 5.371 |
| linux-6.12 | startup | Kujo fd | 6.069 | 1.086 | 4.853 | 4.967 | 5.026 |
| linux-6.12 | startup | Paired kujo find | 6.640 | 1.111 | 5.407 | 5.537 | 5.598 |
| linux-6.12 | startup | Paired Kujo fd | 6.519 | 1.106 | 5.334 | 5.405 | 5.413 |
| linux-6.12 | startup | Blood bfd | 7.568 | 1.383 | 6.076 | 6.249 | 6.626 |
| kubernetes-v1.32.0 | default | kujo find | 413.429 | 73.396 | 338.761 | 340.330 | 354.533 |
| kubernetes-v1.32.0 | default | Kujo fd | 415.428 | 74.008 | 339.627 | 341.420 | 343.080 |
| kubernetes-v1.32.0 | default | Paired kujo find | 416.256 | 73.604 | 336.998 | 341.258 | 357.132 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 412.292 | 73.000 | 335.384 | 339.292 | 341.926 |
| kubernetes-v1.32.0 | default | Blood bfd | 418.941 | 76.229 | 337.508 | 342.605 | 350.583 |
| kubernetes-v1.32.0 | all | kujo find | 409.315 | 64.414 | 332.534 | 345.301 | 352.666 |
| kubernetes-v1.32.0 | all | Kujo fd | 419.157 | 65.264 | 333.631 | 353.153 | 379.326 |
| kubernetes-v1.32.0 | all | Paired kujo find | 430.102 | 66.575 | 329.459 | 364.280 | 373.210 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 412.302 | 65.304 | 332.468 | 348.238 | 395.596 |
| kubernetes-v1.32.0 | all | Blood bfd | 424.625 | 68.219 | 343.926 | 355.930 | 383.739 |
| kubernetes-v1.32.0 | extension | kujo find | 423.998 | 66.000 | 344.455 | 357.998 | 401.841 |
| kubernetes-v1.32.0 | extension | Kujo fd | 419.347 | 64.691 | 343.968 | 354.656 | 367.975 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 411.970 | 64.931 | 341.785 | 347.039 | 367.202 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 412.590 | 66.045 | 332.367 | 346.355 | 356.846 |
| kubernetes-v1.32.0 | extension | Blood bfd | 427.750 | 66.241 | 341.110 | 362.868 | 368.506 |
| kubernetes-v1.32.0 | regex | kujo find | 426.255 | 65.747 | 337.298 | 360.308 | 406.408 |
| kubernetes-v1.32.0 | regex | Kujo fd | 410.853 | 65.114 | 323.184 | 345.419 | 390.562 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 408.827 | 66.092 | 331.308 | 342.735 | 369.100 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 405.232 | 65.366 | 326.814 | 340.484 | 346.041 |
| kubernetes-v1.32.0 | regex | Blood bfd | 414.117 | 68.549 | 332.233 | 345.568 | 365.178 |
| kubernetes-v1.32.0 | metadata | kujo find | 437.367 | 106.074 | 326.470 | 330.819 | 339.660 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 443.905 | 107.233 | 328.195 | 335.077 | 345.921 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 437.546 | 106.258 | 328.041 | 331.288 | 337.581 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 436.985 | 106.628 | 327.518 | 330.357 | 333.663 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 437.147 | 108.890 | 325.889 | 327.788 | 330.194 |
| kubernetes-v1.32.0 | sorted | kujo find | 414.198 | 72.380 | 332.209 | 341.016 | 366.456 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 407.815 | 71.590 | 333.295 | 336.225 | 362.022 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 410.631 | 71.187 | 337.086 | 339.648 | 356.430 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 409.850 | 70.512 | 337.029 | 339.338 | 352.828 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 416.723 | 73.733 | 334.242 | 342.023 | 360.218 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 418.695 | 63.380 | 337.518 | 355.315 | 377.807 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 401.381 | 60.812 | 339.298 | 340.569 | 359.861 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 403.529 | 60.938 | 338.171 | 344.407 | 352.273 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 399.945 | 59.899 | 335.360 | 340.671 | 356.136 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 402.075 | 62.003 | 335.438 | 340.072 | 356.829 |
| kubernetes-v1.32.0 | first | kujo find | 7.392 | 1.274 | 6.019 | 6.123 | 6.273 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.915 | 1.148 | 5.629 | 5.740 | 5.927 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.675 | 1.327 | 6.260 | 6.342 | 6.351 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.309 | 1.231 | 6.003 | 6.127 | 6.493 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.592 | 1.493 | 6.987 | 7.064 | 7.541 |
| kubernetes-v1.32.0 | startup | kujo find | 6.556 | 1.178 | 5.302 | 5.453 | 5.639 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.253 | 1.091 | 5.051 | 5.162 | 5.284 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.905 | 1.126 | 5.513 | 5.744 | 5.782 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.708 | 1.150 | 5.486 | 5.552 | 5.995 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.822 | 1.358 | 6.391 | 6.442 | 6.807 |
| generated-wide-16384 | default | kujo find | 381.386 | 53.887 | 84.766 | 327.622 | 335.271 |
| generated-wide-16384 | default | Kujo fd | 375.960 | 52.134 | 322.506 | 323.950 | 329.476 |
| generated-wide-16384 | default | Paired kujo find | 382.000 | 54.131 | 320.805 | 327.869 | 331.264 |
| generated-wide-16384 | default | Paired Kujo fd | 377.206 | 52.887 | 321.532 | 325.216 | 351.962 |
| generated-wide-16384 | default | Blood bfd | 383.920 | 56.180 | 325.079 | 328.410 | 331.636 |
| generated-wide-16384 | all | kujo find | 377.385 | 55.132 | 319.813 | 322.234 | 328.962 |
| generated-wide-16384 | all | Kujo fd | 378.731 | 55.135 | 320.224 | 323.489 | 337.759 |
| generated-wide-16384 | all | Paired kujo find | 385.903 | 55.809 | 324.361 | 328.573 | 333.628 |
| generated-wide-16384 | all | Paired Kujo fd | 387.079 | 56.452 | 326.800 | 330.328 | 332.887 |
| generated-wide-16384 | all | Blood bfd | 379.318 | 56.298 | 320.510 | 322.159 | 351.156 |
| generated-wide-16384 | extension | kujo find | 411.025 | 53.875 | 325.173 | 357.203 | 363.154 |
| generated-wide-16384 | extension | Kujo fd | 415.426 | 56.086 | 341.694 | 359.340 | 368.548 |
| generated-wide-16384 | extension | Paired kujo find | 424.473 | 57.442 | 323.869 | 366.889 | 382.404 |
| generated-wide-16384 | extension | Paired Kujo fd | 418.613 | 56.762 | 327.596 | 361.792 | 362.919 |
| generated-wide-16384 | extension | Blood bfd | 418.670 | 56.463 | 339.552 | 362.218 | 374.540 |
| generated-wide-16384 | traversal-only | kujo find | 382.032 | 55.511 | 319.883 | 326.521 | 338.483 |
| generated-wide-16384 | traversal-only | Kujo fd | 385.850 | 55.851 | 320.279 | 329.999 | 363.550 |
| generated-wide-16384 | traversal-only | Paired kujo find | 384.692 | 56.661 | 321.525 | 328.652 | 338.055 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 402.618 | 57.236 | 327.899 | 344.749 | 352.029 |
| generated-wide-16384 | traversal-only | Blood bfd | 385.874 | 56.758 | 320.781 | 329.336 | 338.903 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.284 | 0.515 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.513 | 0.700 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.687 | 0.639 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.624 | 0.725 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.469 | 0.779 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.200 | 0.144 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.189 | 0.185 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.200 | 0.177 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.148 | 0.141 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.207 | 0.134 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.469 | 1.279 | 2.291 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.494 | 0.841 | 1.644 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.595 | 0.780 | 1.362 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.421 | 0.671 | 1.444 |
| source | bfd | cold | 8 | 7 | 30 | 1.181 | 0.697 | 1.913 |
| source | kujo | warm | 8 | 7 | 30 | 0.443 | 0.262 | 1.105 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.456 | 0.341 | 1.497 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.405 | 0.259 | 1.429 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.440 | 0.255 | 1.392 |
| source | bfd | warm | 8 | 7 | 30 | 0.490 | 0.297 | 1.186 |
| wide | kujo | cold | 1 | 0 | 8198 | 405.429 | 75.512 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 410.233 | 76.510 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8198 | 367.256 | 57.387 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 386.200 | 67.207 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 391.036 | 69.339 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8198 | 43.083 | 21.517 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 34.014 | 16.868 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8198 | 34.628 | 17.000 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 42.025 | 20.997 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 41.072 | 20.754 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8198 | 432.255 | 84.936 | 1.864 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 423.723 | 83.506 | 1.753 |
| wide | kujo-fd | cold | 8 | 7 | 8198 | 424.570 | 83.493 | 2.001 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 423.896 | 83.881 | 2.074 |
| wide | bfd | cold | 8 | 7 | 8198 | 424.606 | 83.880 | 2.929 |
| wide | kujo | warm | 8 | 7 | 8198 | 149.619 | 74.897 | 1.853 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 148.980 | 74.587 | 1.732 |
| wide | kujo-fd | warm | 8 | 7 | 8198 | 148.236 | 73.646 | 4.049 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 147.959 | 73.033 | 4.755 |
| wide | bfd | warm | 8 | 7 | 8198 | 150.426 | 75.352 | 3.261 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.861 | 3.759 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.136 | 3.627 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.755 | 3.648 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.803 | 3.485 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.594 | 3.260 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.551 | 0.368 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.193 | 0.248 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.241 | 0.317 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.222 | 0.283 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.214 | 0.199 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.251 | 3.770 | 1.620 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.588 | 3.565 | 1.691 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.553 | 3.484 | 1.891 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.341 | 3.607 | 1.753 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.122 | 3.462 | 1.637 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.540 | 0.411 | 1.397 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.556 | 0.344 | 1.382 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.428 | 0.468 | 1.527 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.433 | 0.349 | 1.373 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.125 | 0.390 | 1.357 |
| generated-default | kujo | cold | 1 | 0 | 314 | 18.701 | 12.636 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 18.924 | 13.457 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 16.735 | 11.702 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 18.822 | 12.721 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 13.104 | 10.007 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.209 | 0.926 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.153 | 0.887 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.605 | 1.119 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.522 | 1.036 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 3.262 | 1.323 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.029 | 13.610 | 42.452 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 18.342 | 13.552 | 41.136 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 18.520 | 13.285 | 44.676 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 19.869 | 13.501 | 51.925 |
| generated-default | bfd | cold | 8 | 7 | 314 | 19.308 | 15.423 | 63.502 |
| generated-default | kujo | warm | 8 | 7 | 314 | 6.089 | 2.682 | 17.438 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 6.375 | 2.776 | 18.669 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.686 | 2.494 | 18.840 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.877 | 2.804 | 18.925 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.895 | 2.633 | 12.524 |
