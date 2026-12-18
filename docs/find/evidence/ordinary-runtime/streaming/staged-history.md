Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50228355080 | 160 | 159 | 319 | 17 | 2 |
| 50286637240 | 155 | 154 | 309 | 27 | 1 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 2 | 11.9052 | 11.0175 | 306.9201 | 344.8729 | 295.8573 | 345.4206 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 16.5658 | -23.1360 | 993.1705 | 1092.4713 | 982.3800 | 1028.6249 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0234 | 0.1412 | 2.0678 | 2.1566 | 2.0851 | 2.2166 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 0.9099 | 2.4857 | 154.3726 | 161.8545 | 159.3978 | 162.9073 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 1 | 0.3436 | 1.5283 | 35.3957 | 39.2603 | 34.9802 | 37.6904 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 0.5578 | -0.6244 | 62.1881 | 62.6936 | 61.7812 | 62.0050 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 0.1452 | -0.1483 | 61.9087 | 63.2507 | 61.7812 | 62.0050 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 0.5039 | -0.2274 | 47.4034 | 48.8326 | 47.6500 | 48.7626 |
| Production warm | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 0.4930 | 0.0634 | 47.0315 | 48.3908 | 47.6500 | 48.7626 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 0.0030 | -0.1694 | 46.3834 | 47.0715 | 46.3800 | 47.0366 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 0.0302 | 0.0958 | 46.7692 | 47.9692 | 46.3800 | 47.0366 |
| Production cold | linux-6.12 | all | 1 | kujo find | 1 | 22.7346 | 22.4475 | 1112.9481 | 1233.6299 | 1118.2927 | 1215.7990 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1 | 0.3117 | 51.8931 | 1148.2854 | 1200.3879 | 1138.8383 | 1247.8599 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 24.5285 | 32.0698 | 1133.1241 | 1244.4046 | 1150.4841 | 1219.9199 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 20.9841 | 22.4394 | 1011.0975 | 1072.4153 | 993.8897 | 1073.9347 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 13.6117 | 20.1940 | 990.4061 | 1049.1769 | 993.8897 | 1073.9347 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 11.6507 | 9.2703 | 954.7692 | 1002.6404 | 955.3748 | 1017.8673 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 0.1146 | 5.8578 | 951.6534 | 1027.8437 | 962.8930 | 1043.9588 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 13.4651 | -3.2292 | 1156.9522 | 1237.2297 | 1128.1287 | 1207.2732 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 0.3885 | -5.2228 | 256.5120 | 282.8182 | 263.1368 | 286.5182 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 1 | 1.6963 | 12.7571 | 250.0026 | 280.4876 | 263.8858 | 287.5974 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 6.5832 | 3.3556 | 275.7274 | 290.7145 | 272.3854 | 295.2510 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 1 | 6.3799 | 2.7203 | 263.8192 | 304.7077 | 272.3854 | 295.2510 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 4.2383 | 19.1569 | 739.8989 | 786.2815 | 759.7214 | 808.1485 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 10.1069 | 22.9511 | 752.8347 | 798.9694 | 759.7214 | 808.1485 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 6.1776 | 18.2960 | 730.4281 | 779.4427 | 746.4652 | 814.3355 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 0.9589 | -0.4758 | 201.3636 | 223.0301 | 205.6203 | 219.9707 |
