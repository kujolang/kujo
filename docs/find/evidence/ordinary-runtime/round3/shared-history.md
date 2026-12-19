Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |
| 50461989006 | 154 | 162 | 316 | 20 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.0732 | 0.1361 | 32.9019 | 33.6980 | 33.1387 | 33.8332 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 2 | 5.1950 | 15.8562 | 618.5175 | 645.7556 | 617.3314 | 650.8582 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 2 | 11.8542 | -4.9405 | 597.3243 | 657.5870 | 594.7482 | 663.9378 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 2 | 12.9595 | -1.0208 | 595.2143 | 658.5578 | 594.7482 | 663.9378 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 0.0728 | -1.2896 | 86.3272 | 87.5838 | 84.5460 | 86.8684 |
| Synthetic warm | kujo-source | all | 1 | kujo find | 1 | 0.0038 | 0.0412 | 0.7408 | 0.8116 | 0.7763 | 0.9560 |
| Synthetic warm | generated-30000 | first | 1 | kujo find | 1 | 0.0057 | 0.0489 | 0.6327 | 0.6895 | 0.6637 | 0.7026 |
| Synthetic warm | generated-30000 | startup | 1 | kujo find | 1 | 0.0034 | 0.0121 | 0.6151 | 0.6520 | 0.6151 | 0.6449 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 0.8162 | 0.3589 | 99.5724 | 103.7583 | 97.3468 | 104.9973 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.1801 | -0.4005 | 19.4564 | 20.9729 | 19.4917 | 20.4144 |
| Production warm | linux-6.12 | metadata | 1 | Kujo fd | 1 | 0.7034 | 10.4493 | 95.7185 | 104.4904 | 93.0364 | 109.8596 |
| Production warm | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 2.6064 | 3.0760 | 9.9877 | 14.6806 | 9.8252 | 17.0906 |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 6.9093 | 3.9101 | 17.9905 | 31.1590 | 15.5725 | 29.4922 |
| Production warm | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 1 | 0.0761 | 0.4367 | 15.9644 | 27.8991 | 15.5725 | 29.4922 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 8.4313 | 27.6723 | 566.9569 | 625.6746 | 565.3958 | 588.4813 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 1 | 4.4162 | 4.5079 | 77.3508 | 85.1148 | 78.1582 | 87.1325 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 4.4290 | 5.5787 | 75.7233 | 96.4087 | 78.1582 | 87.1325 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 1 | 15.3473 | 19.1571 | 105.1837 | 448.9436 | 395.9715 | 432.1797 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 1 | 11.6059 | 12.7890 | 409.5475 | 447.5099 | 395.9715 | 432.1797 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 1 | 0.6974 | -0.0767 | 392.6558 | 405.7209 | 396.3393 | 438.3088 |
