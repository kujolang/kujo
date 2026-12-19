Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50519254092 | 139 | 143 | 282 | 54 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 2.1755 | 2.5740 | 15.9325 | 30.7941 | 15.4050 | 16.3061 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 2 | 26.1565 | 27.6429 | 150.0665 | 182.8386 | 125.2345 | 326.4563 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 2 | 0.2256 | -2.9403 | 29.2799 | 38.6174 | 29.4366 | 46.7443 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 5.5342 | 5.2791 | 27.1632 | 45.1125 | 26.5521 | 36.4185 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 2 | 21.1783 | 24.3555 | 819.1063 | 1042.0540 | 763.9695 | 864.5618 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2 | 87.5598 | 7.2757 | 764.1686 | 930.5974 | 763.9695 | 864.5618 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 21.8664 | 22.6593 | 146.2631 | 666.5601 | 152.7263 | 251.2864 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2 | 11.2836 | -1.2960 | 194.9516 | 235.0900 | 218.9103 | 238.1168 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 2 | 108.4444 | 61.0249 | 587.1948 | 1014.6852 | 613.0636 | 826.6137 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0363 | 0.0022 | 1.5609 | 1.6134 | 1.5345 | 1.5861 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0064 | 0.0264 | 1.5433 | 1.5926 | 1.5345 | 1.5861 |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 1 | 4.1539 | 6.1790 | 10.0911 | 17.5736 | 12.5043 | 44.3977 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 1 | 0.1834 | -0.3672 | 9.4507 | 10.9040 | 10.2819 | 10.8844 |
| Synthetic cold | kujo-source | metadata | 8 | Kujo fd | 1 | 4.7125 | 6.6545 | 8.2518 | 32.2814 | 10.2819 | 10.8844 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 0.0511 | 0.2494 | 15.4448 | 16.3665 | 15.4050 | 16.3061 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 1 | 2.1283 | 1.7611 | 49.2370 | 101.9047 | 49.3725 | 123.2881 |
| Synthetic cold | generated-30000 | default | 1 | Kujo fd | 1 | 72.5342 | 65.3151 | 62.2093 | 196.7077 | 49.3725 | 123.2881 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 55.6306 | 7.9591 | 107.4777 | 221.2330 | 107.8000 | 147.7900 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 1 | 5.7795 | 8.9865 | 127.6443 | 171.7002 | 126.1571 | 159.2732 |
| Synthetic cold | generated-30000 | metadata | 1 | kujo find | 1 | 109.5007 | 120.2588 | 381.7441 | 581.5461 | 298.0861 | 431.0948 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 14.9160 | -10.3976 | 118.7702 | 156.4402 | 119.7285 | 135.0133 |
| Synthetic cold | generated-30000 | regex | 8 | kujo find | 1 | 18.9212 | -0.2238 | 27.4145 | 51.5923 | 30.2313 | 36.1889 |
| Synthetic cold | generated-30000 | regex | 8 | Kujo fd | 1 | 6.5087 | 9.5972 | 34.7393 | 37.0973 | 30.2313 | 36.1889 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 1 | 6.6721 | 19.4205 | 28.3113 | 50.5170 | 28.7805 | 43.5647 |
| Synthetic cold | generated-30000 | traversal-only | 8 | Kujo fd | 1 | 13.5526 | 26.7951 | 24.0587 | 53.0241 | 28.7805 | 43.5647 |
| Million entries warm | generated-1000000 | all | 1 | kujo find | 1 | 42.5572 | 85.6873 | 574.4489 | 737.5803 | 615.0366 | 617.0098 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 1 | 0.8051 | 0.8750 | 0.8190 | 9.8023 | 0.8104 | 2.4166 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 93.5862 | -33.1809 | 926.2776 | 1243.6529 | 893.5880 | 949.8876 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 423.7520 | 376.5354 | 907.4688 | 1895.4182 | 893.5880 | 949.8876 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 87.3405 | 100.7561 | 1326.5992 | 1624.7854 | 1408.5683 | 2077.0790 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 180.8602 | 235.2554 | 983.0545 | 1335.5578 | 971.6169 | 1332.9762 |
| Production cold | linux-6.12 | all | 8 | kujo find | 1 | 10.7837 | 6.0166 | 164.5677 | 272.1686 | 136.5738 | 284.7560 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 1 | 15.3815 | -16.8309 | 214.0934 | 282.9144 | 136.5738 | 284.7560 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1 | 46.2544 | 69.7236 | 133.1879 | 377.4529 | 141.2561 | 287.9884 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | 43.5539 | -83.2081 | 134.2007 | 424.7354 | 141.2561 | 287.9884 |
| Production cold | linux-6.12 | metadata | 8 | kujo find | 1 | 28.2197 | 38.6594 | 249.6035 | 382.6078 | 256.9380 | 395.5395 |
| Production cold | linux-6.12 | metadata | 8 | Kujo fd | 1 | 123.0641 | -137.3513 | 301.3434 | 783.1961 | 256.9380 | 395.5395 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 1 | 2.8816 | 9.0919 | 165.8782 | 284.1501 | 248.5990 | 329.6702 |
| Production cold | linux-6.12 | first | 8 | kujo find | 1 | 0.8045 | 2.5268 | 7.0896 | 19.0018 | 9.1095 | 10.7370 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 6.4342 | 4.5335 | 730.3774 | 983.0246 | 758.6295 | 834.6831 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 21.7024 | -57.2722 | 743.0512 | 1178.4986 | 758.6295 | 834.6831 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 188.5495 | 191.6616 | 1049.0418 | 3537.9555 | 915.0245 | 1364.3570 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 1 | 308.6243 | 202.4965 | 969.0484 | 1695.1925 | 915.0245 | 1364.3570 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 41.5713 | -61.7710 | 761.1700 | 1510.5376 | 809.3770 | 1098.9464 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 244.5425 | 222.5818 | 862.1611 | 1398.4838 | 809.3770 | 1098.9464 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 1 | 0.8069 | 36.7305 | 203.0283 | 249.3577 | 121.2472 | 367.6164 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 1 | 284.8746 | 55.3856 | 63.6332 | 1259.3859 | 613.0636 | 826.6137 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 89.5028 | 95.6388 | 638.2286 | 744.6847 | 614.3943 | 646.9953 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 50.1280 | 37.2254 | 644.3446 | 906.2067 | 614.3943 | 646.9953 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 13.9332 | -3.8069 | 89.2783 | 171.3561 | 114.6867 | 186.4925 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 40.6421 | 16.4094 | 109.8616 | 182.6831 | 114.6867 | 186.4925 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1 | 27.4301 | -4.4840 | 123.1330 | 187.5559 | 110.3101 | 155.2534 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 27.5777 | 10.4562 | 137.7055 | 183.4326 | 105.6825 | 182.9978 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 9.5555 | -0.1523 | 85.1503 | 183.9654 | 105.6825 | 182.9978 |
