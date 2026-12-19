Of 36 previous losses, 31 now win. 5 still lose and 19 previously winning rows now lose.

Previous and current gaps compare to Blood on each run's host. Paired gaps compare to the control on the current host. Negative gaps favor Kujo. CPU is the candidate's median summed user and system time. Switch and input deltas compare to Blood.

| Matrix | Corpus | Query | Tool | Workers | Previous gap ms | Gap ms | Paired gap ms | CPU ms | Voluntary Δ | Involuntary Δ | Input blocks Δ |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | kujo find | 1 | -0.157147 | 0.124252 | 0.179547 | 1.362000 | 0 | 0 | 0 |
| Synthetic warm | kujo-source | default | Kujo fd | 1 | -0.160302 | 0.178228 | 0.276621 | 1.431000 | 0 | 0 | 0 |
| Synthetic cold | kujo-source | default | kujo find | 1 | 0.163147 | -1.317213 | -0.112429 | 3.209000 | -6 | 0 | -968 |
| Synthetic cold | kujo-source | all | kujo find | 1 | 0.046410 | -1.750239 | -0.118823 | 2.522000 | -6 | 0 | -1400 |
| Synthetic cold | kujo-source | default | kujo find | 8 | 0.072218 | 0.238001 | -0.815365 | 3.441000 | -46 | -4 | -992 |
| Synthetic cold | kujo-source | metadata | kujo find | 8 | -0.086221 | 0.478866 | -0.100501 | 3.215000 | -42 | -5 | -1152 |
| Synthetic cold | kujo-source | sorted | kujo find | 8 | -0.038769 | 0.410155 | 0.121053 | 7.933000 | -35 | -5 | -1432 |
| Synthetic cold | kujo-source | sorted | Kujo fd | 8 | -0.349427 | 0.298737 | 0.280361 | 7.536000 | -39 | -5 | -1888 |
| Synthetic cold | kujo-source | traversal-only | kujo find | 8 | -0.549010 | 0.384574 | -0.838123 | 2.640000 | -35 | -6 | -656 |
| Synthetic cold | generated-30000 | regex | kujo find | 1 | 4.636637 | -3.540294 | -0.325094 | 24.410000 | -8 | 0 | -1424 |
| Synthetic cold | generated-30000 | default | kujo find | 8 | 0.084298 | -6.407755 | -3.448517 | 19.124000 | 10 | -6 | -1000 |
| Synthetic cold | generated-30000 | extension | Kujo fd | 8 | 0.614844 | -6.681074 | -1.513416 | 34.868000 | 29 | -4 | -1560 |
| Synthetic cold | generated-30000 | traversal-only | kujo find | 8 | 1.241028 | -3.692398 | 1.282611 | 32.487000 | 26 | 2 | -560 |
| Production warm | linux-6.12 | default | kujo find | 1 | -6.289666 | 0.052013 | 0.134102 | 56.112000 | 1 | -1 | 0 |
| Production cold | linux-6.12 | default | kujo find | 1 | 9.540089 | -10.053803 | 3.726338 | 159.871000 | -12 | 0 | -1576 |
| Production cold | linux-6.12 | default | Kujo fd | 1 | 2.662996 | -14.959270 | 11.061687 | 162.604000 | -15 | 0 | -2056 |
| Production cold | linux-6.12 | extension | Kujo fd | 1 | 3.198743 | -19.563732 | 8.103366 | 150.965000 | -10 | 0 | -1608 |
| Production cold | linux-6.12 | regex | kujo find | 1 | 12.524530 | -14.439964 | -10.817644 | 154.159000 | -8 | 0 | -1424 |
| Production cold | linux-6.12 | regex | Kujo fd | 1 | 19.967983 | -28.899032 | -31.825348 | 153.719000 | -12 | 0 | -1880 |
| Production cold | linux-6.12 | metadata | kujo find | 1 | -18.111453 | 11.972920 | 38.339587 | 414.007000 | -10 | 2 | -1128 |
| Production cold | linux-6.12 | metadata | Kujo fd | 1 | -26.689179 | 10.796353 | 20.296510 | 412.253000 | -16 | 1 | -1584 |
| Production cold | linux-6.12 | sorted | kujo find | 1 | -4.038351 | 19.622099 | 15.305234 | 186.732000 | -10 | 0 | -1408 |
| Production cold | linux-6.12 | traversal-only | kujo find | 1 | 7.396717 | 4.733635 | 38.920414 | 152.643000 | -2 | 0 | -632 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 1 | -2.313308 | 12.065251 | 34.510590 | 153.103000 | -8 | 0 | -1096 |
| Production cold | linux-6.12 | default | Kujo fd | 8 | 7.026706 | -3.560231 | 4.117718 | 183.650000 | -62 | -3 | -2080 |
| Production cold | linux-6.12 | all | kujo find | 8 | 2.178110 | -3.383629 | -3.462079 | 175.195000 | -36 | -2 | -1336 |
| Production cold | linux-6.12 | extension | kujo find | 8 | 9.334334 | -8.791102 | -4.678405 | 167.228000 | -45 | -6 | -1080 |
| Production cold | linux-6.12 | extension | Kujo fd | 8 | 20.242181 | -6.947021 | -1.613699 | 165.539000 | -49 | -8 | -1560 |
| Production cold | linux-6.12 | traversal-only | Kujo fd | 8 | 0.426987 | -5.966011 | -2.656015 | 161.565000 | -53 | -8 | -1048 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 1 | 2.545537 | -23.575953 | -40.300045 | 134.013000 | 8 | 0 | 1376 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 1 | -12.694831 | 1.270141 | -13.219515 | 136.521000 | 4 | 0 | 576 |
| Production cold | kubernetes-v1.32.0 | all | kujo find | 1 | 2.695289 | -16.878872 | 3.883176 | 115.232000 | -7 | 0 | -1408 |
| Production cold | kubernetes-v1.32.0 | all | Kujo fd | 1 | 16.651862 | -20.182077 | -4.229913 | 116.653000 | -11 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 1 | -3.831448 | 33.418305 | 48.821783 | 114.489000 | -6 | 0 | -1152 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 1 | 9.153298 | -17.498495 | -9.330351 | 115.190000 | -10 | 0 | -1608 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 1 | 19.063272 | -39.342586 | -36.257752 | 129.437000 | -11 | 0 | -1864 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 1 | -11.076981 | 1.468321 | 2.517909 | 115.853000 | -2 | 0 | -632 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 1 | 21.319733 | 7.524193 | 7.278545 | 115.915000 | -8 | 0 | -1096 |
| Production cold | kubernetes-v1.32.0 | default | kujo find | 8 | 26.090113 | 3.547917 | -1.667227 | 148.442000 | -33 | -2 | 1352 |
| Production cold | kubernetes-v1.32.0 | default | Kujo fd | 8 | 17.529590 | 1.933573 | -2.448465 | 148.230000 | -39 | -3 | 552 |
| Production cold | kubernetes-v1.32.0 | extension | kujo find | 8 | 3.720713 | -4.989156 | 1.081141 | 117.376000 | -35 | -2 | -1080 |
| Production cold | kubernetes-v1.32.0 | extension | Kujo fd | 8 | 2.261553 | -5.733019 | -4.925338 | 117.383000 | -38 | -3 | -1560 |
| Production cold | kubernetes-v1.32.0 | regex | kujo find | 8 | 7.482391 | -1.290289 | -1.835799 | 121.262000 | -22 | -2 | -1352 |
| Production cold | kubernetes-v1.32.0 | regex | Kujo fd | 8 | 0.002970 | -5.038411 | -3.381293 | 120.389000 | -31 | -2 | -1832 |
| Production cold | kubernetes-v1.32.0 | metadata | kujo find | 8 | 6.878364 | -1.361676 | -1.993934 | 245.498000 | -19 | 2 | -1056 |
| Production cold | kubernetes-v1.32.0 | metadata | Kujo fd | 8 | 15.215686 | -2.351514 | -2.538642 | 240.063000 | -22 | -2 | -1536 |
| Production cold | kubernetes-v1.32.0 | sorted | kujo find | 8 | 0.214564 | -3.082807 | -1.563173 | 138.516000 | -34 | -3 | -1336 |
| Production cold | kubernetes-v1.32.0 | sorted | Kujo fd | 8 | 3.900818 | -8.860257 | -3.251581 | 137.703000 | -30 | 0 | -1816 |
| Production cold | kubernetes-v1.32.0 | traversal-only | kujo find | 8 | 0.936420 | -2.648538 | -1.137307 | 114.021000 | -34 | 0 | -560 |
| Production cold | kubernetes-v1.32.0 | traversal-only | Kujo fd | 8 | 1.545964 | -9.784524 | -7.730078 | 114.223000 | -40 | 0 | -1048 |
| Wide frontier cold | generated-wide-16384 | default | kujo find | 1 | -15.656266 | 15.575917 | 13.632912 | 95.401000 | -13 | 0 | -1576 |
| Wide frontier cold | generated-wide-16384 | default | Kujo fd | 1 | -6.425679 | 16.678945 | 15.776933 | 96.986000 | -16 | 0 | -2056 |
| Wide frontier cold | generated-wide-16384 | extension | kujo find | 1 | -8.060892 | 18.139108 | 30.637104 | 96.472000 | -6 | 0 | -1152 |
| Wide frontier cold | generated-wide-16384 | traversal-only | kujo find | 1 | -5.455917 | 8.300606 | 10.444587 | 95.367000 | -2 | 0 | -632 |
| Wide frontier cold | generated-wide-16384 | traversal-only | Kujo fd | 1 | -2.080130 | 0.499725 | 12.835621 | 95.193000 | -8 | 0 | -1096 |

Cold single-worker milliseconds. Residual is wall minus user and system CPU within each sample. It includes scheduler and process overhead as well as I/O. Medians are independent.

| Corpus | Query | Tool | Wall | CPU | Residual min | Residual median | Residual max |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| kujo-source | default | kujo find | 17.221 | 3.209 | 13.585 | 14.012 | 14.043 |
| kujo-source | default | Kujo fd | 15.998 | 3.114 | 12.583 | 12.867 | 13.146 |
| kujo-source | default | Paired kujo find | 17.333 | 3.357 | 13.928 | 13.976 | 17.658 |
| kujo-source | default | Paired Kujo fd | 16.836 | 3.214 | 13.272 | 13.470 | 13.622 |
| kujo-source | default | Blood bfd | 18.538 | 3.486 | 14.761 | 15.166 | 15.193 |
| kujo-source | all | kujo find | 12.917 | 2.522 | 9.999 | 10.354 | 10.421 |
| kujo-source | all | Kujo fd | 11.344 | 2.321 | 8.840 | 9.023 | 9.283 |
| kujo-source | all | Paired kujo find | 13.036 | 2.626 | 10.281 | 10.513 | 10.794 |
| kujo-source | all | Paired Kujo fd | 12.004 | 2.332 | 9.546 | 9.677 | 9.714 |
| kujo-source | all | Blood bfd | 14.667 | 2.962 | 11.640 | 11.705 | 12.075 |
| kujo-source | extension | kujo find | 12.777 | 2.597 | 9.906 | 10.143 | 10.513 |
| kujo-source | extension | Kujo fd | 11.831 | 2.380 | 9.016 | 9.455 | 10.020 |
| kujo-source | extension | Paired kujo find | 13.339 | 2.663 | 10.604 | 10.676 | 10.820 |
| kujo-source | extension | Paired Kujo fd | 12.342 | 2.461 | 9.740 | 9.844 | 10.244 |
| kujo-source | extension | Blood bfd | 14.515 | 2.970 | 11.451 | 11.647 | 12.761 |
| kujo-source | regex | kujo find | 12.099 | 2.344 | 9.584 | 9.755 | 9.916 |
| kujo-source | regex | Kujo fd | 11.069 | 2.180 | 8.714 | 8.865 | 9.046 |
| kujo-source | regex | Paired kujo find | 12.918 | 2.555 | 10.124 | 10.363 | 10.587 |
| kujo-source | regex | Paired Kujo fd | 11.587 | 2.310 | 9.081 | 9.247 | 9.457 |
| kujo-source | regex | Blood bfd | 13.991 | 2.896 | 11.059 | 11.062 | 11.618 |
| kujo-source | metadata | kujo find | 13.184 | 3.080 | 9.571 | 10.001 | 10.691 |
| kujo-source | metadata | Kujo fd | 12.506 | 3.043 | 9.074 | 9.365 | 12.638 |
| kujo-source | metadata | Paired kujo find | 13.766 | 3.264 | 10.253 | 10.497 | 11.007 |
| kujo-source | metadata | Paired Kujo fd | 12.624 | 3.017 | 9.607 | 9.613 | 9.678 |
| kujo-source | metadata | Blood bfd | 14.279 | 3.348 | 10.705 | 10.765 | 11.265 |
| kujo-source | sorted | kujo find | 21.266 | 7.393 | 13.563 | 13.632 | 13.939 |
| kujo-source | sorted | Kujo fd | 21.147 | 7.234 | 13.758 | 13.790 | 14.299 |
| kujo-source | sorted | Paired kujo find | 20.660 | 7.297 | 13.115 | 13.228 | 13.378 |
| kujo-source | sorted | Paired Kujo fd | 21.111 | 7.177 | 13.307 | 13.967 | 14.024 |
| kujo-source | sorted | Blood bfd | 21.758 | 7.556 | 14.085 | 14.117 | 15.601 |
| kujo-source | traversal-only | kujo find | 13.686 | 2.610 | 10.832 | 11.007 | 11.076 |
| kujo-source | traversal-only | Kujo fd | 12.191 | 2.494 | 9.697 | 9.704 | 9.804 |
| kujo-source | traversal-only | Paired kujo find | 13.946 | 2.689 | 10.944 | 11.133 | 11.800 |
| kujo-source | traversal-only | Paired Kujo fd | 12.662 | 2.517 | 10.052 | 10.239 | 10.241 |
| kujo-source | traversal-only | Blood bfd | 14.717 | 3.006 | 11.561 | 11.627 | 11.755 |
| kujo-source | first | kujo find | 9.349 | 1.969 | 6.379 | 7.148 | 7.380 |
| kujo-source | first | Kujo fd | 8.181 | 1.819 | 6.109 | 6.396 | 6.423 |
| kujo-source | first | Paired kujo find | 9.531 | 2.022 | 7.355 | 7.384 | 7.703 |
| kujo-source | first | Paired Kujo fd | 8.357 | 1.847 | 6.468 | 6.493 | 6.739 |
| kujo-source | first | Blood bfd | 10.882 | 2.301 | 8.406 | 8.499 | 8.581 |
| kujo-source | startup | kujo find | 7.451 | 1.758 | 5.627 | 5.693 | 5.800 |
| kujo-source | startup | Kujo fd | 6.842 | 1.677 | 5.114 | 5.133 | 5.202 |
| kujo-source | startup | Paired kujo find | 8.319 | 1.835 | 6.327 | 6.470 | 6.484 |
| kujo-source | startup | Paired Kujo fd | 7.590 | 1.735 | 5.720 | 5.855 | 5.859 |
| kujo-source | startup | Blood bfd | 9.731 | 2.150 | 6.977 | 7.581 | 7.621 |
| generated-30000 | default | kujo find | 70.154 | 11.858 | 57.838 | 58.055 | 58.894 |
| generated-30000 | default | Kujo fd | 68.019 | 11.588 | 55.988 | 55.995 | 56.938 |
| generated-30000 | default | Paired kujo find | 69.933 | 12.263 | 57.255 | 57.975 | 58.027 |
| generated-30000 | default | Paired Kujo fd | 69.719 | 11.859 | 56.733 | 57.059 | 58.342 |
| generated-30000 | default | Blood bfd | 70.501 | 12.632 | 57.755 | 57.869 | 58.675 |
| generated-30000 | all | kujo find | 138.344 | 25.483 | 111.458 | 112.861 | 113.438 |
| generated-30000 | all | Kujo fd | 138.164 | 24.639 | 108.718 | 113.896 | 128.771 |
| generated-30000 | all | Paired kujo find | 140.417 | 25.395 | 114.612 | 115.022 | 115.287 |
| generated-30000 | all | Paired Kujo fd | 138.827 | 24.791 | 111.681 | 113.330 | 117.235 |
| generated-30000 | all | Blood bfd | 141.511 | 26.136 | 112.247 | 115.583 | 118.944 |
| generated-30000 | extension | kujo find | 135.396 | 25.330 | 108.515 | 110.077 | 111.402 |
| generated-30000 | extension | Kujo fd | 135.444 | 25.175 | 106.061 | 110.637 | 110.857 |
| generated-30000 | extension | Paired kujo find | 136.323 | 24.958 | 109.742 | 111.365 | 111.954 |
| generated-30000 | extension | Paired Kujo fd | 133.479 | 25.005 | 108.055 | 109.169 | 109.248 |
| generated-30000 | extension | Blood bfd | 137.409 | 25.482 | 110.913 | 111.927 | 113.224 |
| generated-30000 | regex | kujo find | 136.409 | 24.410 | 105.280 | 111.937 | 111.999 |
| generated-30000 | regex | Kujo fd | 131.607 | 24.275 | 104.054 | 107.332 | 112.552 |
| generated-30000 | regex | Paired kujo find | 136.734 | 24.790 | 111.124 | 111.944 | 113.370 |
| generated-30000 | regex | Paired Kujo fd | 136.289 | 24.261 | 111.956 | 112.028 | 112.064 |
| generated-30000 | regex | Blood bfd | 139.949 | 26.719 | 112.303 | 113.230 | 114.810 |
| generated-30000 | metadata | kujo find | 238.256 | 126.749 | 109.710 | 112.698 | 132.616 |
| generated-30000 | metadata | Kujo fd | 237.940 | 126.315 | 109.526 | 112.839 | 113.543 |
| generated-30000 | metadata | Paired kujo find | 242.140 | 126.148 | 111.712 | 115.992 | 127.325 |
| generated-30000 | metadata | Paired Kujo fd | 238.284 | 126.249 | 110.105 | 111.856 | 114.954 |
| generated-30000 | metadata | Blood bfd | 244.983 | 130.119 | 110.507 | 114.864 | 115.148 |
| generated-30000 | sorted | kujo find | 149.175 | 38.452 | 110.723 | 110.936 | 111.791 |
| generated-30000 | sorted | Kujo fd | 152.748 | 38.933 | 113.089 | 113.815 | 117.613 |
| generated-30000 | sorted | Paired kujo find | 152.804 | 37.982 | 111.500 | 115.006 | 117.031 |
| generated-30000 | sorted | Paired Kujo fd | 151.191 | 38.265 | 112.926 | 113.507 | 113.629 |
| generated-30000 | sorted | Blood bfd | 155.243 | 39.860 | 114.858 | 115.893 | 119.970 |
| generated-30000 | traversal-only | kujo find | 142.631 | 24.945 | 113.272 | 117.686 | 118.221 |
| generated-30000 | traversal-only | Kujo fd | 139.545 | 24.722 | 113.543 | 114.823 | 137.987 |
| generated-30000 | traversal-only | Paired kujo find | 140.500 | 24.205 | 115.172 | 116.292 | 118.072 |
| generated-30000 | traversal-only | Paired Kujo fd | 140.969 | 24.055 | 114.385 | 116.622 | 118.487 |
| generated-30000 | traversal-only | Blood bfd | 142.964 | 26.168 | 115.304 | 116.879 | 117.213 |
| generated-30000 | first | kujo find | 9.193 | 2.112 | 6.569 | 7.026 | 7.783 |
| generated-30000 | first | Kujo fd | 8.387 | 1.974 | 6.143 | 6.413 | 6.479 |
| generated-30000 | first | Paired kujo find | 9.645 | 2.099 | 7.449 | 7.552 | 7.965 |
| generated-30000 | first | Paired Kujo fd | 8.618 | 1.896 | 6.488 | 6.722 | 6.764 |
| generated-30000 | first | Blood bfd | 11.524 | 2.577 | 8.863 | 9.061 | 9.077 |
| generated-30000 | startup | kujo find | 7.823 | 1.905 | 5.565 | 5.882 | 6.054 |
| generated-30000 | startup | Kujo fd | 6.898 | 1.772 | 4.921 | 5.126 | 5.173 |
| generated-30000 | startup | Paired kujo find | 8.256 | 1.952 | 6.028 | 6.304 | 6.769 |
| generated-30000 | startup | Paired Kujo fd | 8.133 | 1.892 | 5.575 | 6.246 | 6.365 |
| generated-30000 | startup | Blood bfd | 10.098 | 2.334 | 7.594 | 7.814 | 7.817 |
| linux-6.12 | default | kujo find | 1183.087 | 159.871 | 1000.516 | 1020.171 | 1066.345 |
| linux-6.12 | default | Kujo fd | 1178.182 | 162.604 | 1005.091 | 1017.542 | 1068.339 |
| linux-6.12 | default | Paired kujo find | 1179.361 | 162.528 | 1000.315 | 1015.515 | 1039.921 |
| linux-6.12 | default | Paired Kujo fd | 1167.120 | 161.216 | 1002.117 | 1007.571 | 1019.067 |
| linux-6.12 | default | Blood bfd | 1193.141 | 160.989 | 1001.277 | 1023.213 | 1070.021 |
| linux-6.12 | all | kujo find | 1133.927 | 152.193 | 954.429 | 983.037 | 1014.696 |
| linux-6.12 | all | Kujo fd | 1121.371 | 154.508 | 943.560 | 965.629 | 1003.152 |
| linux-6.12 | all | Paired kujo find | 1141.232 | 153.560 | 951.142 | 986.497 | 996.506 |
| linux-6.12 | all | Paired Kujo fd | 1116.908 | 152.533 | 951.123 | 965.900 | 1028.103 |
| linux-6.12 | all | Blood bfd | 1153.531 | 157.208 | 950.326 | 996.323 | 1014.561 |
| linux-6.12 | extension | kujo find | 1130.842 | 152.005 | 974.320 | 980.403 | 1024.611 |
| linux-6.12 | extension | Kujo fd | 1138.132 | 150.965 | 955.895 | 987.167 | 1021.547 |
| linux-6.12 | extension | Paired kujo find | 1128.632 | 152.115 | 922.629 | 976.517 | 1004.098 |
| linux-6.12 | extension | Paired Kujo fd | 1130.029 | 152.357 | 944.978 | 978.796 | 1041.002 |
| linux-6.12 | extension | Blood bfd | 1157.696 | 155.783 | 964.884 | 1005.570 | 1027.174 |
| linux-6.12 | regex | kujo find | 1131.101 | 154.159 | 932.456 | 979.936 | 990.256 |
| linux-6.12 | regex | Kujo fd | 1116.642 | 153.719 | 951.721 | 962.923 | 1009.352 |
| linux-6.12 | regex | Paired kujo find | 1141.919 | 155.862 | 975.343 | 990.800 | 1003.596 |
| linux-6.12 | regex | Paired Kujo fd | 1148.468 | 151.080 | 983.134 | 999.714 | 1020.988 |
| linux-6.12 | regex | Blood bfd | 1145.541 | 161.041 | 963.309 | 984.960 | 1003.476 |
| linux-6.12 | metadata | kujo find | 1449.397 | 414.007 | 1022.565 | 1037.446 | 1054.017 |
| linux-6.12 | metadata | Kujo fd | 1448.221 | 412.253 | 1014.516 | 1037.223 | 1050.925 |
| linux-6.12 | metadata | Paired kujo find | 1411.058 | 413.975 | 993.660 | 998.885 | 1053.056 |
| linux-6.12 | metadata | Paired Kujo fd | 1427.924 | 416.317 | 988.092 | 1009.493 | 1038.409 |
| linux-6.12 | metadata | Blood bfd | 1437.425 | 423.886 | 1000.469 | 1017.331 | 1053.413 |
| linux-6.12 | sorted | kujo find | 1212.413 | 186.732 | 984.256 | 1023.844 | 1062.784 |
| linux-6.12 | sorted | Kujo fd | 1183.195 | 184.072 | 976.226 | 1000.589 | 1020.850 |
| linux-6.12 | sorted | Paired kujo find | 1197.108 | 185.260 | 1004.860 | 1010.809 | 1038.729 |
| linux-6.12 | sorted | Paired Kujo fd | 1200.795 | 184.002 | 992.301 | 1018.017 | 1033.579 |
| linux-6.12 | sorted | Blood bfd | 1192.791 | 191.689 | 997.249 | 1000.842 | 1022.836 |
| linux-6.12 | traversal-only | kujo find | 1163.095 | 152.643 | 975.727 | 1010.452 | 1054.875 |
| linux-6.12 | traversal-only | Kujo fd | 1170.427 | 153.103 | 976.917 | 1018.154 | 1049.730 |
| linux-6.12 | traversal-only | Paired kujo find | 1124.175 | 153.240 | 949.544 | 971.174 | 1032.911 |
| linux-6.12 | traversal-only | Paired Kujo fd | 1135.916 | 151.883 | 959.154 | 986.840 | 1058.313 |
| linux-6.12 | traversal-only | Blood bfd | 1158.362 | 157.814 | 978.290 | 1000.548 | 1034.025 |
| linux-6.12 | first | kujo find | 9.669 | 2.037 | 7.379 | 7.657 | 7.986 |
| linux-6.12 | first | Kujo fd | 8.212 | 1.901 | 6.167 | 6.223 | 6.720 |
| linux-6.12 | first | Paired kujo find | 9.984 | 2.143 | 7.417 | 7.953 | 8.101 |
| linux-6.12 | first | Paired Kujo fd | 8.950 | 1.943 | 6.734 | 7.007 | 7.121 |
| linux-6.12 | first | Blood bfd | 11.916 | 2.385 | 8.896 | 9.504 | 9.542 |
| linux-6.12 | startup | kujo find | 7.903 | 1.818 | 5.656 | 6.120 | 6.294 |
| linux-6.12 | startup | Kujo fd | 7.265 | 1.765 | 5.371 | 5.441 | 5.573 |
| linux-6.12 | startup | Paired kujo find | 8.438 | 1.940 | 6.348 | 6.575 | 6.716 |
| linux-6.12 | startup | Paired Kujo fd | 8.141 | 1.874 | 6.056 | 6.261 | 6.441 |
| linux-6.12 | startup | Blood bfd | 10.365 | 2.269 | 7.909 | 8.133 | 8.238 |
| kubernetes-v1.32.0 | default | kujo find | 990.605 | 134.013 | 839.856 | 855.515 | 909.164 |
| kubernetes-v1.32.0 | default | Kujo fd | 1015.451 | 136.521 | 820.527 | 877.759 | 908.839 |
| kubernetes-v1.32.0 | default | Paired kujo find | 1030.905 | 135.385 | 844.123 | 895.778 | 910.031 |
| kubernetes-v1.32.0 | default | Paired Kujo fd | 1028.670 | 134.479 | 838.492 | 893.556 | 903.342 |
| kubernetes-v1.32.0 | default | Blood bfd | 1014.181 | 132.876 | 841.996 | 881.305 | 903.337 |
| kubernetes-v1.32.0 | all | kujo find | 981.284 | 115.232 | 845.711 | 864.135 | 880.972 |
| kubernetes-v1.32.0 | all | Kujo fd | 977.981 | 116.653 | 858.006 | 862.673 | 868.578 |
| kubernetes-v1.32.0 | all | Paired kujo find | 977.401 | 116.086 | 852.257 | 861.315 | 873.840 |
| kubernetes-v1.32.0 | all | Paired Kujo fd | 982.211 | 117.774 | 850.043 | 864.437 | 881.290 |
| kubernetes-v1.32.0 | all | Blood bfd | 998.163 | 118.923 | 864.572 | 877.559 | 898.718 |
| kubernetes-v1.32.0 | extension | kujo find | 1010.705 | 114.489 | 818.983 | 895.791 | 918.995 |
| kubernetes-v1.32.0 | extension | Kujo fd | 959.788 | 115.190 | 819.002 | 844.598 | 908.309 |
| kubernetes-v1.32.0 | extension | Paired kujo find | 961.883 | 113.769 | 817.934 | 846.607 | 889.728 |
| kubernetes-v1.32.0 | extension | Paired Kujo fd | 969.119 | 115.777 | 835.475 | 855.122 | 878.528 |
| kubernetes-v1.32.0 | extension | Blood bfd | 977.287 | 116.273 | 819.689 | 861.014 | 884.899 |
| kubernetes-v1.32.0 | regex | kujo find | 986.805 | 113.771 | 844.680 | 873.034 | 917.455 |
| kubernetes-v1.32.0 | regex | Kujo fd | 1000.063 | 113.486 | 838.402 | 884.593 | 944.045 |
| kubernetes-v1.32.0 | regex | Paired kujo find | 1038.391 | 114.425 | 865.424 | 923.966 | 931.211 |
| kubernetes-v1.32.0 | regex | Paired Kujo fd | 1050.109 | 114.728 | 904.457 | 935.381 | 943.817 |
| kubernetes-v1.32.0 | regex | Blood bfd | 1061.259 | 118.015 | 881.816 | 942.346 | 947.742 |
| kubernetes-v1.32.0 | metadata | kujo find | 1047.329 | 189.339 | 854.438 | 857.990 | 942.914 |
| kubernetes-v1.32.0 | metadata | Kujo fd | 1056.043 | 187.664 | 827.180 | 867.436 | 940.266 |
| kubernetes-v1.32.0 | metadata | Paired kujo find | 1086.212 | 188.281 | 822.098 | 897.606 | 954.447 |
| kubernetes-v1.32.0 | metadata | Paired Kujo fd | 1079.073 | 187.203 | 825.915 | 892.144 | 909.580 |
| kubernetes-v1.32.0 | metadata | Blood bfd | 1093.289 | 191.271 | 850.342 | 902.347 | 918.814 |
| kubernetes-v1.32.0 | sorted | kujo find | 967.573 | 130.989 | 825.665 | 834.108 | 865.786 |
| kubernetes-v1.32.0 | sorted | Kujo fd | 961.469 | 129.437 | 824.418 | 833.985 | 870.547 |
| kubernetes-v1.32.0 | sorted | Paired kujo find | 1002.530 | 131.699 | 838.927 | 870.831 | 881.709 |
| kubernetes-v1.32.0 | sorted | Paired Kujo fd | 997.727 | 132.265 | 824.861 | 864.931 | 910.834 |
| kubernetes-v1.32.0 | sorted | Blood bfd | 1000.812 | 133.144 | 836.244 | 869.076 | 888.725 |
| kubernetes-v1.32.0 | traversal-only | kujo find | 1008.245 | 115.853 | 873.695 | 892.005 | 911.807 |
| kubernetes-v1.32.0 | traversal-only | Kujo fd | 1014.301 | 115.915 | 874.113 | 895.687 | 901.371 |
| kubernetes-v1.32.0 | traversal-only | Paired kujo find | 1005.727 | 115.413 | 880.401 | 887.032 | 938.279 |
| kubernetes-v1.32.0 | traversal-only | Paired Kujo fd | 1007.023 | 116.930 | 870.959 | 889.751 | 986.116 |
| kubernetes-v1.32.0 | traversal-only | Blood bfd | 1006.777 | 116.925 | 880.382 | 890.899 | 909.478 |
| kubernetes-v1.32.0 | first | kujo find | 9.934 | 2.176 | 7.420 | 7.624 | 7.789 |
| kubernetes-v1.32.0 | first | Kujo fd | 8.669 | 2.046 | 6.463 | 6.591 | 6.858 |
| kubernetes-v1.32.0 | first | Paired kujo find | 10.100 | 2.248 | 7.796 | 7.845 | 8.147 |
| kubernetes-v1.32.0 | first | Paired Kujo fd | 9.473 | 2.118 | 6.708 | 7.235 | 7.723 |
| kubernetes-v1.32.0 | first | Blood bfd | 11.734 | 2.544 | 9.084 | 9.190 | 9.587 |
| kubernetes-v1.32.0 | startup | kujo find | 8.018 | 1.851 | 5.888 | 6.228 | 6.600 |
| kubernetes-v1.32.0 | startup | Kujo fd | 7.251 | 1.787 | 5.446 | 5.481 | 5.903 |
| kubernetes-v1.32.0 | startup | Paired kujo find | 8.460 | 2.007 | 6.257 | 6.453 | 6.851 |
| kubernetes-v1.32.0 | startup | Paired Kujo fd | 8.211 | 1.982 | 5.575 | 6.163 | 6.572 |
| kubernetes-v1.32.0 | startup | Blood bfd | 10.385 | 2.312 | 7.840 | 8.053 | 8.658 |
| generated-wide-16384 | default | kujo find | 770.143 | 95.401 | 6.694 | 675.096 | 691.714 |
| generated-wide-16384 | default | Kujo fd | 771.246 | 96.986 | 653.527 | 673.971 | 685.211 |
| generated-wide-16384 | default | Paired kujo find | 756.510 | 96.598 | 616.998 | 661.574 | 713.444 |
| generated-wide-16384 | default | Paired Kujo fd | 755.469 | 96.596 | 618.407 | 659.831 | 706.939 |
| generated-wide-16384 | default | Blood bfd | 754.567 | 98.471 | 614.044 | 655.760 | 686.880 |
| generated-wide-16384 | all | kujo find | 742.207 | 95.438 | 630.337 | 645.733 | 669.727 |
| generated-wide-16384 | all | Kujo fd | 749.823 | 95.012 | 622.807 | 655.927 | 692.111 |
| generated-wide-16384 | all | Paired kujo find | 775.447 | 95.746 | 632.272 | 679.216 | 698.078 |
| generated-wide-16384 | all | Paired Kujo fd | 766.952 | 94.912 | 638.709 | 672.876 | 691.949 |
| generated-wide-16384 | all | Blood bfd | 753.058 | 97.083 | 630.062 | 654.646 | 691.463 |
| generated-wide-16384 | extension | kujo find | 792.852 | 96.472 | 631.794 | 696.539 | 698.134 |
| generated-wide-16384 | extension | Kujo fd | 771.004 | 94.631 | 638.033 | 677.375 | 701.024 |
| generated-wide-16384 | extension | Paired kujo find | 762.215 | 96.021 | 662.852 | 667.804 | 683.433 |
| generated-wide-16384 | extension | Paired Kujo fd | 772.776 | 96.884 | 669.396 | 678.124 | 699.982 |
| generated-wide-16384 | extension | Blood bfd | 774.713 | 97.478 | 670.270 | 675.310 | 684.023 |
| generated-wide-16384 | traversal-only | kujo find | 797.273 | 95.367 | 671.700 | 701.906 | 737.610 |
| generated-wide-16384 | traversal-only | Kujo fd | 789.472 | 95.193 | 647.738 | 696.320 | 788.990 |
| generated-wide-16384 | traversal-only | Paired kujo find | 786.829 | 95.501 | 647.784 | 691.328 | 708.756 |
| generated-wide-16384 | traversal-only | Paired Kujo fd | 776.637 | 95.261 | 649.830 | 681.376 | 711.935 |
| generated-wide-16384 | traversal-only | Blood bfd | 788.973 | 96.822 | 685.294 | 692.151 | 723.839 |

Separate traced runs. Syscall times sum across threads and include tracing overhead. Clone counts include attempts. Clock-based worker promotion can itself respond to tracer delays.

| Corpus | Tool | Cache | Workers | Clone calls | Directory reads | Directory read ms | Open ms | Futex ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| source | kujo | cold | 1 | 0 | 30 | 3.289 | 1.556 | 0.000 |
| source | baseline-kujo | cold | 1 | 0 | 30 | 3.595 | 1.492 | 0.000 |
| source | kujo-fd | cold | 1 | 0 | 30 | 3.308 | 1.573 | 0.000 |
| source | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.214 | 1.692 | 0.000 |
| source | bfd | cold | 1 | 0 | 30 | 3.102 | 1.449 | 0.000 |
| source | kujo | warm | 1 | 0 | 30 | 0.802 | 0.483 | 0.000 |
| source | baseline-kujo | warm | 1 | 0 | 30 | 0.831 | 0.494 | 0.000 |
| source | kujo-fd | warm | 1 | 0 | 30 | 0.805 | 0.495 | 0.000 |
| source | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.846 | 0.562 | 0.000 |
| source | bfd | warm | 1 | 0 | 30 | 0.830 | 0.514 | 0.000 |
| source | kujo | cold | 8 | 0 | 30 | 3.073 | 1.503 | 0.000 |
| source | baseline-kujo | cold | 8 | 0 | 30 | 3.181 | 1.498 | 0.000 |
| source | kujo-fd | cold | 8 | 0 | 30 | 3.253 | 1.625 | 0.000 |
| source | baseline-kujo-fd | cold | 8 | 0 | 30 | 3.291 | 1.635 | 0.000 |
| source | bfd | cold | 8 | 7 | 30 | 4.435 | 2.745 | 7.851 |
| source | kujo | warm | 8 | 0 | 30 | 0.832 | 0.479 | 0.000 |
| source | baseline-kujo | warm | 8 | 0 | 30 | 0.826 | 0.515 | 0.000 |
| source | kujo-fd | warm | 8 | 0 | 30 | 0.834 | 0.490 | 0.000 |
| source | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.836 | 0.504 | 0.000 |
| source | bfd | warm | 8 | 7 | 30 | 1.501 | 0.727 | 5.407 |
| wide | kujo | cold | 1 | 0 | 8210 | 900.595 | 153.909 | 0.000 |
| wide | baseline-kujo | cold | 1 | 0 | 8210 | 903.802 | 150.587 | 0.000 |
| wide | kujo-fd | cold | 1 | 0 | 8210 | 900.592 | 149.201 | 0.000 |
| wide | baseline-kujo-fd | cold | 1 | 0 | 8210 | 933.292 | 165.395 | 0.000 |
| wide | bfd | cold | 1 | 0 | 8198 | 912.687 | 153.091 | 0.000 |
| wide | kujo | warm | 1 | 0 | 8210 | 221.254 | 109.743 | 0.000 |
| wide | baseline-kujo | warm | 1 | 0 | 8210 | 231.325 | 114.580 | 0.000 |
| wide | kujo-fd | warm | 1 | 0 | 8210 | 228.855 | 113.883 | 0.000 |
| wide | baseline-kujo-fd | warm | 1 | 0 | 8210 | 240.287 | 119.687 | 0.000 |
| wide | bfd | warm | 1 | 0 | 8198 | 224.369 | 112.630 | 0.000 |
| wide | kujo | cold | 8 | 7 | 8210 | 1263.276 | 206.928 | 4.992 |
| wide | baseline-kujo | cold | 8 | 7 | 8210 | 1206.091 | 232.767 | 8.957 |
| wide | kujo-fd | cold | 8 | 7 | 8210 | 1237.686 | 225.699 | 5.280 |
| wide | baseline-kujo-fd | cold | 8 | 7 | 8210 | 1246.855 | 205.301 | 6.591 |
| wide | bfd | cold | 8 | 7 | 8198 | 1280.077 | 213.894 | 7.125 |
| wide | kujo | warm | 8 | 7 | 8210 | 362.247 | 181.984 | 4.387 |
| wide | baseline-kujo | warm | 8 | 7 | 8210 | 360.671 | 180.758 | 4.769 |
| wide | kujo-fd | warm | 8 | 7 | 8210 | 361.783 | 183.210 | 3.475 |
| wide | baseline-kujo-fd | warm | 8 | 7 | 8210 | 360.922 | 180.883 | 4.582 |
| wide | bfd | warm | 8 | 7 | 8198 | 358.758 | 185.097 | 5.302 |
| source-default | kujo | cold | 1 | 0 | 30 | 3.105 | 3.925 | 0.000 |
| source-default | baseline-kujo | cold | 1 | 0 | 30 | 3.346 | 4.018 | 0.000 |
| source-default | kujo-fd | cold | 1 | 0 | 30 | 3.592 | 3.922 | 0.000 |
| source-default | baseline-kujo-fd | cold | 1 | 0 | 30 | 3.158 | 3.937 | 0.000 |
| source-default | bfd | cold | 1 | 0 | 30 | 3.449 | 3.821 | 0.000 |
| source-default | kujo | warm | 1 | 0 | 30 | 0.867 | 0.983 | 0.000 |
| source-default | baseline-kujo | warm | 1 | 0 | 30 | 1.183 | 1.641 | 0.000 |
| source-default | kujo-fd | warm | 1 | 0 | 30 | 0.824 | 0.926 | 0.000 |
| source-default | baseline-kujo-fd | warm | 1 | 0 | 30 | 0.815 | 0.961 | 0.000 |
| source-default | bfd | warm | 1 | 0 | 30 | 1.056 | 0.943 | 0.000 |
| source-default | kujo | cold | 8 | 0 | 30 | 3.153 | 3.884 | 0.000 |
| source-default | baseline-kujo | cold | 8 | 0 | 30 | 3.271 | 3.864 | 0.000 |
| source-default | kujo-fd | cold | 8 | 0 | 30 | 3.160 | 3.731 | 0.000 |
| source-default | baseline-kujo-fd | cold | 8 | 0 | 30 | 3.969 | 4.222 | 0.000 |
| source-default | bfd | cold | 8 | 7 | 30 | 4.717 | 5.069 | 6.190 |
| source-default | kujo | warm | 8 | 0 | 30 | 0.787 | 0.906 | 0.000 |
| source-default | baseline-kujo | warm | 8 | 0 | 30 | 0.833 | 0.910 | 0.000 |
| source-default | kujo-fd | warm | 8 | 0 | 30 | 0.765 | 0.887 | 0.000 |
| source-default | baseline-kujo-fd | warm | 8 | 0 | 30 | 0.827 | 0.999 | 0.000 |
| source-default | bfd | warm | 8 | 7 | 30 | 1.260 | 1.254 | 3.941 |
| generated-default | kujo | cold | 1 | 0 | 314 | 37.063 | 32.422 | 0.000 |
| generated-default | baseline-kujo | cold | 1 | 0 | 314 | 38.416 | 32.497 | 0.000 |
| generated-default | kujo-fd | cold | 1 | 0 | 314 | 35.608 | 31.934 | 0.000 |
| generated-default | baseline-kujo-fd | cold | 1 | 0 | 314 | 36.543 | 32.814 | 0.000 |
| generated-default | bfd | cold | 1 | 0 | 314 | 37.413 | 33.992 | 0.000 |
| generated-default | kujo | warm | 1 | 0 | 314 | 15.641 | 8.053 | 0.000 |
| generated-default | baseline-kujo | warm | 1 | 0 | 314 | 14.551 | 7.498 | 0.000 |
| generated-default | kujo-fd | warm | 1 | 0 | 314 | 11.203 | 5.621 | 0.000 |
| generated-default | baseline-kujo-fd | warm | 1 | 0 | 314 | 9.653 | 4.759 | 0.000 |
| generated-default | bfd | warm | 1 | 0 | 314 | 9.728 | 4.682 | 0.000 |
| generated-default | kujo | cold | 8 | 7 | 314 | 117.919 | 89.317 | 149.571 |
| generated-default | baseline-kujo | cold | 8 | 7 | 314 | 104.624 | 73.276 | 151.646 |
| generated-default | kujo-fd | cold | 8 | 7 | 314 | 114.179 | 88.578 | 156.354 |
| generated-default | baseline-kujo-fd | cold | 8 | 7 | 314 | 127.550 | 83.829 | 145.640 |
| generated-default | bfd | cold | 8 | 7 | 314 | 124.728 | 81.959 | 131.070 |
| generated-default | kujo | warm | 8 | 7 | 314 | 14.484 | 7.077 | 88.959 |
| generated-default | baseline-kujo | warm | 8 | 7 | 314 | 14.749 | 6.808 | 91.315 |
| generated-default | kujo-fd | warm | 8 | 7 | 314 | 13.983 | 6.808 | 101.243 |
| generated-default | baseline-kujo-fd | warm | 8 | 7 | 314 | 14.906 | 7.120 | 101.462 |
| generated-default | bfd | warm | 8 | 7 | 314 | 14.275 | 6.455 | 75.115 |
