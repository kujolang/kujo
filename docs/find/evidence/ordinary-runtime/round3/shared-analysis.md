Of 29 previous losses, 24 now win. 5 still lose and 15 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | all | kujo find | 1 | -0.040793 | 0.003789 | 0.041156 | 0.740000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.022000 | -0.048262 | -0.021888 | 2.680000 | 1 | -1 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.042500 | -0.006001 | 0.034856 | 2.685000 | 1 | -1 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | 0.015125 | -0.009558 | 0.047833 | 0.613000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | first | kujo find | 1 | -0.059593 | 0.005671 | 0.048909 | 0.636000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 1 | -0.044176 | 0.003400 | 0.012100 | 0.584000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.568648 | -0.506246 | -0.330687 | 4.666000 | -12 | 0 | -1848 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.056081 | -0.451032 | 0.037932 | 3.021000 | 5 | -2 | -1072 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.009829 | 0.073215 | 0.136116 | 6.735000 | 12 | 0 | -1336 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.360112 | -0.737958 | -0.273701 | 2.962000 | 1 | 2 | -1352 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.226070 | -0.063709 | 0.610311 | 8.001000 | -5 | 0 | -976 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -2.370760 | 0.816200 | 0.358863 | 25.820000 | -6 | 0 | -1496 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.534573 | 0.180054 | -0.400488 | 12.966000 | 21 | -4 | -1000 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.079181 | -1.015594 | -0.014613 | 24.666000 | 70 | 4 | -1080 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.863664 | -0.694504 | -0.311641 | 23.208000 | 27 | 12 | -1360 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 5.251013 | -0.996550 | 66.772272 | 375.540000 | -123 | -38 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 5.039045 | -1.619226 | 120.941113 | 379.954000 | -126 | -58 | 0 |
| Production warm | linux-6.12 | extension | kujo find | 1 | 0.118708 | -2.752239 | -0.508133 | 27.665000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | metadata | Kujo fd | 1 | -6.587462 | 0.703442 | 10.449255 | 102.037000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 8 | -0.786431 | 2.606367 | 3.076028 | 29.902000 | -71 | -23 | 0 |
| Production warm | kubernetes-v1.32.0 | metadata | kujo find | 8 | -1.558549 | 6.909346 | 3.910106 | 48.684000 | -33 | -9 | 0 |
| Production warm | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -1.663188 | 0.076097 | 0.436705 | 48.954000 | -42 | -15 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 9.923195 | -3.593571 | 8.611718 | 97.565000 | -17 | -1 | -2056 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.349713 | -7.671096 | -10.131108 | 90.965000 | -16 | 1 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 25.168547 | 5.195028 | 15.856222 | 92.437000 | -4 | 0 | -1216 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 8.396076 | 11.854189 | -4.940496 | 92.172000 | -9 | 0 | -1488 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.819544 | 12.959536 | -1.020803 | 91.025000 | -16 | 0 | -1880 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 10.332249 | -6.845329 | -5.108507 | 265.874000 | -10 | 0 | -1216 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 0.554505 | -3.672538 | 7.213617 | 113.594000 | -9 | 0 | -1496 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 11.576497 | -9.046033 | -16.193674 | 111.995000 | -17 | -1 | -1856 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 3.361906 | -2.345185 | -12.864162 | 94.173000 | -12 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -1.836810 | 8.431283 | 27.672336 | 77.840000 | -2 | 0 | 592 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 5.095188 | -22.455671 | -4.508419 | 65.959000 | -5 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 19.261131 | -15.054053 | -17.679445 | 63.548000 | -4 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.247229 | -14.889763 | 5.159534 | 75.633000 | -15 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 3.574320 | -14.889240 | -12.027008 | 65.736000 | -9 | 0 | -1512 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.348473 | 0.072819 | -1.289643 | 117.270000 | -17 | -9 | 1344 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.356177 | -0.376337 | -0.789506 | 116.693000 | -23 | -5 | 568 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -0.467838 | 4.416211 | 4.507935 | 96.832000 | -12 | -10 | -1080 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -2.359857 | 4.429003 | 5.578694 | 97.875000 | -16 | -11 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.049426 | -1.808481 | 0.974194 | 99.754000 | -13 | 5 | -1360 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -9.523856 | 15.347317 | 19.157074 | 56.766000 | -11 | 0 | -1568 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -4.104378 | 11.605861 | 12.789011 | 55.183000 | -18 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -1.154610 | 0.697420 | -0.076658 | 50.813000 | -8 | 0 | -1512 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.111 | 2.191 | 8.920 | 8.966 | 9.542 |
| kujo-source | default | Kujo fd | 10.714 | 2.151 | 7.847 | 8.499 | 8.618 |
| kujo-source | default | Paired kujo find | 11.577 | 2.274 | 8.851 | 9.300 | 9.616 |
| kujo-source | default | Paired Kujo fd | 10.632 | 2.144 | 7.938 | 8.544 | 8.766 |
| kujo-source | default | Blood bfd | 11.659 | 2.402 | 9.190 | 9.256 | 9.291 |
| kujo-source | all | kujo find | 9.447 | 1.636 | 6.729 | 7.811 | 8.034 |
| kujo-source | all | Kujo fd | 8.760 | 1.601 | 6.984 | 7.138 | 7.168 |
| kujo-source | all | Paired kujo find | 9.552 | 1.642 | 7.812 | 7.869 | 7.919 |
| kujo-source | all | Paired Kujo fd | 8.778 | 1.586 | 7.100 | 7.192 | 7.315 |
| kujo-source | all | Blood bfd | 10.678 | 1.932 | 8.683 | 8.773 | 9.077 |
| kujo-source | extension | kujo find | 9.828 | 1.726 | 7.953 | 8.202 | 8.232 |
| kujo-source | extension | Kujo fd | 8.793 | 1.589 | 7.183 | 7.283 | 7.315 |
| kujo-source | extension | Paired kujo find | 10.084 | 1.675 | 8.168 | 8.398 | 8.423 |
| kujo-source | extension | Paired Kujo fd | 8.916 | 1.538 | 7.316 | 7.360 | 7.464 |
| kujo-source | extension | Blood bfd | 10.625 | 1.882 | 8.624 | 8.758 | 9.293 |
| kujo-source | regex | kujo find | 9.695 | 1.525 | 7.714 | 8.170 | 10.039 |
| kujo-source | regex | Kujo fd | 8.833 | 1.445 | 6.849 | 7.388 | 7.407 |
| kujo-source | regex | Paired kujo find | 9.386 | 1.595 | 7.618 | 7.791 | 8.223 |
| kujo-source | regex | Paired Kujo fd | 8.553 | 1.455 | 7.015 | 7.073 | 7.364 |
| kujo-source | regex | Blood bfd | 10.951 | 1.903 | 8.755 | 9.031 | 9.074 |
| kujo-source | metadata | kujo find | 10.131 | 1.922 | 7.712 | 8.209 | 8.376 |
| kujo-source | metadata | Kujo fd | 9.616 | 1.876 | 7.140 | 7.857 | 7.872 |
| kujo-source | metadata | Paired kujo find | 9.764 | 1.972 | 7.765 | 7.792 | 7.916 |
| kujo-source | metadata | Paired Kujo fd | 8.916 | 1.866 | 6.998 | 7.067 | 7.793 |
| kujo-source | metadata | Blood bfd | 10.748 | 2.228 | 8.452 | 8.495 | 8.520 |
| kujo-source | sorted | kujo find | 32.629 | 4.684 | 27.751 | 27.945 | 27.963 |
| kujo-source | sorted | Kujo fd | 32.326 | 4.666 | 26.981 | 27.456 | 28.021 |
| kujo-source | sorted | Paired kujo find | 32.297 | 4.732 | 26.766 | 27.565 | 27.667 |
| kujo-source | sorted | Paired Kujo fd | 32.657 | 4.687 | 27.764 | 27.970 | 28.513 |
| kujo-source | sorted | Blood bfd | 32.832 | 4.930 | 26.427 | 27.763 | 28.078 |
| kujo-source | traversal-only | kujo find | 9.185 | 1.511 | 7.601 | 7.674 | 7.703 |
| kujo-source | traversal-only | Kujo fd | 8.415 | 1.442 | 6.973 | 6.982 | 7.016 |
| kujo-source | traversal-only | Paired kujo find | 9.775 | 1.670 | 7.974 | 8.044 | 8.235 |
| kujo-source | traversal-only | Paired Kujo fd | 8.920 | 1.452 | 7.400 | 7.440 | 7.468 |
| kujo-source | traversal-only | Blood bfd | 10.644 | 1.918 | 8.690 | 8.724 | 8.869 |
| kujo-source | first | kujo find | 7.807 | 1.434 | 6.361 | 6.373 | 6.489 |
| kujo-source | first | Kujo fd | 7.116 | 1.232 | 5.750 | 5.884 | 5.993 |
| kujo-source | first | Paired kujo find | 7.759 | 1.439 | 6.269 | 6.320 | 6.541 |
| kujo-source | first | Paired Kujo fd | 7.084 | 1.287 | 5.797 | 5.833 | 5.876 |
| kujo-source | first | Blood bfd | 9.163 | 1.728 | 7.375 | 7.382 | 7.820 |
| kujo-source | startup | kujo find | 6.777 | 1.111 | 5.388 | 5.666 | 5.907 |
| kujo-source | startup | Kujo fd | 6.596 | 1.131 | 5.318 | 5.330 | 5.591 |
| kujo-source | startup | Paired kujo find | 6.596 | 1.170 | 5.164 | 5.428 | 5.711 |
| kujo-source | startup | Paired Kujo fd | 6.583 | 1.140 | 5.401 | 5.440 | 5.474 |
| kujo-source | startup | Blood bfd | 8.207 | 1.458 | 6.741 | 6.816 | 6.957 |
| generated-30000 | default | kujo find | 38.023 | 8.001 | 29.706 | 30.022 | 30.511 |
| generated-30000 | default | Kujo fd | 36.544 | 7.743 | 28.691 | 28.801 | 29.290 |
| generated-30000 | default | Paired kujo find | 37.413 | 8.160 | 29.253 | 29.305 | 29.898 |
| generated-30000 | default | Paired Kujo fd | 36.488 | 7.647 | 28.841 | 28.857 | 29.114 |
| generated-30000 | default | Blood bfd | 38.087 | 8.257 | 29.620 | 29.830 | 29.864 |
| generated-30000 | all | kujo find | 75.188 | 15.661 | 59.466 | 59.527 | 59.792 |
| generated-30000 | all | Kujo fd | 74.631 | 15.681 | 58.596 | 58.950 | 59.094 |
| generated-30000 | all | Paired kujo find | 75.194 | 15.656 | 59.481 | 59.538 | 59.997 |
| generated-30000 | all | Paired Kujo fd | 74.884 | 15.597 | 58.651 | 59.287 | 60.127 |
| generated-30000 | all | Blood bfd | 77.622 | 16.873 | 60.311 | 60.696 | 60.960 |
| generated-30000 | extension | kujo find | 75.601 | 15.624 | 59.604 | 60.022 | 61.610 |
| generated-30000 | extension | Kujo fd | 74.800 | 15.499 | 58.060 | 59.301 | 60.271 |
| generated-30000 | extension | Paired kujo find | 74.617 | 15.310 | 58.438 | 59.413 | 61.110 |
| generated-30000 | extension | Paired Kujo fd | 73.342 | 15.133 | 58.209 | 58.213 | 59.356 |
| generated-30000 | extension | Blood bfd | 78.249 | 16.476 | 59.865 | 61.813 | 61.872 |
| generated-30000 | regex | kujo find | 74.113 | 15.270 | 58.707 | 58.843 | 60.498 |
| generated-30000 | regex | Kujo fd | 75.208 | 15.133 | 58.314 | 59.503 | 60.959 |
| generated-30000 | regex | Paired kujo find | 75.082 | 15.477 | 58.640 | 60.022 | 60.070 |
| generated-30000 | regex | Paired Kujo fd | 72.685 | 14.847 | 57.762 | 57.838 | 60.371 |
| generated-30000 | regex | Blood bfd | 78.791 | 17.385 | 60.561 | 61.671 | 61.836 |
| generated-30000 | metadata | kujo find | 146.459 | 85.221 | 60.682 | 61.238 | 65.592 |
| generated-30000 | metadata | Kujo fd | 144.350 | 84.059 | 59.515 | 60.281 | 60.602 |
| generated-30000 | metadata | Paired kujo find | 146.183 | 85.410 | 59.908 | 60.773 | 61.382 |
| generated-30000 | metadata | Paired Kujo fd | 144.522 | 84.888 | 59.563 | 59.634 | 60.294 |
| generated-30000 | metadata | Blood bfd | 148.567 | 87.659 | 60.804 | 60.908 | 61.472 |
| generated-30000 | sorted | kujo find | 99.950 | 25.820 | 73.837 | 74.130 | 76.777 |
| generated-30000 | sorted | Kujo fd | 97.009 | 25.271 | 71.427 | 71.738 | 76.983 |
| generated-30000 | sorted | Paired kujo find | 99.591 | 25.850 | 70.007 | 73.741 | 77.486 |
| generated-30000 | sorted | Paired Kujo fd | 101.586 | 26.144 | 71.993 | 75.442 | 76.417 |
| generated-30000 | sorted | Blood bfd | 99.134 | 26.530 | 70.817 | 72.981 | 77.516 |
| generated-30000 | traversal-only | kujo find | 74.449 | 14.727 | 59.567 | 59.722 | 60.429 |
| generated-30000 | traversal-only | Kujo fd | 74.598 | 15.184 | 58.516 | 59.199 | 59.657 |
| generated-30000 | traversal-only | Paired kujo find | 74.580 | 14.807 | 59.159 | 59.947 | 61.363 |
| generated-30000 | traversal-only | Paired Kujo fd | 74.768 | 14.907 | 59.421 | 59.642 | 60.203 |
| generated-30000 | traversal-only | Blood bfd | 77.513 | 16.508 | 59.893 | 61.005 | 61.558 |
| generated-30000 | first | kujo find | 7.610 | 1.306 | 6.265 | 6.304 | 6.389 |
| generated-30000 | first | Kujo fd | 6.935 | 1.227 | 5.658 | 5.735 | 5.830 |
| generated-30000 | first | Paired kujo find | 8.000 | 1.378 | 6.416 | 6.558 | 6.636 |
| generated-30000 | first | Paired Kujo fd | 7.052 | 1.304 | 5.695 | 5.754 | 5.906 |
| generated-30000 | first | Blood bfd | 9.385 | 1.596 | 7.360 | 7.624 | 8.804 |
| generated-30000 | startup | kujo find | 6.699 | 1.193 | 5.238 | 5.506 | 5.751 |
| generated-30000 | startup | Kujo fd | 6.402 | 1.135 | 5.163 | 5.248 | 5.343 |
| generated-30000 | startup | Paired kujo find | 6.506 | 1.150 | 5.282 | 5.387 | 5.411 |
| generated-30000 | startup | Paired Kujo fd | 6.371 | 1.092 | 5.188 | 5.215 | 5.364 |
| generated-30000 | startup | Blood bfd | 8.361 | 1.439 | 6.819 | 6.900 | 7.214 |
| linux-6.12 | default | kujo find | 613.174 | 95.650 | 517.221 | 518.876 | 527.712 |
| linux-6.12 | default | Kujo fd | 624.282 | 97.565 | 505.208 | 526.717 | 531.996 |
| linux-6.12 | default | Paired kujo find | 621.131 | 96.657 | 521.893 | 522.584 | 541.697 |
| linux-6.12 | default | Paired Kujo fd | 615.670 | 96.153 | 512.343 | 519.517 | 572.921 |
| linux-6.12 | default | Blood bfd | 627.876 | 102.601 | 508.224 | 527.614 | 628.670 |
| linux-6.12 | all | kujo find | 610.661 | 89.452 | 509.218 | 522.165 | 525.525 |
| linux-6.12 | all | Kujo fd | 609.362 | 90.965 | 507.826 | 518.397 | 539.120 |
| linux-6.12 | all | Paired kujo find | 615.387 | 90.635 | 516.176 | 525.433 | 553.248 |
| linux-6.12 | all | Paired Kujo fd | 619.494 | 91.788 | 511.541 | 527.341 | 546.794 |
| linux-6.12 | all | Blood bfd | 617.034 | 93.238 | 514.344 | 524.139 | 534.338 |
| linux-6.12 | extension | kujo find | 628.388 | 92.437 | 528.117 | 537.206 | 552.556 |
| linux-6.12 | extension | Kujo fd | 617.006 | 91.631 | 513.427 | 528.413 | 560.343 |
| linux-6.12 | extension | Paired kujo find | 612.532 | 89.182 | 510.633 | 521.595 | 547.442 |
| linux-6.12 | extension | Paired Kujo fd | 610.592 | 89.939 | 509.529 | 520.653 | 573.503 |
| linux-6.12 | extension | Blood bfd | 623.193 | 93.976 | 523.355 | 528.064 | 559.667 |
| linux-6.12 | regex | kujo find | 618.704 | 92.172 | 509.994 | 526.532 | 564.114 |
| linux-6.12 | regex | Kujo fd | 619.810 | 91.025 | 508.703 | 526.852 | 567.740 |
| linux-6.12 | regex | Paired kujo find | 623.645 | 89.452 | 514.347 | 534.193 | 553.988 |
| linux-6.12 | regex | Paired Kujo fd | 620.831 | 90.899 | 509.790 | 527.174 | 558.397 |
| linux-6.12 | regex | Blood bfd | 606.850 | 94.655 | 502.558 | 509.996 | 561.042 |
| linux-6.12 | metadata | kujo find | 780.492 | 265.874 | 512.376 | 513.871 | 527.555 |
| linux-6.12 | metadata | Kujo fd | 780.791 | 267.052 | 501.545 | 513.046 | 521.488 |
| linux-6.12 | metadata | Paired kujo find | 785.600 | 263.020 | 514.810 | 520.780 | 531.032 |
| linux-6.12 | metadata | Paired Kujo fd | 791.804 | 270.699 | 515.385 | 523.672 | 556.417 |
| linux-6.12 | metadata | Blood bfd | 787.337 | 275.211 | 509.557 | 513.406 | 517.398 |
| linux-6.12 | sorted | kujo find | 649.574 | 113.594 | 525.353 | 536.671 | 547.953 |
| linux-6.12 | sorted | Kujo fd | 644.201 | 111.995 | 520.433 | 530.796 | 568.420 |
| linux-6.12 | sorted | Paired kujo find | 642.360 | 111.926 | 522.732 | 531.606 | 545.059 |
| linux-6.12 | sorted | Paired Kujo fd | 660.394 | 113.384 | 526.512 | 546.453 | 551.527 |
| linux-6.12 | sorted | Blood bfd | 653.247 | 117.076 | 509.419 | 534.950 | 557.581 |
| linux-6.12 | traversal-only | kujo find | 639.203 | 91.337 | 528.858 | 543.834 | 592.632 |
| linux-6.12 | traversal-only | Kujo fd | 657.067 | 94.173 | 531.059 | 562.894 | 626.039 |
| linux-6.12 | traversal-only | Paired kujo find | 697.722 | 96.464 | 553.168 | 601.258 | 634.405 |
| linux-6.12 | traversal-only | Paired Kujo fd | 669.931 | 92.549 | 521.789 | 575.170 | 633.425 |
| linux-6.12 | traversal-only | Blood bfd | 659.412 | 94.426 | 515.544 | 566.865 | 612.406 |
| linux-6.12 | first | kujo find | 8.117 | 1.328 | 6.719 | 6.738 | 7.124 |
| linux-6.12 | first | Kujo fd | 7.402 | 1.234 | 6.060 | 6.144 | 6.216 |
| linux-6.12 | first | Paired kujo find | 8.593 | 1.354 | 6.594 | 7.209 | 7.621 |
| linux-6.12 | first | Paired Kujo fd | 7.459 | 1.234 | 5.730 | 6.256 | 7.364 |
| linux-6.12 | first | Blood bfd | 9.653 | 1.589 | 7.849 | 8.091 | 8.194 |
| linux-6.12 | startup | kujo find | 6.746 | 1.210 | 5.474 | 5.551 | 5.700 |
| linux-6.12 | startup | Kujo fd | 6.532 | 1.154 | 5.319 | 5.444 | 5.692 |
| linux-6.12 | startup | Paired kujo find | 6.932 | 1.190 | 5.667 | 5.768 | 5.822 |
| linux-6.12 | startup | Paired Kujo fd | 6.744 | 1.218 | 5.411 | 5.579 | 5.677 |
| linux-6.12 | startup | Blood bfd | 8.867 | 1.481 | 7.241 | 7.368 | 7.885 |
| kubernetes-v1.32.0 | default | kujo find | 558.368 | 76.804 | 473.158 | 483.298 | 489.374 |
| kubernetes-v1.32.0 | default | Kujo fd | 574.939 | 77.840 | 489.079 | 498.218 | 546.517 |
| kubernetes-v1.32.0 | default | Paired kujo find | 557.011 | 77.081 | 474.086 | 479.930 | 505.337 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 547.266 | 74.791 | 469.907 | 472.475 | 488.988 |
| kubernetes-v1.32.0 | default | Blood bfd | 566.507 | 79.899 | 483.830 | 486.862 | 507.647 |
| kubernetes-v1.32.0 | all | kujo find | 534.057 | 65.959 | 457.545 | 468.549 | 515.813 |
| kubernetes-v1.32.0 | all | Kujo fd | 550.978 | 65.424 | 456.436 | 485.554 | 578.827 |
| kubernetes-v1.32.0 | all | Paired kujo find | 538.565 | 66.114 | 454.704 | 470.928 | 552.761 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 521.690 | 64.933 | 448.120 | 456.001 | 526.586 |
| kubernetes-v1.32.0 | all | Blood bfd | 556.512 | 68.104 | 452.981 | 490.530 | 563.147 |
| kubernetes-v1.32.0 | extension | kujo find | 516.917 | 63.548 | 450.937 | 452.827 | 499.384 |
| kubernetes-v1.32.0 | extension | Kujo fd | 524.671 | 65.022 | 448.357 | 461.035 | 469.950 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 534.597 | 64.038 | 448.727 | 465.710 | 476.859 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 515.193 | 64.604 | 449.448 | 450.589 | 457.539 |
| kubernetes-v1.32.0 | extension | Blood bfd | 531.971 | 66.697 | 462.286 | 463.849 | 493.334 |
| kubernetes-v1.32.0 | regex | kujo find | 528.808 | 65.522 | 451.009 | 461.923 | 488.273 |
| kubernetes-v1.32.0 | regex | Kujo fd | 530.794 | 65.450 | 452.170 | 463.614 | 474.591 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 542.298 | 68.096 | 456.080 | 473.461 | 494.152 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 542.151 | 65.167 | 450.651 | 474.143 | 491.654 |
| kubernetes-v1.32.0 | regex | Blood bfd | 546.092 | 70.242 | 468.350 | 475.722 | 499.501 |
| kubernetes-v1.32.0 | metadata | kujo find | 576.954 | 116.017 | 455.606 | 461.106 | 469.488 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 571.250 | 115.953 | 454.795 | 459.668 | 544.562 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 588.019 | 115.807 | 449.419 | 472.350 | 482.425 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 569.415 | 116.015 | 449.464 | 453.400 | 483.529 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 606.438 | 119.396 | 464.475 | 490.301 | 526.267 |
| kubernetes-v1.32.0 | sorted | kujo find | 547.724 | 74.026 | 462.731 | 473.698 | 512.035 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 552.587 | 75.633 | 474.646 | 476.954 | 490.542 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 554.117 | 75.990 | 466.044 | 478.127 | 485.943 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 547.427 | 75.824 | 461.072 | 470.853 | 475.266 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 567.477 | 77.343 | 474.834 | 487.466 | 505.011 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 562.856 | 65.736 | 450.544 | 496.539 | 525.365 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 568.661 | 65.938 | 460.788 | 503.562 | 542.903 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 574.883 | 67.421 | 467.581 | 507.036 | 528.867 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 607.957 | 70.997 | 494.686 | 536.960 | 572.934 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 577.745 | 70.317 | 489.083 | 504.397 | 599.876 |
| kubernetes-v1.32.0 | first | kujo find | 8.004 | 1.337 | 6.610 | 6.781 | 6.886 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.423 | 1.229 | 5.958 | 6.193 | 6.553 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.046 | 1.309 | 6.335 | 6.737 | 7.018 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.352 | 1.225 | 5.936 | 6.127 | 6.379 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.447 | 1.583 | 7.498 | 7.846 | 8.325 |
| kubernetes-v1.32.0 | startup | kujo find | 6.867 | 1.161 | 5.516 | 5.743 | 5.796 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.786 | 1.122 | 5.241 | 5.626 | 5.669 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.026 | 1.179 | 5.669 | 5.806 | 7.879 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.721 | 1.155 | 5.492 | 5.574 | 5.736 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.798 | 1.431 | 7.210 | 7.319 | 7.394 |
| generated-wide-16384 | default | kujo find | 428.187 | 56.766 | 72.865 | 370.818 | 390.880 |
| generated-wide-16384 | default | Kujo fd | 424.446 | 55.183 | 355.177 | 369.607 | 391.410 |
| generated-wide-16384 | default | Paired kujo find | 409.030 | 53.806 | 341.363 | 353.731 | 388.090 |
| generated-wide-16384 | default | Paired Kujo fd | 411.657 | 54.784 | 344.743 | 356.586 | 371.046 |
| generated-wide-16384 | default | Blood bfd | 412.840 | 55.764 | 341.327 | 358.306 | 375.780 |
| generated-wide-16384 | all | kujo find | 401.507 | 53.057 | 343.758 | 348.871 | 392.960 |
| generated-wide-16384 | all | Kujo fd | 402.783 | 52.573 | 342.786 | 350.567 | 357.975 |
| generated-wide-16384 | all | Paired kujo find | 408.706 | 53.622 | 351.018 | 354.939 | 376.578 |
| generated-wide-16384 | all | Paired Kujo fd | 406.944 | 52.658 | 348.502 | 353.375 | 393.011 |
| generated-wide-16384 | all | Blood bfd | 411.691 | 55.764 | 344.160 | 356.335 | 358.878 |
| generated-wide-16384 | extension | kujo find | 403.086 | 52.180 | 342.027 | 351.857 | 355.135 |
| generated-wide-16384 | extension | Kujo fd | 401.294 | 52.432 | 340.007 | 349.802 | 359.160 |
| generated-wide-16384 | extension | Paired kujo find | 405.613 | 52.182 | 341.526 | 352.006 | 361.724 |
| generated-wide-16384 | extension | Paired Kujo fd | 403.594 | 52.583 | 347.046 | 352.026 | 363.951 |
| generated-wide-16384 | extension | Blood bfd | 410.135 | 54.030 | 343.902 | 354.147 | 397.245 |
| generated-wide-16384 | traversal-only | kujo find | 401.287 | 50.813 | 342.303 | 350.631 | 353.332 |
| generated-wide-16384 | traversal-only | Kujo fd | 393.254 | 51.053 | 339.073 | 343.068 | 352.974 |
| generated-wide-16384 | traversal-only | Paired kujo find | 401.363 | 50.938 | 342.200 | 350.079 | 353.796 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 401.354 | 50.891 | 348.249 | 350.463 | 361.938 |
| generated-wide-16384 | traversal-only | Blood bfd | 400.589 | 53.348 | 343.029 | 347.385 | 381.742 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.957 | 0.733 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.189 | 1.080 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.722 | 0.773 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.830 | 0.863 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.073 | 1.009 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.209 | 0.204 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.187 | 0.166 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.194 | 0.176 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.202 | 0.179 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.330 | 0.247 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.846 | 0.993 | 2.018 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.832 | 0.967 | 2.224 |
| source | kujo-fd | cold | 8 | 7 | 30 | 2.016 | 1.058 | 1.440 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.006 | 1.148 | 2.019 |
| source | bfd | cold | 8 | 7 | 30 | 1.750 | 1.222 | 2.728 |
| source | kujo | warm | 8 | 7 | 30 | 0.453 | 0.279 | 1.152 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.572 | 0.380 | 1.421 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.487 | 0.285 | 1.255 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.489 | 0.347 | 1.186 |
| source | bfd | warm | 8 | 7 | 30 | 0.500 | 0.281 | 1.136 |
| wide | kujo | cold | 1 | 0 | 8210 | 420.757 | 71.797 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 445.792 | 68.545 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 434.847 | 77.431 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 417.529 | 67.046 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 406.182 | 63.028 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 41.448 | 20.572 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 43.640 | 21.741 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 34.787 | 17.214 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 37.058 | 18.331 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 38.854 | 19.373 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 431.985 | 89.720 | 2.026 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 450.544 | 89.203 | 2.255 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 430.779 | 89.516 | 2.344 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 428.623 | 87.587 | 1.979 |
| wide | bfd | cold | 8 | 7 | 8198 | 433.495 | 91.308 | 3.937 |
| wide | kujo | warm | 8 | 7 | 8210 | 147.899 | 73.788 | 1.961 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 147.685 | 74.111 | 1.969 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 149.189 | 74.243 | 2.071 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 145.801 | 72.700 | 2.076 |
| wide | bfd | warm | 8 | 7 | 8198 | 145.662 | 72.810 | 5.784 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.945 | 3.532 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.678 | 3.468 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.813 | 3.535 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.768 | 3.369 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.079 | 3.552 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.261 | 0.298 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.482 | 0.401 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.201 | 0.315 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.184 | 0.261 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.199 | 0.307 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.640 | 3.563 | 2.027 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.684 | 3.901 | 2.154 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.538 | 3.589 | 1.685 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.625 | 3.438 | 2.537 |
| source-default | bfd | cold | 8 | 7 | 30 | 2.442 | 3.620 | 3.490 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.491 | 0.379 | 1.491 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.590 | 0.644 | 1.747 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.507 | 0.449 | 1.263 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.444 | 0.356 | 1.539 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.424 | 0.335 | 1.304 |
| generated-default | kujo | cold | 1 | 0 | 314 | 15.388 | 11.044 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 21.378 | 14.301 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 22.972 | 15.309 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 19.486 | 13.589 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 21.859 | 15.030 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.796 | 1.172 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.528 | 1.093 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.539 | 1.021 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.372 | 0.959 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 3.680 | 1.400 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 20.314 | 15.816 | 46.882 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 21.746 | 16.453 | 47.952 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 21.713 | 16.601 | 47.603 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 20.488 | 15.251 | 47.246 |
| generated-default | bfd | cold | 8 | 7 | 314 | 21.914 | 17.101 | 42.061 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.860 | 2.692 | 18.499 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.804 | 2.590 | 18.133 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 6.026 | 2.712 | 18.210 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.013 | 2.473 | 19.264 |
| generated-default | bfd | warm | 8 | 7 | 314 | 6.111 | 2.900 | 16.998 |
