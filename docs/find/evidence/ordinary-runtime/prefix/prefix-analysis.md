Of 44 previous losses, 9 now win. 35 still lose and 31 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.011533 | 0.009133 | 0.026360 | 0.926000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | -0.026842 | 0.020306 | -0.033196 | 2.620000 | 1 | 1 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.010676 | 0.012710 | 0.014249 | 2.618000 | 1 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 1 | -0.000312 | 0.022485 | 0.043749 | 0.588000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 1 | -0.017432 | 0.006792 | 0.009569 | 0.566000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 8 | -0.030061 | 0.003947 | 0.016702 | 0.579000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | -0.184313 | 0.507361 | -0.162421 | 2.131000 | -3 | 0 | -480 |
| Synthetic cold | kujo-source | default | Kujo fd | 1 | -0.778314 | 0.182186 | 0.171232 | 1.943000 | -9 | 0 | -816 |
| Synthetic cold | kujo-source | all | kujo find | 1 | 0.552522 | -0.348442 | -0.079146 | 1.503000 | -5 | 0 | -1224 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.063197 | 0.939100 | 2.267493 | 4.985000 | -4 | 0 | -1216 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | -0.272267 | 0.035154 | 0.128146 | 4.658000 | -10 | 0 | -1792 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 1.324063 | 1.758677 | -0.267226 | 2.156000 | -33 | -4 | 264 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | 0.463724 | 1.099173 | 0.200141 | 2.000000 | -39 | -4 | -208 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.112612 | 0.208157 | -0.350281 | 1.608000 | -39 | -5 | -480 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.862279 | 0.373928 | -0.737086 | 1.632000 | -31 | -6 | -216 |
| Synthetic cold | kujo-source | extension | Kujo fd | 8 | 0.179855 | 0.013426 | -0.274743 | 1.482000 | -37 | -6 | -936 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 0.465858 | 0.017727 | -0.829569 | 1.602000 | -30 | -6 | -256 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 0.084091 | 1.091053 | -0.226544 | 2.054000 | -34 | -6 | -192 |
| Synthetic cold | kujo-source | metadata | Kujo fd | 8 | -0.082633 | 0.422029 | -0.232029 | 1.871000 | -40 | -6 | -912 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 1.001699 | 0.081265 | 1.173135 | 4.976000 | -30 | -6 | -472 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.824296 | 0.295457 | 0.773740 | 4.822000 | -36 | -6 | -1192 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.665735 | 0.597980 | -0.364669 | 1.675000 | -22 | -7 | 168 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | 0.161495 | 0.244450 | -0.361624 | 1.588000 | -28 | -7 | -616 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.699677 | 0.171949 | -0.279401 | 7.519000 | -4 | 0 | -496 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | -2.109905 | 0.035063 | 1.475632 | 15.853000 | -11 | 0 | -1800 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | -3.875428 | 0.098198 | 1.575129 | 15.259000 | -10 | 0 | -1544 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.384905 | 1.467541 | -1.056580 | 12.926000 | 33 | -4 | 792 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 0.703247 | 1.253222 | -0.478465 | 12.701000 | 32 | -4 | 184 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.876130 | 0.826982 | -0.254523 | 26.105000 | 40 | -41 | 312 |
| Synthetic cold | generated-30000 | all | Kujo fd | 8 | -0.092984 | 0.445855 | 0.280522 | 25.646000 | 46 | -34 | -544 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 0.644563 | 1.473567 | 0.323080 | 25.094000 | 59 | 9 | 568 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | -0.176525 | 1.012815 | 0.416002 | 24.225000 | 48 | -3 | -288 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | 0.324839 | 0.847996 | -0.223456 | 23.892000 | 39 | 6 | 528 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 8 | -0.197078 | 0.131223 | -0.146059 | 23.488000 | 30 | 15 | -304 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 1.528455 | 0.856722 | -0.537750 | 23.127000 | 70 | -15 | 952 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.484467 | 0.328918 | -0.300537 | 23.416000 | 50 | -12 | 32 |
| Million entries warm | generated-1000000 | all | kujo find | 8 | 0.619370 | -0.034717 | -1.017456 | 358.608000 | -111 | -78 | 0 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | -1.426776 | 4.739111 | -0.287412 | 362.521000 | -122 | -87 | 0 |
| Production warm | linux-6.12 | startup | kujo find | 8 | 0.000834 | -0.020406 | -0.001487 | 0.569000 | 0 | 0 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | -2.428905 | 3.859396 | 0.402128 | 91.975000 | -10 | 0 | -1320 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | -1.435665 | 8.552677 | -5.910399 | 91.476000 | -16 | 0 | -1632 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 8.071758 | 2.985726 | 5.428587 | 86.211000 | -11 | 0 | -1800 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 16.835145 | 9.517603 | 8.254189 | 87.366000 | -4 | 0 | -968 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 13.683997 | 2.604275 | -6.976420 | 85.153000 | -10 | 0 | -1544 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 47.469295 | -39.570620 | -26.541277 | 84.071000 | -6 | 0 | -1008 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 20.560502 | -31.749197 | -25.515456 | 85.292000 | -12 | 0 | -1560 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | -1.251687 | 5.485158 | 1.544100 | 108.356000 | -6 | 0 | -1224 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | -5.532711 | 28.124398 | 24.916393 | 108.175000 | -12 | 0 | -1800 |
| Production cold | linux-6.12 | extension | kujo find | 8 | -0.473812 | 0.179590 | -1.005946 | 138.763000 | -30 | -27 | 568 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | -1.857918 | 1.163095 | 1.142771 | 138.720000 | -39 | -27 | -288 |
| Production cold | linux-6.12 | regex | kujo find | 8 | -2.190140 | 0.724558 | 2.334457 | 137.015000 | -35 | -31 | 528 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | -16.159794 | 0.456374 | -2.197071 | 74.257000 | 8 | 0 | 1360 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | 1.735986 | -0.847837 | -6.684107 | 73.933000 | -1 | 0 | 976 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 0.302244 | 1.476435 | 0.732063 | 63.979000 | -5 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | -5.978112 | 1.553555 | -1.942774 | 63.237000 | -11 | 0 | -1800 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -21.124709 | 2.051152 | 1.553822 | 62.857000 | -4 | 0 | -968 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | 3.015584 | -3.451688 | 2.465593 | 60.891000 | -5 | 0 | -1008 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | 2.771097 | -4.477585 | -3.549725 | 60.699000 | -11 | 0 | -1560 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 1.791422 | 0.224152 | -2.730915 | 108.602000 | -2 | 0 | -944 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | -20.252152 | 4.749949 | 15.862762 | 108.405000 | -8 | 0 | -1520 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 2.580893 | 2.710084 | 7.385034 | 74.450000 | -5 | 0 | -1224 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 0.933335 | -7.579963 | -3.814239 | 72.742000 | -12 | 0 | -1800 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 11.435646 | 19.002476 | 21.108495 | 61.182000 | -1 | 0 | -328 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 5.504394 | 14.881801 | 32.145293 | 62.919000 | -7 | 0 | -968 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 1.206835 | 2.145242 | 0.236518 | 125.886000 | -8 | -16 | 1904 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | -0.061462 | 1.687865 | 0.885125 | 124.569000 | -1 | -9 | 1288 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 0.611190 | 0.586637 | 0.169060 | 106.219000 | -8 | -4 | 568 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | -0.113268 | 0.970480 | 0.778117 | 105.207000 | 13 | -14 | 528 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | -0.110279 | 0.274935 | 0.278742 | 176.718000 | -10 | -27 | 592 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | -0.247770 | 1.493893 | 0.450860 | 116.597000 | -13 | -22 | 312 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -3.340665 | 8.176138 | 7.150728 | 55.529000 | -10 | 0 | -1320 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 2.836695 | 7.032211 | 6.167969 | 56.248000 | -16 | 0 | -1632 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | -4.351125 | 5.197579 | -2.762619 | 53.565000 | -11 | 0 | -1800 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | 2.823554 | 0.727948 | -5.838256 | 52.633000 | -1 | 0 | -328 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.066375 | 0.307922 | 3.445209 | 52.052000 | -7 | 0 | -968 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 1.505 | 0.639 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 1.568 | 0.677 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 1.713 | 0.690 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 1.800 | 0.703 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 1.726 | 0.785 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.205 | 0.161 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.172 | 0.152 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.166 | 0.163 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.180 | 0.168 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.385 | 0.225 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 1.098 | 0.481 | 0.000 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 1.459 | 1.443 | 2.100 |
| source | kujo-fd | cold | 8 | 0 | 30 | 1.584 | 0.681 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 1.496 | 0.983 | 2.246 |
| source | bfd | cold | 8 | 7 | 30 | 1.465 | 0.627 | 2.203 |
| source | kujo | warm | 8 | 0 | 30 | 0.176 | 0.149 | 0.000 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 0.438 | 0.355 | 1.354 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.204 | 0.155 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 0.384 | 0.239 | 1.334 |
| source | bfd | warm | 8 | 7 | 30 | 0.480 | 0.257 | 1.054 |
| wide | kujo | cold | 1 | 0 | 8210 | 411.417 | 79.414 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 417.085 | 79.809 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 433.345 | 87.753 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 423.159 | 84.733 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 357.434 | 52.791 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 35.744 | 17.732 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 42.560 | 21.275 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 34.408 | 16.997 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 42.181 | 20.842 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 41.147 | 20.372 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 432.924 | 91.313 | 2.692 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 429.714 | 90.778 | 3.156 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 432.610 | 90.007 | 3.464 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 435.433 | 91.541 | 2.903 |
| wide | bfd | cold | 8 | 7 | 8198 | 458.616 | 103.344 | 3.698 |
| wide | kujo | warm | 8 | 7 | 8210 | 145.208 | 72.549 | 4.171 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 149.447 | 74.333 | 2.067 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 149.818 | 74.789 | 2.335 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 147.789 | 74.139 | 1.581 |
| wide | bfd | warm | 8 | 7 | 8198 | 146.702 | 74.055 | 3.465 |
