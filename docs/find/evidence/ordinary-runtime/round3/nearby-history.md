Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |
| 50455815539 | 156 | 160 | 316 | 20 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 2 | 0.0013 | 0.0057 | 1.8531 | 1.8948 | 1.8581 | 1.9130 |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 2 | 0.0188 | 0.0391 | 1.8710 | 1.9174 | 1.8581 | 1.9130 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 2 | 0.0156 | 0.3026 | 31.9113 | 31.9969 | 31.3283 | 32.2334 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2 | 0.2254 | -0.2259 | 29.6260 | 31.0959 | 29.7585 | 29.9754 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 2 | 0.0896 | -0.0938 | 102.8735 | 223.6507 | 158.3087 | 224.0989 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 2 | 3.8590 | 10.6715 | 458.6727 | 479.3575 | 465.1788 | 492.5697 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 1.5360 | 2.3468 | 492.7149 | 510.0989 | 497.3165 | 509.9607 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 2 | 3.4701 | 2.8612 | 487.0914 | 515.1721 | 497.3165 | 509.9607 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 3.9947 | 2.5099 | 382.3684 | 401.8383 | 384.7133 | 391.4745 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 1 | 0.0266 | 0.0298 | 0.9471 | 0.9934 | 0.9375 | 0.9918 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 1 | 0.2110 | 0.1145 | 10.6310 | 11.0222 | 10.4704 | 10.6571 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 1 | 0.4073 | -0.1298 | 32.2747 | 32.7782 | 31.3283 | 32.2334 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 1 | 0.4773 | 0.0911 | 12.0428 | 12.2743 | 11.4583 | 11.8690 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 1 | 0.0165 | 0.2176 | 8.5984 | 8.8985 | 8.8463 | 9.0476 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.1461 | -0.0280 | 16.0921 | 16.1586 | 15.4421 | 16.2001 |
| Production warm | kubernetes-v1.32.0 | first | 8 | Kujo fd | 1 | 0.0546 | 0.0863 | 0.5929 | 0.7876 | 0.5906 | 0.6619 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 1.1801 | 1.3205 | 371.0629 | 381.3875 | 370.4482 | 385.7622 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 1 | 4.4675 | 0.8673 | 388.6794 | 397.1741 | 384.7133 | 391.4745 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 3.8503 | 3.9755 | 364.6308 | 374.5539 | 368.2138 | 376.8043 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 1.0852 | 2.8875 | 368.7709 | 376.2586 | 366.8430 | 386.7197 |
