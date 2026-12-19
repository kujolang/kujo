Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50316867747 | 150 | 159 | 309 | 27 | 2 |
| 50405643221 | 142 | 142 | 284 | 52 | 3 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 1 | kujo find | 2 | 3.2115 | 3.1466 | 13.5532 | 36.0330 | 10.8807 | 21.3210 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 2 | 4.8916 | 6.9237 | 12.5807 | 133.4955 | 13.8798 | 20.3073 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 0.2857 | 0.4270 | 8.4582 | 10.0068 | 7.9662 | 28.8161 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2 | 27.9610 | 27.1233 | 46.5062 | 205.6382 | 49.0345 | 126.4353 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2 | 20.5028 | 35.1918 | 828.6121 | 943.1635 | 873.9004 | 926.3633 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 2 | 255.0076 | 33.0079 | 1057.2686 | 1610.6164 | 732.7684 | 1048.4976 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 2 | 44.0761 | 61.8258 | 872.8420 | 2161.9400 | 830.7471 | 958.9205 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | 31.3428 | 56.4445 | 717.9591 | 1029.2881 | 726.8519 | 934.8111 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 2 | 155.1103 | -55.6330 | 572.7635 | 977.5341 | 587.4646 | 1568.9166 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 2 | 2.1153 | 50.3882 | 607.0117 | 716.5374 | 622.5970 | 846.2310 |
| Synthetic warm | kujo-source | default | 8 | kujo find | 1 | 0.1187 | 0.4623 | 1.2831 | 1.7381 | 1.5444 | 1.6122 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0675 | 0.0418 | 1.5560 | 1.6917 | 1.5415 | 1.6158 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0153 | 0.0050 | 1.5357 | 1.5751 | 1.5415 | 1.6158 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 7.2927 | 7.1512 | 9.2544 | 18.3548 | 9.2602 | 354.5350 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 1 | 0.0661 | -0.1036 | 8.1940 | 8.6019 | 8.3005 | 10.8907 |
| Synthetic cold | kujo-source | startup | 8 | kujo find | 1 | 0.5585 | 2.3430 | 4.2490 | 10.7850 | 6.0923 | 19.4040 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 37.1278 | 27.1239 | 127.5687 | 140.8576 | 100.4611 | 116.4517 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 1 | 17.0244 | 20.7293 | 96.6012 | 173.2287 | 100.4611 | 116.4517 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1 | 6.9993 | 9.2207 | 104.9478 | 119.5838 | 99.3699 | 118.9911 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 1 | 3.8639 | 16.6233 | 112.8487 | 130.0694 | 99.8068 | 147.3653 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 1 | 2.0932 | -24.0043 | 265.5840 | 293.2295 | 272.6243 | 340.9565 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 1 | 3.2408 | 4.1499 | 27.7137 | 42.4966 | 28.6920 | 59.1692 |
| Synthetic cold | generated-30000 | metadata | 8 | kujo find | 1 | 8.7129 | 14.5217 | 71.5128 | 107.6219 | 75.9885 | 87.0904 |
| Synthetic cold | generated-30000 | sorted | 8 | kujo find | 1 | 10.2126 | 14.9954 | 39.5724 | 130.2172 | 40.2589 | 64.0097 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 1.2958 | -1.6044 | 51.3119 | 52.8174 | 51.0310 | 52.4851 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 1.5504 | -1.4354 | 52.7087 | 53.2095 | 51.0310 | 52.4851 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 13.1036 | 9.4484 | 858.0533 | 966.7384 | 873.9004 | 926.3633 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 106.2240 | 107.8472 | 864.2848 | 1708.1804 | 812.4738 | 1346.1113 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 65.1979 | 14.6677 | 807.3801 | 1011.5253 | 812.4738 | 1346.1113 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 67.5087 | 28.9709 | 1323.8213 | 2009.1897 | 1316.6510 | 1475.6986 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 1 | 99.9668 | 76.9288 | 867.1941 | 1922.9200 | 870.0193 | 1538.3437 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 123.1074 | 93.2898 | 868.6733 | 1289.9685 | 858.3549 | 979.4969 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 1 | 26.6778 | 30.0289 | 217.7829 | 515.0548 | 132.8270 | 503.3020 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | 0.2419 | -1.4260 | 250.8258 | 295.6108 | 258.2416 | 301.5922 |
| Production cold | linux-6.12 | metadata | 8 | kujo find | 1 | 0.3003 | 0.9616 | 251.8585 | 446.6228 | 250.7804 | 399.2593 |
| Production cold | linux-6.12 | metadata | 8 | Kujo fd | 1 | 88.8348 | -4.5990 | 257.2814 | 525.3191 | 250.7804 | 399.2593 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 83.6086 | 79.7471 | 763.2997 | 915.1825 | 748.7307 | 1054.5191 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 96.1940 | 75.4546 | 720.0517 | 1061.1883 | 748.7307 | 1054.5191 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 64.4036 | 53.3166 | 723.1031 | 945.1321 | 710.2822 | 895.4370 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 23.5199 | -27.9789 | 716.5167 | 810.5199 | 710.2822 | 895.4370 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 1 | 63.9662 | 118.4583 | 715.7279 | 965.9985 | 712.4245 | 930.9473 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1 | 15.7243 | -23.2349 | 113.3859 | 249.0763 | 125.9158 | 240.4901 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 16.9363 | 50.8540 | 163.9177 | 1002.8991 | 106.9980 | 238.8047 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 2.7266 | 8.5208 | 225.8066 | 254.5946 | 227.0243 | 246.1956 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 3.6349 | -2.3333 | 142.0856 | 244.7223 | 223.9924 | 239.0957 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 1 | 9.1418 | 16.8545 | 185.2606 | 251.6580 | 223.9924 | 239.0957 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 13.0244 | 6.5338 | 129.3324 | 195.4674 | 149.7706 | 181.3860 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 1 | 9.4199 | 5.1544 | 162.1296 | 307.6556 | 138.7193 | 263.9280 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 1 | 13.8111 | -0.7650 | 154.0313 | 257.3873 | 168.9828 | 320.2204 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 1 | 5.2731 | -5.6105 | 105.8994 | 245.9019 | 147.6999 | 190.8858 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 10.7977 | 16.9958 | 89.0277 | 191.2074 | 97.0812 | 196.7538 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 13.4522 | -26.8358 | 122.2703 | 190.3474 | 97.0812 | 196.7538 |
