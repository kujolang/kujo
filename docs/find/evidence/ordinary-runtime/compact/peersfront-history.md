Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50180652491 | 149 | 151 | 300 | 36 | 2 |
| 50207775016 | 153 | 159 | 312 | 24 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.2380 | -0.8154 | 16.5779 | 16.8249 | 15.9617 | 16.4793 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 2 | 4.7336 | 38.9204 | 1128.4715 | 1209.0749 | 1137.2182 | 1194.8196 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 2 | 7.5242 | 7.2785 | 990.0282 | 1015.5112 | 997.2899 | 1027.5398 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 3.5479 | -1.6672 | 320.1649 | 329.1586 | 322.6305 | 336.2924 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 1.9336 | -2.4485 | 322.3681 | 330.8112 | 322.6305 | 336.2924 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 1 | 0.1243 | 0.1795 | 1.4150 | 1.7987 | 1.2651 | 1.5576 |
| Synthetic warm | kujo-source | default | 1 | Kujo fd | 1 | 0.1782 | 0.2766 | 1.4624 | 1.6426 | 1.2651 | 1.5576 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 1 | 0.4789 | -0.1005 | 12.9617 | 13.3662 | 11.5805 | 12.7635 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 1 | 0.4102 | 0.1211 | 19.4806 | 20.5391 | 19.6816 | 19.9293 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 0.2987 | 0.2804 | 19.6989 | 20.3404 | 19.6816 | 19.9293 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 1 | 0.3846 | -0.8381 | 12.4090 | 13.0581 | 12.1969 | 12.6612 |
| Production warm | linux-6.12 | default | 1 | kujo find | 1 | 0.0520 | 0.1341 | 59.5471 | 69.6961 | 59.3680 | 69.6245 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 11.9729 | 38.3396 | 1440.6747 | 1468.0236 | 1424.3549 | 1480.2294 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 10.7964 | 20.2965 | 1425.3951 | 1463.1784 | 1424.3549 | 1480.2294 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 1 | 19.6221 | 15.3052 | 1168.6284 | 1249.4819 | 1182.1010 | 1217.6982 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 12.0653 | 34.5106 | 1130.1841 | 1202.8326 | 1137.2182 | 1194.8196 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 1.2701 | -13.2195 | 951.3836 | 1047.8901 | 976.3957 | 1033.6775 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 33.4183 | 48.8218 | 933.0953 | 1035.1254 | 936.4500 | 1001.6273 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 1.4683 | 2.5179 | 990.9003 | 1027.6598 | 997.2899 | 1027.5398 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 1 | 15.5759 | 13.6329 | 46.8972 | 791.3891 | 711.2195 | 786.0904 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 1 | 16.6789 | 15.7769 | 749.4906 | 782.1971 | 711.2195 | 786.0904 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 18.1391 | 30.6371 | 727.3494 | 796.1392 | 767.6714 | 781.5006 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 1 | 8.3006 | 10.4446 | 766.9226 | 836.3701 | 781.9078 | 821.4638 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 0.4997 | 12.8356 | 742.9306 | 882.8263 | 781.9078 | 821.4638 |
