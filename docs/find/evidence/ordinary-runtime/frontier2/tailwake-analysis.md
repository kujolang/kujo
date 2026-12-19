Of 27 previous losses, 17 now win. 10 still lose and 22 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | kujo find | 1 | 0.015852 | -0.016524 | 0.010485 | 0.569000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | first | kujo find | 1 | -0.033037 | 0.018914 | 0.044176 | 0.637000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.178993 | -0.334668 | -0.484206 | 1.990000 | -5 | 0 | -976 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.021021 | -0.146401 | -0.587791 | 5.113000 | -14 | 0 | -1848 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.444748 | -0.066305 | 0.215982 | 3.311000 | -12 | -3 | -1000 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -1.239641 | 0.304252 | 0.056109 | 6.828000 | -6 | 2 | -1368 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.054786 | -0.058164 | -0.499796 | 6.380000 | -20 | -2 | -1808 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.266510 | 0.188304 | 0.232879 | 2.891000 | -3 | -3 | -592 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.282329 | -0.944045 | -0.559850 | 8.239000 | -6 | 0 | -984 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -0.968686 | 2.063566 | 1.843630 | 15.618000 | -3 | 0 | -1184 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -0.433644 | 0.675444 | 0.961440 | 26.169000 | -6 | 0 | -1464 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -0.369186 | 1.866312 | 2.001918 | 25.701000 | -15 | 0 | -1856 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.501371 | 0.056706 | 0.026152 | 12.424000 | -15 | -4 | -1008 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.278634 | 0.347670 | 0.748738 | 25.142000 | 27 | -7 | -1112 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.260588 | -0.452906 | 0.111048 | 23.010000 | 39 | 1 | -600 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -0.682545 | 104.237680 | 120.904999 | 384.610000 | -118 | -57 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 0.202015 | 103.230298 | 119.856019 | 381.802000 | -149 | -83 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.741678 | 1.249009 | 0.744688 | 27.542000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.629903 | 0.052685 | 0.268111 | 27.445000 | 2 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.250546 | 1.547170 | 4.614526 | 19.306000 | 6 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.871696 | -1.431569 | 0.220186 | 36.154000 | -42 | -15 | 0 |
| Production warm | kubernetes-v1.32.0 | startup | kujo find | 8 | -0.007353 | 0.007526 | 0.013166 | 0.591000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -5.456428 | 1.100834 | 22.225666 | 95.940000 | -11 | 0 | -1568 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.877154 | 12.680629 | 26.591195 | 97.045000 | -20 | 0 | -2056 |
| Production cold | linux-6.12 | all | kujo find | 1 | 3.293697 | -4.769072 | 4.057601 | 90.867000 | -6 | 0 | -1464 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 3.216668 | -6.357952 | 7.107569 | 90.729000 | -15 | 0 | -1856 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -5.936673 | 28.581556 | 35.957002 | 90.258000 | -6 | 0 | -1480 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 1.727104 | 11.983592 | 7.524274 | 115.049000 | -5 | 0 | -1464 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -1.515145 | 3.687304 | 3.689817 | 112.223000 | -15 | 0 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.135545 | 0.254102 | 0.385020 | 145.721000 | -54 | -19 | -1112 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -0.847531 | 2.438873 | 0.927754 | 142.172000 | -73 | -21 | -600 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -6.945784 | 6.594069 | -14.518208 | 79.276000 | 6 | 0 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -3.129702 | 12.327043 | -67.663134 | 78.956000 | -3 | 0 | 584 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | -1.932445 | 21.724322 | 3.496064 | 66.053000 | -6 | 0 | -1464 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.708425 | 32.038030 | 11.861938 | 65.906000 | -15 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -2.367082 | 2.945775 | 8.002631 | 65.438000 | -3 | 0 | -1184 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -2.313666 | 2.751732 | 19.592676 | 68.060000 | -14 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 1.928244 | -18.180156 | 7.280120 | 67.492000 | -7 | 0 | -1480 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.226545 | 1.899044 | -13.485607 | 112.691000 | -3 | 0 | -1184 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 6.153514 | 1.457995 | 21.733521 | 66.638000 | -2 | 0 | -672 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 3.632279 | -18.191873 | -8.486605 | 65.820000 | -11 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -0.455351 | 0.557766 | -0.521807 | 128.142000 | -23 | 10 | 1336 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -1.145818 | 0.406387 | -0.465045 | 128.089000 | -47 | 11 | 560 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 6.471078 | -3.876531 | 3.005039 | 56.431000 | -10 | 0 | -1568 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 0.799775 | -6.502294 | -1.301621 | 55.841000 | -19 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 9.942311 | -1.036176 | 0.343636 | 57.055000 | -6 | 0 | -1464 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.833713 | 2.298776 | 5.818952 | 55.706000 | -14 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 0.339569 | -2.386566 | -5.603158 | 54.911000 | -3 | 0 | -1184 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.398973 | -4.116634 | -4.474085 | 53.615000 | -11 | 0 | -1088 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 12.192 | 1.990 | 10.192 | 10.202 | 11.108 |
| kujo-source | default | Kujo fd | 11.878 | 1.877 | 9.873 | 9.980 | 10.001 |
| kujo-source | default | Paired kujo find | 12.676 | 2.002 | 10.570 | 10.671 | 10.848 |
| kujo-source | default | Paired Kujo fd | 12.292 | 1.943 | 10.228 | 10.244 | 11.964 |
| kujo-source | default | Blood bfd | 12.527 | 2.191 | 10.286 | 10.293 | 10.356 |
| kujo-source | all | kujo find | 9.138 | 1.496 | 7.014 | 7.580 | 8.294 |
| kujo-source | all | Kujo fd | 8.368 | 1.421 | 6.723 | 6.889 | 7.662 |
| kujo-source | all | Paired kujo find | 8.771 | 1.523 | 7.213 | 7.248 | 7.481 |
| kujo-source | all | Paired Kujo fd | 8.231 | 1.424 | 6.746 | 6.807 | 7.035 |
| kujo-source | all | Blood bfd | 9.570 | 1.795 | 7.591 | 7.675 | 7.959 |
| kujo-source | extension | kujo find | 9.314 | 1.581 | 7.589 | 7.640 | 8.607 |
| kujo-source | extension | Kujo fd | 8.725 | 1.473 | 7.012 | 7.279 | 7.352 |
| kujo-source | extension | Paired kujo find | 9.182 | 1.613 | 7.465 | 7.615 | 8.544 |
| kujo-source | extension | Paired Kujo fd | 8.401 | 1.499 | 6.839 | 6.902 | 7.823 |
| kujo-source | extension | Blood bfd | 9.953 | 1.873 | 7.576 | 8.093 | 8.177 |
| kujo-source | regex | kujo find | 9.145 | 1.513 | 7.332 | 7.647 | 7.841 |
| kujo-source | regex | Kujo fd | 8.836 | 1.378 | 7.106 | 7.377 | 7.740 |
| kujo-source | regex | Paired kujo find | 9.252 | 1.553 | 7.699 | 7.709 | 7.893 |
| kujo-source | regex | Paired Kujo fd | 8.349 | 1.451 | 6.618 | 6.755 | 7.087 |
| kujo-source | regex | Blood bfd | 9.668 | 1.928 | 7.711 | 7.788 | 7.988 |
| kujo-source | metadata | kujo find | 9.643 | 1.910 | 7.654 | 7.733 | 7.802 |
| kujo-source | metadata | Kujo fd | 9.506 | 1.863 | 7.243 | 7.643 | 8.221 |
| kujo-source | metadata | Paired kujo find | 9.741 | 1.979 | 7.634 | 7.794 | 7.833 |
| kujo-source | metadata | Paired Kujo fd | 8.866 | 1.790 | 6.889 | 7.031 | 7.656 |
| kujo-source | metadata | Blood bfd | 10.129 | 2.285 | 7.762 | 7.914 | 8.551 |
| kujo-source | sorted | kujo find | 33.415 | 5.206 | 27.140 | 28.209 | 28.885 |
| kujo-source | sorted | Kujo fd | 33.310 | 5.113 | 28.012 | 28.239 | 28.349 |
| kujo-source | sorted | Paired kujo find | 32.942 | 5.122 | 27.383 | 27.800 | 29.740 |
| kujo-source | sorted | Paired Kujo fd | 33.898 | 4.986 | 28.373 | 28.958 | 29.269 |
| kujo-source | sorted | Blood bfd | 33.457 | 5.530 | 27.569 | 27.982 | 28.056 |
| kujo-source | traversal-only | kujo find | 10.028 | 1.711 | 8.062 | 8.406 | 8.413 |
| kujo-source | traversal-only | Kujo fd | 9.129 | 1.531 | 7.588 | 7.595 | 7.598 |
| kujo-source | traversal-only | Paired kujo find | 9.477 | 1.660 | 7.604 | 7.715 | 8.112 |
| kujo-source | traversal-only | Paired Kujo fd | 9.111 | 1.521 | 7.457 | 7.590 | 7.750 |
| kujo-source | traversal-only | Blood bfd | 10.370 | 1.878 | 8.083 | 8.510 | 8.648 |
| kujo-source | first | kujo find | 7.291 | 1.346 | 5.898 | 5.952 | 6.688 |
| kujo-source | first | Kujo fd | 7.025 | 1.226 | 5.557 | 5.744 | 5.920 |
| kujo-source | first | Paired kujo find | 7.408 | 1.374 | 5.916 | 6.034 | 6.394 |
| kujo-source | first | Paired Kujo fd | 6.950 | 1.244 | 5.306 | 5.750 | 6.413 |
| kujo-source | first | Blood bfd | 8.218 | 1.620 | 6.278 | 6.598 | 7.978 |
| kujo-source | startup | kujo find | 6.515 | 1.147 | 5.269 | 5.368 | 5.699 |
| kujo-source | startup | Kujo fd | 6.292 | 1.141 | 5.098 | 5.188 | 5.855 |
| kujo-source | startup | Paired kujo find | 6.411 | 1.169 | 5.175 | 5.242 | 5.426 |
| kujo-source | startup | Paired Kujo fd | 6.142 | 1.076 | 4.982 | 5.067 | 5.396 |
| kujo-source | startup | Blood bfd | 7.528 | 1.390 | 5.935 | 6.147 | 6.272 |
| generated-30000 | default | kujo find | 34.505 | 8.239 | 25.587 | 26.378 | 27.776 |
| generated-30000 | default | Kujo fd | 33.857 | 8.033 | 25.685 | 26.071 | 26.098 |
| generated-30000 | default | Paired kujo find | 35.065 | 8.250 | 25.810 | 26.857 | 27.554 |
| generated-30000 | default | Paired Kujo fd | 34.168 | 8.246 | 25.482 | 26.288 | 29.045 |
| generated-30000 | default | Blood bfd | 35.449 | 8.548 | 26.562 | 26.901 | 27.259 |
| generated-30000 | all | kujo find | 68.213 | 16.640 | 48.671 | 51.573 | 52.192 |
| generated-30000 | all | Kujo fd | 65.845 | 16.452 | 49.185 | 49.393 | 53.108 |
| generated-30000 | all | Paired kujo find | 71.623 | 16.324 | 51.587 | 55.161 | 68.948 |
| generated-30000 | all | Paired Kujo fd | 68.633 | 16.298 | 51.222 | 52.904 | 64.443 |
| generated-30000 | all | Blood bfd | 68.583 | 17.408 | 51.036 | 51.175 | 57.458 |
| generated-30000 | extension | kujo find | 67.336 | 15.618 | 48.539 | 51.298 | 54.133 |
| generated-30000 | extension | Kujo fd | 64.014 | 15.971 | 47.918 | 48.358 | 54.718 |
| generated-30000 | extension | Paired kujo find | 65.492 | 15.955 | 48.175 | 49.772 | 54.044 |
| generated-30000 | extension | Paired Kujo fd | 69.130 | 16.264 | 48.482 | 53.644 | 54.709 |
| generated-30000 | extension | Blood bfd | 65.272 | 16.383 | 48.767 | 48.920 | 57.851 |
| generated-30000 | regex | kujo find | 64.615 | 16.030 | 48.080 | 48.585 | 50.177 |
| generated-30000 | regex | Kujo fd | 65.553 | 16.428 | 48.003 | 49.059 | 49.198 |
| generated-30000 | regex | Paired kujo find | 65.622 | 16.360 | 48.757 | 48.982 | 49.262 |
| generated-30000 | regex | Paired Kujo fd | 63.448 | 15.922 | 47.121 | 47.455 | 47.942 |
| generated-30000 | regex | Blood bfd | 67.264 | 17.843 | 48.725 | 49.332 | 49.930 |
| generated-30000 | metadata | kujo find | 136.678 | 87.534 | 48.239 | 48.996 | 49.372 |
| generated-30000 | metadata | Kujo fd | 135.907 | 87.400 | 47.974 | 48.479 | 49.606 |
| generated-30000 | metadata | Paired kujo find | 137.110 | 87.871 | 48.505 | 48.512 | 49.617 |
| generated-30000 | metadata | Paired Kujo fd | 135.346 | 87.667 | 47.679 | 47.960 | 48.595 |
| generated-30000 | metadata | Blood bfd | 141.577 | 91.316 | 50.261 | 50.301 | 50.353 |
| generated-30000 | sorted | kujo find | 89.450 | 26.169 | 61.130 | 63.672 | 63.694 |
| generated-30000 | sorted | Kujo fd | 90.641 | 25.701 | 62.549 | 64.854 | 65.119 |
| generated-30000 | sorted | Paired kujo find | 88.489 | 26.432 | 62.057 | 62.083 | 64.815 |
| generated-30000 | sorted | Paired Kujo fd | 88.639 | 26.327 | 61.709 | 62.312 | 64.108 |
| generated-30000 | sorted | Blood bfd | 88.775 | 28.045 | 60.142 | 62.092 | 67.083 |
| generated-30000 | traversal-only | kujo find | 66.517 | 15.562 | 49.158 | 50.955 | 50.972 |
| generated-30000 | traversal-only | Kujo fd | 66.324 | 15.819 | 49.434 | 50.505 | 57.107 |
| generated-30000 | traversal-only | Paired kujo find | 68.885 | 15.514 | 50.153 | 53.909 | 54.287 |
| generated-30000 | traversal-only | Paired Kujo fd | 63.681 | 15.126 | 47.850 | 48.555 | 55.866 |
| generated-30000 | traversal-only | Blood bfd | 72.275 | 18.310 | 50.306 | 53.882 | 58.907 |
| generated-30000 | first | kujo find | 7.398 | 1.322 | 5.860 | 6.094 | 6.197 |
| generated-30000 | first | Kujo fd | 6.892 | 1.181 | 5.426 | 5.711 | 6.103 |
| generated-30000 | first | Paired kujo find | 7.260 | 1.318 | 5.844 | 5.940 | 5.980 |
| generated-30000 | first | Paired Kujo fd | 6.717 | 1.201 | 5.344 | 5.477 | 5.516 |
| generated-30000 | first | Blood bfd | 8.995 | 1.533 | 6.530 | 7.462 | 7.564 |
| generated-30000 | startup | kujo find | 6.672 | 1.126 | 5.492 | 5.546 | 6.048 |
| generated-30000 | startup | Kujo fd | 6.148 | 1.074 | 4.998 | 5.074 | 5.166 |
| generated-30000 | startup | Paired kujo find | 6.278 | 1.124 | 5.120 | 5.150 | 5.154 |
| generated-30000 | startup | Paired Kujo fd | 6.064 | 1.106 | 4.821 | 4.958 | 4.993 |
| generated-30000 | startup | Blood bfd | 8.100 | 1.513 | 6.346 | 6.587 | 6.844 |
| linux-6.12 | default | kujo find | 515.130 | 95.940 | 402.213 | 421.514 | 536.894 |
| linux-6.12 | default | Kujo fd | 526.710 | 97.045 | 413.579 | 426.185 | 458.342 |
| linux-6.12 | default | Paired kujo find | 492.904 | 95.019 | 397.885 | 400.019 | 437.518 |
| linux-6.12 | default | Paired Kujo fd | 500.119 | 95.748 | 400.110 | 405.649 | 453.781 |
| linux-6.12 | default | Blood bfd | 514.029 | 99.336 | 404.682 | 414.693 | 469.298 |
| linux-6.12 | all | kujo find | 500.599 | 90.867 | 401.044 | 407.654 | 410.978 |
| linux-6.12 | all | Kujo fd | 499.010 | 90.729 | 399.272 | 405.173 | 433.066 |
| linux-6.12 | all | Paired kujo find | 496.541 | 91.937 | 397.374 | 404.604 | 416.160 |
| linux-6.12 | all | Paired Kujo fd | 491.902 | 90.205 | 397.624 | 401.697 | 422.658 |
| linux-6.12 | all | Blood bfd | 505.368 | 96.727 | 407.316 | 408.822 | 442.293 |
| linux-6.12 | extension | kujo find | 501.332 | 89.288 | 402.575 | 411.888 | 460.445 |
| linux-6.12 | extension | Kujo fd | 493.053 | 87.413 | 400.699 | 407.848 | 465.454 |
| linux-6.12 | extension | Paired kujo find | 485.573 | 87.087 | 396.300 | 398.486 | 406.930 |
| linux-6.12 | extension | Paired Kujo fd | 484.318 | 86.725 | 396.659 | 397.406 | 399.638 |
| linux-6.12 | extension | Blood bfd | 513.138 | 91.104 | 398.096 | 419.591 | 430.521 |
| linux-6.12 | regex | kujo find | 520.999 | 90.258 | 396.619 | 432.673 | 526.404 |
| linux-6.12 | regex | Kujo fd | 489.132 | 87.073 | 396.163 | 401.778 | 523.470 |
| linux-6.12 | regex | Paired kujo find | 485.042 | 86.062 | 396.110 | 398.498 | 402.004 |
| linux-6.12 | regex | Paired Kujo fd | 486.105 | 86.499 | 396.557 | 399.318 | 416.508 |
| linux-6.12 | regex | Blood bfd | 492.417 | 92.921 | 398.457 | 400.919 | 465.358 |
| linux-6.12 | metadata | kujo find | 671.146 | 268.218 | 401.200 | 401.675 | 414.890 |
| linux-6.12 | metadata | Kujo fd | 668.219 | 269.841 | 398.378 | 398.452 | 412.094 |
| linux-6.12 | metadata | Paired kujo find | 673.250 | 270.523 | 398.497 | 405.499 | 467.751 |
| linux-6.12 | metadata | Paired Kujo fd | 671.183 | 270.341 | 398.702 | 402.240 | 404.914 |
| linux-6.12 | metadata | Blood bfd | 684.686 | 280.179 | 400.804 | 404.507 | 430.311 |
| linux-6.12 | sorted | kujo find | 538.429 | 115.049 | 409.811 | 427.140 | 438.800 |
| linux-6.12 | sorted | Kujo fd | 530.133 | 112.223 | 408.699 | 417.910 | 424.409 |
| linux-6.12 | sorted | Paired kujo find | 530.905 | 112.783 | 407.222 | 417.398 | 424.551 |
| linux-6.12 | sorted | Paired Kujo fd | 526.443 | 112.027 | 405.215 | 413.168 | 424.332 |
| linux-6.12 | sorted | Blood bfd | 526.446 | 114.637 | 405.196 | 410.746 | 426.416 |
| linux-6.12 | traversal-only | kujo find | 493.543 | 87.815 | 397.062 | 405.728 | 408.726 |
| linux-6.12 | traversal-only | Kujo fd | 493.952 | 89.023 | 396.642 | 406.389 | 463.991 |
| linux-6.12 | traversal-only | Paired kujo find | 487.678 | 88.765 | 396.732 | 400.033 | 406.140 |
| linux-6.12 | traversal-only | Paired Kujo fd | 493.080 | 89.033 | 396.456 | 404.379 | 407.347 |
| linux-6.12 | traversal-only | Blood bfd | 503.752 | 93.734 | 399.580 | 407.756 | 435.874 |
| linux-6.12 | first | kujo find | 7.407 | 1.391 | 5.772 | 6.022 | 6.481 |
| linux-6.12 | first | Kujo fd | 6.983 | 1.284 | 5.519 | 5.697 | 6.135 |
| linux-6.12 | first | Paired kujo find | 7.661 | 1.434 | 5.984 | 6.268 | 11.198 |
| linux-6.12 | first | Paired Kujo fd | 6.830 | 1.300 | 5.359 | 5.489 | 6.099 |
| linux-6.12 | first | Blood bfd | 8.503 | 1.749 | 6.548 | 6.872 | 8.279 |
| linux-6.12 | startup | kujo find | 6.661 | 1.226 | 5.323 | 5.400 | 5.959 |
| linux-6.12 | startup | Kujo fd | 6.871 | 1.221 | 5.099 | 5.642 | 5.970 |
| linux-6.12 | startup | Paired kujo find | 6.662 | 1.236 | 5.385 | 5.441 | 6.147 |
| linux-6.12 | startup | Paired Kujo fd | 6.440 | 1.190 | 5.054 | 5.217 | 5.795 |
| linux-6.12 | startup | Blood bfd | 8.342 | 1.548 | 6.509 | 6.788 | 7.288 |
| kubernetes-v1.32.0 | default | kujo find | 468.120 | 79.276 | 384.069 | 389.677 | 431.236 |
| kubernetes-v1.32.0 | default | Kujo fd | 473.853 | 78.956 | 380.658 | 395.472 | 505.798 |
| kubernetes-v1.32.0 | default | Paired kujo find | 482.639 | 77.648 | 376.462 | 401.671 | 475.556 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 541.516 | 77.028 | 376.520 | 460.943 | 485.218 |
| kubernetes-v1.32.0 | default | Blood bfd | 461.526 | 77.390 | 374.803 | 385.492 | 493.332 |
| kubernetes-v1.32.0 | all | kujo find | 471.371 | 66.053 | 375.480 | 406.488 | 476.446 |
| kubernetes-v1.32.0 | all | Kujo fd | 481.685 | 65.906 | 383.092 | 414.027 | 562.417 |
| kubernetes-v1.32.0 | all | Paired kujo find | 467.875 | 66.848 | 372.675 | 398.276 | 456.485 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 469.823 | 68.076 | 377.548 | 399.882 | 463.271 |
| kubernetes-v1.32.0 | all | Blood bfd | 449.647 | 65.588 | 366.257 | 384.145 | 566.544 |
| kubernetes-v1.32.0 | extension | kujo find | 507.656 | 65.438 | 405.850 | 439.822 | 624.849 |
| kubernetes-v1.32.0 | extension | Kujo fd | 507.462 | 68.060 | 426.122 | 439.020 | 458.826 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 499.653 | 67.240 | 382.322 | 434.731 | 447.636 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 487.869 | 66.043 | 383.113 | 423.737 | 441.296 |
| kubernetes-v1.32.0 | extension | Blood bfd | 504.710 | 66.612 | 409.271 | 435.350 | 463.664 |
| kubernetes-v1.32.0 | regex | kujo find | 464.434 | 67.492 | 390.036 | 395.749 | 454.966 |
| kubernetes-v1.32.0 | regex | Kujo fd | 445.009 | 64.739 | 376.742 | 380.270 | 643.288 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 457.154 | 64.740 | 381.363 | 393.882 | 496.323 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 455.963 | 64.197 | 387.507 | 391.257 | 417.012 |
| kubernetes-v1.32.0 | regex | Blood bfd | 482.614 | 67.578 | 370.731 | 415.036 | 547.326 |
| kubernetes-v1.32.0 | metadata | kujo find | 506.204 | 112.691 | 374.384 | 393.751 | 415.638 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 499.554 | 112.751 | 370.957 | 386.803 | 438.046 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 519.690 | 114.247 | 374.573 | 405.443 | 487.795 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 489.409 | 113.975 | 369.988 | 378.065 | 413.021 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 504.305 | 115.694 | 376.424 | 388.611 | 437.669 |
| kubernetes-v1.32.0 | sorted | kujo find | 459.613 | 76.619 | 373.377 | 380.776 | 388.194 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 454.729 | 76.125 | 376.501 | 379.598 | 382.007 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 454.953 | 76.485 | 376.755 | 377.996 | 396.857 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 450.819 | 74.873 | 375.213 | 375.946 | 383.750 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 463.261 | 77.900 | 376.194 | 385.027 | 392.244 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 461.324 | 66.638 | 371.043 | 394.686 | 465.032 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 441.674 | 65.820 | 367.672 | 375.854 | 443.601 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 439.590 | 65.932 | 368.948 | 373.658 | 461.579 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 450.160 | 67.579 | 371.684 | 382.581 | 460.087 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 459.866 | 68.214 | 374.389 | 387.898 | 437.498 |
| kubernetes-v1.32.0 | first | kujo find | 8.016 | 1.504 | 6.056 | 6.563 | 8.353 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.454 | 1.417 | 5.381 | 6.084 | 6.444 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.835 | 1.587 | 6.041 | 6.281 | 8.355 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.327 | 1.458 | 5.769 | 5.831 | 6.051 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.632 | 1.774 | 6.820 | 6.871 | 7.176 |
| kubernetes-v1.32.0 | startup | kujo find | 7.031 | 1.366 | 5.381 | 5.665 | 5.972 |
| kubernetes-v1.32.0 | startup | Kujo fd | 7.151 | 1.338 | 5.518 | 5.813 | 5.951 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.938 | 1.308 | 5.489 | 5.605 | 5.741 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.790 | 1.308 | 5.307 | 5.468 | 6.251 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.204 | 1.670 | 6.398 | 6.586 | 7.641 |
| generated-wide-16384 | default | kujo find | 401.021 | 56.431 | 7.642 | 344.307 | 349.454 |
| generated-wide-16384 | default | Kujo fd | 398.395 | 55.841 | 341.238 | 343.253 | 348.069 |
| generated-wide-16384 | default | Paired kujo find | 398.016 | 56.138 | 337.738 | 341.743 | 346.504 |
| generated-wide-16384 | default | Paired Kujo fd | 399.697 | 57.752 | 339.731 | 342.322 | 348.969 |
| generated-wide-16384 | default | Blood bfd | 404.897 | 57.826 | 340.357 | 347.153 | 352.596 |
| generated-wide-16384 | all | kujo find | 399.098 | 57.055 | 338.062 | 343.738 | 344.548 |
| generated-wide-16384 | all | Kujo fd | 402.433 | 55.706 | 341.895 | 345.428 | 353.856 |
| generated-wide-16384 | all | Paired kujo find | 398.755 | 55.292 | 336.462 | 343.542 | 351.363 |
| generated-wide-16384 | all | Paired Kujo fd | 396.614 | 55.469 | 338.483 | 341.145 | 345.198 |
| generated-wide-16384 | all | Blood bfd | 400.134 | 56.839 | 338.383 | 342.932 | 344.455 |
| generated-wide-16384 | extension | kujo find | 394.592 | 54.911 | 336.439 | 339.595 | 382.611 |
| generated-wide-16384 | extension | Kujo fd | 396.015 | 54.678 | 339.112 | 341.184 | 344.980 |
| generated-wide-16384 | extension | Paired kujo find | 400.195 | 54.496 | 337.037 | 343.896 | 374.779 |
| generated-wide-16384 | extension | Paired Kujo fd | 396.510 | 54.396 | 336.673 | 341.563 | 348.645 |
| generated-wide-16384 | extension | Blood bfd | 396.978 | 55.686 | 339.601 | 341.292 | 398.885 |
| generated-wide-16384 | traversal-only | kujo find | 393.827 | 53.880 | 337.918 | 340.256 | 350.433 |
| generated-wide-16384 | traversal-only | Kujo fd | 392.397 | 53.615 | 336.154 | 338.782 | 341.227 |
| generated-wide-16384 | traversal-only | Paired kujo find | 392.195 | 53.620 | 335.883 | 338.905 | 346.360 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 396.871 | 54.991 | 337.465 | 341.880 | 357.350 |
| generated-wide-16384 | traversal-only | Blood bfd | 396.514 | 55.685 | 336.797 | 341.472 | 360.425 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.707 | 0.566 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.513 | 0.400 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.771 | 0.564 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.669 | 0.528 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.775 | 0.566 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.403 | 0.246 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.387 | 0.203 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.235 | 0.177 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.161 | 0.099 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.251 | 0.203 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 2.057 | 0.593 | 2.205 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.933 | 0.644 | 2.017 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.913 | 0.625 | 1.517 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.875 | 0.633 | 1.308 |
| source | bfd | cold | 8 | 7 | 30 | 1.852 | 0.648 | 3.157 |
| source | kujo | warm | 8 | 7 | 30 | 0.408 | 0.260 | 3.253 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.581 | 0.365 | 1.098 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.435 | 0.267 | 1.335 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.486 | 0.283 | 1.197 |
| source | bfd | warm | 8 | 7 | 30 | 0.463 | 0.254 | 1.113 |
| wide | kujo | cold | 1 | 0 | 8210 | 397.039 | 63.360 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 382.949 | 59.341 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 434.939 | 85.622 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 403.076 | 65.982 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 452.324 | 89.540 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 37.136 | 17.977 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 43.036 | 21.025 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 44.422 | 21.790 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 38.272 | 18.849 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 43.529 | 21.365 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 443.578 | 86.707 | 1.894 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 442.495 | 87.200 | 1.792 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 443.547 | 87.681 | 2.244 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 443.708 | 89.086 | 2.054 |
| wide | bfd | cold | 8 | 7 | 8198 | 439.645 | 86.858 | 4.916 |
| wide | kujo | warm | 8 | 7 | 8210 | 149.495 | 75.324 | 1.829 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 147.514 | 73.943 | 4.793 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 148.637 | 73.979 | 4.823 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 150.519 | 74.789 | 1.959 |
| wide | bfd | warm | 8 | 7 | 8198 | 153.824 | 76.119 | 3.364 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.508 | 2.907 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.472 | 2.605 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.095 | 3.794 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.501 | 3.103 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.009 | 3.509 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.499 | 0.476 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.324 | 0.364 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.212 | 0.306 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.262 | 0.345 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.218 | 0.209 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.855 | 4.101 | 2.506 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 2.467 | 3.491 | 2.872 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.829 | 3.184 | 1.578 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.867 | 3.884 | 1.990 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.801 | 4.868 | 2.621 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.539 | 0.507 | 1.613 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.520 | 0.583 | 1.682 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.369 | 0.417 | 1.305 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.407 | 0.435 | 1.594 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.458 | 0.341 | 1.133 |
| generated-default | kujo | cold | 1 | 0 | 314 | 20.859 | 13.607 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 19.489 | 13.220 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 20.599 | 13.523 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 16.084 | 10.546 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 15.941 | 11.546 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.615 | 1.160 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 3.062 | 1.286 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 3.582 | 1.537 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 3.322 | 1.384 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 4.220 | 1.687 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 20.546 | 15.918 | 50.415 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 20.784 | 15.717 | 45.589 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 21.422 | 15.745 | 59.747 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 20.224 | 15.222 | 41.978 |
| generated-default | bfd | cold | 8 | 7 | 314 | 20.215 | 16.383 | 35.298 |
| generated-default | kujo | warm | 8 | 7 | 314 | 6.141 | 2.614 | 17.409 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 6.232 | 2.767 | 20.167 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 6.120 | 2.586 | 16.848 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.880 | 2.739 | 19.238 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.923 | 3.020 | 16.236 |
