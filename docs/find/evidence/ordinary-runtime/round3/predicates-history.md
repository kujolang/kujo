Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |
| 50443428013 | 155 | 155 | 310 | 26 | 1 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 2 | 0.0078 | 0.0303 | 1.9235 | 2.0069 | 1.9086 | 1.9754 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 2 | 0.1318 | 0.3118 | 31.6884 | 34.4920 | 30.9062 | 33.4911 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 1.0692 | -0.0757 | 31.8285 | 33.0430 | 29.3889 | 32.0129 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2 | 0.2074 | 0.4896 | 31.8173 | 33.4732 | 32.3585 | 32.8566 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 2 | 56.4033 | 121.4231 | 104.1571 | 226.2731 | 118.4663 | 225.4721 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 2 | 56.2262 | 119.6157 | 102.8580 | 224.1025 | 118.4663 | 225.4721 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2 | 3.7718 | 3.3375 | 511.4952 | 534.6717 | 505.3870 | 556.9986 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 25.5611 | 16.6962 | 544.1928 | 567.1501 | 530.9169 | 556.6526 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 2 | 19.4601 | 17.4387 | 538.7182 | 568.0706 | 530.9169 | 556.6526 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 3.2017 | 8.6092 | 412.2317 | 433.6849 | 415.7440 | 443.7848 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | 8.4119 | 2.0555 | 399.2387 | 459.8780 | 404.2301 | 446.7151 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 2 | 0.2277 | 4.1270 | 72.7216 | 82.3029 | 74.7486 | 80.3576 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 1 | 0.1191 | -0.2732 | 32.6529 | 32.9620 | 30.9062 | 33.4911 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 0.2231 | 0.8033 | 10.6555 | 11.0974 | 10.5218 | 11.0329 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 1 | 0.4003 | -0.2709 | 12.3844 | 12.9228 | 12.2676 | 12.7473 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 1.2772 | 0.1985 | 32.1377 | 33.4899 | 29.3889 | 32.0129 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 2.3821 | -0.3655 | 85.4129 | 92.8597 | 80.5804 | 89.7365 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 3.1914 | -0.0225 | 83.9187 | 92.1783 | 80.5804 | 89.7365 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 1 | 0.1942 | 1.5771 | 83.0230 | 87.1366 | 84.7208 | 88.2920 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 6.4301 | 0.2781 | 420.4910 | 442.2591 | 416.7182 | 432.9938 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 7.5249 | -0.3529 | 417.9882 | 439.2428 | 416.7182 | 432.9938 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 5.4132 | 4.4135 | 406.0959 | 462.5246 | 413.5901 | 485.6321 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 1 | 2.0092 | 2.2077 | 410.9200 | 455.5515 | 415.7440 | 443.7848 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 6.9822 | 3.5241 | 386.6999 | 423.1359 | 381.3511 | 410.7357 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 14.1316 | 6.7933 | 379.7068 | 409.5662 | 381.3511 | 410.7357 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 0.4899 | 15.0388 | 379.7330 | 403.8130 | 383.7909 | 411.0511 |
