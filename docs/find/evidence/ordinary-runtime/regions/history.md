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
| 49993507233 | 143 | 155 | 298 | 38 | 7 |
| 50006302012 | 143 | 151 | 294 | 42 | 6 |
| 50044770435 | 143 | 155 | 298 | 38 | 4 |
| 50060635378 | 146 | 152 | 298 | 38 | 2 |
| 50073174664 | 146 | 153 | 299 | 37 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 12 | 0.2658 | -1.7514 | 10.7594 | 11.1036 | 10.5563 | 10.8621 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 12 | 1.3968 | 0.0447 | 33.7579 | 34.8923 | 32.9664 | 33.6146 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 11 | 0.4521 | -0.8866 | 10.3850 | 10.6347 | 10.0473 | 10.4110 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 9 | 5.0526 | -26.4949 | 873.5260 | 939.2737 | 890.6862 | 959.4117 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 8 | 7.0450 | 2.6930 | 946.0227 | 995.0927 | 925.2130 | 954.2013 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 7 | 27.7480 | -17.1519 | 1098.9136 | 1189.6402 | 1081.8973 | 1131.4959 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 7 | 6.8401 | -14.0185 | 935.3930 | 980.2045 | 922.8558 | 974.0459 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 7 | 47.2421 | 12.0584 | 925.1026 | 1005.4075 | 878.7573 | 988.3101 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 6 | 17.5956 | -12.2916 | 1020.6968 | 1125.6812 | 1039.7091 | 1142.4403 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 6 | 5.0034 | 0.1514 | 151.1363 | 294.2780 | 264.4634 | 275.4630 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 6 | 5.6285 | 1.9165 | 249.0636 | 284.6994 | 264.4634 | 275.4630 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 6 | 3.3788 | -13.2736 | 920.9339 | 1006.8668 | 878.7573 | 988.3101 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 6 | 7.3601 | 11.6603 | 843.9319 | 871.3336 | 815.8784 | 856.4266 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 6 | 2.9256 | 15.2082 | 833.7630 | 858.6225 | 815.8784 | 856.4266 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 5 | 8.6994 | -2.9453 | 1112.0004 | 1164.9597 | 1052.8243 | 1175.4265 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 5 | 0.5024 | -3.4699 | 172.2511 | 301.7060 | 274.9377 | 291.6033 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 5 | 28.3013 | 13.5832 | 932.7750 | 1003.1410 | 925.2130 | 954.2013 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 5 | 3.4084 | 1.4808 | 967.0486 | 1053.6159 | 966.5746 | 1030.0372 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 5 | 2.6475 | 0.9954 | 180.1192 | 241.5912 | 236.4392 | 246.2693 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 5 | 2.1791 | 2.1886 | 152.3888 | 239.3673 | 226.3815 | 252.3840 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 5 | 2.8664 | 1.6677 | 131.6963 | 257.4739 | 217.6227 | 255.9482 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 4 | 0.1197 | 2.9263 | 131.5223 | 133.8505 | 131.9773 | 136.7307 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 4 | 2.9981 | 3.5050 | 31.0115 | 46.3655 | 30.8304 | 34.7828 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 4 | 0.7293 | 1.1668 | 31.2293 | 51.5277 | 30.8304 | 34.7828 |
| Production cold | linux-6.12 | default | 1 | kujo find | 4 | 6.9252 | 13.3970 | 1091.8489 | 1165.0462 | 1058.3925 | 1175.9673 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 4 | 1.2459 | -5.3643 | 210.5676 | 288.0121 | 263.4908 | 279.7628 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 4 | 6.3032 | 2.7788 | 132.8653 | 198.0452 | 135.8797 | 188.6694 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 3 | 3.7084 | 2.2358 | 1075.4519 | 1136.2973 | 1052.8243 | 1175.4265 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 3 | 0.6120 | -1.7793 | 225.7925 | 248.9090 | 220.9875 | 239.5176 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 3 | 17.9049 | 2.5266 | 135.3961 | 184.3834 | 140.4290 | 182.6894 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 3 | 0.2411 | -3.6318 | 104.8181 | 184.0220 | 139.8005 | 187.8083 |
| Production warm | linux-6.12 | startup | 8 | Kujo fd | 2 | 0.0045 | -0.3257 | 0.6857 | 4.6789 | 0.6973 | 1.8730 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 2 | 6.0762 | -2.2609 | 153.2819 | 199.4394 | 135.8797 | 188.6694 |
| Production warm | linux-6.12 | sorted | 8 | Kujo fd | 1 | 6.8228 | 7.1565 | 37.6896 | 43.3423 | 33.7028 | 37.6033 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 3.6796 | -5.6561 | 117.5519 | 246.8515 | 223.8680 | 239.9328 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 3.1258 | 1.0661 | 202.4174 | 237.1896 | 223.8680 | 239.9328 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 2.5304 | 17.2851 | 115.3658 | 168.1722 | 140.4290 | 182.6894 |
