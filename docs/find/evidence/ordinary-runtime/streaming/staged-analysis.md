Of 17 previous losses, 15 now win. 2 still lose and 25 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | metadata | kujo find | 8 | -0.565731 | 0.023393 | 0.141173 | 3.064000 | 9 | -5 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.422154 | -1.835529 | -1.969410 | 11.620000 | -16 | -2 | -1344 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.937102 | -2.659964 | -0.669865 | 11.248000 | -29 | -4 | -1816 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -7.069608 | 0.909880 | 2.485704 | 56.098000 | -8 | 0 | -1416 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.852332 | -4.448814 | -0.829121 | 23.953000 | -8 | 0 | -1512 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -3.947569 | 0.343644 | 1.528335 | 52.001000 | 41 | 2 | -584 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.115480 | 0.557795 | -0.624379 | 62.372000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.186398 | 0.145241 | -0.148278 | 61.967000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 1 | -1.703512 | 0.503894 | -0.227447 | 48.270000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | all | Kujo fd | 1 | -1.666697 | 0.493024 | 0.063439 | 48.236000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | kujo find | 1 | -0.678453 | 0.003015 | -0.169409 | 46.787000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -0.762941 | 0.030207 | 0.095849 | 46.809000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | -29.339533 | 22.734627 | 22.447499 | 255.918000 | -8 | 0 | -1416 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 2.007461 | -25.699155 | -39.267399 | 252.422000 | -5 | 0 | -1160 |
| Production cold | linux-6.12 | regex | kujo find | 1 | -10.245314 | 0.311694 | 51.893142 | 238.409000 | -7 | 0 | -1424 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 7.094313 | -39.835983 | -0.903948 | 776.385000 | -5 | 0 | -1136 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 1.484119 | -35.081996 | 20.296211 | 802.113000 | -9 | 0 | -1592 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -19.349905 | 24.528508 | 32.069768 | 243.940000 | -9 | 0 | -1104 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | 0.040266 | 11.905159 | 11.017455 | 316.950000 | -48 | -18 | -584 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -8.420918 | 20.984101 | 22.439433 | 228.302000 | 4 | 1 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -10.519406 | 13.611657 | 20.194036 | 217.922000 | -1 | 0 | 584 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 17.165414 | -22.875134 | -4.958630 | 191.415000 | -9 | 0 | -1416 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 19.117117 | -12.442106 | -2.791270 | 196.643000 | -13 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -9.394348 | 11.650708 | 9.270318 | 193.967000 | -12 | 0 | -1616 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -17.429687 | 0.114648 | 5.857768 | 201.886000 | -14 | 0 | -1888 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -1.025766 | 13.465072 | -3.229202 | 366.838000 | -6 | 0 | -1136 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 16.077044 | -11.200094 | -9.129395 | 352.319000 | -10 | 0 | -1592 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 35.558767 | -8.501531 | -7.471337 | 207.013000 | -8 | -1 | -1416 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 12.572759 | 16.565754 | -23.135994 | 216.349000 | -11 | -1 | -1872 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 4.697636 | -5.829288 | -2.020043 | 283.921000 | -5 | -4 | 1336 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 2.481257 | -8.272907 | -9.468467 | 282.440000 | -19 | 6 | 560 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -3.771539 | 0.388519 | -5.222835 | 240.141000 | -36 | 3 | -1568 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | -5.252487 | 1.696302 | 12.757055 | 238.913000 | -22 | -27 | -1840 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -2.214836 | 6.583181 | 3.355637 | 463.770000 | -34 | -67 | -1072 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -3.189825 | 6.379854 | 2.720308 | 462.343000 | -39 | -60 | -1544 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.605703 | -0.150788 | 3.995281 | 162.255000 | -12 | 0 | -1872 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -13.277364 | 4.238287 | 19.156918 | 169.445000 | -7 | -1 | -1160 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -18.028526 | 10.106930 | 22.951115 | 170.749000 | -11 | -1 | -1616 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -1.180254 | 6.177648 | 18.295979 | 162.408000 | -9 | 1 | -1104 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -8.852523 | 0.958863 | -0.475780 | 203.253000 | -33 | -6 | -1824 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 4.405955 | -6.013586 | -0.310281 | 203.801000 | -27 | 6 | -1096 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 1.705404 | -3.702597 | -1.408408 | 199.944000 | -28 | 7 | -1568 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 17.910 | 4.364 | 13.143 | 13.644 | 14.329 |
| kujo-source | default | Kujo fd | 16.579 | 3.943 | 11.255 | 12.234 | 12.978 |
| kujo-source | default | Paired kujo find | 17.908 | 3.986 | 12.857 | 14.058 | 16.152 |
| kujo-source | default | Paired Kujo fd | 16.745 | 3.780 | 11.889 | 12.965 | 14.599 |
| kujo-source | default | Blood bfd | 22.931 | 4.733 | 16.624 | 18.367 | 19.722 |
| kujo-source | all | kujo find | 14.419 | 3.074 | 9.462 | 11.469 | 11.555 |
| kujo-source | all | Kujo fd | 10.767 | 2.960 | 7.589 | 7.720 | 8.343 |
| kujo-source | all | Paired kujo find | 12.152 | 3.080 | 7.656 | 8.766 | 11.925 |
| kujo-source | all | Paired Kujo fd | 10.934 | 2.861 | 7.658 | 8.101 | 9.059 |
| kujo-source | all | Blood bfd | 15.001 | 3.625 | 11.376 | 11.409 | 11.603 |
| kujo-source | extension | kujo find | 12.972 | 3.304 | 9.379 | 9.668 | 9.926 |
| kujo-source | extension | Kujo fd | 11.846 | 3.210 | 8.187 | 8.606 | 8.683 |
| kujo-source | extension | Paired kujo find | 13.892 | 3.362 | 10.200 | 10.331 | 11.488 |
| kujo-source | extension | Paired Kujo fd | 11.417 | 3.003 | 7.890 | 8.235 | 9.132 |
| kujo-source | extension | Blood bfd | 14.940 | 3.820 | 10.706 | 11.117 | 13.139 |
| kujo-source | regex | kujo find | 12.866 | 3.183 | 9.518 | 9.819 | 11.801 |
| kujo-source | regex | Kujo fd | 11.404 | 2.954 | 8.310 | 8.450 | 10.989 |
| kujo-source | regex | Paired kujo find | 12.715 | 3.147 | 9.231 | 9.620 | 9.782 |
| kujo-source | regex | Paired Kujo fd | 11.062 | 2.802 | 8.075 | 8.180 | 8.260 |
| kujo-source | regex | Blood bfd | 15.724 | 3.720 | 11.944 | 11.967 | 12.921 |
| kujo-source | metadata | kujo find | 14.821 | 4.273 | 10.461 | 10.528 | 12.905 |
| kujo-source | metadata | Kujo fd | 12.832 | 4.043 | 8.641 | 8.648 | 8.907 |
| kujo-source | metadata | Paired kujo find | 13.889 | 4.251 | 9.418 | 9.638 | 10.706 |
| kujo-source | metadata | Paired Kujo fd | 12.748 | 3.983 | 8.662 | 8.820 | 9.034 |
| kujo-source | metadata | Blood bfd | 16.979 | 4.665 | 11.519 | 12.621 | 21.642 |
| kujo-source | sorted | kujo find | 22.242 | 9.421 | 12.149 | 12.719 | 15.288 |
| kujo-source | sorted | Kujo fd | 22.407 | 9.242 | 12.021 | 13.216 | 14.939 |
| kujo-source | sorted | Paired kujo find | 22.503 | 8.974 | 12.797 | 13.635 | 15.458 |
| kujo-source | sorted | Paired Kujo fd | 22.059 | 8.863 | 13.138 | 13.196 | 16.263 |
| kujo-source | sorted | Blood bfd | 23.131 | 9.541 | 13.200 | 13.773 | 14.112 |
| kujo-source | traversal-only | kujo find | 14.220 | 3.274 | 10.546 | 10.946 | 11.361 |
| kujo-source | traversal-only | Kujo fd | 12.889 | 3.125 | 9.353 | 9.764 | 11.271 |
| kujo-source | traversal-only | Paired kujo find | 13.926 | 3.373 | 9.894 | 10.553 | 12.820 |
| kujo-source | traversal-only | Paired Kujo fd | 12.455 | 3.311 | 9.106 | 9.144 | 11.379 |
| kujo-source | traversal-only | Blood bfd | 16.673 | 3.716 | 11.804 | 12.957 | 15.427 |
| kujo-source | first | kujo find | 10.110 | 2.415 | 7.668 | 7.695 | 7.734 |
| kujo-source | first | Kujo fd | 8.403 | 2.347 | 6.014 | 6.239 | 6.245 |
| kujo-source | first | Paired kujo find | 10.509 | 2.612 | 6.828 | 7.897 | 8.691 |
| kujo-source | first | Paired Kujo fd | 8.231 | 2.322 | 5.796 | 5.959 | 6.620 |
| kujo-source | first | Blood bfd | 12.776 | 2.896 | 9.731 | 9.886 | 10.108 |
| kujo-source | startup | kujo find | 8.115 | 2.284 | 5.671 | 5.739 | 6.017 |
| kujo-source | startup | Kujo fd | 7.215 | 2.111 | 5.086 | 5.141 | 5.208 |
| kujo-source | startup | Paired kujo find | 7.703 | 2.169 | 5.323 | 5.525 | 6.321 |
| kujo-source | startup | Paired Kujo fd | 7.038 | 2.038 | 4.929 | 5.000 | 5.066 |
| kujo-source | startup | Blood bfd | 11.168 | 2.563 | 8.386 | 8.639 | 8.642 |
| generated-30000 | default | kujo find | 71.100 | 19.310 | 51.790 | 52.104 | 54.975 |
| generated-30000 | default | Kujo fd | 71.982 | 18.419 | 49.972 | 53.108 | 55.904 |
| generated-30000 | default | Paired kujo find | 71.275 | 18.598 | 50.020 | 53.441 | 56.625 |
| generated-30000 | default | Paired Kujo fd | 68.764 | 18.565 | 48.378 | 50.363 | 51.794 |
| generated-30000 | default | Blood bfd | 76.359 | 18.599 | 56.517 | 57.760 | 59.743 |
| generated-30000 | all | kujo find | 146.778 | 41.308 | 103.085 | 105.266 | 106.523 |
| generated-30000 | all | Kujo fd | 147.405 | 41.804 | 97.652 | 105.541 | 105.601 |
| generated-30000 | all | Paired kujo find | 145.326 | 41.206 | 97.368 | 103.584 | 119.190 |
| generated-30000 | all | Paired Kujo fd | 140.759 | 40.331 | 100.428 | 102.336 | 105.197 |
| generated-30000 | all | Blood bfd | 151.124 | 44.037 | 106.306 | 106.882 | 109.971 |
| generated-30000 | extension | kujo find | 150.808 | 37.556 | 106.403 | 113.273 | 119.026 |
| generated-30000 | extension | Kujo fd | 150.363 | 38.327 | 102.440 | 109.028 | 114.294 |
| generated-30000 | extension | Paired kujo find | 144.371 | 37.858 | 98.269 | 106.708 | 113.549 |
| generated-30000 | extension | Paired Kujo fd | 143.215 | 37.973 | 100.990 | 105.940 | 107.270 |
| generated-30000 | extension | Blood bfd | 151.663 | 41.922 | 108.467 | 109.741 | 112.314 |
| generated-30000 | regex | kujo find | 142.724 | 37.885 | 99.482 | 104.926 | 105.971 |
| generated-30000 | regex | Kujo fd | 138.545 | 38.328 | 98.978 | 99.530 | 102.793 |
| generated-30000 | regex | Paired kujo find | 140.202 | 37.738 | 97.096 | 100.679 | 102.464 |
| generated-30000 | regex | Paired Kujo fd | 137.753 | 37.239 | 100.379 | 100.596 | 101.003 |
| generated-30000 | regex | Blood bfd | 149.184 | 41.058 | 102.234 | 107.414 | 109.245 |
| generated-30000 | metadata | kujo find | 355.866 | 248.796 | 106.879 | 110.745 | 111.803 |
| generated-30000 | metadata | Kujo fd | 357.299 | 248.587 | 103.998 | 108.086 | 110.282 |
| generated-30000 | metadata | Paired kujo find | 353.834 | 243.092 | 110.449 | 110.742 | 115.260 |
| generated-30000 | metadata | Paired Kujo fd | 354.302 | 241.735 | 107.044 | 109.810 | 113.224 |
| generated-30000 | metadata | Blood bfd | 359.654 | 248.608 | 108.178 | 111.506 | 112.277 |
| generated-30000 | sorted | kujo find | 161.679 | 56.098 | 98.598 | 105.223 | 105.581 |
| generated-30000 | sorted | Kujo fd | 158.492 | 54.779 | 98.976 | 102.087 | 103.957 |
| generated-30000 | sorted | Paired kujo find | 159.193 | 54.260 | 104.933 | 105.916 | 106.295 |
| generated-30000 | sorted | Paired Kujo fd | 164.537 | 56.648 | 99.740 | 107.889 | 108.255 |
| generated-30000 | sorted | Blood bfd | 160.769 | 57.993 | 100.768 | 103.578 | 104.914 |
| generated-30000 | traversal-only | kujo find | 142.631 | 39.092 | 102.228 | 103.523 | 103.539 |
| generated-30000 | traversal-only | Kujo fd | 138.751 | 36.884 | 99.788 | 102.195 | 105.117 |
| generated-30000 | traversal-only | Paired kujo find | 139.243 | 37.723 | 100.354 | 101.520 | 107.179 |
| generated-30000 | traversal-only | Paired Kujo fd | 139.059 | 39.685 | 98.131 | 99.374 | 109.134 |
| generated-30000 | traversal-only | Blood bfd | 144.637 | 41.702 | 96.904 | 102.935 | 106.391 |
| generated-30000 | first | kujo find | 10.148 | 2.564 | 7.123 | 7.663 | 7.684 |
| generated-30000 | first | Kujo fd | 8.321 | 2.326 | 5.640 | 5.926 | 8.262 |
| generated-30000 | first | Paired kujo find | 9.664 | 2.572 | 7.060 | 7.250 | 8.414 |
| generated-30000 | first | Paired Kujo fd | 8.679 | 2.222 | 6.057 | 6.236 | 6.612 |
| generated-30000 | first | Blood bfd | 13.543 | 3.105 | 10.167 | 10.244 | 10.438 |
| generated-30000 | startup | kujo find | 7.667 | 2.172 | 5.473 | 5.495 | 5.990 |
| generated-30000 | startup | Kujo fd | 7.280 | 2.108 | 4.938 | 5.172 | 5.269 |
| generated-30000 | startup | Paired kujo find | 7.524 | 2.279 | 5.226 | 5.317 | 9.823 |
| generated-30000 | startup | Paired Kujo fd | 7.499 | 2.146 | 4.879 | 5.353 | 5.542 |
| generated-30000 | startup | Blood bfd | 11.686 | 2.707 | 8.572 | 8.979 | 9.390 |
| linux-6.12 | default | kujo find | 1166.445 | 262.060 | 865.506 | 904.385 | 1011.033 |
| linux-6.12 | default | Kujo fd | 1173.582 | 265.877 | 870.250 | 907.705 | 965.623 |
| linux-6.12 | default | Paired kujo find | 1159.984 | 250.125 | 887.994 | 896.651 | 942.857 |
| linux-6.12 | default | Paired Kujo fd | 1153.647 | 251.588 | 862.184 | 904.106 | 959.149 |
| linux-6.12 | default | Blood bfd | 1198.226 | 256.846 | 884.679 | 936.492 | 992.044 |
| linux-6.12 | all | kujo find | 1193.590 | 255.918 | 864.459 | 912.681 | 958.825 |
| linux-6.12 | all | Kujo fd | 1148.215 | 256.178 | 875.876 | 883.589 | 906.806 |
| linux-6.12 | all | Paired kujo find | 1171.142 | 270.836 | 879.619 | 931.930 | 944.148 |
| linux-6.12 | all | Paired Kujo fd | 1149.463 | 241.646 | 888.864 | 907.202 | 926.589 |
| linux-6.12 | all | Blood bfd | 1170.855 | 246.514 | 873.269 | 916.337 | 954.096 |
| linux-6.12 | extension | kujo find | 1142.891 | 252.422 | 867.935 | 901.890 | 918.209 |
| linux-6.12 | extension | Kujo fd | 1164.121 | 258.075 | 869.115 | 902.077 | 956.424 |
| linux-6.12 | extension | Paired kujo find | 1182.158 | 256.223 | 844.693 | 921.528 | 950.036 |
| linux-6.12 | extension | Paired Kujo fd | 1137.794 | 258.138 | 863.386 | 877.748 | 900.316 |
| linux-6.12 | extension | Blood bfd | 1168.590 | 248.770 | 871.169 | 914.954 | 939.416 |
| linux-6.12 | regex | kujo find | 1191.900 | 238.409 | 913.638 | 937.460 | 953.491 |
| linux-6.12 | regex | Kujo fd | 1138.992 | 248.605 | 878.243 | 890.387 | 927.074 |
| linux-6.12 | regex | Paired kujo find | 1140.007 | 242.066 | 881.231 | 899.434 | 910.170 |
| linux-6.12 | regex | Paired Kujo fd | 1141.009 | 246.248 | 876.989 | 898.394 | 918.907 |
| linux-6.12 | regex | Blood bfd | 1191.588 | 264.295 | 868.129 | 926.358 | 986.305 |
| linux-6.12 | metadata | kujo find | 1715.992 | 776.385 | 906.980 | 946.420 | 987.485 |
| linux-6.12 | metadata | Kujo fd | 1720.746 | 802.113 | 916.184 | 935.049 | 953.097 |
| linux-6.12 | metadata | Paired kujo find | 1716.896 | 795.979 | 914.690 | 920.917 | 951.888 |
| linux-6.12 | metadata | Paired Kujo fd | 1700.450 | 782.300 | 891.261 | 920.521 | 950.375 |
| linux-6.12 | metadata | Blood bfd | 1755.828 | 801.945 | 924.517 | 944.716 | 960.119 |
| linux-6.12 | sorted | kujo find | 1181.132 | 285.510 | 890.057 | 895.622 | 906.686 |
| linux-6.12 | sorted | Kujo fd | 1194.585 | 280.376 | 874.779 | 909.963 | 929.805 |
| linux-6.12 | sorted | Paired kujo find | 1240.318 | 297.688 | 914.200 | 942.630 | 977.038 |
| linux-6.12 | sorted | Paired Kujo fd | 1214.891 | 285.495 | 911.822 | 929.396 | 960.572 |
| linux-6.12 | sorted | Blood bfd | 1229.945 | 289.003 | 881.542 | 938.743 | 940.942 |
| linux-6.12 | traversal-only | kujo find | 1169.264 | 253.410 | 906.407 | 914.970 | 955.137 |
| linux-6.12 | traversal-only | Kujo fd | 1197.257 | 243.940 | 894.007 | 957.629 | 994.234 |
| linux-6.12 | traversal-only | Paired kujo find | 1146.726 | 254.008 | 891.428 | 904.121 | 969.269 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1165.188 | 248.300 | 871.359 | 916.888 | 938.625 |
| linux-6.12 | traversal-only | Blood bfd | 1172.729 | 263.785 | 883.633 | 923.806 | 955.449 |
| linux-6.12 | first | kujo find | 10.519 | 2.625 | 7.437 | 7.958 | 8.294 |
| linux-6.12 | first | Kujo fd | 8.216 | 2.355 | 5.637 | 5.826 | 6.375 |
| linux-6.12 | first | Paired kujo find | 9.949 | 2.572 | 6.638 | 7.331 | 7.764 |
| linux-6.12 | first | Paired Kujo fd | 8.469 | 2.332 | 5.642 | 6.251 | 8.555 |
| linux-6.12 | first | Blood bfd | 13.236 | 3.048 | 9.582 | 10.161 | 11.132 |
| linux-6.12 | startup | kujo find | 8.471 | 2.359 | 5.575 | 6.029 | 6.864 |
| linux-6.12 | startup | Kujo fd | 7.284 | 2.215 | 4.807 | 5.069 | 8.453 |
| linux-6.12 | startup | Paired kujo find | 7.432 | 2.282 | 5.109 | 5.218 | 6.871 |
| linux-6.12 | startup | Paired Kujo fd | 7.116 | 2.242 | 4.589 | 4.875 | 5.163 |
| linux-6.12 | startup | Blood bfd | 11.293 | 2.786 | 8.325 | 8.507 | 9.428 |
| kubernetes-v1.32.0 | default | kujo find | 1030.528 | 228.302 | 782.795 | 802.680 | 830.287 |
| kubernetes-v1.32.0 | default | Kujo fd | 1023.156 | 217.922 | 774.138 | 802.778 | 822.334 |
| kubernetes-v1.32.0 | default | Paired kujo find | 1008.089 | 226.101 | 770.400 | 789.395 | 813.223 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1002.962 | 221.774 | 781.188 | 794.812 | 835.528 |
| kubernetes-v1.32.0 | default | Blood bfd | 1009.544 | 219.229 | 780.745 | 790.315 | 853.858 |
| kubernetes-v1.32.0 | all | kujo find | 989.183 | 191.415 | 778.855 | 799.604 | 815.240 |
| kubernetes-v1.32.0 | all | Kujo fd | 999.616 | 196.643 | 785.280 | 807.423 | 854.734 |
| kubernetes-v1.32.0 | all | Paired kujo find | 994.142 | 193.470 | 771.116 | 800.453 | 847.398 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 1002.407 | 201.291 | 801.116 | 808.367 | 888.637 |
| kubernetes-v1.32.0 | all | Blood bfd | 1012.058 | 193.756 | 794.376 | 814.235 | 828.141 |
| kubernetes-v1.32.0 | extension | kujo find | 983.347 | 199.124 | 760.665 | 780.203 | 805.626 |
| kubernetes-v1.32.0 | extension | Kujo fd | 995.265 | 193.967 | 759.729 | 792.816 | 810.805 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 976.587 | 193.018 | 771.437 | 793.624 | 804.939 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 985.995 | 197.664 | 779.142 | 786.732 | 834.278 |
| kubernetes-v1.32.0 | extension | Blood bfd | 983.614 | 190.832 | 760.076 | 796.523 | 827.035 |
| kubernetes-v1.32.0 | regex | kujo find | 981.453 | 191.670 | 772.959 | 783.171 | 818.485 |
| kubernetes-v1.32.0 | regex | Kujo fd | 981.736 | 201.886 | 748.078 | 788.043 | 825.958 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 986.215 | 200.057 | 756.206 | 785.582 | 812.500 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 975.879 | 189.349 | 760.784 | 786.625 | 795.996 |
| kubernetes-v1.32.0 | regex | Blood bfd | 981.622 | 202.314 | 766.291 | 780.610 | 841.633 |
| kubernetes-v1.32.0 | metadata | kujo find | 1165.276 | 366.838 | 788.589 | 806.425 | 865.564 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1140.611 | 352.319 | 761.869 | 788.362 | 809.512 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1168.505 | 357.835 | 800.847 | 808.969 | 818.600 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1149.740 | 355.814 | 780.254 | 792.643 | 839.694 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1151.811 | 359.007 | 769.122 | 785.810 | 857.037 |
| kubernetes-v1.32.0 | sorted | kujo find | 1000.719 | 207.013 | 776.246 | 802.528 | 864.211 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 1025.786 | 216.349 | 791.239 | 807.404 | 876.122 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 1008.190 | 220.314 | 767.235 | 783.953 | 892.165 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 1048.922 | 210.764 | 765.105 | 821.471 | 859.916 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 1009.220 | 211.369 | 774.702 | 799.402 | 815.385 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 975.700 | 192.260 | 749.397 | 783.637 | 832.206 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 979.582 | 190.814 | 785.470 | 787.828 | 845.959 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 972.030 | 189.756 | 769.168 | 789.978 | 808.063 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 986.021 | 195.418 | 775.068 | 791.465 | 818.958 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 984.572 | 197.589 | 781.608 | 790.429 | 802.868 |
| kubernetes-v1.32.0 | first | kujo find | 9.843 | 2.634 | 7.025 | 7.315 | 7.438 |
| kubernetes-v1.32.0 | first | Kujo fd | 8.462 | 2.318 | 5.731 | 6.167 | 6.260 |
| kubernetes-v1.32.0 | first | Paired kujo find | 10.064 | 2.718 | 6.892 | 7.346 | 10.384 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 8.618 | 2.485 | 5.852 | 6.144 | 7.171 |
| kubernetes-v1.32.0 | first | Blood bfd | 12.442 | 3.002 | 9.141 | 9.531 | 9.894 |
| kubernetes-v1.32.0 | startup | kujo find | 8.332 | 2.344 | 5.618 | 5.998 | 8.249 |
| kubernetes-v1.32.0 | startup | Kujo fd | 7.629 | 2.339 | 4.726 | 5.352 | 5.538 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 8.122 | 2.355 | 5.090 | 5.767 | 7.851 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 7.667 | 2.264 | 5.027 | 5.403 | 5.910 |
| kubernetes-v1.32.0 | startup | Blood bfd | 10.739 | 2.747 | 7.852 | 8.056 | 8.106 |
| generated-wide-16384 | default | kujo find | 752.918 | 169.866 | 7.551 | 583.052 | 618.189 |
| generated-wide-16384 | default | Kujo fd | 753.204 | 160.922 | 582.267 | 594.825 | 596.305 |
| generated-wide-16384 | default | Paired kujo find | 785.459 | 168.713 | 591.574 | 610.739 | 626.507 |
| generated-wide-16384 | default | Paired Kujo fd | 782.301 | 169.455 | 579.371 | 612.846 | 613.570 |
| generated-wide-16384 | default | Blood bfd | 798.928 | 177.951 | 590.778 | 621.044 | 653.008 |
| generated-wide-16384 | all | kujo find | 769.018 | 158.418 | 598.541 | 609.645 | 632.545 |
| generated-wide-16384 | all | Kujo fd | 770.181 | 162.255 | 602.168 | 604.870 | 625.404 |
| generated-wide-16384 | all | Paired kujo find | 788.302 | 157.743 | 587.179 | 630.559 | 661.888 |
| generated-wide-16384 | all | Paired Kujo fd | 766.185 | 157.127 | 578.081 | 603.484 | 694.668 |
| generated-wide-16384 | all | Blood bfd | 770.332 | 155.054 | 590.556 | 600.385 | 634.577 |
| generated-wide-16384 | extension | kujo find | 778.586 | 169.445 | 571.921 | 606.449 | 633.304 |
| generated-wide-16384 | extension | Kujo fd | 784.455 | 170.749 | 599.354 | 612.749 | 622.424 |
| generated-wide-16384 | extension | Paired kujo find | 759.429 | 163.934 | 580.227 | 595.495 | 637.672 |
| generated-wide-16384 | extension | Paired Kujo fd | 761.503 | 158.031 | 584.121 | 600.255 | 621.150 |
| generated-wide-16384 | extension | Blood bfd | 774.348 | 165.742 | 597.041 | 608.606 | 628.899 |
| generated-wide-16384 | traversal-only | kujo find | 750.510 | 159.313 | 582.336 | 591.197 | 619.138 |
| generated-wide-16384 | traversal-only | Kujo fd | 766.722 | 162.408 | 577.178 | 596.095 | 622.903 |
| generated-wide-16384 | traversal-only | Paired kujo find | 789.602 | 167.468 | 557.310 | 617.441 | 661.053 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 748.426 | 159.464 | 566.905 | 588.429 | 619.657 |
| generated-wide-16384 | traversal-only | Blood bfd | 760.544 | 167.030 | 585.901 | 593.514 | 645.690 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.343 | 1.445 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 5.718 | 1.606 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.976 | 1.337 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.394 | 1.419 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.886 | 1.400 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.748 | 0.493 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.686 | 0.448 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.706 | 0.429 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.893 | 0.591 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.684 | 0.438 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 4.805 | 2.509 | 4.117 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 4.756 | 1.941 | 3.613 |
| source | kujo-fd | cold | 8 | 7 | 30 | 4.288 | 1.855 | 3.163 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.921 | 2.312 | 2.032 |
| source | bfd | cold | 8 | 7 | 30 | 3.813 | 2.345 | 5.624 |
| source | kujo | warm | 8 | 7 | 30 | 1.489 | 0.772 | 7.246 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.677 | 0.926 | 3.489 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.674 | 0.877 | 4.336 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.511 | 0.995 | 3.811 |
| source | bfd | warm | 8 | 7 | 30 | 1.444 | 0.853 | 5.446 |
| wide | kujo | cold | 1 | 0 | 8210 | 892.235 | 172.804 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 967.229 | 182.971 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 895.844 | 169.562 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 930.853 | 176.154 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 927.871 | 170.974 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 193.774 | 97.100 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 193.301 | 97.598 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 198.214 | 99.407 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 193.207 | 96.918 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 176.963 | 88.791 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1130.196 | 279.305 | 6.952 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1135.879 | 283.279 | 5.791 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1209.781 | 271.853 | 5.604 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1164.963 | 275.986 | 6.067 |
| wide | bfd | cold | 8 | 7 | 8198 | 1111.321 | 271.766 | 10.788 |
| wide | kujo | warm | 8 | 7 | 8210 | 524.114 | 253.178 | 4.613 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 507.524 | 252.652 | 5.229 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 513.719 | 255.075 | 5.248 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 508.459 | 250.834 | 5.380 |
| wide | bfd | warm | 8 | 7 | 8198 | 517.709 | 258.040 | 7.715 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.933 | 6.293 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 3.098 | 3.996 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 4.043 | 4.103 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.129 | 3.703 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.786 | 3.851 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.709 | 0.801 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.674 | 0.781 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.703 | 0.844 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.693 | 0.792 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.902 | 0.917 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 3.814 | 4.198 | 3.105 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 5.653 | 3.783 | 3.507 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 4.404 | 4.179 | 3.456 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.872 | 3.998 | 2.555 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.708 | 5.140 | 6.283 |
| source-default | kujo | warm | 8 | 7 | 30 | 1.639 | 1.352 | 4.033 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 1.696 | 1.464 | 3.975 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 1.438 | 1.109 | 4.948 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.608 | 1.235 | 4.196 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.534 | 1.202 | 5.334 |
| generated-default | kujo | cold | 1 | 0 | 314 | 37.010 | 32.427 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 39.281 | 33.459 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 35.306 | 33.214 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 34.533 | 33.717 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 34.948 | 34.033 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 10.018 | 4.954 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.705 | 4.058 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 10.682 | 5.046 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 10.343 | 4.875 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.781 | 3.847 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 44.081 | 38.037 | 119.885 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 50.110 | 41.935 | 131.670 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 47.780 | 42.201 | 129.750 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 44.231 | 38.922 | 135.527 |
| generated-default | bfd | cold | 8 | 7 | 314 | 45.754 | 39.827 | 120.230 |
| generated-default | kujo | warm | 8 | 7 | 314 | 16.615 | 8.194 | 83.950 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 17.552 | 8.527 | 85.266 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 16.425 | 7.884 | 78.123 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 17.545 | 8.237 | 81.292 |
| generated-default | bfd | warm | 8 | 7 | 314 | 17.344 | 9.059 | 64.534 |
