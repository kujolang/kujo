Of 59 previous losses, 38 now win. 21 still lose and 20 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.014725 | 0.021043 | 0.003856 | 1.291000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | default | Kujo fd | 1 | 0.011369 | -0.025055 | 0.022717 | 1.254000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 1 | 0.000310 | -0.050958 | 0.045884 | 0.783000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | default | kujo find | 8 | 0.076234 | -0.629609 | -0.149537 | 6.244000 | -27 | -6 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -0.047022 | 1.315669 | -0.401286 | 3.541000 | 2 | 0 | -392 |
| Synthetic cold | kujo-source | metadata | kujo find | 1 | -1.229230 | 0.348526 | 0.797048 | 3.136000 | 0 | 0 | -928 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | -1.375274 | 0.051621 | 0.656991 | 7.543000 | -5 | 0 | -1216 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.267536 | 0.557685 | 0.410697 | 2.866000 | 1 | 0 | -312 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 2.017296 | 2.064787 | -1.966606 | 5.848000 | 4 | 0 | 344 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | -0.564633 | 0.086095 | -0.867475 | 5.087000 | -8 | -2 | -184 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.389875 | -0.054076 | -1.254380 | 4.541000 | -18 | -1 | -216 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.486570 | -0.848287 | -1.223383 | 4.646000 | -18 | 0 | 40 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 1.126589 | 1.105921 | 0.808070 | 4.708000 | -7 | 0 | 0 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 1.218686 | 0.517608 | -1.230155 | 5.473000 | 2 | -3 | 64 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.742225 | 1.113937 | 1.721348 | 9.580000 | -11 | 1 | -216 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 1.788447 | 0.567841 | -0.590514 | 4.536000 | 0 | -3 | 424 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | 0.029243 | -1.131141 | -0.364258 | 4.396000 | -3 | -1 | -408 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 1.287848 | -0.468074 | -0.287072 | 12.507000 | 0 | 0 | -424 |
| Synthetic cold | generated-30000 | default | Kujo fd | 1 | -1.231269 | 0.207955 | 1.893800 | 13.402000 | -8 | 0 | -768 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | 1.398140 | -7.283941 | -1.352820 | 129.555000 | 1 | -1 | -936 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | 2.863250 | -12.627585 | -8.110167 | 128.708000 | -6 | -1 | -1528 |
| Synthetic cold | generated-30000 | sorted | Kujo fd | 1 | -13.889688 | 0.856140 | 2.963576 | 38.100000 | -11 | 0 | -1808 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 3.504511 | 5.088920 | 2.031168 | 20.239000 | 28 | -2 | 320 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 2.551290 | 1.396943 | -2.442666 | 20.439000 | 23 | -3 | -200 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 1.586597 | -5.669369 | -0.087502 | 37.591000 | 60 | -3 | -224 |
| Synthetic cold | generated-30000 | metadata | kujo find | 8 | 2.224927 | -15.198134 | -2.479145 | 208.781000 | 16 | 12 | 56 |
| Million entries warm | generated-1000000 | default | Kujo fd | 1 | 0.616324 | -8.136615 | -0.103068 | 74.614000 | 0 | 1 | 0 |
| Million entries warm | generated-1000000 | extension | kujo find | 8 | 1.398821 | -14.099842 | -0.414897 | 495.114000 | -35 | -35 | 0 |
| Million entries warm | generated-1000000 | extension | Kujo fd | 8 | 1.405271 | -12.575873 | 0.802792 | 496.422000 | -36 | -40 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 8 | 6.005838 | -0.052263 | 0.006270 | 0.741000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | kujo find | 1 | 0.823674 | -0.538509 | -0.157054 | 42.682000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | default | Kujo fd | 1 | 22.112930 | -0.781891 | -0.507081 | 42.518000 | 0 | 0 | 0 |
| Production warm | kubernetes-v1.32.0 | sorted | kujo find | 1 | 0.220056 | -1.221048 | -0.473098 | 41.427000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -18.143490 | 15.725158 | -46.720708 | 173.981000 | -16 | 0 | -1640 |
| Production cold | linux-6.12 | all | kujo find | 1 | -2.774744 | 20.679038 | 60.050013 | 166.140000 | -4 | 0 | -1216 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 2.648213 | -20.404360 | 33.525064 | 164.255000 | -10 | 0 | -1552 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 15.793724 | 11.706582 | -18.212302 | 163.783000 | -4 | -1 | -1000 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 0.256070 | -1.816301 | 15.332882 | 159.714000 | -11 | -1 | -1568 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -3.376558 | 14.637640 | 22.930125 | 419.586000 | -8 | 0 | -936 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | 5.594160 | 16.710880 | 18.107802 | 424.078000 | -14 | 1 | -1528 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 2.675009 | 3.110649 | -15.236160 | 191.921000 | -8 | 0 | -1808 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | 8.766764 | 6.588706 | 22.113375 | 164.606000 | -6 | -1 | -976 |
| Production cold | linux-6.12 | default | kujo find | 8 | 3.409528 | -1.031594 | -0.179618 | 184.688000 | -39 | -2 | -576 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 3.104694 | -2.709577 | 0.703156 | 184.109000 | -54 | -4 | -1072 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | 3.325073 | -2.566775 | 0.730279 | 162.472000 | -50 | 0 | -752 |
| Production cold | linux-6.12 | metadata | Kujo fd | 8 | -6.502546 | 2.291529 | 6.281369 | 622.800000 | -32 | -25 | -712 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | 6.764643 | 1.357051 | 2.401966 | 206.703000 | -19 | -4 | -224 |
| Production cold | linux-6.12 | sorted | Kujo fd | 8 | 3.203231 | -1.851448 | -0.354799 | 206.433000 | -22 | -2 | -992 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -13.816392 | 2.563346 | -0.174979 | 163.531000 | -28 | -1 | 416 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -21.754391 | 50.325015 | 33.513896 | 140.497000 | 12 | 0 | 1440 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -19.736654 | 4.584769 | -19.533329 | 139.147000 | 3 | 0 | 1048 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -10.045153 | 2.467052 | 17.520085 | 122.456000 | -11 | -1 | -1808 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 27.878886 | 0.467405 | -1.437294 | 123.975000 | -3 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 9.840553 | -15.197744 | -6.252495 | 119.288000 | -10 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 31.257782 | 0.923121 | -13.584274 | 121.931000 | -4 | 0 | -1000 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 53.180053 | 13.851374 | 59.843647 | 123.033000 | -11 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 28.917516 | -20.082346 | -25.282763 | 195.162000 | -1 | 0 | -936 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 24.940438 | -12.185135 | 25.290305 | 194.942000 | -9 | 1 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 20.129670 | 1.460204 | 8.089634 | 137.501000 | -5 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 3.406427 | -6.070403 | 1.479520 | 136.964000 | -12 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 1.272302 | 31.278462 | 15.517696 | 121.474000 | 0 | 0 | -320 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | -4.278737 | 21.483062 | 7.136302 | 120.135000 | -6 | 0 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | -0.365396 | 6.673037 | -0.265276 | 152.811000 | -15 | -2 | 1848 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -0.965606 | 5.250327 | 1.055718 | 151.037000 | -29 | -1 | 1280 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | -4.891835 | 1.196201 | 3.880263 | 114.459000 | -28 | 1 | 32 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 3.220133 | -1.206558 | 8.325252 | 114.265000 | -39 | 0 | -736 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 5.120286 | 3.823265 | 4.734050 | 120.432000 | -44 | -2 | -8 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 9.196865 | -0.944982 | 3.397467 | 240.596000 | -26 | 1 | 56 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 2.604949 | -1.598445 | 6.390647 | 135.257000 | -27 | -4 | -224 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 0.196576 | -5.082726 | -1.422606 | 136.590000 | -27 | -2 | -992 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | -6.370572 | 1.374195 | 0.041070 | 116.229000 | -29 | -2 | 416 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 2.211989 | -12.064947 | -6.339048 | 105.952000 | -9 | 0 | -1320 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | 1.805169 | 18.825832 | 21.488210 | 103.576000 | -4 | 0 | -1216 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 11.855624 | -3.219196 | 7.926769 | 100.132000 | -11 | 0 | -1808 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | 1.901261 | -4.998277 | -4.035725 | 99.431000 | 0 | 0 | -320 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 5.646249 | 16.560601 | 10.150398 | 99.061000 | -6 | 0 | -976 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 8 | 23.654133 | -7.781281 | 10.089087 | 100.982000 | -33 | -5 | -1072 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 8 | 12.767949 | -9.718616 | 0.775506 | 105.360000 | -14 | -5 | -736 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | 11.888107 | -11.934020 | -1.175268 | 99.242000 | -23 | -3 | -416 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.387 | 1.117 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.634 | 1.065 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.269 | 1.252 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.607 | 1.027 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 7.686 | 1.486 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.742 | 0.448 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.841 | 0.541 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.963 | 0.580 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.901 | 0.543 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.789 | 0.488 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 4.356 | 2.363 | 3.162 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 3.653 | 1.135 | 0.000 |
| source | kujo-fd | cold | 8 | 7 | 30 | 4.605 | 2.125 | 4.619 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 3.439 | 0.992 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 4.475 | 1.758 | 6.947 |
| source | kujo | warm | 8 | 7 | 30 | 1.321 | 1.091 | 3.888 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.808 | 0.478 | 0.000 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.313 | 0.687 | 4.017 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 1.090 | 0.661 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 1.277 | 0.826 | 7.676 |
| wide | kujo | cold | 1 | 0 | 8210 | 930.187 | 156.008 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 979.045 | 153.984 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 976.106 | 165.065 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 967.326 | 162.808 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 971.193 | 169.070 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 210.083 | 105.568 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 220.590 | 108.985 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 249.772 | 124.097 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 236.321 | 116.497 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 223.973 | 112.116 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1227.696 | 216.535 | 5.039 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1260.892 | 215.704 | 11.297 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1305.024 | 225.812 | 6.551 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1272.194 | 212.594 | 8.146 |
| wide | bfd | cold | 8 | 7 | 8198 | 1311.805 | 211.060 | 8.102 |
| wide | kujo | warm | 8 | 7 | 8210 | 368.675 | 184.841 | 4.897 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 371.874 | 186.281 | 4.788 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 368.146 | 183.880 | 5.915 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 375.988 | 187.963 | 5.119 |
| wide | bfd | warm | 8 | 7 | 8198 | 365.071 | 183.039 | 5.443 |
