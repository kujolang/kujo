Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50228355080 | 160 | 159 | 319 | 17 | 2 |
| 50316867747 | 150 | 159 | 309 | 27 | 2 |
| 50375656765 | 152 | 151 | 303 | 33 | 2 |
| 50375848097 | 124 | 133 | 257 | 79 | 6 |
| 50376127566 | 147 | 157 | 304 | 32 | 0 |
| 50389169805 | 142 | 140 | 282 | 54 | 2 |
| 50391958589 | 132 | 140 | 272 | 64 | 5 |
| 50405643221 | 142 | 142 | 284 | 52 | 3 |
| 50415631181 | 151 | 161 | 312 | 24 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Production cold | linux-6.12 | default | 1 | kujo find | 7 | 28.5309 | 23.6146 | 1063.3816 | 1327.2371 | 1049.8462 | 1101.3066 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 6 | 3.6281 | 26.8178 | 916.7231 | 968.1895 | 910.2125 | 995.1149 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 5 | 2.0401 | 1.1072 | 116.8133 | 123.4810 | 119.8095 | 126.9009 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 5 | 30.8179 | 3.6762 | 1064.7306 | 1140.5108 | 1049.8462 | 1101.3066 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 5 | 0.3009 | -1.0240 | 1035.3929 | 1133.0082 | 1071.4539 | 1116.9515 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 5 | 18.8092 | 52.8561 | 1082.9733 | 1236.2653 | 1082.1553 | 1137.9305 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 5 | 3.1630 | 7.7170 | 893.9514 | 952.1231 | 833.3851 | 956.9501 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 4 | 0.3810 | 0.2605 | 11.4676 | 11.6639 | 11.0163 | 11.5879 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 4 | 0.5044 | -0.5993 | 15.8646 | 16.7317 | 16.1211 | 16.3877 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 4 | 3.6907 | 2.4221 | 122.6177 | 126.3366 | 119.8095 | 126.9009 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 4 | 1.8493 | -2.3830 | 1050.8800 | 1110.8940 | 1001.9471 | 1108.2082 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 4 | 2.8103 | 2.2274 | 151.1575 | 279.7187 | 183.3769 | 295.7395 |
| Production cold | linux-6.12 | all | 1 | kujo find | 3 | 8.6242 | 23.2981 | 1082.0633 | 1135.8345 | 1061.5305 | 1111.3525 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 3 | 5.4547 | -11.6587 | 150.5992 | 198.2206 | 185.0296 | 241.9214 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 3 | 2.4561 | -7.9866 | 906.9757 | 995.2305 | 939.3603 | 1145.2401 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 3 | 0.5695 | 0.2376 | 104.6081 | 156.3588 | 114.8809 | 155.4319 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 3 | 20.4163 | 7.8137 | 102.6464 | 154.3965 | 114.8809 | 155.4319 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 3 | 6.5179 | -4.0924 | 103.3534 | 151.9297 | 112.1806 | 153.0099 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 3 | 0.2879 | -2.7264 | 104.8651 | 149.3413 | 112.2420 | 153.1052 |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 2 | 0.0204 | -0.0218 | 2.2916 | 2.3245 | 2.2347 | 2.4254 |
| Production warm | linux-6.12 | startup | 1 | Kujo fd | 2 | 0.2027 | -0.9770 | 1.0660 | 5.2819 | 1.0056 | 6.8524 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 2 | 2.7615 | 3.2022 | 143.9309 | 296.2394 | 267.9811 | 285.1603 |
| Synthetic warm | kujo-source | default | 1 | kujo find | 1 | 0.0486 | 0.0472 | 1.2128 | 1.2811 | 1.2129 | 1.3421 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 1 | 4.3706 | 3.0814 | 0.9063 | 5.9133 | 1.0056 | 6.8524 |
