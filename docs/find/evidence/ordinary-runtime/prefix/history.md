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

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 9 | 1.7045 | 0.2368 | 14.4481 | 14.4922 | 12.7132 | 13.1599 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 9 | 1.9323 | -0.9254 | 37.3367 | 38.0278 | 35.7264 | 36.6812 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 8 | 0.0220 | 0.0753 | 1.2794 | 1.3558 | 1.2766 | 1.3741 |
| Synthetic cold | kujo-source | regex | 8 | kujo find | 8 | 0.7183 | -0.2154 | 10.8367 | 11.2157 | 9.9771 | 10.2334 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 8 | 2.4186 | 0.9479 | 11.8511 | 12.6838 | 9.5903 | 10.3418 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 8 | 2.1966 | 0.7216 | 11.9101 | 12.7087 | 9.6436 | 10.2838 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 8 | 10.5057 | 31.0138 | 896.3797 | 991.6497 | 913.3893 | 959.8691 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 7 | 0.9730 | -0.0382 | 10.7292 | 11.2232 | 9.7622 | 10.1319 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 7 | 0.4293 | -0.5238 | 16.4344 | 16.8296 | 16.1214 | 16.6148 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 7 | 0.3133 | -0.1731 | 50.6553 | 53.6508 | 52.1099 | 53.8139 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 6 | 4.9804 | -16.5901 | 14.5970 | 24.2445 | 15.4963 | 43.1891 |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 6 | 0.1822 | 0.4064 | 12.7476 | 12.9730 | 12.7132 | 13.1599 |
| Synthetic cold | kujo-source | all | 8 | kujo find | 6 | 0.5317 | 0.0789 | 10.8084 | 11.4805 | 9.9134 | 10.4206 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 6 | 0.2152 | -1.1761 | 35.3807 | 36.7710 | 35.7264 | 36.6812 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 6 | 18.2362 | 48.1659 | 891.9964 | 994.5611 | 913.3893 | 959.8691 |
| Synthetic cold | kujo-source | traversal-only | 8 | Kujo fd | 5 | 0.3563 | -0.0584 | 10.2353 | 10.6561 | 9.6436 | 10.2838 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 5 | 5.3760 | 5.1309 | 1094.7003 | 1107.3055 | 1077.2370 | 1100.5699 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 5 | 20.6437 | 36.5208 | 1013.3112 | 1042.1714 | 989.1988 | 1028.7877 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 5 | 11.8456 | 13.3078 | 761.6286 | 799.4681 | 721.3717 | 807.6214 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 4 | 2.5292 | 12.3058 | 1062.7561 | 1120.1412 | 1089.2096 | 1134.1818 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 4 | 5.1693 | -1.5950 | 944.7160 | 1006.8713 | 939.4944 | 1003.9254 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 4 | 19.2544 | 43.3839 | 1003.8866 | 1039.5924 | 989.1988 | 1028.7877 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 4 | 4.0530 | 0.6400 | 125.4782 | 245.3953 | 200.6310 | 249.0551 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 4 | 11.1717 | -2.2181 | 125.0267 | 256.4683 | 213.7909 | 230.9932 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 4 | 4.6638 | -6.2853 | 768.2168 | 789.3511 | 721.3717 | 807.6214 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 3 | 0.1188 | -0.0757 | 11.4723 | 12.0933 | 11.1612 | 11.5861 |
| Synthetic cold | kujo-source | metadata | 8 | Kujo fd | 3 | 0.3464 | -0.1812 | 9.5879 | 10.2487 | 9.5903 | 10.3418 |
| Production cold | linux-6.12 | default | 1 | kujo find | 3 | 19.7996 | 31.0137 | 1081.4803 | 1384.7135 | 1077.2370 | 1100.5699 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 3 | 11.1498 | 13.4755 | 125.9473 | 235.6892 | 211.9743 | 247.7466 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 2.8605 | 26.7113 | 1127.1401 | 1431.1885 | 1098.0594 | 1154.7840 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 2 | 18.0920 | 64.1946 | 1098.6791 | 1190.3977 | 1117.1337 | 1282.4879 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 2 | 6.6174 | 8.8250 | 107.6227 | 159.9269 | 117.3538 | 167.7359 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 2 | 4.6762 | -2.9176 | 105.3141 | 155.9314 | 114.1317 | 165.6042 |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 1 | 0.0070 | 0.1090 | 0.6944 | 0.7998 | 0.7295 | 0.7892 |
| Production warm | linux-6.12 | extension | 8 | kujo find | 1 | 1.6571 | 3.8451 | 22.0854 | 25.8924 | 20.7107 | 23.9101 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 0.0327 | 0.2625 | 28.7005 | 29.2236 | 28.9967 | 29.5006 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 1 | 9.2088 | -2.7642 | 111.2930 | 160.8727 | 118.7702 | 156.4648 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 1 | 5.8390 | 3.8031 | 107.2652 | 166.0101 | 114.1317 | 165.6042 |
