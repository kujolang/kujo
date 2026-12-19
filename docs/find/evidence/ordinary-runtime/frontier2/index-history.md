Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50316867747 | 150 | 159 | 309 | 27 | 2 |
| 50389169805 | 142 | 140 | 282 | 54 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 1 | kujo find | 2 | 5.4447 | 6.8971 | 12.2464 | 63.3794 | 13.1811 | 49.6071 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.0249 | -0.3263 | 10.5869 | 44.6520 | 11.3451 | 13.6233 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 2 | 6.9855 | 7.3976 | 27.1023 | 45.8193 | 27.4843 | 31.9567 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2 | 317.0744 | 123.4260 | 1235.3708 | 3447.3645 | 961.1353 | 2110.9787 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 2 | 180.4681 | 175.4650 | 1250.8148 | 2035.2896 | 1253.1782 | 2438.5472 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 338.4693 | 127.4177 | 1865.5236 | 2409.5684 | 1200.4412 | 5054.4279 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 2 | 106.3446 | 371.0595 | 869.1880 | 3448.1401 | 1009.8836 | 1540.0025 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 2 | 575.0165 | 668.7592 | 649.0031 | 2708.2171 | 772.8834 | 1785.6242 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | Kujo fd | 2 | 178.7018 | -88.3854 | 746.1454 | 1158.7931 | 701.5408 | 1220.8409 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0859 | 0.0655 | 1.7430 | 2.0882 | 1.5889 | 1.9267 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0200 | 0.0722 | 1.5880 | 1.8087 | 1.5889 | 1.9267 |
| Synthetic cold | kujo-source | default | 1 | Kujo fd | 1 | 0.4384 | -6.6383 | 10.6857 | 14.8796 | 13.1811 | 49.6071 |
| Synthetic cold | kujo-source | extension | 1 | Kujo fd | 1 | 0.3196 | 2.5882 | 7.9981 | 17.5245 | 9.5385 | 14.1172 |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 1 | 6.2332 | 5.5524 | 14.1236 | 277.4294 | 14.7849 | 20.1912 |
| Synthetic cold | kujo-source | default | 8 | Kujo fd | 1 | 3.7967 | 0.1451 | 11.1319 | 24.7320 | 11.3451 | 13.6233 |
| Synthetic cold | kujo-source | metadata | 8 | kujo find | 1 | 0.2147 | -74.7664 | 9.3512 | 10.9159 | 9.0971 | 9.7254 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 1 | 58.9737 | 31.3037 | 177.9937 | 238.6675 | 121.8133 | 194.7209 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 1 | 24.0856 | 88.3712 | 164.4656 | 310.7982 | 111.5326 | 273.2494 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 149.8237 | 166.7729 | 113.6114 | 517.8654 | 132.9534 | 879.8247 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 99.0541 | 110.3311 | 144.1537 | 600.5471 | 132.9534 | 879.8247 |
| Synthetic cold | generated-30000 | all | 8 | kujo find | 1 | 0.9488 | 2.0961 | 26.4055 | 223.0143 | 30.0414 | 226.0585 |
| Synthetic cold | generated-30000 | all | 8 | Kujo fd | 1 | 4.8978 | 5.7563 | 30.0083 | 227.4335 | 30.0414 | 226.0585 |
| Synthetic cold | generated-30000 | metadata | 8 | kujo find | 1 | 1.5550 | 25.8239 | 84.5570 | 270.7406 | 83.7584 | 388.8359 |
| Synthetic cold | generated-30000 | metadata | 8 | Kujo fd | 1 | 28.3384 | 45.2586 | 75.0555 | 161.7532 | 83.7584 | 388.8359 |
| Synthetic cold | generated-30000 | traversal-only | 8 | Kujo fd | 1 | 55.4395 | 66.7219 | 26.1538 | 190.8242 | 30.5583 | 69.0881 |
| Production warm | linux-6.12 | default | 1 | kujo find | 1 | 11.9459 | 16.3152 | 66.0338 | 105.7543 | 71.2696 | 73.9674 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 3.2123 | -0.1068 | 56.5248 | 57.1764 | 53.1969 | 53.6262 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 3.6777 | 0.0888 | 56.6018 | 57.8689 | 53.1969 | 53.6262 |
| Production warm | kubernetes-v1.32.0 | default | 8 | kujo find | 1 | 0.0117 | 0.7663 | 20.8406 | 21.6774 | 21.0619 | 21.8708 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 1495.5705 | 1095.4590 | 1197.0329 | 3411.9074 | 961.1353 | 2110.9787 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 1588.6182 | 1590.8410 | 1058.0684 | 3205.3978 | 907.7397 | 1339.7734 |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 1 | 130.6786 | 160.9796 | 998.2713 | 1974.4146 | 907.7397 | 1339.7734 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1 | 124.6223 | 79.9418 | 1100.5588 | 1883.1542 | 1203.4680 | 1620.3047 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 867.2922 | 312.5882 | 1573.2005 | 3373.9894 | 1465.9264 | 4443.7396 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 278.6516 | 361.4659 | 1685.4142 | 2949.0429 | 1465.9264 | 4443.7396 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 1 | 104.8921 | 216.6503 | 1823.5137 | 2616.0600 | 1200.4412 | 5054.4279 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 775.4944 | 30.2441 | 1327.5258 | 3186.6547 | 1022.6503 | 1858.1949 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 154.1790 | -145.2812 | 1019.4254 | 1913.0808 | 1022.6503 | 1858.1949 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1 | 21.5198 | -25.6016 | 194.2350 | 415.8126 | 134.8000 | 284.0462 |
| Production cold | linux-6.12 | metadata | 8 | Kujo fd | 1 | 8.0610 | 44.6225 | 256.1042 | 421.4588 | 265.9299 | 386.8482 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 179.4880 | 321.3850 | 215.6000 | 795.4247 | 187.5432 | 507.1179 |
| Production cold | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 32.7807 | 92.6044 | 1087.3860 | 1820.6194 | 1050.9914 | 1791.2240 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 1143.1570 | 1212.1929 | 954.0179 | 2862.6120 | 814.1574 | 2416.7232 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | Kujo fd | 1 | 438.6551 | -333.7309 | 927.6794 | 2303.1201 | 814.1574 | 2416.7232 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | Kujo fd | 1 | 143.6981 | 50.2363 | 1107.9047 | 1539.1456 | 1137.4852 | 1338.0426 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 1 | 199.1719 | -123.1120 | 799.3788 | 1739.6506 | 870.7350 | 1762.9419 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 1 | 107.0359 | -146.0729 | 844.7761 | 3805.6702 | 870.7350 | 1762.9419 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 1 | 68.6832 | 70.2077 | 225.4842 | 453.6760 | 133.4880 | 768.1118 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 110.2341 | 132.8497 | 639.2174 | 1666.8012 | 772.8834 | 1785.6242 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 1 | 195.3417 | 126.3624 | 786.4095 | 1333.2691 | 701.5408 | 1220.8409 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 1 | 0.7261 | 18.3250 | 95.2732 | 166.0310 | 102.8715 | 305.4520 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 1 | 2.8095 | 24.5384 | 93.8124 | 249.1303 | 102.8715 | 305.4520 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 59.2049 | 19.0864 | 108.2055 | 765.1435 | 102.0091 | 187.3628 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 2.4154 | -21.2863 | 92.1339 | 140.4745 | 102.0091 | 187.3628 |
