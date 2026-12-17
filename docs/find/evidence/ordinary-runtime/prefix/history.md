Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 49894139324 | 135 | 142 | 277 | 59 | 6 |
| 49913075190 | 149 | 160 | 309 | 27 | 3 |
| 49925514941 | 143 | 150 | 293 | 43 | 12 |
| 49936806723 | 142 | 153 | 295 | 41 | 5 |
| 49952613897 | 140 | 152 | 292 | 44 | 6 |
| 49961212755 | 138 | 135 | 273 | 63 | 3 |
| 49973336572 | 130 | 140 | 270 | 66 | 15 |
| 49981944844 | 140 | 151 | 291 | 45 | 8 |
| 49993507233 | 143 | 155 | 298 | 38 | 7 |
| 50006302012 | 143 | 151 | 294 | 42 | 6 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 10 | 1.4028 | -0.3614 | 13.8062 | 14.2835 | 12.7175 | 13.0679 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 10 | 0.8336 | -0.3509 | 18.2672 | 18.6660 | 16.9612 | 17.9679 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 9 | 0.0162 | 0.0360 | 0.9989 | 1.1250 | 1.0062 | 1.1067 |
| Synthetic cold | kujo-source | regex | 8 | kujo find | 9 | 0.0929 | -0.2972 | 9.5949 | 10.3811 | 9.4273 | 10.5199 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 9 | 0.0021 | -0.2125 | 9.9641 | 10.4437 | 9.7859 | 10.7727 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 9 | 0.1213 | -1.4374 | 10.3348 | 10.3759 | 10.1927 | 10.4845 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 9 | 25.8105 | 34.8751 | 430.2032 | 646.6518 | 434.4338 | 485.1576 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 8 | 0.0871 | 0.0807 | 9.4750 | 10.1158 | 9.3492 | 10.1731 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 8 | 1.1528 | 1.7373 | 34.2343 | 35.6840 | 33.5760 | 33.9317 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 8 | 1.5145 | 1.2171 | 35.8670 | 36.3375 | 34.6337 | 36.9064 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 8 | 3.6184 | 0.0327 | 426.4143 | 497.5990 | 425.0462 | 453.6467 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 8 | 1.5937 | 0.7275 | 80.5310 | 83.0150 | 78.6060 | 82.5876 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 7 | 1.0562 | 0.9585 | 11.3113 | 13.3478 | 10.7524 | 11.2531 |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 7 | 0.4733 | -0.2904 | 13.2807 | 13.7095 | 12.7175 | 13.0679 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 7 | 20.1713 | 20.4977 | 435.2560 | 469.6234 | 434.4338 | 485.1576 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 6 | 0.0771 | -0.0680 | 18.4162 | 18.7109 | 18.4505 | 18.8210 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 5 | 0.5317 | 0.0097 | 18.4676 | 18.7019 | 17.9029 | 18.4373 |
| Synthetic cold | generated-30000 | traversal-only | 8 | Kujo fd | 5 | 0.1491 | -0.0081 | 18.1066 | 18.5479 | 17.9140 | 18.4630 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 5 | 0.2781 | -8.4044 | 453.8500 | 475.4871 | 443.3457 | 489.4143 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 5 | 0.7481 | -5.5712 | 442.6614 | 463.9207 | 443.3457 | 489.4143 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 5 | 9.3837 | 4.3145 | 425.8536 | 445.1941 | 424.9913 | 446.1713 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 5 | 1.4343 | -10.7509 | 451.2072 | 459.6793 | 448.9485 | 463.9427 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 4 | 0.3691 | -0.1069 | 33.5575 | 34.9606 | 33.5760 | 33.9317 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 4 | 0.2377 | -0.1881 | 18.2228 | 18.9042 | 17.9140 | 18.4630 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 4 | 19.5140 | 18.8589 | 510.6542 | 557.3078 | 509.0142 | 550.0751 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 4 | 1.0049 | 0.7329 | 82.8626 | 86.5437 | 82.8491 | 87.2461 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 4 | 0.9652 | 2.0116 | 83.6827 | 91.2060 | 83.7500 | 87.5146 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 4 | 6.6611 | -2.3453 | 433.0575 | 458.5259 | 424.9913 | 446.1713 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 4 | 3.3322 | 3.6178 | 426.9529 | 467.5626 | 425.0462 | 453.6467 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 4 | 0.4024 | 0.4087 | 79.5776 | 94.3995 | 78.6060 | 82.5876 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 3 | 0.3133 | 2.8449 | 67.3704 | 69.4416 | 66.6746 | 72.6026 |
| Synthetic cold | generated-30000 | metadata | 1 | kujo find | 3 | 6.8319 | 5.3960 | 141.6350 | 147.8369 | 138.8208 | 153.7886 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 3 | 2.2979 | 4.1781 | 139.0938 | 143.3178 | 138.8208 | 153.7886 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 3 | 1.8836 | 3.4320 | 88.3348 | 91.3776 | 88.0259 | 89.8067 |
| Synthetic cold | generated-30000 | extension | 8 | Kujo fd | 3 | 0.1564 | -0.0685 | 18.1643 | 18.2575 | 17.9029 | 18.4373 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 3 | 1.5625 | 116.9551 | 103.7055 | 227.0235 | 119.7776 | 226.4140 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 3 | 1.6350 | 0.2805 | 82.2717 | 97.8830 | 82.8491 | 87.2461 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 3 | 0.7317 | 1.5238 | 82.9106 | 90.4641 | 83.7500 | 87.5146 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 3 | 12.0486 | 19.0604 | 396.9146 | 413.7040 | 388.9286 | 428.5295 |
| Synthetic cold | kujo-source | extension | 1 | kujo find | 2 | 0.0931 | 0.2308 | 9.6820 | 10.0812 | 9.5085 | 9.7731 |
| Production cold | linux-6.12 | all | 8 | kujo find | 2 | 0.5073 | 0.7121 | 83.9843 | 86.5220 | 84.1898 | 85.6511 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 2.3963 | 3.3037 | 66.3314 | 70.4844 | 66.6746 | 72.6026 |
