Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50510473723 | 149 | 155 | 304 | 32 | 1 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.4905 | 1.1178 | 14.0582 | 14.1812 | 13.2796 | 14.0842 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 2 | 0.7905 | 7.8224 | 962.4349 | 1073.1288 | 964.5047 | 994.5445 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 7.7394 | -7.3183 | 266.3635 | 288.2959 | 259.1736 | 288.4006 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 5.6889 | 3.5892 | 127.2109 | 130.2402 | 122.0267 | 125.2634 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 0.4364 | -0.2297 | 117.7701 | 121.6212 | 120.6758 | 125.7127 |
| Synthetic cold | generated-30000 | metadata | 1 | Kujo fd | 1 | 5.4034 | 11.2615 | 326.1359 | 345.3053 | 335.6281 | 342.1692 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.1975 | 0.8529 | 25.5417 | 28.1629 | 25.6401 | 28.4008 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 1 | 0.3810 | 1.6619 | 30.2280 | 30.8768 | 29.4125 | 31.3471 |
| Synthetic cold | generated-30000 | traversal-only | 8 | Kujo fd | 1 | 1.7662 | 4.7610 | 26.8425 | 32.2547 | 29.4125 | 31.3471 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 1 | 2.0859 | 13.7283 | 1113.4936 | 1137.8108 | 1086.8989 | 1142.4608 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 0.9307 | -10.0749 | 1077.0985 | 1168.9687 | 1107.1001 | 1156.9222 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 4.8272 | 12.5913 | 1055.3190 | 1210.5945 | 1080.9577 | 1171.4082 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 11.9410 | 23.2953 | 1102.0247 | 1172.1788 | 1080.9577 | 1171.4082 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 7.0396 | 35.4221 | 1638.4019 | 1692.5221 | 1593.6191 | 1680.3798 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1 | 1.9750 | 10.6792 | 289.9441 | 329.1393 | 307.5534 | 330.9858 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1 | 12.2331 | 25.4496 | 304.4853 | 335.9386 | 306.2779 | 329.9974 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | 1.1764 | 9.3882 | 308.8127 | 329.7853 | 306.2779 | 329.9974 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 6.3226 | 9.9992 | 309.3692 | 326.8890 | 307.1648 | 331.7470 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 8.4940 | 45.6457 | 982.6454 | 1070.8250 | 1014.8037 | 1058.8789 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 1.1570 | 9.8872 | 886.9561 | 938.2309 | 903.2900 | 955.1372 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 17.6083 | -10.4287 | 903.3250 | 984.9472 | 900.9710 | 982.3235 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 1.8460 | -0.4946 | 249.5673 | 273.1797 | 255.8441 | 279.3557 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 1.4726 | 3.5192 | 259.7489 | 280.0529 | 258.7421 | 281.2744 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 0.5241 | 9.4534 | 274.7065 | 291.7918 | 275.2337 | 298.6571 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 2.7545 | -2.0189 | 257.6115 | 295.0625 | 260.3361 | 300.4080 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 26.1917 | 25.4597 | 694.8498 | 720.2279 | 686.3614 | 706.5224 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 3.9139 | 4.3384 | 676.0392 | 704.8296 | 686.3614 | 706.5224 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 1 | 10.1184 | 36.2916 | 687.3336 | 761.5382 | 662.0592 | 775.6773 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 30.3617 | 48.6814 | 667.7056 | 752.1789 | 662.0592 | 775.6773 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 1 | 8.3161 | 8.5372 | 185.7503 | 223.5513 | 209.6707 | 218.4846 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 1 | 5.3591 | 9.7887 | 205.7973 | 219.5256 | 209.6707 | 218.4846 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 1 | 11.0684 | 21.4653 | 188.3883 | 225.4008 | 189.5920 | 224.7282 |
