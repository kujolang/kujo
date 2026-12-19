Of 44 previous losses, 21 now win. 23 still lose and 40 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.011533 | -0.024616 | 0.015293 | 1.216000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.010676 | -0.088301 | 0.064145 | 3.358000 | -1 | 0 | 0 |
| Synthetic warm | generated-30000 | sorted | kujo find | 8 | -0.564299 | 1.439695 | 1.705254 | 30.922000 | -12 | 20 | 0 |
| Synthetic cold | kujo-source | all | kujo find | 1 | 0.552522 | -10.932520 | -1.694913 | 2.360000 | -2 | 0 | -952 |
| Synthetic cold | kujo-source | extension | kujo find | 1 | -0.491931 | 0.258103 | 0.507152 | 2.300000 | -2 | 0 | -704 |
| Synthetic cold | kujo-source | regex | Kujo fd | 1 | -1.517085 | 0.886895 | 2.808274 | 2.048000 | -9 | 0 | -1304 |
| Synthetic cold | kujo-source | metadata | kujo find | 1 | -0.570266 | 0.132143 | 0.410256 | 3.048000 | 1 | 0 | -672 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.063197 | -0.847107 | -0.994355 | 6.412000 | -1 | 0 | -944 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | -0.272267 | 0.184533 | 1.529038 | 6.160000 | -11 | 0 | -1544 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 1.324063 | 0.183944 | -0.317180 | 4.672000 | 16 | 1 | 824 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | 0.463724 | 7.256342 | 7.711347 | 4.512000 | 7 | 4 | 192 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.112612 | -0.876010 | -1.634637 | 3.855000 | 7 | 0 | 336 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.862279 | 0.553893 | -0.628799 | 3.997000 | 20 | 1 | 592 |
| Synthetic cold | kujo-source | extension | Kujo fd | 8 | 0.179855 | 0.805537 | -0.228740 | 3.858000 | 20 | -1 | -296 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 0.465858 | 0.322744 | -0.703815 | 3.980000 | 29 | -2 | 552 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.084091 | 0.430939 | -0.588012 | 4.853000 | 21 | -4 | 608 |
| Synthetic cold | kujo-source | metadata | Kujo fd | 8 | -0.082633 | 0.567456 | 0.654981 | 4.697000 | 14 | -2 | -272 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 1.001699 | 1.244566 | 1.302437 | 8.343000 | 31 | -3 | 328 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.824296 | 0.194899 | 0.957630 | 8.119000 | 16 | -5 | -544 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.665735 | 0.213932 | -0.524112 | 3.960000 | 30 | 0 | 976 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | 0.161495 | -0.389578 | -0.271272 | 3.829000 | 18 | 0 | 32 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.699677 | -13.129287 | 3.245687 | 12.098000 | 0 | 0 | -216 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -2.109905 | 35.202321 | -3.351462 | 25.311000 | -10 | 0 | -1552 |
| Synthetic cold | generated-30000 | extension | kujo find | 1 | -1.150017 | 30.166353 | 24.186826 | 25.573000 | -1 | 0 | -696 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -3.875428 | 10.412798 | -4.762613 | 24.825000 | -9 | 0 | -1296 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | -1.301033 | 1.695233 | 9.028449 | 25.402000 | -2 | 0 | -736 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 1 | -1.328793 | 11.144679 | 67.891588 | 25.365000 | -10 | 0 | -1312 |
| Synthetic cold | generated-30000 | metadata | Kujo fd | 1 | -4.925710 | 216.036573 | 177.606243 | 196.160000 | -4 | -1 | -1272 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 1 | -0.693038 | 32.565510 | 54.277375 | 25.015000 | 2 | 0 | -56 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 1 | -1.857079 | 39.806391 | 34.499686 | 24.648000 | -6 | 0 | -720 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.384905 | 1.895409 | -7.088819 | 17.418000 | 39 | -6 | 816 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.703247 | 0.152857 | -8.326823 | 16.848000 | 35 | -6 | 184 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.876130 | -0.483037 | 8.265401 | 36.266000 | 58 | 8 | 328 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.644563 | 2.750493 | 11.447068 | 34.520000 | 71 | -3 | 584 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | 0.324839 | 0.232134 | 0.663734 | 34.617000 | 72 | 13 | 544 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 1.528455 | -0.159812 | -0.122156 | 33.687000 | 79 | 9 | 968 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.484467 | 5.757765 | 2.630178 | 32.982000 | 78 | 9 | 24 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 0.619370 | -21.251294 | 2.065341 | 537.830000 | -122 | -36 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 8 | 0.000834 | -0.034792 | 0.039549 | 0.728000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -1.435665 | 377.473007 | 398.020878 | 156.591000 | -15 | 1 | -1384 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 8.071758 | -111.500820 | -285.924255 | 148.150000 | -7 | 0 | -1552 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 16.835145 | 285.083311 | -106.752915 | 147.015000 | -3 | 0 | -704 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 13.683997 | 35.824062 | -68.250585 | 144.671000 | -9 | 0 | -1296 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 47.469295 | 210.996195 | 170.388926 | 145.197000 | -2 | 0 | -744 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 20.560502 | 203.234574 | 121.552430 | 144.057000 | -8 | 0 | -1312 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -7.200673 | 17.164416 | -495.615303 | 577.472000 | 4 | 3 | -680 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -5.799981 | 297.577361 | -576.920200 | 580.598000 | -3 | 1 | -1272 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | -27.821171 | 1370.442993 | 1351.344304 | 143.402000 | 1 | 0 | -64 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -30.446191 | 466.207596 | 577.652362 | 143.474000 | -6 | 0 | -720 |
| Production cold | linux-6.12 | default | kujo find | 8 | -1.583304 | 1.730866 | 4.572087 | 199.500000 | -17 | -14 | -16 |
| Production cold | linux-6.12 | all | kujo find | 8 | -1.766929 | 114.154050 | 113.440521 | 190.283000 | 2 | -1 | 328 |
| Production cold | linux-6.12 | all | Kujo fd | 8 | -2.736837 | 3.269692 | -83.373867 | 189.472000 | -11 | -2 | -552 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -1.857918 | 21.767875 | 17.714998 | 184.413000 | -24 | -3 | -296 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -2.190140 | 77.588670 | -17.657210 | 187.071000 | 0 | -9 | 544 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -2.121610 | 93.476947 | -3.775456 | 186.845000 | -17 | -11 | -312 |
| Production cold | linux-6.12 | metadata | kujo find | 8 | -2.444820 | 119.227259 | 88.667401 | 734.418000 | 8 | -116 | 608 |
| Production cold | linux-6.12 | metadata | Kujo fd | 8 | -5.381791 | 130.559018 | 106.211399 | 738.384000 | -11 | -85 | -272 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -2.160399 | 0.050099 | 17.681457 | 217.739000 | -11 | -7 | 328 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -1.884639 | 4.553840 | 7.215616 | 185.857000 | -18 | -8 | 24 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 1.735986 | -79.871775 | 2.665768 | 122.944000 | 2 | 0 | 992 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 0.302244 | 751.751012 | 462.903967 | 109.313000 | -2 | 0 | -952 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -5.978112 | 412.209603 | 522.915065 | 109.486000 | -10 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -21.124709 | 143.643736 | -664.628446 | 106.565000 | 0 | 0 | -696 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -7.905345 | 77.320347 | -505.537117 | 106.456000 | -8 | 0 | -1296 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 3.015584 | -525.363055 | -226.093532 | 105.278000 | -3 | 0 | -736 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 2.771097 | -370.834908 | 128.049058 | 105.080000 | -10 | 0 | -1312 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 1.791422 | 151.522785 | 5.092321 | 231.062000 | 10 | 1 | -672 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -20.252152 | 632.186134 | 276.557922 | 231.226000 | -1 | 0 | -1272 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 2.580893 | -197.571702 | -108.274402 | 118.393000 | -1 | 0 | -952 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.933335 | -94.245902 | -399.346357 | 117.879000 | -9 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 11.435646 | -155.986307 | -89.880902 | 105.194000 | 2 | 0 | -56 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 5.504394 | 106.804858 | 360.182714 | 105.218000 | -6 | 0 | -720 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.206835 | 2.282477 | -1.303066 | 160.419000 | -28 | -2 | 1920 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 0.611190 | 11.509172 | 3.486631 | 134.266000 | -6 | -4 | 584 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -0.427035 | 14.711630 | 18.227253 | 134.043000 | -15 | 0 | -296 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -0.247770 | 31.525081 | 7.528147 | 147.733000 | -20 | -19 | 328 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | -1.048587 | 16.108884 | 4.664286 | 148.449000 | -28 | -18 | -552 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -0.978508 | 2.503290 | -1.894903 | 133.956000 | -10 | -1 | 24 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 2.836695 | -56.928574 | 106.802816 | 93.620000 | -15 | 1 | -1384 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -4.351125 | 186.786463 | 165.053863 | 94.464000 | -10 | 0 | -1552 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | 2.823554 | -113.329658 | -50.017210 | 92.081000 | 1 | 0 | -64 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.066375 | -124.540356 | 24.781759 | 94.511000 | -6 | 0 | -720 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 8 | -4.662595 | 7.312402 | 26.561821 | 116.693000 | 0 | -3 | -552 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 8 | -4.654777 | 17.208854 | 38.485189 | 117.669000 | 7 | -4 | 24 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 2.562 | 0.654 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.402 | 1.564 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.226 | 0.600 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 2.464 | 0.636 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 13.584 | 0.922 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.587 | 0.383 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.523 | 0.318 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.541 | 0.316 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.528 | 0.345 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.564 | 0.312 | 0.000 |
| source | kujo | cold | 8 | 7 | 30 | 3.463 | 1.765 | 5.531 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 2.831 | 1.569 | 4.327 |
| source | kujo-fd | cold | 8 | 7 | 30 | 3.676 | 1.387 | 5.773 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 2.807 | 1.673 | 3.277 |
| source | bfd | cold | 8 | 7 | 30 | 7.385 | 2.189 | 4.244 |
| source | kujo | warm | 8 | 7 | 30 | 1.688 | 0.559 | 5.200 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.154 | 0.615 | 3.984 |
| source | kujo-fd | warm | 8 | 7 | 30 | 1.243 | 0.771 | 3.962 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.199 | 0.601 | 4.784 |
| source | bfd | warm | 8 | 7 | 30 | 1.174 | 0.605 | 4.181 |
| wide | kujo | cold | 1 | 0 | 8210 | 1290.159 | 139.321 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 1082.944 | 113.885 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 840.064 | 114.313 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 844.669 | 111.693 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 1138.635 | 133.373 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 142.729 | 70.772 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 139.742 | 69.531 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 140.199 | 69.670 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 135.004 | 67.140 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 134.333 | 66.794 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1350.675 | 202.580 | 5.265 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1415.169 | 196.905 | 7.378 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 856.051 | 209.260 | 4.971 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1738.722 | 195.375 | 10.346 |
| wide | bfd | cold | 8 | 7 | 8198 | 1283.261 | 203.703 | 9.316 |
| wide | kujo | warm | 8 | 7 | 8210 | 395.369 | 196.914 | 4.104 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 392.365 | 195.093 | 4.834 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 394.976 | 197.533 | 3.726 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 395.186 | 196.559 | 4.671 |
| wide | bfd | warm | 8 | 7 | 8198 | 399.361 | 198.068 | 6.447 |
