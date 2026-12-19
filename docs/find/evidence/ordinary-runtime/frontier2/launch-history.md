Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50316867747 | 150 | 159 | 309 | 27 | 2 |
| 50375848097 | 124 | 133 | 257 | 79 | 6 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 3.3165 | 3.9384 | 11.3984 | 24.7858 | 10.7418 | 12.1270 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 2 | 22.7520 | -6.5475 | 13.5432 | 70.6737 | 12.3626 | 13.3378 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 28.9097 | 29.6049 | 8.9087 | 43.3722 | 8.4525 | 10.7736 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2 | 17.4848 | 27.8556 | 72.3194 | 119.0937 | 57.0505 | 78.7772 |
| Production cold | linux-6.12 | all | 1 | kujo find | 2 | 635.1823 | 611.8398 | 1627.9673 | 4160.3553 | 1181.0561 | 3864.0436 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 2 | 159.6797 | 116.4504 | 326.1251 | 1222.8650 | 200.7699 | 590.5656 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 2 | 1330.6431 | 1548.0690 | 1719.4859 | 4267.0405 | 1275.3678 | 3499.6450 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 2 | 376.6499 | -1002.9612 | 1539.4998 | 2353.3615 | 1236.1551 | 2241.5332 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | Kujo fd | 2 | 49.0237 | -510.7079 | 995.8306 | 1734.2409 | 1236.1551 | 2241.5332 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 2 | 112.9130 | 143.8019 | 1093.4317 | 1797.3541 | 964.3199 | 1724.8094 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 2 | 770.1917 | 624.6671 | 746.6169 | 2605.1681 | 964.3199 | 1724.8094 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 2 | 58.1679 | -95.4088 | 824.8674 | 2006.4181 | 765.7948 | 2047.2569 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 2 | 214.8125 | -1.4275 | 853.1705 | 2483.1294 | 765.7948 | 2047.2569 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | kujo find | 2 | 1050.4460 | 939.9203 | 1826.5270 | 4216.7164 | 844.8015 | 3257.7640 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0424 | -0.0280 | 1.6044 | 1.6754 | 1.5433 | 1.6321 |
| Synthetic warm | kujo-source | metadata | 8 | Kujo fd | 1 | 0.0752 | 0.0160 | 1.6014 | 1.6739 | 1.5433 | 1.6321 |
| Synthetic warm | generated-30000 | default | 8 | kujo find | 1 | 0.0032 | 0.0154 | 2.6320 | 2.9526 | 2.8638 | 3.0116 |
| Synthetic warm | generated-30000 | default | 8 | Kujo fd | 1 | 0.0043 | 0.0771 | 2.6644 | 3.2669 | 2.8638 | 3.0116 |
| Synthetic cold | kujo-source | default | 1 | Kujo fd | 1 | 7.7955 | 1.9513 | 10.8295 | 102.7625 | 13.8830 | 41.5886 |
| Synthetic cold | kujo-source | regex | 1 | kujo find | 1 | 2.4590 | -18.9115 | 8.1874 | 132.1174 | 10.0919 | 15.7219 |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 1 | 1.3726 | 0.7957 | 9.2219 | 22.7110 | 9.3874 | 10.9905 |
| Synthetic cold | kujo-source | all | 8 | kujo find | 1 | 0.3448 | 1.4697 | 8.1166 | 20.8696 | 8.2917 | 22.5191 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 1 | 34.1426 | -9.4341 | 12.5847 | 107.4103 | 12.3626 | 13.3378 |
| Synthetic cold | generated-30000 | default | 1 | Kujo fd | 1 | 0.8596 | -63.6229 | 58.1069 | 130.9225 | 57.0505 | 78.7772 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 1.9641 | -111.0167 | 105.0469 | 122.1413 | 111.1976 | 119.0608 |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 1 | 5.8928 | -64.7217 | 100.2129 | 224.4336 | 111.1976 | 119.0608 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1 | 79.0624 | 78.9038 | 124.8681 | 481.4240 | 104.2831 | 237.5921 |
| Synthetic cold | generated-30000 | extension | 1 | Kujo fd | 1 | 14.5056 | 11.8630 | 106.8660 | 136.6498 | 104.2831 | 237.5921 |
| Synthetic cold | generated-30000 | regex | 1 | kujo find | 1 | 105.2498 | 87.7847 | 177.2261 | 360.0501 | 136.1028 | 751.8724 |
| Synthetic cold | generated-30000 | regex | 1 | Kujo fd | 1 | 21.6447 | 38.7897 | 159.9521 | 955.3614 | 136.1028 | 751.8724 |
| Synthetic cold | generated-30000 | sorted | 1 | kujo find | 1 | 15.4895 | -25.9061 | 156.6190 | 672.6777 | 155.6295 | 163.1144 |
| Synthetic cold | generated-30000 | sorted | 1 | Kujo fd | 1 | 87.8520 | -33.5553 | 199.1077 | 268.3077 | 155.6295 | 163.1144 |
| Synthetic cold | generated-30000 | traversal-only | 1 | kujo find | 1 | 184.8154 | 218.1022 | 265.2449 | 636.0056 | 123.3085 | 268.3835 |
| Synthetic cold | generated-30000 | traversal-only | 1 | Kujo fd | 1 | 318.1979 | 340.8381 | 325.8309 | 542.2247 | 123.3085 | 268.3835 |
| Synthetic cold | generated-30000 | first | 1 | kujo find | 1 | 9.5604 | 9.7021 | 6.6361 | 38.0167 | 7.6752 | 8.6092 |
| Synthetic cold | generated-30000 | first | 1 | Kujo fd | 1 | 0.7349 | 3.6095 | 4.6142 | 11.3657 | 7.6752 | 8.6092 |
| Synthetic cold | generated-30000 | regex | 8 | kujo find | 1 | 7.0018 | -22.7382 | 27.2831 | 54.4918 | 30.3637 | 33.9705 |
| Synthetic cold | generated-30000 | regex | 8 | Kujo fd | 1 | 33.2838 | 1.5835 | 25.6275 | 96.4038 | 30.3637 | 33.9705 |
| Synthetic cold | generated-30000 | metadata | 8 | Kujo fd | 1 | 5.2765 | 50.9407 | 136.1090 | 388.5237 | 103.6972 | 344.4356 |
| Synthetic cold | generated-30000 | sorted | 8 | kujo find | 1 | 75.6550 | 41.9385 | 63.7180 | 131.4604 | 41.8403 | 56.1758 |
| Synthetic cold | generated-30000 | traversal-only | 8 | Kujo fd | 1 | 6.3455 | 10.6943 | 26.7328 | 120.9183 | 30.3611 | 283.4405 |
| Million entries warm | generated-1000000 | default | 1 | kujo find | 1 | 84.4681 | 95.2313 | 118.0126 | 258.3093 | 97.1779 | 127.7428 |
| Production warm | linux-6.12 | first | 1 | Kujo fd | 1 | 0.0857 | 0.3019 | 0.7688 | 1.7056 | 0.8839 | 1.2863 |
| Production warm | kubernetes-v1.32.0 | default | 1 | kujo find | 1 | 3.2901 | 0.2530 | 56.5353 | 57.1944 | 53.1050 | 53.9116 |
| Production warm | kubernetes-v1.32.0 | default | 1 | Kujo fd | 1 | 3.7176 | 0.1584 | 56.7306 | 63.0823 | 53.1050 | 53.9116 |
| Production cold | linux-6.12 | default | 1 | kujo find | 1 | 417.8714 | 867.8913 | 2281.9245 | 4500.3909 | 2083.4068 | 4486.9810 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 191.6496 | -105.4446 | 1370.9229 | 2047.2678 | 1145.0101 | 2859.0358 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1 | 235.5859 | 363.6040 | 1940.9275 | 2738.9902 | 1853.8662 | 3307.8172 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 1 | 141.9574 | 317.3987 | 1762.2795 | 3355.4670 | 1853.8662 | 3307.8172 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 1 | 740.9214 | 181.0138 | 2789.7265 | 5160.0754 | 1963.7731 | 3626.2725 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 695.1835 | 167.0897 | 2450.5017 | 4490.4803 | 1963.7731 | 3626.2725 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 800.3358 | 283.8366 | 1969.7943 | 3624.5238 | 1466.8814 | 2604.2852 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 1 | 1183.4003 | 410.0559 | 2345.1057 | 4009.2398 | 1466.8814 | 2604.2852 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1 | 92.6235 | -109.2124 | 230.6608 | 1046.6456 | 224.0889 | 1124.5692 |
| Production cold | linux-6.12 | default | 8 | Kujo fd | 1 | 1.9898 | 62.7139 | 153.1876 | 1135.3423 | 224.0889 | 1124.5692 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 1 | 11.6142 | -46.8101 | 201.7039 | 402.5814 | 174.7364 | 1138.5437 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1 | 18.2597 | 13.9219 | 223.9039 | 1057.0483 | 200.7699 | 590.5656 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1 | 269.3992 | 252.3046 | 185.0621 | 1266.8800 | 201.5233 | 497.0129 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | 223.9741 | 329.8065 | 405.9865 | 699.0889 | 201.5233 | 497.0129 |
| Production cold | linux-6.12 | metadata | 8 | kujo find | 1 | 15.2671 | 87.0528 | 309.6583 | 691.9270 | 370.1202 | 897.1105 |
| Production cold | linux-6.12 | metadata | 8 | Kujo fd | 1 | 2.0635 | -126.1934 | 285.6867 | 815.7982 | 370.1202 | 897.1105 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 1 | 173.3755 | 99.8877 | 202.6805 | 785.1492 | 281.9055 | 589.5603 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 1 | 109.4178 | -63.7520 | 169.1900 | 918.4476 | 281.9055 | 589.5603 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 14.3426 | 199.0543 | 217.5665 | 996.2580 | 193.4847 | 716.0693 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 327.3346 | -632.0304 | 1350.0850 | 2691.8978 | 1275.5848 | 4248.8631 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 1 | 194.6789 | -401.7275 | 921.4614 | 2744.7719 | 961.0835 | 4063.1964 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 1 | 672.1819 | 860.2063 | 1511.8482 | 3261.2864 | 1312.3883 | 3326.9358 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 141.8734 | 120.3127 | 238.5111 | 1027.5495 | 170.9057 | 544.4170 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 194.3894 | 152.4858 | 219.8666 | 972.1245 | 170.9057 | 544.4170 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 1 | 79.3817 | -26.8254 | 159.2767 | 942.4861 | 148.0339 | 648.4307 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 126.2396 | -26.2783 | 118.5986 | 707.8827 | 148.0339 | 648.4307 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 15.0089 | -67.9697 | 154.5835 | 475.9242 | 168.7194 | 441.8075 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 1 | 25.4812 | -13.5168 | 165.1522 | 286.0104 | 168.7194 | 441.8075 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 155.3192 | -428.2287 | 781.9862 | 3183.8396 | 844.8015 | 3257.7640 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 1 | 123.1788 | 498.9528 | 896.6920 | 2394.3465 | 881.1606 | 2565.7424 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 1 | 5.0676 | 23.1586 | 102.6880 | 181.5291 | 118.4146 | 295.7230 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 12.6483 | 12.2958 | 107.6476 | 239.5586 | 118.6331 | 242.6544 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | Kujo fd | 1 | 238.3214 | 309.2705 | 90.9057 | 930.3330 | 166.1266 | 289.0100 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 2.9794 | 33.7297 | 113.6473 | 1044.1241 | 125.0456 | 474.6324 |
