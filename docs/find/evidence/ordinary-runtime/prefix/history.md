Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 49894139324 | 135 | 142 | 277 | 59 | 6 |
| 49913075190 | 149 | 160 | 309 | 27 | 3 |
| 49925514941 | 143 | 150 | 293 | 43 | 12 |
| 49936806723 | 142 | 153 | 295 | 41 | 5 |
| 49952613897 | 140 | 152 | 292 | 44 | 6 |
| 49961212755 | 138 | 135 | 273 | 63 | 3 |
| 49973336572 | 130 | 140 | 270 | 66 | 15 |
| 49981944844 | 140 | 151 | 291 | 45 | 8 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 8 | 1.4892 | 0.0908 | 12.3629 | 12.6666 | 11.0352 | 11.2866 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 8 | 1.0238 | -2.1353 | 38.9649 | 43.4746 | 35.5377 | 40.0480 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 7 | 0.0392 | 0.0782 | 1.0651 | 1.1842 | 1.0763 | 1.1485 |
| Synthetic cold | kujo-source | regex | 8 | kujo find | 7 | 0.8993 | 0.1408 | 9.4866 | 9.8820 | 8.7626 | 9.0336 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 7 | 1.2640 | 0.5321 | 10.0278 | 10.4559 | 8.9617 | 9.1904 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 7 | 1.4823 | 0.3717 | 10.5177 | 10.6751 | 8.5603 | 9.2622 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 7 | 12.8444 | 4.6148 | 818.4933 | 921.5936 | 806.0901 | 871.5572 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 7 | 14.1991 | 41.9100 | 804.4423 | 894.5331 | 791.4581 | 919.1650 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 7 | 4.1154 | -13.5918 | 132.1077 | 212.5123 | 177.2543 | 212.4486 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 6 | 0.3459 | -0.1147 | 9.6796 | 9.9784 | 8.9013 | 9.4502 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 6 | 0.3448 | 0.2995 | 14.3048 | 14.5097 | 13.8252 | 14.1341 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 6 | 0.8887 | 1.5399 | 48.0719 | 49.1436 | 47.6118 | 51.8099 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 6 | 21.8666 | -40.1032 | 810.2613 | 852.1983 | 813.5984 | 912.8931 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 5 | 4.9607 | -19.2276 | 13.7394 | 25.2891 | 14.4414 | 40.6704 |
| Synthetic cold | kujo-source | all | 8 | kujo find | 5 | 0.6897 | 0.0403 | 9.5248 | 9.6506 | 8.8632 | 8.9123 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 5 | 27.9352 | 59.0643 | 854.7486 | 1072.4359 | 867.9018 | 1071.1003 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 5 | 0.0933 | 36.2317 | 854.1089 | 1032.3833 | 867.9018 | 1071.1003 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 5 | 35.0602 | 10.3749 | 792.8039 | 889.8219 | 778.6794 | 830.9688 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 5 | 13.2756 | 14.7887 | 618.6284 | 665.6742 | 620.0050 | 668.8385 |
| Synthetic warm | kujo-source | default | 1 | Kujo fd | 4 | 0.0073 | 0.0623 | 1.0183 | 1.1490 | 1.0763 | 1.1485 |
| Synthetic cold | kujo-source | traversal-only | 8 | Kujo fd | 4 | 0.3046 | -0.0222 | 9.1113 | 9.5625 | 8.5603 | 9.2622 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 4 | 6.1850 | 34.7843 | 891.3189 | 1060.1455 | 895.6931 | 1019.5963 |
| Production cold | linux-6.12 | all | 1 | kujo find | 4 | 57.5473 | 75.0480 | 966.5985 | 1157.4095 | 915.3687 | 959.7370 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 4 | 55.8785 | 32.7263 | 935.3099 | 1012.8305 | 915.3687 | 959.7370 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 4 | 19.2581 | 51.2404 | 1103.3727 | 1255.0406 | 1157.9360 | 1195.3782 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 4 | 7.8877 | 8.3242 | 172.7973 | 237.5908 | 182.5887 | 236.8592 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 4 | 11.5886 | -45.3377 | 798.2508 | 855.8354 | 813.5984 | 912.8931 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 4 | 34.9786 | 26.7123 | 797.8558 | 869.6143 | 778.6794 | 830.9688 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 4 | 0.1870 | -15.2123 | 129.2732 | 219.6743 | 186.5961 | 209.4682 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 4 | 13.4172 | 10.1389 | 639.5847 | 694.8175 | 643.2521 | 705.7182 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 4 | 0.3456 | -11.4466 | 619.8077 | 665.3318 | 620.0050 | 668.8385 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 3 | 77.5936 | 91.9949 | 1107.1694 | 1287.1676 | 1157.9360 | 1195.3782 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 3 | 3.2598 | -0.0975 | 253.1659 | 282.9974 | 262.4306 | 291.5036 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 3 | 8.9458 | 2.9661 | 150.4798 | 280.0629 | 225.7775 | 291.1017 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 3 | 4.7838 | -14.0093 | 812.4860 | 895.4652 | 806.0901 | 871.5572 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 3 | 1.9256 | 9.9443 | 200.0276 | 208.4269 | 192.9081 | 219.8778 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 3 | 33.5318 | 25.3465 | 653.3692 | 703.1092 | 643.2521 | 705.7182 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 2 | 0.1085 | -0.0269 | 11.1695 | 11.9988 | 11.0169 | 11.3737 |
| Synthetic cold | generated-30000 | metadata | 1 | kujo find | 2 | 0.5969 | 4.0861 | 191.7420 | 197.9420 | 193.3301 | 201.7276 |
| Production cold | linux-6.12 | default | 1 | kujo find | 2 | 13.6758 | 40.4874 | 943.0953 | 1267.6785 | 895.6931 | 1019.5963 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 2 | 6.9824 | 4.0465 | 151.3299 | 292.6284 | 225.7775 | 291.1017 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 2 | 3.0082 | -5.6287 | 120.7774 | 197.4244 | 188.0443 | 216.7523 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 2 | 7.0051 | 1.4972 | 193.4688 | 207.2028 | 188.0443 | 216.7523 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 2 | 25.5470 | 23.0334 | 640.2615 | 745.5971 | 644.6406 | 727.8108 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 19.8290 | 39.6144 | 672.6966 | 738.6003 | 644.6406 | 727.8108 |
