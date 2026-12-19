Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50415631181 | 151 | 161 | 312 | 24 | 0 |
| 50427309280 | 143 | 145 | 288 | 48 | 1 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.2347 | 3.0647 | 14.9341 | 19.3727 | 14.7733 | 25.1847 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | 160.3704 | 9.6642 | 940.7774 | 1429.1440 | 895.2595 | 1298.0174 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 2 | 93.1832 | 119.5456 | 904.2891 | 1182.0766 | 877.7904 | 1942.5353 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 22.0750 | -6.8268 | 902.5380 | 1452.6003 | 935.5911 | 1006.8613 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2 | 2.5505 | 7.7769 | 749.2279 | 784.4985 | 723.8920 | 830.6872 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 2 | 37.0539 | 13.2341 | 124.1464 | 255.1230 | 109.4485 | 168.4925 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 2 | 0.2653 | -3.1336 | 88.9381 | 177.5293 | 107.3662 | 187.4340 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0490 | 0.0481 | 1.5868 | 1.6792 | 1.5725 | 1.6391 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0087 | 0.0115 | 1.6055 | 1.6397 | 1.5725 | 1.6391 |
| Synthetic cold | kujo-source | extension | 1 | Kujo fd | 1 | 8.5423 | 11.8007 | 7.5398 | 41.0355 | 9.6769 | 15.4581 |
| Synthetic cold | kujo-source | extension | 8 | Kujo fd | 1 | 0.3050 | 1.8034 | 6.8043 | 312.5155 | 8.6487 | 8.8164 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 1 | 0.6977 | -3.1214 | 10.1392 | 15.8553 | 8.7365 | 12.3547 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 1 | 0.7574 | -0.4409 | 9.5296 | 20.6222 | 9.1355 | 10.1649 |
| Synthetic cold | kujo-source | first | 8 | Kujo fd | 1 | 8.6905 | 10.7465 | 5.2955 | 19.5293 | 7.0432 | 7.8904 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 1 | 8.2959 | 15.6480 | 45.2854 | 69.3270 | 51.9983 | 58.6306 |
| Synthetic cold | generated-30000 | default | 1 | Kujo fd | 1 | 0.4008 | 8.6316 | 48.2987 | 60.0299 | 51.9983 | 58.6306 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1 | 5.9774 | 0.7090 | 99.9746 | 127.3957 | 97.1383 | 99.3248 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 8.9613 | -7.7739 | 93.6612 | 109.1441 | 97.1383 | 99.3248 |
| Synthetic cold | generated-30000 | metadata | 1 | kujo find | 1 | 31.3748 | 41.7179 | 297.6154 | 349.0731 | 273.3648 | 335.5413 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 1 | 1.1899 | -17.4285 | 273.6487 | 452.8054 | 273.3648 | 335.5413 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 2.4466 | -17.2850 | 110.8004 | 142.9836 | 113.9354 | 152.0769 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 1.2129 | 1.0299 | 107.7561 | 123.9866 | 113.9354 | 152.0769 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 1 | 4.3623 | 3.0426 | 102.1049 | 308.2486 | 96.7835 | 195.0958 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 3.5801 | 2.2632 | 28.0346 | 35.0036 | 30.0311 | 32.7079 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 335.3333 | 387.6444 | 1052.6435 | 1795.0431 | 895.2595 | 1298.0174 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 70.2777 | 134.6778 | 1352.8921 | 2597.1306 | 1405.2380 | 2114.1559 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 9.9042 | -49.6038 | 1413.8732 | 2565.8332 | 1405.2380 | 2114.1559 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 1 | 64.0144 | -20.0501 | 946.0478 | 1281.2879 | 935.5911 | 1006.8613 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 49.9170 | 8.8156 | 894.1040 | 974.6361 | 875.1400 | 1096.1598 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 29.6586 | -17.3532 | 850.2263 | 1006.5950 | 875.1400 | 1096.1598 |
| Production cold | linux-6.12 | all | 8 | kujo find | 1 | 2.7368 | 5.4577 | 149.3791 | 282.9846 | 258.0447 | 269.8612 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 1.0696 | -3.6084 | 149.5102 | 295.2439 | 260.2485 | 280.6421 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 21.8277 | 3.1988 | 762.3130 | 881.0056 | 768.6235 | 846.7001 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 60.9021 | 46.2591 | 765.3421 | 874.2733 | 768.6235 | 846.7001 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 1.2731 | 73.9698 | 916.0419 | 1068.8524 | 906.2143 | 1044.3521 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1 | 1.3903 | -9.4896 | 117.5294 | 265.9513 | 220.3012 | 245.8522 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 1 | 6.2768 | -6.0624 | 155.7894 | 236.9606 | 220.3012 | 245.8522 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 1 | 3.3420 | 7.6435 | 116.9246 | 239.5505 | 228.8268 | 260.5236 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 9.9110 | 6.6944 | 147.5659 | 169.6473 | 136.2224 | 176.3323 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 1 | 6.9598 | 15.5732 | 133.8835 | 207.7399 | 136.2224 | 176.3323 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 1 | 6.4572 | 2.0690 | 224.1240 | 258.1228 | 228.7217 | 232.2709 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 1 | 205.2963 | 307.0220 | 940.1784 | 1509.1409 | 690.9997 | 2036.5831 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 43.9473 | 20.0900 | 629.1647 | 742.5759 | 607.6057 | 794.5443 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 62.0842 | -18.2271 | 643.5565 | 1020.6375 | 607.6057 | 794.5443 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 22.9577 | 11.1889 | 665.9955 | 803.7819 | 676.4354 | 1293.0231 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 37.9526 | -8.9952 | 88.5978 | 209.1769 | 109.4485 | 168.4925 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1 | 7.4369 | 45.0784 | 91.6465 | 177.9824 | 107.3662 | 187.4340 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 9.7617 | -0.9189 | 90.1961 | 188.5554 | 106.0385 | 193.3175 |
