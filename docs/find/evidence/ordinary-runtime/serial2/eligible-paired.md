Run 50436715506 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 42 | 1 | 1 | 1 | 25 |
| kujo find | warm | 8 | 44 | 42 | 43 | 1 | 2 | 0 | 21 |
| kujo find | cold | 1 | 40 | 32 | 33 | 5 | 6 | 2 | 22 |
| kujo find | cold | 8 | 40 | 33 | 30 | 4 | 1 | 6 | 27 |
| Kujo fd | warm | 1 | 44 | 43 | 42 | 1 | 0 | 1 | 20 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 19 |
| Kujo fd | cold | 1 | 40 | 33 | 32 | 5 | 4 | 3 | 16 |
| Kujo fd | cold | 8 | 40 | 39 | 38 | 1 | 0 | 1 | 18 |
| Total |  |  | 336 | 307 | 304 | 18 | 15 | 14 | 168 |

Every loss from run 50415631181 revisited on run 50436715506. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.048574 | -0.021656 | -0.006841 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.020381 | 0.045399 | 0.022000 | loss | no |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 0.380981 | -0.394460 | -0.256077 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.504371 | 0.186728 | 0.009829 | loss | no |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 3.690669 | -2.381182 | -2.863242 | win | no |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 2.040053 | -2.644282 | -3.027384 | win | no |
| Production warm | linux-6.12 | startup | 1 | kujo find | 4.370594 | -0.014126 | -0.037907 | win | no |
| Production warm | linux-6.12 | startup | 1 | Kujo fd | 0.202702 | -0.028446 | -0.049337 | win | no |
| Production cold | linux-6.12 | default | 1 | kujo find | 28.530943 | -16.779660 | -25.674996 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 30.817882 | -8.915898 | 9.923195 | loss | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 8.624190 | 3.323203 | -7.807627 | win | no |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 0.300939 | -15.120876 | -1.991524 | win | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1.849340 | -0.590461 | 8.396076 | loss | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 18.809175 | -7.759605 | 0.554505 | loss | no |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 5.454705 | -3.432484 | -3.140736 | win | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 2.810282 | -1.138789 | -0.717395 | win | no |
| Production cold | linux-6.12 | regex | 8 | kujo find | 2.761505 | -2.790807 | -2.497258 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 3.628084 | -14.423762 | -2.303712 | win | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 3.163046 | -20.385782 | 19.261131 | loss | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 2.456096 | -4.040735 | -12.318734 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 0.569505 | -8.129669 | -7.724660 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 20.416300 | -8.868941 | -8.230780 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 6.517906 | -5.204515 | -4.691877 | win | no |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 0.287949 | -5.038571 | -5.453054 | win | no |
