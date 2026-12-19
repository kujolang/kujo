| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 34/36 | 35/36 | 35/36 | 35/36 |
| Synthetic cold | 32/36 | 36/36 | 32/36 | 34/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 36/36 | 36/36 | 35/36 | 36/36 |
| Production cold | 28/36 | 28/36 | 26/36 | 30/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 6/8 | 7/8 | 6/8 | 6/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 1.483 | 1.446 | 1.472 | 1.404 | 1.483 | 4.929 | — |
| Synthetic warm | kujo-source | all | 1 | 1.155 | 1.135 | 1.179 | 1.127 | 1.268 | 2.752 | 1.453 |
| Synthetic warm | kujo-source | extension | 1 | 1.163 | 1.143 | 1.174 | 1.117 | 1.251 | 3.051 | 1.486 |
| Synthetic warm | kujo-source | regex | 1 | 1.090 | 1.064 | 1.084 | 1.065 | 1.269 | 2.789 | — |
| Synthetic warm | kujo-source | metadata | 1 | 1.362 | 1.336 | 1.403 | 1.347 | 1.478 | 3.655 | 1.703 |
| Synthetic warm | kujo-source | sorted | 1 | 2.824 | 2.831 | 2.825 | 2.785 | 2.928 | 4.446 | 2.940 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.115 | 1.101 | 1.131 | 1.077 | 1.319 | 2.597 | 1.418 |
| Synthetic warm | kujo-source | first | 1 | 0.942 | 0.912 | 0.946 | 0.901 | 1.026 | 2.181 | — |
| Synthetic warm | kujo-source | startup | 1 | 0.902 | 0.875 | 0.909 | 0.876 | 0.958 | 1.600 | — |
| Synthetic warm | kujo-source | default | 8 | 1.459 | 1.438 | 1.466 | 1.431 | 2.029 | 6.432 | — |
| Synthetic warm | kujo-source | all | 8 | 1.183 | 1.146 | 1.199 | 1.159 | 1.675 | 4.556 | — |
| Synthetic warm | kujo-source | extension | 8 | 1.168 | 1.154 | 1.184 | 1.161 | 1.669 | 4.746 | — |
| Synthetic warm | kujo-source | regex | 8 | 1.109 | 1.077 | 1.127 | 1.105 | 1.644 | 4.366 | — |
| Synthetic warm | kujo-source | metadata | 8 | 1.993 | 1.969 | 1.961 | 1.929 | 1.903 | 6.011 | — |
| Synthetic warm | kujo-source | sorted | 8 | 2.869 | 2.797 | 2.891 | 2.884 | 3.610 | 6.136 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 1.131 | 1.094 | 1.139 | 1.112 | 1.811 | 4.225 | — |
| Synthetic warm | kujo-source | first | 8 | 0.957 | 0.920 | 0.957 | 0.915 | 1.027 | 2.860 | — |
| Synthetic warm | kujo-source | startup | 8 | 0.897 | 0.882 | 0.905 | 0.881 | 0.949 | 1.641 | — |
| Synthetic warm | generated-30000 | default | 1 | 5.041 | 4.970 | 5.073 | 4.946 | 5.295 | 10.642 | — |
| Synthetic warm | generated-30000 | all | 1 | 17.089 | 16.979 | 16.921 | 16.912 | 18.214 | 30.874 | 23.744 |
| Synthetic warm | generated-30000 | extension | 1 | 16.321 | 16.217 | 16.244 | 16.180 | 17.292 | 28.963 | 30.430 |
| Synthetic warm | generated-30000 | regex | 1 | 16.340 | 16.313 | 16.284 | 16.153 | 18.616 | 33.790 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 56.415 | 57.385 | 56.578 | 57.152 | 63.533 | 140.228 | 65.748 |
| Synthetic warm | generated-30000 | sorted | 1 | 26.026 | 26.054 | 25.860 | 25.700 | 27.254 | 37.714 | 31.231 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 15.667 | 15.757 | 15.702 | 15.691 | 17.594 | 25.411 | 27.290 |
| Synthetic warm | generated-30000 | first | 1 | 0.925 | 0.903 | 0.928 | 0.891 | 1.023 | 2.288 | — |
| Synthetic warm | generated-30000 | startup | 1 | 0.904 | 0.880 | 0.888 | 0.865 | 0.957 | 1.591 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.957 | 3.547 | 3.481 | 3.415 | 3.820 | 9.566 | — |
| Synthetic warm | generated-30000 | all | 8 | 7.926 | 7.889 | 7.826 | 7.825 | 8.895 | 17.130 | — |
| Synthetic warm | generated-30000 | extension | 8 | 7.360 | 7.339 | 7.472 | 7.359 | 8.180 | 15.273 | — |
| Synthetic warm | generated-30000 | regex | 8 | 7.409 | 7.426 | 7.342 | 7.331 | 8.765 | 16.170 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 20.538 | 20.659 | 20.884 | 20.577 | 23.772 | 47.688 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 18.142 | 17.541 | 18.192 | 18.387 | 19.649 | 25.677 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 6.961 | 6.851 | 6.992 | 6.912 | 7.970 | 14.353 | — |
| Synthetic warm | generated-30000 | first | 8 | 0.925 | 0.909 | 0.935 | 0.895 | 1.010 | 3.328 | — |
| Synthetic warm | generated-30000 | startup | 8 | 0.904 | 0.896 | 0.904 | 0.888 | 0.985 | 1.655 | — |
| Synthetic cold | kujo-source | default | 1 | 14.916 | 13.022 | 14.512 | 12.726 | 15.082 | 31.885 | — |
| Synthetic cold | kujo-source | all | 1 | 10.748 | 9.470 | 10.481 | 9.174 | 12.250 | 21.268 | 13.015 |
| Synthetic cold | kujo-source | extension | 1 | 12.260 | 9.443 | 10.762 | 9.619 | 12.037 | 22.284 | 12.507 |
| Synthetic cold | kujo-source | regex | 1 | 10.248 | 9.145 | 10.850 | 8.676 | 11.980 | 22.708 | — |
| Synthetic cold | kujo-source | metadata | 1 | 12.214 | 11.457 | 11.413 | 12.264 | 12.239 | 23.644 | 13.010 |
| Synthetic cold | kujo-source | sorted | 1 | 17.580 | 17.561 | 18.284 | 17.668 | 21.712 | 26.500 | 18.640 |
| Synthetic cold | kujo-source | traversal-only | 1 | 11.202 | 10.013 | 10.975 | 10.413 | 12.128 | 20.721 | 12.248 |
| Synthetic cold | kujo-source | first | 1 | 7.536 | 6.553 | 7.750 | 6.465 | 9.624 | 17.618 | — |
| Synthetic cold | kujo-source | startup | 1 | 5.750 | 5.293 | 6.313 | 5.391 | 8.143 | 13.778 | — |
| Synthetic cold | kujo-source | default | 8 | 12.917 | 11.627 | 13.424 | 11.239 | 13.834 | 26.636 | — |
| Synthetic cold | kujo-source | all | 8 | 9.416 | 7.972 | 9.820 | 8.050 | 11.095 | 20.410 | — |
| Synthetic cold | kujo-source | extension | 8 | 10.188 | 8.166 | 9.960 | 8.697 | 10.646 | 23.113 | — |
| Synthetic cold | kujo-source | regex | 8 | 11.443 | 8.090 | 9.790 | 7.796 | 11.106 | 23.178 | — |
| Synthetic cold | kujo-source | metadata | 8 | 10.570 | 9.541 | 10.437 | 8.896 | 11.110 | 22.432 | — |
| Synthetic cold | kujo-source | sorted | 8 | 18.396 | 17.731 | 18.713 | 17.782 | 24.475 | 28.941 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 10.761 | 8.793 | 10.510 | 9.027 | 11.052 | 20.835 | — |
| Synthetic cold | kujo-source | first | 8 | 8.136 | 6.558 | 8.596 | 6.093 | 9.588 | 18.869 | — |
| Synthetic cold | kujo-source | startup | 8 | 6.483 | 5.880 | 5.730 | 5.862 | 8.429 | 14.071 | — |
| Synthetic cold | generated-30000 | default | 1 | 55.860 | 54.554 | 61.173 | 57.836 | 60.559 | 76.258 | — |
| Synthetic cold | generated-30000 | all | 1 | 125.081 | 120.211 | 122.382 | 118.700 | 135.642 | 142.844 | 131.009 |
| Synthetic cold | generated-30000 | extension | 1 | 123.681 | 118.827 | 118.491 | 119.055 | 124.044 | 148.103 | 142.584 |
| Synthetic cold | generated-30000 | regex | 1 | 119.935 | 118.265 | 116.563 | 115.316 | 122.127 | 143.181 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 330.103 | 325.260 | 329.233 | 326.782 | 330.994 | 446.069 | 340.088 |
| Synthetic cold | generated-30000 | sorted | 1 | 137.608 | 134.441 | 141.839 | 130.824 | 139.961 | 164.556 | 144.088 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 124.257 | 122.203 | 123.904 | 115.955 | 133.472 | 139.334 | 133.081 |
| Synthetic cold | generated-30000 | first | 1 | 7.868 | 6.160 | 7.906 | 6.200 | 9.540 | 18.799 | — |
| Synthetic cold | generated-30000 | startup | 1 | 5.677 | 5.204 | 5.805 | 5.224 | 8.106 | 14.314 | — |
| Synthetic cold | generated-30000 | default | 8 | 24.995 | 24.356 | 25.722 | 23.624 | 25.669 | 40.444 | — |
| Synthetic cold | generated-30000 | all | 8 | 31.432 | 29.326 | 29.014 | 28.787 | 30.625 | 48.444 | — |
| Synthetic cold | generated-30000 | extension | 8 | 29.796 | 29.087 | 30.541 | 28.186 | 30.835 | 45.881 | — |
| Synthetic cold | generated-30000 | regex | 8 | 30.296 | 28.441 | 28.817 | 27.369 | 31.640 | 48.815 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 94.800 | 93.256 | 95.133 | 100.369 | 98.692 | 134.317 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 43.361 | 42.271 | 43.577 | 43.673 | 44.280 | 59.799 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 30.667 | 28.112 | 30.340 | 28.004 | 29.950 | 44.764 | — |
| Synthetic cold | generated-30000 | first | 8 | 7.444 | 6.006 | 7.783 | 6.417 | 9.484 | 20.490 | — |
| Synthetic cold | generated-30000 | startup | 8 | 5.679 | 5.322 | 6.045 | 5.271 | 8.163 | 13.984 | — |
| Million entries warm | generated-1000000 | default | 1 | 110.570 | 110.814 | 110.594 | 110.486 | 122.154 | 222.129 | — |
| Million entries warm | generated-1000000 | all | 1 | 516.206 | 518.286 | 516.650 | 520.299 | 561.540 | 914.814 | 724.884 |
| Million entries warm | generated-1000000 | extension | 1 | 494.050 | 494.238 | 495.425 | 493.403 | 522.357 | 876.318 | 946.657 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 479.622 | 478.061 | 479.174 | 479.014 | 535.482 | 726.966 | 846.687 |
| Million entries warm | generated-1000000 | default | 8 | 42.866 | 42.899 | 42.955 | 42.638 | 49.348 | 100.087 | — |
| Million entries warm | generated-1000000 | all | 8 | 192.070 | 191.870 | 192.274 | 193.161 | 218.795 | 337.089 | — |
| Million entries warm | generated-1000000 | extension | 8 | 180.285 | 181.305 | 183.008 | 181.049 | 198.073 | 312.308 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 174.290 | 175.095 | 174.320 | 175.617 | 200.327 | 274.043 | — |
| Production warm | linux-6.12 | default | 1 | 79.235 | 79.053 | 79.024 | 78.818 | 82.737 | 140.609 | — |
| Production warm | linux-6.12 | all | 1 | 81.832 | 75.712 | 92.116 | 77.637 | 88.502 | 151.218 | 141.025 |
| Production warm | linux-6.12 | extension | 1 | 71.055 | 70.996 | 71.346 | 70.807 | 73.474 | 106.787 | 141.772 |
| Production warm | linux-6.12 | regex | 1 | 71.099 | 71.362 | 70.654 | 70.583 | 78.156 | 109.863 | — |
| Production warm | linux-6.12 | metadata | 1 | 200.670 | 200.397 | 199.790 | 200.444 | 216.979 | 449.378 | 260.218 |
| Production warm | linux-6.12 | sorted | 1 | 95.914 | 96.098 | 96.010 | 95.661 | 100.337 | 178.476 | 140.874 |
| Production warm | linux-6.12 | traversal-only | 1 | 70.175 | 70.414 | 70.829 | 70.569 | 76.671 | 104.986 | 134.336 |
| Production warm | linux-6.12 | first | 1 | 0.941 | 0.903 | 0.968 | 0.898 | 1.013 | 2.293 | — |
| Production warm | linux-6.12 | startup | 1 | 0.889 | 0.864 | 0.890 | 0.883 | 0.948 | 1.620 | — |
| Production warm | linux-6.12 | default | 8 | 29.863 | 29.975 | 29.818 | 29.586 | 33.812 | 55.855 | — |
| Production warm | linux-6.12 | all | 8 | 27.929 | 28.062 | 28.202 | 27.825 | 31.356 | 48.641 | — |
| Production warm | linux-6.12 | extension | 8 | 26.047 | 26.198 | 26.461 | 26.188 | 28.715 | 44.880 | — |
| Production warm | linux-6.12 | regex | 8 | 26.130 | 26.182 | 26.191 | 26.161 | 30.430 | 45.966 | — |
| Production warm | linux-6.12 | metadata | 8 | 69.015 | 69.537 | 69.408 | 69.327 | 78.561 | 151.977 | — |
| Production warm | linux-6.12 | sorted | 8 | 54.841 | 54.317 | 53.127 | 55.019 | 58.990 | 71.270 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 25.755 | 25.852 | 26.205 | 25.943 | 29.597 | 42.454 | — |
| Production warm | linux-6.12 | first | 8 | 0.962 | 0.922 | 0.966 | 0.926 | 1.032 | 3.541 | — |
| Production warm | linux-6.12 | startup | 8 | 0.896 | 0.873 | 0.912 | 0.877 | 0.946 | 1.624 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 55.056 | 55.257 | 55.728 | 54.809 | 60.309 | 94.761 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 46.197 | 46.349 | 46.261 | 46.392 | 47.324 | 75.763 | 83.864 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 44.805 | 44.626 | 44.792 | 44.595 | 44.805 | 62.924 | 91.817 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 44.902 | 45.006 | 45.087 | 44.927 | 46.850 | 64.169 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 83.362 | 84.589 | 84.409 | 85.347 | 88.853 | 181.439 | 125.521 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 55.968 | 55.909 | 55.713 | 55.545 | 56.454 | 113.350 | 91.330 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 44.620 | 44.776 | 45.514 | 44.454 | 45.994 | 62.012 | 88.514 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 0.959 | 0.918 | 0.939 | 0.908 | 1.024 | 2.267 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 0.876 | 0.868 | 0.887 | 0.868 | 0.943 | 1.611 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 22.387 | 22.351 | 22.515 | 22.084 | 26.023 | 40.578 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 17.999 | 18.057 | 17.774 | 17.657 | 20.016 | 29.938 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 16.720 | 16.779 | 16.762 | 16.564 | 18.283 | 27.138 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 16.599 | 16.829 | 16.720 | 16.707 | 19.085 | 28.397 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.030 | 30.938 | 30.891 | 30.730 | 35.026 | 63.420 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 28.577 | 28.090 | 28.102 | 28.276 | 30.165 | 38.897 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 16.555 | 16.595 | 16.640 | 16.667 | 18.586 | 26.573 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 0.946 | 0.920 | 0.954 | 0.940 | 1.019 | 3.477 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 0.912 | 0.873 | 0.913 | 0.876 | 0.956 | 1.646 | — |
| Production cold | linux-6.12 | default | 1 | 1053.817 | 1026.663 | 1021.111 | 1034.275 | 1055.207 | 1229.927 | — |
| Production cold | linux-6.12 | all | 1 | 1011.223 | 1017.219 | 1030.966 | 999.122 | 1033.049 | 1167.094 | 1102.075 |
| Production cold | linux-6.12 | extension | 1 | 997.561 | 989.063 | 1044.447 | 1011.328 | 1011.472 | 1073.132 | 1116.668 |
| Production cold | linux-6.12 | regex | 1 | 1009.526 | 1020.479 | 993.689 | 998.755 | 1014.575 | 1081.083 | — |
| Production cold | linux-6.12 | metadata | 1 | 1564.433 | 1561.392 | 1544.601 | 1545.916 | 1574.977 | 2020.025 | 1663.223 |
| Production cold | linux-6.12 | sorted | 1 | 1055.809 | 1056.098 | 1024.712 | 1034.207 | 1042.986 | 1188.843 | 1135.985 |
| Production cold | linux-6.12 | traversal-only | 1 | 1034.836 | 989.516 | 1000.923 | 1018.181 | 1021.764 | 1078.173 | 1080.608 |
| Production cold | linux-6.12 | first | 1 | 8.026 | 6.663 | 7.707 | 6.708 | 10.122 | 19.158 | — |
| Production cold | linux-6.12 | startup | 1 | 6.258 | 5.871 | 6.075 | 5.531 | 8.776 | 15.591 | — |
| Production cold | linux-6.12 | default | 8 | 315.415 | 318.755 | 314.270 | 310.989 | 321.731 | 354.503 | — |
| Production cold | linux-6.12 | all | 8 | 317.560 | 310.426 | 310.954 | 315.686 | 321.373 | 316.746 | — |
| Production cold | linux-6.12 | extension | 8 | 313.032 | 305.300 | 310.706 | 318.200 | 305.069 | 323.588 | — |
| Production cold | linux-6.12 | regex | 8 | 311.038 | 305.425 | 308.180 | 313.466 | 307.615 | 317.541 | — |
| Production cold | linux-6.12 | metadata | 8 | 347.129 | 343.481 | 342.048 | 337.787 | 356.514 | 424.879 | — |
| Production cold | linux-6.12 | sorted | 8 | 348.931 | 329.102 | 333.293 | 348.579 | 353.549 | 344.235 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 312.181 | 320.751 | 318.300 | 312.891 | 323.957 | 321.548 | — |
| Production cold | linux-6.12 | first | 8 | 7.913 | 6.778 | 7.626 | 6.431 | 9.815 | 18.593 | — |
| Production cold | linux-6.12 | startup | 8 | 5.913 | 5.782 | 5.955 | 5.614 | 8.625 | 15.092 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 888.529 | 884.290 | 884.784 | 892.587 | 908.811 | 980.823 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 899.025 | 884.873 | 884.501 | 890.103 | 868.973 | 948.395 | 965.643 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 898.924 | 875.881 | 862.095 | 864.442 | 874.302 | 947.760 | 942.833 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 875.381 | 854.472 | 867.959 | 855.248 | 889.457 | 905.048 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1031.535 | 1028.197 | 1050.429 | 1025.338 | 1045.870 | 1233.704 | 1119.632 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 880.825 | 878.609 | 889.349 | 890.925 | 893.811 | 972.850 | 936.512 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 856.650 | 870.720 | 874.528 | 854.616 | 860.684 | 894.628 | 917.286 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 8.299 | 6.519 | 7.868 | 6.865 | 9.658 | 17.939 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 6.121 | 5.731 | 6.071 | 5.648 | 8.668 | 14.513 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 271.490 | 270.600 | 273.127 | 283.769 | 280.720 | 300.231 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 277.301 | 262.001 | 263.110 | 260.181 | 261.409 | 269.234 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 263.071 | 262.804 | 272.971 | 261.675 | 272.783 | 294.954 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 265.424 | 264.944 | 262.169 | 263.661 | 257.791 | 272.387 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 281.529 | 252.016 | 281.582 | 270.229 | 283.193 | 295.640 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 272.431 | 271.128 | 272.633 | 269.309 | 276.017 | 305.974 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 259.885 | 259.767 | 268.419 | 278.128 | 267.882 | 291.277 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 8.334 | 6.733 | 7.877 | 6.711 | 9.663 | 19.020 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 6.518 | 5.654 | 6.047 | 6.020 | 8.834 | 14.525 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 30.828 | 30.680 | 30.687 | 30.614 | 33.256 | 51.453 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 29.958 | 30.206 | 29.843 | 29.780 | 32.002 | 50.571 | 58.583 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 30.117 | 30.233 | 30.304 | 30.290 | 32.207 | 52.314 | 63.859 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 29.580 | 29.918 | 29.651 | 29.597 | 31.878 | 42.608 | 61.190 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 13.077 | 13.522 | 13.654 | 13.234 | 18.702 | 23.100 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 12.817 | 12.633 | 12.958 | 13.042 | 17.939 | 22.541 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 13.129 | 13.136 | 13.092 | 13.027 | 17.999 | 23.778 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 12.643 | 12.817 | 12.439 | 12.301 | 17.800 | 19.992 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 689.736 | 679.602 | 688.220 | 681.846 | 688.580 | 781.770 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 692.845 | 677.180 | 745.360 | 719.105 | 711.815 | 784.277 | 749.877 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 671.240 | 672.010 | 676.050 | 677.317 | 697.906 | 751.260 | 728.411 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 663.008 | 675.194 | 677.497 | 669.459 | 688.027 | 708.637 | 736.099 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 222.431 | 195.832 | 221.606 | 220.016 | 222.544 | 219.749 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 207.915 | 221.873 | 209.334 | 210.739 | 223.962 | 227.072 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 220.983 | 201.767 | 222.658 | 219.556 | 227.516 | 224.655 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 224.619 | 221.025 | 220.636 | 222.954 | 214.239 | 229.856 | — |
