Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50228355080 | 160 | 159 | 319 | 17 | 2 |
| 50302045905 | 144 | 153 | 297 | 39 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 2 | 0.0506 | 0.2634 | 18.0106 | 20.0428 | 18.0764 | 18.8462 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 2 | 16.7788 | 9.7926 | 991.8422 | 1051.5021 | 987.4141 | 1024.5649 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 2 | 0.1332 | 6.5262 | 300.2349 | 326.7416 | 304.5450 | 326.1788 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 2 | 8.8393 | 21.1356 | 841.8683 | 888.6101 | 840.5313 | 878.2809 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 2 | 5.4359 | -5.9186 | 995.4014 | 1046.2760 | 995.6457 | 1037.1270 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 16.4054 | 5.5884 | 254.1212 | 290.5043 | 268.4184 | 285.5451 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 3.0624 | 1.5551 | 267.3396 | 285.8088 | 268.4184 | 285.5451 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 2 | 6.4918 | 3.9913 | 182.5046 | 223.1423 | 193.7821 | 220.1959 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.1087 | 0.0075 | 1.9261 | 2.0072 | 1.8315 | 1.8930 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0857 | -0.0001 | 1.9107 | 1.9614 | 1.8315 | 1.8930 |
| Synthetic warm | generated-30000 | default | 8 | Kujo fd | 1 | 0.0093 | 0.0835 | 3.3933 | 3.5588 | 3.5142 | 4.0029 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 1 | 0.4663 | 0.5813 | 17.3694 | 33.6734 | 17.6331 | 19.7259 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 0.5875 | 2.8463 | 118.2354 | 122.6967 | 118.7525 | 121.5537 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 1 | 0.2784 | 0.4385 | 29.5130 | 33.0913 | 29.2149 | 32.0106 |
| Synthetic cold | generated-30000 | sorted | 8 | kujo find | 1 | 1.6276 | 1.5544 | 44.2787 | 45.6065 | 43.2524 | 45.6529 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 1 | 0.1071 | -0.1505 | 29.3174 | 29.8149 | 28.7896 | 32.7043 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 0.3711 | -0.0328 | 61.1429 | 61.4223 | 60.3390 | 61.2161 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 0.3166 | 0.0056 | 60.7680 | 61.8463 | 60.3390 | 61.2161 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 0.1651 | 18.8405 | 967.0885 | 1068.5784 | 1015.4671 | 1076.6083 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1 | 10.1089 | 17.5845 | 1013.0096 | 1082.8753 | 1029.6608 | 1076.6429 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 31.3597 | 25.4390 | 989.8062 | 1033.5484 | 983.5822 | 1008.4551 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 30.2530 | 8.8534 | 986.4845 | 1025.2400 | 983.5822 | 1008.4551 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 1 | 8.7989 | 9.4220 | 301.5883 | 328.5060 | 310.7763 | 329.2186 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1 | 2.1478 | 1.4969 | 304.0779 | 324.2343 | 310.7763 | 329.2186 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1 | 4.8251 | -9.1036 | 307.4960 | 323.5913 | 303.3487 | 315.5397 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | 1.9219 | 1.2019 | 303.6096 | 318.4403 | 303.3487 | 315.5397 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 1 | 10.4552 | -0.2164 | 336.8025 | 354.5482 | 322.4230 | 349.8990 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 1 | 6.8753 | 14.3977 | 336.2558 | 364.2169 | 322.4230 | 349.8990 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 3.2991 | -9.1084 | 877.6601 | 905.2145 | 867.9169 | 890.1358 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 8.3337 | -1.1432 | 873.1625 | 922.3452 | 867.9169 | 890.1358 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 3.9021 | 2.7585 | 846.7364 | 892.4291 | 838.8772 | 869.1424 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 5.7889 | -1.3748 | 995.5241 | 1029.0076 | 995.6457 | 1037.1270 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 3.7413 | -0.2019 | 238.8641 | 281.4200 | 254.5099 | 267.6839 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 5.1246 | 4.2591 | 257.0201 | 277.8792 | 254.5099 | 267.6839 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 6.0103 | -8.8430 | 273.2100 | 294.8011 | 261.3304 | 294.6840 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 1 | 10.0167 | 7.9322 | 269.6268 | 291.3615 | 261.3304 | 294.6840 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 1 | 10.6488 | 7.8733 | 683.2048 | 752.7854 | 662.3003 | 781.4335 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 1 | 17.0417 | 11.9769 | 667.0109 | 728.6859 | 662.3003 | 781.4335 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 0.1137 | 0.5244 | 666.6768 | 697.5848 | 662.3976 | 692.1969 |
