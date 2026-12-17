Of 38 previous losses, 23 now win. 15 still lose and 23 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | -0.147977 | 0.020730 | 0.013406 | 2.641000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | -0.141043 | 0.004077 | 0.003667 | 2.599000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | Kujo fd | 8 | -0.088625 | 0.002877 | 0.022640 | 0.559000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | -2.241410 | 0.162709 | -0.098421 | 4.446000 | -12 | 0 | -1800 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.444549 | 0.000099 | 0.186580 | 1.628000 | -1 | 0 | -320 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.516844 | 0.542868 | -0.413973 | 1.896000 | -40 | -5 | -760 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 0.298378 | -0.481650 | -0.123243 | 1.526000 | -34 | -7 | -1024 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.497417 | -0.564712 | -0.898548 | 1.842000 | -35 | -7 | -960 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.355158 | 0.452722 | 0.202911 | 1.606000 | -28 | -6 | -352 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -5.548038 | 1.308006 | 1.876779 | 15.058000 | -12 | 0 | -1552 |
| Synthetic cold | generated-30000 | sorted | kujo find | 1 | 0.313365 | 3.987416 | 2.031925 | 24.637000 | -5 | 0 | -1216 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | 2.394666 | 0.660423 | 1.368372 | 23.780000 | -14 | 0 | -1808 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | -1.132822 | 0.656495 | -0.223116 | 12.381000 | 32 | -7 | 112 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | -2.273099 | 0.256819 | 0.314452 | 11.875000 | 24 | -9 | -600 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 2.574342 | -0.589012 | -0.296435 | 24.791000 | 36 | 12 | -120 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 2.264794 | -0.026308 | 0.004797 | 24.561000 | 52 | 7 | 136 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | 1.917389 | 0.175559 | 0.349464 | 24.710000 | 50 | 0 | 96 |
| Synthetic cold | generated-30000 | sorted | kujo find | 8 | 2.321141 | -1.703313 | -0.218930 | 33.772000 | 50 | -10 | -120 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 2.429551 | 0.814777 | 0.071114 | 23.836000 | 81 | 8 | 768 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 1.136078 | -0.334843 | -0.045993 | 23.373000 | 60 | 12 | -248 |
| Production warm | linux-6.12 | startup | Kujo fd | 8 | -0.114825 | 0.091350 | 0.080261 | 0.635000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | 0.180747 | 2.424227 | 3.199700 | 30.294000 | 3 | 1 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | 0.424883 | 2.665238 | 2.058140 | 29.717000 | 6 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | all | kujo find | 1 | -0.932869 | 1.076184 | 2.633560 | 20.447000 | 1 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | metadata | kujo find | 1 | -4.918891 | 0.869484 | 3.109892 | 39.377000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -4.493108 | 0.882610 | -1.244956 | 39.474000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | all | kujo find | 1 | 21.400525 | 3.784484 | 12.600637 | 90.607000 | -5 | 0 | -1216 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 10.110857 | -7.166694 | -6.349009 | 90.423000 | -13 | 0 | -1808 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 6.546289 | -6.322550 | -3.845473 | 88.005000 | -4 | 0 | -960 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | -12.668834 | 8.887426 | 21.353823 | 90.889000 | -12 | 0 | -1552 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | 4.899375 | -0.946769 | -4.799042 | 271.497000 | -9 | 0 | -936 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -16.849921 | 11.477235 | 12.825655 | 88.893000 | -9 | 0 | -976 |
| Production cold | linux-6.12 | all | kujo find | 8 | 11.468078 | -0.448498 | -1.066136 | 142.207000 | -21 | -39 | -120 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -7.815627 | 0.603621 | 1.343454 | 142.423000 | -22 | -40 | -1080 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 2.363247 | -0.244372 | -0.731835 | 137.313000 | -51 | -16 | 136 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 6.419673 | 0.304708 | -0.075938 | 138.904000 | -35 | -16 | 104 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 8.130883 | -0.627679 | 0.460102 | 139.127000 | -39 | -30 | -840 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | 4.979793 | 0.933870 | 0.282384 | 138.346000 | -16 | -29 | 768 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | 3.656939 | 0.532318 | 0.679366 | 138.125000 | -36 | -47 | -248 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -0.270205 | 0.208233 | -4.377401 | 73.146000 | 6 | 0 | 1296 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 6.964905 | -10.966424 | -15.351463 | 73.327000 | 2 | 0 | 1000 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 2.689804 | 16.219053 | 16.712720 | 62.844000 | -5 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 1.067910 | -0.433356 | 6.174320 | 63.538000 | -13 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -7.603487 | 14.617321 | -4.719601 | 63.080000 | -4 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 6.827854 | -22.664762 | -38.950851 | 62.269000 | -5 | 0 | -1000 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | -6.548439 | 3.243794 | 10.433694 | 114.122000 | -2 | 0 | -936 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | -3.523728 | 3.488895 | -6.405862 | 75.955000 | -6 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 25.604606 | -32.238087 | -48.267026 | 62.141000 | -2 | 0 | -328 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 21.507174 | -8.195656 | -12.884908 | 61.887000 | -9 | 0 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 7.110461 | 1.913737 | 1.300370 | 128.835000 | -23 | -4 | 1736 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 19.292190 | 1.323290 | 0.926518 | 127.712000 | -28 | -4 | 1112 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 7.976582 | -2.678850 | 0.331238 | 185.980000 | 15 | 19 | 160 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 0.560415 | -3.190016 | -0.830042 | 187.478000 | -5 | 9 | -800 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 1.738457 | -3.678361 | 0.356756 | 117.405000 | -12 | 2 | -1080 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -12.474156 | 1.327281 | 0.765928 | 56.893000 | -12 | 0 | -1320 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -11.154796 | 3.979261 | 4.546942 | 56.559000 | -18 | 0 | -1640 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -8.025911 | 1.044952 | 0.696938 | 56.733000 | -5 | 0 | -1216 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -15.038786 | 1.163839 | -6.847148 | 54.515000 | -9 | 0 | -976 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 8 | 2.872257 | -4.478880 | 0.236637 | 90.196000 | 1 | -2 | 136 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 1.973218 | -5.530669 | 0.020863 | 88.807000 | -13 | 3 | -824 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 8 | 0.101547 | -3.941378 | -0.099749 | 88.669000 | 26 | -3 | 768 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.778 | 0.749 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.678 | 0.707 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.168 | 0.347 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.895 | 0.749 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.572 | 0.616 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.235 | 0.157 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.212 | 0.174 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.184 | 0.142 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.182 | 0.159 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.246 | 0.125 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 1.572 | 0.804 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 0.823 | 0.372 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 1.474 | 0.772 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.734 | 0.722 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 1.248 | 0.660 | 2.032 |
| source | kujo | warm | 8 | 0 | 30 | 0.442 | 0.316 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.223 | 0.160 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.190 | 0.168 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.213 | 0.186 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 0.480 | 0.285 | 1.472 |
| wide | kujo | cold | 1 | 0 | 8210 | 414.131 | 86.096 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 464.295 | 84.551 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 379.464 | 72.419 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 388.164 | 72.208 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 389.429 | 71.627 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 42.487 | 20.857 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 42.627 | 20.727 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 40.898 | 20.116 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 43.523 | 21.798 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 38.047 | 18.704 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 437.556 | 95.626 | 2.110 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 456.905 | 93.945 | 3.414 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 435.058 | 95.507 | 2.634 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 434.595 | 94.014 | 1.812 |
| wide | bfd | cold | 8 | 7 | 8198 | 433.916 | 94.685 | 5.920 |
| wide | kujo | warm | 8 | 7 | 8210 | 151.862 | 75.920 | 2.206 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 151.567 | 76.005 | 4.829 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 148.614 | 74.234 | 2.296 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 148.690 | 74.366 | 2.194 |
| wide | bfd | warm | 8 | 7 | 8198 | 149.575 | 75.157 | 2.440 |
| source-default | kujo | cold | 1 | 0 | 30 | 1.672 | 3.621 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 1.809 | 3.407 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 1.882 | 3.443 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.179 | 2.811 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 1.556 | 3.223 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.329 | 0.474 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 0.197 | 0.265 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.203 | 0.242 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.185 | 0.203 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 0.183 | 0.200 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 1.421 | 3.437 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 0.818 | 3.103 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 1.783 | 3.423 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 1.375 | 3.319 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 1.480 | 3.331 | 2.694 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.373 | 0.302 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.158 | 0.170 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.282 | 0.299 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.211 | 0.268 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 0.451 | 0.308 | 1.562 |
| generated-default | kujo | cold | 1 | 0 | 314 | 19.301 | 13.179 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 16.709 | 12.350 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 18.786 | 13.094 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 18.525 | 12.649 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 13.937 | 10.970 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 2.540 | 1.068 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 3.179 | 1.402 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 2.442 | 0.994 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 2.512 | 1.072 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 3.555 | 1.395 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 18.063 | 14.421 | 44.507 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 17.322 | 14.836 | 42.800 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 18.154 | 14.850 | 43.799 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 18.997 | 14.579 | 40.988 |
| generated-default | bfd | cold | 8 | 7 | 314 | 18.080 | 15.238 | 35.442 |
| generated-default | kujo | warm | 8 | 7 | 314 | 5.885 | 2.794 | 18.351 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 6.126 | 2.646 | 17.632 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 5.771 | 2.681 | 18.000 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 5.970 | 2.620 | 18.534 |
| generated-default | bfd | warm | 8 | 7 | 314 | 6.030 | 2.608 | 16.024 |
