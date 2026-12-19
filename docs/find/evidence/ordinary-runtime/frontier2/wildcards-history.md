Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50316867747 | 150 | 159 | 309 | 27 | 2 |
| 50391958589 | 132 | 140 | 272 | 64 | 5 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.7805 | 1.9011 | 11.3639 | 23.0812 | 11.3665 | 17.2906 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 2 | 0.8677 | 1.2334 | 13.0938 | 26.3430 | 12.9965 | 16.8510 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 0.0345 | -2.9507 | 8.5697 | 10.0398 | 8.4894 | 9.5094 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2 | 41.8035 | 34.7862 | 59.0974 | 210.4129 | 51.7453 | 101.4717 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 2 | 2.1417 | -15.8349 | 28.0982 | 111.2277 | 27.5664 | 31.1799 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 29.2772 | 22.5308 | 28.0168 | 115.5786 | 31.7842 | 85.7130 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 879.1395 | 1080.6919 | 1370.5850 | 4864.5411 | 1650.6715 | 5752.2818 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 2 | 580.9996 | 491.0809 | 1362.6183 | 2510.3999 | 776.9082 | 4578.4239 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | 142.6660 | -702.9395 | 1022.0276 | 2381.4966 | 1000.2854 | 2618.0514 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 2 | 491.8433 | 613.2435 | 1182.0416 | 2073.6056 | 1000.2854 | 2618.0514 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 2 | 1227.4867 | 652.1960 | 1214.4736 | 3961.7541 | 724.1777 | 1421.9501 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 2 | 783.9863 | 921.4697 | 903.9555 | 2736.4975 | 724.1777 | 1421.9501 |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 1 | 0.2648 | 0.3269 | 2.4393 | 3.0619 | 2.4861 | 2.5583 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0859 | 0.0615 | 1.6070 | 1.6464 | 1.5509 | 1.6395 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0012 | -0.0401 | 1.5325 | 1.6489 | 1.5509 | 1.6395 |
| Synthetic cold | kujo-source | all | 1 | kujo find | 1 | 1.2822 | 2.7456 | 8.1265 | 12.1068 | 9.6037 | 15.5599 |
| Synthetic cold | kujo-source | extension | 1 | Kujo fd | 1 | 0.6837 | 2.8770 | 7.3806 | 10.9469 | 9.3631 | 14.0229 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 2.2305 | -0.6967 | 12.8552 | 26.2748 | 11.0326 | 12.9565 |
| Synthetic cold | kujo-source | regex | 8 | Kujo fd | 1 | 11.0133 | 12.5516 | 6.0956 | 31.0753 | 8.1513 | 9.8626 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 1 | 0.5768 | -2.9589 | 9.5889 | 9.8193 | 8.7240 | 10.7326 |
| Synthetic cold | kujo-source | traversal-only | 8 | Kujo fd | 1 | 8.2108 | 10.0646 | 6.8333 | 55.3694 | 8.4894 | 9.5094 |
| Synthetic cold | generated-30000 | default | 1 | Kujo fd | 1 | 226.0858 | 180.0195 | 121.9026 | 486.4651 | 51.7453 | 101.4717 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 45.5395 | 27.6435 | 125.6146 | 207.8443 | 113.7326 | 160.7582 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 1 | 144.9163 | 85.6471 | 207.8845 | 302.7906 | 113.7326 | 160.7582 |
| Synthetic cold | generated-30000 | metadata | 1 | kujo find | 1 | 15.6561 | 22.5045 | 364.7326 | 530.0485 | 391.8720 | 434.9067 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 9.7815 | 16.7161 | 112.0506 | 195.4752 | 125.9929 | 161.2678 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 44.1810 | 55.6886 | 114.4136 | 321.8328 | 125.9929 | 161.2678 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 1 | 37.6192 | 20.3436 | 133.7703 | 279.4936 | 98.4795 | 145.6559 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 1 | 52.1394 | 28.8703 | 133.3919 | 509.8189 | 98.4795 | 145.6559 |
| Synthetic cold | generated-30000 | extension | 8 | Kujo fd | 1 | 1.5188 | 5.6424 | 26.4274 | 50.1431 | 31.7842 | 85.7130 |
| Synthetic cold | generated-30000 | regex | 8 | kujo find | 1 | 13.1667 | 18.6965 | 30.3279 | 46.5155 | 31.0912 | 38.3524 |
| Synthetic cold | generated-30000 | regex | 8 | Kujo fd | 1 | 12.4503 | 18.1059 | 25.6401 | 105.5636 | 31.0912 | 38.3524 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 1 | 75.5734 | 77.8690 | 38.2997 | 169.6199 | 45.3034 | 108.4481 |
| Synthetic cold | generated-30000 | first | 8 | kujo find | 1 | 3.4249 | 5.6951 | 6.8478 | 188.6058 | 7.3147 | 9.1542 |
| Million entries warm | generated-1000000 | all | 1 | kujo find | 1 | 244.1904 | 0.1525 | 740.5123 | 1427.9013 | 617.1684 | 635.0997 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 1 | 121.5470 | 67.6724 | 313.8656 | 555.7683 | 333.1844 | 341.1103 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 1.9507 | -1.4832 | 53.2568 | 55.0231 | 51.4848 | 52.4081 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 2.0467 | -1.4825 | 53.2215 | 54.0710 | 51.4848 | 52.4081 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 260.1834 | 691.1310 | 931.5133 | 2835.0760 | 1044.9982 | 1935.9420 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 1108.3792 | 1928.4673 | 1034.8540 | 3824.8905 | 1550.5477 | 2627.2913 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 477.7837 | 601.5609 | 1714.6551 | 4440.8090 | 1550.5477 | 2627.2913 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 1 | 628.4160 | -47.2315 | 1576.4638 | 3136.5176 | 1650.6715 | 5752.2818 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 1 | 41.0569 | 14.6456 | 218.2482 | 382.3046 | 194.0493 | 795.2480 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 23.1657 | -123.3360 | 209.7238 | 381.2047 | 150.3603 | 444.9084 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 1 | 80.3652 | -36.5346 | 155.6442 | 684.6329 | 150.3603 | 444.9084 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 166.1724 | 253.6580 | 942.1519 | 2853.2411 | 844.0086 | 2721.9683 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 223.6733 | -34.9542 | 1135.5738 | 1587.6058 | 1001.5876 | 2443.1976 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 451.1603 | 117.4356 | 1198.5757 | 2350.1469 | 1001.5876 | 2443.1976 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 162.6267 | -279.0932 | 1215.4745 | 1697.6021 | 778.7055 | 1878.6895 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 604.6514 | 397.3194 | 1475.3740 | 1963.3666 | 776.9082 | 4578.4239 |
| Production cold | kubernetes-v1.32.0 | first | 1 | kujo find | 1 | 0.7994 | 2.3476 | 6.3363 | 49.5001 | 7.2563 | 8.6411 |
| Production cold | kubernetes-v1.32.0 | first | 1 | Kujo fd | 1 | 0.1453 | 2.1145 | 5.2443 | 207.0947 | 7.2563 | 8.6411 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1 | 9.5168 | 0.9825 | 160.9196 | 576.8943 | 154.8675 | 302.6729 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 1 | 26.9775 | 29.3527 | 140.8402 | 257.6491 | 154.8675 | 302.6729 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 1 | 57.7743 | 93.6950 | 149.3395 | 539.6241 | 169.1497 | 681.5988 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 6.1143 | 41.5753 | 133.7084 | 542.6605 | 114.5479 | 347.1615 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 15.2256 | -1.4193 | 141.7057 | 339.0030 | 138.2960 | 721.7442 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 1 | 66.0877 | 39.1893 | 137.2436 | 762.8815 | 138.2960 | 721.7442 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 46.0639 | 5.8347 | 234.6063 | 527.9679 | 144.0961 | 696.1443 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 0.5820 | 28.0577 | 106.7186 | 211.1966 | 106.5738 | 263.1031 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 1 | 24.1125 | 70.0972 | 146.3386 | 268.1141 | 104.3367 | 357.4984 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1 | 18.0158 | 24.5200 | 92.6251 | 455.0435 | 104.3367 | 357.4984 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 169.0314 | 116.6115 | 135.1000 | 479.8635 | 120.3654 | 1026.4011 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 154.2328 | 117.5314 | 91.1030 | 355.3916 | 120.3654 | 1026.4011 |
