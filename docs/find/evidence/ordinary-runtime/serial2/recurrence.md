Strict median wins by workflow run. Trial builds and hosts vary. Loss frequency describes recurrence, not a confidence estimate.

| Run | kujo find | Kujo fd | Total wins | Losses | Losses with every sample slower |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50415631181 | 151 | 161 | 312 | 24 | 0 |
| 50427309280 | 143 | 145 | 288 | 48 | 1 |
| 50427407503 | 152 | 158 | 310 | 26 | 0 |
| 50436715506 | 149 | 158 | 307 | 29 | 1 |

Latest losses in milliseconds. Tied medians count as losses. A negative paired gap favors the candidate. Ranges include all samples.

| Matrix | Corpus | Query | Workers | Tool | Runs lost | Gap | Paired gap | Min | Max | Blood min | Blood max |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 4 | 0.5545 | 8.3141 | 663.7911 | 691.4145 | 659.9067 | 709.0980 |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 3 | 0.0098 | -0.1769 | 32.2958 | 32.6852 | 31.9436 | 32.7387 |
| Production cold | linux-6.12 | regex | 1 | kujo find | 3 | 8.3961 | 8.9865 | 647.4101 | 698.7972 | 632.8631 | 671.9565 |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 3 | 11.5765 | 23.0338 | 666.5110 | 713.8593 | 659.9067 | 709.0980 |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 3 | 19.2611 | 39.6469 | 532.2011 | 606.8458 | 562.1643 | 599.1833 |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 2 | 0.0220 | -0.0234 | 1.8826 | 1.9120 | 1.8422 | 1.9341 |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 2 | 0.3601 | 0.1395 | 9.6159 | 9.9776 | 9.4088 | 9.6802 |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 2 | 0.2261 | 0.5395 | 34.9687 | 36.3766 | 35.5160 | 36.3774 |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 2 | 0.8637 | 0.7955 | 20.3255 | 20.7730 | 19.6476 | 20.1791 |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 2 | 9.9232 | 18.8391 | 624.4988 | 689.5458 | 638.1703 | 685.1047 |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 2 | 10.3497 | -2.7910 | 615.7161 | 712.0070 | 635.6953 | 698.5988 |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 2 | 0.8195 | 23.4090 | 639.4886 | 675.8890 | 632.8631 | 671.9565 |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 2 | 10.3322 | 12.0873 | 826.5836 | 860.9367 | 810.3684 | 860.9316 |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 2 | 3.3619 | -2.5796 | 617.9082 | 652.0266 | 622.0390 | 655.7173 |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 2 | 5.0952 | 4.2950 | 558.7326 | 617.7485 | 550.2658 | 598.8757 |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 2 | 1.3485 | -0.9588 | 87.4271 | 89.4753 | 86.4280 | 87.8364 |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 2 | 0.3562 | 0.1574 | 87.2832 | 88.2557 | 86.4280 | 87.8364 |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 2 | 0.0494 | 1.1212 | 79.2879 | 85.5418 | 79.8325 | 81.9682 |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 1 | 0.0425 | 0.0334 | 1.9246 | 1.9450 | 1.8422 | 1.9341 |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 1 | 0.0151 | 0.0322 | 0.6037 | 0.6625 | 0.6138 | 0.6381 |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 1 | 0.5686 | -0.1822 | 32.3083 | 33.0589 | 31.6132 | 32.7629 |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 1 | 0.0561 | -0.0340 | 9.2899 | 9.3854 | 9.2622 | 9.7679 |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 1 | 0.0792 | -0.2630 | 19.6533 | 21.3978 | 19.3100 | 20.5326 |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 1 | 5.2510 | 90.9168 | 104.9874 | 225.8373 | 119.3914 | 226.6373 |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 1 | 5.0390 | 119.7348 | 104.1527 | 225.9764 | 119.3914 | 226.6373 |
| Production warm | linux-6.12 | extension | 1 | kujo find | 1 | 0.1187 | 2.8648 | 33.5340 | 39.6752 | 33.9296 | 42.7661 |
| Production cold | linux-6.12 | extension | 1 | kujo find | 1 | 25.1685 | 38.5510 | 628.1911 | 685.3320 | 599.6086 | 656.3570 |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 1 | 0.2472 | 7.3082 | 550.8058 | 603.2391 | 567.9581 | 606.5351 |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 1 | 3.5743 | 2.5561 | 563.6317 | 576.4218 | 539.1539 | 614.7838 |
