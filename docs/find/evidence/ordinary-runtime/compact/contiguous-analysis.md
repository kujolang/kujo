Of 36 previous losses, 31 now win. 5 still lose and 24 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.157147 | 0.065077 | 0.047703 | 0.954000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | -0.160548 | 0.016139 | 0.171240 | 4.813000 | 9 | -3 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.163147 | -0.592046 | 0.159702 | 2.009000 | -7 | 0 | -752 |
| Synthetic cold | kujo-source | all | kujo find | 1 | 0.046410 | -1.082059 | 0.224359 | 1.643000 | -6 | 0 | -1040 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.072218 | 0.352691 | -0.057469 | 2.227000 | -46 | -5 | -784 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | -1.076947 | 0.173598 | 0.692685 | 1.994000 | -47 | -5 | -1184 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -0.427956 | 0.496927 | 0.173606 | 7.840000 | -8 | 0 | -760 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | 4.636637 | -3.498840 | 0.484207 | 15.026000 | -8 | 0 | -1064 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -1.013336 | 0.019154 | 0.239626 | 14.279000 | -4 | 0 | -280 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.084298 | -0.668152 | -0.633670 | 12.594000 | 21 | -5 | -784 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | 0.614844 | -1.108294 | -0.440362 | 24.415000 | 31 | -3 | -1224 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 1.241028 | -1.095734 | -0.691864 | 23.627000 | 34 | 0 | -312 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -27.123736 | 105.487625 | 119.866300 | 387.844000 | -113 | -43 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -25.351837 | 72.098699 | 87.745742 | 386.121000 | -122 | -74 | 0 |
| Production warm | kubernetes-v1.32.0 | all | Kujo fd | 1 | -3.002422 | 3.298485 | 4.436051 | 19.355000 | -2 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | kujo find | 1 | -1.613776 | 0.083043 | 1.255915 | 18.852000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -1.640577 | 0.209709 | 1.659035 | 19.002000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | first | kujo find | 1 | -0.067863 | 0.006547 | 0.020758 | 0.717000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | first | Kujo fd | 1 | -0.128844 | 0.005356 | 0.055223 | 0.696000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | startup | kujo find | 1 | -0.077718 | 0.030379 | 0.018859 | 0.604000 | 1 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 9.540089 | -15.402075 | 4.651565 | 94.541000 | -15 | 0 | -1608 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.662996 | -14.236436 | 5.406407 | 95.432000 | -16 | 0 | -1976 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -39.045203 | 58.647515 | 36.890291 | 94.009000 | -11 | 0 | -1752 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 3.198743 | -34.614605 | 11.026404 | 88.951000 | -11 | 0 | -1504 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 12.524530 | -27.604118 | -25.200101 | 89.019000 | -9 | 0 | -1320 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 19.967983 | -32.524215 | -11.587170 | 87.888000 | -12 | 0 | -1768 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | -4.038351 | 77.136447 | 61.385598 | 118.516000 | -9 | 0 | -1304 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -3.516767 | 33.393938 | -0.977550 | 116.927000 | -14 | 0 | -1752 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 7.396717 | 15.158940 | 19.513491 | 91.830000 | -5 | 0 | -536 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -2.313308 | 0.072520 | -7.295432 | 89.291000 | -7 | 0 | -976 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 7.026706 | -4.409218 | -4.056281 | 153.238000 | -63 | -17 | -2000 |
| Production cold | linux-6.12 | all | kujo find | 8 | 2.178110 | -4.032093 | -1.395103 | 145.350000 | -57 | -11 | -1336 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 9.334334 | -1.838332 | 0.449993 | 139.755000 | -55 | -18 | -1080 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | 20.242181 | -2.969220 | -0.437242 | 142.146000 | -47 | -18 | -1480 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | 0.426987 | -1.267788 | -2.532833 | 140.339000 | -52 | -11 | -960 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 2.545537 | 11.892816 | 11.327879 | 76.271000 | 5 | 0 | 1336 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -12.694831 | 5.923316 | 6.433196 | 76.745000 | 2 | 0 | 648 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 2.695289 | -16.376748 | -8.079610 | 63.925000 | -8 | 0 | -1304 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 16.651862 | -14.440930 | 1.704102 | 63.693000 | -11 | 0 | -1752 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 9.153298 | 22.340105 | 33.118361 | 62.981000 | -10 | 0 | -1496 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -20.282181 | 30.171157 | 42.668820 | 64.757000 | -9 | 0 | -1320 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -20.324276 | 34.675166 | 44.296871 | 67.725000 | -12 | 1 | -1768 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -5.737533 | 36.605183 | 39.739671 | 80.229000 | -8 | 0 | -1304 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 19.063272 | 0.932608 | 5.635958 | 79.259000 | -14 | 0 | -1752 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -11.076981 | 7.863065 | 27.438116 | 68.109000 | -5 | -1 | -536 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 21.319733 | -19.122212 | 9.153411 | 67.070000 | -7 | -1 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 26.090113 | -1.670692 | -0.519070 | 129.986000 | -18 | 5 | 1312 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 17.529590 | -1.901157 | -0.119599 | 130.994000 | -29 | 12 | 624 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 3.720713 | -4.243640 | -1.518019 | 109.450000 | -31 | 11 | -1080 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 2.261553 | -4.095396 | -1.139860 | 109.777000 | -31 | 8 | -1480 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 7.482391 | -3.816589 | -0.586957 | 110.212000 | -19 | 9 | -1352 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 0.002970 | -4.092203 | -0.023285 | 108.997000 | -29 | 17 | -1752 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 6.878364 | -4.212149 | -0.709274 | 191.783000 | -20 | 46 | -1056 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 15.215686 | -4.581525 | -0.369603 | 193.111000 | -25 | 5 | -1456 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.214564 | -3.683939 | 0.624753 | 123.416000 | -29 | -5 | -1336 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 3.900818 | -3.761552 | 0.265219 | 124.003000 | -38 | -6 | -1736 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 0.936420 | -1.273353 | 0.523700 | 110.624000 | -26 | -9 | -568 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 1.545964 | -3.482011 | -1.004865 | 109.872000 | -46 | -4 | -960 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -6.425679 | 8.006462 | 13.130081 | 53.427000 | -16 | 0 | -1976 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -8.060892 | 2.861591 | 12.823138 | 57.965000 | -7 | 1 | -1048 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.634 | 2.009 | 9.429 | 9.486 | 11.048 |
| kujo-source | default | Kujo fd | 11.002 | 1.967 | 8.865 | 8.964 | 9.063 |
| kujo-source | default | Paired kujo find | 11.475 | 2.069 | 9.223 | 9.406 | 10.255 |
| kujo-source | default | Paired Kujo fd | 10.928 | 2.053 | 8.760 | 8.842 | 9.452 |
| kujo-source | default | Blood bfd | 12.226 | 2.161 | 9.805 | 10.131 | 10.189 |
| kujo-source | all | kujo find | 8.197 | 1.643 | 6.152 | 6.554 | 8.713 |
| kujo-source | all | Kujo fd | 7.735 | 1.526 | 5.772 | 6.178 | 6.773 |
| kujo-source | all | Paired kujo find | 7.972 | 1.609 | 5.810 | 6.363 | 6.399 |
| kujo-source | all | Paired Kujo fd | 7.625 | 1.442 | 6.061 | 6.143 | 6.198 |
| kujo-source | all | Blood bfd | 9.279 | 1.706 | 7.561 | 7.584 | 7.620 |
| kujo-source | extension | kujo find | 8.529 | 1.559 | 6.742 | 6.970 | 7.295 |
| kujo-source | extension | Kujo fd | 7.950 | 1.463 | 6.405 | 6.417 | 6.487 |
| kujo-source | extension | Paired kujo find | 8.273 | 1.595 | 6.677 | 6.678 | 6.703 |
| kujo-source | extension | Paired Kujo fd | 8.079 | 1.512 | 6.202 | 6.608 | 7.101 |
| kujo-source | extension | Blood bfd | 9.295 | 1.683 | 7.488 | 7.491 | 8.142 |
| kujo-source | regex | kujo find | 9.201 | 1.551 | 7.050 | 7.565 | 7.689 |
| kujo-source | regex | Kujo fd | 8.268 | 1.472 | 6.349 | 6.783 | 7.628 |
| kujo-source | regex | Paired kujo find | 9.340 | 1.565 | 6.763 | 7.682 | 7.901 |
| kujo-source | regex | Paired Kujo fd | 8.463 | 1.414 | 6.898 | 7.049 | 7.426 |
| kujo-source | regex | Blood bfd | 10.047 | 1.734 | 7.656 | 8.316 | 8.383 |
| kujo-source | metadata | kujo find | 9.325 | 1.984 | 7.254 | 7.316 | 7.357 |
| kujo-source | metadata | Kujo fd | 8.797 | 1.835 | 6.781 | 6.962 | 7.165 |
| kujo-source | metadata | Paired kujo find | 9.183 | 1.969 | 7.152 | 7.347 | 7.856 |
| kujo-source | metadata | Paired Kujo fd | 8.579 | 1.910 | 6.660 | 6.766 | 6.994 |
| kujo-source | metadata | Blood bfd | 10.153 | 2.052 | 7.945 | 8.085 | 8.755 |
| kujo-source | sorted | kujo find | 31.809 | 4.721 | 24.597 | 27.124 | 28.005 |
| kujo-source | sorted | Kujo fd | 31.538 | 4.536 | 26.930 | 27.002 | 27.165 |
| kujo-source | sorted | Paired kujo find | 31.803 | 4.663 | 26.482 | 27.049 | 27.140 |
| kujo-source | sorted | Paired Kujo fd | 31.601 | 4.642 | 26.222 | 26.959 | 27.916 |
| kujo-source | sorted | Blood bfd | 31.814 | 5.191 | 26.061 | 26.653 | 27.073 |
| kujo-source | traversal-only | kujo find | 9.190 | 1.566 | 7.552 | 7.634 | 7.810 |
| kujo-source | traversal-only | Kujo fd | 8.966 | 1.511 | 6.963 | 7.455 | 7.630 |
| kujo-source | traversal-only | Paired kujo find | 9.342 | 1.623 | 7.649 | 7.719 | 8.121 |
| kujo-source | traversal-only | Paired Kujo fd | 8.800 | 1.569 | 7.187 | 7.190 | 7.282 |
| kujo-source | traversal-only | Blood bfd | 10.431 | 1.805 | 8.402 | 8.693 | 9.278 |
| kujo-source | first | kujo find | 7.924 | 1.358 | 5.986 | 6.566 | 6.742 |
| kujo-source | first | Kujo fd | 6.695 | 1.163 | 5.465 | 5.532 | 5.799 |
| kujo-source | first | Paired kujo find | 7.183 | 1.349 | 5.730 | 5.935 | 5.996 |
| kujo-source | first | Paired Kujo fd | 6.819 | 1.274 | 5.372 | 5.474 | 5.617 |
| kujo-source | first | Blood bfd | 8.120 | 1.485 | 6.619 | 6.635 | 7.017 |
| kujo-source | startup | kujo find | 6.560 | 1.162 | 5.176 | 5.339 | 5.477 |
| kujo-source | startup | Kujo fd | 6.366 | 1.197 | 5.108 | 5.169 | 5.327 |
| kujo-source | startup | Paired kujo find | 6.661 | 1.292 | 5.369 | 5.461 | 5.777 |
| kujo-source | startup | Paired Kujo fd | 6.392 | 1.212 | 5.028 | 5.185 | 5.257 |
| kujo-source | startup | Blood bfd | 7.814 | 1.382 | 6.255 | 6.444 | 6.890 |
| generated-30000 | default | kujo find | 34.292 | 7.840 | 25.767 | 26.226 | 26.984 |
| generated-30000 | default | Kujo fd | 32.754 | 7.754 | 24.847 | 25.029 | 25.082 |
| generated-30000 | default | Paired kujo find | 34.119 | 8.135 | 25.039 | 25.583 | 26.258 |
| generated-30000 | default | Paired Kujo fd | 32.073 | 7.832 | 24.064 | 24.178 | 25.051 |
| generated-30000 | default | Blood bfd | 33.795 | 8.388 | 25.115 | 25.360 | 25.554 |
| generated-30000 | all | kujo find | 64.728 | 16.059 | 46.672 | 48.669 | 49.563 |
| generated-30000 | all | Kujo fd | 64.235 | 15.981 | 47.373 | 48.618 | 64.664 |
| generated-30000 | all | Paired kujo find | 64.898 | 16.233 | 47.903 | 48.437 | 49.584 |
| generated-30000 | all | Paired Kujo fd | 61.254 | 15.876 | 44.940 | 45.128 | 49.191 |
| generated-30000 | all | Blood bfd | 65.700 | 16.951 | 48.096 | 48.791 | 50.507 |
| generated-30000 | extension | kujo find | 64.425 | 15.688 | 45.729 | 48.221 | 49.491 |
| generated-30000 | extension | Kujo fd | 63.954 | 15.745 | 46.350 | 48.291 | 49.909 |
| generated-30000 | extension | Paired kujo find | 68.245 | 16.360 | 47.586 | 51.885 | 52.290 |
| generated-30000 | extension | Paired Kujo fd | 64.861 | 15.344 | 46.782 | 49.517 | 50.055 |
| generated-30000 | extension | Blood bfd | 65.155 | 16.288 | 48.784 | 48.931 | 52.224 |
| generated-30000 | regex | kujo find | 61.463 | 15.026 | 45.912 | 46.123 | 52.025 |
| generated-30000 | regex | Kujo fd | 62.715 | 15.306 | 46.145 | 47.409 | 48.885 |
| generated-30000 | regex | Paired kujo find | 60.978 | 15.063 | 45.915 | 46.185 | 48.508 |
| generated-30000 | regex | Paired Kujo fd | 60.771 | 15.267 | 43.099 | 45.504 | 48.048 |
| generated-30000 | regex | Blood bfd | 64.962 | 16.894 | 47.675 | 48.620 | 49.222 |
| generated-30000 | metadata | kujo find | 127.687 | 82.588 | 45.099 | 45.378 | 45.751 |
| generated-30000 | metadata | Kujo fd | 127.923 | 82.971 | 44.952 | 45.410 | 45.787 |
| generated-30000 | metadata | Paired kujo find | 128.381 | 82.613 | 45.768 | 45.771 | 46.209 |
| generated-30000 | metadata | Paired Kujo fd | 128.956 | 84.307 | 44.393 | 44.443 | 45.173 |
| generated-30000 | metadata | Blood bfd | 131.097 | 84.979 | 44.594 | 46.557 | 46.864 |
| generated-30000 | sorted | kujo find | 79.647 | 24.521 | 51.044 | 55.599 | 55.639 |
| generated-30000 | sorted | Kujo fd | 78.547 | 24.722 | 52.539 | 54.775 | 55.130 |
| generated-30000 | sorted | Paired kujo find | 81.681 | 24.667 | 55.856 | 57.378 | 57.845 |
| generated-30000 | sorted | Paired Kujo fd | 78.854 | 24.378 | 52.900 | 54.476 | 57.969 |
| generated-30000 | sorted | Blood bfd | 81.849 | 25.655 | 52.549 | 55.534 | 56.779 |
| generated-30000 | traversal-only | kujo find | 57.947 | 14.279 | 43.668 | 43.769 | 44.620 |
| generated-30000 | traversal-only | Kujo fd | 55.739 | 14.447 | 40.470 | 41.439 | 44.174 |
| generated-30000 | traversal-only | Paired kujo find | 57.707 | 14.554 | 41.745 | 42.343 | 43.953 |
| generated-30000 | traversal-only | Paired Kujo fd | 57.271 | 14.708 | 41.463 | 42.431 | 45.084 |
| generated-30000 | traversal-only | Blood bfd | 57.927 | 15.738 | 41.779 | 42.189 | 45.108 |
| generated-30000 | first | kujo find | 7.119 | 1.278 | 5.841 | 5.844 | 5.875 |
| generated-30000 | first | Kujo fd | 6.867 | 1.181 | 5.526 | 5.692 | 6.006 |
| generated-30000 | first | Paired kujo find | 7.193 | 1.238 | 5.911 | 5.955 | 6.106 |
| generated-30000 | first | Paired Kujo fd | 6.818 | 1.144 | 5.474 | 5.685 | 5.948 |
| generated-30000 | first | Blood bfd | 8.720 | 1.430 | 6.771 | 7.290 | 7.436 |
| generated-30000 | startup | kujo find | 6.586 | 1.139 | 5.173 | 5.447 | 5.528 |
| generated-30000 | startup | Kujo fd | 6.439 | 1.146 | 5.205 | 5.293 | 5.822 |
| generated-30000 | startup | Paired kujo find | 6.878 | 1.204 | 5.518 | 5.674 | 6.164 |
| generated-30000 | startup | Paired Kujo fd | 6.698 | 1.107 | 5.026 | 5.549 | 5.620 |
| generated-30000 | startup | Blood bfd | 7.989 | 1.407 | 6.139 | 6.625 | 6.702 |
| linux-6.12 | default | kujo find | 486.544 | 94.541 | 390.178 | 392.503 | 440.181 |
| linux-6.12 | default | Kujo fd | 487.710 | 95.432 | 388.807 | 392.278 | 431.148 |
| linux-6.12 | default | Paired kujo find | 481.893 | 92.944 | 385.982 | 388.949 | 420.646 |
| linux-6.12 | default | Paired Kujo fd | 482.304 | 93.739 | 385.952 | 388.565 | 417.145 |
| linux-6.12 | default | Blood bfd | 501.947 | 100.004 | 395.919 | 401.943 | 421.331 |
| linux-6.12 | all | kujo find | 494.055 | 92.693 | 396.045 | 401.225 | 439.981 |
| linux-6.12 | all | Kujo fd | 559.520 | 94.009 | 391.376 | 465.511 | 529.725 |
| linux-6.12 | all | Paired kujo find | 507.421 | 91.837 | 387.602 | 415.584 | 463.686 |
| linux-6.12 | all | Paired Kujo fd | 522.630 | 92.491 | 394.130 | 429.211 | 459.695 |
| linux-6.12 | all | Blood bfd | 500.873 | 96.896 | 399.376 | 403.977 | 487.766 |
| linux-6.12 | extension | kujo find | 505.337 | 87.693 | 410.284 | 417.073 | 436.455 |
| linux-6.12 | extension | Kujo fd | 520.302 | 88.951 | 415.115 | 430.560 | 443.793 |
| linux-6.12 | extension | Paired kujo find | 505.906 | 89.244 | 406.813 | 416.662 | 527.500 |
| linux-6.12 | extension | Paired Kujo fd | 509.275 | 90.566 | 389.828 | 418.504 | 520.531 |
| linux-6.12 | extension | Blood bfd | 554.916 | 93.217 | 406.212 | 461.699 | 510.661 |
| linux-6.12 | regex | kujo find | 515.703 | 89.019 | 404.101 | 421.466 | 453.968 |
| linux-6.12 | regex | Kujo fd | 510.783 | 87.888 | 394.528 | 419.294 | 475.851 |
| linux-6.12 | regex | Paired kujo find | 540.903 | 92.515 | 436.798 | 449.848 | 459.300 |
| linux-6.12 | regex | Paired Kujo fd | 522.370 | 91.986 | 401.889 | 432.410 | 462.823 |
| linux-6.12 | regex | Blood bfd | 543.307 | 97.549 | 389.950 | 445.758 | 458.314 |
| linux-6.12 | metadata | kujo find | 703.117 | 273.312 | 397.945 | 429.805 | 576.303 |
| linux-6.12 | metadata | Kujo fd | 724.523 | 272.754 | 399.163 | 452.401 | 633.506 |
| linux-6.12 | metadata | Paired kujo find | 734.894 | 271.882 | 431.413 | 463.191 | 476.618 |
| linux-6.12 | metadata | Paired Kujo fd | 730.119 | 272.928 | 401.303 | 457.176 | 489.389 |
| linux-6.12 | metadata | Blood bfd | 744.168 | 280.181 | 413.774 | 463.987 | 512.633 |
| linux-6.12 | sorted | kujo find | 604.217 | 118.516 | 411.283 | 485.283 | 497.835 |
| linux-6.12 | sorted | Kujo fd | 560.474 | 116.927 | 402.945 | 443.547 | 492.235 |
| linux-6.12 | sorted | Paired kujo find | 542.831 | 114.608 | 415.568 | 429.273 | 449.657 |
| linux-6.12 | sorted | Paired Kujo fd | 561.452 | 113.896 | 420.118 | 446.294 | 451.630 |
| linux-6.12 | sorted | Blood bfd | 527.081 | 118.034 | 403.399 | 412.669 | 447.407 |
| linux-6.12 | traversal-only | kujo find | 497.046 | 91.830 | 388.081 | 404.188 | 425.215 |
| linux-6.12 | traversal-only | Kujo fd | 481.960 | 89.291 | 386.045 | 394.746 | 458.445 |
| linux-6.12 | traversal-only | Paired kujo find | 477.532 | 87.910 | 388.068 | 389.622 | 405.604 |
| linux-6.12 | traversal-only | Paired Kujo fd | 489.255 | 90.588 | 388.095 | 397.500 | 433.735 |
| linux-6.12 | traversal-only | Blood bfd | 481.887 | 92.558 | 388.029 | 389.025 | 398.831 |
| linux-6.12 | first | kujo find | 7.201 | 1.368 | 5.535 | 5.792 | 6.041 |
| linux-6.12 | first | Kujo fd | 7.053 | 1.332 | 5.529 | 5.693 | 7.087 |
| linux-6.12 | first | Paired kujo find | 7.286 | 1.463 | 5.747 | 5.851 | 6.012 |
| linux-6.12 | first | Paired Kujo fd | 7.270 | 1.373 | 5.598 | 5.919 | 6.839 |
| linux-6.12 | first | Blood bfd | 9.175 | 1.678 | 6.992 | 7.526 | 7.752 |
| linux-6.12 | startup | kujo find | 6.597 | 1.316 | 5.084 | 5.221 | 5.566 |
| linux-6.12 | startup | Kujo fd | 6.740 | 1.297 | 5.416 | 5.511 | 6.436 |
| linux-6.12 | startup | Paired kujo find | 6.862 | 1.311 | 5.316 | 5.505 | 6.592 |
| linux-6.12 | startup | Paired Kujo fd | 6.621 | 1.235 | 5.171 | 5.382 | 5.929 |
| linux-6.12 | startup | Blood bfd | 8.243 | 1.546 | 6.347 | 6.697 | 6.873 |
| kubernetes-v1.32.0 | default | kujo find | 430.851 | 76.271 | 328.874 | 352.719 | 415.469 |
| kubernetes-v1.32.0 | default | Kujo fd | 424.882 | 76.745 | 327.485 | 346.139 | 399.673 |
| kubernetes-v1.32.0 | default | Paired kujo find | 419.523 | 77.178 | 330.927 | 342.345 | 407.956 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 418.449 | 77.880 | 329.479 | 340.569 | 399.807 |
| kubernetes-v1.32.0 | default | Blood bfd | 418.958 | 80.059 | 330.434 | 340.420 | 409.446 |
| kubernetes-v1.32.0 | all | kujo find | 394.641 | 63.925 | 326.183 | 331.074 | 359.718 |
| kubernetes-v1.32.0 | all | Kujo fd | 396.577 | 63.693 | 330.019 | 331.904 | 385.920 |
| kubernetes-v1.32.0 | all | Paired kujo find | 402.721 | 65.478 | 329.480 | 336.677 | 339.588 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 394.873 | 64.556 | 327.497 | 330.971 | 338.676 |
| kubernetes-v1.32.0 | all | Blood bfd | 411.018 | 68.996 | 332.752 | 343.358 | 360.382 |
| kubernetes-v1.32.0 | extension | kujo find | 391.552 | 63.119 | 320.787 | 328.663 | 408.109 |
| kubernetes-v1.32.0 | extension | Kujo fd | 423.127 | 62.981 | 321.398 | 355.964 | 390.669 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 407.653 | 64.859 | 333.757 | 343.905 | 368.131 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 390.009 | 65.046 | 323.552 | 327.759 | 369.109 |
| kubernetes-v1.32.0 | extension | Blood bfd | 400.787 | 63.516 | 323.653 | 338.226 | 393.571 |
| kubernetes-v1.32.0 | regex | kujo find | 435.833 | 64.757 | 321.737 | 370.451 | 381.757 |
| kubernetes-v1.32.0 | regex | Kujo fd | 440.337 | 67.725 | 322.785 | 376.031 | 397.634 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 393.164 | 65.782 | 322.430 | 326.687 | 371.378 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 396.040 | 66.099 | 329.466 | 332.359 | 385.395 |
| kubernetes-v1.32.0 | regex | Blood bfd | 405.661 | 68.276 | 325.705 | 336.960 | 387.700 |
| kubernetes-v1.32.0 | metadata | kujo find | 441.625 | 118.660 | 322.314 | 323.982 | 360.203 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 450.444 | 118.372 | 322.085 | 332.067 | 344.184 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 462.439 | 117.101 | 322.588 | 343.774 | 363.467 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 485.209 | 116.754 | 323.086 | 367.025 | 375.662 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 462.408 | 120.228 | 322.008 | 344.016 | 402.031 |
| kubernetes-v1.32.0 | sorted | kujo find | 452.900 | 80.229 | 332.024 | 372.671 | 415.213 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 417.227 | 79.259 | 331.801 | 337.471 | 402.399 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 413.160 | 77.351 | 335.245 | 335.809 | 386.012 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 411.591 | 75.509 | 327.293 | 333.760 | 386.547 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 416.294 | 79.321 | 330.544 | 335.159 | 405.596 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 439.213 | 68.109 | 324.697 | 368.538 | 401.042 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 412.227 | 67.070 | 326.030 | 346.167 | 400.173 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 411.774 | 68.169 | 328.871 | 344.430 | 359.906 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 403.074 | 67.811 | 328.133 | 338.077 | 376.036 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 431.349 | 71.186 | 331.878 | 360.062 | 408.977 |
| kubernetes-v1.32.0 | first | kujo find | 7.582 | 1.627 | 5.696 | 5.931 | 6.326 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.316 | 1.470 | 5.189 | 5.855 | 6.429 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.838 | 1.575 | 6.041 | 6.286 | 6.699 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.981 | 1.464 | 5.456 | 5.525 | 5.898 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.340 | 1.800 | 7.150 | 7.581 | 7.724 |
| kubernetes-v1.32.0 | startup | kujo find | 7.117 | 1.425 | 5.331 | 5.660 | 6.340 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.848 | 1.364 | 5.302 | 5.453 | 5.509 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.378 | 1.494 | 5.025 | 5.884 | 6.585 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.598 | 1.381 | 4.999 | 5.217 | 5.373 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.361 | 1.654 | 6.570 | 6.710 | 6.826 |
| generated-wide-16384 | default | kujo find | 393.295 | 54.475 | 36.360 | 338.335 | 368.033 |
| generated-wide-16384 | default | Kujo fd | 414.216 | 53.427 | 330.000 | 361.780 | 400.350 |
| generated-wide-16384 | default | Paired kujo find | 397.287 | 53.571 | 326.985 | 343.134 | 366.181 |
| generated-wide-16384 | default | Paired Kujo fd | 401.086 | 53.353 | 328.443 | 345.626 | 365.633 |
| generated-wide-16384 | default | Blood bfd | 406.209 | 54.872 | 331.511 | 351.383 | 375.991 |
| generated-wide-16384 | all | kujo find | 386.724 | 54.871 | 329.817 | 332.252 | 377.649 |
| generated-wide-16384 | all | Kujo fd | 396.035 | 56.381 | 334.949 | 340.614 | 343.839 |
| generated-wide-16384 | all | Paired kujo find | 395.314 | 56.632 | 334.184 | 338.682 | 339.328 |
| generated-wide-16384 | all | Paired Kujo fd | 390.115 | 54.671 | 333.667 | 334.758 | 396.897 |
| generated-wide-16384 | all | Blood bfd | 400.089 | 58.274 | 337.177 | 341.668 | 349.124 |
| generated-wide-16384 | extension | kujo find | 436.062 | 57.965 | 335.451 | 377.842 | 389.866 |
| generated-wide-16384 | extension | Kujo fd | 425.909 | 56.389 | 339.888 | 369.520 | 395.958 |
| generated-wide-16384 | extension | Paired kujo find | 423.239 | 55.765 | 331.689 | 366.966 | 382.292 |
| generated-wide-16384 | extension | Paired Kujo fd | 436.786 | 56.464 | 335.152 | 380.322 | 384.167 |
| generated-wide-16384 | extension | Blood bfd | 433.201 | 58.296 | 333.469 | 374.905 | 391.362 |
| generated-wide-16384 | traversal-only | kujo find | 411.681 | 54.935 | 339.189 | 358.838 | 369.376 |
| generated-wide-16384 | traversal-only | Kujo fd | 404.414 | 55.525 | 335.812 | 349.234 | 378.739 |
| generated-wide-16384 | traversal-only | Paired kujo find | 425.852 | 55.995 | 334.699 | 367.213 | 370.998 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 414.701 | 56.308 | 334.276 | 358.393 | 368.834 |
| generated-wide-16384 | traversal-only | Blood bfd | 419.031 | 56.911 | 329.835 | 361.132 | 370.663 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.493 | 0.328 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.668 | 0.443 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.020 | 0.542 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.095 | 0.637 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.982 | 0.587 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.242 | 0.238 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.386 | 0.203 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.200 | 0.192 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.270 | 0.226 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.238 | 0.162 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 1.876 | 0.575 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 2.190 | 0.709 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 1.838 | 0.618 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.878 | 0.613 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.885 | 0.702 | 2.533 |
| source | kujo | warm | 8 | 0 | 30 | 0.304 | 0.246 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.248 | 0.206 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.172 | 0.143 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.290 | 0.229 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.493 | 0.340 | 1.430 |
| wide | kujo | cold | 1 | 0 | 8210 | 452.822 | 95.090 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 438.694 | 74.274 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 453.338 | 96.389 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 425.143 | 70.995 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 417.286 | 60.980 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 41.787 | 20.792 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 36.271 | 17.475 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 43.781 | 21.663 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 45.559 | 22.469 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 40.534 | 19.786 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 443.742 | 88.981 | 1.762 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 448.498 | 87.200 | 2.627 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 584.077 | 87.577 | 2.644 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 452.036 | 89.276 | 2.097 |
| wide | bfd | cold | 8 | 7 | 8198 | 470.456 | 90.758 | 4.550 |
| wide | kujo | warm | 8 | 7 | 8210 | 160.527 | 78.197 | 1.913 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 152.347 | 75.449 | 4.344 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 153.009 | 77.400 | 1.947 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 154.960 | 76.666 | 2.043 |
| wide | bfd | warm | 8 | 7 | 8198 | 152.964 | 75.974 | 7.696 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.890 | 3.134 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.498 | 2.919 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.932 | 3.134 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.013 | 3.484 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.906 | 3.289 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.272 | 0.352 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.548 | 0.422 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.197 | 0.282 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.486 | 0.365 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.260 | 0.467 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 1.684 | 3.082 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 1.726 | 3.277 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 2.302 | 3.252 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.664 | 3.370 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.867 | 3.063 | 2.698 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.299 | 0.309 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.412 | 0.296 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.296 | 0.318 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.206 | 0.324 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.488 | 0.333 | 1.410 |
| generated-default | kujo | cold | 1 | 0 | 314 | 18.878 | 14.811 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 17.296 | 12.366 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 20.160 | 14.685 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 19.730 | 13.998 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 19.301 | 15.802 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.578 | 1.159 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.857 | 1.260 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.650 | 1.119 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.445 | 0.973 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.511 | 0.996 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.333 | 15.616 | 39.314 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 20.684 | 17.455 | 44.527 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 19.090 | 15.396 | 38.774 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 20.948 | 17.776 | 46.102 |
| generated-default | bfd | cold | 8 | 7 | 314 | 20.211 | 17.373 | 39.992 |
| generated-default | kujo | warm | 8 | 7 | 314 | 6.029 | 2.777 | 18.306 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 6.255 | 2.817 | 22.242 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 6.186 | 2.722 | 18.855 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.879 | 2.668 | 17.876 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.898 | 2.526 | 12.838 |
