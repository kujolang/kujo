Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50487222068 | 140 | 143 | 283 | 53 | 3 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 3.0455 | 3.3604 | 14.3414 | 20.1380 | 12.7493 | 16.2572 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 2 | 191.0883 | -706.7324 | 119.9562 | 1237.3303 | 106.8887 | 563.8453 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 51.6114 | 55.6047 | 71.3879 | 93.4566 | 31.1477 | 43.5545 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 2 | 116.1120 | 199.9973 | 314.7033 | 590.9684 | 331.1890 | 407.0286 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | 85.9408 | -324.4881 | 1055.3294 | 2543.6114 | 1012.3244 | 1920.6541 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 9.5238 | 30.2883 | 156.0294 | 245.4642 | 129.4754 | 242.1778 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 26.7862 | -1.0997 | 223.1363 | 254.4806 | 129.4754 | 242.1778 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2 | 63.4181 | -31.3983 | 184.2002 | 570.1305 | 212.9396 | 407.3834 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 2 | 15.6595 | -8.8900 | 144.8831 | 279.0704 | 120.3037 | 236.2280 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 1 | 133.0244 | 129.0340 | 11.4212 | 188.9022 | 11.7647 | 329.5471 |
| Synthetic cold | kujo-source | all | 1 | Kujo fd | 1 | 3.3686 | -2.3166 | 6.9824 | 30.5059 | 9.5881 | 12.2571 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 2.5198 | 3.8396 | 7.3239 | 40.9833 | 9.0128 | 10.0861 |
| Synthetic cold | kujo-source | startup | 1 | kujo find | 1 | 2.8677 | 3.8353 | 5.6842 | 71.9539 | 6.3841 | 71.9103 |
| Synthetic cold | kujo-source | all | 8 | Kujo fd | 1 | 19.4841 | 32.1016 | 6.5276 | 211.7345 | 11.4853 | 48.4004 |
| Synthetic cold | kujo-source | regex | 8 | kujo find | 1 | 88.7311 | 91.1285 | 7.9338 | 112.8884 | 9.0613 | 103.4148 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 0.3802 | -3.8229 | 13.1440 | 17.6729 | 12.7493 | 16.2572 |
| Synthetic cold | kujo-source | traversal-only | 8 | Kujo fd | 1 | 3.6253 | 5.5896 | 6.1011 | 14.4710 | 8.0532 | 8.9956 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 1 | 18.2791 | 32.6452 | 100.0468 | 184.3220 | 115.3980 | 188.2160 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 116.6151 | -528.2529 | 236.2681 | 1027.9886 | 266.4458 | 2570.8174 |
| Synthetic cold | generated-30000 | first | 1 | kujo find | 1 | 19.4776 | 12.4501 | 7.1414 | 90.1591 | 6.9544 | 7.4600 |
| Synthetic cold | generated-30000 | all | 8 | Kujo fd | 1 | 81.4652 | 86.8311 | 37.3600 | 141.2880 | 29.6684 | 78.1952 |
| Synthetic cold | generated-30000 | extension | 8 | Kujo fd | 1 | 38.4673 | 44.1531 | 52.9117 | 157.1506 | 31.1477 | 43.5545 |
| Synthetic cold | generated-30000 | metadata | 8 | kujo find | 1 | 27.3956 | 2.2554 | 109.9507 | 211.6930 | 86.8357 | 95.5138 |
| Synthetic cold | generated-30000 | metadata | 8 | Kujo fd | 1 | 23.7263 | 6.4076 | 72.0317 | 120.4196 | 86.8357 | 95.5138 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 1 | 14.8709 | 19.4662 | 36.8612 | 100.0237 | 45.1925 | 59.4520 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 312.3538 | -283.3367 | 1244.7338 | 2908.8932 | 1363.8454 | 1865.1260 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 327.6800 | -23.1903 | 1006.8078 | 2034.2722 | 1012.3244 | 1920.6541 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 405.9954 | 24.6919 | 1836.4921 | 3302.4093 | 1557.7970 | 2900.9151 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 330.3254 | 228.3454 | 1951.4932 | 3490.4649 | 1557.7970 | 2900.9151 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1 | 67.7888 | 7.9681 | 170.9620 | 257.2250 | 151.2941 | 478.1837 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 1 | 74.7413 | 1.7885 | 158.8195 | 394.2394 | 151.2941 | 478.1837 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 1 | 27.0151 | -13.0493 | 161.1484 | 299.6183 | 208.2765 | 315.6816 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 1 | 154.6972 | 231.4986 | 198.1860 | 484.5350 | 143.9145 | 581.1399 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1 | 107.6321 | 7.1982 | 147.0541 | 566.7384 | 143.9145 | 581.1399 |
| Production cold | linux-6.12 | metadata | 8 | kujo find | 1 | 91.4473 | 56.6565 | 377.7283 | 634.0095 | 274.3753 | 667.0103 |
| Production cold | linux-6.12 | metadata | 8 | Kujo fd | 1 | 58.7191 | -42.1637 | 306.8211 | 431.5067 | 274.3753 | 667.0103 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 499.0614 | 659.0378 | 927.0127 | 2154.3848 | 779.4955 | 2041.6970 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 175.0495 | 282.7999 | 894.2646 | 2849.9585 | 779.4955 | 2041.6970 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 42.0161 | -104.2160 | 820.9111 | 948.3756 | 773.0880 | 1024.3920 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 26.5925 | -59.5942 | 724.7181 | 1081.0223 | 773.0880 | 1024.3920 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 800.9961 | 695.0192 | 890.0123 | 3233.5357 | 973.8619 | 2843.5646 |
| Production cold | kubernetes-v1.32.0 | first | 1 | Kujo fd | 1 | 0.6771 | 2.6078 | 4.9456 | 23.5289 | 7.8141 | 10.8543 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 5.0923 | 24.2275 | 128.3003 | 731.0864 | 120.1085 | 233.5902 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 47.7854 | 43.4414 | 138.6101 | 971.1484 | 212.9396 | 407.3834 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 90.5688 | 19.0985 | 178.9048 | 270.4285 | 120.3037 | 236.2280 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 1 | 188.0583 | 229.2926 | 69.2967 | 1500.7701 | 676.7517 | 2157.5270 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 524.7324 | 639.5870 | 835.2983 | 3003.7192 | 721.2803 | 1911.8479 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 165.6345 | 450.8908 | 935.9515 | 4051.0559 | 721.2803 | 1911.8479 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 687.7630 | 192.4525 | 655.2606 | 2499.7475 | 712.2407 | 1488.0537 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 247.1170 | -505.2821 | 841.0376 | 2831.7907 | 712.2407 | 1488.0537 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 205.4890 | 480.3488 | 708.1698 | 1680.2080 | 764.5262 | 2958.9264 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 62.1172 | 76.2092 | 90.1579 | 301.4574 | 118.6716 | 552.1180 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 1 | 9.3821 | -9.3624 | 99.8602 | 799.0027 | 103.5166 | 295.2194 |
