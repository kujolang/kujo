Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |
| 50449520679 | 147 | 165 | 312 | 24 | 3 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 2 | 0.1021 | 0.1523 | 9.4796 | 10.5802 | 9.4082 | 9.7198 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.5473 | -0.2108 | 32.9170 | 33.5335 | 32.1802 | 33.8231 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 0.7956 | -0.0751 | 10.1742 | 10.2084 | 9.3420 | 9.8816 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2 | 0.2043 | 0.0574 | 32.7673 | 33.4176 | 32.4366 | 32.8525 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 0.1506 | 0.0570 | 18.3400 | 18.7227 | 18.2505 | 18.6757 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 2 | 0.5934 | -0.0377 | 18.1478 | 18.1810 | 17.5159 | 17.6856 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 2 | 106.4579 | 120.6432 | 104.7007 | 223.8704 | 116.4830 | 224.6702 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 2 | 80.5534 | 93.9859 | 100.4220 | 225.5483 | 116.4830 | 224.6702 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 2 | 9.8620 | 10.4858 | 478.0623 | 526.5916 | 476.7858 | 482.8370 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 2 | 28.8466 | 42.0015 | 482.5293 | 545.9151 | 483.6968 | 490.5063 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 2 | 4.8931 | 4.9799 | 384.6345 | 395.8566 | 386.1832 | 403.1368 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 1.1869 | 0.5687 | 80.9892 | 83.7201 | 78.9999 | 81.5751 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 1 | 0.0034 | 0.0266 | 0.9754 | 1.0189 | 0.9700 | 1.0045 |
| Synthetic warm | generated-30000 | default | 8 | kujo find | 1 | 0.0144 | 0.1176 | 1.9594 | 2.2649 | 2.0518 | 2.2067 |
| Synthetic cold | kujo-source | extension | 1 | kujo find | 1 | 0.0986 | 0.5016 | 9.7033 | 10.3337 | 9.7146 | 10.1775 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 0.1810 | 0.2700 | 10.2282 | 11.2558 | 10.0706 | 10.2076 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 1 | 0.3458 | 0.0349 | 12.9803 | 13.1988 | 12.5559 | 12.9829 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 0.3955 | 0.1451 | 32.8248 | 33.2213 | 32.1802 | 33.8231 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.3235 | -0.2507 | 17.7542 | 18.4407 | 17.5906 | 17.8650 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 1.0862 | -0.2412 | 17.8121 | 26.4795 | 19.5483 | 39.1251 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 1.0033 | 0.5822 | 82.8186 | 85.6807 | 83.7423 | 86.3162 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 9.5859 | 10.5288 | 380.2699 | 410.8997 | 386.1832 | 403.1368 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 1.3799 | 7.3795 | 382.9749 | 422.1985 | 386.5170 | 423.5888 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 0.1178 | 1.2039 | 432.4442 | 475.0765 | 434.5075 | 468.8699 |
