Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50415631181 | 151 | 161 | 312 | 24 | 0 |
| 50427407503 | 152 | 158 | 310 | 26 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 12.8233 | 31.0977 | 1015.7488 | 1070.1807 | 1019.8000 | 1127.5870 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 2 | 7.9632 | 2.3263 | 303.0202 | 326.2200 | 290.2633 | 326.1589 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 2 | 3.4234 | 2.8577 | 299.1573 | 324.1136 | 302.5696 | 317.3373 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2 | 15.8997 | -5.2304 | 863.8572 | 909.6656 | 840.8441 | 894.8115 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 2 | 24.6218 | 36.8293 | 874.6144 | 949.2511 | 851.6475 | 896.2924 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0903 | 0.0326 | 1.9595 | 2.0024 | 1.8344 | 1.9686 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0663 | 0.0404 | 1.9374 | 1.9898 | 1.8344 | 1.9686 |
| Synthetic warm | generated-30000 | default | 8 | kujo find | 1 | 0.1371 | 0.4763 | 3.6096 | 3.9688 | 3.4711 | 3.9397 |
| Synthetic cold | kujo-source | extension | 1 | kujo find | 1 | 0.2221 | 1.4976 | 10.9243 | 13.1181 | 12.0359 | 12.1437 |
| Synthetic cold | kujo-source | regex | 8 | kujo find | 1 | 0.3372 | 1.6536 | 10.7483 | 11.5768 | 10.7394 | 11.7368 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 1 | 0.8070 | 2.4177 | 30.5936 | 31.4889 | 29.2626 | 31.4040 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 1 | 0.7174 | 0.3268 | 29.3157 | 30.9798 | 29.7702 | 30.3984 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 1 | 5.9041 | 21.7244 | 999.6387 | 1034.5707 | 993.7541 | 1036.5726 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 1 | 13.1115 | 21.8908 | 1045.2788 | 1076.1847 | 1019.8000 | 1127.5870 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 13.0729 | 33.9137 | 988.8698 | 1049.2244 | 1007.9303 | 1063.7181 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1 | 0.2311 | -12.9005 | 299.7431 | 316.6668 | 290.2633 | 326.1589 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 30.0520 | 14.5234 | 868.3148 | 911.5651 | 840.8441 | 894.8115 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 1.5786 | 11.4383 | 872.5530 | 930.1828 | 851.6475 | 896.2924 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 10.0359 | 16.1039 | 839.7606 | 951.5204 | 851.5102 | 882.6056 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 15.8919 | 14.1910 | 256.6099 | 279.3719 | 254.3544 | 269.6715 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 0.5921 | 1.8205 | 253.0611 | 280.8588 | 254.3544 | 269.6715 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 7.6336 | 3.2550 | 262.2258 | 276.8980 | 254.2938 | 270.8532 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 1 | 7.1535 | 1.2828 | 254.8353 | 277.3911 | 254.2938 | 270.8532 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 1 | 1.1562 | 1.5162 | 75.4904 | 718.9975 | 668.7503 | 713.3754 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 10.3795 | 3.9820 | 194.8535 | 225.7527 | 190.3539 | 230.2981 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 6.7863 | -1.9288 | 181.3018 | 224.0411 | 190.3539 | 230.2981 |
