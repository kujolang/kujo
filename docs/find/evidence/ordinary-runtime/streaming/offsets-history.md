Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50228355080 | 160 | 159 | 319 | 17 | 2 |
| 50301722605 | 156 | 158 | 314 | 22 | 3 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.6625 | 0.8778 | 29.5859 | 33.0307 | 29.0831 | 31.0050 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 2 | 1.0215 | 0.9737 | 30.5118 | 32.0097 | 29.0831 | 31.0050 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 2 | 0.7888 | 0.5068 | 83.0936 | 85.6108 | 83.8896 | 85.5747 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2 | 0.7462 | -4.3611 | 406.4973 | 428.5568 | 406.9829 | 442.4558 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 1.7802 | -0.1184 | 79.9766 | 82.2091 | 78.2517 | 79.1846 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 1.2511 | 0.2449 | 79.2579 | 81.3306 | 78.2517 | 79.1846 |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 1 | 0.0104 | 0.0270 | 0.5952 | 0.6752 | 0.6451 | 0.6539 |
| Synthetic warm | generated-30000 | default | 8 | kujo find | 1 | 0.0770 | 0.0203 | 2.0589 | 2.2039 | 2.0447 | 2.2152 |
| Synthetic warm | generated-30000 | default | 8 | Kujo fd | 1 | 0.0698 | 0.1004 | 2.1552 | 2.1846 | 2.0447 | 2.2152 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 1 | 0.6371 | 0.5320 | 11.3969 | 11.8377 | 10.8114 | 11.3475 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 1 | 0.1192 | 0.3181 | 8.1462 | 8.5510 | 8.2290 | 8.4028 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 1 | 0.0924 | 0.5529 | 17.1041 | 17.8103 | 17.4186 | 18.2179 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 1 | 105.3602 | 118.6137 | 105.0962 | 224.5816 | 117.6208 | 224.7073 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 1 | 101.7608 | 116.0634 | 104.9075 | 224.3494 | 117.6208 | 224.7073 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 16.6724 | 12.9613 | 423.3586 | 494.7186 | 428.9373 | 453.1334 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 0.1462 | -7.2872 | 411.9413 | 430.4643 | 407.3997 | 435.3856 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 4.7788 | -11.9671 | 403.6125 | 450.1025 | 407.3997 | 435.3856 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 6.5757 | 7.4301 | 413.3396 | 437.0793 | 417.8007 | 439.6241 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 4.5337 | -0.6597 | 405.0358 | 438.7516 | 417.8007 | 439.6241 |
| Production cold | kubernetes-v1.32.0 | startup | 1 | Kujo fd | 1 | 0.0439 | 1.2034 | 6.3966 | 7.9560 | 7.4476 | 8.3781 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 3.0865 | 11.6019 | 404.9557 | 430.1621 | 406.2645 | 435.3891 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 12.7103 | 6.4035 | 393.5225 | 438.9768 | 388.9425 | 410.5946 |
