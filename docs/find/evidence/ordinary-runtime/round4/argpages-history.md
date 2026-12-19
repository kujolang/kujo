Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50502116070 | 162 | 154 | 316 | 20 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 2 | 0.8533 | 0.2245 | 31.7002 | 32.0321 | 30.4267 | 32.0318 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 2 | 0.7238 | -0.0718 | 31.2904 | 32.8761 | 30.4267 | 32.0318 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.2509 | 0.2847 | 12.3939 | 12.9002 | 12.4385 | 12.6030 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 2 | 4.5167 | 0.4671 | 84.1501 | 94.0854 | 84.8544 | 91.1443 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 2 | 103.1925 | 120.6291 | 104.5303 | 224.4519 | 116.4134 | 220.4141 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 2 | 102.8679 | 119.5945 | 103.1811 | 225.4940 | 116.4134 | 220.4141 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 6.3548 | 8.6771 | 408.8018 | 441.1283 | 424.7285 | 443.8991 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 0.3610 | 0.6738 | 31.6832 | 33.0367 | 31.0949 | 32.2424 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 0.4410 | 2.4347 | 65.5881 | 76.3416 | 68.2536 | 72.5001 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 1 | 2.2728 | 8.3485 | 66.3759 | 79.5034 | 69.3163 | 78.8561 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 1 | 0.6731 | 4.1798 | 140.4440 | 154.5023 | 141.8805 | 144.0192 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 3.2002 | 2.2251 | 83.7505 | 89.2580 | 84.8544 | 91.1443 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.0127 | -0.0118 | 17.0048 | 17.9058 | 17.1503 | 17.7147 |
| Production warm | linux-6.12 | first | 8 | Kujo fd | 1 | 0.0044 | 0.1055 | 0.6992 | 1.0046 | 0.7483 | 0.8144 |
| Production warm | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 1 | 3.2248 | 8.0780 | 24.8605 | 48.0080 | 25.0489 | 44.5555 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 1.5622 | -5.9951 | 489.0169 | 513.3681 | 497.5649 | 518.4549 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 12.6336 | -0.1590 | 501.9611 | 634.0651 | 494.6912 | 543.2172 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 3.1818 | 8.6192 | 508.1208 | 605.4458 | 494.6912 | 543.2172 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 4.1282 | 5.7701 | 381.2541 | 404.8375 | 383.1347 | 393.7379 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 0.7487 | 2.4870 | 384.1837 | 395.5297 | 389.3806 | 401.1829 |
