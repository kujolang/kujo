Of 29 previous losses, 17 now win. 12 still lose and 14 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.022000 | -0.007847 | 0.002016 | 2.683000 | -2 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.042500 | 0.007824 | 0.030345 | 2.726000 | -1 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.015125 | -0.033937 | -0.007519 | 0.580000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -0.808591 | 0.119116 | -0.273243 | 5.197000 | -5 | 0 | -1488 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.568648 | 0.131794 | 0.311754 | 4.894000 | -13 | 0 | -1856 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.256077 | 0.223093 | 0.803286 | 1.783000 | 1 | 0 | -184 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.460960 | 0.400326 | -0.270855 | 3.341000 | -4 | -2 | -1000 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.056081 | -0.742074 | -0.702332 | 2.851000 | -1 | -1 | -856 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.009829 | 1.069221 | -0.075721 | 5.922000 | -4 | 0 | -1352 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.230798 | 1.277181 | 0.198498 | 5.911000 | -15 | -2 | -1792 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.360112 | -0.401282 | -0.151596 | 2.821000 | 6 | -2 | -80 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.226070 | 0.207359 | 0.489630 | 7.798000 | -5 | 0 | -984 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -2.370760 | 2.382101 | -0.365497 | 24.856000 | -7 | 0 | -1496 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -2.436979 | 3.191415 | -0.022471 | 24.512000 | -15 | 0 | -1864 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.079181 | -0.219120 | 0.267335 | 25.439000 | 55 | 8 | -856 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.863664 | -0.462532 | -0.500152 | 24.880000 | 37 | -3 | -88 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 5.251013 | 56.403269 | 121.423127 | 379.291000 | -134 | -34 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 5.039045 | 56.226214 | 119.615746 | 379.596000 | -121 | -15 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | 0.118708 | -2.898031 | -0.780295 | 28.545000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 9.923195 | 3.771760 | 3.337470 | 97.780000 | -19 | 0 | -2064 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.349713 | -5.797290 | 3.040755 | 90.038000 | -15 | 0 | -1864 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 25.168547 | -47.536174 | -33.535543 | 90.099000 | -3 | 0 | -960 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 8.396076 | -13.799955 | -25.556897 | 86.113000 | -6 | 0 | -1224 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.819544 | -10.010201 | -12.532094 | 86.879000 | -14 | 0 | -1624 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 10.332249 | -26.330587 | -21.185372 | 267.504000 | -4 | 2 | -1216 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 0.554505 | 25.561071 | 16.696234 | 115.762000 | -8 | 0 | -1496 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 11.576497 | 19.460055 | 17.438694 | 116.933000 | -14 | 1 | -1864 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 3.361906 | -14.980393 | -2.734831 | 90.699000 | -9 | 0 | -584 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -3.476551 | 0.194198 | 1.577054 | 141.555000 | -47 | -30 | -536 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -10.799774 | 6.430139 | 0.278061 | 75.841000 | 8 | 1 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -1.836810 | 7.524856 | -0.352939 | 75.703000 | -3 | 0 | 584 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 5.095188 | -5.872832 | 0.249839 | 65.812000 | -7 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 19.261131 | -10.810924 | 5.655767 | 64.996000 | -3 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -15.902624 | 5.413184 | 4.413460 | 67.342000 | -12 | 0 | -1352 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -12.318734 | 2.009178 | 2.207730 | 78.173000 | -9 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.247229 | 3.201748 | 8.609250 | 78.594000 | -13 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 3.574320 | 8.411867 | 2.055452 | 66.439000 | 0 | 0 | -192 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.348473 | -0.829558 | 0.233188 | 126.325000 | -27 | -15 | 1336 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.356177 | -2.538479 | -0.267149 | 123.908000 | -29 | 3 | 560 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.049426 | 0.227688 | 4.126952 | 109.649000 | -29 | 3 | -1136 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -7.035763 | 6.982193 | 3.524118 | 58.437000 | -7 | 0 | -1496 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -6.588821 | 14.131615 | 6.793289 | 59.236000 | -14 | 0 | -1864 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.544254 | 0.489881 | 15.038775 | 57.636000 | -12 | 0 | -1352 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.277 | 2.054 | 9.088 | 9.170 | 9.567 |
| kujo-source | default | Kujo fd | 10.752 | 1.986 | 8.736 | 8.812 | 9.322 |
| kujo-source | default | Paired kujo find | 11.938 | 2.233 | 9.584 | 9.654 | 9.999 |
| kujo-source | default | Paired Kujo fd | 10.809 | 2.006 | 8.689 | 8.803 | 9.454 |
| kujo-source | default | Blood bfd | 12.400 | 2.282 | 9.204 | 10.118 | 10.895 |
| kujo-source | all | kujo find | 8.005 | 1.574 | 6.359 | 6.431 | 6.480 |
| kujo-source | all | Kujo fd | 7.775 | 1.494 | 6.256 | 6.263 | 6.890 |
| kujo-source | all | Paired kujo find | 8.272 | 1.702 | 6.570 | 6.581 | 8.145 |
| kujo-source | all | Paired Kujo fd | 8.437 | 1.579 | 6.526 | 6.860 | 7.513 |
| kujo-source | all | Blood bfd | 9.300 | 1.882 | 7.396 | 7.479 | 8.352 |
| kujo-source | extension | kujo find | 9.450 | 1.626 | 7.739 | 7.836 | 7.852 |
| kujo-source | extension | Kujo fd | 9.244 | 1.584 | 7.287 | 7.660 | 8.424 |
| kujo-source | extension | Paired kujo find | 9.726 | 1.667 | 7.990 | 8.059 | 8.614 |
| kujo-source | extension | Paired Kujo fd | 9.295 | 1.512 | 7.508 | 7.734 | 7.783 |
| kujo-source | extension | Blood bfd | 10.547 | 1.864 | 8.437 | 8.684 | 8.747 |
| kujo-source | regex | kujo find | 9.111 | 1.622 | 7.090 | 7.551 | 7.569 |
| kujo-source | regex | Kujo fd | 8.434 | 1.486 | 6.856 | 6.881 | 7.108 |
| kujo-source | regex | Paired kujo find | 9.466 | 1.608 | 7.615 | 7.855 | 8.162 |
| kujo-source | regex | Paired Kujo fd | 9.174 | 1.512 | 6.827 | 7.662 | 7.935 |
| kujo-source | regex | Blood bfd | 10.180 | 1.837 | 8.037 | 8.343 | 8.657 |
| kujo-source | metadata | kujo find | 9.161 | 1.959 | 7.042 | 7.135 | 7.600 |
| kujo-source | metadata | Kujo fd | 8.802 | 1.927 | 6.875 | 6.968 | 7.499 |
| kujo-source | metadata | Paired kujo find | 9.324 | 2.079 | 7.219 | 7.234 | 7.635 |
| kujo-source | metadata | Paired Kujo fd | 9.089 | 1.887 | 7.048 | 7.126 | 7.245 |
| kujo-source | metadata | Blood bfd | 10.049 | 2.185 | 7.862 | 7.873 | 8.218 |
| kujo-source | sorted | kujo find | 32.654 | 5.197 | 27.457 | 27.722 | 27.922 |
| kujo-source | sorted | Kujo fd | 32.666 | 4.894 | 26.769 | 28.049 | 29.598 |
| kujo-source | sorted | Paired kujo find | 32.927 | 5.062 | 27.592 | 27.766 | 27.895 |
| kujo-source | sorted | Paired Kujo fd | 32.355 | 4.904 | 27.282 | 27.396 | 27.719 |
| kujo-source | sorted | Blood bfd | 32.535 | 5.219 | 25.687 | 27.392 | 28.178 |
| kujo-source | traversal-only | kujo find | 10.953 | 1.783 | 8.872 | 9.196 | 9.238 |
| kujo-source | traversal-only | Kujo fd | 9.781 | 1.708 | 7.585 | 8.073 | 8.115 |
| kujo-source | traversal-only | Paired kujo find | 10.150 | 1.748 | 8.177 | 8.402 | 8.524 |
| kujo-source | traversal-only | Paired Kujo fd | 9.410 | 1.659 | 7.683 | 7.745 | 7.870 |
| kujo-source | traversal-only | Blood bfd | 10.730 | 1.972 | 8.550 | 8.706 | 9.139 |
| kujo-source | first | kujo find | 7.925 | 1.255 | 6.125 | 6.670 | 7.206 |
| kujo-source | first | Kujo fd | 7.217 | 1.204 | 5.978 | 6.013 | 6.206 |
| kujo-source | first | Paired kujo find | 7.829 | 1.427 | 6.263 | 6.510 | 6.568 |
| kujo-source | first | Paired Kujo fd | 7.582 | 1.263 | 6.119 | 6.319 | 6.908 |
| kujo-source | first | Blood bfd | 8.659 | 1.591 | 7.026 | 7.068 | 7.116 |
| kujo-source | startup | kujo find | 6.789 | 1.135 | 5.308 | 5.669 | 5.793 |
| kujo-source | startup | Kujo fd | 6.586 | 1.133 | 5.399 | 5.453 | 5.588 |
| kujo-source | startup | Paired kujo find | 7.030 | 1.108 | 5.556 | 5.922 | 6.103 |
| kujo-source | startup | Paired Kujo fd | 6.834 | 1.080 | 5.649 | 5.754 | 5.823 |
| kujo-source | startup | Blood bfd | 8.014 | 1.398 | 6.583 | 6.635 | 7.348 |
| generated-30000 | default | kujo find | 32.962 | 7.798 | 24.126 | 25.164 | 25.381 |
| generated-30000 | default | Kujo fd | 31.655 | 7.779 | 23.397 | 23.738 | 23.909 |
| generated-30000 | default | Paired kujo find | 32.473 | 7.789 | 24.276 | 24.536 | 24.729 |
| generated-30000 | default | Paired Kujo fd | 31.575 | 7.614 | 23.888 | 23.961 | 24.077 |
| generated-30000 | default | Blood bfd | 32.755 | 8.100 | 24.192 | 24.757 | 24.782 |
| generated-30000 | all | kujo find | 59.906 | 15.683 | 43.826 | 44.316 | 44.580 |
| generated-30000 | all | Kujo fd | 59.016 | 15.527 | 43.319 | 43.489 | 44.141 |
| generated-30000 | all | Paired kujo find | 60.291 | 16.108 | 44.183 | 44.410 | 44.839 |
| generated-30000 | all | Paired Kujo fd | 60.327 | 15.927 | 43.685 | 44.538 | 44.961 |
| generated-30000 | all | Blood bfd | 61.579 | 16.805 | 44.737 | 44.774 | 52.396 |
| generated-30000 | extension | kujo find | 59.107 | 14.778 | 44.257 | 44.298 | 44.454 |
| generated-30000 | extension | Kujo fd | 60.810 | 15.481 | 43.349 | 45.179 | 46.169 |
| generated-30000 | extension | Paired kujo find | 59.180 | 15.110 | 43.850 | 43.979 | 44.393 |
| generated-30000 | extension | Paired Kujo fd | 58.788 | 14.933 | 43.763 | 43.970 | 44.014 |
| generated-30000 | extension | Blood bfd | 61.018 | 16.298 | 44.632 | 44.720 | 45.766 |
| generated-30000 | regex | kujo find | 58.796 | 14.989 | 43.775 | 44.105 | 45.892 |
| generated-30000 | regex | Kujo fd | 59.751 | 15.508 | 43.638 | 44.243 | 45.764 |
| generated-30000 | regex | Paired kujo find | 59.344 | 15.269 | 43.948 | 44.075 | 45.755 |
| generated-30000 | regex | Paired Kujo fd | 60.484 | 15.547 | 44.779 | 44.937 | 45.463 |
| generated-30000 | regex | Blood bfd | 61.806 | 16.528 | 44.973 | 45.646 | 47.180 |
| generated-30000 | metadata | kujo find | 127.052 | 83.342 | 43.710 | 43.995 | 44.624 |
| generated-30000 | metadata | Kujo fd | 125.375 | 81.826 | 43.176 | 43.588 | 44.054 |
| generated-30000 | metadata | Paired kujo find | 126.561 | 82.226 | 44.024 | 44.335 | 44.579 |
| generated-30000 | metadata | Paired Kujo fd | 125.229 | 81.469 | 43.760 | 43.787 | 44.056 |
| generated-30000 | metadata | Blood bfd | 129.708 | 83.980 | 44.677 | 45.436 | 45.728 |
| generated-30000 | sorted | kujo find | 90.426 | 24.856 | 60.633 | 65.570 | 67.894 |
| generated-30000 | sorted | Kujo fd | 91.235 | 24.512 | 59.369 | 66.723 | 67.707 |
| generated-30000 | sorted | Paired kujo find | 90.792 | 24.879 | 65.642 | 65.913 | 70.379 |
| generated-30000 | sorted | Paired Kujo fd | 91.258 | 24.662 | 61.876 | 67.209 | 67.230 |
| generated-30000 | sorted | Blood bfd | 88.044 | 25.055 | 56.299 | 62.989 | 63.503 |
| generated-30000 | traversal-only | kujo find | 59.273 | 14.714 | 44.559 | 44.582 | 51.935 |
| generated-30000 | traversal-only | Kujo fd | 58.547 | 14.557 | 43.956 | 43.990 | 48.984 |
| generated-30000 | traversal-only | Paired kujo find | 59.936 | 14.850 | 44.433 | 45.086 | 46.837 |
| generated-30000 | traversal-only | Paired Kujo fd | 58.871 | 14.593 | 44.228 | 44.278 | 44.862 |
| generated-30000 | traversal-only | Blood bfd | 62.178 | 16.143 | 45.684 | 46.035 | 47.374 |
| generated-30000 | first | kujo find | 7.096 | 1.229 | 5.479 | 5.867 | 5.910 |
| generated-30000 | first | Kujo fd | 6.830 | 1.153 | 5.674 | 5.676 | 5.756 |
| generated-30000 | first | Paired kujo find | 7.398 | 1.319 | 5.953 | 6.073 | 6.188 |
| generated-30000 | first | Paired Kujo fd | 7.031 | 1.243 | 5.764 | 5.771 | 5.848 |
| generated-30000 | first | Blood bfd | 8.488 | 1.530 | 6.896 | 7.001 | 7.019 |
| generated-30000 | startup | kujo find | 6.380 | 1.051 | 5.286 | 5.306 | 5.725 |
| generated-30000 | startup | Kujo fd | 6.354 | 1.018 | 5.242 | 5.333 | 5.336 |
| generated-30000 | startup | Paired kujo find | 6.764 | 1.151 | 5.557 | 5.637 | 5.648 |
| generated-30000 | startup | Paired Kujo fd | 6.828 | 1.136 | 5.547 | 5.692 | 5.828 |
| generated-30000 | startup | Blood bfd | 7.989 | 1.416 | 6.407 | 6.648 | 6.686 |
| linux-6.12 | default | kujo find | 519.221 | 99.030 | 389.899 | 419.962 | 429.619 |
| linux-6.12 | default | Kujo fd | 525.948 | 97.780 | 414.153 | 424.784 | 437.140 |
| linux-6.12 | default | Paired kujo find | 525.696 | 100.084 | 404.525 | 428.343 | 466.642 |
| linux-6.12 | default | Paired Kujo fd | 522.610 | 98.804 | 404.365 | 422.096 | 453.984 |
| linux-6.12 | default | Blood bfd | 522.176 | 103.472 | 399.968 | 422.646 | 449.884 |
| linux-6.12 | all | kujo find | 489.276 | 92.415 | 390.485 | 396.433 | 402.673 |
| linux-6.12 | all | Kujo fd | 490.850 | 90.038 | 389.177 | 400.812 | 406.576 |
| linux-6.12 | all | Paired kujo find | 493.803 | 92.287 | 395.149 | 400.656 | 406.750 |
| linux-6.12 | all | Paired Kujo fd | 487.810 | 91.093 | 390.922 | 396.717 | 400.384 |
| linux-6.12 | all | Blood bfd | 496.648 | 96.318 | 393.102 | 400.757 | 415.121 |
| linux-6.12 | extension | kujo find | 497.247 | 90.099 | 397.010 | 410.613 | 481.201 |
| linux-6.12 | extension | Kujo fd | 506.506 | 90.187 | 405.881 | 417.801 | 453.780 |
| linux-6.12 | extension | Paired kujo find | 530.782 | 91.052 | 399.056 | 442.005 | 471.511 |
| linux-6.12 | extension | Paired Kujo fd | 538.332 | 91.550 | 403.432 | 449.799 | 464.294 |
| linux-6.12 | extension | Blood bfd | 544.783 | 91.374 | 395.042 | 454.114 | 458.882 |
| linux-6.12 | regex | kujo find | 480.582 | 86.113 | 392.663 | 394.344 | 455.871 |
| linux-6.12 | regex | Kujo fd | 484.372 | 86.879 | 389.431 | 397.493 | 431.049 |
| linux-6.12 | regex | Paired kujo find | 506.139 | 88.846 | 401.128 | 417.293 | 449.626 |
| linux-6.12 | regex | Paired Kujo fd | 496.904 | 89.502 | 391.607 | 407.402 | 471.244 |
| linux-6.12 | regex | Blood bfd | 494.382 | 93.138 | 395.397 | 401.381 | 426.244 |
| linux-6.12 | metadata | kujo find | 663.012 | 267.504 | 392.872 | 395.508 | 425.986 |
| linux-6.12 | metadata | Kujo fd | 682.839 | 266.741 | 395.601 | 416.098 | 420.202 |
| linux-6.12 | metadata | Paired kujo find | 684.197 | 268.151 | 394.829 | 416.046 | 428.296 |
| linux-6.12 | metadata | Paired Kujo fd | 689.939 | 267.568 | 392.600 | 418.683 | 432.745 |
| linux-6.12 | metadata | Blood bfd | 689.342 | 276.078 | 395.392 | 411.708 | 423.436 |
| linux-6.12 | sorted | kujo find | 558.887 | 115.762 | 429.970 | 443.746 | 450.089 |
| linux-6.12 | sorted | Kujo fd | 552.786 | 116.933 | 424.865 | 437.678 | 450.464 |
| linux-6.12 | sorted | Paired kujo find | 542.191 | 114.002 | 413.577 | 430.146 | 439.532 |
| linux-6.12 | sorted | Paired Kujo fd | 535.347 | 112.046 | 403.847 | 423.368 | 425.796 |
| linux-6.12 | sorted | Blood bfd | 533.326 | 116.351 | 411.397 | 417.658 | 440.593 |
| linux-6.12 | traversal-only | kujo find | 496.373 | 90.116 | 397.409 | 409.771 | 425.709 |
| linux-6.12 | traversal-only | Kujo fd | 494.796 | 90.699 | 400.621 | 403.316 | 430.102 |
| linux-6.12 | traversal-only | Paired kujo find | 493.811 | 90.396 | 397.411 | 403.689 | 418.228 |
| linux-6.12 | traversal-only | Paired Kujo fd | 497.531 | 90.527 | 396.821 | 407.075 | 416.475 |
| linux-6.12 | traversal-only | Blood bfd | 509.776 | 96.796 | 407.657 | 412.772 | 414.413 |
| linux-6.12 | first | kujo find | 7.367 | 1.302 | 5.930 | 6.080 | 6.121 |
| linux-6.12 | first | Kujo fd | 7.049 | 1.177 | 5.659 | 5.843 | 6.166 |
| linux-6.12 | first | Paired kujo find | 7.562 | 1.315 | 5.884 | 6.237 | 6.284 |
| linux-6.12 | first | Paired Kujo fd | 7.173 | 1.246 | 5.823 | 5.982 | 6.287 |
| linux-6.12 | first | Blood bfd | 8.543 | 1.551 | 6.876 | 6.981 | 7.123 |
| linux-6.12 | startup | kujo find | 6.630 | 1.152 | 5.258 | 5.495 | 5.611 |
| linux-6.12 | startup | Kujo fd | 6.556 | 1.106 | 5.246 | 5.413 | 5.526 |
| linux-6.12 | startup | Paired kujo find | 7.013 | 1.187 | 5.560 | 5.806 | 6.086 |
| linux-6.12 | startup | Paired Kujo fd | 6.713 | 1.147 | 5.483 | 5.566 | 5.777 |
| linux-6.12 | startup | Blood bfd | 8.205 | 1.433 | 6.605 | 6.729 | 6.843 |
| kubernetes-v1.32.0 | default | kujo find | 430.080 | 75.841 | 346.246 | 353.909 | 364.547 |
| kubernetes-v1.32.0 | default | Kujo fd | 431.174 | 75.703 | 343.507 | 352.713 | 364.419 |
| kubernetes-v1.32.0 | default | Paired kujo find | 429.801 | 78.018 | 342.230 | 351.469 | 367.481 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 431.527 | 77.720 | 344.661 | 353.807 | 430.717 |
| kubernetes-v1.32.0 | default | Blood bfd | 423.649 | 78.681 | 340.226 | 344.725 | 355.618 |
| kubernetes-v1.32.0 | all | kujo find | 411.089 | 65.812 | 344.063 | 345.781 | 357.474 |
| kubernetes-v1.32.0 | all | Kujo fd | 415.292 | 66.180 | 341.652 | 350.332 | 354.371 |
| kubernetes-v1.32.0 | all | Paired kujo find | 410.839 | 65.357 | 334.117 | 345.832 | 382.725 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 409.527 | 64.615 | 332.669 | 344.912 | 358.212 |
| kubernetes-v1.32.0 | all | Blood bfd | 416.962 | 67.167 | 335.673 | 349.939 | 351.721 |
| kubernetes-v1.32.0 | extension | kujo find | 413.211 | 64.996 | 333.897 | 348.541 | 365.592 |
| kubernetes-v1.32.0 | extension | Kujo fd | 429.435 | 67.342 | 338.754 | 363.212 | 395.145 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 407.555 | 65.467 | 331.933 | 339.737 | 360.916 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 425.021 | 66.357 | 335.498 | 358.664 | 391.868 |
| kubernetes-v1.32.0 | extension | Blood bfd | 424.022 | 67.006 | 349.087 | 357.016 | 415.095 |
| kubernetes-v1.32.0 | regex | kujo find | 418.418 | 69.071 | 337.401 | 349.107 | 383.861 |
| kubernetes-v1.32.0 | regex | Kujo fd | 408.719 | 67.748 | 340.079 | 340.971 | 423.908 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 404.496 | 66.580 | 333.293 | 337.571 | 347.721 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 405.471 | 66.810 | 336.337 | 338.661 | 343.977 |
| kubernetes-v1.32.0 | regex | Blood bfd | 420.506 | 70.340 | 342.331 | 349.263 | 351.747 |
| kubernetes-v1.32.0 | metadata | kujo find | 455.758 | 115.693 | 332.410 | 338.940 | 354.129 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 451.693 | 116.834 | 333.974 | 336.636 | 345.524 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 451.123 | 116.090 | 333.763 | 335.033 | 338.736 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 451.652 | 116.823 | 333.731 | 335.367 | 345.358 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 458.492 | 120.271 | 331.989 | 337.222 | 370.342 |
| kubernetes-v1.32.0 | sorted | kujo find | 426.220 | 78.173 | 336.806 | 346.924 | 377.378 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 427.413 | 78.594 | 338.281 | 348.597 | 354.729 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 424.012 | 77.197 | 344.748 | 346.815 | 354.225 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 418.804 | 76.360 | 340.658 | 342.444 | 348.740 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 424.211 | 79.584 | 339.497 | 345.631 | 362.105 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 424.247 | 66.439 | 334.656 | 357.808 | 392.177 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 415.231 | 65.923 | 332.733 | 347.812 | 367.840 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 422.192 | 68.662 | 350.542 | 355.118 | 377.979 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 433.379 | 68.702 | 342.215 | 365.938 | 432.201 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 415.835 | 68.468 | 337.132 | 347.936 | 375.852 |
| kubernetes-v1.32.0 | first | kujo find | 7.978 | 1.480 | 6.142 | 6.533 | 6.632 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.311 | 1.389 | 5.821 | 5.932 | 6.396 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.440 | 1.589 | 6.446 | 6.851 | 7.132 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.737 | 1.481 | 6.132 | 6.229 | 6.442 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.389 | 1.865 | 7.324 | 7.516 | 7.930 |
| kubernetes-v1.32.0 | startup | kujo find | 7.059 | 1.303 | 5.518 | 5.692 | 6.048 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.744 | 1.327 | 5.349 | 5.427 | 6.732 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.344 | 1.454 | 5.759 | 5.896 | 6.252 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.286 | 1.348 | 5.749 | 5.944 | 6.571 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.388 | 1.689 | 6.596 | 6.790 | 6.868 |
| generated-wide-16384 | default | kujo find | 420.140 | 58.191 | 357.031 | 360.670 | 369.084 |
| generated-wide-16384 | default | Kujo fd | 415.428 | 57.568 | 354.777 | 356.924 | 371.208 |
| generated-wide-16384 | default | Paired kujo find | 429.098 | 61.325 | 364.112 | 367.622 | 383.159 |
| generated-wide-16384 | default | Paired Kujo fd | 420.050 | 59.146 | 357.824 | 360.904 | 367.614 |
| generated-wide-16384 | default | Blood bfd | 427.583 | 61.811 | 357.636 | 365.767 | 371.815 |
| generated-wide-16384 | all | kujo find | 392.832 | 58.437 | 328.582 | 333.637 | 363.911 |
| generated-wide-16384 | all | Kujo fd | 399.981 | 59.236 | 323.762 | 339.441 | 353.615 |
| generated-wide-16384 | all | Paired kujo find | 389.308 | 57.316 | 325.698 | 330.316 | 343.115 |
| generated-wide-16384 | all | Paired Kujo fd | 393.188 | 55.971 | 325.552 | 334.624 | 346.000 |
| generated-wide-16384 | all | Blood bfd | 385.850 | 58.060 | 324.829 | 328.260 | 351.838 |
| generated-wide-16384 | extension | kujo find | 391.015 | 57.015 | 325.607 | 332.491 | 351.944 |
| generated-wide-16384 | extension | Kujo fd | 399.330 | 57.636 | 324.011 | 342.992 | 346.177 |
| generated-wide-16384 | extension | Paired kujo find | 387.116 | 58.579 | 325.142 | 328.771 | 351.552 |
| generated-wide-16384 | extension | Paired Kujo fd | 384.292 | 56.289 | 326.719 | 328.079 | 356.096 |
| generated-wide-16384 | extension | Blood bfd | 398.840 | 59.136 | 325.951 | 337.197 | 351.915 |
| generated-wide-16384 | traversal-only | kujo find | 390.263 | 56.937 | 330.863 | 332.441 | 354.470 |
| generated-wide-16384 | traversal-only | Kujo fd | 386.007 | 56.873 | 325.596 | 328.813 | 350.904 |
| generated-wide-16384 | traversal-only | Paired kujo find | 385.672 | 57.021 | 324.913 | 328.655 | 353.650 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 408.126 | 57.202 | 329.119 | 350.924 | 363.497 |
| generated-wide-16384 | traversal-only | Blood bfd | 410.208 | 59.157 | 325.013 | 351.051 | 354.720 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.612 | 0.518 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.905 | 0.576 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.825 | 0.670 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.936 | 0.755 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.735 | 0.626 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.164 | 0.104 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.215 | 0.182 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.213 | 0.216 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.209 | 0.200 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.172 | 0.150 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.490 | 0.784 | 1.763 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.945 | 0.774 | 1.667 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.987 | 0.902 | 1.528 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.521 | 0.822 | 2.333 |
| source | bfd | cold | 8 | 7 | 30 | 1.504 | 0.880 | 2.073 |
| source | kujo | warm | 8 | 7 | 30 | 0.523 | 0.288 | 11.818 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.519 | 0.333 | 1.082 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.462 | 0.250 | 1.538 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.369 | 0.279 | 1.484 |
| source | bfd | warm | 8 | 7 | 30 | 0.489 | 0.317 | 1.288 |
| wide | kujo | cold | 1 | 0 | 8210 | 404.542 | 80.195 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 411.777 | 66.930 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 432.443 | 76.756 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 399.101 | 78.633 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 413.837 | 86.235 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 43.473 | 21.264 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 44.398 | 21.542 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 38.898 | 19.166 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 44.224 | 21.719 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 41.738 | 20.375 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 459.944 | 95.846 | 2.245 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 431.793 | 93.549 | 2.352 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 463.699 | 95.549 | 2.421 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 432.226 | 94.291 | 2.251 |
| wide | bfd | cold | 8 | 7 | 8198 | 434.544 | 94.291 | 4.482 |
| wide | kujo | warm | 8 | 7 | 8210 | 151.245 | 76.060 | 2.243 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 150.111 | 74.564 | 2.315 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 148.169 | 73.922 | 2.462 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 154.735 | 81.005 | 2.339 |
| wide | bfd | warm | 8 | 7 | 8198 | 150.750 | 74.844 | 3.166 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.537 | 3.309 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.458 | 2.723 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.204 | 3.404 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.824 | 3.296 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.391 | 3.328 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.483 | 0.558 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.256 | 0.599 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.463 | 0.399 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.475 | 0.383 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.208 | 0.233 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.870 | 3.358 | 1.729 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.918 | 3.544 | 1.699 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 2.067 | 3.360 | 1.729 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.500 | 3.175 | 1.593 |
| source-default | bfd | cold | 8 | 7 | 30 | 2.067 | 3.361 | 2.500 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.560 | 0.544 | 1.221 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.576 | 0.442 | 1.522 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.489 | 0.449 | 1.429 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.515 | 0.435 | 2.163 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.481 | 0.385 | 1.294 |
| generated-default | kujo | cold | 1 | 0 | 314 | 20.490 | 14.709 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 19.556 | 14.333 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 14.842 | 11.641 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 19.085 | 14.049 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 20.995 | 15.003 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.274 | 0.979 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.608 | 1.097 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.611 | 1.176 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.642 | 1.130 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.837 | 1.098 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 20.314 | 15.707 | 40.835 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 18.182 | 15.913 | 34.745 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 21.081 | 15.634 | 45.139 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 18.184 | 16.325 | 32.489 |
| generated-default | bfd | cold | 8 | 7 | 314 | 19.405 | 18.421 | 30.842 |
| generated-default | kujo | warm | 8 | 7 | 314 | 6.108 | 2.792 | 18.557 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.862 | 2.848 | 18.699 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.871 | 2.644 | 17.293 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.004 | 2.711 | 18.378 |
| generated-default | bfd | warm | 8 | 7 | 314 | 11.017 | 3.848 | 16.149 |
