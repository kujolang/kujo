Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50180652491 | 149 | 151 | 300 | 36 | 2 |
| 50195427291 | 143 | 152 | 295 | 41 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.3945 | -3.8185 | 14.0149 | 14.4411 | 13.5740 | 14.0877 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 2 | 1.9112 | 1.4378 | 29.2476 | 34.4701 | 27.4552 | 33.9536 |
| Synthetic cold | generated-30000 | extension | 8 | Kujo fd | 2 | 0.6251 | 1.5995 | 28.9432 | 31.7036 | 30.2869 | 33.0778 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 2 | 0.2017 | 1.1906 | 32.5459 | 40.3945 | 30.7202 | 33.5690 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 2 | 2.1227 | 5.8263 | 306.7469 | 323.3431 | 311.0427 | 327.3741 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 2 | 39.2692 | 40.7825 | 960.0567 | 982.6892 | 914.9266 | 1015.7277 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 2 | 0.0685 | 5.6083 | 880.9695 | 915.7789 | 882.1299 | 1023.8394 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 0.4811 | -8.3133 | 261.2205 | 290.7901 | 268.4496 | 299.7385 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 2 | 13.8211 | 13.9742 | 254.3608 | 288.1993 | 246.4969 | 283.5615 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 2 | 8.1884 | 16.1007 | 255.1358 | 323.3296 | 246.4969 | 283.5615 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 2 | 5.0976 | 4.2920 | 259.6908 | 276.3898 | 260.9391 | 282.0795 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 2 | 0.2474 | -2.7840 | 240.8116 | 280.6599 | 260.9391 | 282.0795 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 2 | 4.5826 | 4.1404 | 266.9874 | 293.2378 | 263.8504 | 288.4005 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 2 | 7.9237 | -4.3646 | 275.4459 | 302.2460 | 268.1467 | 279.1715 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | Kujo fd | 2 | 14.6272 | -4.8602 | 277.8316 | 302.3099 | 268.1467 | 279.1715 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 2 | 1.5932 | 9.0065 | 255.5542 | 285.2424 | 257.4464 | 280.7951 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 0.5797 | 1.4826 | 11.7656 | 18.7472 | 12.4641 | 13.1077 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 1 | 0.5800 | 1.5225 | 11.5360 | 13.5229 | 11.0697 | 12.1637 |
| Synthetic cold | kujo-source | extension | 8 | Kujo fd | 1 | 0.7787 | 2.1970 | 10.4606 | 16.4258 | 11.0697 | 12.1637 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 1 | 0.5863 | 1.0102 | 18.6204 | 20.8374 | 18.1095 | 18.8034 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 1.0084 | 0.8728 | 18.5818 | 25.0000 | 18.1095 | 18.8034 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 1 | 0.0298 | 0.0635 | 11.3128 | 12.2854 | 11.0300 | 12.5879 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 15.2159 | 19.2887 | 126.4099 | 145.4117 | 129.7139 | 130.4241 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 1 | 5.3985 | 18.2306 | 137.1127 | 157.7110 | 133.4251 | 137.9080 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 1 | 0.0630 | -0.1197 | 31.2935 | 39.7777 | 31.6961 | 32.3548 |
| Synthetic cold | generated-30000 | all | 8 | Kujo fd | 1 | 0.4221 | -1.6592 | 30.1032 | 32.6059 | 31.6961 | 32.3548 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 1 | 4.4479 | 3.9772 | 31.8643 | 39.9910 | 30.2869 | 33.0778 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 0.3749 | 0.0497 | 45.6538 | 46.0507 | 45.4260 | 45.8794 |
| Production warm | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 0.4168 | -0.0051 | 45.4424 | 47.0441 | 45.4260 | 45.8794 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 32.1122 | 22.0097 | 1062.3471 | 1105.9203 | 1049.8850 | 1147.3583 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 5.1017 | 33.0574 | 1042.8554 | 1100.6543 | 1041.1971 | 1126.9987 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1 | 2.8499 | 12.6912 | 308.1873 | 321.7837 | 307.3236 | 323.0416 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 1 | 6.8058 | -0.9102 | 332.1713 | 355.2545 | 320.1653 | 358.8432 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 17.0753 | -37.6737 | 931.6785 | 1040.2155 | 914.9266 | 1015.7277 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 21.2252 | 12.8702 | 887.4269 | 924.0584 | 882.1299 | 1023.8394 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 3.4342 | 11.4602 | 880.0668 | 1054.3103 | 900.7264 | 952.7741 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 3.1898 | 24.8875 | 686.2191 | 752.3311 | 702.9516 | 761.4282 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 50.1537 | 44.1631 | 682.3938 | 766.3132 | 675.3001 | 741.6902 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 0.1506 | -1.0002 | 190.2156 | 225.0016 | 208.9773 | 228.2791 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 2.5728 | 4.6333 | 194.7255 | 225.9354 | 206.8301 | 224.8812 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 1.6466 | -0.0660 | 218.7701 | 229.8487 | 206.8301 | 224.8812 |
