Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50113184046 | 144 | 153 | 297 | 39 | 2 |
| 50132716608 | 141 | 154 | 295 | 41 | 3 |
| 50134139033 | 147 | 153 | 300 | 36 | 1 |
| 50151667243 | 140 | 150 | 290 | 46 | 2 |
| 50168001109 | 142 | 157 | 299 | 37 | 7 |
| 50169323403 | 142 | 155 | 297 | 39 | 2 |
| 50180652491 | 149 | 151 | 300 | 36 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 7 | 0.0843 | 0.0203 | 21.9649 | 22.5499 | 21.2519 | 21.9647 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 7 | 2.5455 | 3.4032 | 685.7288 | 733.9582 | 692.3111 | 748.7286 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 6 | 1.2410 | 0.2768 | 26.8092 | 27.7242 | 25.6202 | 25.8750 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 6 | 7.3967 | -12.0322 | 822.3905 | 888.5994 | 799.0000 | 891.0238 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5 | 2.6953 | -20.6989 | 663.4277 | 695.3881 | 659.1302 | 701.0130 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 5 | 16.6519 | 27.5683 | 646.2308 | 690.5225 | 659.1302 | 701.0130 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 5 | 9.1533 | 7.0865 | 651.3986 | 681.8513 | 643.5862 | 684.7337 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 5 | 26.0901 | 28.3418 | 249.5605 | 282.0933 | 248.2755 | 290.4393 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 5 | 17.5296 | -7.6173 | 256.2757 | 283.1120 | 248.2755 | 290.4393 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 5 | 0.2146 | -4.8148 | 247.6432 | 289.6287 | 256.2469 | 286.3428 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 4 | 0.0722 | 0.1541 | 11.9836 | 12.4530 | 12.1189 | 12.7797 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 4 | 3.7207 | 1.3974 | 228.5728 | 260.6292 | 230.9950 | 258.9689 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 4 | 1.5460 | 3.9206 | 247.7333 | 267.1111 | 235.7870 | 258.9622 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 3 | 4.6366 | 9.8447 | 94.9109 | 111.3684 | 100.1861 | 101.2572 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 3 | 9.3343 | 5.0547 | 297.4708 | 318.6683 | 294.4377 | 302.6553 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 3 | 20.2422 | 12.5673 | 300.6291 | 322.6092 | 294.4377 | 302.6553 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 3 | 21.3197 | 25.9319 | 669.8012 | 701.2447 | 669.6094 | 723.0779 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 3 | 0.0030 | 1.7785 | 247.9236 | 274.0079 | 239.9451 | 277.5878 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 3 | 6.8784 | 7.2623 | 267.8141 | 289.3602 | 261.5926 | 283.5798 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 3 | 15.2157 | 14.5952 | 273.9439 | 285.2301 | 261.5926 | 283.5798 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 3 | 0.9364 | -0.7693 | 248.6384 | 257.0424 | 235.7870 | 258.9622 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 2 | 0.1631 | 1.3217 | 12.1665 | 14.4361 | 13.0461 | 14.1616 |
| Synthetic cold | generated-30000 | extension | 8 | Kujo fd | 2 | 0.6148 | 0.8678 | 24.7766 | 30.0688 | 26.1112 | 26.9680 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2 | 2.6630 | -0.2433 | 778.4221 | 800.9657 | 779.5900 | 809.0403 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 2 | 7.0267 | 9.8201 | 298.4465 | 323.5803 | 298.9332 | 310.0134 |
| Production cold | linux-6.12 | all | 8 | kujo find | 2 | 2.1781 | 2.3283 | 296.5661 | 324.7002 | 299.6945 | 313.0839 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 19.0633 | 31.8205 | 696.3378 | 736.5370 | 679.8689 | 714.9433 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 2 | 2.2616 | -4.1946 | 247.4279 | 274.4918 | 230.9950 | 258.9689 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 2 | 7.4824 | 2.5053 | 253.2228 | 277.4102 | 239.9451 | 277.5878 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 2 | 3.9008 | -0.5426 | 260.3261 | 288.1459 | 256.2469 | 286.3428 |
| Synthetic cold | kujo-source | all | 1 | kujo find | 1 | 0.0464 | 0.3454 | 9.3017 | 11.5455 | 10.4505 | 13.5318 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 9.5401 | 17.1137 | 734.3680 | 816.0838 | 779.5900 | 809.0403 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 3.1987 | -11.5681 | 771.4061 | 1040.0759 | 761.5431 | 805.3831 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1 | 12.5245 | 23.6469 | 785.9136 | 842.2308 | 764.2665 | 880.5007 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 1 | 19.9680 | 18.1175 | 801.5009 | 820.0040 | 764.2665 | 880.5007 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 1 | 0.4270 | -0.1868 | 280.7513 | 322.1278 | 301.9844 | 325.7142 |
