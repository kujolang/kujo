Of 66 previous losses, 41 now win. 25 still lose and 20 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | 0.009133 | 0.039231 | 0.078205 | 1.087000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | default | Kujo fd | 1 | -0.022759 | 0.007264 | 0.062282 | 1.049000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | kujo find | 1 | 0.020306 | -0.092057 | 0.023166 | 2.986000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | sorted | Kujo fd | 1 | 0.012710 | -0.108855 | -0.064205 | 2.893000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | startup | kujo find | 1 | 0.022485 | -0.020997 | 0.010727 | 0.584000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 1 | 0.006792 | -0.031627 | -0.015899 | 0.588000 | 0 | 0 | 0 |
| Synthetic warm | generated-30000 | startup | kujo find | 8 | 0.003947 | -0.043432 | 0.016585 | 0.628000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.507361 | 4.960745 | -19.227571 | 2.598000 | -2 | 0 | -472 |
| Synthetic cold | kujo-source | default | Kujo fd | 1 | 0.182186 | -1.136660 | -39.689642 | 2.170000 | -10 | 0 | -816 |
| Synthetic cold | kujo-source | sorted | kujo find | 1 | 0.939100 | -1.566108 | -0.335730 | 5.589000 | -3 | 0 | -1208 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 1 | 0.035154 | -2.451193 | -0.497747 | 5.599000 | -14 | 0 | -1800 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 1 | -0.191111 | 0.108545 | -0.026895 | 1.880000 | 1 | 0 | -312 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 1.758677 | 1.489200 | 0.090798 | 2.442000 | -30 | -4 | -224 |
| Synthetic cold | kujo-source | default | Kujo fd | 8 | 1.099173 | -0.227017 | -1.033490 | 2.323000 | -38 | -4 | -728 |
| Synthetic cold | kujo-source | all | kujo find | 8 | 0.208157 | 0.689746 | 0.040330 | 1.878000 | -42 | -6 | -968 |
| Synthetic cold | kujo-source | extension | kujo find | 8 | 0.373928 | 0.345857 | -0.114723 | 1.919000 | -34 | -5 | -712 |
| Synthetic cold | kujo-source | extension | Kujo fd | 8 | 0.013426 | -1.296301 | -0.814962 | 1.682000 | -43 | -5 | -1464 |
| Synthetic cold | kujo-source | regex | kujo find | 8 | 0.017727 | 0.899259 | 0.140799 | 1.882000 | -26 | -5 | -752 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | 1.091053 | 1.264043 | 0.532142 | 2.309000 | -32 | -6 | -688 |
| Synthetic cold | kujo-source | metadata | Kujo fd | 8 | 0.422029 | -0.450034 | -0.258176 | 2.082000 | -41 | -6 | -1440 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | 0.081265 | 0.344797 | 0.299519 | 5.466000 | -33 | -8 | -968 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | 0.295457 | -0.585574 | 0.016761 | 4.964000 | -44 | -8 | -1720 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | 0.597980 | 1.482261 | 0.371706 | 2.053000 | -20 | -4 | -72 |
| Synthetic cold | kujo-source | traversal-only | Kujo fd | 8 | 0.244450 | 0.304645 | -0.022168 | 1.662000 | -28 | -4 | -888 |
| Synthetic cold | generated-30000 | default | kujo find | 1 | 0.171949 | 0.888681 | 1.539884 | 9.273000 | -3 | 0 | -480 |
| Synthetic cold | generated-30000 | all | Kujo fd | 1 | 0.035063 | -2.336753 | -0.134687 | 18.840000 | -13 | 0 | -1808 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 1 | 0.098198 | -4.802408 | -0.949045 | 17.828000 | -12 | 0 | -1552 |
| Synthetic cold | generated-30000 | metadata | kujo find | 1 | -3.222531 | 0.596935 | 4.086122 | 111.613000 | 0 | -1 | -936 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 1.467541 | 1.023798 | -2.135304 | 15.313000 | 36 | -8 | 304 |
| Synthetic cold | generated-30000 | default | Kujo fd | 8 | 1.253222 | -0.922020 | -1.993128 | 14.932000 | 30 | -6 | -344 |
| Synthetic cold | generated-30000 | all | kujo find | 8 | 0.826982 | -1.533208 | 0.475476 | 30.233000 | 45 | 7 | -176 |
| Synthetic cold | generated-30000 | all | Kujo fd | 8 | 0.445855 | -3.156894 | 0.318287 | 30.150000 | 55 | 11 | -1080 |
| Synthetic cold | generated-30000 | extension | kujo find | 8 | 1.473567 | -1.286710 | -1.045101 | 28.662000 | 69 | -1 | 80 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | 1.012815 | -3.347258 | -2.066510 | 28.466000 | 73 | 7 | -824 |
| Synthetic cold | generated-30000 | regex | kujo find | 8 | 0.847996 | -1.962647 | -0.294373 | 28.972000 | 75 | 4 | 40 |
| Synthetic cold | generated-30000 | regex | Kujo fd | 8 | 0.131223 | -4.171844 | -1.405472 | 28.478000 | 63 | 5 | -840 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 0.856722 | -0.392872 | -0.344284 | 28.254000 | 67 | 4 | 720 |
| Synthetic cold | generated-30000 | traversal-only | Kujo fd | 8 | 0.328918 | -1.271782 | 0.387631 | 28.338000 | 50 | 2 | -248 |
| Million entries warm | generated-1000000 | all | Kujo fd | 8 | 4.739111 | -18.437135 | 0.604302 | 453.705000 | -126 | -42 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 3.859396 | 13.675777 | 40.487412 | 107.315000 | -10 | 0 | -1320 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 8.552677 | 6.184999 | 34.784334 | 109.480000 | -18 | 0 | -1640 |
| Production cold | linux-6.12 | all | kujo find | 1 | -2.996370 | 57.547274 | 75.048002 | 102.613000 | -4 | 0 | -1216 |
| Production cold | linux-6.12 | all | Kujo fd | 1 | 2.985726 | 55.878500 | 32.726334 | 102.862000 | -13 | 0 | -1808 |
| Production cold | linux-6.12 | extension | kujo find | 1 | 9.517603 | 27.935173 | 59.064264 | 99.920000 | -3 | 0 | -960 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 2.604275 | 0.093312 | 36.231656 | 97.843000 | -12 | 0 | -1552 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -45.014692 | 77.593592 | 91.994913 | 336.276000 | -1 | 0 | -936 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -27.220722 | 19.258126 | 51.240422 | 337.855000 | -11 | -1 | -1528 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | 5.485158 | -39.803747 | -56.984651 | 132.195000 | -3 | 0 | -1216 |
| Production cold | linux-6.12 | sorted | Kujo fd | 1 | 28.124398 | -58.524440 | -88.732571 | 128.072000 | -12 | 0 | -1808 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 0.179590 | -16.918517 | -18.563128 | 144.909000 | -17 | -4 | 80 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | 1.163095 | -17.486884 | -22.507120 | 146.485000 | -35 | -6 | -824 |
| Production cold | linux-6.12 | regex | kujo find | 8 | 0.724558 | -4.389848 | -5.994179 | 145.364000 | -12 | 0 | 40 |
| Production cold | linux-6.12 | regex | Kujo fd | 8 | -0.243407 | 3.259790 | -0.097520 | 145.832000 | -28 | -10 | -840 |
| Production cold | linux-6.12 | sorted | kujo find | 8 | -1.562054 | 7.887731 | 8.324203 | 189.691000 | -32 | -10 | -176 |
| Production cold | linux-6.12 | traversal-only | kujo find | 8 | -0.250092 | 8.945761 | 2.966097 | 158.083000 | -26 | -2 | 720 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | -0.182407 | 6.982351 | 4.046455 | 158.959000 | -41 | -2 | -248 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 0.456374 | -23.655488 | -21.459707 | 89.693000 | 7 | 0 | 1368 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 1.476435 | -3.802896 | -23.023601 | 77.229000 | -4 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 1.553555 | -5.144865 | -16.719680 | 75.714000 | -13 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | 2.051152 | 12.844372 | 4.614768 | 75.862000 | -3 | 0 | -960 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | -2.602448 | 4.783810 | -14.009292 | 74.462000 | -12 | 0 | -1552 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 1 | -3.451688 | 21.866645 | -40.103234 | 73.385000 | -4 | 0 | -1000 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 1 | -4.477585 | 11.588616 | -45.337650 | 72.621000 | -13 | 0 | -1568 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 1 | 0.224152 | -4.719667 | -36.452537 | 144.560000 | -2 | -1 | -936 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 1 | 4.749949 | -15.928032 | -80.083653 | 144.684000 | -11 | -1 | -1528 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 1 | 2.710084 | 35.060150 | 10.374942 | 83.303000 | -4 | 0 | -1216 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | -7.579963 | 34.978647 | 26.712284 | 82.391000 | -13 | 0 | -1808 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | 19.002476 | -5.324151 | 72.956520 | 68.885000 | 0 | 0 | -320 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 14.881801 | 14.199148 | 41.910016 | 70.865000 | -8 | 0 | -976 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 2.145242 | 4.115365 | -13.591790 | 128.135000 | -9 | -4 | 1752 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 1.687865 | -8.460550 | -17.624624 | 124.602000 | -16 | -5 | 1112 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 0.586637 | -4.009605 | -3.603109 | 97.708000 | -6 | -3 | 80 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | -0.007835 | 1.925614 | 9.944294 | 97.659000 | -22 | -2 | -824 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 0.970480 | -4.389219 | -1.706078 | 99.659000 | -6 | -6 | 40 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 0.274935 | -2.633653 | -3.762924 | 198.479000 | -7 | -11 | 104 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 1.493893 | 0.187019 | -15.212277 | 111.335000 | -8 | -1 | -176 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | -0.399786 | 3.008151 | -5.628713 | 97.949000 | 12 | -2 | 720 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | -0.705207 | 7.005066 | 1.497156 | 97.836000 | -10 | -3 | -248 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | 8.176138 | -24.549037 | -8.954109 | 60.826000 | -10 | 0 | -1320 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | 7.032211 | -22.694121 | 7.126977 | 61.503000 | -18 | 0 | -1640 |
| Wide frontier cold | generated-wide-16384 | all | kujo find | 1 | -12.999878 | 33.531780 | 25.346491 | 60.916000 | -4 | 0 | -1216 |
| Wide frontier cold | generated-wide-16384 | all | Kujo fd | 1 | 5.197579 | 13.417206 | 10.138949 | 60.428000 | -13 | 0 | -1808 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -4.117873 | 25.547017 | 23.033361 | 61.311000 | -3 | 0 | -960 |
| Wide frontier cold | generated-wide-16384 | extension | Kujo fd | 1 | -5.690660 | 19.829048 | 39.614360 | 63.707000 | -12 | 0 | -1552 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | 0.727948 | 0.345626 | -11.446571 | 60.785000 | 0 | 0 | -320 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | 0.307922 | 13.275616 | 14.788674 | 60.545000 | -8 | 0 | -976 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.255 | 0.747 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 2.871 | 0.776 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 2.890 | 0.750 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.083 | 0.762 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 3.007 | 0.719 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.801 | 0.501 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.752 | 0.468 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.791 | 0.459 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.800 | 0.494 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.854 | 0.540 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 3.091 | 0.901 | 0.000 |
| source | baseline-kujo | cold | 8 | 7 | 30 | 3.408 | 1.275 | 3.412 |
| source | kujo-fd | cold | 8 | 0 | 30 | 3.088 | 0.779 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 7 | 30 | 3.319 | 1.687 | 4.879 |
| source | bfd | cold | 8 | 7 | 30 | 3.538 | 1.450 | 5.304 |
| source | kujo | warm | 8 | 0 | 30 | 0.801 | 0.502 | 0.000 |
| source | baseline-kujo | warm | 8 | 7 | 30 | 1.281 | 0.634 | 4.609 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.754 | 0.495 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 7 | 30 | 1.306 | 0.726 | 4.164 |
| source | bfd | warm | 8 | 7 | 30 | 1.127 | 0.590 | 6.119 |
| wide | kujo | cold | 1 | 0 | 8210 | 796.996 | 146.381 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 800.970 | 141.351 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 798.171 | 141.823 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 772.295 | 131.464 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 794.201 | 128.604 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 247.235 | 122.649 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 239.179 | 118.078 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 246.539 | 121.895 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 238.558 | 117.909 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 211.078 | 104.110 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 877.902 | 184.873 | 7.748 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 842.861 | 162.586 | 8.360 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 852.657 | 170.168 | 9.280 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 863.731 | 160.897 | 5.741 |
| wide | bfd | cold | 8 | 7 | 8198 | 845.972 | 164.284 | 7.261 |
| wide | kujo | warm | 8 | 7 | 8210 | 324.053 | 162.258 | 4.495 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 321.947 | 160.504 | 4.709 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 322.585 | 161.494 | 4.091 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 325.729 | 163.424 | 4.161 |
| wide | bfd | warm | 8 | 7 | 8198 | 317.328 | 160.706 | 6.676 |
