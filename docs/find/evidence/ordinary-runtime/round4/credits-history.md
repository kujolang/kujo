Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50462045349 | 155 | 157 | 312 | 24 | 0 |
| 50487073157 | 141 | 149 | 290 | 46 | 2 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | sorted | 1 | kujo find | 2 | 0.6763 | 0.7743 | 17.3709 | 19.6860 | 17.3075 | 20.5120 |
| Synthetic cold | kujo-source | default | 8 | kujo find | 2 | 0.0854 | 0.5395 | 12.7205 | 13.1584 | 12.6094 | 13.3132 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 2 | 0.9868 | 1.0263 | 18.5496 | 19.7763 | 17.7419 | 19.1288 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 2 | 0.6831 | 1.0184 | 28.9704 | 32.0771 | 29.2259 | 30.0130 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 2 | 4.9675 | -6.1555 | 1022.7139 | 1085.8535 | 1030.2194 | 1081.5330 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 2 | 1.6650 | 19.2845 | 893.7338 | 957.4818 | 897.4572 | 939.9496 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 2 | 4.9269 | 1.6902 | 905.5143 | 956.5672 | 911.4857 | 948.9557 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 2 | 7.8892 | 1.1323 | 915.3052 | 957.0983 | 911.4857 | 948.9557 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 1.5768 | 16.5560 | 264.8460 | 289.4805 | 262.4528 | 286.2689 |
| Wide frontier cold | generated-wide-16384 | default | 1 | Kujo fd | 2 | 13.5311 | 12.2431 | 641.6636 | 681.0119 | 652.0479 | 688.4278 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.1205 | -0.0266 | 1.9733 | 2.0427 | 1.8676 | 1.9343 |
| Synthetic cold | kujo-source | extension | 1 | kujo find | 1 | 0.0340 | 0.9474 | 10.7515 | 11.3086 | 11.0578 | 11.1598 |
| Synthetic cold | kujo-source | all | 8 | kujo find | 1 | 0.0951 | 0.4732 | 10.0161 | 12.0583 | 9.9112 | 12.6091 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 1 | 0.1866 | 0.4386 | 10.0824 | 10.3449 | 10.0392 | 10.2865 |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 1 | 4.7798 | 0.6803 | 117.6715 | 125.2396 | 118.0287 | 123.5194 |
| Synthetic cold | generated-30000 | extension | 1 | kujo find | 1 | 1.0007 | -1.1292 | 117.4010 | 129.0139 | 118.1888 | 124.0322 |
| Synthetic cold | generated-30000 | default | 8 | kujo find | 1 | 0.5275 | -0.3773 | 24.2838 | 25.7288 | 23.4627 | 26.0182 |
| Synthetic cold | generated-30000 | default | 8 | Kujo fd | 1 | 0.1582 | 1.3961 | 23.6855 | 25.1158 | 23.4627 | 26.0182 |
| Synthetic cold | generated-30000 | sorted | 8 | kujo find | 1 | 2.6598 | 2.5349 | 44.8822 | 46.9260 | 42.9105 | 44.7002 |
| Synthetic cold | generated-30000 | sorted | 8 | Kujo fd | 1 | 1.1119 | 1.9034 | 41.7221 | 44.3317 | 42.9105 | 44.7002 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 1 | 8.7849 | 6.5640 | 1060.0579 | 1116.2529 | 1049.6953 | 1111.6213 |
| Production cold | linux-6.12 | metadata | 1 | Kujo fd | 1 | 5.2626 | 34.5548 | 1582.8817 | 1630.6495 | 1601.1375 | 1679.3844 |
| Production cold | linux-6.12 | traversal-only | 1 | kujo find | 1 | 1.8489 | 9.8633 | 1044.3502 | 1088.9802 | 1029.8327 | 1074.6280 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1 | 7.9155 | 19.0334 | 302.4627 | 330.2111 | 303.6834 | 321.1970 |
| Production cold | linux-6.12 | all | 8 | kujo find | 1 | 8.9177 | 4.4446 | 307.1470 | 325.1589 | 297.1352 | 313.4987 |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 1 | 10.9702 | 9.6857 | 299.3642 | 318.7758 | 297.1352 | 313.4987 |
| Production cold | linux-6.12 | regex | 8 | kujo find | 1 | 6.1622 | -7.6738 | 309.0660 | 323.0191 | 302.7958 | 325.2806 |
| Production cold | linux-6.12 | regex | 8 | Kujo fd | 1 | 0.4903 | -6.1026 | 301.9522 | 335.9089 | 302.7958 | 325.2806 |
| Production cold | linux-6.12 | sorted | 8 | Kujo fd | 1 | 3.4757 | 17.4299 | 331.7085 | 350.7241 | 320.2622 | 356.7897 |
| Production cold | linux-6.12 | traversal-only | 8 | kujo find | 1 | 6.0078 | -8.6918 | 313.7026 | 323.0248 | 304.9528 | 315.0903 |
| Production cold | kubernetes-v1.32.0 | all | 8 | kujo find | 1 | 1.5403 | 1.8055 | 256.7967 | 279.0124 | 258.9201 | 282.4923 |
| Production cold | kubernetes-v1.32.0 | all | 8 | Kujo fd | 1 | 2.8284 | 5.0601 | 252.6502 | 274.4336 | 258.9201 | 282.4923 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | kujo find | 1 | 8.1174 | 0.8456 | 260.8069 | 275.0056 | 260.8641 | 279.0443 |
| Production cold | kubernetes-v1.32.0 | extension | 8 | Kujo fd | 1 | 3.2134 | -9.9875 | 263.6947 | 276.8167 | 260.8641 | 279.0443 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 1 | 1.8575 | 1.2608 | 263.6125 | 265.4665 | 253.9942 | 282.6834 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 8 | Kujo fd | 1 | 4.5220 | 8.1612 | 253.3146 | 280.4255 | 259.7393 | 269.8005 |
| Wide frontier cold | generated-wide-16384 | default | 1 | kujo find | 1 | 1.6928 | -20.3489 | 79.2723 | 694.9356 | 652.0479 | 688.4278 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 9.7919 | 19.1630 | 640.4188 | 675.9987 | 646.2932 | 689.3132 |
| Wide frontier cold | generated-wide-16384 | extension | 1 | Kujo fd | 1 | 9.0043 | 4.6915 | 635.9633 | 699.1785 | 650.6756 | 718.8229 |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 1 | 1.5127 | 0.4667 | 184.8184 | 224.2719 | 218.6565 | 223.8709 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 1 | 1.4558 | 6.9968 | 182.0173 | 224.3427 | 218.6565 | 223.8709 |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 1 | 4.1582 | 1.4281 | 198.6444 | 228.5409 | 207.9587 | 226.5386 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 3.1853 | 0.1241 | 198.2133 | 222.4123 | 207.9587 | 226.5386 |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 1 | 5.9107 | 13.3280 | 217.3007 | 224.6330 | 191.3231 | 226.9643 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | kujo find | 1 | 1.0447 | -0.4540 | 180.6760 | 226.0233 | 189.2359 | 229.5665 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 8 | Kujo fd | 1 | 1.0294 | 24.3719 | 184.9387 | 221.9041 | 189.2359 | 229.5665 |
