Of 29 previous losses, 20 now win. 9 still lose and 11 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.006841 | 0.026625 | 0.029809 | 0.936000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.022000 | 0.001257 | 0.005728 | 2.585000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.042500 | 0.018845 | 0.039077 | 2.588000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.015125 | -0.007299 | -0.003425 | 0.556000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -0.827292 | 0.210950 | 0.114475 | 2.031000 | -4 | 0 | -968 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -0.808591 | 0.407305 | -0.129768 | 4.337000 | -6 | 0 | -1488 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.568648 | 0.015633 | 0.302608 | 4.292000 | -12 | 0 | -1840 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.460960 | 0.477289 | 0.091085 | 3.009000 | -9 | -3 | -984 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.056081 | -0.093919 | -0.076219 | 2.808000 | 9 | -3 | -816 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.285180 | 0.016465 | 0.217647 | 3.124000 | 5 | 1 | -1056 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.009829 | -0.332187 | -0.563977 | 5.670000 | -4 | 2 | -1336 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.360112 | -0.337789 | -0.581892 | 2.671000 | 8 | 2 | -840 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.226070 | 0.225367 | -0.225861 | 6.892000 | -5 | 0 | -976 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.534573 | 0.146112 | -0.027960 | 11.426000 | 17 | -2 | -1000 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.079181 | -0.245075 | -0.202038 | 22.405000 | 23 | 1 | -824 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.863664 | -0.949510 | -0.382894 | 21.664000 | 42 | 0 | -848 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 5.251013 | 0.089556 | -0.093806 | 365.514000 | -214 | -95 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 5.039045 | -0.275830 | -0.736943 | 366.081000 | -216 | -93 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | 0.118708 | -2.620726 | -0.580596 | 27.345000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | first | Kujo fd | 8 | -0.085021 | 0.054576 | 0.086337 | 0.667000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 9.923195 | -9.357924 | 3.688799 | 88.884000 | -19 | 0 | -2048 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.349713 | -11.906908 | -11.159469 | 82.083000 | -14 | 1 | -1848 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 25.168547 | -6.423590 | 0.410834 | 78.708000 | -4 | 0 | -960 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 8.396076 | -2.717028 | 0.594905 | 79.904000 | -8 | 0 | -1488 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.819544 | 3.859023 | 10.671506 | 83.788000 | -15 | 0 | -1872 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 10.332249 | -9.737640 | -1.282498 | 250.327000 | -16 | 0 | -1216 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 0.554505 | 1.536029 | 2.346824 | 102.348000 | -9 | 0 | -1496 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 11.576497 | 3.470127 | 2.861152 | 102.040000 | -15 | -1 | -1848 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 3.361906 | -4.778671 | -3.817597 | 77.841000 | -13 | 0 | -1352 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 5.095188 | -1.249337 | -4.177831 | 57.588000 | -6 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -2.303712 | 1.180081 | 1.320460 | 58.298000 | -13 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 19.261131 | -3.240270 | -0.518032 | 56.229000 | -3 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -12.318734 | 4.467503 | 0.867340 | 68.102000 | -4 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.247229 | 3.994658 | 2.509906 | 67.393000 | -9 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 3.574320 | -4.017594 | -8.201795 | 55.540000 | -6 | 0 | -1000 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -9.794022 | 3.850333 | 3.975536 | 58.494000 | -12 | 0 | -1352 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.348473 | -0.267432 | -0.913673 | 118.179000 | -13 | -11 | 1344 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.356177 | -1.035407 | -0.433111 | 117.149000 | -27 | -9 | 576 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.049426 | -3.184271 | -0.105060 | 102.466000 | -8 | 3 | -1360 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -3.863711 | 1.085203 | 2.887523 | 49.615000 | -3 | 0 | -960 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 10.708 | 2.031 | 8.600 | 8.700 | 8.819 |
| kujo-source | default | Kujo fd | 9.785 | 1.892 | 7.868 | 7.897 | 7.908 |
| kujo-source | default | Paired kujo find | 10.593 | 1.936 | 8.594 | 8.635 | 9.425 |
| kujo-source | default | Paired Kujo fd | 10.171 | 1.936 | 8.173 | 8.196 | 8.476 |
| kujo-source | default | Blood bfd | 10.497 | 2.046 | 8.432 | 8.451 | 8.505 |
| kujo-source | all | kujo find | 8.472 | 1.437 | 6.517 | 7.024 | 7.185 |
| kujo-source | all | Kujo fd | 8.167 | 1.381 | 5.838 | 6.786 | 7.210 |
| kujo-source | all | Paired kujo find | 8.002 | 1.454 | 6.423 | 6.548 | 7.258 |
| kujo-source | all | Paired Kujo fd | 7.744 | 1.396 | 6.062 | 6.348 | 6.730 |
| kujo-source | all | Blood bfd | 9.255 | 1.610 | 6.757 | 7.645 | 7.749 |
| kujo-source | extension | kujo find | 9.202 | 1.478 | 7.623 | 7.640 | 7.753 |
| kujo-source | extension | Kujo fd | 8.520 | 1.379 | 6.888 | 7.141 | 7.199 |
| kujo-source | extension | Paired kujo find | 8.806 | 1.487 | 7.264 | 7.319 | 7.490 |
| kujo-source | extension | Paired Kujo fd | 8.521 | 1.388 | 6.994 | 7.139 | 7.265 |
| kujo-source | extension | Blood bfd | 9.377 | 1.614 | 7.635 | 7.763 | 7.819 |
| kujo-source | regex | kujo find | 8.702 | 1.397 | 7.298 | 7.305 | 7.346 |
| kujo-source | regex | Kujo fd | 8.125 | 1.289 | 6.533 | 6.842 | 6.872 |
| kujo-source | regex | Paired kujo find | 8.804 | 1.470 | 7.207 | 7.412 | 7.427 |
| kujo-source | regex | Paired Kujo fd | 8.144 | 1.341 | 6.734 | 6.762 | 7.198 |
| kujo-source | regex | Blood bfd | 9.528 | 1.831 | 7.614 | 7.768 | 7.780 |
| kujo-source | metadata | kujo find | 9.235 | 1.801 | 7.391 | 7.430 | 7.434 |
| kujo-source | metadata | Kujo fd | 8.652 | 1.660 | 6.721 | 6.979 | 6.992 |
| kujo-source | metadata | Paired kujo find | 9.266 | 1.829 | 7.423 | 7.437 | 7.441 |
| kujo-source | metadata | Paired Kujo fd | 8.658 | 1.697 | 6.680 | 6.921 | 7.009 |
| kujo-source | metadata | Blood bfd | 9.694 | 1.933 | 7.473 | 7.714 | 7.761 |
| kujo-source | sorted | kujo find | 32.305 | 4.337 | 27.938 | 27.993 | 28.403 |
| kujo-source | sorted | Kujo fd | 31.913 | 4.292 | 27.619 | 27.666 | 27.678 |
| kujo-source | sorted | Paired kujo find | 32.435 | 4.486 | 27.750 | 27.808 | 28.282 |
| kujo-source | sorted | Paired Kujo fd | 31.610 | 4.373 | 27.174 | 27.232 | 27.920 |
| kujo-source | sorted | Blood bfd | 31.897 | 4.816 | 26.447 | 27.372 | 27.417 |
| kujo-source | traversal-only | kujo find | 8.953 | 1.415 | 7.410 | 7.553 | 7.981 |
| kujo-source | traversal-only | Kujo fd | 8.453 | 1.355 | 6.922 | 7.098 | 7.279 |
| kujo-source | traversal-only | Paired kujo find | 9.346 | 1.499 | 7.822 | 7.845 | 7.852 |
| kujo-source | traversal-only | Paired Kujo fd | 8.759 | 1.482 | 6.968 | 7.257 | 7.465 |
| kujo-source | traversal-only | Blood bfd | 9.386 | 1.698 | 7.546 | 7.604 | 7.864 |
| kujo-source | first | kujo find | 7.073 | 1.195 | 5.744 | 5.917 | 5.960 |
| kujo-source | first | Kujo fd | 6.706 | 1.146 | 5.421 | 5.560 | 5.826 |
| kujo-source | first | Paired kujo find | 7.144 | 1.313 | 5.814 | 5.880 | 5.890 |
| kujo-source | first | Paired Kujo fd | 6.704 | 1.128 | 5.542 | 5.573 | 5.576 |
| kujo-source | first | Blood bfd | 7.856 | 1.430 | 6.399 | 6.426 | 6.559 |
| kujo-source | startup | kujo find | 6.177 | 1.040 | 4.942 | 5.089 | 5.413 |
| kujo-source | startup | Kujo fd | 6.214 | 1.009 | 4.925 | 5.205 | 5.245 |
| kujo-source | startup | Paired kujo find | 6.364 | 1.070 | 5.199 | 5.283 | 5.359 |
| kujo-source | startup | Paired Kujo fd | 6.202 | 1.050 | 4.802 | 5.171 | 5.362 |
| kujo-source | startup | Blood bfd | 7.184 | 1.326 | 5.827 | 5.884 | 6.225 |
| generated-30000 | default | kujo find | 30.017 | 6.892 | 23.090 | 23.125 | 23.386 |
| generated-30000 | default | Kujo fd | 29.399 | 6.601 | 22.518 | 22.538 | 22.877 |
| generated-30000 | default | Paired kujo find | 30.243 | 7.141 | 23.069 | 23.127 | 23.161 |
| generated-30000 | default | Paired Kujo fd | 29.315 | 6.719 | 22.496 | 22.603 | 22.700 |
| generated-30000 | default | Blood bfd | 29.792 | 6.799 | 22.680 | 22.987 | 22.993 |
| generated-30000 | all | kujo find | 52.717 | 13.966 | 38.360 | 38.731 | 38.751 |
| generated-30000 | all | Kujo fd | 52.911 | 14.501 | 38.410 | 38.738 | 38.788 |
| generated-30000 | all | Paired kujo find | 52.879 | 14.108 | 38.552 | 38.771 | 38.966 |
| generated-30000 | all | Paired Kujo fd | 52.413 | 14.321 | 37.971 | 38.270 | 38.395 |
| generated-30000 | all | Blood bfd | 54.301 | 15.073 | 39.226 | 39.392 | 39.638 |
| generated-30000 | extension | kujo find | 53.065 | 14.203 | 38.776 | 38.874 | 39.053 |
| generated-30000 | extension | Kujo fd | 52.628 | 13.864 | 38.341 | 38.438 | 38.764 |
| generated-30000 | extension | Paired kujo find | 52.733 | 13.666 | 38.879 | 38.896 | 39.090 |
| generated-30000 | extension | Paired Kujo fd | 52.588 | 14.053 | 38.416 | 38.535 | 39.142 |
| generated-30000 | extension | Blood bfd | 53.588 | 14.270 | 39.164 | 39.289 | 39.327 |
| generated-30000 | regex | kujo find | 52.474 | 13.980 | 38.465 | 38.616 | 39.007 |
| generated-30000 | regex | Kujo fd | 51.579 | 13.375 | 38.140 | 38.412 | 38.444 |
| generated-30000 | regex | Paired kujo find | 52.509 | 13.609 | 38.680 | 38.877 | 38.900 |
| generated-30000 | regex | Paired Kujo fd | 53.353 | 14.363 | 38.169 | 38.868 | 39.567 |
| generated-30000 | regex | Blood bfd | 54.540 | 15.726 | 38.814 | 39.401 | 39.457 |
| generated-30000 | metadata | kujo find | 118.004 | 78.855 | 39.149 | 39.236 | 39.246 |
| generated-30000 | metadata | Kujo fd | 115.545 | 77.107 | 38.438 | 38.438 | 43.914 |
| generated-30000 | metadata | Paired kujo find | 116.635 | 77.710 | 38.925 | 38.931 | 38.982 |
| generated-30000 | metadata | Paired Kujo fd | 117.248 | 78.615 | 38.633 | 39.047 | 39.075 |
| generated-30000 | metadata | Blood bfd | 120.300 | 80.573 | 39.391 | 39.531 | 39.727 |
| generated-30000 | sorted | kujo find | 75.519 | 22.241 | 52.398 | 52.534 | 53.333 |
| generated-30000 | sorted | Kujo fd | 74.860 | 22.549 | 52.287 | 52.991 | 54.931 |
| generated-30000 | sorted | Paired kujo find | 76.788 | 22.831 | 53.614 | 53.769 | 54.290 |
| generated-30000 | sorted | Paired Kujo fd | 76.081 | 22.772 | 52.380 | 53.481 | 54.844 |
| generated-30000 | sorted | Blood bfd | 77.049 | 23.932 | 52.648 | 53.117 | 55.670 |
| generated-30000 | traversal-only | kujo find | 51.841 | 13.144 | 38.697 | 38.773 | 38.860 |
| generated-30000 | traversal-only | Kujo fd | 51.653 | 13.137 | 38.516 | 38.576 | 38.599 |
| generated-30000 | traversal-only | Paired kujo find | 53.358 | 13.753 | 39.348 | 39.577 | 39.605 |
| generated-30000 | traversal-only | Paired Kujo fd | 52.141 | 13.263 | 38.722 | 38.878 | 39.180 |
| generated-30000 | traversal-only | Blood bfd | 53.991 | 14.722 | 39.269 | 39.329 | 40.301 |
| generated-30000 | first | kujo find | 7.034 | 1.115 | 5.395 | 5.895 | 5.919 |
| generated-30000 | first | Kujo fd | 6.634 | 1.106 | 5.501 | 5.528 | 5.718 |
| generated-30000 | first | Paired kujo find | 7.070 | 1.224 | 5.720 | 5.820 | 5.859 |
| generated-30000 | first | Paired Kujo fd | 6.760 | 1.150 | 5.535 | 5.610 | 5.767 |
| generated-30000 | first | Blood bfd | 7.855 | 1.322 | 6.520 | 6.533 | 6.543 |
| generated-30000 | startup | kujo find | 6.391 | 0.985 | 5.345 | 5.400 | 5.761 |
| generated-30000 | startup | Kujo fd | 6.093 | 0.992 | 5.099 | 5.108 | 5.180 |
| generated-30000 | startup | Paired kujo find | 6.456 | 1.061 | 5.283 | 5.395 | 5.736 |
| generated-30000 | startup | Paired Kujo fd | 6.263 | 1.058 | 5.196 | 5.218 | 5.266 |
| generated-30000 | startup | Blood bfd | 7.309 | 1.261 | 5.913 | 6.012 | 6.114 |
| linux-6.12 | default | kujo find | 471.308 | 89.708 | 379.382 | 384.404 | 389.764 |
| linux-6.12 | default | Kujo fd | 474.880 | 88.884 | 383.982 | 386.603 | 393.331 |
| linux-6.12 | default | Paired kujo find | 477.977 | 89.498 | 381.463 | 388.839 | 398.534 |
| linux-6.12 | default | Paired Kujo fd | 471.192 | 87.057 | 382.024 | 384.054 | 389.419 |
| linux-6.12 | default | Blood bfd | 484.238 | 91.955 | 383.785 | 391.263 | 395.031 |
| linux-6.12 | all | kujo find | 469.735 | 84.225 | 381.429 | 385.510 | 392.952 |
| linux-6.12 | all | Kujo fd | 465.369 | 82.083 | 380.836 | 383.286 | 387.601 |
| linux-6.12 | all | Paired kujo find | 466.612 | 82.537 | 381.272 | 384.075 | 387.855 |
| linux-6.12 | all | Paired Kujo fd | 476.529 | 85.915 | 381.006 | 390.614 | 390.862 |
| linux-6.12 | all | Blood bfd | 477.276 | 88.160 | 380.798 | 389.045 | 390.952 |
| linux-6.12 | extension | kujo find | 460.173 | 78.708 | 381.465 | 381.813 | 394.379 |
| linux-6.12 | extension | Kujo fd | 461.049 | 78.304 | 381.486 | 383.327 | 386.269 |
| linux-6.12 | extension | Paired kujo find | 459.762 | 78.007 | 381.162 | 381.755 | 382.191 |
| linux-6.12 | extension | Paired Kujo fd | 460.384 | 79.091 | 380.658 | 381.234 | 382.279 |
| linux-6.12 | extension | Blood bfd | 466.597 | 82.058 | 381.952 | 383.736 | 388.600 |
| linux-6.12 | regex | kujo find | 467.426 | 79.904 | 380.664 | 387.522 | 392.820 |
| linux-6.12 | regex | Kujo fd | 474.003 | 83.788 | 380.069 | 390.215 | 394.069 |
| linux-6.12 | regex | Paired kujo find | 466.832 | 80.731 | 382.501 | 386.101 | 395.169 |
| linux-6.12 | regex | Paired Kujo fd | 463.331 | 80.004 | 380.686 | 383.327 | 393.472 |
| linux-6.12 | regex | Blood bfd | 470.144 | 84.999 | 381.577 | 384.543 | 398.673 |
| linux-6.12 | metadata | kujo find | 634.672 | 250.327 | 381.667 | 383.965 | 386.865 |
| linux-6.12 | metadata | Kujo fd | 630.207 | 248.314 | 381.327 | 381.805 | 385.151 |
| linux-6.12 | metadata | Paired kujo find | 635.954 | 251.008 | 383.669 | 385.588 | 387.745 |
| linux-6.12 | metadata | Paired Kujo fd | 634.734 | 250.466 | 382.817 | 383.764 | 388.002 |
| linux-6.12 | metadata | Blood bfd | 644.410 | 258.790 | 383.026 | 384.781 | 385.620 |
| linux-6.12 | sorted | kujo find | 500.108 | 102.348 | 393.708 | 394.524 | 403.974 |
| linux-6.12 | sorted | Kujo fd | 502.042 | 102.040 | 389.156 | 400.002 | 406.853 |
| linux-6.12 | sorted | Paired kujo find | 497.761 | 99.277 | 392.549 | 398.484 | 407.980 |
| linux-6.12 | sorted | Paired Kujo fd | 499.181 | 100.653 | 391.414 | 398.202 | 402.538 |
| linux-6.12 | sorted | Blood bfd | 498.572 | 105.516 | 392.130 | 393.364 | 400.354 |
| linux-6.12 | traversal-only | kujo find | 459.451 | 77.675 | 381.317 | 381.776 | 389.283 |
| linux-6.12 | traversal-only | Kujo fd | 459.298 | 77.841 | 380.540 | 382.126 | 394.504 |
| linux-6.12 | traversal-only | Paired kujo find | 459.970 | 78.803 | 380.805 | 382.260 | 389.045 |
| linux-6.12 | traversal-only | Paired Kujo fd | 463.116 | 79.353 | 380.460 | 383.763 | 389.456 |
| linux-6.12 | traversal-only | Blood bfd | 464.077 | 82.363 | 381.209 | 381.652 | 382.544 |
| linux-6.12 | first | kujo find | 7.018 | 1.172 | 5.790 | 5.846 | 5.994 |
| linux-6.12 | first | Kujo fd | 6.730 | 1.077 | 5.599 | 5.639 | 5.931 |
| linux-6.12 | first | Paired kujo find | 7.225 | 1.220 | 5.855 | 6.003 | 6.119 |
| linux-6.12 | first | Paired Kujo fd | 6.750 | 1.119 | 5.340 | 5.631 | 5.657 |
| linux-6.12 | first | Blood bfd | 7.911 | 1.368 | 6.374 | 6.579 | 6.681 |
| linux-6.12 | startup | kujo find | 6.306 | 0.993 | 5.230 | 5.322 | 5.547 |
| linux-6.12 | startup | Kujo fd | 6.161 | 0.990 | 5.123 | 5.171 | 5.508 |
| linux-6.12 | startup | Paired kujo find | 6.464 | 1.060 | 5.366 | 5.404 | 5.439 |
| linux-6.12 | startup | Paired Kujo fd | 6.433 | 1.042 | 5.076 | 5.414 | 5.597 |
| linux-6.12 | startup | Blood bfd | 7.346 | 1.225 | 6.053 | 6.120 | 6.227 |
| kubernetes-v1.32.0 | default | kujo find | 396.072 | 68.584 | 325.454 | 328.451 | 329.755 |
| kubernetes-v1.32.0 | default | Kujo fd | 389.183 | 66.552 | 320.180 | 322.314 | 323.070 |
| kubernetes-v1.32.0 | default | Paired kujo find | 389.905 | 68.042 | 320.453 | 323.020 | 335.537 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 391.177 | 67.617 | 319.644 | 323.560 | 327.931 |
| kubernetes-v1.32.0 | default | Blood bfd | 398.528 | 71.730 | 318.231 | 325.585 | 332.773 |
| kubernetes-v1.32.0 | all | kujo find | 370.820 | 57.588 | 309.949 | 313.841 | 320.520 |
| kubernetes-v1.32.0 | all | Kujo fd | 373.250 | 58.298 | 312.802 | 315.567 | 320.479 |
| kubernetes-v1.32.0 | all | Paired kujo find | 374.998 | 59.973 | 310.271 | 315.181 | 323.999 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 371.929 | 58.224 | 309.747 | 313.705 | 316.952 |
| kubernetes-v1.32.0 | all | Blood bfd | 372.069 | 59.332 | 311.368 | 312.931 | 325.951 |
| kubernetes-v1.32.0 | extension | kujo find | 368.074 | 56.229 | 310.287 | 311.936 | 321.119 |
| kubernetes-v1.32.0 | extension | Kujo fd | 366.698 | 56.057 | 309.427 | 310.641 | 317.156 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 368.592 | 57.040 | 310.917 | 311.552 | 332.421 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 374.522 | 58.414 | 313.304 | 316.357 | 318.959 |
| kubernetes-v1.32.0 | extension | Blood bfd | 371.315 | 58.218 | 311.550 | 313.097 | 321.325 |
| kubernetes-v1.32.0 | regex | kujo find | 375.575 | 58.778 | 310.652 | 316.703 | 320.309 |
| kubernetes-v1.32.0 | regex | Kujo fd | 374.343 | 57.891 | 312.432 | 316.452 | 318.715 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 370.684 | 57.428 | 308.900 | 313.809 | 314.320 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 368.175 | 57.129 | 309.865 | 311.046 | 316.365 |
| kubernetes-v1.32.0 | regex | Blood bfd | 377.483 | 61.297 | 311.297 | 316.186 | 326.055 |
| kubernetes-v1.32.0 | metadata | kujo find | 417.657 | 104.021 | 310.114 | 313.636 | 315.315 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 414.517 | 102.963 | 310.389 | 311.257 | 311.827 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 414.066 | 102.906 | 310.805 | 311.592 | 312.940 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 415.323 | 104.224 | 309.314 | 311.351 | 312.739 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 418.009 | 105.633 | 310.947 | 312.289 | 315.433 |
| kubernetes-v1.32.0 | sorted | kujo find | 389.893 | 68.102 | 320.864 | 321.691 | 325.789 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 389.420 | 67.393 | 316.958 | 322.027 | 330.137 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 389.025 | 67.180 | 317.286 | 320.798 | 323.775 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 386.910 | 67.556 | 316.623 | 319.354 | 323.038 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 385.425 | 67.251 | 318.174 | 319.363 | 322.565 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 365.858 | 55.540 | 309.606 | 310.371 | 314.368 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 373.726 | 58.494 | 309.618 | 315.077 | 315.958 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 374.060 | 58.602 | 311.437 | 315.362 | 326.582 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 369.751 | 57.513 | 310.185 | 312.238 | 319.695 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 369.876 | 57.688 | 310.899 | 312.264 | 315.908 |
| kubernetes-v1.32.0 | first | kujo find | 7.229 | 1.209 | 5.892 | 6.003 | 6.027 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.962 | 1.154 | 5.582 | 5.755 | 6.325 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.359 | 1.268 | 6.008 | 6.137 | 6.264 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.029 | 1.204 | 5.677 | 5.794 | 6.032 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.066 | 1.433 | 6.476 | 6.650 | 6.845 |
| kubernetes-v1.32.0 | startup | kujo find | 6.431 | 1.033 | 5.266 | 5.406 | 5.575 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.294 | 1.034 | 5.065 | 5.251 | 5.463 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.670 | 1.096 | 5.476 | 5.551 | 6.099 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.501 | 1.069 | 5.114 | 5.470 | 5.500 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.337 | 1.265 | 5.940 | 6.076 | 6.367 |
| generated-wide-16384 | default | kujo find | 369.619 | 49.455 | 22.803 | 320.164 | 330.571 |
| generated-wide-16384 | default | Kujo fd | 372.764 | 50.849 | 316.697 | 322.414 | 329.680 |
| generated-wide-16384 | default | Paired kujo find | 370.262 | 49.561 | 318.749 | 320.429 | 326.487 |
| generated-wide-16384 | default | Paired Kujo fd | 368.324 | 48.790 | 318.364 | 319.599 | 325.616 |
| generated-wide-16384 | default | Blood bfd | 375.208 | 52.242 | 319.522 | 322.966 | 327.657 |
| generated-wide-16384 | all | kujo find | 371.272 | 49.101 | 320.359 | 322.005 | 323.819 |
| generated-wide-16384 | all | Kujo fd | 372.593 | 49.500 | 317.775 | 322.975 | 324.230 |
| generated-wide-16384 | all | Paired kujo find | 371.625 | 49.704 | 318.307 | 321.921 | 327.357 |
| generated-wide-16384 | all | Paired Kujo fd | 370.122 | 48.989 | 317.648 | 321.133 | 326.544 |
| generated-wide-16384 | all | Blood bfd | 373.359 | 50.433 | 317.451 | 322.390 | 323.943 |
| generated-wide-16384 | extension | kujo find | 370.396 | 49.615 | 319.854 | 320.781 | 325.332 |
| generated-wide-16384 | extension | Kujo fd | 367.659 | 48.271 | 317.677 | 319.839 | 329.122 |
| generated-wide-16384 | extension | Paired kujo find | 367.509 | 49.107 | 317.817 | 318.402 | 326.640 |
| generated-wide-16384 | extension | Paired Kujo fd | 372.709 | 49.936 | 317.617 | 322.941 | 327.571 |
| generated-wide-16384 | extension | Blood bfd | 369.311 | 49.708 | 317.252 | 319.603 | 331.665 |
| generated-wide-16384 | traversal-only | kujo find | 369.085 | 48.899 | 318.138 | 320.776 | 325.641 |
| generated-wide-16384 | traversal-only | Kujo fd | 368.340 | 49.447 | 317.312 | 319.477 | 325.294 |
| generated-wide-16384 | traversal-only | Paired kujo find | 375.041 | 51.320 | 318.398 | 323.721 | 325.500 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 371.287 | 49.254 | 318.033 | 322.033 | 326.308 |
| generated-wide-16384 | traversal-only | Blood bfd | 372.439 | 50.229 | 317.222 | 322.210 | 323.577 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.765 | 0.507 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.980 | 0.613 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.619 | 0.471 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.746 | 0.493 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.771 | 0.521 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.177 | 0.129 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.271 | 0.202 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.185 | 0.151 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.181 | 0.137 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.209 | 0.106 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.920 | 0.629 | 1.576 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.816 | 0.763 | 1.585 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.607 | 0.817 | 1.726 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.816 | 0.702 | 1.155 |
| source | bfd | cold | 8 | 7 | 30 | 1.539 | 0.803 | 2.431 |
| source | kujo | warm | 8 | 7 | 30 | 0.322 | 0.188 | 9.004 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.472 | 0.298 | 1.521 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.380 | 0.250 | 1.335 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.535 | 0.289 | 1.076 |
| source | bfd | warm | 8 | 7 | 30 | 0.421 | 0.266 | 1.285 |
| wide | kujo | cold | 1 | 0 | 8210 | 378.111 | 66.217 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 399.874 | 76.069 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 440.984 | 94.113 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 381.980 | 67.544 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 403.358 | 78.216 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 37.455 | 18.610 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 37.084 | 18.242 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 40.706 | 19.807 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 41.654 | 20.760 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 39.192 | 19.407 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 416.928 | 81.385 | 2.448 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 417.803 | 80.697 | 2.914 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 417.560 | 82.414 | 2.417 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 416.463 | 80.768 | 1.934 |
| wide | bfd | cold | 8 | 7 | 8198 | 415.316 | 80.938 | 3.992 |
| wide | kujo | warm | 8 | 7 | 8210 | 144.599 | 72.135 | 1.758 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 145.075 | 73.376 | 2.135 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 142.285 | 71.447 | 1.668 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 143.625 | 71.367 | 4.694 |
| wide | bfd | warm | 8 | 7 | 8198 | 146.419 | 72.303 | 2.298 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.705 | 3.362 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.882 | 3.166 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.759 | 3.227 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.506 | 3.055 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.240 | 3.388 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.430 | 0.382 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.284 | 0.261 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.221 | 0.280 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.404 | 0.439 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.233 | 0.257 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.968 | 3.193 | 2.076 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.717 | 3.330 | 2.161 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.517 | 3.361 | 2.038 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.810 | 3.285 | 2.287 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.475 | 3.223 | 4.748 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.393 | 0.389 | 2.098 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.384 | 0.340 | 1.513 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.464 | 0.414 | 1.241 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.498 | 0.445 | 1.168 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.449 | 0.314 | 1.330 |
| generated-default | kujo | cold | 1 | 0 | 314 | 14.977 | 9.999 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 11.848 | 8.169 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 18.583 | 12.837 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 12.116 | 8.202 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 17.953 | 12.389 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.365 | 0.980 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.469 | 0.994 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.393 | 1.008 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.283 | 0.903 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.585 | 1.007 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 17.162 | 12.991 | 30.714 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 16.363 | 13.388 | 30.927 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 16.765 | 13.195 | 33.233 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 16.628 | 13.019 | 29.976 |
| generated-default | bfd | cold | 8 | 7 | 314 | 17.168 | 13.952 | 48.771 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.791 | 2.648 | 18.283 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.822 | 2.577 | 17.512 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.892 | 2.613 | 17.470 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.803 | 2.575 | 17.510 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.717 | 2.510 | 15.795 |
