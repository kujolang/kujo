Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |
| 50455751887 | 153 | 160 | 313 | 23 | 0 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 2 | 0.0993 | 0.5542 | 7.1477 | 8.0948 | 7.6226 | 7.7898 |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 2 | 2.8928 | 19.1471 | 835.4569 | 889.0620 | 831.6761 | 866.9226 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 2 | 3.0658 | 18.4261 | 797.3816 | 825.4058 | 799.5456 | 836.6292 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 2 | 5.4559 | 11.0553 | 684.0015 | 731.4463 | 686.4457 | 735.4893 |
| Synthetic warm | kujo-source | metadata | 8 | kujo find | 1 | 0.0212 | -0.0051 | 1.5656 | 1.6717 | 1.5502 | 1.6095 |
| Synthetic cold | kujo-source | sorted | 8 | Kujo fd | 1 | 0.8342 | 0.8203 | 11.7205 | 13.5697 | 12.0292 | 12.3774 |
| Production warm | linux-6.12 | startup | 1 | kujo find | 1 | 0.0475 | 0.0449 | 1.3567 | 1.6267 | 1.3790 | 7.3883 |
| Production cold | linux-6.12 | default | 8 | kujo find | 1 | 3.1627 | 2.5974 | 125.3899 | 285.3680 | 259.5025 | 290.2724 |
| Production cold | linux-6.12 | all | 8 | kujo find | 1 | 0.5411 | 2.3745 | 126.8064 | 278.4800 | 262.7835 | 288.8985 |
| Production cold | linux-6.12 | extension | 8 | kujo find | 1 | 1.5225 | -1.9502 | 123.8821 | 297.4992 | 259.5816 | 282.5476 |
| Production cold | linux-6.12 | extension | 8 | Kujo fd | 1 | 1.6357 | -0.2611 | 262.5181 | 295.9906 | 259.5816 | 282.5476 |
| Production cold | linux-6.12 | sorted | 8 | kujo find | 1 | 4.7689 | 1.5190 | 145.6526 | 298.4765 | 276.0295 | 321.4719 |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 1 | 6.4832 | 15.7283 | 697.2188 | 724.1888 | 697.6469 | 722.6721 |
| Production cold | kubernetes-v1.32.0 | regex | 1 | kujo find | 1 | 4.0221 | -10.8088 | 694.5508 | 734.9121 | 696.5663 | 752.9817 |
| Production cold | kubernetes-v1.32.0 | metadata | 1 | kujo find | 1 | 4.7281 | 3.1778 | 833.5130 | 847.9384 | 825.6798 | 863.3696 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | kujo find | 1 | 6.2158 | 3.9842 | 129.5910 | 192.0426 | 132.7316 | 181.7339 |
| Production cold | kubernetes-v1.32.0 | metadata | 8 | Kujo fd | 1 | 5.8584 | 4.3562 | 128.5819 | 181.0205 | 132.7316 | 181.7339 |
| Production cold | kubernetes-v1.32.0 | sorted | 8 | kujo find | 1 | 5.2679 | 2.8086 | 113.3074 | 254.9672 | 234.4045 | 242.3673 |
| Wide frontier cold | generated-wide-16384 | all | 1 | kujo find | 1 | 4.2662 | 16.7912 | 570.2842 | 596.8047 | 564.5676 | 619.4008 |
| Wide frontier cold | generated-wide-16384 | all | 1 | Kujo fd | 1 | 0.4105 | -5.2096 | 572.9303 | 613.4365 | 564.5676 | 619.4008 |
| Wide frontier cold | generated-wide-16384 | traversal-only | 1 | kujo find | 1 | 5.7212 | -13.0001 | 577.7693 | 582.5659 | 570.8750 | 597.9038 |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 1 | 3.9038 | -3.8075 | 100.1926 | 190.3417 | 144.5767 | 190.8124 |
| Wide frontier cold | generated-wide-16384 | all | 8 | Kujo fd | 1 | 12.4335 | 3.3650 | 144.5804 | 193.0893 | 143.1164 | 190.9775 |
