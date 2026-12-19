Run 50427407503 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 44 | 43 | 1 | 0 | 0 | 28 |
| kujo find | warm | 8 | 44 | 42 | 43 | 0 | 1 | 1 | 33 |
| kujo find | cold | 1 | 40 | 34 | 33 | 6 | 5 | 1 | 16 |
| kujo find | cold | 8 | 40 | 32 | 31 | 3 | 2 | 6 | 19 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 12 |
| Kujo fd | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 19 |
| Kujo fd | cold | 1 | 40 | 35 | 37 | 2 | 4 | 1 | 22 |
| Kujo fd | cold | 8 | 40 | 36 | 33 | 4 | 1 | 3 | 18 |
| Total |  |  | 336 | 310 | 307 | 16 | 13 | 13 | 167 |

Every loss from run 50415631181 revisited on run 50427407503. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.048574 | -0.011071 | -0.000040 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.020381 | -0.103102 | -0.103563 | win | no |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 0.380981 | -1.153207 | -0.926364 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.504371 | -5.762067 | -6.079214 | win | no |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 3.690669 | -13.260223 | -10.560978 | win | no |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 2.040053 | -16.941822 | -15.431115 | win | no |
| Production warm | linux-6.12 | startup | 1 | kujo find | 4.370594 | -0.057588 | -0.059140 | win | no |
| Production warm | linux-6.12 | startup | 1 | Kujo fd | 0.202702 | -0.065392 | -0.083415 | win | no |
| Production cold | linux-6.12 | default | 1 | kujo find | 28.530943 | -34.096426 | -1.390701 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 30.817882 | -20.931808 | -28.544023 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 8.624190 | -2.082255 | -21.825350 | win | no |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 0.300939 | -0.143401 | -22.408836 | win | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1.849340 | -20.885651 | -5.049498 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 18.809175 | -18.274405 | 12.823320 | loss | no |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 5.454705 | -5.686246 | -10.946091 | win | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 2.810282 | 5.636870 | 7.963174 | loss | no |
| Production cold | linux-6.12 | regex | 8 | kujo find | 2.761505 | 0.565622 | 3.423359 | loss | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 3.628084 | 21.130095 | 15.899729 | loss | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 3.163046 | -12.207502 | 24.621798 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 2.456096 | -4.461856 | -12.985895 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 0.569505 | -0.938138 | -0.113552 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 20.416300 | -2.528605 | -26.712236 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 6.517906 | -14.628556 | -16.046755 | win | no |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 0.287949 | -4.857959 | -6.532976 | win | no |
