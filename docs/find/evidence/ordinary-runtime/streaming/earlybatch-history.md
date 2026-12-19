Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50228355080 | 160 | 159 | 319 | 17 | 2 |
| 50286905222 | 142 | 151 | 293 | 43 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.5311 | 0.9601 | 14.8786 | 17.2964 | 14.1638 | 14.9598 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 2 | 5.5483 | -1.7464 | 282.6106 | 319.2691 | 311.0058 | 321.2284 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | Kujo fd | 2 | 38.0449 | 42.0730 | 867.6588 | 962.7759 | 873.2707 | 979.6581 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 13.1469 | 35.6228 | 715.5226 | 781.8395 | 731.0986 | 773.7068 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 23.6414 | 22.6869 | 262.2372 | 281.3269 | 238.0026 | 278.0994 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 9.6087 | 7.8805 | 255.3677 | 281.1988 | 238.0026 | 278.0994 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 2 | 12.3421 | 12.4356 | 547.1809 | 584.0560 | 549.2220 | 645.8424 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0131 | -0.0903 | 1.9842 | 2.1083 | 1.9489 | 2.1019 |
| Synthetic warm | generated-30000 | default | 8 | kujo find | 1 | 0.0062 | 0.1180 | 3.4014 | 3.6867 | 3.5595 | 4.2675 |
| Synthetic warm | generated-30000 | default | 8 | Kujo fd | 1 | 0.0054 | 0.0656 | 3.6223 | 3.7998 | 3.5595 | 4.2675 |
| Synthetic cold | kujo-source | default | 1 | kujo find | 1 | 0.3358 | 0.4409 | 11.6279 | 11.6612 | 11.2764 | 12.0660 |
| Synthetic cold | kujo-source | metadata | 1 | kujo find | 1 | 0.5162 | 0.9500 | 9.4684 | 10.6924 | 9.8056 | 10.2893 |
| Synthetic cold | kujo-source | first | 1 | kujo find | 1 | 0.4878 | 0.9716 | 6.6511 | 7.2764 | 6.6326 | 7.1386 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 1 | 0.3097 | 0.0007 | 10.5437 | 11.4088 | 10.5617 | 12.2790 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 1 | 0.1485 | 0.4629 | 8.6461 | 9.1077 | 8.3097 | 8.9082 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1 | 1.6036 | 1.4335 | 94.7248 | 111.4779 | 96.9172 | 102.1159 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 7.5929 | 10.2119 | 119.6927 | 164.1205 | 116.9645 | 121.7720 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 4.4253 | 11.6365 | 111.4031 | 124.7930 | 116.9645 | 121.7720 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 1 | 0.8212 | 0.8245 | 25.2831 | 26.8099 | 24.2547 | 26.4548 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 1 | 1.0213 | 0.6271 | 24.2830 | 27.8226 | 23.2043 | 24.9355 |
| Production cold | linux-6.12 | all | 1 | kujo find | 1 | 11.1988 | 39.2505 | 806.6057 | 1105.9101 | 821.9372 | 857.5524 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1 | 6.4336 | 31.0522 | 818.4166 | 878.8723 | 791.7636 | 870.7829 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 1 | 0.0741 | 25.1713 | 821.7342 | 868.7574 | 791.7636 | 870.7829 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 23.1615 | 14.6646 | 788.2665 | 876.1872 | 805.6274 | 843.6973 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 1 | 0.0300 | -3.5827 | 326.8387 | 337.1258 | 322.1243 | 338.4137 |
| Production cold | linux-6.12 | traversal-only | 8 | Kujo fd | 1 | 9.2400 | 2.3356 | 292.4633 | 322.9141 | 311.0058 | 321.2284 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 25.8196 | 11.7160 | 736.2083 | 782.6967 | 726.3421 | 735.4588 |
| Production cold | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 23.0629 | 24.4101 | 738.6674 | 822.3963 | 726.3421 | 735.4588 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 2.1924 | -19.7544 | 673.6997 | 735.3192 | 670.0506 | 744.3114 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 15.4385 | -14.9909 | 672.9266 | 725.3017 | 670.0506 | 744.3114 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 26.4995 | 9.4376 | 700.7115 | 736.1891 | 674.8645 | 805.0318 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 12.8962 | -18.7078 | 698.0387 | 756.6854 | 674.8645 | 805.0318 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 1 | 2.0549 | 31.3183 | 752.6684 | 783.0896 | 734.8433 | 800.1105 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 5.1035 | 7.9136 | 252.8297 | 268.8602 | 252.8928 | 261.1256 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 1 | 0.9555 | 2.6921 | 248.6600 | 267.6681 | 250.7266 | 270.0948 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 0.4020 | -1.0419 | 247.1256 | 266.7746 | 250.7266 | 270.0948 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 7.0120 | 0.3283 | 244.3190 | 260.6975 | 250.2694 | 265.8364 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | Kujo fd | 1 | 5.9545 | -1.6407 | 249.7866 | 257.4469 | 250.2694 | 265.8364 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 7.7055 | 9.2417 | 265.1653 | 285.1532 | 260.8030 | 277.6633 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | kujo find | 1 | 6.2997 | 3.3619 | 258.4475 | 271.6765 | 249.8198 | 267.7634 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 1 | 2.2586 | -1.3770 | 250.8938 | 264.0697 | 249.8198 | 267.7634 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 1 | 20.0596 | 22.4014 | 580.9862 | 600.6293 | 541.5204 | 598.5586 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 4.3086 | -4.5487 | 559.1721 | 584.7579 | 541.5204 | 598.5586 |
