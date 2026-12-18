Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50207775016 | 153 | 159 | 312 | 24 | 2 |
| 50219419986 | 158 | 158 | 316 | 20 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.1438 | 0.0291 | 31.6031 | 32.0103 | 31.2554 | 31.8114 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 2 | 6.5920 | 12.4365 | 604.6740 | 648.7652 | 609.2220 | 653.2721 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 2 | 5.3381 | 1.4060 | 534.3036 | 563.5408 | 535.6541 | 593.2722 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 1.9056 | 0.5961 | 83.1416 | 84.8719 | 81.5478 | 83.3025 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 0.3965 | -0.5180 | 82.7688 | 86.0780 | 81.5478 | 83.3025 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 2 | 0.1020 | 7.8195 | 382.1117 | 396.1437 | 387.1808 | 400.9689 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 2 | 0.4218 | 2.8880 | 381.4671 | 421.6320 | 380.7382 | 385.2006 |
| Synthetic warm | generated-30000 | first | 8 | kujo find | 1 | 0.0122 | 0.0525 | 0.6055 | 0.6565 | 0.6123 | 0.6446 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 1 | 0.2697 | 0.2481 | 31.3846 | 31.8299 | 31.2412 | 31.8019 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 0.6139 | 1.0255 | 88.5447 | 90.6777 | 86.6989 | 90.8817 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 0.4546 | 1.5811 | 87.4940 | 90.8542 | 86.6989 | 90.8817 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 1 | 0.5827 | 120.0096 | 101.4405 | 412.9516 | 113.8079 | 351.0984 |
| Production cold | linux-6.12 | all | 1 | kujo find | 1 | 0.4900 | -10.4606 | 602.9988 | 610.6090 | 600.3992 | 631.9311 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 7.6227 | 3.8743 | 601.8562 | 617.6454 | 600.3992 | 631.9311 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 6.0429 | 5.1232 | 599.7668 | 617.7106 | 598.7928 | 605.7438 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 15.5978 | 13.6803 | 601.0316 | 628.2901 | 598.7928 | 605.7438 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 1 | 0.0213 | 8.5236 | 601.4160 | 626.5285 | 611.8045 | 630.5566 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 4.9729 | -1.1999 | 532.1940 | 569.8728 | 535.6541 | 593.2722 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 4.2632 | 17.1447 | 498.3465 | 555.1249 | 507.4272 | 527.5723 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 0.0896 | 9.5494 | 544.9090 | 575.4348 | 557.4866 | 574.1040 |
