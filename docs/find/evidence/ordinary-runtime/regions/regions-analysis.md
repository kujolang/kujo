Of 42 previous losses, 22 now win. 20 still lose and 18 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.016241 | -0.098403 | -0.027170 | 1.480000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 1.056167 | -0.818848 | -1.332125 | 4.325000 | -3 | 0 | -712 |
| Synthetic cold | kujo-source | extension | kujo find | 1 | 0.093105 | -0.438187 | 1.013721 | 3.298000 | -2 | 0 | -952 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 1.402754 | 0.516844 | -2.359753 | 4.456000 | -40 | -5 | -736 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | 0.473270 | -0.081232 | -0.708705 | 4.293000 | -46 | -5 | -1080 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.087079 | -0.116358 | -0.101821 | 3.220000 | -35 | -4 | -992 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 0.092872 | 0.298378 | 0.368538 | 3.404000 | -25 | -6 | -1024 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.002079 | 0.497417 | -0.304438 | 4.411000 | -31 | -6 | -968 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 1.152801 | -1.122634 | -0.832184 | 9.185000 | -36 | -9 | -1240 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.369082 | -1.076288 | -0.920246 | 9.034000 | -46 | -9 | -1832 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.121315 | 1.355158 | 0.564554 | 3.405000 | -27 | -6 | -336 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 1.514507 | -2.360232 | 0.705777 | 18.859000 | -4 | 0 | -720 |
| Synthetic cold | generated-30000 | all | kujo find | 1 | 2.396282 | -6.616324 | -0.233026 | 39.911000 | -4 | 0 | -1216 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | 0.313306 | -3.503417 | 3.319332 | 41.246000 | -13 | 0 | -1808 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | 6.831911 | -1.827149 | 1.167977 | 242.155000 | -2 | 0 | -936 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | 2.297904 | -8.324617 | -2.240269 | 241.363000 | -9 | -1 | -1528 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | -0.056175 | 0.313365 | 2.583648 | 56.185000 | -4 | 0 | -1216 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 1.883609 | 2.394666 | 7.038345 | 54.372000 | -12 | 0 | -1808 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.833630 | -1.132822 | -0.641226 | 25.249000 | 38 | -4 | 112 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.077146 | 2.574342 | 1.274046 | 57.006000 | 92 | 1 | -136 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.531681 | 2.264794 | 0.747493 | 55.159000 | 107 | 4 | 120 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | 0.156378 | -0.828895 | -0.076853 | 54.003000 | 81 | -4 | -824 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | -0.120524 | 1.917389 | 1.136179 | 55.160000 | 89 | -5 | 80 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | -0.935478 | 2.321141 | 1.482876 | 71.747000 | 80 | 3 | -136 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.237669 | 2.429551 | 0.766400 | 53.900000 | 95 | 16 | 768 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.149122 | 1.136078 | 0.239036 | 53.384000 | 89 | 6 | -248 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 1.562514 | -27.179265 | -0.613284 | 744.706000 | -146 | -127 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | -0.852818 | 0.180747 | 0.086138 | 61.861000 | 0 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | -0.877168 | 0.424883 | 0.261859 | 62.114000 | 0 | 1 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | -0.761797 | 21.400525 | 25.415231 | 253.857000 | -4 | 0 | -1216 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | -8.934465 | 10.110857 | 19.696890 | 245.130000 | -12 | 0 | -1808 |
| Production cold | linux-6.12 | extension | kujo find | 1 | -1.365508 | 6.546289 | 32.036626 | 255.190000 | -2 | 0 | -952 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -32.517869 | 4.899375 | 26.948231 | 775.436000 | -5 | -1 | -936 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 19.513985 | -11.858967 | 9.994933 | 289.589000 | -13 | -1 | -1808 |
| Production cold | linux-6.12 | all | kujo find | 8 | 0.507307 | 11.468078 | 13.292328 | 323.358000 | 4 | -7 | -136 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 1.004910 | 2.363247 | 4.412122 | 312.949000 | -10 | -1 | 120 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | 1.635027 | -3.240256 | -0.901831 | 314.436000 | -18 | 7 | -824 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 0.731695 | 6.419673 | 10.424167 | 315.892000 | -20 | -7 | 80 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 0.965234 | 8.130883 | 10.337446 | 315.279000 | -36 | -14 | -832 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -0.136722 | 4.979793 | 13.447889 | 314.871000 | -26 | -11 | 768 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -1.354941 | 3.656939 | 8.778275 | 315.059000 | -33 | -9 | -248 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 0.278056 | -0.270205 | 0.291992 | 223.727000 | 9 | 0 | 1376 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 0.748063 | 6.964905 | 4.929091 | 222.062000 | 3 | 0 | 1008 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 6.661056 | 2.689804 | 10.534047 | 190.525000 | -4 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 9.383710 | 1.067910 | 5.570991 | 189.301000 | -13 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 3.618380 | -7.603487 | -2.592336 | 192.300000 | -3 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 3.332248 | -17.143488 | -3.174809 | 188.955000 | -12 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -1.020327 | 6.827854 | -30.483935 | 189.725000 | -4 | -1 | -1000 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 1.434339 | -6.728326 | 17.556206 | 200.415000 | -13 | 1 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 20.171325 | 25.604606 | 15.949030 | 197.432000 | 0 | 0 | -312 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 25.810516 | 21.507174 | -2.504630 | 192.942000 | -9 | 0 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.593728 | 7.110461 | 16.969106 | 283.605000 | 1 | 31 | 1808 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 0.402449 | 19.292190 | 17.880907 | 282.605000 | -3 | 8 | 1120 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -1.699501 | 7.976582 | 2.044078 | 461.806000 | -8 | -75 | 144 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | -2.521722 | 0.560415 | 13.484750 | 465.535000 | -2 | -44 | -800 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | -0.986837 | 1.738457 | -6.984766 | 259.772000 | -13 | -44 | -1080 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | 12.048560 | -21.663905 | -7.499685 | 162.669000 | -3 | 0 | -960 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | -3.797127 | 2.872257 | 1.172921 | 207.588000 | 2 | -21 | 120 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | -5.184157 | 1.973218 | -2.803260 | 204.465000 | -8 | -20 | -824 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | -3.958999 | 0.101547 | -0.765818 | 203.600000 | 8 | -6 | 768 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.796 | 0.926 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.612 | 0.807 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.975 | 0.840 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.669 | 0.925 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 2.662 | 0.823 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.724 | 0.469 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.764 | 0.455 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.746 | 0.428 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.730 | 0.432 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.736 | 0.432 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 2.942 | 0.930 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 2.893 | 0.938 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 2.758 | 0.806 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.781 | 0.849 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 3.530 | 1.207 | 6.853 |
| source | kujo | warm | 8 | 0 | 30 | 0.909 | 0.554 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.906 | 0.532 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.702 | 0.442 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.892 | 0.522 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 1.391 | 0.941 | 5.769 |
| wide | kujo | cold | 1 | 0 | 8210 | 802.771 | 170.499 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 821.361 | 169.741 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 805.007 | 175.439 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 802.565 | 159.173 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 791.040 | 163.070 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 190.775 | 95.411 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 191.227 | 96.484 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 190.298 | 95.809 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 186.753 | 93.367 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 183.763 | 91.656 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 998.126 | 276.725 | 6.733 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 998.186 | 272.305 | 7.425 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1060.742 | 282.889 | 7.022 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1007.603 | 270.672 | 8.635 |
| wide | bfd | cold | 8 | 7 | 8198 | 1095.018 | 275.656 | 9.024 |
| wide | kujo | warm | 8 | 7 | 8210 | 510.141 | 253.729 | 5.411 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 499.754 | 247.734 | 6.899 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 503.515 | 252.355 | 6.265 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 504.424 | 253.149 | 16.322 |
| wide | bfd | warm | 8 | 7 | 8198 | 490.273 | 246.581 | 8.356 |
| source-default | kujo | cold | 1 | 0 | 30 | 2.838 | 2.994 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 2.906 | 3.239 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 2.851 | 2.669 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.757 | 2.699 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 2.988 | 2.854 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.726 | 0.813 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.748 | 0.809 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.703 | 0.872 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.770 | 0.823 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.963 | 0.912 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 3.054 | 2.670 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 2.899 | 2.720 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 2.736 | 2.682 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 2.647 | 2.736 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 3.597 | 3.360 | 5.469 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.700 | 0.803 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.890 | 0.912 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.698 | 0.799 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.716 | 0.843 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.382 | 1.246 | 5.495 |
| generated-default | kujo | cold | 1 | 0 | 314 | 36.222 | 29.301 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 32.618 | 25.805 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 30.926 | 25.502 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 32.352 | 25.423 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 30.141 | 25.955 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 9.044 | 4.351 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 8.881 | 4.180 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 8.916 | 4.112 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 10.710 | 5.206 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 8.882 | 3.887 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 45.117 | 36.777 | 140.973 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 42.227 | 34.941 | 125.412 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 43.298 | 36.914 | 122.970 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 48.497 | 37.079 | 119.481 |
| generated-default | bfd | cold | 8 | 7 | 314 | 42.966 | 34.068 | 119.922 |
| generated-default | kujo | warm | 8 | 7 | 314 | 18.231 | 8.846 | 83.638 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 17.757 | 8.211 | 80.858 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 17.346 | 8.299 | 90.984 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 17.257 | 8.377 | 79.862 |
| generated-default | bfd | warm | 8 | 7 | 314 | 17.025 | 7.571 | 66.319 |
