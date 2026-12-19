| Strict wins against Blood | kujo find | Kujo fd | Paired kujo find | Paired Kujo fd |
| --- | ---: | ---: | ---: | ---: |
| Synthetic warm | 8/36 | 34/36 | 8/36 | 36/36 |
| Synthetic cold | 2/36 | 22/36 | 3/36 | 21/36 |
| Million entries warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Production warm | 28/36 | 36/36 | 28/36 | 36/36 |
| Production cold | 15/36 | 23/36 | 15/36 | 23/36 |
| Wide frontier warm | 8/8 | 8/8 | 8/8 | 8/8 |
| Wide frontier cold | 2/8 | 4/8 | 3/8 | 5/8 |

| Matrix | Corpus | Workload | Workers | kujo find (ms) | Kujo fd (ms) | Paired kujo find (ms) | Paired Kujo fd (ms) | Blood bfd (ms) | Upstream fd (ms) | Platform find (ms) |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | 2.302 | 1.407 | 2.350 | 1.405 | 1.433 | 4.476 | — |
| Synthetic warm | kujo-source | all | 1 | 1.891 | 1.015 | 1.901 | 0.993 | 1.094 | 2.441 | 1.280 |
| Synthetic warm | kujo-source | extension | 1 | 1.892 | 1.039 | 1.929 | 1.035 | 1.149 | 2.764 | 1.368 |
| Synthetic warm | kujo-source | regex | 1 | 1.860 | 1.011 | 1.823 | 0.973 | 1.129 | 2.385 | — |
| Synthetic warm | kujo-source | metadata | 1 | 2.060 | 1.210 | 2.106 | 1.229 | 1.334 | 3.244 | 1.523 |
| Synthetic warm | kujo-source | sorted | 1 | 3.352 | 2.434 | 3.416 | 2.463 | 2.536 | 3.923 | 2.569 |
| Synthetic warm | kujo-source | traversal-only | 1 | 1.880 | 0.993 | 1.742 | 0.957 | 1.165 | 2.311 | 1.263 |
| Synthetic warm | kujo-source | first | 1 | 1.682 | 0.846 | 1.637 | 0.852 | 0.895 | 1.895 | — |
| Synthetic warm | kujo-source | startup | 1 | 1.502 | 0.751 | 1.476 | 0.778 | 0.811 | 1.403 | — |
| Synthetic warm | kujo-source | default | 8 | 2.730 | 1.771 | 2.790 | 1.722 | 1.764 | 5.420 | — |
| Synthetic warm | kujo-source | all | 8 | 2.407 | 1.517 | 2.416 | 1.426 | 1.558 | 4.843 | — |
| Synthetic warm | kujo-source | extension | 8 | 2.398 | 1.482 | 2.402 | 1.483 | 1.526 | 4.227 | — |
| Synthetic warm | kujo-source | regex | 8 | 2.408 | 1.458 | 2.424 | 1.472 | 1.488 | 4.027 | — |
| Synthetic warm | kujo-source | metadata | 8 | 2.468 | 1.570 | 2.438 | 1.553 | 1.664 | 5.349 | — |
| Synthetic warm | kujo-source | sorted | 8 | 3.796 | 2.952 | 3.789 | 2.903 | 2.944 | 5.509 | — |
| Synthetic warm | kujo-source | traversal-only | 8 | 2.303 | 1.429 | 2.378 | 1.446 | 1.577 | 3.897 | — |
| Synthetic warm | kujo-source | first | 8 | 1.679 | 0.854 | 1.694 | 0.854 | 0.901 | 3.161 | — |
| Synthetic warm | kujo-source | startup | 8 | 1.558 | 0.760 | 1.504 | 0.757 | 0.800 | 1.432 | — |
| Synthetic warm | generated-30000 | default | 1 | 4.998 | 4.028 | 5.074 | 4.007 | 4.420 | 9.769 | — |
| Synthetic warm | generated-30000 | all | 1 | 14.933 | 13.862 | 14.802 | 13.778 | 15.190 | 25.726 | 20.506 |
| Synthetic warm | generated-30000 | extension | 1 | 14.114 | 13.106 | 14.275 | 12.779 | 14.078 | 24.302 | 25.479 |
| Synthetic warm | generated-30000 | regex | 1 | 14.014 | 12.939 | 13.901 | 12.901 | 14.854 | 25.169 | — |
| Synthetic warm | generated-30000 | metadata | 1 | 58.024 | 57.003 | 57.915 | 56.714 | 61.680 | 127.753 | 68.007 |
| Synthetic warm | generated-30000 | sorted | 1 | 22.240 | 21.220 | 22.113 | 20.968 | 22.637 | 32.889 | 26.539 |
| Synthetic warm | generated-30000 | traversal-only | 1 | 13.422 | 12.483 | 13.568 | 12.343 | 14.243 | 21.415 | 22.379 |
| Synthetic warm | generated-30000 | first | 1 | 1.689 | 0.875 | 1.667 | 0.815 | 0.909 | 2.063 | — |
| Synthetic warm | generated-30000 | startup | 1 | 1.612 | 0.780 | 1.564 | 0.779 | 0.847 | 1.470 | — |
| Synthetic warm | generated-30000 | default | 8 | 3.606 | 2.948 | 3.673 | 2.715 | 3.088 | 7.360 | — |
| Synthetic warm | generated-30000 | all | 8 | 7.065 | 6.407 | 7.198 | 5.931 | 6.862 | 14.596 | — |
| Synthetic warm | generated-30000 | extension | 8 | 6.997 | 6.505 | 6.899 | 6.195 | 6.580 | 12.825 | — |
| Synthetic warm | generated-30000 | regex | 8 | 6.611 | 5.862 | 6.811 | 5.720 | 6.855 | 13.707 | — |
| Synthetic warm | generated-30000 | metadata | 8 | 19.597 | 18.747 | 19.425 | 18.286 | 21.764 | 41.285 | — |
| Synthetic warm | generated-30000 | sorted | 8 | 15.439 | 15.231 | 15.299 | 14.725 | 16.047 | 21.773 | — |
| Synthetic warm | generated-30000 | traversal-only | 8 | 6.592 | 5.361 | 6.392 | 5.755 | 6.117 | 11.544 | — |
| Synthetic warm | generated-30000 | first | 8 | 1.667 | 0.849 | 1.601 | 0.848 | 0.865 | 4.240 | — |
| Synthetic warm | generated-30000 | startup | 8 | 1.583 | 0.769 | 1.558 | 0.755 | 0.861 | 1.473 | — |
| Synthetic cold | kujo-source | default | 1 | 32.140 | 14.041 | 28.343 | 15.316 | 15.082 | 56.061 | — |
| Synthetic cold | kujo-source | all | 1 | 23.623 | 12.978 | 24.190 | 11.687 | 12.153 | 22.213 | 13.266 |
| Synthetic cold | kujo-source | extension | 1 | 39.696 | 11.707 | 23.093 | 10.700 | 11.219 | 23.747 | 11.867 |
| Synthetic cold | kujo-source | regex | 1 | 35.441 | 15.742 | 32.410 | 14.049 | 14.545 | 29.132 | — |
| Synthetic cold | kujo-source | metadata | 1 | 25.915 | 12.150 | 24.862 | 13.800 | 19.099 | 43.153 | 12.965 |
| Synthetic cold | kujo-source | sorted | 1 | 74.807 | 22.791 | 119.009 | 20.821 | 20.574 | 28.307 | 16.906 |
| Synthetic cold | kujo-source | traversal-only | 1 | 30.981 | 11.811 | 28.173 | 18.454 | 11.986 | 26.097 | 71.426 |
| Synthetic cold | kujo-source | first | 1 | 34.556 | 20.065 | 53.008 | 9.122 | 9.298 | 17.162 | — |
| Synthetic cold | kujo-source | startup | 1 | 14.421 | 6.560 | 12.806 | 5.880 | 9.416 | 15.332 | — |
| Synthetic cold | kujo-source | default | 8 | 29.402 | 14.623 | 34.888 | 13.310 | 12.990 | 29.064 | — |
| Synthetic cold | kujo-source | all | 8 | 22.788 | 10.178 | 23.269 | 10.665 | 10.387 | 20.523 | — |
| Synthetic cold | kujo-source | extension | 8 | 48.077 | 10.783 | 65.675 | 34.452 | 11.141 | 25.559 | — |
| Synthetic cold | kujo-source | regex | 8 | 198.327 | 11.945 | 42.513 | 16.761 | 22.182 | 124.308 | — |
| Synthetic cold | kujo-source | metadata | 8 | 122.360 | 11.781 | 129.193 | 58.123 | 22.539 | 29.698 | — |
| Synthetic cold | kujo-source | sorted | 8 | 144.660 | 40.357 | 46.323 | 54.076 | 43.050 | 229.578 | — |
| Synthetic cold | kujo-source | traversal-only | 8 | 37.725 | 23.267 | 47.402 | 48.887 | 43.515 | 66.100 | — |
| Synthetic cold | kujo-source | first | 8 | 64.230 | 25.669 | 63.259 | 12.538 | 10.054 | 52.536 | — |
| Synthetic cold | kujo-source | startup | 8 | 14.285 | 6.065 | 13.618 | 6.135 | 8.750 | 14.750 | — |
| Synthetic cold | generated-30000 | default | 1 | 354.182 | 147.972 | 94.247 | 61.198 | 55.777 | 290.969 | — |
| Synthetic cold | generated-30000 | all | 1 | 145.199 | 128.205 | 381.397 | 417.500 | 167.649 | 199.803 | 276.370 |
| Synthetic cold | generated-30000 | extension | 1 | 301.232 | 217.901 | 184.845 | 123.344 | 175.442 | 227.929 | 249.867 |
| Synthetic cold | generated-30000 | regex | 1 | 255.961 | 114.660 | 126.886 | 135.926 | 189.167 | 142.806 | — |
| Synthetic cold | generated-30000 | metadata | 1 | 685.927 | 331.661 | 344.035 | 313.826 | 479.838 | 527.355 | 359.037 |
| Synthetic cold | generated-30000 | sorted | 1 | 301.684 | 164.893 | 157.755 | 207.149 | 157.173 | 190.406 | 203.112 |
| Synthetic cold | generated-30000 | traversal-only | 1 | 123.759 | 117.363 | 123.468 | 109.876 | 115.949 | 127.166 | 124.319 |
| Synthetic cold | generated-30000 | first | 1 | 21.915 | 8.705 | 33.767 | 8.619 | 9.772 | 18.109 | — |
| Synthetic cold | generated-30000 | startup | 1 | 13.693 | 6.673 | 16.531 | 5.664 | 8.084 | 13.814 | — |
| Synthetic cold | generated-30000 | default | 8 | 56.080 | 28.758 | 40.688 | 25.754 | 28.436 | 35.819 | — |
| Synthetic cold | generated-30000 | all | 8 | 47.983 | 51.218 | 41.529 | 27.595 | 30.710 | 48.660 | — |
| Synthetic cold | generated-30000 | extension | 8 | 43.923 | 27.960 | 43.633 | 27.759 | 31.244 | 66.660 | — |
| Synthetic cold | generated-30000 | regex | 8 | 92.467 | 29.829 | 54.685 | 30.866 | 33.428 | 51.547 | — |
| Synthetic cold | generated-30000 | metadata | 8 | 98.265 | 75.754 | 100.684 | 136.824 | 81.549 | 124.568 | — |
| Synthetic cold | generated-30000 | sorted | 8 | 76.087 | 49.330 | 77.860 | 68.737 | 45.368 | 80.219 | — |
| Synthetic cold | generated-30000 | traversal-only | 8 | 97.574 | 42.613 | 63.176 | 45.972 | 73.307 | 45.217 | — |
| Synthetic cold | generated-30000 | first | 8 | 20.714 | 9.003 | 20.520 | 8.353 | 9.379 | 18.621 | — |
| Synthetic cold | generated-30000 | startup | 8 | 13.876 | 6.590 | 12.447 | 5.524 | 8.017 | 16.627 | — |
| Million entries warm | generated-1000000 | default | 1 | 87.975 | 86.681 | 88.237 | 86.959 | 97.495 | 206.290 | — |
| Million entries warm | generated-1000000 | all | 1 | 539.495 | 573.957 | 578.834 | 576.921 | 624.467 | 908.395 | 772.934 |
| Million entries warm | generated-1000000 | extension | 1 | 410.165 | 388.541 | 389.069 | 390.313 | 415.260 | 698.183 | 798.240 |
| Million entries warm | generated-1000000 | traversal-only | 1 | 371.842 | 369.406 | 370.698 | 372.038 | 426.757 | 591.015 | 675.976 |
| Million entries warm | generated-1000000 | default | 8 | 33.562 | 32.506 | 33.502 | 32.395 | 38.087 | 83.617 | — |
| Million entries warm | generated-1000000 | all | 8 | 319.811 | 314.898 | 319.088 | 313.880 | 338.392 | 364.701 | — |
| Million entries warm | generated-1000000 | extension | 8 | 134.478 | 133.780 | 134.038 | 133.404 | 147.388 | 238.951 | — |
| Million entries warm | generated-1000000 | traversal-only | 8 | 128.049 | 127.227 | 128.794 | 127.666 | 149.676 | 211.944 | — |
| Production warm | linux-6.12 | default | 1 | 66.929 | 65.828 | 66.994 | 66.122 | 71.511 | 124.172 | — |
| Production warm | linux-6.12 | all | 1 | 62.336 | 61.287 | 62.208 | 61.243 | 68.271 | 112.415 | 113.007 |
| Production warm | linux-6.12 | extension | 1 | 59.912 | 58.818 | 60.127 | 59.360 | 63.524 | 93.458 | 128.319 |
| Production warm | linux-6.12 | regex | 1 | 60.114 | 58.950 | 59.939 | 59.160 | 67.899 | 96.472 | — |
| Production warm | linux-6.12 | metadata | 1 | 199.896 | 197.599 | 190.403 | 189.369 | 209.088 | 430.195 | 257.783 |
| Production warm | linux-6.12 | sorted | 1 | 81.282 | 79.794 | 81.174 | 79.987 | 86.828 | 149.962 | 129.168 |
| Production warm | linux-6.12 | traversal-only | 1 | 59.734 | 58.783 | 59.758 | 58.916 | 66.644 | 92.792 | 122.336 |
| Production warm | linux-6.12 | first | 1 | 1.714 | 0.892 | 1.836 | 0.903 | 0.969 | 2.168 | — |
| Production warm | linux-6.12 | startup | 1 | 1.568 | 0.777 | 1.614 | 0.810 | 0.875 | 1.485 | — |
| Production warm | linux-6.12 | default | 8 | 25.241 | 24.351 | 24.967 | 24.082 | 27.572 | 46.162 | — |
| Production warm | linux-6.12 | all | 8 | 23.373 | 22.310 | 23.505 | 22.398 | 26.184 | 40.787 | — |
| Production warm | linux-6.12 | extension | 8 | 22.002 | 20.961 | 22.024 | 21.045 | 24.090 | 36.400 | — |
| Production warm | linux-6.12 | regex | 8 | 21.930 | 20.989 | 22.110 | 21.085 | 25.145 | 38.024 | — |
| Production warm | linux-6.12 | metadata | 8 | 61.248 | 60.337 | 61.174 | 60.427 | 71.303 | 136.012 | — |
| Production warm | linux-6.12 | sorted | 8 | 46.122 | 44.024 | 47.028 | 46.048 | 50.515 | 60.367 | — |
| Production warm | linux-6.12 | traversal-only | 8 | 21.867 | 20.905 | 21.854 | 20.851 | 24.620 | 34.705 | — |
| Production warm | linux-6.12 | first | 8 | 1.744 | 0.886 | 1.796 | 0.883 | 0.991 | 2.720 | — |
| Production warm | linux-6.12 | startup | 8 | 1.574 | 0.775 | 1.626 | 0.791 | 0.890 | 1.491 | — |
| Production warm | kubernetes-v1.32.0 | default | 1 | 53.292 | 51.673 | 53.193 | 51.877 | 53.590 | 87.018 | — |
| Production warm | kubernetes-v1.32.0 | all | 1 | 41.311 | 40.512 | 41.357 | 40.488 | 43.567 | 73.091 | 82.805 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | 40.650 | 39.729 | 40.692 | 39.818 | 42.125 | 58.707 | 89.921 |
| Production warm | kubernetes-v1.32.0 | regex | 1 | 40.674 | 39.704 | 40.678 | 39.801 | 43.591 | 59.739 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 1 | 82.170 | 80.973 | 82.295 | 81.205 | 88.097 | 168.284 | 128.171 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | 49.886 | 48.718 | 49.688 | 48.735 | 51.951 | 74.960 | 89.548 |
| Production warm | kubernetes-v1.32.0 | traversal-only | 1 | 40.438 | 39.473 | 40.454 | 39.484 | 42.931 | 57.846 | 86.795 |
| Production warm | kubernetes-v1.32.0 | first | 1 | 1.865 | 0.942 | 1.875 | 0.962 | 0.998 | 2.203 | — |
| Production warm | kubernetes-v1.32.0 | startup | 1 | 1.692 | 0.809 | 1.635 | 0.836 | 0.901 | 1.548 | — |
| Production warm | kubernetes-v1.32.0 | default | 8 | 21.427 | 19.847 | 21.245 | 20.007 | 21.599 | 34.784 | — |
| Production warm | kubernetes-v1.32.0 | all | 8 | 16.307 | 15.491 | 16.016 | 15.288 | 17.273 | 26.039 | — |
| Production warm | kubernetes-v1.32.0 | extension | 8 | 15.377 | 14.383 | 15.254 | 14.268 | 15.943 | 23.359 | — |
| Production warm | kubernetes-v1.32.0 | regex | 8 | 15.476 | 14.394 | 15.551 | 14.388 | 16.776 | 24.798 | — |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | 29.300 | 27.908 | 28.091 | 27.399 | 31.690 | 56.160 | — |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | 26.248 | 24.627 | 25.836 | 25.112 | 27.810 | 34.722 | — |
| Production warm | kubernetes-v1.32.0 | traversal-only | 8 | 15.229 | 14.486 | 15.420 | 14.320 | 16.280 | 23.919 | — |
| Production warm | kubernetes-v1.32.0 | first | 8 | 1.860 | 0.953 | 1.849 | 0.969 | 1.038 | 3.453 | — |
| Production warm | kubernetes-v1.32.0 | startup | 8 | 1.638 | 0.820 | 1.720 | 0.822 | 0.928 | 1.603 | — |
| Production cold | linux-6.12 | default | 1 | 1266.956 | 1359.154 | 1183.558 | 1517.484 | 1138.370 | 1572.737 | — |
| Production cold | linux-6.12 | all | 1 | 1481.392 | 1035.494 | 1310.123 | 1361.317 | 1157.418 | 1227.529 | 1196.414 |
| Production cold | linux-6.12 | extension | 1 | 1514.330 | 1320.522 | 1511.773 | 1552.953 | 1168.826 | 1966.403 | 1693.537 |
| Production cold | linux-6.12 | regex | 1 | 1388.127 | 1261.777 | 1530.619 | 1701.204 | 1292.658 | 1332.783 | — |
| Production cold | linux-6.12 | metadata | 1 | 2746.090 | 2004.958 | 2541.101 | 2721.214 | 2957.854 | 3104.295 | 2663.016 |
| Production cold | linux-6.12 | sorted | 1 | 1528.878 | 2153.511 | 1770.318 | 1626.565 | 1918.094 | 1812.756 | 1888.120 |
| Production cold | linux-6.12 | traversal-only | 1 | 2101.271 | 1801.827 | 1600.075 | 1454.381 | 1901.603 | 2038.291 | 2333.620 |
| Production cold | linux-6.12 | first | 1 | 22.111 | 10.015 | 21.281 | 9.764 | 9.183 | 19.820 | — |
| Production cold | linux-6.12 | startup | 1 | 13.750 | 7.003 | 13.993 | 6.379 | 8.971 | 24.609 | — |
| Production cold | linux-6.12 | default | 8 | 505.833 | 285.455 | 249.263 | 222.541 | 331.021 | 293.001 | — |
| Production cold | linux-6.12 | all | 8 | 269.151 | 237.315 | 170.352 | 401.732 | 319.575 | 346.606 | — |
| Production cold | linux-6.12 | extension | 8 | 441.084 | 385.942 | 269.451 | 198.160 | 287.802 | 234.793 | — |
| Production cold | linux-6.12 | regex | 8 | 244.683 | 218.165 | 249.652 | 275.128 | 244.561 | 257.500 | — |
| Production cold | linux-6.12 | metadata | 8 | 355.338 | 540.635 | 619.545 | 451.574 | 469.068 | 483.244 | — |
| Production cold | linux-6.12 | sorted | 8 | 291.642 | 247.221 | 340.864 | 217.270 | 337.002 | 386.641 | — |
| Production cold | linux-6.12 | traversal-only | 8 | 270.820 | 263.367 | 264.513 | 271.780 | 273.707 | 289.479 | — |
| Production cold | linux-6.12 | first | 8 | 22.224 | 8.692 | 21.244 | 8.613 | 9.591 | 18.628 | — |
| Production cold | linux-6.12 | startup | 8 | 14.247 | 5.962 | 12.517 | 5.597 | 7.855 | 14.590 | — |
| Production cold | kubernetes-v1.32.0 | default | 1 | 1133.418 | 1279.799 | 1001.993 | 847.495 | 1003.619 | 923.420 | — |
| Production cold | kubernetes-v1.32.0 | all | 1 | 874.351 | 1150.002 | 863.445 | 866.537 | 987.767 | 1128.541 | 868.942 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | 880.461 | 906.082 | 929.643 | 1144.544 | 900.364 | 1010.494 | 1083.781 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | 1100.936 | 1025.040 | 996.939 | 1207.090 | 1138.597 | 1182.264 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | 1289.790 | 1127.266 | 1716.144 | 1159.464 | 1251.139 | 1697.183 | 1789.365 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | 1209.455 | 982.936 | 862.777 | 808.130 | 923.673 | 1106.158 | 1018.161 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | 1496.472 | 1170.913 | 1530.888 | 1214.665 | 1722.443 | 1497.734 | 1065.470 |
| Production cold | kubernetes-v1.32.0 | first | 1 | 32.048 | 9.441 | 33.775 | 9.472 | 10.011 | 24.344 | — |
| Production cold | kubernetes-v1.32.0 | startup | 1 | 13.957 | 6.251 | 13.358 | 6.097 | 8.424 | 14.137 | — |
| Production cold | kubernetes-v1.32.0 | default | 8 | 343.344 | 204.860 | 241.773 | 217.704 | 199.460 | 196.960 | — |
| Production cold | kubernetes-v1.32.0 | all | 8 | 225.559 | 208.061 | 218.903 | 213.469 | 218.286 | 220.020 | — |
| Production cold | kubernetes-v1.32.0 | extension | 8 | 208.116 | 251.426 | 185.886 | 199.074 | 216.946 | 221.471 | — |
| Production cold | kubernetes-v1.32.0 | regex | 8 | 169.643 | 202.370 | 238.291 | 281.174 | 237.398 | 199.855 | — |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | 192.592 | 173.392 | 206.712 | 177.789 | 259.296 | 297.978 | — |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | 198.836 | 212.101 | 219.367 | 270.862 | 254.149 | 315.584 | — |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | 182.341 | 225.683 | 187.282 | 182.668 | 180.201 | 176.668 | — |
| Production cold | kubernetes-v1.32.0 | first | 8 | 22.520 | 9.431 | 29.656 | 9.929 | 25.071 | 19.075 | — |
| Production cold | kubernetes-v1.32.0 | startup | 8 | 14.590 | 6.799 | 12.866 | 6.221 | 8.200 | 14.747 | — |
| Wide frontier warm | generated-wide-16384 | default | 1 | 28.536 | 27.483 | 28.443 | 27.455 | 31.451 | 47.380 | — |
| Wide frontier warm | generated-wide-16384 | all | 1 | 27.788 | 26.852 | 28.001 | 26.874 | 30.445 | 46.587 | 59.951 |
| Wide frontier warm | generated-wide-16384 | extension | 1 | 29.043 | 28.029 | 29.210 | 27.959 | 31.336 | 49.246 | 64.927 |
| Wide frontier warm | generated-wide-16384 | traversal-only | 1 | 27.205 | 26.509 | 27.537 | 26.618 | 30.484 | 40.472 | 61.764 |
| Wide frontier warm | generated-wide-16384 | default | 8 | 12.048 | 11.103 | 12.385 | 11.111 | 16.536 | 20.102 | — |
| Wide frontier warm | generated-wide-16384 | all | 8 | 11.989 | 11.015 | 12.061 | 10.843 | 16.120 | 19.184 | — |
| Wide frontier warm | generated-wide-16384 | extension | 8 | 12.009 | 11.056 | 12.058 | 10.895 | 16.300 | 20.453 | — |
| Wide frontier warm | generated-wide-16384 | traversal-only | 8 | 11.313 | 10.303 | 11.382 | 10.144 | 15.795 | 17.945 | — |
| Wide frontier cold | generated-wide-16384 | default | 1 | 1402.208 | 1394.295 | 959.501 | 1041.622 | 934.533 | 1009.797 | — |
| Wide frontier cold | generated-wide-16384 | all | 1 | 707.401 | 808.294 | 677.465 | 620.020 | 662.123 | 899.254 | 880.852 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | 832.594 | 787.760 | 745.308 | 695.091 | 940.913 | 864.414 | 934.505 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | 797.363 | 741.655 | 770.618 | 864.421 | 689.803 | 790.326 | 929.808 |
| Wide frontier cold | generated-wide-16384 | default | 8 | 137.675 | 101.533 | 163.883 | 120.830 | 161.872 | 169.874 | — |
| Wide frontier cold | generated-wide-16384 | all | 8 | 167.961 | 155.703 | 159.665 | 132.621 | 162.207 | 140.075 | — |
| Wide frontier cold | generated-wide-16384 | extension | 8 | 157.394 | 160.000 | 156.538 | 143.348 | 138.997 | 183.277 | — |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | 227.629 | 145.144 | 153.196 | 126.835 | 157.224 | 118.272 | — |
