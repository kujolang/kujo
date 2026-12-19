Of 24 previous losses, 19 now win. 5 still lose and 21 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.001530 | -0.006680 | 0.931000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.036378 | 0.001527 | 0.710000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | -0.318620 | -0.071717 | 4.929000 | -7 | 0 | -1488 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -0.436642 | -0.104186 | 4.793000 | -14 | 0 | -1848 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | -0.292167 | -0.442577 | 3.570000 | -6 | -2 | -1000 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | -0.607706 | 0.772729 | 1.086677 | 3.382000 | -12 | 1 | -1496 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | 0.104252 | 0.216972 | 6.017000 | 9 | -1 | -1320 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.226530 | 0.232512 | -0.050557 | 5.905000 | -4 | -2 | -1800 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -1.774392 | 0.870155 | 2.180118 | 15.552000 | -8 | 0 | -1496 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -2.515478 | 1.090434 | 3.354047 | 15.572000 | -7 | 0 | -1472 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | -4.323021 | 0.381747 | 2.261263 | 15.482000 | -15 | 0 | -1872 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -5.093819 | -2.518160 | 25.269000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -8.894012 | 0.119679 | 14.790000 | -15 | 0 | -1872 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | 0.004274 | 0.533134 | 25.843000 | 37 | -5 | -1336 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | -0.283103 | -0.128646 | 23.615000 | 24 | 16 | -1080 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | -1.287828 | 0.608834 | 1.410862 | 23.962000 | 34 | -6 | -1352 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | -0.932412 | 39.952567 | 379.280000 | -98 | -61 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | -0.192368 | 122.066237 | 384.214000 | -84 | -58 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 1 | -0.020406 | 0.005816 | 0.029595 | 0.579000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.036322 | -0.006078 | 0.592000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 1 | -1.701734 | 4.670208 | 6.831125 | 20.792000 | 4 | -1 | 0 |
| Production warm | kubernetes-v1.32.0 | all | Kujo fd | 1 | -2.318431 | 2.130181 | -3.082961 | 20.735000 | 4 | -1 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | -4.135018 | 4.827544 | 89.544000 | -8 | 0 | -1496 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -3.182178 | 32.466536 | -25.093019 | 92.559000 | -5 | 0 | -1216 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -13.537515 | 1.327882 | -20.965033 | 92.256000 | -12 | 0 | -1600 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -9.317336 | -6.267704 | 89.545000 | -15 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | 10.002391 | 11.623906 | 67.284000 | -8 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | 1.011059 | 3.602429 | 66.642000 | -14 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -35.933268 | 4.203241 | 9.733548 | 65.524000 | -6 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -0.463645 | 10.315086 | 14.509511 | 65.512000 | -13 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -106.786839 | 6.750378 | -0.792917 | 114.166000 | -5 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -81.020736 | 4.904015 | 17.013793 | 114.456000 | -11 | 0 | -1576 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | -0.182738 | -2.567335 | 74.714000 | -6 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | 0.061851 | 7.183061 | 75.584000 | -12 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -27.590557 | 24.752476 | 13.932838 | 66.522000 | -8 | 0 | -1504 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -23.082079 | 13.666111 | 11.652973 | 67.060000 | -15 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | -0.047770 | 0.080720 | 122.880000 | -16 | 0 | 1344 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -1.773487 | 0.101273 | 123.855000 | -23 | 6 | 568 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -3.146327 | 1.054305 | 107.284000 | -32 | -5 | -1824 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -3.067468 | 0.171577 | 118.234000 | -52 | -10 | -1808 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -57.351821 | -30.987078 | 58.486000 | -19 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -3.560507 | 0.302075 | -2.202461 | 56.212000 | -14 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.967445 | 1.653946 | 7.865610 | 57.635000 | -13 | 0 | -1600 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -2.786190 | 9.566117 | -30.085702 | 56.800000 | -8 | 0 | -1504 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -3.692460 | 3.615361 | -6.273850 | 54.841000 | -15 | 0 | -1872 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.099 | 2.242 | 8.335 | 8.831 | 9.633 |
| kujo-source | default | Kujo fd | 10.887 | 2.162 | 8.222 | 8.684 | 8.946 |
| kujo-source | default | Paired kujo find | 11.561 | 2.345 | 8.914 | 9.211 | 9.440 |
| kujo-source | default | Paired Kujo fd | 10.799 | 2.152 | 8.466 | 8.647 | 8.989 |
| kujo-source | default | Blood bfd | 12.019 | 2.423 | 9.566 | 9.596 | 10.181 |
| kujo-source | all | kujo find | 8.741 | 1.663 | 6.395 | 7.128 | 7.409 |
| kujo-source | all | Kujo fd | 8.246 | 1.561 | 6.685 | 6.748 | 6.924 |
| kujo-source | all | Paired kujo find | 7.610 | 1.722 | 5.843 | 5.919 | 7.422 |
| kujo-source | all | Paired Kujo fd | 8.517 | 1.583 | 5.763 | 6.903 | 7.023 |
| kujo-source | all | Blood bfd | 9.939 | 1.956 | 6.938 | 7.983 | 8.061 |
| kujo-source | extension | kujo find | 9.452 | 1.710 | 7.569 | 7.651 | 14.213 |
| kujo-source | extension | Kujo fd | 8.619 | 1.577 | 6.426 | 7.034 | 7.166 |
| kujo-source | extension | Paired kujo find | 9.497 | 1.755 | 7.677 | 7.718 | 8.160 |
| kujo-source | extension | Paired Kujo fd | 8.774 | 1.641 | 7.037 | 7.107 | 7.924 |
| kujo-source | extension | Blood bfd | 10.028 | 1.899 | 8.085 | 8.129 | 8.583 |
| kujo-source | regex | kujo find | 9.433 | 1.623 | 6.664 | 7.742 | 8.375 |
| kujo-source | regex | Kujo fd | 8.626 | 1.455 | 6.834 | 7.171 | 7.988 |
| kujo-source | regex | Paired kujo find | 9.604 | 1.710 | 7.278 | 7.942 | 7.960 |
| kujo-source | regex | Paired Kujo fd | 8.795 | 1.474 | 6.973 | 7.308 | 7.589 |
| kujo-source | regex | Blood bfd | 10.519 | 2.039 | 8.204 | 8.468 | 8.605 |
| kujo-source | metadata | kujo find | 9.627 | 1.976 | 7.517 | 7.691 | 8.249 |
| kujo-source | metadata | Kujo fd | 9.300 | 1.894 | 6.422 | 7.397 | 7.655 |
| kujo-source | metadata | Paired kujo find | 9.935 | 2.051 | 7.834 | 7.930 | 7.936 |
| kujo-source | metadata | Paired Kujo fd | 9.062 | 2.000 | 6.660 | 7.062 | 7.957 |
| kujo-source | metadata | Blood bfd | 10.306 | 2.209 | 7.952 | 8.084 | 8.143 |
| kujo-source | sorted | kujo find | 32.066 | 4.929 | 26.898 | 27.304 | 27.423 |
| kujo-source | sorted | Kujo fd | 31.948 | 4.793 | 27.109 | 27.155 | 27.280 |
| kujo-source | sorted | Paired kujo find | 32.138 | 5.063 | 26.006 | 27.030 | 27.764 |
| kujo-source | sorted | Paired Kujo fd | 32.052 | 4.912 | 26.983 | 27.028 | 27.790 |
| kujo-source | sorted | Blood bfd | 32.385 | 5.429 | 25.673 | 26.882 | 27.107 |
| kujo-source | traversal-only | kujo find | 8.999 | 1.537 | 7.366 | 7.408 | 8.226 |
| kujo-source | traversal-only | Kujo fd | 8.415 | 1.429 | 6.857 | 6.932 | 7.020 |
| kujo-source | traversal-only | Paired kujo find | 9.988 | 1.585 | 7.524 | 8.382 | 8.569 |
| kujo-source | traversal-only | Paired Kujo fd | 8.566 | 1.498 | 6.985 | 7.093 | 7.380 |
| kujo-source | traversal-only | Blood bfd | 10.257 | 1.971 | 8.251 | 8.286 | 8.717 |
| kujo-source | first | kujo find | 7.411 | 1.318 | 6.093 | 6.157 | 6.499 |
| kujo-source | first | Kujo fd | 7.072 | 1.258 | 5.583 | 5.918 | 7.366 |
| kujo-source | first | Paired kujo find | 7.568 | 1.485 | 6.072 | 6.083 | 6.987 |
| kujo-source | first | Paired Kujo fd | 7.055 | 1.392 | 5.598 | 5.663 | 6.129 |
| kujo-source | first | Blood bfd | 8.587 | 1.717 | 6.750 | 6.870 | 6.984 |
| kujo-source | startup | kujo find | 6.988 | 1.191 | 5.373 | 5.793 | 5.867 |
| kujo-source | startup | Kujo fd | 6.498 | 1.144 | 4.180 | 5.374 | 5.667 |
| kujo-source | startup | Paired kujo find | 6.704 | 1.163 | 5.175 | 5.480 | 5.839 |
| kujo-source | startup | Paired Kujo fd | 6.599 | 1.171 | 5.324 | 5.419 | 5.677 |
| kujo-source | startup | Blood bfd | 7.872 | 1.477 | 6.273 | 6.395 | 7.374 |
| generated-30000 | default | kujo find | 33.758 | 7.877 | 25.708 | 25.866 | 26.592 |
| generated-30000 | default | Kujo fd | 32.772 | 7.428 | 25.241 | 25.427 | 25.446 |
| generated-30000 | default | Paired kujo find | 33.873 | 7.765 | 25.821 | 26.058 | 26.577 |
| generated-30000 | default | Paired Kujo fd | 33.975 | 7.605 | 25.354 | 26.370 | 27.757 |
| generated-30000 | default | Blood bfd | 34.832 | 8.163 | 26.568 | 26.741 | 28.279 |
| generated-30000 | all | kujo find | 62.626 | 15.552 | 44.346 | 47.074 | 49.357 |
| generated-30000 | all | Kujo fd | 60.814 | 15.187 | 43.680 | 45.627 | 48.129 |
| generated-30000 | all | Paired kujo find | 60.446 | 15.864 | 44.580 | 44.703 | 45.165 |
| generated-30000 | all | Paired Kujo fd | 59.738 | 15.552 | 43.978 | 44.010 | 44.580 |
| generated-30000 | all | Blood bfd | 61.756 | 16.644 | 44.808 | 45.112 | 50.084 |
| generated-30000 | extension | kujo find | 59.541 | 14.743 | 44.355 | 44.798 | 45.394 |
| generated-30000 | extension | Kujo fd | 59.931 | 15.304 | 44.041 | 44.627 | 45.995 |
| generated-30000 | extension | Paired kujo find | 62.937 | 15.328 | 44.608 | 47.609 | 48.450 |
| generated-30000 | extension | Paired Kujo fd | 60.448 | 15.189 | 44.497 | 45.286 | 47.379 |
| generated-30000 | extension | Blood bfd | 61.875 | 16.043 | 44.861 | 45.832 | 46.682 |
| generated-30000 | regex | kujo find | 63.134 | 15.572 | 47.007 | 47.562 | 48.041 |
| generated-30000 | regex | Kujo fd | 62.426 | 15.482 | 46.735 | 47.137 | 50.141 |
| generated-30000 | regex | Paired kujo find | 59.780 | 14.989 | 44.219 | 44.850 | 48.242 |
| generated-30000 | regex | Paired Kujo fd | 60.164 | 15.062 | 43.460 | 44.697 | 45.833 |
| generated-30000 | regex | Blood bfd | 62.044 | 16.710 | 45.334 | 45.401 | 45.567 |
| generated-30000 | metadata | kujo find | 131.512 | 85.022 | 44.743 | 45.919 | 47.829 |
| generated-30000 | metadata | Kujo fd | 135.078 | 86.284 | 46.107 | 46.714 | 50.084 |
| generated-30000 | metadata | Paired kujo find | 133.658 | 84.712 | 44.724 | 48.391 | 48.946 |
| generated-30000 | metadata | Paired Kujo fd | 134.320 | 86.200 | 44.288 | 48.120 | 48.973 |
| generated-30000 | metadata | Blood bfd | 136.895 | 87.920 | 47.769 | 48.975 | 50.017 |
| generated-30000 | sorted | kujo find | 84.491 | 25.737 | 55.197 | 58.666 | 58.754 |
| generated-30000 | sorted | Kujo fd | 82.876 | 25.269 | 55.764 | 57.607 | 59.782 |
| generated-30000 | sorted | Paired kujo find | 82.627 | 25.565 | 56.472 | 57.776 | 59.404 |
| generated-30000 | sorted | Paired Kujo fd | 85.394 | 25.824 | 57.948 | 58.924 | 61.489 |
| generated-30000 | sorted | Blood bfd | 87.970 | 27.068 | 59.401 | 60.902 | 61.897 |
| generated-30000 | traversal-only | kujo find | 60.729 | 14.866 | 45.372 | 45.713 | 47.196 |
| generated-30000 | traversal-only | Kujo fd | 59.404 | 14.790 | 43.779 | 44.771 | 48.159 |
| generated-30000 | traversal-only | Paired kujo find | 62.037 | 15.306 | 45.064 | 46.861 | 49.849 |
| generated-30000 | traversal-only | Paired Kujo fd | 59.284 | 14.533 | 44.217 | 44.751 | 45.740 |
| generated-30000 | traversal-only | Blood bfd | 68.298 | 16.827 | 49.892 | 51.416 | 62.758 |
| generated-30000 | first | kujo find | 7.535 | 1.323 | 6.171 | 6.259 | 6.412 |
| generated-30000 | first | Kujo fd | 6.735 | 1.222 | 5.497 | 5.513 | 5.603 |
| generated-30000 | first | Paired kujo find | 7.624 | 1.456 | 6.137 | 6.147 | 6.168 |
| generated-30000 | first | Paired Kujo fd | 7.081 | 1.275 | 5.711 | 5.806 | 5.834 |
| generated-30000 | first | Blood bfd | 8.326 | 1.542 | 6.769 | 6.784 | 7.184 |
| generated-30000 | startup | kujo find | 6.499 | 1.108 | 5.375 | 5.391 | 5.532 |
| generated-30000 | startup | Kujo fd | 6.356 | 1.180 | 5.165 | 5.175 | 5.976 |
| generated-30000 | startup | Paired kujo find | 6.617 | 1.227 | 5.291 | 5.439 | 5.476 |
| generated-30000 | startup | Paired Kujo fd | 6.557 | 1.203 | 5.343 | 5.401 | 5.403 |
| generated-30000 | startup | Blood bfd | 8.010 | 1.544 | 6.421 | 6.431 | 6.539 |
| linux-6.12 | default | kujo find | 485.624 | 94.166 | 388.902 | 394.240 | 410.626 |
| linux-6.12 | default | Kujo fd | 486.442 | 93.138 | 387.530 | 393.304 | 395.808 |
| linux-6.12 | default | Paired kujo find | 499.492 | 96.219 | 400.687 | 403.273 | 409.079 |
| linux-6.12 | default | Paired Kujo fd | 493.831 | 94.747 | 394.455 | 401.532 | 438.382 |
| linux-6.12 | default | Blood bfd | 511.755 | 99.681 | 402.935 | 411.922 | 433.337 |
| linux-6.12 | all | kujo find | 495.070 | 89.544 | 389.310 | 404.176 | 410.459 |
| linux-6.12 | all | Kujo fd | 492.912 | 89.254 | 387.628 | 403.628 | 427.686 |
| linux-6.12 | all | Paired kujo find | 490.243 | 92.452 | 388.712 | 397.791 | 474.994 |
| linux-6.12 | all | Paired Kujo fd | 503.067 | 92.453 | 387.877 | 410.614 | 426.454 |
| linux-6.12 | all | Blood bfd | 499.205 | 93.753 | 391.428 | 405.452 | 415.964 |
| linux-6.12 | extension | kujo find | 552.769 | 92.559 | 402.100 | 459.887 | 483.635 |
| linux-6.12 | extension | Kujo fd | 521.631 | 92.256 | 397.063 | 429.363 | 492.738 |
| linux-6.12 | extension | Paired kujo find | 577.862 | 94.893 | 398.958 | 482.453 | 575.398 |
| linux-6.12 | extension | Paired Kujo fd | 542.596 | 91.655 | 424.517 | 454.484 | 666.149 |
| linux-6.12 | extension | Blood bfd | 520.303 | 95.255 | 404.301 | 425.048 | 500.382 |
| linux-6.12 | regex | kujo find | 482.787 | 86.678 | 390.639 | 397.197 | 440.892 |
| linux-6.12 | regex | Kujo fd | 484.979 | 89.545 | 391.771 | 397.043 | 462.945 |
| linux-6.12 | regex | Paired kujo find | 492.691 | 86.799 | 391.123 | 403.241 | 408.434 |
| linux-6.12 | regex | Paired Kujo fd | 491.247 | 86.186 | 393.052 | 402.855 | 466.339 |
| linux-6.12 | regex | Blood bfd | 494.296 | 93.604 | 396.350 | 400.692 | 456.072 |
| linux-6.12 | metadata | kujo find | 671.803 | 270.639 | 389.696 | 401.164 | 449.717 |
| linux-6.12 | metadata | Kujo fd | 678.465 | 268.003 | 392.158 | 410.197 | 457.293 |
| linux-6.12 | metadata | Paired kujo find | 676.061 | 271.593 | 399.020 | 409.181 | 445.006 |
| linux-6.12 | metadata | Paired Kujo fd | 665.386 | 268.923 | 388.278 | 398.088 | 430.510 |
| linux-6.12 | metadata | Blood bfd | 706.482 | 279.951 | 393.594 | 426.419 | 476.450 |
| linux-6.12 | sorted | kujo find | 510.303 | 110.507 | 397.383 | 400.735 | 425.244 |
| linux-6.12 | sorted | Kujo fd | 519.881 | 112.090 | 400.502 | 407.277 | 415.989 |
| linux-6.12 | sorted | Paired kujo find | 513.137 | 111.434 | 399.933 | 401.703 | 459.970 |
| linux-6.12 | sorted | Paired Kujo fd | 524.815 | 113.448 | 406.635 | 413.627 | 465.951 |
| linux-6.12 | sorted | Blood bfd | 529.589 | 114.858 | 404.927 | 412.084 | 418.240 |
| linux-6.12 | traversal-only | kujo find | 480.377 | 86.964 | 390.855 | 392.929 | 415.242 |
| linux-6.12 | traversal-only | Kujo fd | 498.312 | 86.133 | 389.134 | 406.770 | 433.433 |
| linux-6.12 | traversal-only | Paired kujo find | 481.426 | 88.460 | 389.192 | 395.563 | 423.877 |
| linux-6.12 | traversal-only | Paired Kujo fd | 499.223 | 89.186 | 398.969 | 410.037 | 420.145 |
| linux-6.12 | traversal-only | Blood bfd | 501.303 | 92.492 | 403.467 | 408.811 | 455.468 |
| linux-6.12 | first | kujo find | 7.355 | 1.315 | 5.925 | 5.993 | 6.158 |
| linux-6.12 | first | Kujo fd | 6.794 | 1.270 | 5.407 | 5.503 | 5.956 |
| linux-6.12 | first | Paired kujo find | 7.571 | 1.419 | 5.837 | 6.187 | 6.254 |
| linux-6.12 | first | Paired Kujo fd | 7.120 | 1.348 | 5.634 | 5.768 | 5.806 |
| linux-6.12 | first | Blood bfd | 8.530 | 1.612 | 6.769 | 6.888 | 7.059 |
| linux-6.12 | startup | kujo find | 6.813 | 1.294 | 5.407 | 5.459 | 5.967 |
| linux-6.12 | startup | Kujo fd | 6.412 | 1.258 | 5.111 | 5.168 | 5.282 |
| linux-6.12 | startup | Paired kujo find | 6.733 | 1.321 | 5.246 | 5.466 | 5.619 |
| linux-6.12 | startup | Paired Kujo fd | 6.612 | 1.389 | 4.979 | 5.239 | 5.813 |
| linux-6.12 | startup | Blood bfd | 8.049 | 1.603 | 6.336 | 6.535 | 6.731 |
| kubernetes-v1.32.0 | default | kujo find | 407.886 | 74.629 | 326.723 | 331.701 | 338.532 |
| kubernetes-v1.32.0 | default | Kujo fd | 413.476 | 75.995 | 331.623 | 337.269 | 432.762 |
| kubernetes-v1.32.0 | default | Paired kujo find | 411.012 | 76.024 | 328.990 | 332.221 | 419.034 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 440.553 | 75.711 | 334.622 | 366.193 | 383.180 |
| kubernetes-v1.32.0 | default | Blood bfd | 420.130 | 79.357 | 324.003 | 340.773 | 420.226 |
| kubernetes-v1.32.0 | all | kujo find | 404.172 | 67.284 | 323.710 | 336.549 | 387.907 |
| kubernetes-v1.32.0 | all | Kujo fd | 395.181 | 66.642 | 324.236 | 328.539 | 386.335 |
| kubernetes-v1.32.0 | all | Paired kujo find | 392.548 | 66.280 | 322.888 | 323.916 | 335.446 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 391.578 | 65.700 | 320.680 | 325.270 | 339.395 |
| kubernetes-v1.32.0 | all | Blood bfd | 394.170 | 67.287 | 323.757 | 324.560 | 336.200 |
| kubernetes-v1.32.0 | extension | kujo find | 401.533 | 65.524 | 320.345 | 336.009 | 347.207 |
| kubernetes-v1.32.0 | extension | Kujo fd | 407.645 | 65.512 | 318.854 | 342.133 | 360.333 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 391.799 | 66.526 | 321.134 | 326.619 | 368.408 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 393.135 | 65.483 | 320.061 | 327.652 | 371.838 |
| kubernetes-v1.32.0 | extension | Blood bfd | 397.329 | 64.650 | 318.922 | 333.577 | 361.297 |
| kubernetes-v1.32.0 | regex | kujo find | 420.201 | 66.259 | 330.200 | 354.360 | 390.030 |
| kubernetes-v1.32.0 | regex | Kujo fd | 420.949 | 66.238 | 331.382 | 357.073 | 372.695 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 400.555 | 66.999 | 331.881 | 332.972 | 381.138 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 403.337 | 65.498 | 326.868 | 337.034 | 367.667 |
| kubernetes-v1.32.0 | regex | Blood bfd | 424.300 | 67.812 | 321.881 | 355.556 | 359.698 |
| kubernetes-v1.32.0 | metadata | kujo find | 458.131 | 114.166 | 317.648 | 344.558 | 354.533 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 456.284 | 114.456 | 321.470 | 341.828 | 364.842 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 458.924 | 114.862 | 331.817 | 343.526 | 352.379 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 439.271 | 114.800 | 319.031 | 322.478 | 348.349 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 451.380 | 119.571 | 321.694 | 331.809 | 350.772 |
| kubernetes-v1.32.0 | sorted | kujo find | 414.538 | 74.714 | 327.733 | 339.491 | 345.539 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 414.782 | 75.584 | 330.079 | 337.211 | 343.754 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 417.105 | 77.085 | 322.862 | 338.175 | 341.024 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 407.599 | 75.457 | 325.912 | 332.809 | 374.888 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 414.721 | 77.590 | 327.294 | 338.355 | 369.094 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 443.272 | 66.522 | 345.743 | 376.750 | 380.174 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 432.185 | 67.060 | 353.125 | 366.871 | 378.184 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 429.339 | 67.447 | 348.037 | 362.785 | 372.138 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 420.532 | 66.139 | 332.383 | 358.611 | 391.508 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 418.519 | 68.992 | 335.830 | 349.566 | 371.274 |
| kubernetes-v1.32.0 | first | kujo find | 7.470 | 1.381 | 6.009 | 6.117 | 6.216 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.244 | 1.282 | 5.502 | 5.941 | 6.899 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.746 | 1.420 | 6.037 | 6.324 | 6.468 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.033 | 1.342 | 5.643 | 5.733 | 6.136 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.693 | 1.614 | 6.773 | 7.039 | 7.137 |
| kubernetes-v1.32.0 | startup | kujo find | 6.664 | 1.254 | 5.399 | 5.458 | 5.565 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.545 | 1.192 | 5.118 | 5.370 | 5.485 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.904 | 1.266 | 5.583 | 5.604 | 5.711 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.656 | 1.234 | 5.287 | 5.381 | 5.573 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.109 | 1.511 | 5.649 | 6.579 | 6.656 |
| generated-wide-16384 | default | kujo find | 426.264 | 58.663 | 71.851 | 364.780 | 383.529 |
| generated-wide-16384 | default | Kujo fd | 417.302 | 58.486 | 354.662 | 358.816 | 416.013 |
| generated-wide-16384 | default | Paired kujo find | 458.637 | 60.631 | 352.378 | 398.033 | 439.787 |
| generated-wide-16384 | default | Paired Kujo fd | 448.289 | 58.479 | 335.573 | 390.910 | 410.843 |
| generated-wide-16384 | default | Blood bfd | 474.654 | 63.917 | 371.469 | 408.658 | 442.313 |
| generated-wide-16384 | all | kujo find | 402.765 | 55.597 | 336.275 | 349.416 | 362.391 |
| generated-wide-16384 | all | Kujo fd | 413.257 | 56.212 | 336.018 | 356.358 | 387.275 |
| generated-wide-16384 | all | Paired kujo find | 416.388 | 56.875 | 333.179 | 359.864 | 374.697 |
| generated-wide-16384 | all | Paired Kujo fd | 415.459 | 57.602 | 336.920 | 357.798 | 419.941 |
| generated-wide-16384 | all | Blood bfd | 412.954 | 58.529 | 343.357 | 355.783 | 382.709 |
| generated-wide-16384 | extension | kujo find | 405.530 | 57.526 | 339.771 | 347.017 | 443.820 |
| generated-wide-16384 | extension | Kujo fd | 427.967 | 57.635 | 342.555 | 370.332 | 386.689 |
| generated-wide-16384 | extension | Paired kujo find | 412.633 | 56.995 | 346.048 | 356.357 | 376.657 |
| generated-wide-16384 | extension | Paired Kujo fd | 420.102 | 57.958 | 338.319 | 361.248 | 394.998 |
| generated-wide-16384 | extension | Blood bfd | 426.313 | 58.431 | 343.065 | 368.401 | 413.299 |
| generated-wide-16384 | traversal-only | kujo find | 401.191 | 56.800 | 332.290 | 344.363 | 377.092 |
| generated-wide-16384 | traversal-only | Kujo fd | 395.240 | 54.841 | 334.405 | 340.037 | 348.609 |
| generated-wide-16384 | traversal-only | Paired kujo find | 431.277 | 56.846 | 337.985 | 378.022 | 398.693 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 401.514 | 54.242 | 338.207 | 345.935 | 384.588 |
| generated-wide-16384 | traversal-only | Blood bfd | 391.625 | 56.390 | 330.839 | 335.235 | 337.489 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.050 | 0.902 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.906 | 0.869 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.208 | 0.761 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.765 | 0.906 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.861 | 0.891 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.448 | 0.320 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.182 | 0.165 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.194 | 0.173 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.189 | 0.141 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.328 | 0.177 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.937 | 1.043 | 2.133 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.863 | 0.958 | 1.847 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.219 | 0.973 | 2.835 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.845 | 1.048 | 1.706 |
| source | bfd | cold | 8 | 7 | 30 | 1.775 | 1.268 | 2.490 |
| source | kujo | warm | 8 | 7 | 30 | 1.802 | 0.379 | 8.500 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.398 | 0.224 | 1.466 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.475 | 0.266 | 1.774 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.425 | 0.330 | 1.082 |
| source | bfd | warm | 8 | 7 | 30 | 0.492 | 0.303 | 1.359 |
| wide | kujo | cold | 1 | 0 | 8210 | 403.718 | 73.885 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 474.612 | 91.078 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 429.749 | 83.680 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 420.277 | 67.514 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 459.521 | 87.758 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 42.712 | 20.949 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 43.960 | 21.852 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 43.320 | 21.278 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 34.821 | 17.143 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 41.700 | 20.163 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 440.190 | 86.812 | 1.803 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 455.601 | 87.468 | 2.124 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 452.919 | 86.666 | 1.842 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 458.958 | 88.281 | 1.977 |
| wide | bfd | cold | 8 | 7 | 8198 | 451.974 | 86.743 | 4.616 |
| wide | kujo | warm | 8 | 7 | 8210 | 148.943 | 74.283 | 4.290 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 147.027 | 73.071 | 1.891 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 151.383 | 75.027 | 1.920 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 152.218 | 72.308 | 1.607 |
| wide | bfd | warm | 8 | 7 | 8198 | 148.734 | 75.453 | 3.718 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.799 | 3.790 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.879 | 3.996 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.388 | 3.301 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.085 | 3.950 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.064 | 3.838 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.226 | 0.258 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.553 | 0.409 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.350 | 0.346 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.421 | 0.354 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.201 | 0.218 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.738 | 3.920 | 2.847 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.844 | 4.232 | 1.806 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.753 | 3.982 | 2.685 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.839 | 4.349 | 1.753 |
| source-default | bfd | cold | 8 | 7 | 30 | 2.072 | 3.687 | 2.415 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.510 | 0.306 | 3.484 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.502 | 0.392 | 1.188 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.400 | 0.282 | 2.143 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.422 | 0.471 | 1.908 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.575 | 0.310 | 1.655 |
| generated-default | kujo | cold | 1 | 0 | 314 | 19.114 | 13.504 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 19.523 | 13.666 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 17.964 | 13.174 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 18.040 | 12.213 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 21.536 | 15.340 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.575 | 1.165 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.510 | 1.069 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.386 | 1.032 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.453 | 1.006 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.279 | 0.904 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 19.963 | 15.217 | 40.453 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 20.626 | 14.741 | 51.540 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 21.920 | 15.277 | 42.461 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 19.397 | 14.673 | 38.832 |
| generated-default | bfd | cold | 8 | 7 | 314 | 20.856 | 16.103 | 43.381 |
| generated-default | kujo | warm | 8 | 7 | 314 | 6.095 | 2.707 | 17.954 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.739 | 2.669 | 18.148 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.929 | 2.790 | 18.215 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.617 | 2.761 | 18.762 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.787 | 2.664 | 12.647 |
