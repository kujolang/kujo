Of 36 previous losses, 30 now win. 6 still lose and 14 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | generated-30000 | first | kujo find | 8 | -0.106471 | 0.012238 | 0.052519 | 0.601000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.163147 | -0.705851 | -0.056995 | 1.809000 | -8 | 0 | -984 |
| Synthetic cold | kujo-source | all | kujo find | 1 | 0.046410 | -0.555878 | 0.711957 | 1.383000 | -7 | 0 | -1408 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -1.662861 | 0.269742 | 0.248132 | 4.300000 | -7 | 0 | -1408 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.072218 | -0.271623 | -0.603006 | 3.016000 | -8 | -4 | -1016 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -0.038769 | 0.143792 | 0.029139 | 5.601000 | -6 | -4 | -1336 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | 4.636637 | -3.129056 | -0.734848 | 14.963000 | -9 | 0 | -1432 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -2.289995 | 0.613870 | 1.025470 | 24.185000 | -7 | 0 | -1416 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -6.087726 | 0.454639 | 1.581137 | 24.307000 | -11 | 0 | -1864 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.084298 | -0.028210 | -0.166925 | 11.547000 | -3 | -11 | -1016 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | 0.614844 | -0.885423 | 0.078554 | 23.002000 | 18 | -3 | -1560 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 1.241028 | -0.294540 | -0.098020 | 22.588000 | 66 | -5 | -568 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -25.351837 | 0.582669 | 120.009582 | 374.308000 | -126 | -50 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 9.540089 | -25.173706 | -20.819790 | 88.961000 | -15 | 0 | -1584 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.662996 | -4.332056 | -1.634126 | 96.374000 | -17 | 0 | -2056 |
| Production cold | linux-6.12 | all | kujo find | 1 | -28.414136 | 0.490006 | -10.460553 | 85.986000 | -8 | 0 | -1416 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -39.045203 | 7.622679 | 3.874294 | 87.115000 | -12 | 0 | -1864 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -22.760925 | 6.042938 | 5.123192 | 86.158000 | -9 | 0 | -1168 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 3.198743 | 15.597781 | 13.680307 | 87.241000 | -11 | 0 | -1616 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 12.524530 | -8.571486 | -5.741451 | 84.168000 | -9 | 0 | -1424 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 19.967983 | 0.021252 | 8.523592 | 88.932000 | -12 | 0 | -1880 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 7.396717 | -3.909233 | -1.869239 | 89.456000 | -3 | 0 | -640 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -2.313308 | 6.591953 | 12.436454 | 91.944000 | -8 | 0 | -1096 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 7.026706 | -4.491599 | -0.088456 | 142.480000 | -55 | -2 | -2080 |
| Production cold | linux-6.12 | all | kujo find | 8 | 2.178110 | -2.098011 | 0.307912 | 135.464000 | -50 | -15 | -1344 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 9.334334 | -2.507310 | -0.362488 | 132.753000 | -55 | -15 | -1096 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | 20.242181 | -2.574224 | 0.117988 | 132.765000 | -51 | -16 | -1568 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | 0.426987 | -1.672240 | 0.594043 | 133.634000 | -37 | -20 | -1048 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 2.545537 | 4.972867 | -1.199894 | 77.289000 | 6 | 0 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -12.694831 | 5.338128 | 1.406020 | 76.631000 | 3 | 0 | 568 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 2.695289 | -8.680197 | 7.506382 | 61.237000 | -8 | 0 | -1416 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 16.651862 | -9.747192 | 0.031129 | 60.203000 | -10 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 9.153298 | 4.263175 | 17.144705 | 61.412000 | -10 | 0 | -1608 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -2.584545 | 0.089577 | 9.549384 | 110.230000 | -5 | 0 | -1136 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 19.063272 | -8.627277 | -1.599275 | 69.536000 | -12 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 21.319733 | -7.756398 | 8.027633 | 63.051000 | -8 | 0 | -1096 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 26.090113 | 1.905602 | 0.596108 | 118.736000 | -7 | -11 | 1336 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 17.529590 | 0.396521 | -0.517991 | 118.354000 | -15 | 5 | 544 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 3.720713 | -2.019454 | 0.099351 | 96.645000 | -24 | 2 | -1088 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 2.261553 | -2.679187 | -0.114919 | 95.717000 | -23 | -5 | -1560 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 7.482391 | -2.671148 | -0.220690 | 95.272000 | -25 | 0 | -1360 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 0.002970 | -2.152517 | 0.758012 | 95.114000 | -25 | -6 | -1832 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 6.878364 | -1.610416 | 0.221082 | 171.206000 | -27 | -20 | -1064 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 15.215686 | -2.515711 | -0.034688 | 172.527000 | -25 | -12 | -1536 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.214564 | -1.549618 | -0.328209 | 106.314000 | -51 | -10 | -1344 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 3.900818 | -1.894880 | -0.314082 | 106.311000 | -50 | -1 | -1816 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 0.936420 | -1.267038 | -0.233277 | 96.084000 | -28 | -5 | -568 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 1.545964 | -1.457696 | 0.534473 | 94.900000 | -35 | 3 | -1048 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -6.425679 | 0.101981 | 7.819515 | 49.468000 | -16 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -5.455917 | 0.421783 | 2.887962 | 49.781000 | -3 | 0 | -640 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 11.135 | 1.809 | 9.177 | 9.326 | 9.642 |
| kujo-source | default | Kujo fd | 10.854 | 1.878 | 8.863 | 8.976 | 9.221 |
| kujo-source | default | Paired kujo find | 11.192 | 1.880 | 9.051 | 9.362 | 9.379 |
| kujo-source | default | Paired Kujo fd | 11.198 | 1.842 | 8.760 | 9.329 | 9.389 |
| kujo-source | default | Blood bfd | 11.841 | 2.064 | 9.777 | 9.804 | 10.045 |
| kujo-source | all | kujo find | 9.004 | 1.383 | 6.504 | 7.615 | 7.677 |
| kujo-source | all | Kujo fd | 8.717 | 1.372 | 6.029 | 7.345 | 7.594 |
| kujo-source | all | Paired kujo find | 8.292 | 1.417 | 6.550 | 6.875 | 7.698 |
| kujo-source | all | Paired Kujo fd | 7.602 | 1.355 | 6.055 | 6.186 | 7.375 |
| kujo-source | all | Blood bfd | 9.560 | 1.697 | 7.383 | 7.824 | 8.709 |
| kujo-source | extension | kujo find | 9.381 | 1.412 | 7.795 | 7.854 | 8.300 |
| kujo-source | extension | Kujo fd | 8.886 | 1.387 | 7.441 | 7.499 | 7.509 |
| kujo-source | extension | Paired kujo find | 9.472 | 1.448 | 7.972 | 8.007 | 8.412 |
| kujo-source | extension | Paired Kujo fd | 8.829 | 1.348 | 7.368 | 7.458 | 7.702 |
| kujo-source | extension | Blood bfd | 10.592 | 1.620 | 8.740 | 8.933 | 9.129 |
| kujo-source | regex | kujo find | 9.035 | 1.438 | 7.597 | 7.633 | 7.666 |
| kujo-source | regex | Kujo fd | 8.570 | 1.296 | 7.214 | 7.283 | 7.289 |
| kujo-source | regex | Paired kujo find | 9.222 | 1.388 | 7.797 | 7.828 | 7.945 |
| kujo-source | regex | Paired Kujo fd | 8.612 | 1.316 | 7.259 | 7.344 | 7.358 |
| kujo-source | regex | Blood bfd | 10.456 | 1.694 | 8.722 | 8.772 | 8.872 |
| kujo-source | metadata | kujo find | 9.506 | 1.689 | 7.620 | 7.835 | 7.951 |
| kujo-source | metadata | Kujo fd | 9.160 | 1.682 | 7.349 | 7.441 | 7.526 |
| kujo-source | metadata | Paired kujo find | 9.621 | 1.776 | 7.845 | 7.931 | 8.072 |
| kujo-source | metadata | Paired Kujo fd | 9.105 | 1.671 | 7.320 | 7.434 | 7.603 |
| kujo-source | metadata | Blood bfd | 10.368 | 1.932 | 8.364 | 8.452 | 8.460 |
| kujo-source | sorted | kujo find | 31.626 | 4.300 | 27.085 | 27.362 | 27.509 |
| kujo-source | sorted | Kujo fd | 31.131 | 4.058 | 26.273 | 27.076 | 27.480 |
| kujo-source | sorted | Paired kujo find | 31.378 | 4.271 | 26.999 | 27.187 | 27.380 |
| kujo-source | sorted | Paired Kujo fd | 31.709 | 4.211 | 27.482 | 27.487 | 27.568 |
| kujo-source | sorted | Blood bfd | 31.356 | 4.456 | 26.785 | 26.871 | 27.397 |
| kujo-source | traversal-only | kujo find | 9.651 | 1.469 | 8.143 | 8.182 | 8.334 |
| kujo-source | traversal-only | Kujo fd | 9.273 | 1.343 | 7.842 | 7.930 | 7.934 |
| kujo-source | traversal-only | Paired kujo find | 9.869 | 1.440 | 8.310 | 8.429 | 8.458 |
| kujo-source | traversal-only | Paired Kujo fd | 9.058 | 1.372 | 7.682 | 7.686 | 7.782 |
| kujo-source | traversal-only | Blood bfd | 10.359 | 1.626 | 8.723 | 8.733 | 8.757 |
| kujo-source | first | kujo find | 7.688 | 1.174 | 6.437 | 6.523 | 6.533 |
| kujo-source | first | Kujo fd | 7.408 | 1.088 | 6.253 | 6.305 | 6.455 |
| kujo-source | first | Paired kujo find | 7.855 | 1.144 | 6.635 | 6.651 | 6.713 |
| kujo-source | first | Paired Kujo fd | 7.473 | 1.132 | 6.174 | 6.341 | 6.412 |
| kujo-source | first | Blood bfd | 8.815 | 1.360 | 7.278 | 7.455 | 7.587 |
| kujo-source | startup | kujo find | 6.821 | 1.020 | 5.763 | 5.815 | 5.823 |
| kujo-source | startup | Kujo fd | 6.708 | 1.020 | 5.651 | 5.688 | 5.729 |
| kujo-source | startup | Paired kujo find | 6.896 | 1.037 | 5.816 | 5.829 | 5.873 |
| kujo-source | startup | Paired Kujo fd | 6.671 | 1.020 | 5.601 | 5.659 | 5.673 |
| kujo-source | startup | Blood bfd | 8.360 | 1.209 | 6.855 | 7.062 | 7.151 |
| generated-30000 | default | kujo find | 32.231 | 6.786 | 25.231 | 25.299 | 25.507 |
| generated-30000 | default | Kujo fd | 32.092 | 7.024 | 24.925 | 25.073 | 25.372 |
| generated-30000 | default | Paired kujo find | 32.391 | 6.868 | 25.304 | 25.439 | 25.703 |
| generated-30000 | default | Paired Kujo fd | 31.895 | 6.791 | 25.003 | 25.104 | 25.422 |
| generated-30000 | default | Blood bfd | 33.084 | 7.121 | 25.648 | 25.756 | 25.963 |
| generated-30000 | all | kujo find | 64.883 | 14.575 | 50.003 | 50.308 | 50.880 |
| generated-30000 | all | Kujo fd | 64.153 | 14.440 | 49.619 | 49.636 | 49.713 |
| generated-30000 | all | Paired kujo find | 65.242 | 14.898 | 50.130 | 50.297 | 50.411 |
| generated-30000 | all | Paired Kujo fd | 64.482 | 14.644 | 49.593 | 49.657 | 49.910 |
| generated-30000 | all | Blood bfd | 66.984 | 15.899 | 50.568 | 51.054 | 51.711 |
| generated-30000 | extension | kujo find | 64.857 | 14.624 | 49.963 | 50.164 | 50.353 |
| generated-30000 | extension | Kujo fd | 65.032 | 14.965 | 50.062 | 50.067 | 51.473 |
| generated-30000 | extension | Paired kujo find | 64.566 | 14.174 | 50.362 | 50.392 | 51.453 |
| generated-30000 | extension | Paired Kujo fd | 63.656 | 13.744 | 49.817 | 49.936 | 50.585 |
| generated-30000 | extension | Blood bfd | 65.488 | 14.453 | 50.636 | 50.798 | 51.035 |
| generated-30000 | regex | kujo find | 65.250 | 14.963 | 50.208 | 50.243 | 51.419 |
| generated-30000 | regex | Kujo fd | 67.197 | 15.392 | 49.398 | 51.795 | 52.196 |
| generated-30000 | regex | Paired kujo find | 65.985 | 15.062 | 49.661 | 50.923 | 51.506 |
| generated-30000 | regex | Paired Kujo fd | 66.836 | 15.588 | 49.754 | 51.248 | 53.260 |
| generated-30000 | regex | Blood bfd | 68.379 | 16.345 | 51.304 | 52.034 | 54.207 |
| generated-30000 | metadata | kujo find | 128.556 | 77.790 | 50.695 | 50.865 | 51.098 |
| generated-30000 | metadata | Kujo fd | 128.645 | 78.760 | 49.885 | 50.110 | 50.797 |
| generated-30000 | metadata | Paired kujo find | 129.489 | 78.799 | 50.367 | 50.558 | 50.690 |
| generated-30000 | metadata | Paired Kujo fd | 128.084 | 77.796 | 49.939 | 50.361 | 51.034 |
| generated-30000 | metadata | Blood bfd | 132.106 | 81.097 | 50.544 | 51.009 | 51.368 |
| generated-30000 | sorted | kujo find | 89.600 | 24.185 | 64.780 | 65.415 | 65.538 |
| generated-30000 | sorted | Kujo fd | 89.441 | 24.307 | 64.121 | 65.134 | 66.328 |
| generated-30000 | sorted | Paired kujo find | 88.575 | 23.728 | 62.128 | 64.847 | 67.251 |
| generated-30000 | sorted | Paired Kujo fd | 87.860 | 22.956 | 62.039 | 64.904 | 69.653 |
| generated-30000 | sorted | Blood bfd | 88.986 | 24.747 | 62.481 | 64.239 | 65.427 |
| generated-30000 | traversal-only | kujo find | 66.245 | 14.329 | 51.266 | 51.767 | 51.916 |
| generated-30000 | traversal-only | Kujo fd | 65.551 | 14.180 | 51.056 | 51.377 | 51.420 |
| generated-30000 | traversal-only | Paired kujo find | 65.169 | 13.942 | 50.957 | 51.424 | 54.435 |
| generated-30000 | traversal-only | Paired Kujo fd | 66.453 | 14.513 | 50.347 | 51.940 | 54.195 |
| generated-30000 | traversal-only | Blood bfd | 67.799 | 15.403 | 51.202 | 52.396 | 52.880 |
| generated-30000 | first | kujo find | 7.984 | 1.169 | 6.614 | 6.759 | 6.815 |
| generated-30000 | first | Kujo fd | 7.429 | 1.112 | 6.147 | 6.317 | 6.352 |
| generated-30000 | first | Paired kujo find | 7.929 | 1.172 | 6.610 | 6.757 | 6.835 |
| generated-30000 | first | Paired Kujo fd | 7.333 | 1.074 | 6.202 | 6.243 | 6.698 |
| generated-30000 | first | Blood bfd | 9.130 | 1.400 | 7.699 | 7.706 | 7.744 |
| generated-30000 | startup | kujo find | 6.858 | 1.029 | 5.781 | 5.828 | 5.946 |
| generated-30000 | startup | Kujo fd | 6.664 | 0.988 | 5.542 | 5.657 | 5.729 |
| generated-30000 | startup | Paired kujo find | 6.823 | 1.064 | 5.734 | 5.765 | 5.953 |
| generated-30000 | startup | Paired Kujo fd | 6.797 | 1.020 | 5.636 | 5.785 | 5.795 |
| generated-30000 | startup | Blood bfd | 8.374 | 1.270 | 7.001 | 7.090 | 7.104 |
| linux-6.12 | default | kujo find | 610.772 | 88.961 | 500.642 | 521.811 | 535.248 |
| linux-6.12 | default | Kujo fd | 631.614 | 96.374 | 517.721 | 533.929 | 537.147 |
| linux-6.12 | default | Paired kujo find | 631.592 | 96.050 | 519.681 | 534.980 | 537.139 |
| linux-6.12 | default | Paired Kujo fd | 633.248 | 97.134 | 528.863 | 536.114 | 541.436 |
| linux-6.12 | default | Blood bfd | 635.946 | 99.106 | 520.227 | 536.653 | 544.768 |
| linux-6.12 | all | kujo find | 606.140 | 85.986 | 517.822 | 520.154 | 523.507 |
| linux-6.12 | all | Kujo fd | 613.273 | 87.115 | 517.318 | 523.498 | 528.304 |
| linux-6.12 | all | Paired kujo find | 616.601 | 90.561 | 517.423 | 526.040 | 531.766 |
| linux-6.12 | all | Paired Kujo fd | 609.398 | 86.659 | 518.074 | 523.645 | 529.799 |
| linux-6.12 | all | Blood bfd | 605.650 | 88.560 | 514.493 | 517.090 | 536.160 |
| linux-6.12 | extension | kujo find | 609.444 | 86.158 | 518.266 | 522.779 | 530.315 |
| linux-6.12 | extension | Kujo fd | 618.999 | 87.241 | 519.013 | 531.758 | 536.631 |
| linux-6.12 | extension | Paired kujo find | 604.320 | 84.213 | 518.201 | 520.544 | 532.790 |
| linux-6.12 | extension | Paired Kujo fd | 605.318 | 83.826 | 518.800 | 520.948 | 544.436 |
| linux-6.12 | extension | Blood bfd | 603.401 | 84.692 | 514.773 | 518.545 | 521.052 |
| linux-6.12 | regex | kujo find | 610.029 | 84.168 | 521.022 | 525.861 | 535.410 |
| linux-6.12 | regex | Kujo fd | 618.622 | 88.932 | 519.709 | 530.480 | 535.966 |
| linux-6.12 | regex | Paired kujo find | 615.771 | 87.250 | 523.599 | 528.521 | 534.454 |
| linux-6.12 | regex | Paired Kujo fd | 610.098 | 83.517 | 518.291 | 524.890 | 530.143 |
| linux-6.12 | regex | Blood bfd | 618.601 | 90.927 | 521.349 | 529.212 | 536.591 |
| linux-6.12 | metadata | kujo find | 774.116 | 253.929 | 516.347 | 520.647 | 528.587 |
| linux-6.12 | metadata | Kujo fd | 780.764 | 255.894 | 518.346 | 521.474 | 533.285 |
| linux-6.12 | metadata | Paired kujo find | 781.494 | 255.599 | 518.093 | 526.677 | 532.640 |
| linux-6.12 | metadata | Paired Kujo fd | 783.909 | 255.791 | 522.620 | 529.670 | 531.530 |
| linux-6.12 | metadata | Blood bfd | 784.345 | 264.423 | 505.806 | 521.294 | 532.660 |
| linux-6.12 | sorted | kujo find | 639.256 | 106.796 | 527.102 | 532.460 | 543.268 |
| linux-6.12 | sorted | Kujo fd | 634.667 | 106.048 | 524.231 | 528.119 | 535.147 |
| linux-6.12 | sorted | Paired kujo find | 638.780 | 106.635 | 526.049 | 532.214 | 542.609 |
| linux-6.12 | sorted | Paired Kujo fd | 638.338 | 106.360 | 525.823 | 531.978 | 541.909 |
| linux-6.12 | sorted | Blood bfd | 648.286 | 112.998 | 528.233 | 537.400 | 557.036 |
| linux-6.12 | traversal-only | kujo find | 626.308 | 89.456 | 519.205 | 536.852 | 561.482 |
| linux-6.12 | traversal-only | Kujo fd | 636.809 | 91.944 | 519.802 | 543.229 | 556.821 |
| linux-6.12 | traversal-only | Paired kujo find | 628.177 | 88.673 | 533.714 | 541.175 | 581.149 |
| linux-6.12 | traversal-only | Paired Kujo fd | 624.373 | 89.256 | 529.456 | 536.554 | 572.887 |
| linux-6.12 | traversal-only | Blood bfd | 630.217 | 92.349 | 523.945 | 532.461 | 555.636 |
| linux-6.12 | first | kujo find | 7.840 | 1.148 | 6.447 | 6.708 | 6.966 |
| linux-6.12 | first | Kujo fd | 7.347 | 1.128 | 6.199 | 6.225 | 6.593 |
| linux-6.12 | first | Paired kujo find | 8.114 | 1.225 | 6.782 | 6.889 | 6.984 |
| linux-6.12 | first | Paired Kujo fd | 7.585 | 1.138 | 6.370 | 6.410 | 6.532 |
| linux-6.12 | first | Blood bfd | 9.311 | 1.392 | 7.690 | 7.919 | 8.217 |
| linux-6.12 | startup | kujo find | 7.006 | 1.068 | 5.621 | 5.910 | 6.030 |
| linux-6.12 | startup | Kujo fd | 6.719 | 1.039 | 5.633 | 5.661 | 6.089 |
| linux-6.12 | startup | Paired kujo find | 7.026 | 1.056 | 5.815 | 5.970 | 6.056 |
| linux-6.12 | startup | Paired Kujo fd | 6.585 | 1.060 | 5.493 | 5.502 | 5.689 |
| linux-6.12 | startup | Blood bfd | 8.374 | 1.273 | 6.920 | 7.104 | 7.156 |
| kubernetes-v1.32.0 | default | kujo find | 541.670 | 77.289 | 458.172 | 463.619 | 489.072 |
| kubernetes-v1.32.0 | default | Kujo fd | 542.036 | 76.631 | 458.410 | 466.373 | 484.817 |
| kubernetes-v1.32.0 | default | Paired kujo find | 542.870 | 76.705 | 459.976 | 464.088 | 483.285 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 540.630 | 73.806 | 456.464 | 464.931 | 476.525 |
| kubernetes-v1.32.0 | default | Blood bfd | 536.698 | 77.911 | 457.743 | 462.810 | 510.169 |
| kubernetes-v1.32.0 | all | kujo find | 511.177 | 61.237 | 444.053 | 449.825 | 452.380 |
| kubernetes-v1.32.0 | all | Kujo fd | 510.110 | 60.203 | 439.997 | 450.603 | 456.237 |
| kubernetes-v1.32.0 | all | Paired kujo find | 503.671 | 61.053 | 438.502 | 445.114 | 454.760 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 510.079 | 60.649 | 440.447 | 450.628 | 462.774 |
| kubernetes-v1.32.0 | all | Blood bfd | 519.857 | 61.489 | 452.490 | 457.039 | 482.381 |
| kubernetes-v1.32.0 | extension | kujo find | 513.745 | 63.258 | 441.014 | 447.710 | 592.361 |
| kubernetes-v1.32.0 | extension | Kujo fd | 518.737 | 61.412 | 437.231 | 453.805 | 493.775 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 511.431 | 64.210 | 444.573 | 447.221 | 476.680 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 501.592 | 61.341 | 438.412 | 440.340 | 445.624 |
| kubernetes-v1.32.0 | extension | Blood bfd | 514.473 | 62.617 | 444.810 | 452.473 | 466.420 |
| kubernetes-v1.32.0 | regex | kujo find | 506.033 | 62.090 | 436.116 | 443.211 | 446.543 |
| kubernetes-v1.32.0 | regex | Kujo fd | 496.962 | 60.655 | 435.684 | 436.300 | 443.260 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 497.288 | 60.809 | 430.604 | 436.479 | 437.510 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 497.343 | 61.066 | 435.700 | 436.277 | 439.442 |
| kubernetes-v1.32.0 | regex | Blood bfd | 506.172 | 63.655 | 439.923 | 443.996 | 453.256 |
| kubernetes-v1.32.0 | metadata | kujo find | 561.974 | 110.230 | 434.679 | 455.237 | 464.949 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 558.309 | 108.914 | 442.866 | 452.141 | 458.978 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 552.425 | 107.367 | 432.435 | 446.460 | 452.202 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 572.512 | 108.371 | 434.222 | 456.464 | 474.821 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 561.884 | 111.083 | 445.412 | 454.300 | 460.254 |
| kubernetes-v1.32.0 | sorted | kujo find | 526.364 | 71.506 | 443.984 | 454.603 | 462.915 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 525.291 | 69.536 | 448.088 | 453.810 | 461.140 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 518.105 | 70.847 | 445.031 | 449.568 | 455.173 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 526.891 | 71.470 | 441.506 | 452.513 | 460.938 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 533.919 | 71.361 | 449.534 | 460.611 | 463.107 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 511.902 | 63.783 | 444.324 | 448.770 | 454.943 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 513.548 | 63.051 | 446.231 | 450.888 | 453.431 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 518.878 | 63.997 | 442.936 | 452.985 | 467.076 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 505.520 | 63.613 | 441.907 | 444.804 | 456.286 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 521.304 | 65.567 | 448.316 | 455.737 | 463.464 |
| kubernetes-v1.32.0 | first | kujo find | 7.968 | 1.295 | 6.599 | 6.673 | 6.961 |
| kubernetes-v1.32.0 | first | Kujo fd | 7.412 | 1.153 | 5.237 | 6.221 | 6.446 |
| kubernetes-v1.32.0 | first | Paired kujo find | 8.102 | 1.246 | 6.663 | 6.856 | 7.739 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 7.534 | 1.168 | 6.302 | 6.342 | 6.402 |
| kubernetes-v1.32.0 | first | Blood bfd | 9.223 | 1.445 | 7.566 | 7.806 | 8.119 |
| kubernetes-v1.32.0 | startup | kujo find | 6.971 | 1.117 | 5.735 | 5.867 | 5.914 |
| kubernetes-v1.32.0 | startup | Kujo fd | 6.784 | 1.089 | 5.556 | 5.664 | 6.094 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 7.069 | 1.134 | 5.850 | 5.943 | 6.207 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 6.786 | 1.113 | 5.552 | 5.673 | 5.767 |
| kubernetes-v1.32.0 | startup | Blood bfd | 8.406 | 1.319 | 7.018 | 7.087 | 7.473 |
| generated-wide-16384 | default | kujo find | 392.225 | 49.448 | 54.542 | 342.810 | 347.842 |
| generated-wide-16384 | default | Kujo fd | 392.849 | 49.468 | 332.644 | 343.834 | 346.207 |
| generated-wide-16384 | default | Paired kujo find | 384.472 | 48.789 | 332.878 | 336.283 | 344.843 |
| generated-wide-16384 | default | Paired Kujo fd | 385.030 | 48.788 | 331.453 | 337.410 | 344.701 |
| generated-wide-16384 | default | Blood bfd | 392.747 | 51.629 | 335.500 | 341.516 | 349.706 |
| generated-wide-16384 | all | kujo find | 379.586 | 48.639 | 330.716 | 331.145 | 339.972 |
| generated-wide-16384 | all | Kujo fd | 378.868 | 48.051 | 330.347 | 330.817 | 344.440 |
| generated-wide-16384 | all | Paired kujo find | 379.873 | 48.009 | 331.624 | 331.897 | 343.665 |
| generated-wide-16384 | all | Paired Kujo fd | 380.367 | 48.420 | 330.536 | 331.829 | 341.755 |
| generated-wide-16384 | all | Blood bfd | 382.555 | 49.493 | 331.054 | 333.062 | 343.837 |
| generated-wide-16384 | extension | kujo find | 380.185 | 48.834 | 330.869 | 331.633 | 331.904 |
| generated-wide-16384 | extension | Kujo fd | 380.251 | 48.893 | 330.716 | 331.247 | 331.820 |
| generated-wide-16384 | extension | Paired kujo find | 379.756 | 48.792 | 330.946 | 331.180 | 333.321 |
| generated-wide-16384 | extension | Paired Kujo fd | 381.199 | 48.760 | 329.926 | 332.327 | 333.146 |
| generated-wide-16384 | extension | Blood bfd | 381.842 | 49.969 | 331.493 | 332.545 | 333.587 |
| generated-wide-16384 | traversal-only | kujo find | 383.509 | 49.781 | 331.896 | 333.698 | 372.389 |
| generated-wide-16384 | traversal-only | Kujo fd | 381.890 | 49.365 | 331.596 | 332.210 | 333.879 |
| generated-wide-16384 | traversal-only | Paired kujo find | 380.621 | 48.804 | 331.346 | 331.960 | 334.332 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 381.118 | 48.800 | 331.401 | 332.112 | 333.696 |
| generated-wide-16384 | traversal-only | Blood bfd | 383.087 | 50.403 | 331.640 | 332.684 | 334.152 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.571 | 0.539 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.782 | 0.621 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.969 | 0.664 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.031 | 0.707 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.784 | 0.609 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.179 | 0.194 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.187 | 0.180 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.179 | 0.178 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.180 | 0.149 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.211 | 0.166 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 1.620 | 0.481 | 1.307 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 1.616 | 0.478 | 0.000 |
| source | kujo-fd | cold | 8 | 7 | 30 | 1.888 | 0.583 | 1.504 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.947 | 0.678 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.770 | 0.776 | 2.122 |
| source | kujo | warm | 8 | 7 | 30 | 0.452 | 0.237 | 2.827 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.146 | 0.142 | 0.000 |
| source | kujo-fd | warm | 8 | 7 | 30 | 0.538 | 0.302 | 1.341 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.222 | 0.165 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.452 | 0.236 | 1.341 |
| wide | kujo | cold | 1 | 0 | 8210 | 364.609 | 54.677 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 414.366 | 62.510 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 404.321 | 57.369 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 405.512 | 58.273 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 428.781 | 69.302 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 41.612 | 20.967 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 35.900 | 17.754 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 40.740 | 20.131 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 38.056 | 18.692 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 34.015 | 16.662 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 429.889 | 83.304 | 1.765 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 427.198 | 82.081 | 1.917 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 426.512 | 80.977 | 2.036 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 428.146 | 82.559 | 2.270 |
| wide | bfd | cold | 8 | 7 | 8198 | 427.199 | 81.323 | 4.869 |
| wide | kujo | warm | 8 | 7 | 8210 | 145.026 | 72.553 | 1.522 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 145.981 | 74.064 | 1.797 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 147.761 | 73.461 | 1.605 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 148.727 | 74.583 | 1.729 |
| wide | bfd | warm | 8 | 7 | 8198 | 147.017 | 73.623 | 2.631 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.891 | 3.824 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.538 | 3.185 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.634 | 3.407 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.431 | 3.063 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.984 | 3.476 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.355 | 0.312 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.202 | 0.264 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.368 | 0.294 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.445 | 0.342 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.198 | 0.238 | 0.000 |
| source-default | kujo | cold | 8 | 7 | 30 | 1.668 | 3.276 | 2.100 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 1.982 | 3.549 | 0.000 |
| source-default | kujo-fd | cold | 8 | 7 | 30 | 1.722 | 3.410 | 2.309 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.589 | 3.185 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.657 | 3.327 | 2.208 |
| source-default | kujo | warm | 8 | 7 | 30 | 0.545 | 0.438 | 1.628 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.294 | 0.538 | 0.000 |
| source-default | kujo-fd | warm | 8 | 7 | 30 | 0.460 | 0.601 | 1.390 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.188 | 0.320 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.449 | 0.409 | 1.924 |
| generated-default | kujo | cold | 1 | 0 | 314 | 16.904 | 13.623 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 18.049 | 15.187 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 18.239 | 15.127 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 14.397 | 12.904 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 12.079 | 11.808 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.428 | 0.998 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.438 | 1.051 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.421 | 1.010 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.391 | 0.986 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.508 | 0.888 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 17.860 | 15.926 | 33.519 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 18.259 | 15.930 | 29.129 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 18.454 | 16.121 | 29.522 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 18.049 | 16.673 | 30.667 |
| generated-default | bfd | cold | 8 | 7 | 314 | 18.837 | 17.615 | 25.712 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.758 | 2.681 | 17.216 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.665 | 2.625 | 17.325 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.928 | 2.734 | 18.380 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.003 | 2.523 | 18.455 |
| generated-default | bfd | warm | 8 | 7 | 314 | 6.130 | 2.648 | 15.768 |
