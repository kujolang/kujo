Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50487073157 | 141 | 149 | 290 | 46 | 2 |
| 50487222068 | 140 | 143 | 283 | 53 | 3 |
| 50495476696 | 151 | 156 | 307 | 29 | 0 |
| 50495541109 | 155 | 155 | 310 | 26 | 0 |
| 50502116070 | 162 | 154 | 316 | 20 | 0 |
| 50502254872 | 151 | 156 | 307 | 29 | 0 |
| 50510473723 | 149 | 155 | 304 | 32 | 1 |
| 50519254092 | 139 | 143 | 282 | 54 | 0 |
| 50526963696 | 155 | 163 | 318 | 18 | 0 |
| 50527091552 | 150 | 157 | 307 | 29 | 1 |
| 50535763654 | 145 | 153 | 298 | 38 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 7 | 0.6562 | 0.1064 | 17.6958 | 18.7475 | 17.6860 | 17.9231 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 7 | 3.4388 | -1.7894 | 867.0489 | 932.8457 | 848.9380 | 918.6762 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 6 | 2.2271 | 1.9208 | 12.8066 | 26.2517 | 12.7947 | 14.0239 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 6 | 6.7449 | -0.5535 | 144.5867 | 150.4264 | 135.6641 | 142.3931 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 6 | 23.6895 | 22.0833 | 899.2868 | 937.0930 | 870.7512 | 928.0456 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 6 | 3.3488 | 9.9464 | 253.4028 | 298.7420 | 268.3659 | 289.4501 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 6 | 4.8972 | -0.5359 | 672.9811 | 694.7103 | 666.3981 | 713.9003 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 5 | 4.8848 | 3.8568 | 125.0446 | 132.1592 | 120.7029 | 128.3604 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 5 | 0.7910 | 0.7400 | 24.5961 | 30.6703 | 26.6685 | 28.2997 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 5 | 4.3827 | -0.5821 | 306.8857 | 330.4027 | 303.5055 | 317.1979 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 5 | 3.9290 | -4.9205 | 1033.3282 | 1056.3630 | 1018.2476 | 1065.4447 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 5 | 1.8720 | -17.1117 | 880.9580 | 940.2034 | 870.7512 | 928.0456 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 5 | 3.7256 | 5.1144 | 676.7695 | 729.4108 | 660.6068 | 722.1476 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 4 | 0.9542 | 1.5047 | 56.6643 | 59.1755 | 56.1484 | 58.4886 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 4 | 0.3795 | 0.9216 | 29.8581 | 30.1259 | 29.2980 | 34.5693 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 4 | 13.2518 | 15.8477 | 1038.0399 | 1101.5387 | 1047.3824 | 1219.1239 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 4 | 5.2597 | 0.6582 | 303.1648 | 322.4041 | 303.5055 | 317.1979 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 4 | 10.9950 | 4.3575 | 304.2324 | 320.4724 | 303.2831 | 322.0671 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 4 | 14.8112 | -3.5713 | 870.4971 | 901.1074 | 848.9380 | 918.6762 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 4 | 32.2987 | 15.2043 | 864.2873 | 923.5426 | 863.3057 | 890.1303 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 4 | 14.1070 | 12.9983 | 283.4875 | 287.3637 | 267.8804 | 298.5756 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 4 | 2.0775 | 3.5919 | 198.6379 | 225.1035 | 218.4207 | 232.6572 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 4 | 2.1985 | 14.1123 | 208.9853 | 225.8894 | 191.3214 | 222.2982 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 4 | 0.6708 | -3.3870 | 184.6368 | 223.1809 | 209.8877 | 225.2875 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 3 | 4.4322 | 6.5331 | 122.7044 | 134.6471 | 122.3574 | 127.7759 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 3 | 1.7506 | -0.4614 | 44.1109 | 48.2869 | 44.4991 | 64.6522 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 3 | 16.0758 | 12.6013 | 310.0296 | 335.0961 | 306.6179 | 309.9658 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 3 | 2.5483 | -0.7120 | 304.9800 | 320.9089 | 306.6179 | 309.9658 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 3 | 15.9579 | 2.9937 | 328.6450 | 355.1197 | 332.0378 | 356.9968 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 3 | 4.0296 | -3.2497 | 328.8574 | 345.8855 | 332.0378 | 356.9968 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 3 | 11.9237 | 15.0046 | 898.4579 | 927.5947 | 881.4895 | 907.5787 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 3 | 19.8333 | 15.7065 | 695.3211 | 720.6618 | 660.6068 | 722.1476 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 3 | 3.5693 | 5.9166 | 209.5913 | 225.8936 | 209.8877 | 225.2875 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 2 | 0.5901 | 1.1299 | 10.9640 | 12.6857 | 10.5602 | 11.0125 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 2 | 7.7780 | -5.4367 | 274.7823 | 288.5594 | 267.8804 | 298.5756 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 1 | 4.8902 | 0.3761 | 304.6144 | 321.7200 | 303.2831 | 322.0671 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 6.3324 | 11.7614 | 892.1021 | 921.2687 | 881.4895 | 907.5787 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 1 | 0.9226 | 2.8604 | 241.1419 | 268.9756 | 259.1604 | 283.5449 |
