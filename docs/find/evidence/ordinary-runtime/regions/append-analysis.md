Of 37 previous losses, 32 now win. 5 still lose and 26 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.009792 | 0.038363 | 0.070485 | 0.990000 | 1 | 0 | 0 |
| Synthetic warm | kujo-source | startup | Kujo fd | 1 | -0.050645 | 0.005258 | 0.051669 | 0.604000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 8 | -0.038454 | 0.001280 | 0.039537 | 0.604000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | sorted | Kujo fd | 8 | -0.072223 | 0.164791 | -0.240685 | 21.265000 | -13 | -7 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 8 | -0.058586 | 0.002828 | 0.022431 | 0.624000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -1.391708 | 0.238693 | -0.000752 | 5.980000 | -8 | 0 | -1296 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | -2.164232 | 0.298262 | 0.423282 | 5.698000 | -13 | 0 | -1840 |
| Synthetic cold | kujo-source | default | kujo find | 8 | -0.058676 | 0.416164 | -0.276605 | 2.365000 | -46 | -5 | -832 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | -1.150999 | 0.252583 | 0.779803 | 1.782000 | -42 | -5 | -1368 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.452092 | -0.295014 | -0.141389 | 2.247000 | -41 | -5 | -1048 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -0.287661 | 0.207158 | -0.524518 | 5.992000 | -39 | -5 | -1328 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.426389 | 0.041807 | -0.065887 | 5.820000 | -44 | -5 | -1872 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.265779 | 0.101363 | 0.186149 | 1.914000 | -37 | -7 | -560 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 0.119744 | -0.091030 | 2.393528 | 27.196000 | -10 | 0 | -1304 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -2.087300 | 0.781789 | 2.136253 | 27.188000 | -14 | 0 | -1848 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.396838 | -0.565715 | -0.760152 | 13.642000 | 6 | -6 | -1088 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | -15.115163 | 5.810473 | 116.313189 | 386.775000 | 9 | -69 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -13.519036 | 4.768377 | 115.495941 | 390.219000 | -140 | -83 | 0 |
| Production warm | linux-6.12 | sorted | Kujo fd | 8 | 6.822837 | -1.955383 | -0.188948 | 70.502000 | -39 | -9 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 8 | -0.004877 | 0.427177 | 0.447867 | 0.599000 | 0 | 0 | 0 |
| Production warm | linux-6.12 | startup | Kujo fd | 8 | 0.004523 | -0.149719 | 0.046999 | 0.624000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | 2.998092 | -6.809010 | -1.134288 | 33.150000 | -9 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | 0.729294 | -4.088704 | 0.334742 | 33.063000 | -9 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | startup | kujo find | 8 | -0.030097 | 0.012373 | 0.017365 | 0.615000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 6.925194 | 7.106037 | 4.073650 | 102.550000 | -15 | 0 | -1400 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -11.816251 | 7.503417 | 7.215089 | 101.386000 | -19 | 0 | -1680 |
| Production cold | linux-6.12 | all | kujo find | 1 | -1.497827 | 2.882614 | 14.074347 | 97.561000 | -8 | 0 | -1304 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -3.248264 | 8.314046 | 8.900978 | 95.209000 | -8 | 0 | -1048 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -22.949086 | 10.118281 | 8.654196 | 95.052000 | -13 | 0 | -1592 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 27.748034 | -6.619342 | 6.045293 | 95.814000 | -11 | 0 | -1344 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 3.708373 | -17.171675 | -2.512743 | 117.697000 | -14 | 0 | -1304 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 8.699355 | -16.148920 | 0.809136 | 115.604000 | -18 | 0 | -1848 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -19.996768 | 7.427894 | 4.946621 | 94.868000 | -6 | 0 | -536 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 17.595587 | -14.212714 | -69.664533 | 92.496000 | -11 | 0 | -1080 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | 1.245853 | -1.484602 | 0.438775 | 150.245000 | -63 | -26 | -1368 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 5.003355 | -2.659728 | -3.634257 | 145.587000 | -53 | -16 | -864 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 5.628495 | -1.416661 | -0.628215 | 146.325000 | -63 | -23 | -1384 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 0.502373 | -0.391476 | 0.727026 | 170.115000 | -57 | -18 | -824 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 6.840114 | 11.200864 | 4.743621 | 80.351000 | 6 | 0 | 1536 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -12.019662 | 11.562125 | 4.308775 | 79.049000 | 1 | 0 | 968 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 7.045017 | -5.252982 | -0.179071 | 66.324000 | -10 | 0 | -1344 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 28.301329 | 0.836424 | 5.748037 | 65.398000 | -15 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 3.408449 | -0.922393 | 4.627292 | 119.883000 | -11 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 47.242117 | -2.803945 | 2.068559 | 79.275000 | -10 | 0 | -1304 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 3.378789 | -3.007951 | 2.408997 | 79.891000 | -15 | 0 | -1848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 5.052559 | -9.110920 | 0.100113 | 67.644000 | -6 | 0 | -536 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -1.824197 | 3.155818 | 12.623892 | 68.566000 | -11 | 0 | -1080 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -15.584951 | 1.760357 | -0.032734 | 133.956000 | -23 | -16 | 1512 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -10.529979 | 1.102495 | 0.584125 | 132.362000 | -30 | 7 | 944 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 8 | 3.679562 | -2.159548 | -1.010953 | 114.260000 | -23 | 1 | -1080 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 8 | 3.125850 | -2.291937 | -0.240591 | 113.927000 | -26 | -4 | -1624 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 2.647506 | -1.165660 | -0.160753 | 112.525000 | -24 | -11 | -824 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 2.179098 | -1.930913 | -0.268194 | 110.789000 | -46 | -8 | -1120 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 6.303166 | -0.722420 | 0.229158 | 195.311000 | -26 | -27 | -800 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 6.076221 | -2.502220 | -1.035945 | 193.456000 | -30 | 2 | -1344 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 2.866414 | -0.986330 | 0.757517 | 122.739000 | -35 | -16 | -1080 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 0.611988 | -2.315346 | 0.095615 | 111.479000 | -24 | -6 | -856 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -17.643038 | 2.152198 | 8.570630 | 59.907000 | -19 | 0 | -1680 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 7.360108 | 1.740737 | -3.618805 | 58.535000 | -9 | 0 | -1304 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 2.925606 | -1.408665 | -0.051817 | 57.863000 | -14 | 0 | -1848 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 8 | 2.530399 | -4.978135 | 0.390913 | 93.164000 | -20 | -7 | -1080 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | 17.904873 | -5.458945 | -0.232302 | 92.478000 | -25 | -3 | -1624 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 0.241081 | -5.579095 | -0.772112 | 93.033000 | -37 | -5 | -824 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.897 | 0.598 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.694 | 0.523 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.898 | 0.636 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.648 | 0.489 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.096 | 0.740 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.500 | 0.317 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.232 | 0.162 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.188 | 0.155 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.185 | 0.173 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.238 | 0.183 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 1.806 | 0.561 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 1.925 | 0.612 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 2.068 | 0.796 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.796 | 0.545 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.900 | 0.868 | 2.600 |
| source | kujo | warm | 8 | 0 | 30 | 0.187 | 0.150 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.204 | 0.156 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.190 | 0.191 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.206 | 0.176 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.501 | 0.287 | 1.616 |
| wide | kujo | cold | 1 | 0 | 8210 | 385.358 | 63.892 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 396.953 | 73.819 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 423.375 | 85.780 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 422.684 | 81.795 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 425.131 | 84.544 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 41.411 | 20.118 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 42.705 | 21.094 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 43.996 | 21.844 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 38.919 | 18.958 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 43.969 | 21.646 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 435.273 | 90.080 | 2.904 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 434.025 | 89.036 | 2.387 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 437.662 | 89.949 | 2.257 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 435.408 | 88.823 | 2.905 |
| wide | bfd | cold | 8 | 7 | 8198 | 434.986 | 88.668 | 4.349 |
| wide | kujo | warm | 8 | 7 | 8210 | 152.635 | 76.401 | 2.585 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 151.214 | 75.754 | 2.023 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 154.992 | 77.006 | 2.211 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 150.052 | 74.999 | 2.027 |
| wide | bfd | warm | 8 | 7 | 8198 | 155.501 | 77.387 | 3.376 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.107 | 3.660 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.218 | 3.468 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.483 | 2.789 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.931 | 3.622 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.505 | 2.803 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.302 | 0.308 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.235 | 0.275 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.304 | 0.359 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.445 | 0.380 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.213 | 0.213 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 1.798 | 3.598 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 1.610 | 3.527 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 1.811 | 2.792 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.626 | 3.244 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.806 | 3.303 | 3.313 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.260 | 0.311 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.263 | 0.274 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.201 | 0.242 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.300 | 0.336 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.513 | 0.548 | 1.844 |
| generated-default | kujo | cold | 1 | 0 | 314 | 18.520 | 13.181 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 13.477 | 11.300 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 18.810 | 13.589 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 19.100 | 13.690 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 19.190 | 14.180 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.599 | 1.114 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 2.634 | 1.136 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.480 | 1.081 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.216 | 0.900 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 2.755 | 1.063 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.929 | 15.089 | 47.979 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 18.797 | 15.794 | 45.328 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 18.930 | 15.662 | 43.907 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 18.307 | 14.953 | 45.432 |
| generated-default | bfd | cold | 8 | 7 | 314 | 18.574 | 16.267 | 38.207 |
| generated-default | kujo | warm | 8 | 7 | 314 | 6.076 | 2.682 | 18.400 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 5.975 | 2.516 | 19.077 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.805 | 2.668 | 18.302 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 6.081 | 2.709 | 19.143 |
| generated-default | bfd | warm | 8 | 7 | 314 | 6.112 | 2.671 | 16.264 |
