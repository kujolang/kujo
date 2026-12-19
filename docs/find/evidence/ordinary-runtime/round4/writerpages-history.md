Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50495541109 | 155 | 155 | 310 | 26 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.1043 | 0.2170 | 31.0249 | 32.2722 | 31.7129 | 32.0553 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 2 | 0.0043 | 0.5331 | 17.5354 | 18.4029 | 18.3301 | 18.5126 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 2 | 10.0024 | 11.6239 | 389.8980 | 457.1873 | 389.0353 | 403.4869 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2 | 1.0111 | 3.6024 | 391.4809 | 451.5814 | 389.0353 | 403.4869 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 0.0619 | 7.1831 | 404.4014 | 420.0042 | 403.7688 | 446.8243 |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 1 | 0.7727 | 1.0867 | 12.4557 | 14.4531 | 12.8127 | 13.8882 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 0.2325 | -0.0506 | 31.5881 | 32.2402 | 31.7129 | 32.0553 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 0.8702 | 2.1801 | 59.6275 | 65.4640 | 61.3643 | 68.2013 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 1 | 1.0904 | 3.3540 | 62.6255 | 63.3534 | 62.0313 | 62.7253 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 1 | 0.3817 | 2.2613 | 62.2175 | 66.0154 | 62.0313 | 62.7253 |
| Synthetic cold | generated-30000 | regex | 8 | kujo find | 1 | 0.6088 | 1.4109 | 17.1272 | 25.8831 | 18.1505 | 19.0380 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 1 | 0.0058 | 0.0296 | 0.5815 | 0.6397 | 0.6158 | 0.6486 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 4.6702 | 6.8311 | 26.9917 | 38.6283 | 22.5062 | 27.4782 |
| Production warm | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 2.1302 | -3.0830 | 22.0103 | 31.9938 | 22.5062 | 27.4782 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 32.4665 | -25.0930 | 492.3968 | 577.9079 | 496.7960 | 597.9028 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 1.3279 | -20.9650 | 484.1724 | 584.9943 | 496.7960 | 597.9028 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 4.2032 | 9.7335 | 382.7226 | 414.0633 | 381.2118 | 428.9244 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 10.3151 | 14.5095 | 382.1069 | 427.5969 | 381.2118 | 428.9244 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 6.7504 | -0.7929 | 431.8145 | 468.7853 | 441.9159 | 467.8298 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 1 | 4.9040 | 17.0138 | 433.7614 | 481.1286 | 441.9159 | 467.8298 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 24.7525 | 13.9328 | 411.6511 | 447.6558 | 405.4354 | 441.2926 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 13.6661 | 11.6530 | 419.5073 | 445.2438 | 405.4354 | 441.2926 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 0.3021 | -2.2025 | 389.6081 | 443.4636 | 401.8863 | 440.7702 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 1.6539 | 7.8656 | 399.6875 | 446.6603 | 401.4959 | 476.4976 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 1 | 9.5661 | -30.0857 | 384.8724 | 434.8476 | 386.7021 | 393.6639 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 3.6154 | -6.2739 | 388.1778 | 406.8832 | 386.7021 | 393.6639 |
