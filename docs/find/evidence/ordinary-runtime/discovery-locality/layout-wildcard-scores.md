| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 28/36 | 30/36 | 25/36 | 32/36 |
| Synthetic cold | 6/36 | 11/36 | 10/36 | 24/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 32/36 | 34/36 | 32/36 | 36/36 |
| Production cold | 20/36 | 24/36 | 18/36 | 28/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 2/8 | 4/8 | 4/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.659 | 1.593 | 1.670 | 1.512 | 1.556 | 5.082 | — |
| Synthetic warm | kujo-source | all | 1 | 1.260 | 1.176 | 1.303 | 1.175 | 1.283 | 2.853 | 1.443 |
| Synthetic warm | kujo-source | extension | 1 | 1.254 | 1.193 | 1.262 | 1.193 | 1.327 | 3.200 | 1.539 |
| Synthetic warm | kujo-source | regex | 1 | 1.263 | 1.201 | 1.312 | 1.193 | 1.395 | 3.025 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.486 | 1.398 | 1.444 | 1.366 | 1.521 | 3.752 | 1.731 |
| Synthetic warm | kujo-source | sorted | 1 | 2.942 | 2.851 | 2.974 | 2.808 | 2.970 | 4.576 | 2.960 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.195 | 1.130 | 1.191 | 1.117 | 1.342 | 2.608 | 1.439 |
| Synthetic warm | kujo-source | first | 1 | 1.022 | 0.982 | 1.020 | 0.965 | 1.040 | 2.173 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.926 | 0.887 | 0.906 | 0.883 | 0.940 | 1.640 | — |
| Synthetic warm | kujo-source | default | 8 | 2.267 | 2.199 | 2.198 | 2.080 | 2.026 | 6.738 | — |
| Synthetic warm | kujo-source | all | 8 | 1.882 | 1.784 | 1.791 | 1.753 | 1.785 | 4.531 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.934 | 1.812 | 1.937 | 1.834 | 1.783 | 4.861 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.842 | 1.838 | 1.850 | 1.674 | 1.780 | 4.629 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.010 | 1.909 | 1.982 | 1.856 | 1.824 | 6.214 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.609 | 3.474 | 3.542 | 3.463 | 3.417 | 6.194 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.785 | 1.775 | 1.789 | 1.662 | 1.807 | 4.301 | — |
| Synthetic warm | kujo-source | first | 8 | 1.055 | 1.004 | 1.060 | 0.997 | 1.083 | 3.152 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.920 | 0.902 | 0.918 | 0.873 | 0.936 | 1.615 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.080 | 4.975 | 5.059 | 5.021 | 5.358 | 10.609 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.087 | 17.103 | 17.107 | 16.966 | 18.315 | 29.892 | 23.918 |
| Synthetic warm | generated-30000 | extension | 1 | 16.342 | 16.235 | 16.431 | 16.416 | 17.184 | 30.424 | 31.024 |
| Synthetic warm | generated-30000 | regex | 1 | 16.409 | 16.366 | 16.393 | 16.334 | 18.622 | 34.538 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 59.182 | 59.101 | 58.311 | 58.609 | 65.102 | 144.634 | 67.909 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.079 | 26.106 | 26.155 | 26.141 | 27.058 | 37.586 | 30.947 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.549 | 15.565 | 15.980 | 15.616 | 17.338 | 25.366 | 26.853 |
| Synthetic warm | generated-30000 | first | 1 | 1.001 | 0.954 | 0.997 | 0.944 | 1.014 | 2.314 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.923 | 0.883 | 0.915 | 0.870 | 0.982 | 1.632 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.955 | 3.225 | 3.362 | 3.230 | 3.565 | 8.833 | — |
| Synthetic warm | generated-30000 | all | 8 | 8.068 | 8.211 | 7.906 | 8.039 | 8.862 | 16.655 | — |
| Synthetic warm | generated-30000 | extension | 8 | 8.022 | 7.496 | 7.519 | 7.933 | 8.100 | 15.899 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.836 | 7.939 | 8.014 | 7.758 | 8.832 | 16.224 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 20.912 | 20.753 | 20.669 | 20.676 | 23.468 | 47.579 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.408 | 17.987 | 18.133 | 18.215 | 19.553 | 25.752 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 7.330 | 7.586 | 7.159 | 7.370 | 8.006 | 14.150 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.035 | 0.992 | 1.072 | 0.963 | 1.062 | 4.987 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.924 | 0.891 | 0.940 | 0.895 | 0.939 | 1.659 | — |
| Synthetic cold | kujo-source | default | 1 | 18.860 | 14.977 | 17.583 | 14.458 | 13.519 | 26.795 | — |
| Synthetic cold | kujo-source | all | 1 | 14.282 | 11.716 | 13.514 | 10.890 | 10.806 | 19.003 | 11.001 |
| Synthetic cold | kujo-source | extension | 1 | 14.002 | 13.339 | 13.340 | 13.382 | 10.898 | 20.873 | 11.795 |
| Synthetic cold | kujo-source | regex | 1 | 15.467 | 12.573 | 14.460 | 11.987 | 11.138 | 22.171 | — |
| Synthetic cold | kujo-source | metadata | 1 | 15.453 | 12.976 | 14.298 | 13.441 | 12.031 | 24.490 | 12.269 |
| Synthetic cold | kujo-source | sorted | 1 | 21.070 | 19.976 | 19.662 | 18.214 | 17.600 | 24.802 | 16.592 |
| Synthetic cold | kujo-source | traversal-only | 1 | 15.794 | 11.857 | 15.193 | 14.206 | 11.420 | 20.233 | 11.509 |
| Synthetic cold | kujo-source | first | 1 | 11.843 | 9.772 | 11.945 | 8.762 | 11.880 | 16.621 | — |
| Synthetic cold | kujo-source | startup | 1 | 7.963 | 6.704 | 7.609 | 6.305 | 8.337 | 13.301 | — |
| Synthetic cold | kujo-source | default | 8 | 17.730 | 18.245 | 16.753 | 13.829 | 12.572 | 25.711 | — |
| Synthetic cold | kujo-source | all | 8 | 15.046 | 10.932 | 12.686 | 9.801 | 10.451 | 20.344 | — |
| Synthetic cold | kujo-source | extension | 8 | 17.113 | 10.811 | 12.252 | 10.174 | 12.802 | 21.776 | — |
| Synthetic cold | kujo-source | regex | 8 | 14.725 | 11.638 | 13.521 | 11.642 | 10.696 | 20.870 | — |
| Synthetic cold | kujo-source | metadata | 8 | 16.600 | 11.503 | 13.253 | 10.222 | 10.727 | 21.160 | — |
| Synthetic cold | kujo-source | sorted | 8 | 20.334 | 18.029 | 18.649 | 17.648 | 17.668 | 25.751 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 13.678 | 10.772 | 13.192 | 10.549 | 10.736 | 20.939 | — |
| Synthetic cold | kujo-source | first | 8 | 12.179 | 9.438 | 10.767 | 8.743 | 8.734 | 17.578 | — |
| Synthetic cold | kujo-source | startup | 8 | 8.492 | 7.207 | 7.511 | 6.817 | 7.815 | 13.385 | — |
| Synthetic cold | generated-30000 | default | 1 | 57.912 | 52.083 | 57.156 | 56.181 | 54.929 | 71.749 | — |
| Synthetic cold | generated-30000 | all | 1 | 119.004 | 120.392 | 118.087 | 115.039 | 116.551 | 149.972 | 125.713 |
| Synthetic cold | generated-30000 | extension | 1 | 116.811 | 114.642 | 113.112 | 113.372 | 114.131 | 138.946 | 132.606 |
| Synthetic cold | generated-30000 | regex | 1 | 117.559 | 115.091 | 117.404 | 115.783 | 119.947 | 142.384 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 329.983 | 323.295 | 326.496 | 321.748 | 330.189 | 422.622 | 333.617 |
| Synthetic cold | generated-30000 | sorted | 1 | 139.577 | 134.762 | 131.520 | 131.086 | 134.690 | 154.084 | 135.859 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 118.304 | 113.257 | 115.608 | 111.445 | 114.718 | 133.895 | 127.722 |
| Synthetic cold | generated-30000 | first | 1 | 12.232 | 9.659 | 10.985 | 8.545 | 9.014 | 18.087 | — |
| Synthetic cold | generated-30000 | startup | 1 | 7.612 | 6.664 | 7.207 | 5.974 | 8.429 | 13.308 | — |
| Synthetic cold | generated-30000 | default | 8 | 28.626 | 25.997 | 25.656 | 23.283 | 23.880 | 37.256 | — |
| Synthetic cold | generated-30000 | all | 8 | 32.953 | 32.958 | 32.373 | 29.628 | 29.823 | 46.866 | — |
| Synthetic cold | generated-30000 | extension | 8 | 33.762 | 31.379 | 32.921 | 28.352 | 28.446 | 44.436 | — |
| Synthetic cold | generated-30000 | regex | 8 | 35.858 | 31.341 | 33.328 | 30.633 | 30.264 | 48.310 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 99.184 | 99.833 | 97.917 | 95.297 | 98.766 | 135.315 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 47.114 | 44.757 | 45.035 | 42.806 | 43.794 | 59.059 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 36.161 | 31.784 | 31.934 | 29.338 | 30.027 | 45.663 | — |
| Synthetic cold | generated-30000 | first | 8 | 12.025 | 9.183 | 11.118 | 8.409 | 9.374 | 19.885 | — |
| Synthetic cold | generated-30000 | startup | 8 | 7.522 | 6.415 | 7.097 | 6.088 | 8.729 | 13.065 | — |
| Million entries warm | generated-1000000 | default | 1 | 111.060 | 111.046 | 111.148 | 110.771 | 122.504 | 222.938 | — |
| Million entries warm | generated-1000000 | all | 1 | 520.418 | 515.881 | 516.976 | 516.968 | 559.535 | 859.189 | 723.151 |
| Million entries warm | generated-1000000 | extension | 1 | 495.529 | 495.825 | 495.104 | 497.170 | 522.635 | 879.965 | 946.328 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 477.896 | 482.248 | 479.276 | 479.104 | 533.559 | 730.821 | 844.133 |
| Million entries warm | generated-1000000 | default | 8 | 42.338 | 42.641 | 42.419 | 42.345 | 49.840 | 99.396 | — |
| Million entries warm | generated-1000000 | all | 8 | 195.144 | 192.185 | 192.688 | 191.845 | 222.718 | 336.706 | — |
| Million entries warm | generated-1000000 | extension | 8 | 182.213 | 182.925 | 182.357 | 182.148 | 197.553 | 313.063 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 174.500 | 174.437 | 175.181 | 175.286 | 199.656 | 273.370 | — |
| Production warm | linux-6.12 | default | 1 | 79.412 | 79.373 | 79.149 | 79.240 | 83.361 | 143.375 | — |
| Production warm | linux-6.12 | all | 1 | 74.152 | 73.990 | 73.981 | 73.740 | 78.511 | 124.901 | 120.987 |
| Production warm | linux-6.12 | extension | 1 | 71.199 | 71.481 | 71.567 | 71.628 | 73.790 | 107.222 | 142.196 |
| Production warm | linux-6.12 | regex | 1 | 71.330 | 71.109 | 71.334 | 71.242 | 78.583 | 109.840 | — |
| Production warm | linux-6.12 | metadata | 1 | 200.060 | 199.802 | 199.161 | 199.631 | 217.417 | 453.356 | 260.517 |
| Production warm | linux-6.12 | sorted | 1 | 96.186 | 96.373 | 96.841 | 97.151 | 100.975 | 152.848 | 142.768 |
| Production warm | linux-6.12 | traversal-only | 1 | 70.832 | 70.946 | 70.866 | 71.090 | 76.693 | 105.005 | 133.848 |
| Production warm | linux-6.12 | first | 1 | 1.034 | 0.962 | 1.053 | 1.022 | 1.109 | 2.495 | — |
| Production warm | linux-6.12 | startup | 1 | 0.960 | 1.039 | 1.053 | 1.039 | 1.235 | 1.707 | — |
| Production warm | linux-6.12 | default | 8 | 30.244 | 30.273 | 29.728 | 29.811 | 33.706 | 55.568 | — |
| Production warm | linux-6.12 | all | 8 | 28.344 | 28.061 | 28.144 | 27.898 | 31.362 | 49.710 | — |
| Production warm | linux-6.12 | extension | 8 | 26.374 | 26.378 | 26.764 | 26.543 | 28.824 | 44.753 | — |
| Production warm | linux-6.12 | regex | 8 | 26.280 | 26.541 | 26.464 | 26.512 | 30.771 | 45.316 | — |
| Production warm | linux-6.12 | metadata | 8 | 69.230 | 69.177 | 69.125 | 69.103 | 77.811 | 151.440 | — |
| Production warm | linux-6.12 | sorted | 8 | 53.203 | 55.433 | 55.329 | 53.979 | 58.377 | 71.665 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.141 | 26.093 | 26.405 | 26.341 | 30.117 | 41.953 | — |
| Production warm | linux-6.12 | first | 8 | 1.029 | 0.954 | 1.043 | 0.955 | 1.031 | 3.653 | — |
| Production warm | linux-6.12 | startup | 8 | 0.926 | 0.904 | 0.917 | 0.888 | 0.949 | 1.624 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 61.104 | 60.921 | 60.868 | 60.452 | 60.747 | 94.767 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 46.921 | 46.944 | 47.134 | 47.075 | 47.678 | 73.739 | 84.226 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 45.842 | 45.751 | 45.829 | 45.653 | 45.742 | 63.637 | 92.888 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 45.600 | 45.096 | 45.584 | 45.432 | 47.526 | 65.145 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 86.171 | 85.795 | 85.729 | 85.934 | 90.025 | 187.097 | 126.325 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 56.264 | 56.155 | 56.530 | 56.228 | 57.006 | 79.465 | 91.754 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 45.796 | 45.732 | 45.793 | 45.731 | 46.834 | 62.890 | 89.165 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.035 | 0.961 | 1.027 | 0.997 | 1.034 | 2.280 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.906 | 0.880 | 0.910 | 0.863 | 0.933 | 1.608 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 25.293 | 25.049 | 24.865 | 24.876 | 26.460 | 40.756 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.166 | 18.028 | 18.124 | 17.975 | 20.529 | 29.637 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.805 | 16.835 | 16.986 | 16.863 | 18.036 | 27.446 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 16.984 | 17.149 | 17.008 | 17.041 | 18.952 | 28.026 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 30.706 | 31.004 | 31.062 | 31.163 | 34.572 | 63.896 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.076 | 27.774 | 28.164 | 27.483 | 30.532 | 38.593 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 16.745 | 16.836 | 16.711 | 16.688 | 18.449 | 26.437 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.027 | 0.971 | 1.029 | 0.964 | 1.024 | 3.542 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.919 | 0.917 | 0.935 | 0.905 | 0.967 | 1.650 | — |
| Production cold | linux-6.12 | default | 1 | 891.972 | 926.077 | 933.843 | 911.464 | 919.313 | 1099.127 | — |
| Production cold | linux-6.12 | all | 1 | 923.507 | 909.894 | 1005.138 | 945.434 | 957.806 | 1040.206 | 1030.000 |
| Production cold | linux-6.12 | extension | 1 | 938.092 | 933.837 | 923.307 | 915.688 | 915.535 | 1000.494 | 1031.995 |
| Production cold | linux-6.12 | regex | 1 | 907.300 | 902.083 | 890.260 | 919.884 | 927.186 | 968.060 | — |
| Production cold | linux-6.12 | metadata | 1 | 1471.170 | 1446.993 | 1553.921 | 1540.609 | 1493.070 | 1935.368 | 1574.881 |
| Production cold | linux-6.12 | sorted | 1 | 1000.136 | 981.875 | 981.795 | 988.682 | 1027.688 | 1141.965 | 1076.456 |
| Production cold | linux-6.12 | traversal-only | 1 | 906.218 | 898.172 | 935.908 | 912.915 | 915.048 | 976.021 | 1014.941 |
| Production cold | linux-6.12 | first | 1 | 12.411 | 9.786 | 14.688 | 9.534 | 9.755 | 18.094 | — |
| Production cold | linux-6.12 | startup | 1 | 7.955 | 7.055 | 7.316 | 6.496 | 7.981 | 13.762 | — |
| Production cold | linux-6.12 | default | 8 | 310.159 | 309.507 | 320.479 | 309.166 | 317.255 | 360.177 | — |
| Production cold | linux-6.12 | all | 8 | 314.213 | 307.455 | 318.303 | 308.928 | 313.045 | 318.702 | — |
| Production cold | linux-6.12 | extension | 8 | 318.570 | 310.407 | 313.090 | 310.013 | 315.491 | 315.578 | — |
| Production cold | linux-6.12 | regex | 8 | 311.173 | 317.292 | 312.909 | 313.141 | 315.004 | 320.160 | — |
| Production cold | linux-6.12 | metadata | 8 | 340.623 | 349.117 | 348.972 | 341.414 | 359.064 | 424.283 | — |
| Production cold | linux-6.12 | sorted | 8 | 358.439 | 344.391 | 352.183 | 352.229 | 351.739 | 354.311 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 313.644 | 316.736 | 308.836 | 310.347 | 309.355 | 313.409 | — |
| Production cold | linux-6.12 | first | 8 | 13.064 | 10.353 | 11.468 | 9.040 | 9.222 | 18.578 | — |
| Production cold | linux-6.12 | startup | 8 | 8.248 | 7.043 | 7.816 | 6.918 | 8.585 | 14.201 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 798.623 | 794.449 | 807.682 | 781.873 | 801.904 | 902.087 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 769.434 | 761.661 | 798.940 | 780.840 | 771.666 | 883.550 | 823.555 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 748.596 | 764.071 | 755.915 | 767.070 | 778.858 | 826.972 | 820.289 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 819.282 | 816.532 | 764.204 | 758.649 | 764.988 | 816.753 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 939.483 | 954.197 | 948.683 | 946.769 | 958.928 | 1092.625 | 991.937 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 788.669 | 782.989 | 781.071 | 749.884 | 762.191 | 865.039 | 821.548 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 809.976 | 801.608 | 788.543 | 776.799 | 839.417 | 837.524 | 849.661 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 12.854 | 9.881 | 12.229 | 9.783 | 9.448 | 18.010 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 8.170 | 6.996 | 7.937 | 6.936 | 8.507 | 14.632 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 282.225 | 285.709 | 286.835 | 259.726 | 280.111 | 282.505 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 259.890 | 254.570 | 263.732 | 256.913 | 263.511 | 262.092 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 272.387 | 266.794 | 267.259 | 264.922 | 270.399 | 291.511 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 270.467 | 258.265 | 258.537 | 259.953 | 253.548 | 265.662 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 285.711 | 284.975 | 287.471 | 281.286 | 287.688 | 303.999 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 285.246 | 289.436 | 271.399 | 269.479 | 278.500 | 289.917 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 258.461 | 257.170 | 266.143 | 272.230 | 271.878 | 269.337 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 12.508 | 9.672 | 12.047 | 9.305 | 9.808 | 18.471 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 8.719 | 7.062 | 7.619 | 6.688 | 8.163 | 17.186 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 31.429 | 31.352 | 31.304 | 31.111 | 33.721 | 51.779 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 30.734 | 30.591 | 30.620 | 30.593 | 32.400 | 51.158 | 59.630 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 31.384 | 31.397 | 31.697 | 31.384 | 33.264 | 52.976 | 65.255 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 30.126 | 30.439 | 30.758 | 30.639 | 32.696 | 43.183 | 62.793 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.831 | 13.716 | 13.969 | 13.687 | 19.133 | 23.428 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 13.592 | 13.671 | 13.778 | 13.380 | 18.596 | 22.602 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.507 | 13.274 | 13.746 | 13.501 | 18.386 | 23.440 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.541 | 12.594 | 12.499 | 12.589 | 17.885 | 20.834 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 638.838 | 635.960 | 665.493 | 645.173 | 633.071 | 708.442 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 655.743 | 650.564 | 662.791 | 648.526 | 661.568 | 705.731 | 694.391 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 641.867 | 634.990 | 633.263 | 623.050 | 640.505 | 694.637 | 683.743 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 635.121 | 645.921 | 635.627 | 640.202 | 660.595 | 679.506 | 708.635 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 226.567 | 222.728 | 226.376 | 225.363 | 218.834 | 230.703 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 209.521 | 217.267 | 211.633 | 184.116 | 191.722 | 228.781 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 227.943 | 222.580 | 224.665 | 224.644 | 225.883 | 231.288 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 212.151 | 219.251 | 184.500 | 200.134 | 202.610 | 221.694 | — |
