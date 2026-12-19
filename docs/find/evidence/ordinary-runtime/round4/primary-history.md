Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50526963696 | 155 | 163 | 318 | 18 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.0198 | 0.6155 | 32.1302 | 32.7066 | 32.0419 | 32.6529 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 2 | 0.1321 | -0.6361 | 92.3939 | 93.5937 | 92.5290 | 99.5195 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 2 | 94.6213 | 119.5402 | 104.9000 | 226.4739 | 121.5424 | 220.3722 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 2 | 87.8195 | 114.9948 | 105.5470 | 226.4085 | 121.5424 | 220.3722 |
| Synthetic warm | kujo-source | first | 8 | kujo find | 1 | 0.0096 | 0.0446 | 0.6556 | 0.7044 | 0.6548 | 0.6744 |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 1 | 0.0216 | 0.0252 | 0.6180 | 0.6613 | 0.6098 | 0.6436 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 1 | 0.1948 | -0.1131 | 10.3964 | 12.6540 | 10.0635 | 10.4653 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 1 | 0.3219 | -0.7513 | 33.3791 | 36.6402 | 34.8190 | 35.4509 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 4.5711 | 5.8531 | 65.4403 | 71.8027 | 67.0931 | 70.5202 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 1 | 0.6431 | 0.5647 | 66.8080 | 69.1781 | 67.0931 | 70.5202 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 0.3338 | 0.7589 | 90.0057 | 97.9428 | 92.5290 | 99.5195 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 4.7496 | 6.2660 | 26.3563 | 35.3896 | 25.2862 | 31.3568 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 1.5572 | -9.8202 | 647.8195 | 682.0765 | 651.3335 | 701.4301 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 1.5436 | 3.2453 | 640.2712 | 684.4545 | 651.3335 | 701.4301 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 12.1386 | 17.4283 | 402.6185 | 476.6343 | 398.7628 | 434.8983 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 0.2192 | -0.1789 | 431.4301 | 452.9513 | 432.4331 | 440.5689 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 1 | 6.7574 | 6.9202 | 434.4049 | 458.3354 | 432.4331 | 440.5689 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 16.6200 | 15.1667 | 397.1288 | 444.9641 | 396.1625 | 424.9011 |
