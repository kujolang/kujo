Of 24 previous losses, 17 now win. 7 still lose and 13 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.039256 | -0.019101 | -0.005520 | 0.936000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | all | kujo find | 1 | 0.153490 | -0.059368 | -0.017001 | 0.693000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.612551 | 0.853300 | 0.224524 | 5.115000 | -5 | 0 | -1472 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.444043 | 0.723848 | -0.071790 | 5.129000 | -11 | 0 | -1840 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.058370 | 0.250937 | 0.284688 | 3.560000 | 3 | -2 | -984 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.432177 | -0.199707 | 0.336415 | 6.517000 | 2 | -1 | -1352 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.226530 | 0.361015 | 0.673838 | 6.308000 | 0 | -1 | -1792 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -4.832906 | 0.440969 | 2.434715 | 16.088000 | -13 | 0 | -1856 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | -4.323021 | 2.272771 | 8.348519 | 16.165000 | -14 | 0 | -1872 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | -4.099523 | 0.673131 | 4.179834 | 87.321000 | -12 | 0 | -1576 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -14.820461 | 3.200164 | 2.225063 | 25.852000 | -7 | 0 | -1488 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 3.621377 | 4.516663 | 0.467066 | 26.412000 | -12 | 0 | -1856 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | 5.653307 | -2.613604 | 0.988376 | 15.213000 | -14 | 0 | -1872 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.127492 | 0.012737 | -0.011765 | 12.523000 | 9 | -10 | -1008 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.979631 | -0.796953 | -0.168409 | 26.341000 | 33 | -3 | -1360 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.664388 | -1.016834 | -0.438719 | 24.226000 | 31 | 1 | -1360 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 96.623007 | 103.192458 | 120.629080 | 379.561000 | -123 | -94 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 78.482659 | 102.867909 | 119.594467 | 380.693000 | -130 | -79 | 0 |
| Production warm | linux-6.12 | first | kujo find | 8 | 0.052413 | -0.083623 | 0.014575 | 0.626000 | 0 | -1 | 0 |
| Production warm | linux-6.12 | first | Kujo fd | 8 | -0.083731 | 0.004414 | 0.105486 | 0.672000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -1.340639 | 3.224781 | 8.077995 | 28.661000 | 3 | -1 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | 36.681112 | -7.697799 | -6.591316 | 88.484000 | -8 | 0 | -1488 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -6.187464 | 1.562167 | -5.995076 | 89.535000 | -15 | 0 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -3.182178 | 12.633613 | -0.159026 | 89.418000 | -7 | 0 | -1464 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -13.537515 | 3.181765 | 8.619222 | 91.176000 | -15 | 0 | -1856 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 10.526187 | -41.665385 | -12.653301 | 86.605000 | -14 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 9.259499 | -2.727733 | -1.207830 | 61.640000 | -7 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 6.858518 | -6.609948 | -2.487340 | 62.846000 | -13 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 21.557749 | -1.014285 | -8.569527 | 73.104000 | -8 | 0 | -1488 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 40.456485 | 6.354759 | 8.677093 | 74.569000 | -12 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -23.082079 | 4.128152 | 5.770056 | 62.148000 | -14 | 0 | -1872 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.071358 | -1.746879 | -2.928996 | 120.046000 | -20 | -33 | 1344 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.297011 | -1.465494 | -1.706923 | 121.065000 | -22 | -31 | 568 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 2.014935 | -2.940552 | 0.624838 | 104.239000 | -21 | -6 | -1824 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.159193 | -1.206715 | 1.073606 | 113.355000 | -45 | -3 | -1808 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 14.052001 | -9.965053 | -2.507626 | 55.101000 | -18 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -3.560507 | 0.748651 | 2.487016 | 55.129000 | -13 | 0 | -1856 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.828 | 2.097 | 9.707 | 9.731 | 9.791 |
| kujo-source | default | Kujo fd | 11.359 | 1.995 | 9.192 | 9.364 | 9.373 |
| kujo-source | default | Paired kujo find | 11.821 | 2.218 | 9.577 | 9.753 | 9.768 |
| kujo-source | default | Paired Kujo fd | 11.165 | 2.030 | 9.025 | 9.116 | 9.167 |
| kujo-source | default | Blood bfd | 12.180 | 2.296 | 9.731 | 9.884 | 10.106 |
| kujo-source | all | kujo find | 8.033 | 1.563 | 6.411 | 6.456 | 6.804 |
| kujo-source | all | Kujo fd | 7.539 | 1.446 | 6.059 | 6.090 | 7.156 |
| kujo-source | all | Paired kujo find | 7.984 | 1.583 | 6.039 | 6.398 | 6.469 |
| kujo-source | all | Paired Kujo fd | 7.476 | 1.499 | 5.854 | 6.045 | 6.049 |
| kujo-source | all | Blood bfd | 8.982 | 1.723 | 7.159 | 7.292 | 7.343 |
| kujo-source | extension | kujo find | 8.108 | 1.577 | 6.414 | 6.531 | 6.603 |
| kujo-source | extension | Kujo fd | 7.587 | 1.528 | 5.941 | 6.059 | 6.113 |
| kujo-source | extension | Paired kujo find | 8.210 | 1.598 | 6.540 | 6.598 | 7.492 |
| kujo-source | extension | Paired Kujo fd | 7.714 | 1.587 | 6.001 | 6.127 | 6.241 |
| kujo-source | extension | Blood bfd | 9.407 | 1.956 | 7.327 | 7.549 | 7.598 |
| kujo-source | regex | kujo find | 8.505 | 1.572 | 6.543 | 6.871 | 7.076 |
| kujo-source | regex | Kujo fd | 7.984 | 1.511 | 6.144 | 6.482 | 6.857 |
| kujo-source | regex | Paired kujo find | 8.251 | 1.589 | 6.433 | 6.513 | 7.024 |
| kujo-source | regex | Paired Kujo fd | 7.495 | 1.448 | 5.833 | 6.101 | 6.414 |
| kujo-source | regex | Blood bfd | 9.299 | 1.948 | 7.297 | 7.351 | 8.250 |
| kujo-source | metadata | kujo find | 9.310 | 2.053 | 7.231 | 7.281 | 7.297 |
| kujo-source | metadata | Kujo fd | 8.853 | 1.917 | 6.528 | 6.936 | 6.939 |
| kujo-source | metadata | Paired kujo find | 9.008 | 1.983 | 6.936 | 7.052 | 7.339 |
| kujo-source | metadata | Paired Kujo fd | 8.626 | 1.954 | 6.455 | 6.662 | 6.715 |
| kujo-source | metadata | Blood bfd | 10.197 | 2.279 | 7.708 | 7.918 | 8.102 |
| kujo-source | sorted | kujo find | 31.746 | 5.115 | 26.585 | 26.592 | 26.960 |
| kujo-source | sorted | Kujo fd | 31.617 | 5.129 | 26.037 | 26.715 | 27.747 |
| kujo-source | sorted | Paired kujo find | 31.522 | 4.874 | 25.770 | 26.648 | 27.270 |
| kujo-source | sorted | Paired Kujo fd | 31.689 | 4.738 | 26.730 | 26.951 | 27.724 |
| kujo-source | sorted | Blood bfd | 30.893 | 5.210 | 25.228 | 25.683 | 26.797 |
| kujo-source | traversal-only | kujo find | 8.669 | 1.609 | 6.960 | 7.119 | 7.130 |
| kujo-source | traversal-only | Kujo fd | 8.376 | 1.506 | 6.699 | 6.909 | 7.435 |
| kujo-source | traversal-only | Paired kujo find | 8.653 | 1.624 | 6.914 | 7.092 | 7.162 |
| kujo-source | traversal-only | Paired Kujo fd | 8.174 | 1.539 | 6.589 | 6.635 | 6.655 |
| kujo-source | traversal-only | Blood bfd | 10.177 | 2.037 | 7.983 | 8.174 | 8.480 |
| kujo-source | first | kujo find | 7.389 | 1.331 | 5.979 | 6.125 | 6.212 |
| kujo-source | first | Kujo fd | 6.868 | 1.226 | 5.485 | 5.612 | 5.683 |
| kujo-source | first | Paired kujo find | 7.393 | 1.278 | 5.860 | 6.156 | 6.158 |
| kujo-source | first | Paired Kujo fd | 7.025 | 1.226 | 5.561 | 5.784 | 5.801 |
| kujo-source | first | Blood bfd | 8.586 | 1.610 | 6.787 | 6.976 | 7.246 |
| kujo-source | startup | kujo find | 6.599 | 1.181 | 5.350 | 5.498 | 5.554 |
| kujo-source | startup | Kujo fd | 6.504 | 1.226 | 5.163 | 5.278 | 5.382 |
| kujo-source | startup | Paired kujo find | 6.542 | 1.158 | 5.226 | 5.402 | 5.435 |
| kujo-source | startup | Paired Kujo fd | 6.398 | 1.142 | 4.932 | 5.257 | 5.471 |
| kujo-source | startup | Blood bfd | 7.951 | 1.501 | 6.266 | 6.450 | 6.469 |
| generated-30000 | default | kujo find | 32.695 | 7.602 | 25.093 | 25.122 | 27.138 |
| generated-30000 | default | Kujo fd | 32.368 | 7.744 | 24.624 | 24.839 | 26.240 |
| generated-30000 | default | Paired kujo find | 33.170 | 7.899 | 25.041 | 25.071 | 25.290 |
| generated-30000 | default | Paired Kujo fd | 32.925 | 7.822 | 24.360 | 25.103 | 25.708 |
| generated-30000 | default | Blood bfd | 33.134 | 8.093 | 25.041 | 25.379 | 25.400 |
| generated-30000 | all | kujo find | 62.917 | 15.953 | 46.428 | 46.986 | 47.073 |
| generated-30000 | all | Kujo fd | 63.296 | 15.769 | 46.836 | 47.527 | 47.741 |
| generated-30000 | all | Paired kujo find | 64.342 | 16.258 | 46.947 | 47.766 | 51.681 |
| generated-30000 | all | Paired Kujo fd | 63.339 | 15.745 | 47.325 | 47.727 | 50.038 |
| generated-30000 | all | Blood bfd | 66.133 | 17.616 | 48.473 | 48.513 | 61.882 |
| generated-30000 | extension | kujo find | 68.334 | 16.268 | 48.354 | 52.066 | 54.290 |
| generated-30000 | extension | Kujo fd | 69.481 | 16.088 | 49.963 | 53.393 | 58.322 |
| generated-30000 | extension | Paired kujo find | 66.381 | 15.108 | 49.977 | 51.317 | 51.613 |
| generated-30000 | extension | Paired Kujo fd | 67.047 | 15.073 | 50.879 | 51.974 | 74.990 |
| generated-30000 | extension | Blood bfd | 69.041 | 16.967 | 51.468 | 52.074 | 55.299 |
| generated-30000 | regex | kujo find | 68.299 | 15.592 | 51.484 | 52.707 | 83.772 |
| generated-30000 | regex | Kujo fd | 73.150 | 16.165 | 51.237 | 56.985 | 62.298 |
| generated-30000 | regex | Paired kujo find | 67.973 | 15.919 | 52.054 | 52.374 | 52.819 |
| generated-30000 | regex | Paired Kujo fd | 64.802 | 14.879 | 49.280 | 49.996 | 55.390 |
| generated-30000 | regex | Blood bfd | 70.878 | 17.701 | 52.293 | 53.177 | 60.254 |
| generated-30000 | metadata | kujo find | 141.718 | 86.448 | 53.788 | 55.782 | 55.815 |
| generated-30000 | metadata | Kujo fd | 144.031 | 87.321 | 53.498 | 55.706 | 67.181 |
| generated-30000 | metadata | Paired kujo find | 139.062 | 85.724 | 50.867 | 54.545 | 55.138 |
| generated-30000 | metadata | Paired Kujo fd | 139.851 | 86.712 | 50.029 | 53.139 | 53.254 |
| generated-30000 | metadata | Blood bfd | 143.357 | 87.679 | 54.062 | 55.343 | 56.340 |
| generated-30000 | sorted | kujo find | 88.906 | 25.852 | 58.778 | 62.503 | 63.406 |
| generated-30000 | sorted | Kujo fd | 90.222 | 26.412 | 59.178 | 63.810 | 66.477 |
| generated-30000 | sorted | Paired kujo find | 86.681 | 25.587 | 60.258 | 60.829 | 65.717 |
| generated-30000 | sorted | Paired Kujo fd | 89.755 | 26.012 | 62.628 | 63.743 | 64.661 |
| generated-30000 | sorted | Blood bfd | 85.706 | 26.501 | 59.205 | 59.494 | 63.679 |
| generated-30000 | traversal-only | kujo find | 63.529 | 15.327 | 48.016 | 48.202 | 49.450 |
| generated-30000 | traversal-only | Kujo fd | 62.939 | 15.213 | 46.017 | 47.715 | 48.146 |
| generated-30000 | traversal-only | Paired kujo find | 65.787 | 15.836 | 47.487 | 49.951 | 65.221 |
| generated-30000 | traversal-only | Paired Kujo fd | 61.950 | 14.967 | 46.983 | 47.027 | 48.369 |
| generated-30000 | traversal-only | Blood bfd | 65.552 | 16.781 | 48.438 | 48.771 | 50.076 |
| generated-30000 | first | kujo find | 7.123 | 1.322 | 5.711 | 5.801 | 6.105 |
| generated-30000 | first | Kujo fd | 6.937 | 1.256 | 5.437 | 5.709 | 5.970 |
| generated-30000 | first | Paired kujo find | 7.165 | 1.318 | 5.805 | 5.805 | 5.847 |
| generated-30000 | first | Paired Kujo fd | 6.706 | 1.204 | 5.441 | 5.502 | 5.552 |
| generated-30000 | first | Blood bfd | 8.643 | 1.579 | 6.835 | 7.012 | 7.064 |
| generated-30000 | startup | kujo find | 6.392 | 1.142 | 5.206 | 5.250 | 5.475 |
| generated-30000 | startup | Kujo fd | 6.481 | 1.136 | 5.169 | 5.315 | 5.637 |
| generated-30000 | startup | Paired kujo find | 6.553 | 1.187 | 5.347 | 5.361 | 5.422 |
| generated-30000 | startup | Paired Kujo fd | 6.239 | 1.178 | 4.918 | 5.037 | 5.061 |
| generated-30000 | startup | Blood bfd | 7.836 | 1.435 | 6.325 | 6.333 | 6.438 |
| linux-6.12 | default | kujo find | 502.070 | 95.747 | 403.019 | 406.323 | 425.986 |
| linux-6.12 | default | Kujo fd | 499.586 | 94.402 | 402.351 | 407.061 | 422.244 |
| linux-6.12 | default | Paired kujo find | 499.160 | 94.918 | 402.910 | 405.048 | 410.012 |
| linux-6.12 | default | Paired Kujo fd | 499.678 | 94.372 | 402.401 | 405.306 | 411.122 |
| linux-6.12 | default | Blood bfd | 508.419 | 96.981 | 405.574 | 410.831 | 414.900 |
| linux-6.12 | all | kujo find | 492.594 | 88.484 | 402.273 | 403.581 | 412.801 |
| linux-6.12 | all | Kujo fd | 501.854 | 89.535 | 401.013 | 412.319 | 424.269 |
| linux-6.12 | all | Paired kujo find | 499.185 | 90.368 | 402.908 | 409.806 | 419.212 |
| linux-6.12 | all | Paired Kujo fd | 507.849 | 92.678 | 404.252 | 415.171 | 522.152 |
| linux-6.12 | all | Blood bfd | 500.291 | 93.912 | 404.683 | 407.589 | 421.880 |
| linux-6.12 | extension | kujo find | 522.885 | 89.418 | 412.719 | 433.467 | 537.459 |
| linux-6.12 | extension | Kujo fd | 513.433 | 91.176 | 416.375 | 425.201 | 511.002 |
| linux-6.12 | extension | Paired kujo find | 523.044 | 89.625 | 402.062 | 431.431 | 442.943 |
| linux-6.12 | extension | Paired Kujo fd | 504.814 | 89.698 | 409.873 | 418.915 | 439.185 |
| linux-6.12 | extension | Blood bfd | 510.252 | 89.837 | 405.824 | 422.476 | 447.733 |
| linux-6.12 | regex | kujo find | 499.066 | 88.771 | 404.029 | 410.295 | 422.764 |
| linux-6.12 | regex | Kujo fd | 490.050 | 86.605 | 402.547 | 403.665 | 423.381 |
| linux-6.12 | regex | Paired kujo find | 505.756 | 91.412 | 408.453 | 414.505 | 443.990 |
| linux-6.12 | regex | Paired Kujo fd | 502.703 | 89.897 | 409.834 | 412.806 | 451.818 |
| linux-6.12 | regex | Blood bfd | 531.715 | 98.233 | 401.406 | 432.458 | 445.563 |
| linux-6.12 | metadata | kujo find | 675.111 | 268.154 | 400.438 | 405.833 | 433.672 |
| linux-6.12 | metadata | Kujo fd | 676.056 | 268.253 | 400.482 | 405.744 | 427.554 |
| linux-6.12 | metadata | Paired kujo find | 671.652 | 270.177 | 401.109 | 401.692 | 425.756 |
| linux-6.12 | metadata | Paired Kujo fd | 671.721 | 269.739 | 400.334 | 401.909 | 416.968 |
| linux-6.12 | metadata | Blood bfd | 685.142 | 278.745 | 402.887 | 405.655 | 429.702 |
| linux-6.12 | sorted | kujo find | 521.867 | 109.456 | 409.843 | 413.004 | 433.992 |
| linux-6.12 | sorted | Kujo fd | 522.839 | 109.394 | 410.788 | 413.954 | 433.779 |
| linux-6.12 | sorted | Paired kujo find | 542.651 | 110.768 | 409.029 | 431.517 | 439.356 |
| linux-6.12 | sorted | Paired Kujo fd | 539.671 | 109.720 | 407.678 | 429.951 | 433.636 |
| linux-6.12 | sorted | Blood bfd | 539.117 | 114.086 | 410.126 | 425.031 | 435.958 |
| linux-6.12 | traversal-only | kujo find | 499.599 | 88.963 | 403.364 | 410.636 | 442.433 |
| linux-6.12 | traversal-only | Kujo fd | 494.525 | 87.975 | 400.450 | 406.550 | 426.644 |
| linux-6.12 | traversal-only | Paired kujo find | 495.279 | 88.422 | 401.574 | 406.857 | 431.644 |
| linux-6.12 | traversal-only | Paired Kujo fd | 499.709 | 86.089 | 403.414 | 411.769 | 418.441 |
| linux-6.12 | traversal-only | Blood bfd | 508.777 | 93.864 | 404.064 | 414.913 | 423.594 |
| linux-6.12 | first | kujo find | 7.409 | 1.352 | 6.025 | 6.073 | 6.253 |
| linux-6.12 | first | Kujo fd | 6.860 | 1.302 | 5.495 | 5.610 | 7.771 |
| linux-6.12 | first | Paired kujo find | 7.455 | 1.393 | 5.923 | 6.133 | 6.396 |
| linux-6.12 | first | Paired Kujo fd | 6.984 | 1.326 | 5.590 | 5.677 | 6.712 |
| linux-6.12 | first | Blood bfd | 8.594 | 1.664 | 6.637 | 6.860 | 7.702 |
| linux-6.12 | startup | kujo find | 6.708 | 1.232 | 5.235 | 5.476 | 5.915 |
| linux-6.12 | startup | Kujo fd | 6.497 | 1.177 | 5.226 | 5.309 | 5.433 |
| linux-6.12 | startup | Paired kujo find | 6.622 | 1.255 | 5.226 | 5.407 | 5.542 |
| linux-6.12 | startup | Paired Kujo fd | 6.438 | 1.154 | 5.038 | 5.223 | 5.450 |
| linux-6.12 | startup | Blood bfd | 7.987 | 1.566 | 6.347 | 6.467 | 6.477 |
| kubernetes-v1.32.0 | default | kujo find | 421.880 | 72.528 | 345.747 | 350.869 | 367.130 |
| kubernetes-v1.32.0 | default | Kujo fd | 439.664 | 73.768 | 343.716 | 365.128 | 369.312 |
| kubernetes-v1.32.0 | default | Paired kujo find | 444.349 | 73.303 | 331.974 | 370.737 | 379.013 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 443.885 | 73.267 | 328.786 | 370.902 | 380.165 |
| kubernetes-v1.32.0 | default | Blood bfd | 442.621 | 76.889 | 325.808 | 365.577 | 368.267 |
| kubernetes-v1.32.0 | all | kujo find | 383.394 | 61.640 | 317.983 | 322.318 | 322.628 |
| kubernetes-v1.32.0 | all | Kujo fd | 379.511 | 62.846 | 313.210 | 318.757 | 326.598 |
| kubernetes-v1.32.0 | all | Paired kujo find | 384.602 | 62.121 | 317.161 | 322.481 | 358.763 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 381.999 | 61.681 | 316.768 | 320.699 | 332.814 |
| kubernetes-v1.32.0 | all | Blood bfd | 386.121 | 64.153 | 318.527 | 320.488 | 326.782 |
| kubernetes-v1.32.0 | extension | kujo find | 379.341 | 61.180 | 316.641 | 317.925 | 345.921 |
| kubernetes-v1.32.0 | extension | Kujo fd | 378.474 | 60.885 | 316.123 | 317.837 | 332.667 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 382.131 | 61.383 | 318.467 | 321.745 | 324.917 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 385.842 | 60.776 | 316.971 | 324.149 | 390.357 |
| kubernetes-v1.32.0 | extension | Blood bfd | 384.243 | 62.652 | 320.082 | 321.073 | 328.332 |
| kubernetes-v1.32.0 | regex | kujo find | 389.066 | 62.682 | 320.468 | 326.373 | 354.717 |
| kubernetes-v1.32.0 | regex | Kujo fd | 383.827 | 61.023 | 319.707 | 322.607 | 357.142 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 390.990 | 62.031 | 316.839 | 327.523 | 330.990 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 383.536 | 60.963 | 316.954 | 322.257 | 326.407 |
| kubernetes-v1.32.0 | regex | Blood bfd | 393.406 | 65.180 | 321.918 | 327.709 | 388.389 |
| kubernetes-v1.32.0 | metadata | kujo find | 429.854 | 110.761 | 318.236 | 320.102 | 354.026 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 429.442 | 110.792 | 317.353 | 320.321 | 344.373 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 438.920 | 110.380 | 318.890 | 330.468 | 357.750 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 428.637 | 109.649 | 316.918 | 318.494 | 337.173 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 439.865 | 113.343 | 320.747 | 327.709 | 358.024 |
| kubernetes-v1.32.0 | sorted | kujo find | 429.370 | 73.104 | 348.086 | 358.239 | 369.418 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 436.739 | 74.569 | 336.841 | 361.836 | 366.559 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 437.939 | 75.342 | 359.082 | 362.026 | 376.426 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 428.061 | 74.170 | 332.394 | 355.897 | 369.350 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 430.384 | 76.515 | 347.020 | 356.075 | 367.384 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 388.215 | 61.382 | 320.732 | 326.833 | 332.999 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 393.286 | 62.148 | 321.534 | 330.085 | 342.415 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 387.589 | 62.215 | 319.241 | 325.084 | 331.556 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 387.516 | 62.423 | 319.561 | 324.546 | 329.054 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 389.158 | 63.090 | 320.045 | 326.448 | 331.951 |
| kubernetes-v1.32.0 | first | kujo find | 7.419 | 1.373 | 5.786 | 6.046 | 6.294 |
| kubernetes-v1.32.0 | first | Kujo fd | 6.818 | 1.284 | 5.270 | 5.503 | 5.706 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.376 | 1.386 | 5.622 | 6.060 | 6.244 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 6.795 | 1.337 | 5.269 | 5.456 | 5.526 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.931 | 1.668 | 6.977 | 7.281 | 10.193 |
| kubernetes-v1.32.0 | startup | kujo find | 6.705 | 1.215 | 5.105 | 5.449 | 5.533 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.629 | 1.191 | 5.244 | 5.423 | 5.571 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 6.784 | 1.216 | 5.395 | 5.525 | 5.699 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.338 | 1.197 | 5.086 | 5.161 | 5.257 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.133 | 1.534 | 6.264 | 6.624 | 6.806 |
| generated-wide-16384 | default | kujo find | 388.571 | 54.562 | 77.212 | 334.730 | 340.850 |
| generated-wide-16384 | default | Kujo fd | 393.124 | 55.101 | 334.786 | 337.870 | 340.526 |
| generated-wide-16384 | default | Paired kujo find | 397.522 | 56.480 | 333.433 | 341.042 | 363.452 |
| generated-wide-16384 | default | Paired Kujo fd | 395.632 | 57.256 | 335.324 | 339.639 | 383.689 |
| generated-wide-16384 | default | Blood bfd | 403.089 | 60.175 | 337.445 | 342.914 | 347.828 |
| generated-wide-16384 | all | kujo find | 389.785 | 55.102 | 331.620 | 334.683 | 339.717 |
| generated-wide-16384 | all | Kujo fd | 393.584 | 55.129 | 330.459 | 338.151 | 339.576 |
| generated-wide-16384 | all | Paired kujo find | 390.720 | 55.887 | 331.397 | 334.833 | 343.309 |
| generated-wide-16384 | all | Paired Kujo fd | 391.097 | 56.172 | 331.208 | 336.458 | 337.536 |
| generated-wide-16384 | all | Blood bfd | 392.835 | 56.669 | 332.712 | 335.356 | 342.314 |
| generated-wide-16384 | extension | kujo find | 387.588 | 54.837 | 331.591 | 332.860 | 348.207 |
| generated-wide-16384 | extension | Kujo fd | 390.556 | 55.665 | 333.508 | 334.970 | 343.496 |
| generated-wide-16384 | extension | Paired kujo find | 393.999 | 55.748 | 332.404 | 338.584 | 341.217 |
| generated-wide-16384 | extension | Paired Kujo fd | 388.249 | 54.466 | 331.225 | 332.209 | 340.179 |
| generated-wide-16384 | extension | Blood bfd | 392.117 | 57.323 | 331.839 | 335.767 | 357.354 |
| generated-wide-16384 | traversal-only | kujo find | 396.076 | 54.753 | 331.985 | 340.412 | 350.699 |
| generated-wide-16384 | traversal-only | Kujo fd | 385.756 | 54.168 | 330.942 | 331.588 | 387.118 |
| generated-wide-16384 | traversal-only | Paired kujo find | 424.748 | 55.551 | 331.892 | 369.197 | 407.856 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 459.036 | 59.025 | 341.519 | 398.951 | 403.014 |
| generated-wide-16384 | traversal-only | Blood bfd | 428.426 | 56.164 | 332.857 | 373.046 | 387.131 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.584 | 0.497 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.415 | 0.793 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.679 | 0.712 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.122 | 0.440 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.775 | 0.775 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.173 | 0.162 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.247 | 0.227 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.235 | 0.192 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.213 | 0.189 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.263 | 0.145 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.545 | 0.845 | 2.467 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.508 | 0.883 | 1.028 |
| source | kujo-fd | cold | 8 | 7 | 30 | 2.401 | 1.015 | 2.331 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.647 | 1.001 | 1.867 |
| source | bfd | cold | 8 | 7 | 30 | 1.547 | 0.921 | 1.844 |
| source | kujo | warm | 8 | 7 | 30 | 0.544 | 0.292 | 1.736 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.510 | 0.325 | 1.434 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.479 | 0.380 | 1.644 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.409 | 0.280 | 1.429 |
| source | bfd | warm | 8 | 7 | 30 | 0.435 | 0.278 | 0.979 |
| wide | kujo | cold | 1 | 0 | 8210 | 400.489 | 70.487 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 442.180 | 63.167 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 377.533 | 49.031 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 414.952 | 64.019 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 503.951 | 81.250 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 44.131 | 22.005 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 41.699 | 20.460 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 40.674 | 19.791 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 44.302 | 21.733 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 36.946 | 18.080 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 439.064 | 85.964 | 2.104 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 489.452 | 84.111 | 2.367 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 444.640 | 85.380 | 2.597 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 455.817 | 85.555 | 2.232 |
| wide | bfd | cold | 8 | 7 | 8198 | 487.403 | 82.560 | 5.017 |
| wide | kujo | warm | 8 | 7 | 8210 | 151.463 | 75.916 | 1.909 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 151.610 | 75.306 | 1.694 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 155.521 | 77.815 | 1.723 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 151.527 | 75.082 | 4.755 |
| wide | bfd | warm | 8 | 7 | 8198 | 153.901 | 77.160 | 3.602 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.671 | 3.656 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.663 | 3.649 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.656 | 3.671 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.763 | 3.674 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.680 | 3.585 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.405 | 0.365 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.446 | 0.406 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.166 | 0.288 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.331 | 0.345 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.228 | 0.216 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.553 | 3.630 | 2.518 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.633 | 3.669 | 1.684 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.642 | 3.710 | 2.019 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.600 | 3.658 | 1.984 |
| source-default | bfd | cold | 8 | 7 | 30 | 2.410 | 4.272 | 3.104 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.439 | 0.699 | 1.970 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.548 | 0.731 | 1.235 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.427 | 0.411 | 2.122 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.565 | 0.417 | 1.400 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.479 | 0.357 | 1.341 |
| generated-default | kujo | cold | 1 | 0 | 314 | 16.481 | 11.831 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 20.504 | 14.535 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 19.338 | 13.986 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 20.336 | 14.094 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 15.269 | 12.397 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.562 | 1.101 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.934 | 1.169 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.811 | 1.256 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.496 | 1.050 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 3.360 | 1.284 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.653 | 14.786 | 47.008 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 18.974 | 14.161 | 38.732 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 26.014 | 19.284 | 48.912 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 20.239 | 16.163 | 36.675 |
| generated-default | bfd | cold | 8 | 7 | 314 | 21.110 | 18.134 | 57.710 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.901 | 2.702 | 18.673 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 6.532 | 2.782 | 18.397 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.990 | 2.707 | 17.606 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.907 | 3.176 | 16.974 |
| generated-default | bfd | warm | 8 | 7 | 314 | 6.028 | 2.581 | 16.741 |
