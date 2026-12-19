Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50527091552 | 150 | 157 | 307 | 29 | 1 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 2 | 0.0075 | 0.0763 | 1.4660 | 1.6490 | 1.5169 | 1.6210 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 2 | 0.5029 | -0.1717 | 34.4177 | 35.4876 | 33.5384 | 35.5219 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | 9.3817 | 21.3838 | 1059.4398 | 1119.1369 | 1090.8602 | 1111.7117 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2 | 1.9350 | 18.3460 | 895.8600 | 958.1940 | 899.6428 | 942.4021 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 2 | 6.8475 | 9.4349 | 896.5299 | 962.6519 | 912.1144 | 932.3704 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.1233 | 0.0338 | 1.9857 | 2.0239 | 1.8671 | 1.8913 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0583 | 0.0448 | 1.8847 | 1.9551 | 1.8671 | 1.8913 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1 | 2.6251 | 1.1567 | 133.4776 | 137.3159 | 132.0316 | 143.2364 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 1.1012 | 2.4987 | 126.9638 | 142.9592 | 132.0316 | 143.2364 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 1 | 0.3822 | 0.0740 | 32.6795 | 33.9002 | 32.3600 | 33.3359 |
| Production warm | kubernetes-v1.32.0 | all | 1 | kujo find | 1 | 0.1199 | 0.6064 | 44.4546 | 46.6062 | 44.8780 | 47.4354 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 1 | 15.1299 | 3.2291 | 1095.1478 | 1164.8256 | 1082.9605 | 1168.2111 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 1 | 4.1584 | 46.8716 | 1079.1979 | 1123.5413 | 1090.8602 | 1111.7117 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 14.0995 | 11.0078 | 1060.2169 | 1127.0457 | 1051.6135 | 1145.9796 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 15.9414 | 12.2772 | 1059.2373 | 1091.1338 | 1051.6135 | 1145.9796 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1 | 16.7227 | 26.3243 | 1054.1912 | 1101.0927 | 1059.5873 | 1090.4773 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 1 | 9.5088 | 1.9506 | 305.9765 | 327.6568 | 312.0060 | 333.3051 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1 | 1.5003 | -8.6343 | 304.9077 | 343.5180 | 305.5236 | 333.2553 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 0.2113 | 6.5277 | 886.3337 | 939.2004 | 893.1166 | 941.9341 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 5.1096 | -15.2370 | 1071.1029 | 1104.7752 | 1062.7649 | 1106.0088 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 1 | 0.1255 | -10.2450 | 1056.5313 | 1084.1100 | 1062.7649 | 1106.0088 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 0.9102 | -4.2281 | 882.3088 | 966.8490 | 905.6408 | 976.6980 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 6.5998 | 6.5624 | 894.1523 | 938.0260 | 905.6408 | 976.6980 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 7.5974 | 4.9913 | 256.4580 | 279.6781 | 259.4796 | 289.5679 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 0.8898 | -0.6008 | 258.8371 | 293.9719 | 256.5591 | 297.7605 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 5.5818 | -4.4105 | 270.2266 | 295.4192 | 272.8595 | 298.2964 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 20.6251 | 19.1908 | 693.8877 | 758.1697 | 696.3089 | 749.3274 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 1.8334 | 7.1249 | 700.7777 | 733.7836 | 696.3089 | 749.3274 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 19.7435 | 30.6801 | 697.2122 | 778.6346 | 704.8948 | 739.7631 |
