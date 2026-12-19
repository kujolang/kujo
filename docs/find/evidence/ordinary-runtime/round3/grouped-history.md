Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |
| 50443679861 | 139 | 146 | 285 | 51 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2 | 0.0092 | -0.9479 | 46.9636 | 48.2117 | 47.3435 | 48.8436 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 0.1443 | 0.9604 | 21.7931 | 25.4154 | 24.6795 | 25.6896 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 2 | 1.1459 | 0.6210 | 24.9868 | 25.3629 | 23.9134 | 26.5663 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 2 | 15.6451 | 17.1000 | 873.6585 | 944.0602 | 876.0216 | 987.5876 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 2 | 3.1290 | 20.2906 | 865.3938 | 920.7133 | 878.2437 | 919.4058 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 2 | 2.7583 | 13.1626 | 877.1939 | 963.3594 | 874.3617 | 917.1135 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 2 | 13.7891 | 19.7407 | 1290.5185 | 1400.0508 | 1292.9663 | 1359.8137 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 2 | 29.8403 | -16.7227 | 855.6124 | 929.1969 | 871.1065 | 942.1753 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 2 | 2.4902 | 13.2808 | 727.7230 | 780.2162 | 745.3570 | 764.7137 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | 15.7130 | 22.0805 | 740.9425 | 819.6251 | 725.6456 | 809.8119 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 2 | 4.8737 | -1.0384 | 133.2770 | 256.4672 | 225.2853 | 247.7527 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 1 | 0.0172 | 0.0057 | 1.1931 | 1.2288 | 1.1983 | 1.2253 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0305 | 0.0119 | 1.3783 | 1.4337 | 1.3524 | 1.4302 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0143 | -0.0227 | 1.3880 | 1.4132 | 1.3524 | 1.4302 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 0.4475 | 0.8995 | 9.3658 | 10.3282 | 9.7107 | 10.1049 |
| Synthetic cold | kujo-source | all | 8 | kujo find | 1 | 0.0005 | 0.4258 | 7.9180 | 10.4528 | 8.1684 | 8.5672 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 0.3463 | 0.4908 | 100.6420 | 106.9198 | 103.3309 | 106.3065 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 1 | 0.7503 | 4.2602 | 101.4519 | 115.8108 | 103.3309 | 106.3065 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 1 | 12.8885 | 12.2435 | 104.2319 | 169.4460 | 103.5097 | 107.8126 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 0.5190 | 1.7391 | 109.5877 | 114.4698 | 109.3911 | 113.2566 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.9279 | -1.1436 | 19.1813 | 25.4676 | 20.3973 | 27.3914 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 1.0694 | -0.1512 | 44.1441 | 52.9613 | 42.9007 | 44.2080 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 1.0077 | -0.7933 | 43.8229 | 45.8379 | 42.9007 | 44.2080 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 1.8361 | 0.8444 | 34.4153 | 36.3875 | 33.9849 | 35.6913 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 1.5295 | 0.8382 | 34.1249 | 36.1119 | 33.9849 | 35.6913 |
| Production cold | linux-6.12 | all | 1 | kujo find | 1 | 32.8622 | 23.2216 | 875.1779 | 965.6292 | 876.0216 | 987.5876 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 20.6499 | 44.4658 | 1287.6353 | 1337.9427 | 1292.9663 | 1359.8137 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 1 | 0.6218 | -8.9324 | 232.2335 | 287.0280 | 249.5972 | 293.6104 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 1.9950 | 3.2320 | 122.5541 | 300.2721 | 267.1143 | 286.8631 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 1 | 0.4016 | 2.5941 | 269.2832 | 307.1910 | 267.1143 | 286.8631 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 2.2234 | 12.4509 | 751.6185 | 809.6561 | 754.3560 | 791.1232 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 12.1500 | 6.2052 | 752.6350 | 842.5793 | 754.3560 | 791.1232 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 2.7655 | 9.9931 | 717.1944 | 849.7642 | 745.3570 | 764.7137 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 36.1493 | 19.2917 | 755.5833 | 784.8737 | 723.1810 | 762.5785 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 32.8317 | 33.3917 | 719.8488 | 811.3572 | 723.1810 | 762.5785 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 23.0236 | 11.7999 | 861.5678 | 997.5706 | 841.3559 | 897.6306 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 13.1011 | 18.4538 | 752.0518 | 875.1133 | 725.6456 | 809.8119 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 0.0251 | 1.6542 | 100.8823 | 261.4753 | 223.8334 | 251.6526 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 9.6709 | 1.2569 | 237.4835 | 246.8260 | 222.3026 | 241.3752 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 14.6760 | 3.5892 | 126.9076 | 187.2516 | 153.3764 | 174.7240 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 1 | 7.0794 | -2.5284 | 123.2509 | 177.6550 | 153.3764 | 174.7240 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 1 | 8.3026 | 8.9390 | 586.8314 | 608.4408 | 582.8225 | 589.5604 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 6.1265 | 9.1086 | 598.6188 | 657.9985 | 590.5643 | 667.2847 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 19.6542 | 36.6591 | 587.9524 | 660.6559 | 594.1496 | 637.4248 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 1 | 8.2258 | -13.3223 | 582.8371 | 644.9820 | 576.5600 | 640.0662 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 1 | 13.1270 | -3.9775 | 579.7304 | 652.0378 | 576.5600 | 640.0662 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 8.3522 | 2.5769 | 84.3812 | 192.1042 | 149.4618 | 190.9327 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 34.0104 | 10.6608 | 165.0046 | 193.5123 | 149.4618 | 190.9327 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1 | 24.3041 | 0.0596 | 164.1757 | 194.0854 | 150.0402 | 191.2353 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 0.1081 | 3.8677 | 93.4103 | 190.9287 | 149.5812 | 192.3721 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 25.5185 | 2.3927 | 169.5765 | 192.9215 | 149.5812 | 192.3721 |
