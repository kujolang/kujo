Control 39f2641affc4988e4d6b0d1846660e77245fb1c9 rebuilt on each host. Columns show control minus Blood in milliseconds. Positive values and ties count as losses. Rows with no losses are omitted. Counts use unrounded times.

| Matrix | Corpus | Query | Workers | Tool | Losses | 50375656765 | 50375848097 | 50376127566 | 50389169805 | 50391958589 | 50405643221 | 50415631181 |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 7 | 53.040996 | 62.072042 | 1.079573 | 100.748142 | 8.534290 | 38.959220 | 21.850939 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 6 | 3.626276 | 3.037075 | 0.504321 | 3.319075 | 3.433829 | 2.900165 | -0.754666 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 6 | 3.728645 | 516.499276 | -16.074237 | 745.250360 | 281.620843 | 42.903176 | 14.201745 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 5 | -24.625521 | 112.980793 | 3.039751 | -3.377837 | 17.895958 | 10.003970 | 1.268582 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 5 | -22.665431 | 70.614429 | 0.049932 | 27.670019 | 59.269217 | -3.704880 | 0.932852 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 5 | 6.329070 | 148.984091 | 0.030554 | -0.412052 | 17.976523 | 2.062425 | -0.824114 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 5 | 4.008914 | 3.559233 | -0.215426 | 3.588882 | 3.529213 | 2.985791 | -0.389811 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 5 | 62.686711 | 559.907578 | -11.435622 | 554.704017 | 127.912892 | 27.309918 | -5.565402 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 5 | 87.101284 | 528.093792 | -13.503023 | -82.814315 | 645.146481 | 38.537790 | 8.626376 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 5 | 19.657491 | 773.344346 | -10.672006 | 299.460158 | -5.523995 | 29.817554 | 31.168034 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 5 | 87.811017 | -435.248421 | -26.650711 | 93.461816 | 207.331950 | 146.537397 | 11.577926 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 5 | 103.149438 | 375.139883 | -8.308415 | 322.283861 | -170.552986 | 47.803738 | 10.442716 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 5 | 134.596733 | 153.576661 | -1.379812 | 1206.704775 | 575.290718 | 72.159089 | -9.178638 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 5 | 7.245311 | 30.328368 | -6.031695 | -14.684732 | 3.981902 | 4.217644 | 6.360342 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 4 | -0.038649 | 0.070424 | -0.417041 | 0.020381 | 0.024427 | 0.025687 | -0.570164 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 4 | -0.317389 | 0.576944 | -0.892316 | -0.129515 | 2.927141 | 0.141490 | 0.120527 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 4 | 1.257505 | -12.440907 | -0.473117 | 74.981144 | 3.535731 | 0.169695 | -0.875937 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 4 | -10.386360 | 2.642557 | 3.858032 | 137.982443 | -14.446532 | 26.027673 | -3.866701 |
| Synthetic cold | generated-30000 | sorted | 8 | kujo find | 4 | -2.266588 | 33.716466 | 0.927374 | 41.974470 | 27.413258 | -4.782858 | -3.672607 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 4 | -3.916625 | 43.229305 | -0.130918 | 21.625252 | -168.601332 | 8.189607 | 0.582877 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 4 | -7.892017 | 4.337862 | -0.766819 | 47.121467 | 15.697747 | 10.505931 | -0.125814 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 4 | -25.454720 | 73.487846 | -4.801490 | 19.665828 | 132.248238 | -93.623959 | 10.837341 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 4 | 18.585376 | -184.711751 | 1.511119 | -141.897056 | 146.501687 | 13.043210 | -20.131059 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 4 | -6.880416 | 53.121408 | 21.112277 | -59.823697 | -158.383833 | 3.861518 | 6.994006 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 4 | -215.599874 | 334.676780 | -16.840944 | 772.385987 | 441.719870 | 51.498816 | -12.881408 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 4 | 61.019293 | 108.698187 | -25.460276 | -51.564811 | 89.918739 | 221.999689 | -13.834782 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 4 | 61.783616 | 54.414929 | -2.131640 | -76.073650 | 84.104065 | -7.712726 | 1.805470 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 4 | 105.633437 | 38.998032 | -2.154835 | -28.783595 | 26.898391 | 2.778894 | -3.862451 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 4 | 6.897747 | -19.327367 | -0.804361 | -89.488960 | 40.229204 | 0.227566 | 10.894632 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 4 | -59.830039 | -30.888909 | -6.881570 | 94.813404 | 344.135822 | 76.441348 | 2.165041 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 4 | 21.087620 | 21.660139 | -8.547020 | -21.728816 | -59.214241 | 10.883609 | 12.602602 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 4 | 14.209763 | -17.683100 | -6.827326 | 23.701681 | 36.701384 | 40.287957 | -8.859426 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 3 | -0.074843 | -0.080268 | 0.005727 | -0.054513 | 0.262005 | -0.024827 | 0.001346 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 3 | -0.073330 | 0.059176 | -0.441843 | -0.052258 | 0.041323 | 0.010305 | -0.572671 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 3 | -2.327730 | 6.092283 | -0.514783 | 0.680838 | -7.310058 | 2.649467 | -2.160920 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 3 | -0.301410 | 43.576696 | 0.248143 | -19.757719 | -1.467222 | -0.691586 | 1.103719 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 3 | -0.462994 | 29.299564 | 0.441632 | -15.468635 | -0.365623 | -0.899353 | 0.394364 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 3 | 1.752863 | -0.695265 | -0.044575 | -7.893385 | 2.985159 | -0.141300 | 0.019081 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 3 | -53.100910 | -10.370777 | -0.384195 | 21.941678 | 7.017332 | 0.837694 | -0.909849 |
| Synthetic cold | generated-30000 | default | 1 | Kujo fd | 3 | -43.909151 | 64.482499 | -1.281060 | 78.365456 | 46.066349 | -16.017738 | -2.203175 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 3 | 13.851880 | 0.158603 | 0.219936 | -145.878862 | -25.064355 | -2.221353 | -1.756413 |
| Synthetic cold | generated-30000 | metadata | 1 | kujo find | 3 | 7.957662 | -309.563649 | -4.467013 | -217.419198 | -6.848331 | 3.716385 | 0.304042 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 3 | -6.796041 | -33.286828 | -3.390027 | -28.880385 | 17.275572 | 32.709588 | 0.788929 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 3 | 0.993415 | 1.306780 | -0.401068 | -6.222803 | 6.746358 | -2.912189 | -2.340647 |
| Production cold | linux-6.12 | default | 1 | kujo find | 3 | -56.668304 | -450.019878 | -21.124832 | 400.111528 | -430.947601 | 3.655183 | 4.916366 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 3 | -97.631878 | -1206.883174 | -13.910566 | 193.648455 | 225.849856 | -14.689030 | 27.141692 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 3 | 49.755343 | -260.603995 | -28.820240 | -30.300990 | -123.777245 | 50.530218 | 1.324915 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 3 | -23.671508 | -128.018060 | -7.375446 | 44.680507 | 187.384529 | -25.603347 | 4.232369 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 3 | 126.524363 | -1148.315586 | -0.002513 | -111.758169 | 675.647502 | 23.038007 | -40.275547 |
| Production cold | linux-6.12 | default | 8 | kujo find | 3 | -21.760896 | 201.835885 | -2.509666 | 2.156000 | -72.351931 | -23.304798 | 10.581288 |
| Production cold | linux-6.12 | all | 8 | kujo find | 3 | -7.595797 | -130.115151 | -2.001904 | 4.094692 | 210.642812 | -4.161194 | 15.584422 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 3 | -4.334492 | 58.424333 | -1.888029 | -8.506866 | 329.140311 | -3.351151 | 17.113393 |
| Production cold | linux-6.12 | metadata | 8 | Kujo fd | 3 | -15.792553 | 128.256964 | -5.212877 | -36.561437 | 23.561156 | 93.433825 | -7.453611 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 3 | -80.513128 | 173.169834 | -5.521544 | -24.550064 | 26.411325 | -51.976197 | 9.441472 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 3 | -76.088871 | 540.590949 | 18.228258 | -327.528248 | 258.627524 | -112.956028 | -7.747334 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 3 | -34.724424 | 959.365014 | 20.176092 | -687.666234 | 333.724672 | -176.142595 | -23.189748 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 3 | 82.344465 | 468.083525 | -14.896876 | -600.443006 | -614.397179 | 2.518272 | -48.155683 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 3 | 337.243942 | -188.024332 | -12.441924 | 253.108791 | -494.575826 | -54.492099 | 1.762617 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 3 | 12.418740 | -289.452995 | 0.871432 | -1.524562 | -2.375161 | 53.412787 | -4.013498 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 3 | -38.771940 | 21.560725 | -1.791382 | -7.267195 | -16.475236 | 15.650195 | 4.007073 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 3 | -61.914896 | 41.903646 | -2.689973 | 8.609127 | -36.692407 | -33.917684 | 16.691141 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 3 | -17.820236 | 82.978558 | -2.977374 | -13.361296 | 16.644886 | 6.490618 | -1.984602 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 3 | 2.296344 | -10.221508 | -1.349407 | -69.571391 | -31.730071 | 4.265548 | 6.376333 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 3 | -1.907084 | -26.426333 | -2.455235 | -0.620002 | 156.208777 | 14.576138 | 9.875258 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 3 | 119.582884 | 216.240002 | -3.520176 | 501.803793 | -137.483377 | -48.272861 | -9.775450 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 3 | -57.004183 | -702.476396 | 0.357451 | 267.087179 | 260.209548 | -0.734391 | -31.079175 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 3 | 2.088534 | 0.352529 | -5.430343 | -31.157996 | -27.475689 | -20.007586 | 10.610267 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 2 | -1.011787 | -9.975087 | 0.149538 | -1.452333 | -4.523478 | 0.064875 | -3.721361 |
| Synthetic cold | kujo-source | default | 1 | Kujo fd | 2 | -2.732120 | 5.844210 | -0.235066 | 7.076674 | -5.521562 | -0.992649 | -0.522397 |
| Synthetic cold | kujo-source | extension | 1 | kujo find | 2 | -0.850224 | 2.070340 | -0.770319 | -0.096266 | -1.132997 | 3.017746 | -1.111891 |
| Synthetic cold | kujo-source | extension | 1 | Kujo fd | 2 | -2.218931 | 22.729261 | -1.551680 | -2.268644 | -2.193336 | 1.305032 | -2.753288 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 48.880583 | -0.621845 | -0.282287 | 0.351230 | -1.120639 | -0.710950 | -0.878981 |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 2 | -0.382728 | 9.990818 | -0.096893 | 3.651631 | -2.944278 | -1.455455 | -2.537510 |
| Synthetic cold | kujo-source | metadata | 8 | Kujo fd | 2 | -3.065218 | 1.484897 | -1.053445 | -2.197407 | 12.907552 | -1.153116 | -2.555292 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 2 | 22.068552 | -172.580013 | -6.230970 | -6.597298 | -64.418381 | 26.097420 | -3.177930 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 2 | 0.361091 | 41.395621 | -0.285996 | -16.949171 | -6.934597 | -5.431993 | -3.736277 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 2 | -4.551026 | -22.640140 | -8.594250 | -21.331505 | 23.269154 | 18.510260 | -4.097902 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 2 | -2.865840 | 185.653998 | -0.973313 | -4.582442 | 0.308414 | -0.909059 | -1.257112 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 2 | -3.761515 | 12.311144 | -0.563954 | -11.424039 | 32.039578 | -2.628392 | -3.561348 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 2 | -19.654877 | -21.237977 | -16.667319 | 30.451788 | 53.874602 | -24.239826 | -15.858928 |
| Production warm | linux-6.12 | sorted | 1 | Kujo fd | 2 | 2.087472 | -6.007810 | -4.536219 | 10.915733 | -6.672657 | -5.732639 | -4.488990 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | -74.984042 | 23.342411 | -8.826673 | 50.571918 | -762.702051 | -22.245380 | -14.673895 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 2 | -1.586583 | 297.094178 | -27.565017 | -2.222800 | -820.088093 | -1.623250 | 29.889413 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | -22.455429 | -1507.475287 | 4.459318 | 211.051650 | -201.552443 | -25.565454 | -34.046918 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 2 | 28.963099 | 17.094643 | -1.390677 | -32.255068 | -505.454378 | -2.434331 | -0.440733 |
| Production cold | linux-6.12 | metadata | 8 | kujo find | 2 | 4.379944 | -71.785722 | -4.356948 | -15.327781 | 172.362925 | -0.661314 | -7.339041 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 2 | -21.287475 | -47.522187 | -1.431127 | 72.150790 | 116.899750 | -54.163936 | -24.291614 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 2 | -90.401209 | -13.140459 | 79.990177 | -18.146374 | -87.485630 | 20.739391 | -18.383590 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 2 | -161.618424 | 596.406371 | -5.056856 | -69.035870 | -172.385582 | 11.086997 | -4.553910 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 2 | 20.491103 | -217.425878 | 15.384651 | -327.655124 | -737.756957 | -17.749714 | -40.920283 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | -35.865006 | 1379.611046 | -20.275526 | -760.410312 | 845.605508 | -25.101708 | -15.537385 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 2 | 10.129087 | 559.731527 | -9.705268 | -620.538586 | -121.400243 | -48.883177 | -97.978505 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 2 | -3.312999 | 106.207106 | -1.648968 | -2.601728 | -35.920698 | -1.447340 | 6.930362 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 2 | -47.703028 | 152.517866 | -2.368344 | -13.099496 | -113.723787 | -5.794247 | 1.426732 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 2 | -25.009068 | -49.480500 | -1.647911 | -82.180797 | -35.460920 | 5.968213 | 3.864104 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 2 | -0.993123 | -19.048233 | -1.315818 | -30.927070 | 224.127253 | 14.865573 | -0.348098 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 2 | -83.830777 | 145.524615 | -5.200673 | -264.714865 | -717.814705 | 210.743323 | -3.545246 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 2 | -110.527656 | 110.525695 | 3.216592 | -93.742668 | -374.965255 | -14.529359 | -5.532825 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 2 | -25.159379 | 583.547887 | -0.468652 | -22.615622 | -655.613875 | 56.663832 | -2.078730 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 2 | 55.440691 | -375.774001 | -4.319153 | 68.979323 | -7.791616 | -114.515114 | -28.161995 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 2 | -3.546301 | -18.090990 | -7.548984 | -17.598921 | 17.659595 | -3.661764 | 0.331915 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 2 | -2.218682 | 16.699711 | -5.036216 | -8.019553 | -45.984746 | -32.513146 | 3.014347 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 2 | 11.101294 | -70.949109 | -5.922079 | -28.094053 | -6.504183 | 9.904190 | -22.167635 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 2 | -13.050869 | -30.750244 | -6.175026 | 40.118541 | 52.419890 | -6.198029 | -18.576221 |
| Synthetic warm | kujo-source | default | 1 | Kujo fd | 1 | -0.181224 | -0.083683 | -0.024358 | -0.064939 | 0.239121 | -0.069573 | -0.029390 |
| Synthetic warm | kujo-source | extension | 1 | kujo find | 1 | -0.141293 | -0.110633 | -0.062230 | 0.001983 | -0.072228 | -0.064746 | -0.079279 |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 1 | -0.250037 | -0.157902 | -0.026328 | -0.185179 | -0.062064 | -0.065968 | 0.042196 |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 1 | -0.330499 | -0.153896 | -0.058126 | -0.196987 | -0.070516 | -0.087139 | 0.035918 |
| Synthetic warm | generated-30000 | sorted | 8 | kujo find | 1 | -0.779277 | 0.037976 | -0.795576 | -0.721058 | -1.029902 | -1.171509 | -0.714570 |
| Synthetic cold | kujo-source | all | 1 | kujo find | 1 | -2.728169 | -96.830283 | -0.799308 | 93.141840 | -1.463326 | -0.062102 | -1.774394 |
| Synthetic cold | kujo-source | regex | 1 | kujo find | 1 | -1.957375 | 21.370468 | -0.416469 | -5.011305 | -2.634501 | -1.882777 | -1.764503 |
| Synthetic cold | kujo-source | regex | 1 | Kujo fd | 1 | -3.732024 | 6.957428 | -1.319551 | -5.823172 | -4.014261 | -2.630974 | -2.926289 |
| Synthetic cold | kujo-source | metadata | 1 | kujo find | 1 | -0.158409 | 10.615116 | -0.387972 | -253.926585 | -2.205204 | -5.438051 | -0.793133 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 1 | -2.374029 | -4.800516 | 0.441390 | -0.029144 | -8.538420 | -2.032155 | -2.928793 |
| Synthetic cold | kujo-source | first | 1 | kujo find | 1 | -2.201003 | -27.698670 | -0.810580 | -2.969613 | 14.796033 | -3.801525 | -1.639853 |
| Synthetic cold | kujo-source | all | 8 | kujo find | 1 | -1.660838 | -1.124876 | -0.745579 | -2.375576 | -0.476118 | 0.428468 | -1.110031 |
| Synthetic cold | kujo-source | regex | 8 | kujo find | 1 | -1.835661 | -0.841696 | -0.886806 | -1.257970 | 1.147640 | -0.872970 | -1.772675 |
| Synthetic cold | kujo-source | first | 8 | kujo find | 1 | 4.545874 | -0.460368 | -0.939336 | -1.836821 | -1.662565 | -0.971466 | -1.608401 |
| Synthetic cold | kujo-source | startup | 8 | Kujo fd | 1 | -3.195524 | -8.142796 | -1.524975 | -2.011266 | -3.543851 | 7.581807 | -2.645492 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 1 | -5.321726 | 17.465121 | -1.641724 | -69.829882 | -21.570300 | -12.759356 | -3.493264 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 1 | 4.416394 | -17.145035 | -3.815627 | -64.285663 | -210.665182 | -9.391181 | -6.871572 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | -4.760370 | 121.407283 | -0.135606 | -11.277021 | -11.507654 | -0.067176 | -5.005545 |
| Synthetic cold | generated-30000 | first | 1 | kujo find | 1 | -2.395376 | -0.141619 | -1.735168 | 1.812367 | -1.613161 | -1.412288 | -2.059106 |
| Synthetic cold | generated-30000 | startup | 1 | Kujo fd | 1 | -3.914961 | 121.852204 | -2.035231 | -1.697318 | -2.133797 | -2.151031 | -2.747102 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 1 | -2.298722 | -29.405819 | -1.257795 | -1.147352 | 27.493616 | -3.641809 | -2.079058 |
| Synthetic cold | generated-30000 | extension | 8 | Kujo fd | 1 | -2.262487 | 54.116321 | -1.270679 | -12.060096 | -4.123553 | -4.162145 | -4.525597 |
| Synthetic cold | generated-30000 | regex | 8 | kujo find | 1 | -3.249298 | 29.739961 | -1.955571 | -7.672232 | -5.529816 | -3.837248 | -5.417702 |
| Synthetic cold | generated-30000 | regex | 8 | Kujo fd | 1 | -5.170891 | 31.700279 | -2.448642 | -6.283054 | -5.655666 | -6.465577 | -6.004297 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 1 | -3.716517 | 10.745718 | -1.317937 | -45.394624 | -2.295691 | -6.192099 | -4.230014 |
| Synthetic cold | generated-30000 | first | 8 | Kujo fd | 1 | -3.576110 | -14.367060 | -1.895801 | -1.381166 | 2.325376 | -2.115154 | -2.462274 |
| Synthetic cold | generated-30000 | startup | 8 | kujo find | 1 | -3.144709 | -1.870836 | -1.316119 | 5.675530 | -2.085002 | -1.651890 | -2.099204 |
| Million entries warm | generated-1000000 | all | 1 | kujo find | 1 | -43.689907 | -41.975442 | -26.974232 | -146.896899 | 244.037817 | -51.662352 | -19.987782 |
| Production warm | linux-6.12 | all | 1 | kujo find | 1 | -5.317140 | -5.444731 | -3.454429 | -5.623200 | 0.303051 | -13.187451 | -3.625561 |
| Production warm | linux-6.12 | sorted | 1 | kujo find | 1 | 2.932629 | -5.811651 | -4.331141 | -23.659821 | -5.455382 | -5.805822 | -3.538663 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 1 | -0.123867 | -0.067740 | -0.023090 | -0.089886 | -0.079620 | -0.074490 | 1.289214 |
| Production warm | linux-6.12 | startup | 1 | Kujo fd | 1 | -0.166531 | -0.107589 | -0.030077 | -0.103516 | -0.084978 | -0.075572 | 1.179736 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | -52.768065 | -976.244334 | -13.465521 | 5.003168 | -118.421980 | -48.444839 | -21.663592 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 1 | -13.711508 | -60.724088 | -2.124737 | 11.859399 | -164.941251 | -30.117936 | -0.213635 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | -0.086167 | -105.832350 | -2.866550 | -27.426691 | -558.448442 | 1.667913 | -4.463937 |
| Production cold | kubernetes-v1.32.0 | startup | 1 | Kujo fd | 1 | -1.367016 | -2.444913 | -1.413939 | 3.975052 | -2.563934 | -1.845207 | -2.495922 |
| Production cold | kubernetes-v1.32.0 | first | 8 | kujo find | 1 | -1.780424 | -0.215758 | -0.716637 | -1.286032 | -1.243785 | 0.150904 | -1.268016 |
| Production cold | kubernetes-v1.32.0 | startup | 8 | kujo find | 1 | -2.831007 | -26.012071 | -1.335745 | -2.709081 | 31.076964 | -1.636057 | -2.330300 |
| Production cold | kubernetes-v1.32.0 | startup | 8 | Kujo fd | 1 | -3.287956 | -26.190143 | -1.423744 | -2.881772 | 3.506360 | -1.664169 | -2.656116 |
