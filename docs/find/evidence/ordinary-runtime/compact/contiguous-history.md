Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50180652491 | 149 | 151 | 300 | 36 | 2 |
| 50209350236 | 152 | 155 | 307 | 29 | 1 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.3527 | -0.0575 | 12.5443 | 13.1137 | 12.0215 | 12.2369 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 2 | 15.1589 | 19.5135 | 474.0671 | 519.1400 | 478.8451 | 494.6516 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 2 | 11.8928 | 11.3279 | 404.7069 | 491.7397 | 407.2424 | 489.5050 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 2 | 22.3401 | 33.1184 | 384.2512 | 453.6500 | 387.1687 | 463.3013 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 0.9326 | 5.6360 | 409.2871 | 479.8250 | 407.9145 | 485.6625 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 1 | 0.0651 | 0.0477 | 0.9911 | 1.1302 | 0.9713 | 0.9982 |
| Synthetic warm | generated-30000 | default | 8 | kujo find | 1 | 0.0161 | 0.1712 | 2.1608 | 2.2306 | 2.1120 | 2.2166 |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 1 | 0.1736 | 0.6927 | 12.0911 | 12.4333 | 12.0215 | 12.2369 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 1 | 0.4969 | 0.1736 | 33.5771 | 34.8237 | 33.5035 | 33.9161 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 1 | 0.0192 | 0.2396 | 57.9360 | 59.2335 | 57.5488 | 60.6903 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 1 | 105.4876 | 119.8663 | 104.9806 | 226.4016 | 118.4214 | 225.9263 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 1 | 72.0987 | 87.7457 | 103.9365 | 225.0863 | 118.4214 | 225.9263 |
| Production warm | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 3.2985 | 4.4361 | 17.5060 | 35.0298 | 18.7530 | 33.7585 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 0.0830 | 1.2559 | 17.7678 | 19.5416 | 17.8795 | 19.8338 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 0.2097 | 1.6590 | 16.9900 | 19.4328 | 17.8795 | 19.8338 |
| Production warm | kubernetes-v1.32.0 | first | 1 | kujo find | 1 | 0.0065 | 0.0208 | 0.7251 | 0.8547 | 0.7113 | 0.8270 |
| Production warm | kubernetes-v1.32.0 | first | 1 | Kujo fd | 1 | 0.0054 | 0.0552 | 0.7152 | 0.8750 | 0.7113 | 0.8270 |
| Production warm | kubernetes-v1.32.0 | startup | 1 | kujo find | 1 | 0.0304 | 0.0189 | 0.6023 | 0.8815 | 0.6778 | 0.9891 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 58.6475 | 36.8903 | 481.1533 | 626.0338 | 495.2961 | 588.5209 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1 | 77.1364 | 61.3856 | 528.4816 | 616.4825 | 522.5294 | 567.3011 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 1 | 33.3939 | -0.9775 | 516.6210 | 611.2231 | 522.5294 | 567.3011 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 0.0725 | -7.2954 | 471.3390 | 548.0405 | 478.8451 | 494.6516 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 5.9233 | 6.4332 | 402.1728 | 475.8407 | 407.2424 | 489.5050 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 30.1712 | 42.6688 | 386.4941 | 450.3294 | 392.1266 | 455.9764 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 34.6752 | 44.2969 | 388.5472 | 466.7437 | 392.1266 | 455.9764 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 1 | 36.6052 | 39.7397 | 410.2210 | 495.5482 | 407.9145 | 485.6625 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 7.8631 | 27.4381 | 389.9095 | 468.8861 | 398.5199 | 480.1630 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 1 | 8.0065 | 13.1301 | 382.5306 | 458.0438 | 384.8812 | 435.1248 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 2.8616 | 12.8231 | 392.2496 | 448.0578 | 391.3266 | 450.7490 |
