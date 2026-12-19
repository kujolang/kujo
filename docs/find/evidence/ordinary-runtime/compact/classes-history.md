Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50219419986 | 158 | 158 | 316 | 20 | 0 |
| 50228355080 | 160 | 159 | 319 | 17 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.4222 | 0.0711 | 22.5556 | 23.6142 | 22.4004 | 22.8611 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 2 | 2.0075 | 1.0533 | 1192.7287 | 1277.3436 | 1230.1042 | 1289.0064 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 4.6976 | -0.3935 | 320.2495 | 335.0899 | 316.0904 | 324.5746 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 2.4813 | -0.6871 | 319.8660 | 328.1015 | 316.0904 | 324.5746 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 0.9371 | 0.2663 | 23.2302 | 23.5120 | 22.4004 | 22.8611 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 1 | 0.8523 | 0.9263 | 52.6589 | 53.0547 | 50.4205 | 52.3635 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 7.0943 | 8.1694 | 1412.8367 | 1456.9742 | 1425.1931 | 1469.1159 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 1.4841 | 3.8674 | 1418.8286 | 1439.3990 | 1425.1931 | 1469.1159 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 0.0403 | -0.0644 | 375.4243 | 384.1602 | 377.3383 | 378.9793 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 17.1654 | -0.6019 | 964.5352 | 1044.0342 | 990.9345 | 1054.9102 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 19.1171 | 18.6933 | 964.9918 | 1036.4379 | 990.9345 | 1054.9102 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 1 | 16.0770 | -29.8383 | 1158.3378 | 1357.2556 | 1143.7937 | 1216.1216 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 1 | 35.5588 | 20.4430 | 1083.3198 | 1163.8275 | 1073.1174 | 1114.1751 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 1 | 12.5728 | -2.2636 | 1105.0992 | 1149.1439 | 1073.1174 | 1114.1751 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 4.6057 | -23.8553 | 805.3488 | 838.5822 | 813.2068 | 851.1702 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 1 | 4.4060 | 1.5366 | 242.8253 | 252.6829 | 245.9405 | 256.0880 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1 | 1.7054 | -0.8891 | 239.4577 | 256.2654 | 245.9405 | 256.0880 |
