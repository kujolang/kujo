Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50316867747 | 150 | 159 | 309 | 27 | 2 |
| 50375656765 | 152 | 151 | 303 | 33 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 0.4624 | -0.5311 | 26.9238 | 27.9262 | 26.5535 | 27.8489 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 2 | 68.3714 | 47.8803 | 977.0893 | 1198.3998 | 906.9460 | 1375.5937 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | 91.7695 | 127.6345 | 811.5143 | 1371.7769 | 764.6937 | 1745.9306 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 2 | 45.9445 | 35.8154 | 805.5207 | 1705.5023 | 764.6937 | 1745.9306 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 2 | 197.6487 | 257.4787 | 66.9755 | 1173.2506 | 613.0955 | 929.4785 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 2 | 3.2390 | -116.3439 | 619.5885 | 932.7893 | 633.7489 | 969.7367 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 0.5647 | 10.9511 | 103.8989 | 118.5441 | 110.6305 | 119.8350 |
| Synthetic cold | generated-30000 | metadata | 1 | kujo find | 1 | 3.0347 | -4.9229 | 284.0003 | 292.4436 | 284.1168 | 332.5126 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 1 | 0.4731 | 7.2691 | 104.7252 | 116.7092 | 106.4676 | 113.6531 |
| Production warm | linux-6.12 | startup | 1 | Kujo fd | 1 | 0.0340 | 0.2006 | 0.7156 | 9.7335 | 0.8551 | 9.0122 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 3.6504 | 0.0241 | 54.4472 | 56.5898 | 50.7624 | 53.1253 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 3.8663 | -0.1426 | 55.8176 | 56.7480 | 50.7624 | 53.1253 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 160.9869 | 217.6552 | 970.7934 | 1450.8209 | 920.2989 | 1122.9677 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 22.5388 | 24.1254 | 884.7196 | 1216.3997 | 876.0656 | 909.8225 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 8.9172 | -40.8381 | 861.6413 | 1172.4626 | 876.0656 | 909.8225 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 128.9404 | 66.2537 | 1444.9151 | 1620.9128 | 1362.6716 | 1786.7821 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 24.3313 | -62.7700 | 1380.4626 | 1899.6916 | 1362.6716 | 1786.7821 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 238.4086 | 234.6799 | 975.5014 | 1476.7757 | 878.4622 | 1314.9175 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 308.7222 | 289.0647 | 922.0824 | 1486.5507 | 878.4622 | 1314.9175 |
| Production cold | linux-6.12 | all | 8 | kujo find | 1 | 18.0458 | 25.6416 | 235.6674 | 435.4336 | 197.9370 | 295.0523 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | 23.0913 | 23.1775 | 162.3902 | 819.5298 | 167.4731 | 267.7117 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 15.7526 | -2.8328 | 217.9472 | 272.7328 | 202.8256 | 437.8953 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 1 | 21.7001 | 42.9876 | 242.5351 | 286.5457 | 202.8256 | 437.8953 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 41.0251 | 117.1139 | 748.3474 | 1189.7415 | 754.6228 | 948.1884 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 47.5798 | 82.3042 | 773.3739 | 1064.7977 | 754.6228 | 948.1884 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 1 | 28.9921 | -53.3523 | 932.0593 | 1220.6360 | 906.9460 | 1375.5937 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1 | 70.5939 | 17.5529 | 190.4846 | 437.7874 | 119.4145 | 305.9383 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 1 | 45.5809 | 33.1622 | 119.8384 | 594.1270 | 119.4145 | 305.9383 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 29.9177 | 54.9268 | 110.0347 | 404.5070 | 116.7575 | 235.5665 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 1 | 73.4788 | 11.6952 | 161.4562 | 521.1898 | 116.7575 | 235.5665 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 27.8831 | 20.6377 | 127.7190 | 200.3559 | 120.5732 | 180.9964 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1 | 14.1155 | 3.0142 | 124.1777 | 177.4335 | 108.1387 | 174.1929 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 1.8760 | -12.3338 | 144.6841 | 204.2504 | 138.0868 | 170.6008 |
