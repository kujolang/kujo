Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50495476696 | 151 | 156 | 307 | 29 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 2 | 0.0941 | -0.1224 | 30.3643 | 33.0763 | 31.8323 | 33.3287 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 2 | 0.2495 | -0.1633 | 31.7623 | 32.3188 | 31.8323 | 33.3287 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.3570 | -0.0538 | 12.5421 | 12.9546 | 12.2136 | 12.9108 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 2 | 4.4716 | 67.6200 | 103.4556 | 225.1455 | 118.7639 | 225.4615 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 2 | 4.3666 | 120.3740 | 102.6382 | 224.5059 | 118.7639 | 225.4615 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | 20.9866 | 17.9708 | 567.0520 | 659.4344 | 526.8623 | 683.0018 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 2 | 1.4796 | -10.0312 | 489.3446 | 525.0058 | 488.9258 | 538.9553 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2 | 1.7176 | 8.5256 | 383.8941 | 415.8827 | 385.8130 | 418.2170 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 2 | 0.7723 | 3.9119 | 416.0581 | 515.4738 | 433.8770 | 542.6370 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 1.0417 | 3.8382 | 74.8983 | 96.7500 | 80.7320 | 88.9073 |
| Synthetic warm | kujo-source | extension | 1 | kujo find | 1 | 0.0331 | 0.0515 | 0.7740 | 0.8057 | 0.7402 | 0.7820 |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 1 | 0.0104 | 0.0019 | 1.8431 | 1.8891 | 1.8515 | 1.9209 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 1 | 0.3022 | 3.1423 | 65.3056 | 79.5664 | 65.2637 | 67.7761 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.0079 | -0.4225 | 18.2441 | 19.0644 | 18.3697 | 18.7485 |
| Production warm | linux-6.12 | startup | 8 | kujo find | 1 | 0.0020 | 0.0231 | 0.5934 | 0.6289 | 0.6058 | 0.6518 |
| Production warm | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 2.1785 | 3.5644 | 9.8781 | 30.8658 | 10.4093 | 13.4179 |
| Production warm | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 0.2534 | 1.7238 | 9.9106 | 15.6961 | 10.4093 | 13.4179 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 17.4505 | 0.8331 | 542.8114 | 652.6490 | 526.8623 | 683.0018 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 17.6152 | 23.7284 | 546.8281 | 628.5110 | 528.2795 | 595.7302 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1 | 2.1887 | -4.8410 | 482.2816 | 585.6766 | 488.9258 | 538.9553 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 1 | 0.2407 | 0.2098 | 84.8157 | 99.7787 | 84.8025 | 94.0762 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1 | 1.0219 | 1.3691 | 83.8258 | 86.7021 | 84.8025 | 94.0762 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 4.2697 | -14.6771 | 405.1457 | 425.6026 | 401.8451 | 433.9021 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 18.1174 | 6.2427 | 398.7327 | 466.0064 | 397.3031 | 461.5412 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 3.8875 | -0.7158 | 406.1367 | 467.2812 | 397.3031 | 461.5412 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 7.1579 | 6.6020 | 431.1710 | 453.4982 | 430.8320 | 463.9225 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 18.8323 | 11.5926 | 447.0180 | 489.8645 | 448.5553 | 510.2122 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 17.3651 | 17.9339 | 452.9474 | 473.5288 | 448.5553 | 510.2122 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 0.2321 | 27.1085 | 396.7508 | 459.5536 | 395.0445 | 468.1765 |
