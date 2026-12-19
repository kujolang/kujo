| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 7/36 | 30/36 | 6/36 | 30/36 |
| Synthetic cold | 0/36 | 16/36 | 0/36 | 11/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 23/36 | 34/36 | 24/36 | 35/36 |
| Production cold | 6/36 | 16/36 | 4/36 | 16/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 1/8 | 5/8 | 1/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 2.514 | 1.528 | 2.681 | 1.563 | 1.498 | 4.905 | — |
| Synthetic warm | kujo-source | all | 1 | 2.066 | 1.178 | 2.188 | 1.211 | 1.247 | 2.763 | 1.422 |
| Synthetic warm | kujo-source | extension | 1 | 2.109 | 1.183 | 2.225 | 1.215 | 1.247 | 3.106 | 1.493 |
| Synthetic warm | kujo-source | regex | 1 | 2.080 | 1.127 | 2.224 | 1.176 | 1.259 | 2.839 | — |
| Synthetic warm | kujo-source | metadata | 1 | 2.369 | 1.423 | 2.446 | 1.391 | 1.489 | 3.633 | 1.659 |
| Synthetic warm | kujo-source | sorted | 1 | 3.763 | 2.850 | 4.012 | 2.878 | 2.931 | 4.389 | 2.987 |
| Synthetic warm | kujo-source | traversal-only | 1 | 2.092 | 1.123 | 2.272 | 1.172 | 1.316 | 2.576 | 1.426 |
| Synthetic warm | kujo-source | first | 1 | 1.868 | 0.960 | 2.026 | 0.993 | 1.022 | 2.177 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.701 | 0.881 | 1.879 | 0.910 | 0.938 | 1.609 | — |
| Synthetic warm | kujo-source | default | 8 | 3.210 | 2.138 | 3.271 | 2.126 | 1.957 | 6.446 | — |
| Synthetic warm | kujo-source | all | 8 | 2.783 | 1.819 | 2.875 | 1.801 | 1.788 | 4.423 | — |
| Synthetic warm | kujo-source | extension | 8 | 2.798 | 1.858 | 3.007 | 1.812 | 1.674 | 4.635 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.738 | 1.694 | 2.878 | 1.761 | 1.776 | 4.422 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.902 | 1.881 | 3.051 | 1.917 | 1.862 | 4.972 | — |
| Synthetic warm | kujo-source | sorted | 8 | 4.445 | 3.491 | 4.529 | 3.470 | 3.426 | 6.104 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 2.688 | 1.658 | 2.920 | 1.717 | 1.762 | 4.422 | — |
| Synthetic warm | kujo-source | first | 8 | 1.885 | 0.972 | 2.045 | 1.028 | 1.038 | 3.434 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.662 | 0.876 | 1.881 | 0.933 | 0.943 | 1.588 | — |
| Synthetic warm | generated-30000 | default | 1 | 6.076 | 5.026 | 6.149 | 5.038 | 5.351 | 10.621 | — |
| Synthetic warm | generated-30000 | all | 1 | 18.037 | 17.169 | 18.213 | 17.093 | 18.486 | 29.764 | 24.196 |
| Synthetic warm | generated-30000 | extension | 1 | 17.404 | 16.467 | 17.537 | 16.441 | 17.148 | 28.920 | 30.634 |
| Synthetic warm | generated-30000 | regex | 1 | 17.610 | 16.498 | 17.694 | 16.479 | 18.902 | 30.288 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 58.061 | 56.747 | 58.008 | 56.412 | 63.350 | 146.650 | 66.831 |
| Synthetic warm | generated-30000 | sorted | 1 | 27.436 | 26.454 | 27.742 | 26.431 | 28.117 | 39.697 | 32.162 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 16.929 | 15.847 | 17.161 | 15.868 | 17.771 | 25.432 | 27.746 |
| Synthetic warm | generated-30000 | first | 1 | 1.875 | 0.978 | 2.059 | 1.021 | 1.035 | 2.343 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.727 | 0.894 | 1.913 | 0.962 | 0.974 | 1.616 | — |
| Synthetic warm | generated-30000 | default | 8 | 4.381 | 3.275 | 4.433 | 3.328 | 3.689 | 9.146 | — |
| Synthetic warm | generated-30000 | all | 8 | 9.160 | 7.890 | 9.318 | 8.286 | 8.914 | 18.661 | — |
| Synthetic warm | generated-30000 | extension | 8 | 8.659 | 7.705 | 8.750 | 7.582 | 8.201 | 16.214 | — |
| Synthetic warm | generated-30000 | regex | 8 | 8.706 | 7.869 | 9.107 | 8.152 | 8.837 | 16.847 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 21.049 | 20.218 | 21.763 | 20.040 | 23.057 | 47.649 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 19.404 | 18.063 | 20.117 | 17.876 | 19.023 | 27.476 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 8.108 | 7.530 | 8.260 | 7.425 | 7.993 | 13.296 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.952 | 0.965 | 2.097 | 0.995 | 1.029 | 3.432 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.746 | 0.880 | 1.940 | 0.944 | 0.951 | 1.636 | — |
| Synthetic cold | kujo-source | default | 1 | 37.932 | 20.274 | 38.208 | 20.760 | 19.146 | 32.643 | — |
| Synthetic cold | kujo-source | all | 1 | 30.362 | 14.973 | 30.979 | 15.651 | 14.363 | 26.870 | 14.439 |
| Synthetic cold | kujo-source | extension | 1 | 30.277 | 15.172 | 30.389 | 15.568 | 16.534 | 27.583 | 14.967 |
| Synthetic cold | kujo-source | regex | 1 | 32.688 | 17.186 | 31.016 | 16.754 | 15.427 | 27.891 | — |
| Synthetic cold | kujo-source | metadata | 1 | 32.321 | 17.042 | 30.795 | 16.060 | 14.969 | 28.650 | 15.660 |
| Synthetic cold | kujo-source | sorted | 1 | 37.637 | 23.306 | 41.922 | 23.658 | 23.002 | 33.263 | 22.013 |
| Synthetic cold | kujo-source | traversal-only | 1 | 29.848 | 15.305 | 34.963 | 15.529 | 14.008 | 25.332 | 14.986 |
| Synthetic cold | kujo-source | first | 1 | 25.594 | 12.597 | 26.868 | 12.410 | 11.816 | 21.790 | — |
| Synthetic cold | kujo-source | startup | 1 | 15.442 | 7.921 | 19.039 | 9.245 | 10.255 | 19.116 | — |
| Synthetic cold | kujo-source | default | 8 | 36.703 | 18.884 | 36.736 | 19.285 | 20.354 | 34.787 | — |
| Synthetic cold | kujo-source | all | 8 | 30.149 | 13.631 | 28.752 | 14.375 | 13.764 | 24.600 | — |
| Synthetic cold | kujo-source | extension | 8 | 29.348 | 14.156 | 29.582 | 13.987 | 13.027 | 27.344 | — |
| Synthetic cold | kujo-source | regex | 8 | 32.427 | 15.502 | 31.053 | 15.399 | 13.479 | 26.448 | — |
| Synthetic cold | kujo-source | metadata | 8 | 29.000 | 14.303 | 29.761 | 15.358 | 13.731 | 26.561 | — |
| Synthetic cold | kujo-source | sorted | 8 | 37.833 | 21.680 | 37.916 | 22.386 | 22.321 | 31.373 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 28.890 | 13.999 | 30.967 | 15.205 | 14.306 | 25.544 | — |
| Synthetic cold | kujo-source | first | 8 | 27.269 | 12.882 | 28.604 | 12.729 | 12.134 | 24.268 | — |
| Synthetic cold | kujo-source | startup | 8 | 16.368 | 8.070 | 18.854 | 9.318 | 10.413 | 18.146 | — |
| Synthetic cold | generated-30000 | default | 1 | 82.865 | 67.427 | 85.078 | 67.849 | 68.620 | 86.168 | — |
| Synthetic cold | generated-30000 | all | 1 | 144.005 | 131.918 | 148.588 | 130.698 | 133.253 | 157.880 | 144.858 |
| Synthetic cold | generated-30000 | extension | 1 | 144.905 | 128.226 | 139.940 | 127.179 | 128.534 | 156.324 | 149.596 |
| Synthetic cold | generated-30000 | regex | 1 | 143.466 | 126.124 | 144.896 | 127.914 | 137.945 | 154.378 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 354.174 | 331.701 | 350.339 | 342.433 | 340.788 | 433.786 | 346.187 |
| Synthetic cold | generated-30000 | sorted | 1 | 159.419 | 149.475 | 161.289 | 146.720 | 143.607 | 176.126 | 147.520 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 148.420 | 127.289 | 141.475 | 132.773 | 126.252 | 149.814 | 151.411 |
| Synthetic cold | generated-30000 | first | 1 | 26.473 | 12.588 | 27.910 | 13.121 | 12.381 | 23.521 | — |
| Synthetic cold | generated-30000 | startup | 1 | 16.010 | 7.888 | 18.433 | 9.642 | 10.397 | 17.999 | — |
| Synthetic cold | generated-30000 | default | 8 | 48.963 | 31.517 | 50.193 | 32.696 | 28.762 | 47.623 | — |
| Synthetic cold | generated-30000 | all | 8 | 58.711 | 35.748 | 51.464 | 34.609 | 33.722 | 52.972 | — |
| Synthetic cold | generated-30000 | extension | 8 | 51.649 | 34.062 | 51.023 | 36.749 | 33.628 | 53.344 | — |
| Synthetic cold | generated-30000 | regex | 8 | 58.412 | 38.028 | 53.166 | 36.637 | 35.577 | 55.546 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 117.104 | 100.084 | 115.611 | 99.119 | 102.462 | 139.570 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 66.594 | 49.451 | 65.650 | 50.136 | 48.516 | 64.777 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 54.963 | 33.504 | 50.049 | 34.217 | 33.922 | 48.736 | — |
| Synthetic cold | generated-30000 | first | 8 | 26.182 | 12.271 | 27.035 | 12.643 | 11.423 | 22.950 | — |
| Synthetic cold | generated-30000 | startup | 8 | 15.697 | 8.186 | 18.114 | 9.558 | 9.950 | 18.137 | — |
| Million entries warm | generated-1000000 | default | 1 | 112.012 | 111.551 | 112.301 | 111.193 | 123.952 | 211.044 | — |
| Million entries warm | generated-1000000 | all | 1 | 522.061 | 524.560 | 520.134 | 523.121 | 571.244 | 869.705 | 735.082 |
| Million entries warm | generated-1000000 | extension | 1 | 497.539 | 498.138 | 499.764 | 500.135 | 523.813 | 903.395 | 962.300 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 479.602 | 478.795 | 481.739 | 480.419 | 540.798 | 725.381 | 849.111 |
| Million entries warm | generated-1000000 | default | 8 | 43.654 | 42.654 | 46.134 | 42.902 | 49.395 | 99.359 | — |
| Million entries warm | generated-1000000 | all | 8 | 194.676 | 193.754 | 195.035 | 192.989 | 218.514 | 336.446 | — |
| Million entries warm | generated-1000000 | extension | 8 | 182.730 | 181.832 | 183.486 | 181.983 | 198.218 | 314.612 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 175.840 | 175.510 | 176.324 | 174.669 | 200.565 | 273.286 | — |
| Production warm | linux-6.12 | default | 1 | 78.748 | 78.418 | 79.350 | 77.741 | 82.263 | 136.424 | — |
| Production warm | linux-6.12 | all | 1 | 73.586 | 72.664 | 74.187 | 72.761 | 77.579 | 124.550 | 120.840 |
| Production warm | linux-6.12 | extension | 1 | 70.431 | 69.231 | 70.776 | 69.446 | 72.102 | 105.054 | 140.326 |
| Production warm | linux-6.12 | regex | 1 | 70.294 | 68.942 | 70.572 | 69.017 | 77.360 | 107.362 | — |
| Production warm | linux-6.12 | metadata | 1 | 201.646 | 197.942 | 200.293 | 196.901 | 217.351 | 447.262 | 258.862 |
| Production warm | linux-6.12 | sorted | 1 | 96.126 | 95.652 | 97.067 | 95.960 | 100.347 | 186.788 | 140.606 |
| Production warm | linux-6.12 | traversal-only | 1 | 69.943 | 68.935 | 70.539 | 68.929 | 75.107 | 103.242 | 132.699 |
| Production warm | linux-6.12 | first | 1 | 2.112 | 1.077 | 2.306 | 1.070 | 1.156 | 2.557 | — |
| Production warm | linux-6.12 | startup | 1 | 1.962 | 0.908 | 2.140 | 1.027 | 0.983 | 1.683 | — |
| Production warm | linux-6.12 | default | 8 | 30.780 | 29.632 | 30.849 | 29.665 | 32.977 | 55.330 | — |
| Production warm | linux-6.12 | all | 8 | 28.971 | 27.911 | 29.092 | 27.781 | 30.957 | 49.342 | — |
| Production warm | linux-6.12 | extension | 8 | 26.882 | 26.112 | 27.313 | 26.095 | 28.731 | 44.601 | — |
| Production warm | linux-6.12 | regex | 8 | 26.953 | 25.916 | 27.202 | 25.823 | 29.856 | 44.906 | — |
| Production warm | linux-6.12 | metadata | 8 | 70.691 | 68.867 | 69.900 | 68.524 | 78.016 | 152.137 | — |
| Production warm | linux-6.12 | sorted | 8 | 57.873 | 56.636 | 58.663 | 55.154 | 60.343 | 72.476 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 26.805 | 25.750 | 27.058 | 25.766 | 29.923 | 41.598 | — |
| Production warm | linux-6.12 | first | 8 | 1.887 | 0.966 | 2.047 | 0.988 | 1.054 | 2.912 | — |
| Production warm | linux-6.12 | startup | 8 | 1.694 | 0.896 | 1.844 | 0.931 | 0.952 | 1.572 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 60.199 | 59.265 | 60.508 | 58.568 | 59.239 | 93.574 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 46.271 | 45.390 | 46.563 | 45.315 | 46.049 | 72.700 | 82.418 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 44.586 | 43.687 | 43.907 | 43.092 | 43.466 | 61.569 | 88.745 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 44.820 | 43.727 | 44.981 | 43.874 | 45.649 | 63.155 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 82.984 | 81.849 | 81.278 | 79.677 | 85.966 | 180.076 | 118.132 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 56.147 | 55.015 | 56.133 | 54.907 | 56.028 | 78.419 | 90.234 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 44.564 | 43.548 | 44.822 | 43.554 | 44.979 | 61.035 | 87.086 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.816 | 0.953 | 1.966 | 0.976 | 1.018 | 2.233 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.649 | 0.884 | 1.827 | 0.932 | 0.960 | 1.594 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 25.685 | 24.535 | 25.730 | 24.567 | 25.761 | 40.199 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 18.790 | 17.904 | 19.009 | 17.877 | 20.188 | 29.754 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 17.590 | 16.550 | 17.947 | 16.661 | 18.212 | 27.352 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 17.565 | 16.747 | 17.756 | 16.666 | 18.604 | 27.874 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 31.688 | 30.758 | 31.788 | 30.364 | 33.843 | 62.692 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 30.025 | 28.855 | 29.587 | 27.975 | 29.942 | 37.958 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 18.212 | 16.926 | 18.423 | 17.016 | 19.081 | 27.019 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.866 | 0.993 | 2.103 | 1.006 | 1.033 | 3.033 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.693 | 0.894 | 1.908 | 0.939 | 0.954 | 1.603 | — |
| Production cold | linux-6.12 | default | 1 | 1041.651 | 1048.033 | 1056.277 | 1085.542 | 1044.638 | 1244.412 | — |
| Production cold | linux-6.12 | all | 1 | 1057.386 | 1062.615 | 1083.445 | 1062.469 | 1069.572 | 1214.674 | 1148.663 |
| Production cold | linux-6.12 | extension | 1 | 1073.684 | 1057.358 | 1096.447 | 1045.658 | 1073.499 | 1147.623 | 1160.888 |
| Production cold | linux-6.12 | regex | 1 | 1046.824 | 1054.798 | 1066.883 | 1046.853 | 1046.699 | 1131.017 | — |
| Production cold | linux-6.12 | metadata | 1 | 1612.670 | 1622.214 | 1574.322 | 1595.101 | 1612.917 | 2046.381 | 1661.685 |
| Production cold | linux-6.12 | sorted | 1 | 1075.192 | 1063.568 | 1150.695 | 1120.570 | 1101.558 | 1245.200 | 1159.779 |
| Production cold | linux-6.12 | traversal-only | 1 | 1070.074 | 1022.407 | 1043.906 | 1033.361 | 1068.826 | 1102.723 | 1123.058 |
| Production cold | linux-6.12 | first | 1 | 26.339 | 12.506 | 27.949 | 12.679 | 11.838 | 22.748 | — |
| Production cold | linux-6.12 | startup | 1 | 15.681 | 8.024 | 18.382 | 9.271 | 9.907 | 18.425 | — |
| Production cold | linux-6.12 | default | 8 | 325.189 | 309.974 | 345.577 | 330.922 | 316.461 | 357.703 | — |
| Production cold | linux-6.12 | all | 8 | 345.232 | 310.115 | 342.857 | 309.816 | 316.788 | 341.208 | — |
| Production cold | linux-6.12 | extension | 8 | 347.263 | 313.064 | 341.916 | 309.029 | 312.476 | 343.119 | — |
| Production cold | linux-6.12 | regex | 8 | 346.713 | 322.203 | 344.792 | 316.787 | 309.975 | 342.005 | — |
| Production cold | linux-6.12 | metadata | 8 | 365.042 | 348.400 | 363.643 | 346.466 | 354.287 | 433.025 | — |
| Production cold | linux-6.12 | sorted | 8 | 366.834 | 359.408 | 367.999 | 359.706 | 352.650 | 363.264 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 344.707 | 325.816 | 348.320 | 329.520 | 319.604 | 332.724 | — |
| Production cold | linux-6.12 | first | 8 | 31.800 | 14.909 | 29.215 | 13.337 | 12.415 | 25.907 | — |
| Production cold | linux-6.12 | startup | 8 | 16.868 | 8.191 | 19.232 | 9.887 | 11.449 | 20.033 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1040.012 | 988.380 | 997.139 | 1013.041 | 1002.653 | 1122.984 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 912.194 | 902.692 | 904.484 | 919.336 | 916.853 | 993.270 | 951.993 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 893.650 | 897.826 | 889.141 | 888.269 | 882.291 | 964.421 | 936.104 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 942.857 | 935.875 | 937.242 | 922.227 | 936.997 | 1001.315 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1136.231 | 1105.008 | 1112.932 | 1106.641 | 1088.860 | 1335.140 | 1157.295 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 971.741 | 982.954 | 980.252 | 954.623 | 973.090 | 1065.995 | 1028.058 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 981.816 | 982.092 | 973.049 | 977.226 | 941.964 | 984.480 | 1039.045 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 29.748 | 14.469 | 33.250 | 15.077 | 15.447 | 26.403 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 20.859 | 10.156 | 23.367 | 11.052 | 12.939 | 22.324 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 310.210 | 292.326 | 307.576 | 293.854 | 287.451 | 293.477 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 298.849 | 286.512 | 291.653 | 286.480 | 278.930 | 298.751 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 304.330 | 284.310 | 286.823 | 273.901 | 283.860 | 287.497 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 295.538 | 286.303 | 292.886 | 268.053 | 276.628 | 290.807 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 304.759 | 285.167 | 302.129 | 288.661 | 277.192 | 304.545 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 312.247 | 300.926 | 308.287 | 301.486 | 301.161 | 303.607 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 291.786 | 285.092 | 296.778 | 265.397 | 261.773 | 293.173 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 29.515 | 13.739 | 29.678 | 14.080 | 12.379 | 25.379 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 18.355 | 9.073 | 20.133 | 11.092 | 11.711 | 20.086 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 32.111 | 31.845 | 32.701 | 31.204 | 34.041 | 52.443 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 31.993 | 31.373 | 32.929 | 31.607 | 33.600 | 51.688 | 60.399 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 32.248 | 31.144 | 32.735 | 31.894 | 33.189 | 52.785 | 64.937 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 31.494 | 29.969 | 31.428 | 30.375 | 32.470 | 42.908 | 62.005 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 14.740 | 14.186 | 14.914 | 13.819 | 19.121 | 23.402 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 14.467 | 13.207 | 14.936 | 13.707 | 18.409 | 22.771 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 14.988 | 13.915 | 15.216 | 13.736 | 19.076 | 24.444 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 13.918 | 12.835 | 14.117 | 12.925 | 18.079 | 21.237 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 714.430 | 715.586 | 726.859 | 722.139 | 703.007 | 785.238 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 706.723 | 704.489 | 726.912 | 705.175 | 704.279 | 772.695 | 761.216 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 718.971 | 710.998 | 714.332 | 706.803 | 697.804 | 776.787 | 758.093 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 706.002 | 701.467 | 716.707 | 687.788 | 736.104 | 747.818 | 765.285 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 215.733 | 214.185 | 223.188 | 212.795 | 215.172 | 223.314 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 220.400 | 212.031 | 221.409 | 216.051 | 217.139 | 224.400 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 220.951 | 214.228 | 218.933 | 213.235 | 217.730 | 221.478 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 225.682 | 214.436 | 225.660 | 214.418 | 217.284 | 221.200 | — |
