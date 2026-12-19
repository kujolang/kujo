Of 29 previous losses, 17 now win. 12 still lose and 12 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.006841 | 0.003410 | 0.026565 | 0.934000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.022000 | -0.038037 | 0.012658 | 2.585000 | -1 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.042500 | -0.035164 | 0.007010 | 2.563000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.015125 | -0.007330 | 0.033019 | 0.586000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | -0.330092 | 0.014436 | 0.117612 | 4.576000 | 18 | -5 | 0 |
| Synthetic cold | kujo-source | extension | kujo find | 1 | -0.760181 | 0.098600 | 0.501585 | 2.015000 | -2 | 0 | -952 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.568648 | -0.113198 | -0.153950 | 6.037000 | -12 | 0 | -1848 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.256077 | 0.180990 | 0.270023 | 2.073000 | 0 | 0 | -184 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.460960 | 0.345816 | 0.034926 | 4.075000 | -14 | -1 | -1000 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.056081 | 0.102103 | 0.152343 | 3.470000 | -1 | -2 | -848 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.009829 | 0.547337 | -0.210775 | 7.684000 | 8 | 0 | -1352 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.230798 | 0.395490 | 0.145136 | 7.470000 | -6 | -1 | -1792 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.360112 | 0.795618 | -0.075136 | 3.478000 | 2 | -1 | -80 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.226070 | 0.204265 | 0.057395 | 8.693000 | -5 | 0 | -984 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.534573 | 0.323544 | -0.250656 | 13.615000 | 6 | -1 | -1008 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.079181 | 0.150574 | 0.057034 | 25.991000 | 39 | 0 | -856 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.863664 | 0.593399 | -0.037704 | 24.853000 | 37 | -16 | -88 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 5.251013 | 106.457949 | 120.643239 | 376.641000 | -171 | -13 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 5.039045 | 80.553385 | 93.985948 | 376.815000 | -134 | -89 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | 0.118708 | -3.014362 | -0.892421 | 33.402000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 1 | -1.142305 | 1.086231 | -0.241184 | 22.192000 | -1 | 1 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 9.923195 | -3.292258 | 5.782061 | 98.229000 | -18 | 0 | -2064 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.349713 | -14.710190 | -0.200421 | 89.467000 | -15 | 0 | -1864 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 25.168547 | 9.861984 | 10.485763 | 91.931000 | -3 | 0 | -960 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 8.396076 | 28.846616 | 42.001464 | 89.928000 | -6 | 0 | -1224 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.819544 | -11.697003 | -3.128824 | 87.864000 | -15 | 0 | -1624 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 10.332249 | -4.305584 | 4.499144 | 272.716000 | -7 | -2 | -1216 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 0.554505 | -27.964599 | -17.343288 | 110.505000 | -7 | -1 | -1496 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 11.576497 | -19.498414 | -3.655449 | 112.864000 | -15 | -1 | -1864 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 3.361906 | -17.130443 | -4.701202 | 88.477000 | -9 | 0 | -584 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -2.233038 | 1.003291 | 0.582226 | 138.745000 | -47 | -30 | -88 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 5.095188 | -3.731624 | -0.476315 | 65.594000 | -7 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 19.261131 | 4.893103 | 4.979903 | 64.126000 | -3 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -15.902624 | 9.585897 | 10.528850 | 63.304000 | -13 | 0 | -1352 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -14.311547 | 1.379907 | 7.379453 | 66.849000 | -6 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -5.201699 | 0.117757 | 1.203930 | 113.957000 | -5 | 1 | -1216 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.247229 | -8.321058 | 1.636799 | 73.556000 | -13 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 3.574320 | -0.061780 | -5.289192 | 62.313000 | -1 | 0 | -192 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.348473 | 1.186879 | 0.568720 | 121.310000 | -5 | -34 | 1336 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.356177 | -0.447239 | -0.779163 | 121.056000 | -34 | -48 | 560 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.049426 | -2.575682 | -0.716308 | 106.751000 | -25 | -1 | -1136 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.405 | 2.279 | 8.975 | 9.149 | 9.429 |
| kujo-source | default | Kujo fd | 10.429 | 2.133 | 8.296 | 8.356 | 8.434 |
| kujo-source | default | Paired kujo find | 11.619 | 2.211 | 9.102 | 9.475 | 10.224 |
| kujo-source | default | Paired Kujo fd | 11.213 | 2.080 | 8.626 | 9.133 | 9.251 |
| kujo-source | default | Blood bfd | 11.468 | 2.353 | 9.085 | 9.115 | 11.401 |
| kujo-source | all | kujo find | 8.108 | 1.917 | 6.176 | 6.214 | 6.437 |
| kujo-source | all | Kujo fd | 7.346 | 1.760 | 5.339 | 5.614 | 5.640 |
| kujo-source | all | Paired kujo find | 8.879 | 1.922 | 6.453 | 6.922 | 7.512 |
| kujo-source | all | Paired Kujo fd | 7.441 | 1.801 | 5.596 | 5.690 | 6.825 |
| kujo-source | all | Blood bfd | 9.849 | 2.281 | 6.807 | 7.646 | 7.706 |
| kujo-source | extension | kujo find | 10.147 | 2.015 | 7.718 | 7.922 | 8.319 |
| kujo-source | extension | Kujo fd | 8.503 | 1.971 | 6.503 | 6.604 | 7.638 |
| kujo-source | extension | Paired kujo find | 9.645 | 1.940 | 7.451 | 7.705 | 7.809 |
| kujo-source | extension | Paired Kujo fd | 8.667 | 1.851 | 6.721 | 6.816 | 6.882 |
| kujo-source | extension | Blood bfd | 10.048 | 2.094 | 7.647 | 7.954 | 8.012 |
| kujo-source | regex | kujo find | 9.741 | 1.951 | 7.773 | 7.790 | 8.115 |
| kujo-source | regex | Kujo fd | 8.497 | 1.790 | 6.519 | 6.687 | 6.707 |
| kujo-source | regex | Paired kujo find | 9.322 | 1.881 | 7.338 | 7.441 | 7.517 |
| kujo-source | regex | Paired Kujo fd | 8.669 | 1.779 | 6.316 | 6.799 | 6.903 |
| kujo-source | regex | Blood bfd | 10.290 | 2.278 | 7.972 | 7.999 | 8.012 |
| kujo-source | metadata | kujo find | 10.010 | 2.304 | 7.496 | 7.706 | 7.847 |
| kujo-source | metadata | Kujo fd | 8.944 | 2.202 | 6.627 | 6.632 | 7.606 |
| kujo-source | metadata | Paired kujo find | 10.396 | 2.341 | 7.581 | 8.010 | 8.401 |
| kujo-source | metadata | Paired Kujo fd | 9.725 | 2.314 | 6.877 | 7.488 | 7.495 |
| kujo-source | metadata | Blood bfd | 10.342 | 2.670 | 7.640 | 7.670 | 7.872 |
| kujo-source | sorted | kujo find | 33.010 | 6.132 | 26.119 | 26.819 | 28.092 |
| kujo-source | sorted | Kujo fd | 33.101 | 6.037 | 26.768 | 27.064 | 27.812 |
| kujo-source | sorted | Paired kujo find | 33.111 | 6.251 | 25.638 | 26.860 | 27.158 |
| kujo-source | sorted | Paired Kujo fd | 33.255 | 6.127 | 26.267 | 27.078 | 27.194 |
| kujo-source | sorted | Blood bfd | 33.215 | 6.557 | 25.755 | 26.652 | 26.804 |
| kujo-source | traversal-only | kujo find | 10.301 | 2.073 | 8.228 | 8.231 | 9.020 |
| kujo-source | traversal-only | Kujo fd | 9.521 | 2.042 | 7.168 | 7.322 | 7.606 |
| kujo-source | traversal-only | Paired kujo find | 10.031 | 1.948 | 7.986 | 8.083 | 8.899 |
| kujo-source | traversal-only | Paired Kujo fd | 8.693 | 1.820 | 6.760 | 6.916 | 6.933 |
| kujo-source | traversal-only | Blood bfd | 10.120 | 2.276 | 7.701 | 7.844 | 7.996 |
| kujo-source | first | kujo find | 7.565 | 1.540 | 5.979 | 6.024 | 6.030 |
| kujo-source | first | Kujo fd | 6.864 | 1.487 | 5.294 | 5.377 | 5.413 |
| kujo-source | first | Paired kujo find | 7.406 | 1.553 | 5.802 | 5.855 | 5.970 |
| kujo-source | first | Paired Kujo fd | 7.022 | 1.447 | 5.540 | 5.554 | 6.033 |
| kujo-source | first | Blood bfd | 8.236 | 1.854 | 6.346 | 6.349 | 6.763 |
| kujo-source | startup | kujo find | 6.794 | 1.434 | 5.222 | 5.360 | 5.555 |
| kujo-source | startup | Kujo fd | 6.283 | 1.438 | 4.845 | 4.863 | 5.032 |
| kujo-source | startup | Paired kujo find | 6.697 | 1.375 | 5.156 | 5.339 | 5.356 |
| kujo-source | startup | Paired Kujo fd | 6.524 | 1.395 | 5.038 | 5.171 | 5.180 |
| kujo-source | startup | Blood bfd | 7.743 | 1.747 | 5.454 | 5.996 | 6.050 |
| generated-30000 | default | kujo find | 32.849 | 8.693 | 24.019 | 24.074 | 24.239 |
| generated-30000 | default | Kujo fd | 31.873 | 8.522 | 23.076 | 23.306 | 23.359 |
| generated-30000 | default | Paired kujo find | 32.791 | 8.918 | 23.716 | 23.800 | 24.316 |
| generated-30000 | default | Paired Kujo fd | 31.918 | 8.632 | 22.640 | 23.307 | 23.502 |
| generated-30000 | default | Blood bfd | 32.645 | 9.070 | 23.481 | 23.575 | 23.629 |
| generated-30000 | all | kujo find | 57.661 | 16.761 | 40.565 | 40.900 | 42.766 |
| generated-30000 | all | Kujo fd | 56.701 | 16.657 | 39.892 | 39.988 | 40.378 |
| generated-30000 | all | Paired kujo find | 57.547 | 16.818 | 40.509 | 40.716 | 41.145 |
| generated-30000 | all | Paired Kujo fd | 56.585 | 16.487 | 39.957 | 40.098 | 40.172 |
| generated-30000 | all | Blood bfd | 58.619 | 17.543 | 40.692 | 41.076 | 42.093 |
| generated-30000 | extension | kujo find | 57.047 | 16.166 | 40.781 | 40.876 | 41.288 |
| generated-30000 | extension | Kujo fd | 57.645 | 16.619 | 40.694 | 40.981 | 41.957 |
| generated-30000 | extension | Paired kujo find | 57.787 | 16.427 | 40.061 | 41.360 | 43.808 |
| generated-30000 | extension | Paired Kujo fd | 56.036 | 15.887 | 40.134 | 40.149 | 40.713 |
| generated-30000 | extension | Blood bfd | 59.032 | 17.201 | 41.696 | 41.831 | 42.555 |
| generated-30000 | regex | kujo find | 57.110 | 16.260 | 40.664 | 40.850 | 41.225 |
| generated-30000 | regex | Kujo fd | 56.783 | 16.124 | 40.037 | 40.659 | 40.804 |
| generated-30000 | regex | Paired kujo find | 57.990 | 16.578 | 40.474 | 41.412 | 41.537 |
| generated-30000 | regex | Paired Kujo fd | 56.412 | 16.576 | 39.260 | 39.802 | 44.934 |
| generated-30000 | regex | Blood bfd | 59.068 | 17.742 | 40.795 | 41.326 | 41.874 |
| generated-30000 | metadata | kujo find | 132.948 | 89.174 | 41.107 | 44.144 | 44.765 |
| generated-30000 | metadata | Kujo fd | 132.072 | 89.018 | 40.156 | 43.298 | 46.797 |
| generated-30000 | metadata | Paired kujo find | 133.807 | 89.081 | 44.719 | 44.726 | 44.989 |
| generated-30000 | metadata | Paired Kujo fd | 134.025 | 89.746 | 43.276 | 43.956 | 45.519 |
| generated-30000 | metadata | Blood bfd | 137.418 | 91.807 | 41.884 | 45.389 | 45.728 |
| generated-30000 | sorted | kujo find | 85.385 | 27.932 | 56.472 | 57.393 | 57.969 |
| generated-30000 | sorted | Kujo fd | 83.666 | 26.841 | 56.017 | 56.950 | 59.235 |
| generated-30000 | sorted | Paired kujo find | 83.289 | 27.271 | 55.309 | 56.150 | 57.061 |
| generated-30000 | sorted | Paired Kujo fd | 85.692 | 27.348 | 56.655 | 58.344 | 60.262 |
| generated-30000 | sorted | Blood bfd | 85.439 | 28.692 | 56.286 | 56.362 | 57.668 |
| generated-30000 | traversal-only | kujo find | 59.639 | 15.278 | 43.926 | 44.361 | 44.389 |
| generated-30000 | traversal-only | Kujo fd | 58.561 | 15.331 | 42.523 | 43.558 | 43.957 |
| generated-30000 | traversal-only | Paired kujo find | 59.488 | 15.180 | 42.144 | 44.492 | 44.606 |
| generated-30000 | traversal-only | Paired Kujo fd | 58.575 | 14.965 | 42.322 | 42.966 | 43.647 |
| generated-30000 | traversal-only | Blood bfd | 60.495 | 16.413 | 43.523 | 44.082 | 44.603 |
| generated-30000 | first | kujo find | 7.370 | 1.397 | 5.819 | 6.033 | 6.063 |
| generated-30000 | first | Kujo fd | 6.990 | 1.318 | 5.381 | 5.672 | 5.878 |
| generated-30000 | first | Paired kujo find | 7.438 | 1.445 | 5.928 | 5.993 | 6.012 |
| generated-30000 | first | Paired Kujo fd | 6.794 | 1.314 | 5.394 | 5.480 | 5.736 |
| generated-30000 | first | Blood bfd | 8.241 | 1.701 | 6.487 | 6.500 | 6.596 |
| generated-30000 | startup | kujo find | 7.032 | 1.266 | 5.089 | 5.718 | 5.845 |
| generated-30000 | startup | Kujo fd | 6.274 | 1.260 | 4.744 | 4.995 | 5.044 |
| generated-30000 | startup | Paired kujo find | 6.506 | 1.280 | 5.214 | 5.342 | 5.447 |
| generated-30000 | startup | Paired Kujo fd | 6.506 | 1.330 | 4.878 | 5.260 | 5.340 |
| generated-30000 | startup | Blood bfd | 7.714 | 1.643 | 6.067 | 6.202 | 6.492 |
| linux-6.12 | default | kujo find | 490.440 | 96.557 | 388.747 | 395.024 | 444.114 |
| linux-6.12 | default | Kujo fd | 508.857 | 98.229 | 395.836 | 414.540 | 423.534 |
| linux-6.12 | default | Paired kujo find | 518.126 | 99.658 | 398.352 | 418.468 | 430.936 |
| linux-6.12 | default | Paired Kujo fd | 503.075 | 98.517 | 394.415 | 404.255 | 419.652 |
| linux-6.12 | default | Blood bfd | 512.149 | 98.945 | 392.386 | 415.786 | 448.389 |
| linux-6.12 | all | kujo find | 487.966 | 92.237 | 389.142 | 394.266 | 409.846 |
| linux-6.12 | all | Kujo fd | 482.731 | 89.467 | 385.862 | 393.264 | 412.691 |
| linux-6.12 | all | Paired kujo find | 486.912 | 89.705 | 386.029 | 397.207 | 415.225 |
| linux-6.12 | all | Paired Kujo fd | 482.931 | 89.677 | 385.849 | 393.430 | 459.713 |
| linux-6.12 | all | Blood bfd | 497.441 | 95.963 | 390.913 | 400.214 | 441.257 |
| linux-6.12 | extension | kujo find | 488.646 | 91.931 | 389.731 | 396.635 | 434.065 |
| linux-6.12 | extension | Kujo fd | 478.549 | 88.285 | 385.683 | 389.264 | 395.356 |
| linux-6.12 | extension | Paired kujo find | 478.161 | 88.641 | 385.127 | 388.463 | 397.716 |
| linux-6.12 | extension | Paired Kujo fd | 483.105 | 88.780 | 385.535 | 392.305 | 401.834 |
| linux-6.12 | extension | Blood bfd | 478.784 | 89.060 | 388.373 | 389.734 | 390.206 |
| linux-6.12 | regex | kujo find | 516.647 | 89.928 | 391.633 | 428.086 | 451.522 |
| linux-6.12 | regex | Kujo fd | 476.104 | 87.864 | 385.823 | 388.746 | 445.882 |
| linux-6.12 | regex | Paired kujo find | 474.646 | 88.270 | 385.733 | 387.893 | 388.976 |
| linux-6.12 | regex | Paired Kujo fd | 479.233 | 87.445 | 386.504 | 392.683 | 396.466 |
| linux-6.12 | regex | Blood bfd | 487.801 | 95.722 | 388.212 | 389.565 | 395.683 |
| linux-6.12 | metadata | kujo find | 664.999 | 272.716 | 389.261 | 391.999 | 394.026 |
| linux-6.12 | metadata | Kujo fd | 661.503 | 270.960 | 386.712 | 389.646 | 392.081 |
| linux-6.12 | metadata | Paired kujo find | 660.499 | 271.573 | 387.161 | 388.583 | 390.017 |
| linux-6.12 | metadata | Paired Kujo fd | 663.724 | 269.923 | 388.081 | 393.801 | 415.031 |
| linux-6.12 | metadata | Blood bfd | 669.304 | 278.725 | 388.789 | 389.297 | 392.467 |
| linux-6.12 | sorted | kujo find | 543.592 | 110.505 | 417.143 | 430.026 | 447.610 |
| linux-6.12 | sorted | Kujo fd | 552.058 | 112.864 | 416.653 | 438.247 | 454.996 |
| linux-6.12 | sorted | Paired kujo find | 560.935 | 116.004 | 417.146 | 444.931 | 463.252 |
| linux-6.12 | sorted | Paired Kujo fd | 555.714 | 113.497 | 415.412 | 444.394 | 453.094 |
| linux-6.12 | sorted | Blood bfd | 571.557 | 118.637 | 418.443 | 452.920 | 460.486 |
| linux-6.12 | traversal-only | kujo find | 488.348 | 89.385 | 392.034 | 397.715 | 400.891 |
| linux-6.12 | traversal-only | Kujo fd | 482.953 | 88.477 | 390.054 | 393.784 | 406.082 |
| linux-6.12 | traversal-only | Paired kujo find | 486.320 | 89.263 | 390.884 | 397.057 | 437.778 |
| linux-6.12 | traversal-only | Paired Kujo fd | 487.654 | 89.928 | 389.809 | 397.058 | 409.508 |
| linux-6.12 | traversal-only | Blood bfd | 500.083 | 93.556 | 394.135 | 407.557 | 447.957 |
| linux-6.12 | first | kujo find | 7.613 | 1.450 | 5.896 | 6.151 | 6.340 |
| linux-6.12 | first | Kujo fd | 6.775 | 1.346 | 5.278 | 5.435 | 5.619 |
| linux-6.12 | first | Paired kujo find | 7.399 | 1.371 | 5.815 | 6.028 | 6.238 |
| linux-6.12 | first | Paired Kujo fd | 6.734 | 1.282 | 5.342 | 5.415 | 5.578 |
| linux-6.12 | first | Blood bfd | 8.144 | 1.678 | 6.127 | 6.549 | 6.767 |
| linux-6.12 | startup | kujo find | 6.568 | 1.248 | 4.980 | 5.259 | 5.503 |
| linux-6.12 | startup | Kujo fd | 6.259 | 1.175 | 4.810 | 5.080 | 5.412 |
| linux-6.12 | startup | Paired kujo find | 6.358 | 1.178 | 5.152 | 5.180 | 6.014 |
| linux-6.12 | startup | Paired Kujo fd | 6.182 | 1.184 | 4.946 | 4.998 | 5.663 |
| linux-6.12 | startup | Blood bfd | 7.652 | 1.465 | 6.095 | 6.177 | 6.400 |
| kubernetes-v1.32.0 | default | kujo find | 402.505 | 72.474 | 327.387 | 329.049 | 331.670 |
| kubernetes-v1.32.0 | default | Kujo fd | 401.042 | 72.100 | 326.940 | 329.101 | 335.997 |
| kubernetes-v1.32.0 | default | Paired kujo find | 408.901 | 74.383 | 326.617 | 334.518 | 337.009 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 407.068 | 74.086 | 326.044 | 332.861 | 338.274 |
| kubernetes-v1.32.0 | default | Blood bfd | 413.754 | 77.899 | 328.521 | 334.341 | 339.664 |
| kubernetes-v1.32.0 | all | kujo find | 388.405 | 65.594 | 317.308 | 322.811 | 332.153 |
| kubernetes-v1.32.0 | all | Kujo fd | 386.969 | 64.868 | 316.161 | 321.042 | 325.311 |
| kubernetes-v1.32.0 | all | Paired kujo find | 388.881 | 65.809 | 321.447 | 323.072 | 331.155 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 386.885 | 64.623 | 316.638 | 322.228 | 331.533 |
| kubernetes-v1.32.0 | all | Blood bfd | 392.137 | 66.778 | 322.321 | 326.168 | 333.697 |
| kubernetes-v1.32.0 | extension | kujo find | 393.470 | 64.126 | 320.037 | 329.482 | 330.897 |
| kubernetes-v1.32.0 | extension | Kujo fd | 398.162 | 63.304 | 317.678 | 332.149 | 347.596 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 388.490 | 63.516 | 317.937 | 323.035 | 335.775 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 387.634 | 62.644 | 317.974 | 324.597 | 333.244 |
| kubernetes-v1.32.0 | extension | Blood bfd | 388.577 | 65.061 | 321.122 | 323.913 | 338.065 |
| kubernetes-v1.32.0 | regex | kujo find | 413.467 | 66.849 | 319.151 | 345.549 | 355.349 |
| kubernetes-v1.32.0 | regex | Kujo fd | 404.207 | 66.598 | 324.563 | 337.609 | 354.867 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 406.087 | 66.051 | 323.233 | 341.305 | 351.519 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 405.490 | 63.685 | 325.482 | 343.281 | 350.008 |
| kubernetes-v1.32.0 | regex | Blood bfd | 412.087 | 67.532 | 320.769 | 344.311 | 353.295 |
| kubernetes-v1.32.0 | metadata | kujo find | 437.078 | 113.957 | 318.487 | 325.462 | 362.912 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 436.266 | 111.810 | 318.719 | 321.807 | 420.419 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 435.874 | 113.330 | 318.002 | 322.544 | 336.660 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 431.189 | 112.529 | 317.407 | 318.594 | 339.197 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 436.960 | 117.522 | 319.438 | 321.745 | 351.138 |
| kubernetes-v1.32.0 | sorted | kujo find | 404.796 | 74.988 | 321.632 | 329.815 | 332.844 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 402.062 | 73.556 | 324.183 | 328.506 | 335.343 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 404.863 | 74.048 | 328.631 | 329.850 | 331.700 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 400.425 | 71.703 | 323.247 | 328.722 | 333.186 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 410.383 | 76.225 | 326.509 | 333.485 | 340.088 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 385.675 | 62.313 | 318.356 | 323.349 | 332.461 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 381.800 | 61.594 | 317.274 | 321.446 | 323.164 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 390.964 | 64.038 | 318.681 | 326.233 | 328.697 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 389.760 | 63.605 | 316.680 | 326.155 | 331.331 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 385.737 | 63.818 | 318.717 | 321.847 | 326.242 |
| kubernetes-v1.32.0 | first | kujo find | 7.565 | 1.355 | 6.123 | 6.171 | 6.806 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.059 | 1.282 | 5.659 | 5.777 | 6.156 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.665 | 1.336 | 6.093 | 6.318 | 7.070 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.114 | 1.278 | 5.640 | 5.836 | 6.085 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.526 | 1.678 | 6.654 | 6.848 | 7.417 |
| kubernetes-v1.32.0 | startup | kujo find | 7.045 | 1.221 | 5.660 | 5.863 | 6.581 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.671 | 1.159 | 5.392 | 5.484 | 5.657 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.913 | 1.228 | 5.468 | 5.712 | 6.171 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.808 | 1.216 | 5.393 | 5.505 | 5.680 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.985 | 1.479 | 6.224 | 6.506 | 6.930 |
| generated-wide-16384 | default | kujo find | 383.689 | 55.939 | 85.176 | 327.750 | 333.936 |
| generated-wide-16384 | default | Kujo fd | 382.184 | 56.540 | 323.576 | 326.271 | 330.975 |
| generated-wide-16384 | default | Paired kujo find | 382.476 | 56.394 | 322.437 | 325.628 | 336.815 |
| generated-wide-16384 | default | Paired Kujo fd | 379.462 | 56.234 | 321.604 | 324.032 | 333.617 |
| generated-wide-16384 | default | Blood bfd | 393.633 | 60.030 | 325.057 | 332.380 | 341.282 |
| generated-wide-16384 | all | kujo find | 385.592 | 57.989 | 326.934 | 329.085 | 333.656 |
| generated-wide-16384 | all | Kujo fd | 384.794 | 57.271 | 324.043 | 327.523 | 330.895 |
| generated-wide-16384 | all | Paired kujo find | 386.237 | 57.192 | 326.569 | 327.823 | 329.797 |
| generated-wide-16384 | all | Paired Kujo fd | 385.102 | 57.086 | 320.937 | 328.379 | 336.997 |
| generated-wide-16384 | all | Blood bfd | 390.538 | 57.794 | 322.369 | 328.919 | 334.191 |
| generated-wide-16384 | extension | kujo find | 401.641 | 58.523 | 333.891 | 343.731 | 351.536 |
| generated-wide-16384 | extension | Kujo fd | 403.503 | 58.678 | 329.832 | 344.868 | 359.088 |
| generated-wide-16384 | extension | Paired kujo find | 393.838 | 57.890 | 328.168 | 338.100 | 348.390 |
| generated-wide-16384 | extension | Paired Kujo fd | 405.841 | 57.879 | 325.817 | 347.962 | 365.254 |
| generated-wide-16384 | extension | Blood bfd | 405.722 | 59.594 | 326.322 | 345.386 | 356.870 |
| generated-wide-16384 | traversal-only | kujo find | 393.232 | 57.480 | 325.039 | 334.754 | 353.142 |
| generated-wide-16384 | traversal-only | Kujo fd | 387.673 | 56.817 | 324.267 | 330.856 | 346.755 |
| generated-wide-16384 | traversal-only | Paired kujo find | 391.390 | 57.782 | 331.145 | 332.389 | 347.750 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 398.103 | 59.340 | 330.355 | 338.101 | 375.327 |
| generated-wide-16384 | traversal-only | Blood bfd | 395.432 | 60.207 | 324.970 | 335.225 | 338.858 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.537 | 0.303 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.105 | 0.718 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.057 | 0.688 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.876 | 0.573 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.007 | 0.658 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.155 | 0.087 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.324 | 0.239 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.189 | 0.194 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.177 | 0.167 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.233 | 0.154 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.547 | 0.734 | 2.044 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.876 | 0.568 | 1.601 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.522 | 0.792 | 2.115 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.708 | 0.615 | 1.512 |
| source | bfd | cold | 8 | 7 | 30 | 1.858 | 0.795 | 2.632 |
| source | kujo | warm | 8 | 7 | 30 | 0.514 | 0.290 | 1.567 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.516 | 0.354 | 1.191 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.559 | 0.368 | 1.439 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.425 | 0.270 | 1.300 |
| source | bfd | warm | 8 | 7 | 30 | 0.445 | 0.229 | 1.352 |
| wide | kujo | cold | 1 | 0 | 8210 | 381.488 | 63.411 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 419.134 | 80.737 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 453.923 | 98.369 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 333.093 | 41.953 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 374.440 | 62.056 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 38.908 | 19.208 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 39.493 | 19.343 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 36.801 | 17.972 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 41.982 | 20.721 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 37.470 | 18.379 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 424.924 | 83.088 | 2.374 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 422.218 | 84.249 | 2.156 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 424.695 | 83.880 | 2.278 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 427.591 | 86.693 | 2.933 |
| wide | bfd | cold | 8 | 7 | 8198 | 421.852 | 84.579 | 4.477 |
| wide | kujo | warm | 8 | 7 | 8210 | 148.414 | 73.742 | 1.932 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 146.898 | 73.171 | 2.876 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 147.716 | 73.430 | 2.165 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 147.178 | 73.012 | 2.108 |
| wide | bfd | warm | 8 | 7 | 8198 | 148.626 | 73.512 | 2.689 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.486 | 3.098 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.693 | 2.932 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.860 | 3.112 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.183 | 3.493 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.020 | 3.275 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.292 | 0.282 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.276 | 0.280 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.416 | 0.389 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.196 | 0.323 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.188 | 0.194 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.735 | 3.123 | 1.817 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.921 | 3.644 | 1.412 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.358 | 3.184 | 1.788 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.526 | 3.159 | 1.850 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.910 | 3.375 | 3.479 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.573 | 0.444 | 1.473 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.544 | 0.384 | 1.300 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.536 | 0.435 | 1.290 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.522 | 0.372 | 1.108 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.425 | 0.366 | 1.287 |
| generated-default | kujo | cold | 1 | 0 | 314 | 18.828 | 14.508 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 13.911 | 11.230 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 18.324 | 14.207 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 14.784 | 11.827 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 15.947 | 13.044 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.408 | 1.090 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.500 | 1.025 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.528 | 1.078 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.464 | 1.065 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.225 | 0.759 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.202 | 15.345 | 37.160 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 17.943 | 14.928 | 37.562 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 17.698 | 14.941 | 41.996 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 17.428 | 14.937 | 37.906 |
| generated-default | bfd | cold | 8 | 7 | 314 | 18.098 | 16.056 | 31.726 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.777 | 2.713 | 17.152 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.731 | 2.615 | 16.889 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.915 | 2.685 | 16.664 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.803 | 2.520 | 17.056 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.961 | 2.499 | 15.607 |
