Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50228355080 | 160 | 159 | 319 | 17 | 2 |
| 50286637240 | 155 | 154 | 309 | 27 | 1 |
| 50286905222 | 142 | 151 | 293 | 43 | 2 |
| 50301722605 | 156 | 158 | 314 | 22 | 3 |
| 50302045905 | 144 | 153 | 297 | 39 | 2 |
| 50316867747 | 150 | 159 | 309 | 27 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 4 | 0.0548 | 0.1133 | 31.0068 | 32.2346 | 31.0228 | 32.2229 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 4 | 0.2786 | 0.3780 | 16.4872 | 16.9821 | 16.6415 | 16.7854 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 4 | 0.2606 | 0.2958 | 16.7307 | 17.1957 | 16.5177 | 16.7187 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 3 | 0.4447 | 0.0879 | 11.9685 | 12.1813 | 11.4414 | 11.6301 |
| Production cold | linux-6.12 | all | 1 | kujo find | 3 | 3.2937 | 5.1476 | 483.0409 | 499.7779 | 481.3410 | 503.4489 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 3 | 0.2265 | 6.2605 | 417.8593 | 428.8039 | 422.0157 | 429.6874 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3 | 3.6323 | -3.0627 | 371.3893 | 409.3203 | 374.4690 | 385.2261 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 3 | 9.9423 | 9.6803 | 383.7981 | 424.3765 | 384.4742 | 402.5456 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 3 | 4.8337 | 1.6334 | 382.8557 | 395.1462 | 384.4742 | 402.5456 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 3 | 0.3396 | 1.5126 | 385.4170 | 394.7475 | 383.4369 | 394.0203 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 2 | 0.1790 | 0.2309 | 11.0999 | 11.3187 | 10.5342 | 11.1282 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 0.2665 | 0.2537 | 8.7765 | 9.1765 | 8.7828 | 8.9307 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 2 | 0.2020 | 0.8811 | 101.3516 | 228.2082 | 115.8140 | 222.2915 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 1.7271 | 4.9451 | 515.8492 | 533.8028 | 517.5627 | 530.2124 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 2 | 0.1355 | -0.5846 | 81.6114 | 84.0482 | 81.8111 | 89.9759 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 2 | 1.9282 | 0.4694 | 372.1742 | 374.6480 | 371.1614 | 376.0792 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | 6.1535 | -0.6306 | 373.2250 | 388.2100 | 374.4690 | 385.2261 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 2 | 6.4711 | 13.4716 | 101.6527 | 431.5466 | 393.6187 | 431.0610 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 2 | 0.7998 | 5.6737 | 386.0157 | 437.2220 | 393.6187 | 431.0610 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 2 | 0.3990 | 3.2674 | 383.1638 | 390.8010 | 384.0303 | 396.8556 |
| Synthetic warm | kujo-source | startup | 1 | kujo find | 1 | 0.0159 | 0.0027 | 0.6102 | 0.6541 | 0.6018 | 0.6482 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 1 | 0.0210 | 0.0981 | 31.6639 | 32.0737 | 31.6144 | 32.3306 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 1 | 0.2823 | -0.4945 | 29.5279 | 30.3115 | 29.7976 | 30.1322 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.5014 | -0.2914 | 16.7693 | 17.2500 | 16.6029 | 17.0318 |
| Production warm | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 0.8717 | 2.9856 | 14.3607 | 44.2684 | 15.0060 | 35.0580 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 1 | 2.8772 | 6.0618 | 493.0919 | 517.6722 | 488.1626 | 505.0020 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 3.2167 | 4.3444 | 476.8132 | 520.1649 | 481.3410 | 503.4489 |
