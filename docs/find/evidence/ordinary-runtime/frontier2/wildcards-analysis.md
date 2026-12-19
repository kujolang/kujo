Of 27 previous losses, 15 now win. 12 still lose and 52 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | -0.021549 | 0.264839 | 0.326903 | 3.687000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 1 | 0.015852 | -0.041393 | 0.019889 | 0.706000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.388085 | 0.085900 | 0.061473 | 2.278000 | 6 | -2 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.430485 | 0.001243 | -0.040080 | 2.209000 | 5 | -2 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.178993 | -1.126719 | 3.396759 | 3.089000 | -3 | 0 | -960 |
| Synthetic cold | kujo-source | all | kujo find | 1 | -0.687069 | 1.282243 | 2.745569 | 2.274000 | -3 | 0 | -1440 |
| Synthetic cold | kujo-source | extension | Kujo fd | 1 | -1.279618 | 0.683691 | 2.877027 | 2.135000 | -12 | 0 | -1592 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.021021 | -4.950211 | 3.588209 | 6.273000 | -16 | 0 | -1856 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.122260 | 2.230461 | -0.696680 | 2.410000 | 1 | 0 | -656 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.444748 | 0.780454 | 1.901093 | 4.564000 | -8 | -1 | -984 |
| Synthetic cold | kujo-source | regex | Kujo fd | 8 | -0.928354 | 11.013320 | 12.551608 | 3.447000 | -17 | -3 | -1816 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.112000 | 0.576840 | -2.958891 | 4.662000 | -6 | 0 | -1080 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.054786 | 0.867738 | 1.233361 | 7.843000 | -19 | 1 | -1800 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.266510 | 0.034502 | -2.950657 | 3.880000 | 1 | -3 | -584 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | -0.528627 | 8.210825 | 10.064648 | 3.714000 | -11 | -2 | -1032 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.282329 | 41.803493 | 34.786161 | 12.141000 | -4 | 0 | -968 |
| Synthetic cold | generated-30000 | default | Kujo fd | 1 | -0.691832 | 226.085803 | 180.019454 | 12.273000 | -13 | 0 | -1488 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -0.882375 | 45.539504 | 27.643546 | 26.378000 | -5 | 0 | -1456 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -1.836839 | 144.916290 | 85.647073 | 26.110000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | -1.825274 | 15.656149 | 22.504480 | 196.344000 | -6 | 1 | -1176 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -0.433644 | 9.781457 | 16.716054 | 37.888000 | -5 | 0 | -1456 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -0.369186 | 44.180973 | 55.688627 | 37.303000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -1.211932 | 37.619157 | 20.343585 | 24.653000 | 0 | 0 | -664 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | -2.400593 | 52.139426 | 28.870272 | 24.754000 | -12 | 0 | -1088 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.501371 | 2.141668 | -15.834855 | 17.321000 | 23 | -2 | -992 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.278634 | 29.277154 | 22.530796 | 34.600000 | 40 | -3 | -1104 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | -0.634032 | 1.518849 | 5.642402 | 34.076000 | 22 | 1 | -1552 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | -0.628574 | 13.166675 | 18.696491 | 35.009000 | 46 | 6 | -1384 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 8 | -1.228198 | 12.450262 | 18.105928 | 33.774000 | 19 | -7 | -1824 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 8 | -1.471529 | 75.573358 | 77.869049 | 48.390000 | 16 | -13 | -1808 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.260588 | -25.339306 | -57.378884 | 34.034000 | 45 | 9 | -592 |
| Synthetic cold | generated-30000 | first | kujo find | 8 | -0.598710 | 3.424902 | 5.695133 | 1.930000 | -5 | 0 | -1472 |
| Million entries warm | generated-1000000 | all | kujo find | 1 | -24.115989 | 244.190357 | 0.152540 | 402.028000 | 1 | 0 | 0 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -0.682545 | 121.546971 | 67.672369 | 543.305000 | -120 | -47 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 0.202015 | -22.191614 | -0.741777 | 541.027000 | -101 | -36 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.741678 | 1.950665 | -1.483164 | 53.579000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.629903 | 2.046700 | -1.482513 | 53.705000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.871696 | -4.264038 | -0.505021 | 61.653000 | -49 | -12 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -5.456428 | 260.183356 | 691.130957 | 156.332000 | -10 | 0 | -1560 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.877154 | -77.766666 | -303.616522 | 155.619000 | -19 | 0 | -2056 |
| Production cold | linux-6.12 | all | kujo find | 1 | 3.293697 | -757.700477 | 5.001574 | 148.839000 | -4 | 0 | -1456 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 3.216668 | -700.077452 | -581.655472 | 148.306000 | -14 | 0 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -1.787259 | 1108.379231 | 1928.467324 | 150.201000 | -2 | 0 | -1176 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -7.476833 | 477.783671 | 601.560916 | 148.660000 | -11 | 0 | -1600 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 1.727104 | 879.139464 | 1080.691907 | 174.100000 | -4 | 0 | -1456 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -1.515145 | 628.416049 | -47.231453 | 174.118000 | -13 | 0 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.135545 | -320.285108 | -151.683776 | 183.460000 | -37 | -3 | -1104 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | -3.310602 | 41.056928 | 14.645603 | 214.469000 | -49 | -9 | -1808 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -0.847531 | 23.165663 | -123.336024 | 183.349000 | -53 | -14 | -592 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -0.703903 | 80.365194 | -36.534556 | 183.385000 | -57 | -9 | -1040 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -3.129702 | 166.172354 | 253.657984 | 127.906000 | -2 | 0 | 592 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | -1.932445 | 223.673340 | -34.954184 | 109.199000 | -5 | 0 | -1456 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.708425 | 451.160262 | 117.435590 | 109.366000 | -14 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -2.313666 | 162.626694 | -279.093176 | 107.417000 | -13 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 1.928244 | 580.999637 | 491.080898 | 108.733000 | -4 | 0 | -1472 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -0.277577 | 604.651362 | 397.319412 | 108.994000 | -15 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.226545 | -678.187377 | 59.569580 | 232.806000 | -4 | 0 | -1176 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 6.153514 | 142.666036 | -702.939472 | 107.697000 | -1 | 0 | -664 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 3.632279 | 491.843276 | 613.243519 | 107.654000 | -12 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | first | kujo find | 1 | -0.971447 | 0.799374 | 2.347648 | 1.976000 | -6 | 0 | -1472 |
| Production cold | kubernetes-v1.32.0 | first | Kujo fd | 1 | -1.463367 | 0.145288 | 2.114497 | 1.812000 | -14 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -0.455351 | 9.516785 | 0.982495 | 161.078000 | -38 | -11 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -1.145818 | 26.977545 | 29.352706 | 160.102000 | -49 | -11 | 568 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -2.328479 | 57.774323 | 93.695021 | 133.822000 | -17 | -1 | -1104 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -2.344432 | 6.114334 | 41.575254 | 135.030000 | -18 | 4 | -1384 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -3.632332 | 15.225567 | -1.419319 | 294.064000 | -26 | -51 | -1088 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -4.411814 | 66.087653 | 39.189262 | 293.714000 | -40 | -42 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -1.999694 | 46.063942 | 5.834738 | 148.496000 | -30 | 2 | -1368 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 6.471078 | -350.428204 | -694.564026 | 95.867000 | -10 | 0 | -1560 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 0.799775 | -209.558621 | 508.256084 | 96.616000 | -19 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 9.942311 | 1227.486670 | 652.195952 | 97.459000 | -5 | 0 | -1456 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.833713 | 783.986297 | 921.469674 | 96.401000 | -15 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 0.339569 | -830.942195 | -455.976940 | 95.189000 | -2 | 0 | -1176 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.398973 | -230.902501 | -491.112049 | 93.559000 | -12 | 0 | -1088 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | -5.472343 | 0.582047 | 28.057736 | 117.596000 | -16 | -5 | -1368 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -4.589064 | 24.112499 | 70.097245 | 119.064000 | -14 | -6 | -1104 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -5.737827 | 18.015781 | 24.519964 | 117.653000 | -29 | -6 | -1552 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -4.672657 | 169.031372 | 116.611482 | 117.326000 | -14 | -2 | -592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -5.368812 | 154.232806 | 117.531422 | 117.466000 | -30 | -3 | -1040 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 14.519 | 3.089 | 9.392 | 11.465 | 37.999 |
| kujo-source | default | Kujo fd | 11.384 | 2.811 | 7.013 | 8.573 | 22.140 |
| kujo-source | default | Paired kujo find | 11.122 | 3.054 | 8.016 | 8.118 | 10.856 |
| kujo-source | default | Paired Kujo fd | 10.124 | 2.763 | 7.288 | 7.361 | 8.374 |
| kujo-source | default | Blood bfd | 15.645 | 3.151 | 10.354 | 12.494 | 18.299 |
| kujo-source | all | kujo find | 11.742 | 2.274 | 5.894 | 9.468 | 9.810 |
| kujo-source | all | Kujo fd | 7.650 | 2.064 | 4.770 | 5.586 | 5.873 |
| kujo-source | all | Paired kujo find | 8.996 | 2.254 | 6.177 | 6.742 | 8.112 |
| kujo-source | all | Paired Kujo fd | 7.665 | 2.034 | 5.447 | 5.512 | 5.692 |
| kujo-source | all | Blood bfd | 10.460 | 2.583 | 7.021 | 7.895 | 12.936 |
| kujo-source | extension | kujo find | 9.829 | 2.332 | 6.712 | 7.519 | 16.564 |
| kujo-source | extension | Kujo fd | 10.559 | 2.135 | 5.246 | 8.519 | 8.780 |
| kujo-source | extension | Paired kujo find | 8.742 | 2.311 | 6.101 | 6.431 | 6.596 |
| kujo-source | extension | Paired Kujo fd | 7.682 | 2.154 | 5.273 | 5.511 | 5.985 |
| kujo-source | extension | Blood bfd | 9.875 | 2.533 | 6.846 | 7.342 | 11.457 |
| kujo-source | regex | kujo find | 8.675 | 2.261 | 6.108 | 6.414 | 29.035 |
| kujo-source | regex | Kujo fd | 7.784 | 2.018 | 5.036 | 5.729 | 6.143 |
| kujo-source | regex | Paired kujo find | 8.626 | 2.158 | 6.041 | 6.511 | 6.818 |
| kujo-source | regex | Paired Kujo fd | 7.247 | 1.980 | 4.865 | 5.197 | 5.693 |
| kujo-source | regex | Blood bfd | 11.261 | 2.658 | 7.343 | 8.603 | 11.414 |
| kujo-source | metadata | kujo find | 10.069 | 3.166 | 6.461 | 6.903 | 7.086 |
| kujo-source | metadata | Kujo fd | 8.244 | 2.853 | 5.382 | 5.469 | 10.127 |
| kujo-source | metadata | Paired kujo find | 10.039 | 3.032 | 6.927 | 7.011 | 15.953 |
| kujo-source | metadata | Paired Kujo fd | 8.191 | 2.929 | 5.173 | 5.269 | 6.314 |
| kujo-source | metadata | Blood bfd | 12.245 | 3.379 | 6.430 | 8.940 | 11.294 |
| kujo-source | sorted | kujo find | 15.299 | 6.551 | 7.631 | 8.748 | 11.730 |
| kujo-source | sorted | Kujo fd | 16.078 | 6.273 | 6.678 | 9.253 | 11.315 |
| kujo-source | sorted | Paired kujo find | 13.718 | 6.590 | 6.874 | 7.128 | 7.343 |
| kujo-source | sorted | Paired Kujo fd | 12.490 | 6.292 | 6.175 | 6.198 | 110.958 |
| kujo-source | sorted | Blood bfd | 21.028 | 6.833 | 7.853 | 14.195 | 16.600 |
| kujo-source | traversal-only | kujo find | 13.381 | 2.410 | 10.445 | 10.945 | 23.901 |
| kujo-source | traversal-only | Kujo fd | 10.178 | 2.204 | 6.794 | 8.003 | 242.722 |
| kujo-source | traversal-only | Paired kujo find | 14.078 | 2.442 | 8.809 | 11.732 | 12.776 |
| kujo-source | traversal-only | Paired Kujo fd | 10.136 | 2.128 | 5.770 | 8.008 | 11.337 |
| kujo-source | traversal-only | Blood bfd | 11.150 | 2.698 | 8.162 | 8.464 | 10.259 |
| kujo-source | first | kujo find | 6.661 | 1.795 | 4.159 | 4.866 | 11.291 |
| kujo-source | first | Kujo fd | 4.816 | 1.651 | 3.102 | 3.165 | 5.119 |
| kujo-source | first | Paired kujo find | 23.162 | 1.843 | 3.796 | 21.319 | 90.477 |
| kujo-source | first | Paired Kujo fd | 5.379 | 1.671 | 3.127 | 3.700 | 5.208 |
| kujo-source | first | Blood bfd | 8.366 | 2.140 | 5.039 | 6.226 | 6.477 |
| kujo-source | startup | kujo find | 4.702 | 1.558 | 3.022 | 3.076 | 4.079 |
| kujo-source | startup | Kujo fd | 4.240 | 1.522 | 2.610 | 2.731 | 3.098 |
| kujo-source | startup | Paired kujo find | 5.692 | 1.535 | 3.146 | 4.157 | 7.014 |
| kujo-source | startup | Paired Kujo fd | 4.589 | 1.477 | 2.691 | 3.117 | 3.603 |
| kujo-source | startup | Blood bfd | 21.556 | 1.946 | 4.154 | 19.569 | 24.837 |
| generated-30000 | default | kujo find | 97.255 | 12.141 | 47.164 | 85.114 | 197.673 |
| generated-30000 | default | Kujo fd | 281.538 | 12.273 | 109.630 | 269.380 | 473.811 |
| generated-30000 | default | Paired kujo find | 62.469 | 11.974 | 41.975 | 50.515 | 57.415 |
| generated-30000 | default | Paired Kujo fd | 101.518 | 11.800 | 45.262 | 89.718 | 130.755 |
| generated-30000 | default | Blood bfd | 55.452 | 12.658 | 39.087 | 43.092 | 88.640 |
| generated-30000 | all | kujo find | 160.137 | 26.378 | 99.237 | 134.188 | 180.577 |
| generated-30000 | all | Kujo fd | 259.513 | 26.110 | 181.795 | 233.133 | 276.681 |
| generated-30000 | all | Paired kujo find | 132.493 | 26.067 | 101.205 | 106.471 | 700.390 |
| generated-30000 | all | Paired Kujo fd | 173.866 | 26.033 | 102.753 | 147.774 | 373.576 |
| generated-30000 | all | Blood bfd | 114.597 | 27.197 | 87.018 | 87.400 | 133.234 |
| generated-30000 | extension | kujo find | 108.295 | 25.157 | 74.858 | 83.138 | 92.613 |
| generated-30000 | extension | Kujo fd | 131.108 | 25.020 | 82.052 | 106.088 | 258.508 |
| generated-30000 | extension | Paired kujo find | 111.627 | 25.948 | 73.882 | 86.330 | 191.318 |
| generated-30000 | extension | Paired Kujo fd | 122.245 | 25.025 | 88.896 | 97.425 | 374.405 |
| generated-30000 | extension | Blood bfd | 136.691 | 26.144 | 99.333 | 110.547 | 241.588 |
| generated-30000 | regex | kujo find | 299.394 | 25.666 | 182.290 | 273.809 | 459.613 |
| generated-30000 | regex | Kujo fd | 150.509 | 25.838 | 76.423 | 124.313 | 327.325 |
| generated-30000 | regex | Paired kujo find | 392.288 | 26.283 | 137.074 | 366.005 | 782.951 |
| generated-30000 | regex | Paired Kujo fd | 203.193 | 25.015 | 112.871 | 177.682 | 217.828 |
| generated-30000 | regex | Blood bfd | 413.858 | 27.688 | 123.277 | 386.170 | 481.167 |
| generated-30000 | metadata | kujo find | 423.496 | 196.344 | 168.752 | 226.828 | 333.704 |
| generated-30000 | metadata | Kujo fd | 383.305 | 196.820 | 86.519 | 186.485 | 188.179 |
| generated-30000 | metadata | Paired kujo find | 400.991 | 196.291 | 164.296 | 205.115 | 320.105 |
| generated-30000 | metadata | Paired Kujo fd | 343.421 | 195.448 | 114.055 | 148.744 | 262.395 |
| generated-30000 | metadata | Blood bfd | 407.840 | 201.760 | 189.533 | 206.591 | 233.147 |
| generated-30000 | sorted | kujo find | 151.918 | 37.888 | 74.552 | 113.987 | 157.587 |
| generated-30000 | sorted | Kujo fd | 186.317 | 37.303 | 77.111 | 149.467 | 283.878 |
| generated-30000 | sorted | Paired kujo find | 135.202 | 36.952 | 84.385 | 98.370 | 115.096 |
| generated-30000 | sorted | Paired Kujo fd | 130.629 | 36.718 | 72.687 | 93.911 | 147.969 |
| generated-30000 | sorted | Blood bfd | 142.136 | 38.605 | 87.388 | 103.184 | 122.788 |
| generated-30000 | traversal-only | kujo find | 151.646 | 24.653 | 109.117 | 127.168 | 254.556 |
| generated-30000 | traversal-only | Kujo fd | 166.166 | 24.754 | 108.638 | 141.522 | 484.939 |
| generated-30000 | traversal-only | Paired kujo find | 131.303 | 24.680 | 103.508 | 106.623 | 241.286 |
| generated-30000 | traversal-only | Paired Kujo fd | 137.296 | 24.306 | 94.689 | 112.990 | 188.281 |
| generated-30000 | traversal-only | Blood bfd | 114.027 | 26.353 | 72.790 | 87.659 | 119.303 |
| generated-30000 | first | kujo find | 6.035 | 1.839 | 3.912 | 4.212 | 6.990 |
| generated-30000 | first | Kujo fd | 4.574 | 1.675 | 2.858 | 2.899 | 2.985 |
| generated-30000 | first | Paired kujo find | 5.750 | 1.870 | 3.656 | 3.880 | 4.426 |
| generated-30000 | first | Paired Kujo fd | 4.928 | 1.671 | 2.972 | 3.197 | 3.721 |
| generated-30000 | first | Blood bfd | 7.364 | 2.111 | 4.764 | 5.253 | 5.827 |
| generated-30000 | startup | kujo find | 5.067 | 1.677 | 2.673 | 3.519 | 3.807 |
| generated-30000 | startup | Kujo fd | 4.267 | 1.596 | 2.322 | 2.671 | 6.649 |
| generated-30000 | startup | Paired kujo find | 4.500 | 1.618 | 2.748 | 2.882 | 2.976 |
| generated-30000 | startup | Paired Kujo fd | 4.253 | 1.536 | 2.553 | 2.607 | 3.488 |
| generated-30000 | startup | Blood bfd | 6.387 | 2.066 | 3.982 | 4.408 | 5.288 |
| linux-6.12 | default | kujo find | 1731.089 | 156.332 | 777.779 | 1574.757 | 2677.907 |
| linux-6.12 | default | Kujo fd | 1393.139 | 155.619 | 737.462 | 1237.040 | 2217.737 |
| linux-6.12 | default | Paired kujo find | 1039.959 | 155.330 | 869.798 | 885.194 | 1326.255 |
| linux-6.12 | default | Paired Kujo fd | 1696.756 | 156.678 | 888.669 | 1540.078 | 2189.651 |
| linux-6.12 | default | Blood bfd | 1470.906 | 158.126 | 886.943 | 1312.780 | 1777.304 |
| linux-6.12 | all | kujo find | 1545.812 | 148.839 | 1008.856 | 1397.581 | 3831.808 |
| linux-6.12 | all | Kujo fd | 1603.435 | 148.306 | 1008.397 | 1455.568 | 4484.336 |
| linux-6.12 | all | Paired kujo find | 1540.810 | 147.909 | 881.237 | 1392.901 | 3703.679 |
| linux-6.12 | all | Paired Kujo fd | 2185.091 | 150.874 | 1476.025 | 2034.217 | 2404.071 |
| linux-6.12 | all | Blood bfd | 2303.513 | 156.535 | 1054.989 | 2146.978 | 2496.674 |
| linux-6.12 | extension | kujo find | 3390.572 | 150.201 | 890.859 | 3236.056 | 3662.019 |
| linux-6.12 | extension | Kujo fd | 2759.976 | 148.660 | 1569.323 | 2610.498 | 4292.608 |
| linux-6.12 | extension | Paired kujo find | 1462.104 | 146.268 | 1302.260 | 1315.836 | 3992.683 |
| linux-6.12 | extension | Paired Kujo fd | 2158.415 | 146.934 | 1475.009 | 2012.000 | 5424.253 |
| linux-6.12 | extension | Blood bfd | 2282.193 | 151.401 | 1399.187 | 2130.792 | 2474.372 |
| linux-6.12 | regex | kujo find | 1887.097 | 145.828 | 1551.109 | 1741.545 | 1813.626 |
| linux-6.12 | regex | Kujo fd | 1960.727 | 146.746 | 984.809 | 1813.981 | 2129.036 |
| linux-6.12 | regex | Paired kujo find | 2879.153 | 148.085 | 1128.265 | 2730.817 | 3166.386 |
| linux-6.12 | regex | Paired Kujo fd | 2199.492 | 146.057 | 1279.425 | 2053.980 | 3200.089 |
| linux-6.12 | regex | Blood bfd | 2691.768 | 156.079 | 1155.849 | 2534.868 | 3924.480 |
| linux-6.12 | metadata | kujo find | 2615.175 | 580.076 | 1151.603 | 2032.867 | 2120.569 |
| linux-6.12 | metadata | Kujo fd | 1873.485 | 578.999 | 925.056 | 1288.567 | 4054.481 |
| linux-6.12 | metadata | Paired kujo find | 2794.355 | 582.495 | 1344.512 | 2213.403 | 4634.209 |
| linux-6.12 | metadata | Paired Kujo fd | 3311.588 | 583.758 | 2113.063 | 2725.143 | 6199.798 |
| linux-6.12 | metadata | Blood bfd | 2666.442 | 599.177 | 1709.668 | 2067.747 | 4746.288 |
| linux-6.12 | sorted | kujo find | 3163.122 | 174.100 | 1199.269 | 2988.988 | 4688.642 |
| linux-6.12 | sorted | Kujo fd | 2912.399 | 174.118 | 1405.775 | 2736.708 | 2960.086 |
| linux-6.12 | sorted | Paired kujo find | 2082.431 | 176.067 | 1432.197 | 1904.935 | 5422.600 |
| linux-6.12 | sorted | Paired Kujo fd | 2959.631 | 176.162 | 2272.297 | 2784.573 | 4621.791 |
| linux-6.12 | sorted | Blood bfd | 2283.983 | 179.559 | 1472.251 | 2105.642 | 5568.441 |
| linux-6.12 | traversal-only | kujo find | 1889.839 | 147.000 | 1270.726 | 1743.702 | 2314.445 |
| linux-6.12 | traversal-only | Kujo fd | 1664.689 | 146.169 | 1413.169 | 1519.469 | 2314.941 |
| linux-6.12 | traversal-only | Paired kujo find | 2605.618 | 147.145 | 1808.053 | 2457.453 | 3278.946 |
| linux-6.12 | traversal-only | Paired Kujo fd | 2318.473 | 146.813 | 1192.565 | 2170.100 | 2482.593 |
| linux-6.12 | traversal-only | Blood bfd | 2323.997 | 154.557 | 1045.567 | 2168.114 | 3067.402 |
| linux-6.12 | first | kujo find | 7.139 | 1.851 | 4.425 | 5.327 | 62.433 |
| linux-6.12 | first | Kujo fd | 5.943 | 1.623 | 3.057 | 4.345 | 47.965 |
| linux-6.12 | first | Paired kujo find | 6.363 | 1.763 | 4.329 | 4.561 | 5.205 |
| linux-6.12 | first | Paired Kujo fd | 5.115 | 1.657 | 3.317 | 3.504 | 44.005 |
| linux-6.12 | first | Blood bfd | 8.382 | 2.166 | 5.196 | 6.180 | 8.343 |
| linux-6.12 | startup | kujo find | 4.763 | 1.557 | 3.108 | 3.224 | 3.843 |
| linux-6.12 | startup | Kujo fd | 4.830 | 1.501 | 2.497 | 3.350 | 74.790 |
| linux-6.12 | startup | Paired kujo find | 4.711 | 1.555 | 2.877 | 3.186 | 16.909 |
| linux-6.12 | startup | Paired Kujo fd | 4.438 | 1.499 | 2.635 | 2.871 | 3.725 |
| linux-6.12 | startup | Blood bfd | 19.849 | 1.978 | 4.766 | 17.887 | 34.030 |
| kubernetes-v1.32.0 | default | kujo find | 1231.759 | 127.639 | 807.741 | 1104.120 | 3090.099 |
| kubernetes-v1.32.0 | default | Kujo fd | 1996.522 | 127.906 | 816.065 | 1868.947 | 2723.942 |
| kubernetes-v1.32.0 | default | Paired kujo find | 1671.966 | 130.095 | 912.717 | 1541.871 | 2699.889 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1742.864 | 130.617 | 667.574 | 1612.247 | 2677.238 |
| kubernetes-v1.32.0 | default | Blood bfd | 1830.350 | 125.420 | 721.331 | 1704.930 | 2596.283 |
| kubernetes-v1.32.0 | all | kujo find | 1281.227 | 109.199 | 1027.858 | 1170.940 | 1477.958 |
| kubernetes-v1.32.0 | all | Kujo fd | 1508.714 | 109.366 | 1089.210 | 1400.114 | 2238.669 |
| kubernetes-v1.32.0 | all | Paired kujo find | 1316.182 | 109.770 | 658.247 | 1208.311 | 1694.265 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 1391.279 | 108.454 | 1120.048 | 1282.825 | 2216.303 |
| kubernetes-v1.32.0 | all | Blood bfd | 1057.554 | 110.574 | 891.014 | 947.513 | 2330.565 |
| kubernetes-v1.32.0 | extension | kujo find | 1058.128 | 107.044 | 783.713 | 951.084 | 1230.892 |
| kubernetes-v1.32.0 | extension | Kujo fd | 1499.894 | 107.417 | 1106.466 | 1391.549 | 1590.826 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 1164.882 | 109.089 | 740.713 | 1057.475 | 1767.576 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 1778.987 | 108.123 | 1031.303 | 1671.216 | 2101.422 |
| kubernetes-v1.32.0 | extension | Blood bfd | 1337.267 | 108.971 | 671.385 | 1228.574 | 1766.629 |
| kubernetes-v1.32.0 | regex | kujo find | 1663.336 | 108.733 | 1254.362 | 1554.603 | 2400.812 |
| kubernetes-v1.32.0 | regex | Kujo fd | 1686.988 | 108.994 | 1367.131 | 1575.387 | 1853.774 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 1172.255 | 108.223 | 743.790 | 1063.745 | 1954.778 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 1289.668 | 108.412 | 1064.339 | 1180.141 | 2388.067 |
| kubernetes-v1.32.0 | regex | Blood bfd | 1082.336 | 110.889 | 667.354 | 971.312 | 4462.194 |
| kubernetes-v1.32.0 | metadata | kujo find | 1638.319 | 232.806 | 647.485 | 1405.513 | 1787.861 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1595.861 | 231.514 | 782.762 | 1360.714 | 1681.036 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1578.750 | 233.062 | 897.949 | 1346.221 | 1815.620 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1702.109 | 232.538 | 1307.287 | 1469.571 | 2313.945 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 2316.507 | 239.855 | 770.172 | 2079.549 | 3130.872 |
| kubernetes-v1.32.0 | sorted | kujo find | 966.168 | 119.641 | 736.286 | 846.527 | 916.420 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 797.913 | 119.332 | 609.821 | 678.581 | 1583.121 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 1333.395 | 121.100 | 623.921 | 1212.295 | 1897.623 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1009.373 | 119.868 | 795.406 | 890.222 | 1308.808 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 1503.948 | 122.658 | 885.278 | 1382.483 | 2152.074 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 1244.582 | 107.697 | 913.520 | 1137.668 | 2273.800 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 1593.759 | 107.654 | 1075.195 | 1486.418 | 1964.435 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 1947.521 | 109.543 | 712.003 | 1840.624 | 2704.078 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 980.516 | 106.436 | 696.436 | 874.220 | 1256.749 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 1101.916 | 109.994 | 889.491 | 992.541 | 2502.942 |
| kubernetes-v1.32.0 | first | kujo find | 8.578 | 1.976 | 4.344 | 6.602 | 47.252 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.924 | 1.812 | 3.436 | 6.154 | 204.906 |
| kubernetes-v1.32.0 | first | Paired kujo find | 6.230 | 1.897 | 4.010 | 4.321 | 5.013 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.809 | 1.805 | 3.710 | 4.004 | 13.080 |
| kubernetes-v1.32.0 | first | Blood bfd | 7.779 | 2.255 | 5.044 | 5.599 | 6.304 |
| kubernetes-v1.32.0 | startup | kujo find | 5.029 | 1.629 | 3.263 | 3.400 | 5.935 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.459 | 1.542 | 2.682 | 2.875 | 3.276 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.070 | 1.630 | 3.005 | 3.508 | 100.537 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 4.541 | 1.628 | 2.723 | 2.997 | 26.118 |
| kubernetes-v1.32.0 | startup | Blood bfd | 7.104 | 2.031 | 4.397 | 5.073 | 5.750 |
| generated-wide-16384 | default | kujo find | 1633.596 | 95.867 | 121.618 | 1537.729 | 3316.708 |
| generated-wide-16384 | default | Kujo fd | 1774.466 | 96.616 | 1463.131 | 1677.850 | 3107.169 |
| generated-wide-16384 | default | Paired kujo find | 2328.160 | 98.037 | 1796.109 | 2232.249 | 3151.081 |
| generated-wide-16384 | default | Paired Kujo fd | 1266.210 | 94.850 | 604.816 | 1171.360 | 1737.928 |
| generated-wide-16384 | default | Blood bfd | 1984.024 | 100.787 | 1004.723 | 1883.237 | 3903.529 |
| generated-wide-16384 | all | kujo find | 2351.754 | 97.459 | 1120.475 | 2253.353 | 3864.213 |
| generated-wide-16384 | all | Kujo fd | 1908.254 | 96.401 | 808.940 | 1812.771 | 2639.959 |
| generated-wide-16384 | all | Paired kujo find | 1699.558 | 95.794 | 625.495 | 1601.571 | 2573.782 |
| generated-wide-16384 | all | Paired Kujo fd | 986.784 | 95.525 | 784.286 | 891.259 | 1686.213 |
| generated-wide-16384 | all | Blood bfd | 1124.267 | 98.224 | 628.230 | 1026.043 | 1323.273 |
| generated-wide-16384 | extension | kujo find | 941.971 | 95.189 | 651.239 | 846.574 | 1204.459 |
| generated-wide-16384 | extension | Kujo fd | 1168.045 | 94.506 | 767.735 | 1072.488 | 1299.406 |
| generated-wide-16384 | extension | Paired kujo find | 1397.948 | 95.872 | 585.665 | 1298.611 | 2926.284 |
| generated-wide-16384 | extension | Paired Kujo fd | 1117.299 | 95.408 | 757.860 | 1021.891 | 1204.367 |
| generated-wide-16384 | extension | Blood bfd | 1772.913 | 99.192 | 622.058 | 1672.252 | 2071.580 |
| generated-wide-16384 | traversal-only | kujo find | 853.852 | 93.209 | 596.410 | 760.643 | 2043.554 |
| generated-wide-16384 | traversal-only | Kujo fd | 919.539 | 93.559 | 758.807 | 826.202 | 3091.882 |
| generated-wide-16384 | traversal-only | Paired kujo find | 1142.650 | 94.108 | 814.791 | 1048.910 | 1593.213 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 1410.651 | 93.894 | 797.242 | 1316.757 | 2744.642 |
| generated-wide-16384 | traversal-only | Blood bfd | 1150.442 | 96.856 | 555.687 | 1051.731 | 1635.741 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.985 | 0.931 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.608 | 0.846 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.638 | 0.871 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.672 | 0.909 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.735 | 0.831 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.640 | 0.385 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.524 | 0.320 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.532 | 0.322 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.548 | 0.356 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.526 | 0.309 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.387 | 1.167 | 2.266 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.337 | 1.355 | 3.136 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.521 | 1.402 | 2.051 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.313 | 1.162 | 1.876 |
| source | bfd | cold | 8 | 7 | 30 | 4.564 | 2.008 | 9.883 |
| source | kujo | warm | 8 | 7 | 30 | 1.062 | 0.639 | 3.362 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.153 | 0.736 | 3.277 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.156 | 0.699 | 3.312 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.076 | 0.697 | 2.927 |
| source | bfd | warm | 8 | 7 | 30 | 1.119 | 0.638 | 3.902 |
| wide | kujo | cold | 1 | 0 | 8210 | 3396.628 | 111.789 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 1420.606 | 113.591 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 1119.907 | 112.475 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 1363.152 | 113.052 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 1907.728 | 116.483 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 138.076 | 68.298 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 145.490 | 72.334 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 132.212 | 65.526 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 145.308 | 72.128 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 145.112 | 71.672 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 2042.621 | 204.229 | 3.981 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1965.442 | 334.918 | 4.438 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1022.944 | 206.761 | 4.479 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1330.267 | 197.209 | 3.491 |
| wide | bfd | cold | 8 | 7 | 8198 | 5895.892 | 202.197 | 169.702 |
| wide | kujo | warm | 8 | 7 | 8210 | 394.542 | 196.758 | 4.107 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 393.680 | 196.383 | 3.838 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 392.493 | 195.724 | 4.687 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 389.029 | 193.700 | 3.631 |
| wide | bfd | warm | 8 | 7 | 8198 | 398.422 | 197.238 | 5.929 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.478 | 2.421 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.668 | 2.393 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.494 | 2.422 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.968 | 2.804 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.511 | 2.307 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.526 | 0.591 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.522 | 0.652 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.611 | 0.703 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.553 | 0.598 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.554 | 0.543 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.178 | 2.879 | 1.972 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 46.803 | 47.252 | 268.234 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.440 | 3.039 | 2.339 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.636 | 15.157 | 2.263 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.718 | 3.188 | 7.421 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.159 | 0.986 | 3.420 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.100 | 0.872 | 4.157 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.246 | 0.893 | 2.641 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.099 | 0.849 | 3.253 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.139 | 0.882 | 4.409 |
| generated-default | kujo | cold | 1 | 0 | 314 | 42.984 | 17.998 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 33.403 | 18.659 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 162.140 | 19.612 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 30.234 | 18.436 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 34.955 | 19.262 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 6.647 | 3.091 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 6.550 | 3.011 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 6.586 | 3.058 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 6.792 | 3.122 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 7.451 | 3.377 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 55.351 | 39.017 | 109.487 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 48.084 | 39.451 | 100.174 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 54.644 | 37.002 | 118.296 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 77.963 | 49.739 | 121.859 |
| generated-default | bfd | cold | 8 | 7 | 314 | 342.207 | 82.309 | 140.040 |
| generated-default | kujo | warm | 8 | 7 | 314 | 13.286 | 6.397 | 56.284 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.300 | 6.320 | 57.634 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.535 | 6.390 | 57.098 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 12.993 | 6.451 | 60.001 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.354 | 6.056 | 49.289 |
