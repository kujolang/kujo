Of 17 previous losses, 15 now win. 2 still lose and 25 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | startup | kujo find | 1 | -0.044431 | 0.015852 | 0.002683 | 0.608000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -1.479941 | 0.178993 | 0.230921 | 2.149000 | -5 | 0 | -976 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | -1.329851 | 0.021021 | 0.098058 | 4.120000 | -13 | 0 | -1848 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -1.142208 | 0.444748 | 0.087869 | 3.018000 | -5 | -1 | -1000 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.422154 | -1.239641 | -1.320698 | 5.568000 | -3 | 1 | -1384 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.937102 | 0.054786 | 0.113280 | 5.523000 | -20 | -1 | -1800 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | -1.121940 | 0.266510 | 0.253710 | 2.679000 | 4 | -1 | -592 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | -1.263113 | 0.282329 | -0.494505 | 6.718000 | -6 | 0 | -984 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -0.368255 | 0.501371 | -0.291395 | 12.259000 | 14 | -2 | -1008 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.852332 | -0.556556 | -0.718920 | 11.744000 | -18 | 3 | -1520 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | -6.822662 | 0.278634 | 0.377961 | 23.672000 | 40 | -7 | -1112 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | -3.947569 | 0.260588 | 0.295815 | 23.242000 | 35 | 2 | -600 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -3.625757 | 0.202015 | 0.881117 | 373.599000 | -191 | -65 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 8 | -2.500057 | 0.871696 | 2.985613 | 36.203000 | -61 | -9 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -8.359846 | 2.877154 | 6.061826 | 97.143000 | -20 | 1 | -2056 |
| Production cold | linux-6.12 | all | kujo find | 1 | -29.339533 | 3.293697 | 5.147643 | 90.161000 | -6 | -1 | -1464 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -16.389859 | 3.216668 | 4.344415 | 90.635000 | -18 | -2 | -1856 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 2.007461 | -1.787259 | -7.575018 | 87.434000 | -4 | 0 | -1184 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 7.094313 | -11.651589 | -2.105780 | 265.105000 | -10 | -1 | -1184 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 1.484119 | -15.015362 | -6.175072 | 262.754000 | -19 | -1 | -1576 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | -15.887186 | 1.727104 | 4.945127 | 110.359000 | -5 | 1 | -1464 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -2.366951 | 0.135545 | -0.584570 | 138.395000 | -42 | -22 | -1112 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | 0.040266 | -0.847531 | -0.687756 | 144.493000 | -59 | -39 | -600 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 17.165414 | -1.932445 | 0.708777 | 61.377000 | -4 | 1 | -1464 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 19.117117 | -1.708425 | 2.365298 | 61.073000 | -13 | 1 | -1856 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -2.911961 | 1.928244 | 0.469434 | 61.256000 | -7 | 0 | -1480 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -1.025766 | 0.226545 | 6.260550 | 108.310000 | -1 | -2 | -1184 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 16.077044 | -6.230652 | 0.327949 | 107.881000 | -8 | -3 | -1576 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 35.558767 | -4.783620 | -8.168284 | 72.097000 | -5 | 0 | -1464 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 12.572759 | -14.092929 | -16.788932 | 69.958000 | -16 | 0 | -1856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -22.362766 | 6.153514 | -0.630603 | 62.619000 | -2 | 0 | -672 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -36.154841 | 3.632279 | -3.062690 | 61.642000 | -11 | 0 | -1088 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 4.697636 | -0.455351 | -0.914895 | 121.956000 | -43 | 10 | 1336 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 2.481257 | -1.145818 | 0.062542 | 122.535000 | -41 | 8 | 560 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -9.266314 | 6.471078 | 13.471570 | 57.744000 | -11 | 0 | -1568 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -18.459019 | 0.799775 | 5.673669 | 56.660000 | -20 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -2.528410 | 9.942311 | 9.680280 | 54.473000 | -6 | 0 | -1464 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 4.605703 | 4.833713 | 1.633350 | 53.082000 | -15 | 0 | -1856 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -13.277364 | 0.339569 | 1.512607 | 52.299000 | -3 | 0 | -1184 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -1.180254 | 0.398973 | 3.267391 | 53.053000 | -11 | 0 | -1088 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 4.405955 | -4.589064 | 0.182686 | 86.119000 | -21 | -1 | -1112 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 1.705404 | -5.737827 | -0.276143 | 85.959000 | -34 | -6 | -1552 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.134 | 2.149 | 8.985 | 9.027 | 9.030 |
| kujo-source | default | Kujo fd | 10.225 | 1.955 | 8.183 | 8.270 | 8.403 |
| kujo-source | default | Paired kujo find | 10.904 | 2.259 | 8.645 | 8.740 | 8.970 |
| kujo-source | default | Paired Kujo fd | 10.387 | 2.067 | 8.320 | 8.326 | 8.383 |
| kujo-source | default | Blood bfd | 10.955 | 2.251 | 8.363 | 8.704 | 8.789 |
| kujo-source | all | kujo find | 8.941 | 1.589 | 6.315 | 7.332 | 7.557 |
| kujo-source | all | Kujo fd | 8.198 | 1.440 | 5.689 | 6.752 | 6.982 |
| kujo-source | all | Paired kujo find | 8.505 | 1.540 | 6.162 | 6.993 | 7.288 |
| kujo-source | all | Paired Kujo fd | 7.242 | 1.403 | 5.759 | 5.839 | 7.047 |
| kujo-source | all | Blood bfd | 9.628 | 1.855 | 6.729 | 7.771 | 7.921 |
| kujo-source | extension | kujo find | 9.318 | 1.564 | 7.452 | 7.754 | 7.900 |
| kujo-source | extension | Kujo fd | 8.439 | 1.423 | 6.874 | 7.004 | 7.086 |
| kujo-source | extension | Paired kujo find | 9.017 | 1.446 | 7.343 | 7.486 | 7.607 |
| kujo-source | extension | Paired Kujo fd | 8.652 | 1.389 | 7.094 | 7.233 | 7.263 |
| kujo-source | extension | Blood bfd | 9.719 | 1.721 | 7.664 | 7.962 | 8.020 |
| kujo-source | regex | kujo find | 8.837 | 1.359 | 7.271 | 7.478 | 7.537 |
| kujo-source | regex | Kujo fd | 8.127 | 1.293 | 6.730 | 6.826 | 6.868 |
| kujo-source | regex | Paired kujo find | 8.820 | 1.402 | 7.387 | 7.470 | 7.499 |
| kujo-source | regex | Paired Kujo fd | 8.310 | 1.284 | 6.975 | 7.011 | 7.089 |
| kujo-source | regex | Blood bfd | 9.583 | 1.769 | 7.763 | 7.847 | 7.895 |
| kujo-source | metadata | kujo find | 9.328 | 1.807 | 7.506 | 7.606 | 7.770 |
| kujo-source | metadata | Kujo fd | 8.696 | 1.646 | 6.994 | 7.037 | 7.054 |
| kujo-source | metadata | Paired kujo find | 9.137 | 1.780 | 7.210 | 7.425 | 7.515 |
| kujo-source | metadata | Paired Kujo fd | 8.873 | 1.688 | 7.137 | 7.181 | 7.185 |
| kujo-source | metadata | Blood bfd | 9.649 | 1.946 | 7.687 | 7.703 | 7.760 |
| kujo-source | sorted | kujo find | 31.896 | 4.259 | 26.474 | 27.637 | 27.767 |
| kujo-source | sorted | Kujo fd | 32.046 | 4.120 | 27.563 | 27.882 | 27.954 |
| kujo-source | sorted | Paired kujo find | 31.786 | 4.357 | 27.149 | 27.429 | 27.599 |
| kujo-source | sorted | Paired Kujo fd | 31.948 | 4.280 | 27.560 | 27.667 | 27.806 |
| kujo-source | sorted | Blood bfd | 32.025 | 4.509 | 27.168 | 27.449 | 27.822 |
| kujo-source | traversal-only | kujo find | 9.436 | 1.548 | 7.732 | 7.878 | 8.088 |
| kujo-source | traversal-only | Kujo fd | 8.762 | 1.433 | 7.293 | 7.336 | 7.359 |
| kujo-source | traversal-only | Paired kujo find | 9.260 | 1.425 | 7.814 | 7.843 | 8.026 |
| kujo-source | traversal-only | Paired Kujo fd | 8.803 | 1.335 | 7.351 | 7.389 | 7.552 |
| kujo-source | traversal-only | Blood bfd | 9.558 | 1.657 | 7.901 | 7.914 | 7.925 |
| kujo-source | first | kujo find | 7.362 | 1.193 | 6.133 | 6.169 | 6.209 |
| kujo-source | first | Kujo fd | 6.702 | 1.138 | 5.371 | 5.564 | 5.603 |
| kujo-source | first | Paired kujo find | 7.470 | 1.182 | 6.215 | 6.288 | 6.374 |
| kujo-source | first | Paired Kujo fd | 6.860 | 1.176 | 5.597 | 5.628 | 5.831 |
| kujo-source | first | Blood bfd | 7.996 | 1.403 | 6.478 | 6.583 | 6.593 |
| kujo-source | startup | kujo find | 6.523 | 1.084 | 5.439 | 5.493 | 5.592 |
| kujo-source | startup | Kujo fd | 6.337 | 1.079 | 5.038 | 5.317 | 5.366 |
| kujo-source | startup | Paired kujo find | 6.831 | 1.163 | 5.668 | 5.693 | 5.728 |
| kujo-source | startup | Paired Kujo fd | 6.538 | 1.119 | 5.358 | 5.406 | 5.514 |
| kujo-source | startup | Blood bfd | 7.552 | 1.409 | 6.143 | 6.164 | 6.222 |
| generated-30000 | default | kujo find | 30.214 | 6.718 | 23.056 | 23.211 | 23.593 |
| generated-30000 | default | Kujo fd | 29.240 | 6.954 | 21.821 | 22.226 | 23.264 |
| generated-30000 | default | Paired kujo find | 30.709 | 7.080 | 23.629 | 23.890 | 23.959 |
| generated-30000 | default | Paired Kujo fd | 30.070 | 6.855 | 23.137 | 23.296 | 23.347 |
| generated-30000 | default | Blood bfd | 29.932 | 6.960 | 22.698 | 22.838 | 23.036 |
| generated-30000 | all | kujo find | 54.672 | 14.490 | 39.499 | 40.182 | 42.646 |
| generated-30000 | all | Kujo fd | 53.718 | 14.366 | 38.018 | 39.352 | 39.974 |
| generated-30000 | all | Paired kujo find | 53.988 | 14.146 | 39.787 | 39.808 | 39.842 |
| generated-30000 | all | Paired Kujo fd | 53.631 | 14.443 | 39.188 | 39.335 | 39.563 |
| generated-30000 | all | Blood bfd | 55.555 | 15.534 | 39.665 | 40.021 | 40.840 |
| generated-30000 | extension | kujo find | 54.579 | 14.303 | 39.782 | 40.302 | 40.867 |
| generated-30000 | extension | Kujo fd | 53.668 | 14.616 | 38.021 | 39.362 | 40.760 |
| generated-30000 | extension | Paired kujo find | 55.128 | 14.560 | 40.293 | 40.568 | 41.277 |
| generated-30000 | extension | Paired Kujo fd | 53.322 | 13.786 | 39.147 | 39.359 | 39.581 |
| generated-30000 | extension | Blood bfd | 55.548 | 15.122 | 39.626 | 40.426 | 40.477 |
| generated-30000 | regex | kujo find | 54.709 | 14.326 | 39.632 | 40.215 | 41.488 |
| generated-30000 | regex | Kujo fd | 53.417 | 13.677 | 37.787 | 39.740 | 41.036 |
| generated-30000 | regex | Paired kujo find | 54.251 | 14.428 | 39.425 | 39.487 | 40.385 |
| generated-30000 | regex | Paired Kujo fd | 54.743 | 14.554 | 39.472 | 40.094 | 40.382 |
| generated-30000 | regex | Blood bfd | 55.659 | 15.506 | 39.615 | 39.684 | 40.609 |
| generated-30000 | metadata | kujo find | 119.552 | 79.614 | 39.611 | 40.274 | 40.343 |
| generated-30000 | metadata | Kujo fd | 116.054 | 77.763 | 37.908 | 38.926 | 39.323 |
| generated-30000 | metadata | Paired kujo find | 119.977 | 79.695 | 40.214 | 40.282 | 40.651 |
| generated-30000 | metadata | Paired Kujo fd | 118.467 | 78.987 | 39.306 | 39.480 | 39.507 |
| generated-30000 | metadata | Blood bfd | 121.378 | 81.487 | 39.605 | 40.094 | 40.152 |
| generated-30000 | sorted | kujo find | 77.370 | 22.819 | 54.045 | 54.551 | 54.580 |
| generated-30000 | sorted | Kujo fd | 77.435 | 22.882 | 53.915 | 54.761 | 59.230 |
| generated-30000 | sorted | Paired kujo find | 77.930 | 23.642 | 54.031 | 54.640 | 55.437 |
| generated-30000 | sorted | Paired Kujo fd | 75.467 | 22.832 | 52.575 | 52.890 | 56.247 |
| generated-30000 | sorted | Blood bfd | 77.804 | 23.966 | 53.068 | 53.981 | 54.231 |
| generated-30000 | traversal-only | kujo find | 54.448 | 13.529 | 40.225 | 40.919 | 41.872 |
| generated-30000 | traversal-only | Kujo fd | 53.259 | 13.576 | 39.182 | 39.683 | 40.018 |
| generated-30000 | traversal-only | Paired kujo find | 54.695 | 14.081 | 40.270 | 40.614 | 40.647 |
| generated-30000 | traversal-only | Paired Kujo fd | 54.113 | 13.733 | 39.924 | 40.127 | 40.485 |
| generated-30000 | traversal-only | Blood bfd | 55.660 | 15.415 | 40.153 | 40.245 | 40.623 |
| generated-30000 | first | kujo find | 7.124 | 1.208 | 5.903 | 5.910 | 5.919 |
| generated-30000 | first | Kujo fd | 6.494 | 1.066 | 5.390 | 5.398 | 5.657 |
| generated-30000 | first | Paired kujo find | 7.110 | 1.088 | 5.930 | 6.037 | 6.047 |
| generated-30000 | first | Paired Kujo fd | 6.540 | 1.037 | 5.467 | 5.498 | 5.586 |
| generated-30000 | first | Blood bfd | 7.799 | 1.378 | 6.414 | 6.471 | 6.516 |
| generated-30000 | startup | kujo find | 6.216 | 1.022 | 5.194 | 5.195 | 5.196 |
| generated-30000 | startup | Kujo fd | 6.054 | 0.971 | 5.039 | 5.083 | 5.107 |
| generated-30000 | startup | Paired kujo find | 6.580 | 0.976 | 5.479 | 5.593 | 5.604 |
| generated-30000 | startup | Paired Kujo fd | 6.165 | 0.998 | 5.119 | 5.167 | 5.301 |
| generated-30000 | startup | Blood bfd | 7.327 | 1.240 | 6.041 | 6.087 | 6.109 |
| linux-6.12 | default | kujo find | 491.063 | 96.263 | 369.662 | 396.578 | 447.983 |
| linux-6.12 | default | Kujo fd | 499.397 | 97.143 | 397.764 | 401.683 | 421.203 |
| linux-6.12 | default | Paired kujo find | 493.585 | 95.207 | 397.441 | 399.623 | 400.139 |
| linux-6.12 | default | Paired Kujo fd | 493.335 | 94.723 | 393.703 | 397.425 | 411.215 |
| linux-6.12 | default | Blood bfd | 496.520 | 96.241 | 393.467 | 398.235 | 403.092 |
| linux-6.12 | all | kujo find | 491.816 | 90.161 | 395.965 | 401.655 | 407.621 |
| linux-6.12 | all | Kujo fd | 491.739 | 90.635 | 391.431 | 401.104 | 427.416 |
| linux-6.12 | all | Paired kujo find | 486.669 | 88.941 | 393.300 | 397.728 | 467.694 |
| linux-6.12 | all | Paired Kujo fd | 487.395 | 89.532 | 395.359 | 397.863 | 461.026 |
| linux-6.12 | all | Blood bfd | 488.523 | 92.401 | 391.189 | 396.122 | 409.421 |
| linux-6.12 | extension | kujo find | 488.197 | 87.434 | 394.975 | 400.848 | 402.778 |
| linux-6.12 | extension | Kujo fd | 482.507 | 84.982 | 390.340 | 397.525 | 408.767 |
| linux-6.12 | extension | Paired kujo find | 495.772 | 89.127 | 395.786 | 406.645 | 437.089 |
| linux-6.12 | extension | Paired Kujo fd | 480.303 | 86.653 | 392.009 | 396.008 | 480.651 |
| linux-6.12 | extension | Blood bfd | 489.984 | 89.131 | 389.386 | 400.853 | 459.709 |
| linux-6.12 | regex | kujo find | 491.148 | 88.886 | 392.635 | 402.455 | 405.609 |
| linux-6.12 | regex | Kujo fd | 490.862 | 88.179 | 390.493 | 402.683 | 405.731 |
| linux-6.12 | regex | Paired kujo find | 486.860 | 87.555 | 392.756 | 399.305 | 422.286 |
| linux-6.12 | regex | Paired Kujo fd | 486.184 | 87.317 | 397.819 | 399.944 | 402.442 |
| linux-6.12 | regex | Blood bfd | 497.085 | 94.875 | 395.720 | 402.210 | 403.348 |
| linux-6.12 | metadata | kujo find | 658.779 | 265.105 | 392.039 | 393.674 | 398.651 |
| linux-6.12 | metadata | Kujo fd | 655.415 | 262.754 | 392.151 | 393.419 | 395.960 |
| linux-6.12 | metadata | Paired kujo find | 660.885 | 265.069 | 391.806 | 394.727 | 396.176 |
| linux-6.12 | metadata | Paired Kujo fd | 661.590 | 265.504 | 391.680 | 395.585 | 398.877 |
| linux-6.12 | metadata | Blood bfd | 670.431 | 275.038 | 392.370 | 393.631 | 395.582 |
| linux-6.12 | sorted | kujo find | 525.274 | 110.359 | 408.329 | 414.915 | 422.296 |
| linux-6.12 | sorted | Kujo fd | 522.032 | 109.274 | 405.988 | 412.918 | 427.061 |
| linux-6.12 | sorted | Paired kujo find | 520.329 | 109.461 | 401.870 | 410.868 | 423.720 |
| linux-6.12 | sorted | Paired Kujo fd | 518.847 | 107.487 | 405.125 | 411.360 | 431.317 |
| linux-6.12 | sorted | Blood bfd | 523.547 | 113.180 | 406.200 | 410.707 | 416.687 |
| linux-6.12 | traversal-only | kujo find | 489.483 | 87.656 | 394.108 | 401.827 | 407.107 |
| linux-6.12 | traversal-only | Kujo fd | 488.264 | 87.246 | 396.760 | 400.685 | 406.281 |
| linux-6.12 | traversal-only | Paired kujo find | 486.148 | 86.242 | 395.383 | 399.906 | 408.547 |
| linux-6.12 | traversal-only | Paired Kujo fd | 479.754 | 84.302 | 391.929 | 395.437 | 403.748 |
| linux-6.12 | traversal-only | Blood bfd | 494.881 | 92.276 | 401.256 | 402.990 | 409.295 |
| linux-6.12 | first | kujo find | 7.496 | 1.348 | 5.890 | 6.148 | 7.990 |
| linux-6.12 | first | Kujo fd | 6.624 | 1.158 | 5.364 | 5.465 | 5.479 |
| linux-6.12 | first | Paired kujo find | 7.374 | 1.304 | 5.975 | 6.056 | 6.078 |
| linux-6.12 | first | Paired Kujo fd | 6.947 | 1.224 | 5.573 | 5.720 | 5.840 |
| linux-6.12 | first | Blood bfd | 8.005 | 1.536 | 6.429 | 6.509 | 6.524 |
| linux-6.12 | startup | kujo find | 6.443 | 1.133 | 5.233 | 5.328 | 5.664 |
| linux-6.12 | startup | Kujo fd | 6.205 | 1.085 | 4.984 | 5.116 | 5.330 |
| linux-6.12 | startup | Paired kujo find | 6.811 | 1.186 | 5.613 | 5.659 | 5.684 |
| linux-6.12 | startup | Paired Kujo fd | 6.441 | 1.089 | 5.232 | 5.348 | 5.408 |
| linux-6.12 | startup | Blood bfd | 7.676 | 1.388 | 6.103 | 6.245 | 6.393 |
| kubernetes-v1.32.0 | default | kujo find | 442.727 | 76.719 | 322.810 | 366.008 | 386.781 |
| kubernetes-v1.32.0 | default | Kujo fd | 446.543 | 77.061 | 320.238 | 369.482 | 373.795 |
| kubernetes-v1.32.0 | default | Paired kujo find | 457.672 | 77.348 | 320.637 | 376.098 | 397.021 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 452.420 | 77.225 | 319.997 | 371.775 | 378.917 |
| kubernetes-v1.32.0 | default | Blood bfd | 449.672 | 77.082 | 319.476 | 372.590 | 396.182 |
| kubernetes-v1.32.0 | all | kujo find | 374.141 | 61.377 | 311.302 | 312.995 | 318.087 |
| kubernetes-v1.32.0 | all | Kujo fd | 374.365 | 61.073 | 310.214 | 311.994 | 330.316 |
| kubernetes-v1.32.0 | all | Paired kujo find | 373.432 | 60.140 | 312.775 | 312.995 | 322.090 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 372.000 | 59.753 | 310.547 | 312.247 | 316.905 |
| kubernetes-v1.32.0 | all | Blood bfd | 376.074 | 63.073 | 311.481 | 312.486 | 319.234 |
| kubernetes-v1.32.0 | extension | kujo find | 374.121 | 59.490 | 311.417 | 314.631 | 327.720 |
| kubernetes-v1.32.0 | extension | Kujo fd | 374.175 | 58.444 | 310.575 | 315.731 | 330.199 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 371.854 | 59.563 | 311.401 | 312.056 | 316.847 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 376.385 | 59.085 | 312.127 | 317.804 | 319.296 |
| kubernetes-v1.32.0 | extension | Blood bfd | 376.488 | 59.696 | 311.570 | 316.073 | 316.882 |
| kubernetes-v1.32.0 | regex | kujo find | 374.080 | 61.256 | 312.059 | 312.859 | 313.392 |
| kubernetes-v1.32.0 | regex | Kujo fd | 371.874 | 59.508 | 310.025 | 310.959 | 312.721 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 373.611 | 60.072 | 311.235 | 313.539 | 318.681 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 374.486 | 59.662 | 311.181 | 314.678 | 320.068 |
| kubernetes-v1.32.0 | regex | Blood bfd | 372.152 | 60.326 | 310.801 | 312.003 | 314.113 |
| kubernetes-v1.32.0 | metadata | kujo find | 425.452 | 108.310 | 313.550 | 314.869 | 317.828 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 418.995 | 107.881 | 310.746 | 312.568 | 314.732 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 419.191 | 106.468 | 311.900 | 312.626 | 316.103 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 418.667 | 106.764 | 311.639 | 312.258 | 316.004 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 425.225 | 111.171 | 312.811 | 314.054 | 315.551 |
| kubernetes-v1.32.0 | sorted | kujo find | 403.458 | 72.097 | 322.599 | 331.361 | 344.296 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 394.148 | 69.958 | 319.368 | 321.200 | 344.003 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 411.626 | 69.964 | 332.707 | 340.390 | 343.344 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 410.937 | 71.567 | 324.078 | 339.935 | 348.020 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 408.241 | 73.955 | 326.415 | 336.205 | 342.445 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 382.513 | 62.619 | 313.915 | 319.878 | 323.188 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 379.992 | 61.642 | 311.252 | 318.350 | 343.033 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 383.143 | 61.287 | 312.493 | 321.856 | 324.175 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 383.054 | 62.715 | 314.578 | 319.621 | 377.846 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 376.359 | 61.935 | 313.446 | 314.424 | 319.761 |
| kubernetes-v1.32.0 | first | kujo find | 7.659 | 1.284 | 6.177 | 6.408 | 7.373 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.167 | 1.161 | 5.806 | 6.006 | 6.110 |
| kubernetes-v1.32.0 | first | Paired kujo find | 7.693 | 1.293 | 6.295 | 6.394 | 6.610 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.216 | 1.226 | 5.745 | 6.017 | 6.186 |
| kubernetes-v1.32.0 | first | Blood bfd | 8.631 | 1.542 | 6.845 | 7.132 | 7.385 |
| kubernetes-v1.32.0 | startup | kujo find | 6.978 | 1.131 | 5.606 | 5.817 | 6.352 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.522 | 1.048 | 5.474 | 5.499 | 5.652 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.100 | 1.183 | 5.840 | 5.917 | 6.072 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.752 | 1.148 | 5.423 | 5.506 | 5.813 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.101 | 1.411 | 6.619 | 6.684 | 6.707 |
| generated-wide-16384 | default | kujo find | 403.745 | 57.744 | 69.086 | 344.733 | 370.795 |
| generated-wide-16384 | default | Kujo fd | 398.074 | 56.660 | 331.320 | 341.414 | 377.974 |
| generated-wide-16384 | default | Paired kujo find | 390.274 | 56.934 | 333.141 | 335.373 | 374.833 |
| generated-wide-16384 | default | Paired Kujo fd | 392.400 | 56.965 | 334.101 | 336.082 | 341.596 |
| generated-wide-16384 | default | Blood bfd | 397.274 | 58.852 | 336.274 | 339.421 | 368.937 |
| generated-wide-16384 | all | kujo find | 395.140 | 54.473 | 331.680 | 339.883 | 368.604 |
| generated-wide-16384 | all | Kujo fd | 390.031 | 53.082 | 331.018 | 336.949 | 339.780 |
| generated-wide-16384 | all | Paired kujo find | 385.459 | 52.199 | 331.377 | 333.351 | 338.594 |
| generated-wide-16384 | all | Paired Kujo fd | 388.398 | 53.100 | 330.660 | 335.078 | 336.427 |
| generated-wide-16384 | all | Blood bfd | 385.197 | 53.583 | 330.891 | 332.108 | 345.072 |
| generated-wide-16384 | extension | kujo find | 386.453 | 52.299 | 333.118 | 335.059 | 341.549 |
| generated-wide-16384 | extension | Kujo fd | 383.303 | 51.734 | 330.839 | 332.156 | 338.316 |
| generated-wide-16384 | extension | Paired kujo find | 384.940 | 52.621 | 331.286 | 332.319 | 339.391 |
| generated-wide-16384 | extension | Paired Kujo fd | 382.312 | 51.254 | 330.320 | 331.372 | 335.278 |
| generated-wide-16384 | extension | Blood bfd | 386.113 | 53.374 | 331.098 | 331.887 | 338.135 |
| generated-wide-16384 | traversal-only | kujo find | 384.602 | 52.246 | 331.867 | 331.939 | 341.139 |
| generated-wide-16384 | traversal-only | Kujo fd | 386.535 | 53.053 | 331.726 | 333.482 | 336.736 |
| generated-wide-16384 | traversal-only | Paired kujo find | 385.341 | 53.033 | 331.473 | 332.533 | 337.834 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 383.268 | 51.973 | 330.876 | 332.414 | 334.900 |
| generated-wide-16384 | traversal-only | Blood bfd | 386.136 | 54.213 | 331.041 | 331.847 | 340.887 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.596 | 0.377 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.960 | 0.648 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.776 | 0.567 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.469 | 0.287 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.697 | 0.491 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.163 | 0.100 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.174 | 0.152 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.190 | 0.174 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.214 | 0.208 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.202 | 0.156 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.781 | 0.454 | 2.126 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.832 | 0.562 | 1.970 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.823 | 0.581 | 2.323 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.789 | 0.461 | 1.836 |
| source | bfd | cold | 8 | 7 | 30 | 1.834 | 0.656 | 2.885 |
| source | kujo | warm | 8 | 7 | 30 | 0.393 | 0.296 | 1.259 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.415 | 0.281 | 1.529 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.507 | 0.301 | 1.230 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.512 | 0.304 | 1.160 |
| source | bfd | warm | 8 | 7 | 30 | 0.464 | 0.234 | 1.474 |
| wide | kujo | cold | 1 | 0 | 8210 | 362.431 | 50.940 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 428.606 | 87.528 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 362.505 | 52.144 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 402.495 | 73.381 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 436.884 | 88.804 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 40.895 | 20.123 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 41.458 | 20.729 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 39.008 | 19.156 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 41.864 | 20.718 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 37.648 | 18.855 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 435.996 | 82.839 | 2.439 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 432.639 | 80.847 | 2.012 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 431.953 | 81.622 | 1.970 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 429.639 | 81.597 | 2.338 |
| wide | bfd | cold | 8 | 7 | 8198 | 432.120 | 82.569 | 2.514 |
| wide | kujo | warm | 8 | 7 | 8210 | 146.759 | 72.932 | 1.930 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 144.985 | 72.252 | 2.290 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 146.257 | 73.356 | 1.337 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 142.810 | 71.875 | 1.695 |
| wide | bfd | warm | 8 | 7 | 8198 | 144.819 | 71.722 | 2.820 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.486 | 2.726 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.864 | 3.370 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.748 | 3.163 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.146 | 3.381 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.250 | 3.643 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.263 | 0.315 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.235 | 0.360 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.196 | 0.279 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.221 | 0.331 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.212 | 0.204 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.854 | 3.223 | 1.679 |
| source-default | baseline-kujo | cold | 8 | 7 | 30 | 1.872 | 3.225 | 1.723 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 2.021 | 3.428 | 1.806 |
| source-default | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.862 | 3.285 | 1.709 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.841 | 3.117 | 2.891 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.425 | 0.425 | 1.155 |
| source-default | baseline-kujo | warm | 8 | 7 | 30 | 0.559 | 0.401 | 1.640 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.529 | 0.428 | 1.404 |
| source-default | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.511 | 0.482 | 1.619 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.487 | 0.365 | 1.765 |
| generated-default | kujo | cold | 1 | 0 | 314 | 12.665 | 9.752 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 18.001 | 12.785 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 16.901 | 12.279 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 19.132 | 13.197 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 15.287 | 11.291 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.502 | 1.038 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.335 | 0.952 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.381 | 1.017 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.417 | 0.984 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.571 | 0.922 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 17.197 | 14.694 | 38.347 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 18.114 | 13.587 | 38.564 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 17.137 | 15.271 | 38.704 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 17.565 | 13.677 | 37.586 |
| generated-default | bfd | cold | 8 | 7 | 314 | 17.096 | 14.570 | 41.662 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.866 | 2.552 | 17.596 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.691 | 2.590 | 18.032 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.967 | 2.647 | 17.596 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.639 | 2.653 | 17.859 |
| generated-default | bfd | warm | 8 | 7 | 314 | 5.811 | 2.488 | 15.602 |
