Of 27 previous losses, 18 now win. 9 still lose and 45 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | kujo find | 1 | 0.015852 | -0.106911 | -0.019730 | 0.740000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.388085 | 0.085890 | 0.065509 | 2.485000 | -10 | -3 | 0 |
| Synthetic warm | kujo-source | metadata | Kujo fd | 8 | -0.430485 | 0.019951 | 0.072209 | 2.332000 | -4 | -3 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.178993 | 5.444730 | 6.897063 | 3.388000 | -4 | 0 | -968 |
| Synthetic cold | kujo-source | default | Kujo fd | 1 | -0.730539 | 0.438382 | -6.638292 | 3.016000 | -12 | 0 | -1480 |
| Synthetic cold | kujo-source | extension | Kujo fd | 1 | -1.279618 | 0.319603 | 2.588247 | 2.358000 | -11 | 0 | -1592 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -0.129193 | 6.233217 | 5.552379 | 6.664000 | -4 | 0 | -1448 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.021021 | -0.728981 | -0.699837 | 6.965000 | -14 | 0 | -1840 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.444748 | 0.024888 | -0.326342 | 4.721000 | -7 | 0 | -992 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | -0.060013 | 3.796730 | 0.145099 | 4.435000 | -18 | -2 | -1504 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.112000 | 0.214700 | -74.766444 | 4.745000 | -9 | -1 | -1072 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.054786 | -18.630868 | -3.162233 | 8.137000 | -24 | -3 | -1800 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.266510 | -7.113184 | 0.780201 | 3.982000 | 9 | -3 | -584 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.282329 | -19.887503 | -41.829181 | 12.791000 | -4 | 0 | -968 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -1.836839 | 58.973746 | 31.303727 | 25.922000 | -14 | 0 | -1856 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | -2.242154 | 24.085571 | 88.371234 | 25.552000 | -15 | 0 | -1872 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -0.433644 | 149.823693 | 166.772864 | 38.881000 | -5 | 0 | -1456 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -0.369186 | 99.054068 | 110.331089 | 38.547000 | -15 | 1 | -1856 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.501371 | 6.985500 | 7.397552 | 18.281000 | 9 | -3 | -992 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | -0.197369 | 0.948772 | 2.096124 | 36.099000 | 50 | 5 | -1368 |
| Synthetic cold | generated-30000 | all | Kujo fd | 8 | -0.739906 | 4.897778 | 5.756344 | 36.209000 | 40 | -1 | -1808 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.278634 | -10.816778 | -4.593975 | 36.221000 | 40 | 7 | -1104 |
| Synthetic cold | generated-30000 | metadata | kujo find | 8 | -1.241527 | 1.554973 | 25.823949 | 243.514000 | 8 | 17 | -1088 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 8 | -1.683188 | 28.338406 | 45.258554 | 244.626000 | -2 | -19 | -1528 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.260588 | -9.991927 | 1.432112 | 33.842000 | 32 | 6 | -592 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | -0.355801 | 55.439501 | 66.721917 | 35.113000 | 50 | 4 | -1040 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 0.202015 | -24.121102 | -4.401185 | 546.198000 | -79 | -89 | 0 |
| Production warm | linux-6.12 | default | kujo find | 1 | -2.573233 | 11.945861 | 16.315219 | 66.229000 | 1 | -1 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.741678 | 3.212304 | -0.106771 | 56.625000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.629903 | 3.677696 | 0.088814 | 57.098000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 8 | -0.546342 | 0.011688 | 0.766268 | 75.541000 | -24 | -8 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.871696 | -2.312972 | 0.150948 | 65.618000 | -55 | -19 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -5.456428 | 1495.570535 | 1095.459007 | 161.679000 | -10 | 0 | -1560 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.877154 | 317.074412 | 123.425957 | 158.215000 | -19 | 0 | -2056 |
| Production cold | linux-6.12 | all | kujo find | 1 | 3.293697 | -149.654578 | -200.226496 | 154.485000 | -7 | 1 | -1456 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 3.216668 | 180.468119 | 175.464951 | 151.721000 | -15 | 0 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -1.787259 | 1588.618205 | 1590.841005 | 148.524000 | -2 | 0 | -1176 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -7.476833 | 130.678622 | 160.979612 | 147.549000 | -14 | 0 | -1600 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -5.936673 | 124.622331 | 79.941824 | 148.105000 | -6 | 0 | -1472 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -11.651589 | 867.292187 | 312.588170 | 585.012000 | -2 | 0 | -1176 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -15.015362 | 278.651602 | 361.465917 | 584.027000 | -16 | -1 | -1584 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 1.727104 | 338.469329 | 127.417679 | 174.000000 | -6 | 0 | -1456 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -1.515145 | 104.892134 | 216.650303 | 173.904000 | -15 | 0 | -1856 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -5.397852 | 775.494445 | 30.244085 | 149.443000 | 0 | 0 | -664 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -6.616843 | 154.179000 | -145.281158 | 147.116000 | -10 | 0 | -1088 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.135545 | -3.362347 | -24.987599 | 191.526000 | -43 | -1 | -1104 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -0.519801 | 21.519819 | -25.601648 | 191.278000 | -51 | 3 | -1552 |
| Production cold | linux-6.12 | metadata | Kujo fd | 8 | -3.467812 | 8.061026 | 44.622463 | 735.609000 | -49 | -199 | -1528 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -0.847531 | 179.487972 | 321.385028 | 190.566000 | -36 | -11 | -592 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -6.945784 | 32.780715 | 92.604412 | 131.164000 | 7 | 0 | 1376 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -2.367082 | 1143.157026 | 1212.192896 | 109.482000 | -3 | 0 | -1176 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -2.313666 | 438.655122 | -333.730865 | 108.810000 | -14 | 0 | -1600 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 1.928244 | -151.801517 | -100.236706 | 108.592000 | -5 | 0 | -1472 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -0.277577 | 143.698109 | 50.236293 | 108.622000 | -15 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.226545 | -613.116790 | -285.461666 | 235.735000 | -5 | 1 | -1176 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -4.783620 | 199.171901 | -123.111960 | 124.780000 | -6 | -1 | -1456 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -14.092929 | 107.035874 | -146.072917 | 125.421000 | -15 | -1 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 6.153514 | -888.781564 | -128.371252 | 109.077000 | 0 | 0 | -664 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 3.632279 | -786.232186 | -165.693600 | 110.663000 | -9 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -1.145818 | 68.683179 | 70.207741 | 163.583000 | -33 | 3 | 568 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 6.471078 | -330.366353 | -425.179757 | 98.058000 | -10 | 0 | -1560 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 0.799775 | 106.344586 | 371.059451 | 99.192000 | -19 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 9.942311 | -454.393488 | -1661.098263 | 96.122000 | -5 | 0 | -1456 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.833713 | -365.295231 | -867.099024 | 96.052000 | -14 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 0.339569 | 575.016539 | 668.759207 | 98.437000 | -2 | 0 | -1176 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -2.810397 | 110.234082 | 132.849704 | 96.894000 | -13 | 0 | -1600 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -1.534888 | 195.341693 | 126.362370 | 96.314000 | -1 | 0 | -664 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.398973 | 178.701816 | -88.385363 | 97.590000 | -10 | 0 | -1088 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | -7.008065 | 0.726107 | 18.325028 | 119.168000 | -30 | -5 | -1584 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | -7.489100 | 2.809542 | 24.538358 | 118.844000 | -37 | -7 | -2080 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -4.672657 | 59.204945 | 19.086404 | 119.434000 | -16 | 2 | -592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -5.368812 | 2.415382 | -21.286299 | 118.385000 | -33 | -3 | -1040 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 18.742 | 3.388 | 9.033 | 15.344 | 59.991 |
| kujo-source | default | Kujo fd | 13.735 | 3.016 | 7.598 | 10.719 | 11.882 |
| kujo-source | default | Paired kujo find | 11.845 | 3.301 | 8.399 | 8.591 | 10.509 |
| kujo-source | default | Paired Kujo fd | 20.374 | 3.266 | 7.431 | 17.108 | 67.596 |
| kujo-source | default | Blood bfd | 13.297 | 3.459 | 9.801 | 9.838 | 46.046 |
| kujo-source | all | kujo find | 8.983 | 2.429 | 5.935 | 6.599 | 7.826 |
| kujo-source | all | Kujo fd | 10.582 | 2.252 | 5.158 | 8.330 | 14.945 |
| kujo-source | all | Paired kujo find | 110.707 | 2.717 | 8.668 | 107.973 | 138.744 |
| kujo-source | all | Paired Kujo fd | 8.072 | 2.330 | 5.169 | 5.742 | 138.562 |
| kujo-source | all | Blood bfd | 17.565 | 2.825 | 9.078 | 14.534 | 16.560 |
| kujo-source | extension | kujo find | 10.219 | 2.583 | 7.016 | 7.636 | 7.783 |
| kujo-source | extension | Kujo fd | 10.842 | 2.358 | 5.726 | 8.484 | 15.026 |
| kujo-source | extension | Paired kujo find | 10.426 | 2.550 | 6.976 | 7.859 | 8.629 |
| kujo-source | extension | Paired Kujo fd | 8.254 | 2.354 | 5.761 | 5.842 | 7.338 |
| kujo-source | extension | Blood bfd | 10.523 | 2.771 | 6.793 | 7.715 | 11.346 |
| kujo-source | regex | kujo find | 12.968 | 2.549 | 6.830 | 10.419 | 39.578 |
| kujo-source | regex | Kujo fd | 7.154 | 2.160 | 4.985 | 5.060 | 13.797 |
| kujo-source | regex | Paired kujo find | 8.885 | 2.392 | 6.093 | 6.512 | 7.309 |
| kujo-source | regex | Paired Kujo fd | 8.073 | 2.413 | 5.051 | 5.819 | 188.592 |
| kujo-source | regex | Blood bfd | 13.896 | 2.885 | 8.200 | 11.011 | 37.284 |
| kujo-source | metadata | kujo find | 10.800 | 3.255 | 7.297 | 7.426 | 9.221 |
| kujo-source | metadata | Kujo fd | 8.852 | 3.062 | 5.394 | 5.790 | 24.835 |
| kujo-source | metadata | Paired kujo find | 22.394 | 3.505 | 6.330 | 18.889 | 59.837 |
| kujo-source | metadata | Paired Kujo fd | 15.397 | 3.331 | 6.912 | 12.066 | 115.149 |
| kujo-source | metadata | Blood bfd | 276.321 | 4.113 | 7.373 | 272.104 | 286.493 |
| kujo-source | sorted | kujo find | 21.857 | 6.664 | 7.518 | 15.193 | 269.734 |
| kujo-source | sorted | Kujo fd | 14.895 | 6.965 | 6.390 | 7.930 | 37.154 |
| kujo-source | sorted | Paired kujo find | 16.305 | 6.915 | 6.501 | 9.428 | 15.087 |
| kujo-source | sorted | Paired Kujo fd | 15.595 | 7.004 | 6.653 | 8.696 | 19.434 |
| kujo-source | sorted | Blood bfd | 15.624 | 7.176 | 7.617 | 8.448 | 12.275 |
| kujo-source | traversal-only | kujo find | 9.441 | 2.564 | 6.805 | 6.977 | 7.122 |
| kujo-source | traversal-only | Kujo fd | 9.353 | 2.332 | 6.362 | 7.033 | 13.344 |
| kujo-source | traversal-only | Paired kujo find | 10.144 | 2.493 | 6.453 | 7.555 | 7.794 |
| kujo-source | traversal-only | Paired Kujo fd | 8.827 | 2.563 | 5.550 | 6.264 | 127.283 |
| kujo-source | traversal-only | Blood bfd | 10.273 | 2.898 | 7.189 | 7.481 | 7.946 |
| kujo-source | first | kujo find | 6.996 | 1.956 | 4.564 | 5.056 | 6.004 |
| kujo-source | first | Kujo fd | 5.026 | 1.812 | 3.190 | 3.249 | 3.804 |
| kujo-source | first | Paired kujo find | 6.185 | 1.976 | 4.184 | 4.247 | 22.767 |
| kujo-source | first | Paired Kujo fd | 5.604 | 1.900 | 3.363 | 3.755 | 4.424 |
| kujo-source | first | Blood bfd | 9.155 | 2.328 | 6.379 | 6.904 | 276.385 |
| kujo-source | startup | kujo find | 4.898 | 1.703 | 3.145 | 3.236 | 3.279 |
| kujo-source | startup | Kujo fd | 5.331 | 1.639 | 2.981 | 3.692 | 4.100 |
| kujo-source | startup | Paired kujo find | 4.856 | 1.706 | 2.905 | 3.150 | 3.167 |
| kujo-source | startup | Paired Kujo fd | 4.804 | 1.755 | 2.859 | 3.047 | 3.321 |
| kujo-source | startup | Blood bfd | 9.783 | 2.120 | 4.534 | 7.663 | 14.123 |
| generated-30000 | default | kujo find | 99.843 | 12.791 | 44.789 | 87.052 | 683.634 |
| generated-30000 | default | Kujo fd | 85.942 | 12.655 | 35.578 | 73.287 | 1068.623 |
| generated-30000 | default | Paired kujo find | 141.673 | 13.032 | 74.571 | 128.641 | 144.164 |
| generated-30000 | default | Paired Kujo fd | 198.096 | 13.147 | 53.075 | 184.949 | 391.437 |
| generated-30000 | default | Blood bfd | 119.731 | 13.482 | 61.047 | 106.249 | 249.911 |
| generated-30000 | all | kujo find | 111.452 | 25.988 | 80.027 | 85.592 | 118.206 |
| generated-30000 | all | Kujo fd | 210.826 | 25.922 | 152.072 | 184.939 | 212.569 |
| generated-30000 | all | Paired kujo find | 148.474 | 26.098 | 92.708 | 122.376 | 312.132 |
| generated-30000 | all | Paired Kujo fd | 179.522 | 25.963 | 145.067 | 153.567 | 289.402 |
| generated-30000 | all | Blood bfd | 151.852 | 27.474 | 94.339 | 124.444 | 167.073 |
| generated-30000 | extension | kujo find | 185.810 | 26.058 | 145.968 | 159.752 | 636.495 |
| generated-30000 | extension | Kujo fd | 238.601 | 25.299 | 115.427 | 213.314 | 294.796 |
| generated-30000 | extension | Paired kujo find | 109.136 | 25.629 | 80.622 | 83.518 | 288.229 |
| generated-30000 | extension | Paired Kujo fd | 392.997 | 26.222 | 262.453 | 366.611 | 714.073 |
| generated-30000 | extension | Blood bfd | 255.015 | 27.176 | 150.791 | 227.777 | 382.030 |
| generated-30000 | regex | kujo find | 141.045 | 25.583 | 90.461 | 115.456 | 151.932 |
| generated-30000 | regex | Kujo fd | 198.738 | 25.552 | 138.625 | 173.495 | 285.246 |
| generated-30000 | regex | Paired kujo find | 104.823 | 25.737 | 78.881 | 79.111 | 85.655 |
| generated-30000 | regex | Paired Kujo fd | 110.367 | 25.316 | 70.766 | 85.051 | 136.966 |
| generated-30000 | regex | Blood bfd | 174.652 | 28.085 | 83.721 | 146.140 | 245.164 |
| generated-30000 | metadata | kujo find | 300.482 | 196.107 | 99.724 | 105.824 | 194.985 |
| generated-30000 | metadata | Kujo fd | 310.167 | 196.996 | 91.368 | 115.083 | 124.125 |
| generated-30000 | metadata | Paired kujo find | 285.737 | 196.497 | 87.204 | 89.240 | 771.860 |
| generated-30000 | metadata | Paired Kujo fd | 496.559 | 196.014 | 147.388 | 300.620 | 577.664 |
| generated-30000 | metadata | Blood bfd | 503.156 | 202.504 | 281.801 | 300.552 | 403.072 |
| generated-30000 | sorted | kujo find | 296.182 | 38.881 | 76.711 | 254.220 | 478.984 |
| generated-30000 | sorted | Kujo fd | 245.412 | 38.547 | 105.607 | 206.793 | 562.381 |
| generated-30000 | sorted | Paired kujo find | 129.409 | 38.058 | 90.028 | 91.705 | 261.173 |
| generated-30000 | sorted | Paired Kujo fd | 135.081 | 37.681 | 85.397 | 97.400 | 104.949 |
| generated-30000 | sorted | Blood bfd | 146.358 | 39.819 | 93.580 | 106.539 | 839.178 |
| generated-30000 | traversal-only | kujo find | 121.134 | 25.256 | 93.030 | 96.015 | 109.815 |
| generated-30000 | traversal-only | Kujo fd | 119.519 | 25.150 | 83.627 | 94.369 | 137.534 |
| generated-30000 | traversal-only | Paired kujo find | 108.879 | 24.794 | 83.625 | 84.085 | 136.708 |
| generated-30000 | traversal-only | Paired Kujo fd | 116.428 | 24.707 | 88.472 | 92.032 | 93.005 |
| generated-30000 | traversal-only | Blood bfd | 137.760 | 26.684 | 89.705 | 111.651 | 154.061 |
| generated-30000 | first | kujo find | 6.347 | 1.876 | 4.140 | 4.471 | 9.676 |
| generated-30000 | first | Kujo fd | 5.006 | 1.715 | 2.943 | 3.285 | 3.738 |
| generated-30000 | first | Paired kujo find | 9.556 | 1.927 | 5.435 | 7.629 | 7.833 |
| generated-30000 | first | Paired Kujo fd | 5.009 | 1.818 | 3.014 | 3.250 | 8.737 |
| generated-30000 | first | Blood bfd | 7.744 | 2.197 | 5.098 | 5.547 | 11.594 |
| generated-30000 | startup | kujo find | 4.654 | 1.694 | 2.790 | 3.032 | 3.130 |
| generated-30000 | startup | Kujo fd | 3.996 | 1.622 | 2.346 | 2.374 | 3.663 |
| generated-30000 | startup | Paired kujo find | 4.822 | 1.645 | 2.723 | 3.151 | 3.613 |
| generated-30000 | startup | Paired Kujo fd | 4.849 | 1.747 | 2.806 | 3.102 | 3.418 |
| generated-30000 | startup | Blood bfd | 6.547 | 2.060 | 4.225 | 4.487 | 5.135 |
| linux-6.12 | default | kujo find | 2925.414 | 161.679 | 1041.349 | 2762.357 | 3249.336 |
| linux-6.12 | default | Kujo fd | 1746.918 | 158.215 | 1078.984 | 1588.703 | 3281.446 |
| linux-6.12 | default | Paired kujo find | 1829.955 | 163.290 | 801.781 | 1666.665 | 3103.181 |
| linux-6.12 | default | Paired Kujo fd | 1623.492 | 161.280 | 912.951 | 1463.993 | 2274.302 |
| linux-6.12 | default | Blood bfd | 1429.844 | 164.739 | 798.259 | 1263.687 | 1946.240 |
| linux-6.12 | all | kujo find | 1416.520 | 154.485 | 885.401 | 1262.024 | 2267.450 |
| linux-6.12 | all | Kujo fd | 1746.643 | 151.721 | 1101.413 | 1594.922 | 1882.581 |
| linux-6.12 | all | Paired kujo find | 1616.747 | 154.562 | 868.909 | 1450.619 | 1568.144 |
| linux-6.12 | all | Paired Kujo fd | 1571.178 | 152.689 | 1166.433 | 1416.601 | 1607.069 |
| linux-6.12 | all | Blood bfd | 1566.175 | 157.597 | 1096.026 | 1404.142 | 2280.950 |
| linux-6.12 | extension | kujo find | 2650.256 | 148.524 | 910.598 | 2499.668 | 3055.050 |
| linux-6.12 | extension | Kujo fd | 1192.317 | 147.549 | 852.843 | 1034.258 | 1826.866 |
| linux-6.12 | extension | Paired kujo find | 1059.415 | 146.531 | 903.313 | 912.884 | 3084.948 |
| linux-6.12 | extension | Paired Kujo fd | 1031.337 | 146.587 | 796.746 | 884.750 | 1951.107 |
| linux-6.12 | extension | Blood bfd | 1061.638 | 150.845 | 757.602 | 910.939 | 1188.928 |
| linux-6.12 | regex | kujo find | 1490.595 | 148.105 | 954.837 | 1339.442 | 1733.004 |
| linux-6.12 | regex | Kujo fd | 1329.804 | 146.548 | 852.789 | 1182.459 | 1825.186 |
| linux-6.12 | regex | Paired kujo find | 1410.653 | 148.086 | 831.781 | 1262.567 | 1927.350 |
| linux-6.12 | regex | Paired Kujo fd | 1120.593 | 147.309 | 870.901 | 973.284 | 2317.764 |
| linux-6.12 | regex | Blood bfd | 1365.973 | 156.380 | 1048.821 | 1209.968 | 1461.899 |
| linux-6.12 | metadata | kujo find | 2663.637 | 585.012 | 994.805 | 2079.329 | 2788.376 |
| linux-6.12 | metadata | Kujo fd | 2074.997 | 584.027 | 1103.188 | 1490.970 | 2364.532 |
| linux-6.12 | metadata | Paired kujo find | 2351.049 | 585.532 | 1020.200 | 1764.823 | 2314.919 |
| linux-6.12 | metadata | Paired Kujo fd | 1713.531 | 584.842 | 1054.315 | 1128.689 | 1590.988 |
| linux-6.12 | metadata | Blood bfd | 1796.345 | 600.527 | 868.150 | 1196.124 | 3838.321 |
| linux-6.12 | sorted | kujo find | 2121.450 | 174.000 | 1689.414 | 1945.861 | 2235.568 |
| linux-6.12 | sorted | Kujo fd | 1887.873 | 173.904 | 1649.610 | 1714.406 | 2439.476 |
| linux-6.12 | sorted | Paired kujo find | 1994.033 | 175.538 | 990.412 | 1816.221 | 1884.136 |
| linux-6.12 | sorted | Paired Kujo fd | 1671.223 | 175.968 | 916.586 | 1495.255 | 1672.664 |
| linux-6.12 | sorted | Blood bfd | 1782.981 | 183.033 | 1017.408 | 1599.755 | 4867.258 |
| linux-6.12 | traversal-only | kujo find | 2016.814 | 149.443 | 1178.830 | 1866.927 | 3036.448 |
| linux-6.12 | traversal-only | Kujo fd | 1395.498 | 147.116 | 872.523 | 1245.926 | 1767.136 |
| linux-6.12 | traversal-only | Paired kujo find | 1986.570 | 147.848 | 829.863 | 1838.722 | 2488.232 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1540.779 | 147.325 | 736.841 | 1391.472 | 2329.656 |
| linux-6.12 | traversal-only | Blood bfd | 1241.319 | 154.459 | 867.804 | 1085.496 | 1704.247 |
| linux-6.12 | first | kujo find | 5.929 | 1.919 | 3.977 | 4.020 | 4.699 |
| linux-6.12 | first | Kujo fd | 4.936 | 1.737 | 3.109 | 3.158 | 3.438 |
| linux-6.12 | first | Paired kujo find | 5.888 | 1.997 | 3.775 | 3.888 | 4.747 |
| linux-6.12 | first | Paired Kujo fd | 5.077 | 1.869 | 3.064 | 3.162 | 3.500 |
| linux-6.12 | first | Blood bfd | 7.341 | 2.286 | 4.914 | 5.123 | 5.199 |
| linux-6.12 | startup | kujo find | 4.803 | 1.732 | 3.035 | 3.071 | 3.131 |
| linux-6.12 | startup | Kujo fd | 4.798 | 1.633 | 2.550 | 3.070 | 7.278 |
| linux-6.12 | startup | Paired kujo find | 4.594 | 1.689 | 2.635 | 2.832 | 3.362 |
| linux-6.12 | startup | Paired Kujo fd | 4.538 | 1.727 | 2.535 | 2.856 | 3.479 |
| linux-6.12 | startup | Blood bfd | 6.358 | 2.094 | 4.086 | 4.234 | 15.519 |
| kubernetes-v1.32.0 | default | kujo find | 1444.694 | 131.164 | 958.181 | 1312.937 | 1689.455 |
| kubernetes-v1.32.0 | default | Kujo fd | 1399.894 | 130.401 | 1014.850 | 1269.493 | 1762.486 |
| kubernetes-v1.32.0 | default | Paired kujo find | 1352.090 | 132.925 | 867.664 | 1219.118 | 2056.866 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1393.767 | 131.277 | 1019.769 | 1261.145 | 1523.501 |
| kubernetes-v1.32.0 | default | Blood bfd | 1411.914 | 127.446 | 923.611 | 1284.468 | 1665.699 |
| kubernetes-v1.32.0 | all | kujo find | 1334.211 | 111.442 | 1061.444 | 1223.596 | 3171.529 |
| kubernetes-v1.32.0 | all | Kujo fd | 1943.184 | 111.012 | 1042.764 | 1832.172 | 3134.265 |
| kubernetes-v1.32.0 | all | Paired kujo find | 1965.040 | 112.892 | 1081.321 | 1854.819 | 4011.679 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 1604.902 | 112.311 | 1171.493 | 1489.901 | 2632.353 |
| kubernetes-v1.32.0 | all | Blood bfd | 2292.569 | 114.575 | 1373.368 | 2179.150 | 2621.129 |
| kubernetes-v1.32.0 | extension | kujo find | 2236.066 | 109.482 | 844.462 | 2126.723 | 2751.919 |
| kubernetes-v1.32.0 | extension | Kujo fd | 1531.564 | 108.810 | 818.869 | 1424.277 | 2190.991 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 1023.873 | 108.016 | 859.884 | 915.353 | 1151.651 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 1865.295 | 108.631 | 1033.130 | 1754.823 | 2110.732 |
| kubernetes-v1.32.0 | extension | Blood bfd | 1092.909 | 110.545 | 705.659 | 981.722 | 2307.442 |
| kubernetes-v1.32.0 | regex | kujo find | 1062.703 | 108.592 | 735.720 | 952.902 | 1427.018 |
| kubernetes-v1.32.0 | regex | Kujo fd | 1358.203 | 108.622 | 999.840 | 1249.581 | 1426.519 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 1162.940 | 108.884 | 1005.690 | 1054.250 | 1598.613 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 1307.967 | 110.300 | 1109.808 | 1199.655 | 1962.719 |
| kubernetes-v1.32.0 | regex | Blood bfd | 1214.505 | 113.575 | 1023.574 | 1100.930 | 1225.243 |
| kubernetes-v1.32.0 | metadata | kujo find | 974.435 | 235.735 | 680.676 | 740.380 | 983.097 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1000.348 | 235.469 | 719.097 | 765.004 | 993.446 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1259.897 | 236.748 | 798.024 | 1012.554 | 1322.834 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 987.109 | 235.417 | 717.400 | 754.808 | 1015.921 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1587.552 | 243.904 | 713.613 | 1343.648 | 1873.668 |
| kubernetes-v1.32.0 | sorted | kujo find | 1127.038 | 124.780 | 675.506 | 1002.031 | 1613.905 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 1034.902 | 125.421 | 719.355 | 911.872 | 3677.627 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 1250.150 | 124.009 | 805.814 | 1123.415 | 2119.388 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1180.975 | 124.699 | 766.314 | 1055.428 | 2462.227 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 927.867 | 125.498 | 745.846 | 802.369 | 1634.433 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 1681.383 | 109.077 | 950.010 | 1570.723 | 2127.934 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 1783.933 | 110.663 | 1401.814 | 1674.329 | 4411.757 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 1809.754 | 109.855 | 1069.462 | 1699.730 | 2972.872 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 1949.626 | 110.355 | 1330.957 | 1840.314 | 3257.095 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 2570.165 | 113.028 | 1215.936 | 2456.739 | 3617.626 |
| kubernetes-v1.32.0 | first | kujo find | 6.976 | 1.974 | 4.699 | 5.002 | 10.694 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.021 | 1.790 | 3.483 | 4.271 | 71.284 |
| kubernetes-v1.32.0 | first | Paired kujo find | 6.068 | 1.919 | 4.105 | 4.170 | 4.828 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 5.332 | 1.845 | 3.378 | 3.516 | 4.546 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.037 | 2.252 | 5.499 | 6.817 | 12.138 |
| kubernetes-v1.32.0 | startup | kujo find | 5.032 | 1.689 | 3.167 | 3.384 | 6.092 |
| kubernetes-v1.32.0 | startup | Kujo fd | 4.772 | 1.650 | 2.913 | 3.122 | 27.090 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 5.137 | 1.695 | 3.045 | 3.397 | 4.513 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 10.869 | 1.842 | 4.229 | 9.176 | 88.065 |
| kubernetes-v1.32.0 | startup | Blood bfd | 6.894 | 2.035 | 4.750 | 4.853 | 10.456 |
| generated-wide-16384 | default | kujo find | 933.905 | 98.058 | 27.159 | 836.104 | 2385.537 |
| generated-wide-16384 | default | Kujo fd | 1370.616 | 99.192 | 771.617 | 1270.535 | 3347.844 |
| generated-wide-16384 | default | Paired kujo find | 1359.085 | 97.394 | 652.803 | 1260.628 | 1437.889 |
| generated-wide-16384 | default | Paired Kujo fd | 999.557 | 97.334 | 603.074 | 902.438 | 1554.227 |
| generated-wide-16384 | default | Blood bfd | 1264.272 | 102.066 | 909.689 | 1162.419 | 1437.936 |
| generated-wide-16384 | all | kujo find | 848.568 | 96.122 | 708.800 | 752.446 | 770.523 |
| generated-wide-16384 | all | Kujo fd | 937.666 | 96.052 | 726.897 | 842.577 | 1266.464 |
| generated-wide-16384 | all | Paired kujo find | 2509.666 | 98.901 | 911.603 | 2409.303 | 3547.070 |
| generated-wide-16384 | all | Paired Kujo fd | 1804.765 | 97.502 | 856.949 | 1707.649 | 3717.943 |
| generated-wide-16384 | all | Blood bfd | 1302.961 | 99.351 | 770.079 | 1196.981 | 1815.465 |
| generated-wide-16384 | extension | kujo find | 1589.949 | 98.437 | 553.222 | 1491.512 | 2609.290 |
| generated-wide-16384 | extension | Kujo fd | 1125.166 | 96.894 | 542.376 | 1027.670 | 1569.907 |
| generated-wide-16384 | extension | Paired kujo find | 921.190 | 95.935 | 583.975 | 823.364 | 1979.250 |
| generated-wide-16384 | extension | Paired Kujo fd | 992.317 | 95.831 | 589.407 | 896.486 | 1274.494 |
| generated-wide-16384 | extension | Blood bfd | 1014.932 | 99.636 | 672.802 | 916.570 | 1684.931 |
| generated-wide-16384 | traversal-only | kujo find | 947.736 | 96.314 | 691.819 | 851.422 | 1235.073 |
| generated-wide-16384 | traversal-only | Kujo fd | 931.097 | 97.590 | 649.461 | 832.262 | 1061.203 |
| generated-wide-16384 | traversal-only | Paired kujo find | 821.374 | 96.447 | 623.006 | 724.927 | 1037.008 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 1019.482 | 95.525 | 592.740 | 923.957 | 1536.932 |
| generated-wide-16384 | traversal-only | Blood bfd | 752.395 | 98.300 | 605.101 | 653.291 | 1122.541 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.083 | 0.903 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.446 | 4.275 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.632 | 0.845 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.671 | 0.854 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.705 | 0.860 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.556 | 0.339 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.542 | 0.359 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.545 | 0.330 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.550 | 0.353 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.551 | 0.326 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 15.405 | 62.694 | 28.893 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.895 | 1.388 | 1.853 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.491 | 1.241 | 2.288 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.296 | 1.998 | 2.642 |
| source | bfd | cold | 8 | 7 | 30 | 3.198 | 1.648 | 4.175 |
| source | kujo | warm | 8 | 7 | 30 | 1.002 | 0.565 | 5.112 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.133 | 0.670 | 3.293 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.186 | 0.606 | 3.115 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.228 | 0.665 | 3.245 |
| source | bfd | warm | 8 | 7 | 30 | 1.103 | 0.626 | 4.421 |
| wide | kujo | cold | 1 | 0 | 8210 | 4655.487 | 132.532 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 1780.897 | 121.461 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 1083.499 | 114.486 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 1888.044 | 120.715 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 959.832 | 116.525 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 143.018 | 71.420 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 147.561 | 73.289 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 144.567 | 71.545 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 142.407 | 70.927 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 135.978 | 67.591 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 4686.822 | 201.699 | 7.479 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1604.062 | 198.726 | 7.514 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 2916.895 | 196.723 | 78.520 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1008.470 | 203.002 | 4.933 |
| wide | bfd | cold | 8 | 7 | 8198 | 1084.364 | 203.081 | 5.833 |
| wide | kujo | warm | 8 | 7 | 8210 | 395.028 | 196.249 | 3.138 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 397.678 | 197.700 | 4.644 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 403.236 | 201.133 | 3.695 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 393.070 | 194.957 | 3.556 |
| wide | bfd | warm | 8 | 7 | 8198 | 387.106 | 192.918 | 6.007 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.721 | 2.819 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.637 | 3.028 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 15.163 | 9.622 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.663 | 2.515 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.714 | 2.650 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.537 | 0.615 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.551 | 0.651 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.649 | 0.782 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.550 | 0.610 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.642 | 0.656 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 7.662 | 168.021 | 3.677 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.127 | 2.789 | 3.375 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.930 | 5.806 | 2.135 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.295 | 5.224 | 1.998 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.124 | 3.052 | 5.969 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.180 | 0.885 | 3.734 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.216 | 0.929 | 2.789 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.241 | 1.033 | 2.797 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.183 | 0.910 | 3.206 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.102 | 0.963 | 3.008 |
| generated-default | kujo | cold | 1 | 0 | 314 | 215.770 | 18.232 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 32.002 | 18.158 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 43.508 | 20.366 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 29.440 | 18.132 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 67.683 | 19.878 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 6.727 | 3.078 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 7.217 | 3.322 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 7.541 | 3.568 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 6.641 | 3.126 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 6.709 | 2.974 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 54.127 | 39.222 | 105.228 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 69.313 | 34.710 | 162.974 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 64.978 | 39.819 | 108.821 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 57.826 | 36.117 | 109.011 |
| generated-default | bfd | cold | 8 | 7 | 314 | 54.083 | 36.085 | 94.069 |
| generated-default | kujo | warm | 8 | 7 | 314 | 13.631 | 6.163 | 58.561 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 13.248 | 6.402 | 57.041 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.558 | 6.409 | 65.806 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 15.300 | 6.573 | 58.606 |
| generated-default | bfd | warm | 8 | 7 | 314 | 13.035 | 5.900 | 50.975 |
