Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |
| 50443428013 | 155 | 155 | 310 | 26 | 1 |
| 50443520912 | 144 | 149 | 293 | 43 | 3 |
| 50443679861 | 139 | 146 | 285 | 51 | 0 |
| 50449520679 | 147 | 165 | 312 | 24 | 3 |
| 50455751887 | 153 | 160 | 313 | 23 | 0 |
| 50455815539 | 156 | 160 | 316 | 20 | 2 |
| 50461989006 | 154 | 162 | 316 | 20 | 0 |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 6 | 0.4322 | 0.4665 | 32.6354 | 33.9774 | 33.2196 | 34.0235 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 5 | 0.0393 | 0.0736 | 1.0042 | 1.0993 | 1.0045 | 1.0302 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 5 | 0.6644 | -0.3292 | 23.3564 | 24.6737 | 22.9223 | 23.5385 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5 | 96.6230 | 108.2349 | 107.9942 | 307.4353 | 124.4446 | 227.1305 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 5 | 10.5262 | 39.2682 | 615.0299 | 691.6360 | 644.5762 | 780.3000 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 5 | 1.0714 | -0.0288 | 85.9548 | 100.9682 | 84.9051 | 88.8177 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 4 | 0.4440 | 0.2489 | 32.2376 | 32.9627 | 32.1668 | 33.5483 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 4 | 0.0584 | -0.2604 | 12.8077 | 12.8782 | 12.7508 | 12.9688 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 4 | 78.4827 | 103.1121 | 104.7115 | 226.3698 | 124.4446 | 227.1305 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 4 | 40.4565 | -5.4179 | 543.1647 | 630.9268 | 543.2455 | 636.5608 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 3 | 0.6126 | 0.0699 | 30.7944 | 32.9568 | 32.1668 | 33.5483 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 3 | 6.8585 | -0.4313 | 516.5107 | 550.1493 | 519.9826 | 559.5602 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 3 | 21.5577 | -20.3157 | 575.2200 | 675.4670 | 543.2455 | 636.5608 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 3 | 0.2970 | 0.3418 | 85.5913 | 100.4426 | 84.9051 | 88.8177 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 3 | 14.0520 | 26.9444 | 391.8948 | 533.0418 | 426.9919 | 637.8798 |
| Synthetic warm | kujo-source | all | 1 | kujo find | 2 | 0.1535 | 0.2062 | 0.8062 | 1.0873 | 0.8060 | 0.8639 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 2 | 3.6214 | 14.1679 | 99.7415 | 120.4091 | 104.8317 | 117.3999 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | 36.6811 | 88.1800 | 642.6875 | 774.9603 | 619.6165 | 797.9464 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 2 | 9.2595 | 11.2177 | 516.2595 | 560.5480 | 519.9826 | 559.5602 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2 | 2.0149 | 1.4644 | 82.9318 | 96.0216 | 82.5133 | 94.8190 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 1 | 5.6533 | 6.2249 | 76.6111 | 90.3766 | 78.2614 | 91.4394 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 1 | 0.9796 | 2.7039 | 22.7253 | 24.8881 | 23.3271 | 25.3501 |
| Production warm | linux-6.12 | first | 8 | kujo find | 1 | 0.0524 | 0.0149 | 0.6803 | 0.8657 | 0.6637 | 1.0950 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 1 | 0.1592 | 2.8885 | 97.8429 | 104.0892 | 99.4019 | 105.6839 |
