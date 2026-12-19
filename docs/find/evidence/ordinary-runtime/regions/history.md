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
| 50044770435 | 143 | 155 | 298 | 38 | 4 |
| 50060635378 | 146 | 152 | 298 | 38 | 2 |
| 50073174664 | 146 | 153 | 299 | 37 | 2 |
| 50088673185 | 150 | 155 | 305 | 31 | 3 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 13 | 0.4162 | -0.2766 | 13.1272 | 13.7067 | 12.6104 | 12.8113 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 13 | 0.1014 | 0.1861 | 9.7756 | 10.0167 | 9.7897 | 10.0017 |
| Synthetic cold | kujo-source | regex | 8 | kujo find | 11 | 0.2526 | 0.7798 | 9.3187 | 10.2765 | 9.5982 | 9.9784 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 11 | 3.1558 | 12.6239 | 400.5424 | 416.6770 | 402.3129 | 414.0553 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 11 | 1.7604 | -0.0327 | 80.3276 | 82.9648 | 78.4636 | 79.7399 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 10 | 0.0384 | 0.0705 | 1.0023 | 1.1185 | 1.0023 | 1.0426 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 9 | 0.2072 | -0.5245 | 33.0225 | 34.1597 | 32.6962 | 33.5410 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 8 | 11.2009 | 4.7436 | 410.6388 | 460.3330 | 409.8823 | 468.6644 |
| Production cold | linux-6.12 | all | 1 | kujo find | 7 | 2.8826 | 14.0743 | 495.5754 | 531.3690 | 504.8874 | 540.6898 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 7 | 8.3140 | 8.9010 | 506.6552 | 526.0195 | 509.1169 | 525.9803 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 7 | 10.1183 | 8.6542 | 495.6625 | 532.0593 | 509.1169 | 525.9803 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 7 | 11.5621 | 4.3088 | 419.1075 | 450.0269 | 409.8823 | 468.6644 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 7 | 1.1025 | 0.5841 | 78.9015 | 82.6179 | 78.4636 | 79.7399 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 7 | 1.7407 | -3.6188 | 378.8781 | 392.9073 | 386.1025 | 389.1280 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 6 | 0.7818 | 2.1363 | 84.3363 | 88.1616 | 83.7542 | 87.4073 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 6 | 7.5034 | 7.2151 | 508.6487 | 535.8553 | 513.9228 | 545.0192 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 6 | 0.8364 | 5.7480 | 391.7027 | 407.3845 | 393.8680 | 402.6063 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 5 | 0.2983 | 0.4233 | 32.5049 | 33.8874 | 33.2490 | 33.4040 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 5 | 0.0418 | -0.0659 | 32.4239 | 33.3717 | 32.6962 | 33.5410 |
| Production cold | linux-6.12 | default | 1 | kujo find | 5 | 7.1060 | 4.0737 | 514.1612 | 544.7271 | 513.9228 | 545.0192 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 5 | 2.1522 | 8.5706 | 393.5731 | 399.3236 | 385.3198 | 395.0119 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 4 | 0.2387 | -0.0008 | 33.4895 | 33.9345 | 33.2490 | 33.4040 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 4 | 4.7684 | 115.4959 | 106.3562 | 220.9984 | 120.9761 | 221.5110 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 3 | 5.8105 | 116.3132 | 108.2855 | 233.8098 | 120.9761 | 221.5110 |
| Production warm | linux-6.12 | startup | 8 | kujo find | 3 | 0.4272 | 0.4479 | 0.6158 | 3.6227 | 0.8343 | 1.9566 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 3 | 7.4279 | 4.9466 | 508.5466 | 544.5347 | 506.4470 | 577.3147 |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 2 | 0.0013 | 0.0395 | 0.6284 | 0.6756 | 0.6556 | 0.6841 |
| Synthetic warm | generated-30000 | startup | 8 | kujo find | 2 | 0.0028 | 0.0224 | 0.6323 | 0.6854 | 0.6508 | 0.6866 |
| Synthetic warm | kujo-source | startup | 1 | Kujo fd | 1 | 0.0053 | 0.0517 | 0.6325 | 0.6975 | 0.6358 | 0.6744 |
| Synthetic warm | generated-30000 | sorted | 8 | Kujo fd | 1 | 0.1648 | -0.2407 | 10.6581 | 11.9844 | 11.0339 | 11.8360 |
| Production warm | kubernetes-v1.32.0 | startup | 8 | kujo find | 1 | 0.0124 | 0.0174 | 0.6354 | 0.6718 | 0.6352 | 0.7007 |
