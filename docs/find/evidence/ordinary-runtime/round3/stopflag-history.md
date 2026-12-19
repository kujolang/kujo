Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |
| 50443520912 | 144 | 149 | 293 | 43 | 3 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.1279 | -0.0237 | 14.5968 | 14.9255 | 14.4798 | 15.0338 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 0.4279 | 0.0682 | 9.6832 | 9.7205 | 9.2746 | 9.5681 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 0.4884 | 0.7945 | 24.5466 | 26.2930 | 25.1605 | 25.7320 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 2 | 3.2683 | 9.5295 | 842.1794 | 870.1587 | 844.7315 | 893.0421 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 2 | 5.5908 | 8.7468 | 734.9399 | 749.3754 | 729.9349 | 745.8715 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 3.9105 | -0.0210 | 112.8820 | 246.9105 | 228.1435 | 256.5619 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 0.4986 | -2.6402 | 166.8004 | 256.5297 | 228.1435 | 256.5619 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 2 | 1.7024 | -16.1739 | 129.4373 | 240.7241 | 215.5708 | 243.7347 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 1 | 0.0566 | 0.0324 | 1.1214 | 1.1682 | 1.1002 | 1.1179 |
| Synthetic warm | generated-30000 | extension | 1 | kujo find | 1 | 0.1576 | -0.0122 | 11.5134 | 11.7798 | 11.5158 | 11.7689 |
| Synthetic warm | generated-30000 | extension | 1 | Kujo fd | 1 | 0.0959 | 0.0020 | 11.6532 | 11.7355 | 11.5158 | 11.7689 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 2.9366 | 0.5802 | 22.4137 | 24.4955 | 19.8000 | 23.7786 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 1 | 2.0501 | -0.5918 | 19.6424 | 25.3770 | 19.8000 | 23.7786 |
| Million entries warm | generated-1000000 | default | 1 | kujo find | 1 | 70.2356 | -49.2784 | 76.0936 | 188.8016 | 80.9697 | 170.2633 |
| Million entries warm | generated-1000000 | default | 1 | Kujo fd | 1 | 113.1042 | 67.1031 | 75.1331 | 240.1098 | 80.9697 | 170.2633 |
| Million entries warm | generated-1000000 | extension | 1 | kujo find | 1 | 5.9605 | 21.4646 | 344.0844 | 372.0586 | 363.4250 | 365.5807 |
| Production warm | linux-6.12 | default | 1 | kujo find | 1 | 0.1624 | -0.2554 | 54.2076 | 75.6722 | 56.2624 | 70.7944 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 1 | 6.4701 | 0.9969 | 0.6460 | 9.2483 | 0.7482 | 9.3642 |
| Production warm | linux-6.12 | startup | 1 | Kujo fd | 1 | 0.0438 | 0.1073 | 0.6670 | 9.7400 | 0.7482 | 9.3642 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 0.4962 | -0.4610 | 39.5713 | 40.8195 | 39.1270 | 39.8176 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 0.7135 | -0.0889 | 39.6749 | 41.2313 | 39.1270 | 39.8176 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 0.2106 | 0.0732 | 32.8638 | 33.8497 | 32.7276 | 33.4273 |
| Production warm | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 0.3637 | 0.2047 | 33.1847 | 33.4939 | 32.7276 | 33.4273 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 0.3038 | 0.0705 | 31.7618 | 32.5662 | 31.4704 | 32.0556 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 0.7062 | 0.4972 | 31.6162 | 32.6058 | 31.4704 | 32.0556 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1 | 3.6459 | 1.9346 | 122.8242 | 278.8471 | 266.8235 | 275.6096 |
| Production cold | linux-6.12 | all | 8 | kujo find | 1 | 0.8382 | 6.6393 | 121.9249 | 281.1797 | 262.9977 | 276.2624 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 1 | 1.0430 | 9.9824 | 215.8535 | 289.3966 | 262.9977 | 276.2624 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1 | 5.6267 | 4.3126 | 133.4059 | 296.9759 | 259.6292 | 283.0324 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | 2.2848 | 1.0749 | 252.6406 | 285.1039 | 259.6292 | 283.0324 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 1 | 0.1027 | 2.5755 | 227.0102 | 296.7698 | 283.8041 | 294.3307 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 3.3552 | 3.2260 | 133.9421 | 299.7521 | 263.0719 | 283.0255 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 5.6338 | -0.2130 | 741.5941 | 748.1946 | 739.0577 | 744.5937 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 3.9430 | 1.9514 | 741.1755 | 750.0167 | 739.0577 | 744.5937 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 1.5796 | 0.6583 | 221.4099 | 242.2714 | 229.6531 | 240.7197 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 1.6849 | -0.6187 | 238.8111 | 248.3246 | 220.9007 | 243.8076 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 1 | 14.4783 | -1.6283 | 238.2753 | 247.2276 | 215.5708 | 243.7347 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 8.3365 | 0.8556 | 125.0454 | 192.1566 | 173.8229 | 180.7652 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 3.6481 | 2.6727 | 115.6848 | 256.4127 | 239.4741 | 247.5362 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 1 | 2.2979 | -0.8106 | 235.5129 | 251.5130 | 238.0778 | 242.5532 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 13.3662 | 3.6098 | 166.3535 | 189.6245 | 129.4178 | 187.1832 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 1 | 0.3270 | -10.8167 | 84.0970 | 176.4265 | 149.5701 | 182.2961 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1 | 31.3984 | -0.2845 | 189.3560 | 191.6946 | 149.5701 | 182.2961 |
