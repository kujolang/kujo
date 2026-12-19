Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50316867747 | 150 | 159 | 309 | 27 | 2 |
| 50376127566 | 147 | 157 | 304 | 32 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 0.1883 | 0.2329 | 9.0917 | 9.4958 | 8.9674 | 9.5043 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 2 | 0.0567 | 0.0262 | 18.9953 | 20.1743 | 18.6441 | 20.1995 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 0.3477 | 0.7487 | 17.3844 | 18.8276 | 18.0552 | 18.2249 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 2 | 103.2303 | 119.8560 | 103.4210 | 225.3889 | 118.3670 | 275.7662 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2 | 12.6806 | 26.5912 | 510.0390 | 555.3874 | 500.6833 | 569.8227 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 11.9836 | 7.5243 | 521.4536 | 554.9513 | 517.9919 | 545.6155 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 2 | 0.2541 | 0.3850 | 85.3750 | 86.1315 | 85.3817 | 87.2523 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 2 | 1.8990 | -13.4856 | 487.0753 | 530.6664 | 489.4037 | 560.0947 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | 1.4580 | 21.7335 | 435.4529 | 539.2526 | 442.3099 | 505.7120 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 2 | 2.2988 | 5.8190 | 397.4753 | 412.6803 | 395.6666 | 401.1925 |
| Synthetic warm | generated-30000 | first | 1 | kujo find | 1 | 0.0189 | 0.0442 | 0.6375 | 0.6974 | 0.6624 | 0.6774 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 1 | 0.3043 | 0.0561 | 33.4463 | 34.8742 | 32.9963 | 33.4884 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1 | 2.0636 | 1.8436 | 64.0349 | 69.7507 | 65.1500 | 75.3408 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 0.6754 | 0.9614 | 87.6105 | 89.8414 | 88.1871 | 95.4461 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 1.8663 | 2.0019 | 88.2503 | 91.2638 | 88.1871 | 95.4461 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 1 | 104.2377 | 120.9050 | 104.0846 | 225.9533 | 118.3670 | 275.7662 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 1.2490 | 0.7447 | 27.5528 | 30.4480 | 26.6286 | 31.0135 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 0.0527 | 0.2681 | 26.5793 | 29.4693 | 26.6286 | 31.0135 |
| Production warm | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 1.5472 | 4.6145 | 18.0779 | 35.6490 | 19.3489 | 34.1092 |
| Production warm | kubernetes-v1.32.0 | startup | 8 | kujo find | 1 | 0.0075 | 0.0132 | 0.6203 | 0.6486 | 0.6117 | 0.6439 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 1.1008 | 22.2257 | 495.4785 | 638.1517 | 500.6833 | 569.8227 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1 | 28.5816 | 35.9570 | 481.9615 | 619.0816 | 490.6054 | 559.9957 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 1 | 3.6873 | 3.6898 | 520.0368 | 540.2141 | 517.9919 | 545.6155 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 2.4389 | 0.9278 | 85.5311 | 92.1198 | 85.4098 | 90.0726 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 6.5941 | -14.5182 | 463.8419 | 508.9890 | 452.4516 | 577.2373 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 12.3270 | -67.6631 | 457.8982 | 585.0846 | 452.4516 | 577.2373 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 21.7243 | 3.4961 | 441.4096 | 542.5183 | 431.5490 | 643.4116 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 32.0380 | 11.8619 | 448.7304 | 636.6638 | 431.5490 | 643.4116 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 2.9458 | 8.0026 | 468.9019 | 703.3580 | 473.7316 | 530.2756 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 2.7517 | 19.5927 | 492.5390 | 526.8859 | 473.7316 | 530.2756 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1 | 0.5578 | -0.5218 | 81.0688 | 81.7555 | 79.9011 | 81.8080 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 1 | 0.4064 | -0.4650 | 80.3141 | 81.6473 | 79.9011 | 81.8080 |
