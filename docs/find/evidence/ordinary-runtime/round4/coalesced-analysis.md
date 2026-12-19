Of 24 previous losses, 21 now win. 3 still lose and 29 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.112871 | 0.009268 | 1.422000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.120635 | -0.067366 | 1.072000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | -0.515317 | 0.661501 | 8.177000 | -6 | 0 | -1216 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | -0.782020 | 0.116658 | 8.014000 | -13 | 0 | -1584 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | 0.490493 | 1.117835 | 5.638000 | -8 | -3 | -720 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | -0.726868 | -0.112255 | 10.106000 | -5 | -2 | -1088 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | -1.774392 | 5.688867 | 3.589168 | 39.987000 | -5 | 0 | -1224 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -4.832906 | 0.436413 | -0.229741 | 35.976000 | -12 | 0 | -1592 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | -4.099523 | 5.403357 | 11.261458 | 235.151000 | -7 | -1 | -1312 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | -0.748382 | 2.670718 | 52.831000 | -12 | 0 | -1592 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -10.507065 | 2.826109 | 37.113000 | -13 | 0 | -1608 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.127492 | 0.197518 | 0.852883 | 22.856000 | 14 | -4 | -736 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | -0.931930 | 1.042938 | 52.479000 | 29 | -3 | -1096 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | -4.613077 | -0.264003 | 49.901000 | 40 | -7 | -1096 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -0.015736 | 0.381002 | 1.661856 | 48.370000 | 27 | -10 | -1112 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | -1.348430 | 1.766190 | 4.760968 | 48.294000 | 18 | -5 | -1560 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | -27.421461 | -0.578110 | 735.846000 | -134 | -41 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | -23.059122 | 3.329399 | 740.062000 | -118 | -21 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.097262 | -0.014185 | 0.897000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -13.193998 | 2.085917 | 13.728255 | 243.418000 | -17 | 0 | -1792 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | -12.062062 | -18.580281 | 233.385000 | -5 | 0 | -1224 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -6.187464 | 0.930651 | -10.074854 | 238.932000 | -12 | 0 | -1592 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -3.182178 | 4.827157 | 12.591312 | 234.496000 | -4 | 0 | -1200 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -13.537515 | 11.941016 | 23.295334 | 249.378000 | -12 | 0 | -1592 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -17.894232 | 23.277498 | 247.729000 | -13 | 0 | -1608 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -31.404893 | 7.039575 | 35.422075 | 758.648000 | -5 | 1 | -944 |
| Production cold | linux-6.12 | default | kujo find | 8 | -3.678930 | 1.975009 | 10.679207 | 316.319000 | -31 | 4 | -1336 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -3.192611 | 12.233143 | 25.449556 | 296.298000 | -33 | -18 | -1112 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -3.670941 | 1.176357 | 9.388214 | 296.739000 | -41 | -5 | -1560 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -1.716727 | 6.322628 | 9.999212 | 293.607000 | -26 | -8 | -1112 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -8.629735 | 8.494036 | 45.645686 | 203.176000 | 1 | 0 | 608 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | -15.006672 | 6.497801 | 177.809000 | -5 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | -20.070662 | -9.907062 | 175.913000 | -12 | 0 | -1592 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -20.730551 | 1.156958 | 9.887201 | 175.076000 | -13 | 0 | -1608 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | 0.790541 | 7.822376 | 209.288000 | -5 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | -16.299674 | -7.077286 | 202.846000 | -12 | 1 | -1592 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -23.082079 | 17.608286 | -10.428662 | 190.261000 | -13 | 0 | -1608 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | 7.739353 | -7.318305 | 253.506000 | -12 | -8 | 1592 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -7.117314 | -22.579578 | 252.599000 | -25 | -6 | 584 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | -0.747677 | 1.845997 | -0.494603 | 226.301000 | -33 | 9 | -1096 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -0.786890 | 1.472578 | 3.519242 | 221.639000 | -17 | -5 | -1112 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -1.556359 | -4.357189 | 222.770000 | -36 | 17 | -1560 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -5.376564 | 0.524109 | 9.453435 | 436.098000 | -30 | -41 | -816 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -1.801721 | 2.754534 | -2.018939 | 240.004000 | -19 | -8 | -1096 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -2.529652 | -6.224680 | 239.235000 | -37 | -2 | -1544 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -29.514645 | 0.839682 | 155.672000 | -17 | 0 | -1792 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -7.595426 | 26.191712 | 25.459738 | 165.186000 | -5 | 0 | -1224 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -3.560507 | 3.913924 | 4.338418 | 153.911000 | -12 | 0 | -1592 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -2.786190 | 10.118352 | 36.291584 | 149.763000 | -5 | 0 | -1232 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -3.692460 | 30.361678 | 48.681354 | 154.046000 | -13 | 0 | -1608 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 8 | -7.242901 | 8.316052 | 8.537165 | 192.686000 | -37 | 5 | -1336 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | -8.104313 | 5.359071 | 9.788734 | 192.424000 | -46 | 22 | -1816 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -5.378509 | 11.068423 | 21.465305 | 192.763000 | -19 | -2 | -1096 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 17.428 | 4.044 | 11.207 | 13.592 | 13.783 |
| kujo-source | default | Kujo fd | 13.768 | 3.623 | 9.959 | 10.010 | 12.980 |
| kujo-source | default | Paired kujo find | 15.210 | 4.032 | 10.010 | 11.178 | 11.390 |
| kujo-source | default | Paired Kujo fd | 13.940 | 3.729 | 8.879 | 10.391 | 13.566 |
| kujo-source | default | Blood bfd | 19.093 | 4.010 | 11.985 | 14.862 | 15.845 |
| kujo-source | all | kujo find | 10.121 | 2.986 | 6.909 | 7.135 | 7.511 |
| kujo-source | all | Kujo fd | 9.325 | 2.730 | 6.595 | 6.615 | 7.056 |
| kujo-source | all | Paired kujo find | 10.064 | 2.862 | 7.070 | 7.291 | 7.877 |
| kujo-source | all | Paired Kujo fd | 8.819 | 2.694 | 5.893 | 6.087 | 9.702 |
| kujo-source | all | Blood bfd | 11.223 | 3.318 | 7.841 | 7.853 | 9.993 |
| kujo-source | extension | kujo find | 10.754 | 2.838 | 7.768 | 7.860 | 8.004 |
| kujo-source | extension | Kujo fd | 8.721 | 2.670 | 5.812 | 6.067 | 6.402 |
| kujo-source | extension | Paired kujo find | 10.639 | 2.896 | 7.040 | 7.828 | 10.437 |
| kujo-source | extension | Paired Kujo fd | 8.994 | 2.666 | 6.034 | 6.328 | 7.160 |
| kujo-source | extension | Blood bfd | 11.239 | 3.188 | 7.826 | 8.051 | 8.262 |
| kujo-source | regex | kujo find | 10.487 | 2.809 | 7.416 | 7.678 | 8.410 |
| kujo-source | regex | Kujo fd | 9.036 | 2.582 | 6.074 | 6.387 | 6.485 |
| kujo-source | regex | Paired kujo find | 10.139 | 2.764 | 6.961 | 7.204 | 7.793 |
| kujo-source | regex | Paired Kujo fd | 8.782 | 2.491 | 6.202 | 6.244 | 6.859 |
| kujo-source | regex | Blood bfd | 11.553 | 3.162 | 8.374 | 8.391 | 8.545 |
| kujo-source | metadata | kujo find | 11.780 | 3.742 | 7.426 | 7.780 | 10.772 |
| kujo-source | metadata | Kujo fd | 10.015 | 3.705 | 6.176 | 6.515 | 6.988 |
| kujo-source | metadata | Paired kujo find | 11.323 | 3.882 | 7.151 | 7.338 | 7.517 |
| kujo-source | metadata | Paired Kujo fd | 9.942 | 3.514 | 6.401 | 6.482 | 6.836 |
| kujo-source | metadata | Blood bfd | 12.725 | 4.057 | 8.313 | 8.410 | 13.418 |
| kujo-source | sorted | kujo find | 18.714 | 8.177 | 10.069 | 10.380 | 10.741 |
| kujo-source | sorted | Kujo fd | 18.447 | 8.014 | 10.302 | 10.595 | 14.979 |
| kujo-source | sorted | Paired kujo find | 18.052 | 7.962 | 9.936 | 10.090 | 10.251 |
| kujo-source | sorted | Paired Kujo fd | 18.331 | 7.823 | 10.087 | 10.508 | 14.176 |
| kujo-source | sorted | Blood bfd | 19.229 | 8.431 | 10.072 | 10.798 | 10.886 |
| kujo-source | traversal-only | kujo find | 10.188 | 2.796 | 7.353 | 7.399 | 8.607 |
| kujo-source | traversal-only | Kujo fd | 9.424 | 2.580 | 6.750 | 6.844 | 10.079 |
| kujo-source | traversal-only | Paired kujo find | 10.068 | 2.872 | 7.166 | 7.397 | 10.193 |
| kujo-source | traversal-only | Paired Kujo fd | 8.704 | 2.572 | 6.098 | 6.168 | 6.208 |
| kujo-source | traversal-only | Blood bfd | 11.700 | 3.316 | 8.127 | 8.378 | 9.122 |
| kujo-source | first | kujo find | 8.170 | 2.342 | 5.828 | 5.858 | 5.877 |
| kujo-source | first | Kujo fd | 6.853 | 2.092 | 4.618 | 4.761 | 5.002 |
| kujo-source | first | Paired kujo find | 8.067 | 2.213 | 5.689 | 5.801 | 8.330 |
| kujo-source | first | Paired Kujo fd | 6.953 | 2.097 | 4.588 | 4.808 | 5.170 |
| kujo-source | first | Blood bfd | 9.599 | 2.694 | 6.218 | 6.905 | 8.085 |
| kujo-source | startup | kujo find | 5.937 | 1.964 | 3.973 | 4.016 | 4.547 |
| kujo-source | startup | Kujo fd | 5.698 | 1.898 | 3.765 | 3.779 | 4.020 |
| kujo-source | startup | Paired kujo find | 5.942 | 1.896 | 3.857 | 4.056 | 4.266 |
| kujo-source | startup | Paired Kujo fd | 5.825 | 1.804 | 3.923 | 3.959 | 4.806 |
| kujo-source | startup | Blood bfd | 8.472 | 2.358 | 5.649 | 6.108 | 6.629 |
| generated-30000 | default | kujo find | 55.932 | 16.308 | 39.091 | 39.261 | 39.920 |
| generated-30000 | default | Kujo fd | 56.242 | 16.135 | 39.575 | 40.376 | 41.005 |
| generated-30000 | default | Paired kujo find | 55.959 | 16.298 | 39.415 | 39.590 | 39.661 |
| generated-30000 | default | Paired Kujo fd | 65.550 | 15.939 | 38.716 | 49.431 | 50.694 |
| generated-30000 | default | Blood bfd | 57.379 | 16.597 | 39.432 | 40.616 | 40.903 |
| generated-30000 | all | kujo find | 127.894 | 39.987 | 87.224 | 90.229 | 91.415 |
| generated-30000 | all | Kujo fd | 119.625 | 37.628 | 81.351 | 82.744 | 86.585 |
| generated-30000 | all | Paired kujo find | 124.305 | 38.603 | 82.505 | 85.702 | 88.355 |
| generated-30000 | all | Paired Kujo fd | 123.998 | 39.074 | 83.665 | 84.924 | 91.358 |
| generated-30000 | all | Blood bfd | 122.205 | 38.210 | 83.817 | 84.107 | 86.080 |
| generated-30000 | extension | kujo find | 120.223 | 35.890 | 81.736 | 84.774 | 86.429 |
| generated-30000 | extension | Kujo fd | 121.293 | 35.976 | 82.426 | 84.112 | 85.317 |
| generated-30000 | extension | Paired kujo find | 119.011 | 35.694 | 81.121 | 83.691 | 85.098 |
| generated-30000 | extension | Paired Kujo fd | 121.523 | 35.912 | 79.528 | 85.565 | 86.966 |
| generated-30000 | extension | Blood bfd | 120.857 | 38.705 | 81.971 | 84.143 | 86.918 |
| generated-30000 | regex | kujo find | 124.032 | 35.628 | 84.266 | 88.415 | 92.441 |
| generated-30000 | regex | Kujo fd | 122.505 | 37.313 | 83.103 | 85.192 | 96.575 |
| generated-30000 | regex | Paired kujo find | 129.743 | 35.779 | 88.068 | 93.835 | 93.964 |
| generated-30000 | regex | Paired Kujo fd | 127.114 | 35.724 | 84.908 | 92.088 | 95.682 |
| generated-30000 | regex | Blood bfd | 126.463 | 38.525 | 85.588 | 88.016 | 89.314 |
| generated-30000 | metadata | kujo find | 332.487 | 233.211 | 91.212 | 99.115 | 99.276 |
| generated-30000 | metadata | Kujo fd | 343.142 | 235.151 | 92.799 | 105.821 | 110.154 |
| generated-30000 | metadata | Paired kujo find | 329.381 | 234.942 | 94.381 | 94.439 | 98.085 |
| generated-30000 | metadata | Paired Kujo fd | 331.881 | 236.227 | 95.136 | 95.654 | 98.714 |
| generated-30000 | metadata | Blood bfd | 337.739 | 241.347 | 94.281 | 98.118 | 98.515 |
| generated-30000 | sorted | kujo find | 140.236 | 52.000 | 85.431 | 87.644 | 88.236 |
| generated-30000 | sorted | Kujo fd | 141.748 | 52.831 | 85.778 | 88.917 | 103.099 |
| generated-30000 | sorted | Paired kujo find | 144.647 | 53.440 | 86.463 | 91.554 | 92.553 |
| generated-30000 | sorted | Paired Kujo fd | 139.077 | 51.865 | 84.852 | 86.815 | 89.192 |
| generated-30000 | sorted | Blood bfd | 142.496 | 52.657 | 84.983 | 88.355 | 89.839 |
| generated-30000 | traversal-only | kujo find | 120.944 | 36.542 | 83.637 | 84.474 | 85.944 |
| generated-30000 | traversal-only | Kujo fd | 117.846 | 37.113 | 80.729 | 81.706 | 82.381 |
| generated-30000 | traversal-only | Paired kujo find | 122.831 | 36.570 | 80.897 | 86.261 | 91.536 |
| generated-30000 | traversal-only | Paired Kujo fd | 115.019 | 34.685 | 78.869 | 80.353 | 82.978 |
| generated-30000 | traversal-only | Blood bfd | 128.353 | 38.256 | 83.196 | 87.872 | 93.578 |
| generated-30000 | first | kujo find | 7.464 | 2.255 | 5.165 | 5.209 | 5.313 |
| generated-30000 | first | Kujo fd | 6.485 | 2.044 | 4.180 | 4.469 | 4.755 |
| generated-30000 | first | Paired kujo find | 7.172 | 2.166 | 4.938 | 4.989 | 5.416 |
| generated-30000 | first | Paired Kujo fd | 6.595 | 1.989 | 4.366 | 4.609 | 7.844 |
| generated-30000 | first | Blood bfd | 9.534 | 2.678 | 6.549 | 6.966 | 10.040 |
| generated-30000 | startup | kujo find | 6.432 | 1.921 | 4.086 | 4.499 | 5.593 |
| generated-30000 | startup | Kujo fd | 5.556 | 1.811 | 3.660 | 3.709 | 3.749 |
| generated-30000 | startup | Paired kujo find | 5.815 | 1.924 | 3.741 | 3.922 | 4.012 |
| generated-30000 | startup | Paired Kujo fd | 5.652 | 1.865 | 3.604 | 3.801 | 3.939 |
| generated-30000 | startup | Blood bfd | 7.930 | 2.434 | 5.486 | 5.523 | 5.771 |
| linux-6.12 | default | kujo find | 1126.596 | 251.022 | 841.355 | 882.323 | 887.340 |
| linux-6.12 | default | Kujo fd | 1132.024 | 243.418 | 870.076 | 883.612 | 894.402 |
| linux-6.12 | default | Paired kujo find | 1144.524 | 241.900 | 870.752 | 889.288 | 924.759 |
| linux-6.12 | default | Paired Kujo fd | 1118.295 | 254.574 | 847.476 | 871.795 | 890.120 |
| linux-6.12 | default | Blood bfd | 1129.938 | 250.988 | 834.679 | 878.950 | 890.319 |
| linux-6.12 | all | kujo find | 1112.131 | 233.385 | 835.588 | 868.410 | 904.372 |
| linux-6.12 | all | Kujo fd | 1125.124 | 238.932 | 842.541 | 876.557 | 925.200 |
| linux-6.12 | all | Paired kujo find | 1130.711 | 244.820 | 863.223 | 881.711 | 953.637 |
| linux-6.12 | all | Paired Kujo fd | 1135.199 | 245.294 | 864.015 | 885.287 | 892.758 |
| linux-6.12 | all | Blood bfd | 1124.193 | 241.473 | 867.558 | 882.071 | 920.168 |
| linux-6.12 | extension | kujo find | 1106.803 | 234.496 | 820.823 | 877.825 | 958.370 |
| linux-6.12 | extension | Kujo fd | 1113.917 | 249.378 | 852.647 | 889.670 | 912.383 |
| linux-6.12 | extension | Paired kujo find | 1094.212 | 227.838 | 810.623 | 869.657 | 884.081 |
| linux-6.12 | extension | Paired Kujo fd | 1090.622 | 232.593 | 818.186 | 852.890 | 868.654 |
| linux-6.12 | extension | Blood bfd | 1101.976 | 236.405 | 843.624 | 865.571 | 921.745 |
| linux-6.12 | regex | kujo find | 1094.729 | 240.400 | 822.444 | 853.195 | 917.521 |
| linux-6.12 | regex | Kujo fd | 1103.873 | 247.729 | 839.686 | 853.031 | 861.252 |
| linux-6.12 | regex | Paired kujo find | 1077.461 | 236.933 | 817.967 | 833.585 | 866.681 |
| linux-6.12 | regex | Paired Kujo fd | 1080.595 | 234.224 | 818.318 | 852.212 | 901.361 |
| linux-6.12 | regex | Blood bfd | 1121.767 | 253.023 | 830.839 | 855.132 | 875.831 |
| linux-6.12 | metadata | kujo find | 1677.461 | 758.648 | 879.754 | 929.313 | 952.189 |
| linux-6.12 | metadata | Kujo fd | 1647.989 | 751.815 | 887.324 | 906.287 | 919.415 |
| linux-6.12 | metadata | Paired kujo find | 1642.039 | 756.649 | 868.326 | 893.772 | 901.696 |
| linux-6.12 | metadata | Paired Kujo fd | 1634.202 | 750.047 | 870.373 | 881.404 | 940.661 |
| linux-6.12 | metadata | Blood bfd | 1670.421 | 771.772 | 832.429 | 890.627 | 910.708 |
| linux-6.12 | sorted | kujo find | 1160.362 | 266.941 | 862.222 | 899.029 | 917.564 |
| linux-6.12 | sorted | Kujo fd | 1161.946 | 275.915 | 868.856 | 886.031 | 969.848 |
| linux-6.12 | sorted | Paired kujo find | 1176.467 | 259.398 | 856.053 | 903.651 | 1022.095 |
| linux-6.12 | sorted | Paired Kujo fd | 1179.513 | 278.698 | 878.524 | 901.431 | 997.450 |
| linux-6.12 | sorted | Blood bfd | 1219.997 | 281.753 | 890.799 | 923.923 | 951.987 |
| linux-6.12 | traversal-only | kujo find | 1132.798 | 228.949 | 870.373 | 891.262 | 915.643 |
| linux-6.12 | traversal-only | Kujo fd | 1131.908 | 238.375 | 850.099 | 889.625 | 915.224 |
| linux-6.12 | traversal-only | Paired kujo find | 1110.261 | 235.744 | 870.196 | 875.276 | 1104.251 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1113.058 | 225.954 | 882.708 | 889.117 | 898.520 |
| linux-6.12 | traversal-only | Blood bfd | 1133.263 | 241.881 | 880.244 | 891.359 | 963.570 |
| linux-6.12 | first | kujo find | 8.590 | 2.278 | 6.024 | 6.393 | 6.602 |
| linux-6.12 | first | Kujo fd | 7.375 | 2.118 | 5.123 | 5.257 | 11.485 |
| linux-6.12 | first | Paired kujo find | 8.549 | 2.241 | 6.056 | 6.404 | 7.240 |
| linux-6.12 | first | Paired Kujo fd | 7.986 | 2.026 | 4.884 | 5.896 | 9.443 |
| linux-6.12 | first | Blood bfd | 11.541 | 2.628 | 7.522 | 8.891 | 9.371 |
| linux-6.12 | startup | kujo find | 6.944 | 1.918 | 4.651 | 5.028 | 6.194 |
| linux-6.12 | startup | Kujo fd | 6.532 | 1.857 | 4.242 | 4.690 | 4.943 |
| linux-6.12 | startup | Paired kujo find | 7.267 | 1.933 | 4.207 | 5.364 | 6.613 |
| linux-6.12 | startup | Paired Kujo fd | 6.844 | 1.850 | 4.176 | 4.986 | 5.675 |
| linux-6.12 | startup | Blood bfd | 9.404 | 2.490 | 5.965 | 6.917 | 7.729 |
| kubernetes-v1.32.0 | default | kujo find | 1037.515 | 206.752 | 793.085 | 840.097 | 947.837 |
| kubernetes-v1.32.0 | default | Kujo fd | 1053.349 | 203.176 | 780.260 | 850.173 | 863.947 |
| kubernetes-v1.32.0 | default | Paired kujo find | 1045.831 | 204.284 | 813.354 | 828.715 | 870.698 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1007.703 | 206.952 | 766.731 | 811.577 | 875.259 |
| kubernetes-v1.32.0 | default | Blood bfd | 1044.855 | 210.192 | 800.793 | 842.254 | 845.581 |
| kubernetes-v1.32.0 | all | kujo find | 948.543 | 177.809 | 748.530 | 767.598 | 839.509 |
| kubernetes-v1.32.0 | all | Kujo fd | 943.479 | 175.913 | 750.783 | 762.120 | 805.078 |
| kubernetes-v1.32.0 | all | Paired kujo find | 942.045 | 182.160 | 725.188 | 765.195 | 795.045 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 953.386 | 180.625 | 747.975 | 769.466 | 784.440 |
| kubernetes-v1.32.0 | all | Blood bfd | 963.550 | 189.262 | 739.627 | 781.561 | 792.716 |
| kubernetes-v1.32.0 | extension | kujo find | 952.286 | 183.532 | 730.790 | 768.581 | 836.036 |
| kubernetes-v1.32.0 | extension | Kujo fd | 946.376 | 179.799 | 719.188 | 769.087 | 809.498 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 952.582 | 185.044 | 749.913 | 774.383 | 783.289 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 935.064 | 185.637 | 723.127 | 752.287 | 772.557 |
| kubernetes-v1.32.0 | extension | Blood bfd | 956.963 | 177.388 | 739.371 | 779.575 | 785.138 |
| kubernetes-v1.32.0 | regex | kujo find | 915.608 | 176.789 | 718.250 | 736.694 | 771.097 |
| kubernetes-v1.32.0 | regex | Kujo fd | 920.523 | 175.076 | 711.880 | 737.267 | 745.964 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 920.940 | 179.014 | 736.119 | 741.926 | 769.493 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 910.636 | 174.206 | 726.474 | 736.430 | 851.970 |
| kubernetes-v1.32.0 | regex | Blood bfd | 919.366 | 179.005 | 728.134 | 740.361 | 779.228 |
| kubernetes-v1.32.0 | metadata | kujo find | 1099.115 | 339.077 | 739.922 | 758.720 | 773.092 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1085.746 | 333.534 | 741.841 | 758.457 | 799.167 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1107.752 | 333.777 | 732.773 | 782.229 | 798.329 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1116.597 | 333.671 | 736.866 | 788.730 | 815.143 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1133.642 | 338.332 | 736.656 | 792.910 | 821.727 |
| kubernetes-v1.32.0 | sorted | kujo find | 989.506 | 209.288 | 755.121 | 777.937 | 863.841 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 972.416 | 202.846 | 752.686 | 765.950 | 781.211 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 981.684 | 198.708 | 763.543 | 778.460 | 815.967 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 979.493 | 198.077 | 755.222 | 771.203 | 797.626 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 988.716 | 201.342 | 763.163 | 779.960 | 796.698 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 922.710 | 173.659 | 728.994 | 751.220 | 768.365 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 941.134 | 190.261 | 728.763 | 758.773 | 794.686 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 947.955 | 175.299 | 725.629 | 770.523 | 793.233 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 951.563 | 181.393 | 725.872 | 758.127 | 805.059 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 923.526 | 186.528 | 714.443 | 747.951 | 786.087 |
| kubernetes-v1.32.0 | first | kujo find | 9.370 | 2.350 | 6.517 | 7.006 | 9.647 |
| kubernetes-v1.32.0 | first | Kujo fd | 8.365 | 2.198 | 5.633 | 6.086 | 7.328 |
| kubernetes-v1.32.0 | first | Paired kujo find | 9.104 | 2.348 | 6.666 | 6.729 | 7.184 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 8.128 | 2.124 | 5.549 | 6.004 | 7.608 |
| kubernetes-v1.32.0 | first | Blood bfd | 10.922 | 2.805 | 7.866 | 8.117 | 12.091 |
| kubernetes-v1.32.0 | startup | kujo find | 7.272 | 2.115 | 4.786 | 5.128 | 5.576 |
| kubernetes-v1.32.0 | startup | Kujo fd | 7.694 | 1.957 | 4.436 | 5.729 | 7.632 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.055 | 2.047 | 4.608 | 5.014 | 5.763 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.656 | 1.950 | 4.213 | 4.706 | 5.833 |
| kubernetes-v1.32.0 | startup | Blood bfd | 9.651 | 2.478 | 6.347 | 7.173 | 14.958 |
| generated-wide-16384 | default | kujo find | 693.228 | 159.140 | 505.910 | 538.625 | 558.435 |
| generated-wide-16384 | default | Kujo fd | 695.164 | 155.672 | 531.420 | 541.428 | 560.953 |
| generated-wide-16384 | default | Paired kujo find | 700.699 | 164.192 | 518.502 | 533.565 | 555.986 |
| generated-wide-16384 | default | Paired Kujo fd | 694.324 | 160.342 | 511.382 | 530.655 | 548.375 |
| generated-wide-16384 | default | Blood bfd | 724.678 | 170.364 | 526.624 | 552.557 | 557.546 |
| generated-wide-16384 | all | kujo find | 714.292 | 165.186 | 529.664 | 549.441 | 562.060 |
| generated-wide-16384 | all | Kujo fd | 692.014 | 153.911 | 522.128 | 529.175 | 555.385 |
| generated-wide-16384 | all | Paired kujo find | 688.832 | 157.295 | 512.238 | 528.682 | 563.739 |
| generated-wide-16384 | all | Paired Kujo fd | 687.675 | 151.942 | 508.020 | 535.733 | 562.403 |
| generated-wide-16384 | all | Blood bfd | 688.100 | 159.688 | 522.206 | 536.984 | 550.634 |
| generated-wide-16384 | extension | kujo find | 677.111 | 154.449 | 513.093 | 525.619 | 548.547 |
| generated-wide-16384 | extension | Kujo fd | 677.926 | 158.954 | 510.966 | 519.558 | 544.041 |
| generated-wide-16384 | extension | Paired kujo find | 690.173 | 159.855 | 493.826 | 531.401 | 547.554 |
| generated-wide-16384 | extension | Paired Kujo fd | 677.747 | 158.675 | 501.458 | 524.808 | 536.536 |
| generated-wide-16384 | extension | Blood bfd | 698.295 | 164.090 | 509.024 | 534.205 | 583.485 |
| generated-wide-16384 | traversal-only | kujo find | 721.597 | 149.763 | 537.571 | 567.510 | 615.102 |
| generated-wide-16384 | traversal-only | Kujo fd | 741.840 | 154.046 | 521.858 | 582.864 | 606.056 |
| generated-wide-16384 | traversal-only | Paired kujo find | 685.305 | 151.372 | 494.570 | 528.951 | 572.112 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 693.159 | 154.201 | 516.862 | 548.269 | 572.352 |
| generated-wide-16384 | traversal-only | Blood bfd | 711.479 | 159.453 | 508.651 | 544.815 | 602.791 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.744 | 0.820 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.597 | 0.827 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.586 | 0.853 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.919 | 0.969 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.923 | 0.805 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.635 | 0.403 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.626 | 0.388 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.645 | 0.430 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.661 | 0.390 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.636 | 0.382 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.846 | 1.094 | 2.521 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.500 | 1.237 | 2.796 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.721 | 1.241 | 2.432 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.837 | 1.234 | 2.636 |
| source | bfd | cold | 8 | 7 | 30 | 4.347 | 1.619 | 7.478 |
| source | kujo | warm | 8 | 7 | 30 | 1.527 | 0.888 | 4.073 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.576 | 0.927 | 4.723 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.581 | 0.845 | 3.824 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.477 | 0.862 | 3.856 |
| source | bfd | warm | 8 | 7 | 30 | 1.430 | 0.771 | 4.716 |
| wide | kujo | cold | 1 | 0 | 8210 | 820.593 | 154.807 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 833.922 | 160.433 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 804.459 | 146.155 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 836.007 | 161.812 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 945.167 | 153.656 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 182.455 | 92.044 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 176.733 | 88.701 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 165.799 | 83.074 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 167.035 | 84.231 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 169.660 | 85.753 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1062.617 | 271.352 | 6.469 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1123.440 | 275.760 | 5.238 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1073.755 | 259.686 | 5.491 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1106.726 | 259.254 | 4.670 |
| wide | bfd | cold | 8 | 7 | 8198 | 1145.649 | 271.518 | 11.741 |
| wide | kujo | warm | 8 | 7 | 8210 | 484.386 | 241.366 | 4.994 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 495.591 | 245.329 | 4.833 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 487.367 | 242.784 | 5.401 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 482.482 | 243.156 | 5.769 |
| wide | bfd | warm | 8 | 7 | 8198 | 482.845 | 240.162 | 5.649 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.544 | 2.693 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.600 | 2.750 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.838 | 3.002 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.012 | 3.057 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.933 | 2.696 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.626 | 0.733 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.794 | 0.784 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.681 | 0.740 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.624 | 0.724 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.651 | 0.720 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 4.306 | 3.508 | 3.033 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 3.680 | 11.306 | 1.872 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 3.529 | 3.387 | 2.945 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.817 | 3.279 | 3.311 |
| source-default | bfd | cold | 8 | 7 | 30 | 4.009 | 3.419 | 6.321 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.424 | 1.138 | 5.150 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.425 | 1.088 | 3.784 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.629 | 1.114 | 3.737 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.532 | 1.204 | 3.341 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.381 | 1.049 | 4.343 |
| generated-default | kujo | cold | 1 | 0 | 314 | 37.194 | 28.006 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 35.927 | 27.633 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 31.898 | 33.899 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 36.009 | 26.614 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 35.579 | 27.217 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 8.243 | 3.787 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 9.807 | 4.610 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 9.857 | 4.685 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 9.204 | 4.375 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.163 | 3.522 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 68.386 | 36.535 | 117.434 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 42.338 | 34.428 | 111.683 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 42.793 | 33.252 | 120.187 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 45.227 | 34.461 | 114.687 |
| generated-default | bfd | cold | 8 | 7 | 314 | 51.221 | 35.632 | 153.607 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.614 | 7.991 | 74.590 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 17.128 | 7.884 | 71.956 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.787 | 7.807 | 71.681 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 16.058 | 7.239 | 73.859 |
| generated-default | bfd | warm | 8 | 7 | 314 | 15.057 | 6.999 | 55.544 |
