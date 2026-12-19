Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50502254872 | 151 | 156 | 307 | 29 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 0.2138 | -0.5465 | 21.9649 | 23.2609 | 22.8619 | 23.5250 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | 0.9987 | -14.7278 | 794.7372 | 866.4237 | 788.6762 | 814.4752 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 2 | 0.7769 | 13.3496 | 261.1891 | 284.9567 | 254.8058 | 282.4251 |
| Synthetic warm | generated-30000 | sorted | 8 | Kujo fd | 1 | 0.4796 | 1.5389 | 14.3218 | 15.4073 | 14.6928 | 15.0830 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 1 | 0.9829 | -2.6262 | 47.0502 | 50.2779 | 46.0964 | 48.4119 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 0.4553 | 2.2117 | 90.0257 | 98.2311 | 94.0115 | 98.2508 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 1.8661 | 1.1630 | 100.5321 | 107.7375 | 103.4673 | 107.9058 |
| Synthetic cold | generated-30000 | all | 8 | Kujo fd | 1 | 2.7989 | 4.0009 | 21.1847 | 28.6841 | 23.5166 | 23.8338 |
| Million entries warm | generated-1000000 | default | 1 | kujo find | 1 | 13.7815 | 25.8048 | 68.7311 | 108.5118 | 79.9372 | 99.8240 |
| Million entries warm | generated-1000000 | default | 1 | Kujo fd | 1 | 19.3235 | -2.9686 | 69.9271 | 159.1555 | 79.9372 | 99.8240 |
| Production warm | linux-6.12 | extension | 1 | kujo find | 1 | 4.1279 | 4.8344 | 46.9873 | 63.4642 | 45.9044 | 51.9421 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 7.4258 | -2.6709 | 775.6131 | 800.4757 | 761.4134 | 806.9963 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 3.0727 | 15.7700 | 785.3218 | 801.0581 | 778.4930 | 795.8972 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1 | 23.1335 | 13.1804 | 291.6740 | 325.4663 | 281.4627 | 323.3923 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 1 | 0.5994 | 5.1233 | 290.8373 | 323.4377 | 281.4627 | 323.3923 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 1 | 1.7356 | -4.0648 | 329.9852 | 342.6408 | 335.5296 | 346.5232 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 1 | 1.9246 | -0.0575 | 297.5920 | 354.6816 | 335.5296 | 346.5232 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 7.4437 | -7.5683 | 303.9676 | 318.4740 | 294.3797 | 324.8605 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 2.3050 | 0.3324 | 655.6528 | 691.7864 | 663.4318 | 705.7854 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 9.2843 | 25.1389 | 668.3269 | 712.2544 | 676.5863 | 698.9221 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 26.3013 | 6.3160 | 242.7555 | 278.8042 | 231.4978 | 274.3569 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 36.6911 | 12.3853 | 268.5920 | 274.7470 | 231.4978 | 274.3569 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 13.2445 | 18.4035 | 236.4779 | 290.6227 | 235.3494 | 279.0516 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 1 | 15.6725 | -3.5914 | 237.8433 | 280.5111 | 235.3494 | 279.0516 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 5.6297 | 12.2499 | 257.1405 | 288.1925 | 254.8058 | 282.4251 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 1 | 8.4444 | -3.4471 | 240.8337 | 274.4814 | 243.1635 | 275.9878 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 1.9871 | -6.5412 | 499.0944 | 535.6506 | 510.9952 | 527.5229 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 7.0825 | 9.3000 | 502.3964 | 548.0945 | 510.9952 | 527.5229 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 2.0861 | 3.4749 | 192.3204 | 204.9351 | 185.5072 | 198.6430 |
