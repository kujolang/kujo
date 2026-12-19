Run 50427309280 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 29 |
| kujo find | warm | 8 | 44 | 43 | 43 | 0 | 0 | 1 | 29 |
| kujo find | cold | 1 | 40 | 27 | 25 | 7 | 5 | 8 | 23 |
| kujo find | cold | 8 | 40 | 29 | 27 | 5 | 3 | 8 | 30 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 16 |
| Kujo fd | warm | 8 | 44 | 43 | 44 | 0 | 1 | 0 | 20 |
| Kujo fd | cold | 1 | 40 | 26 | 27 | 4 | 5 | 9 | 23 |
| Kujo fd | cold | 8 | 40 | 32 | 30 | 6 | 4 | 4 | 30 |
| Total |  |  | 336 | 288 | 284 | 22 | 18 | 30 | 200 |

Every loss from run 50415631181 revisited on run 50427309280. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | default | 1 | kujo find | 0.048574 | -0.049143 | -0.019850 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.020381 | -0.092228 | -0.113230 | win | no |
| Synthetic cold | kujo-source | traversal-only | 1 | kujo find | 0.380981 | 1.289990 | -0.443097 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.504371 | -2.830014 | 0.234663 | loss | no |
| Synthetic cold | generated-30000 | all | 1 | kujo find | 3.690669 | 10.600149 | -11.698727 | win | no |
| Synthetic cold | generated-30000 | all | 1 | Kujo fd | 2.040053 | -6.155587 | -6.529365 | win | no |
| Production warm | linux-6.12 | startup | 1 | kujo find | 4.370594 | -0.051988 | -0.078367 | win | no |
| Production warm | linux-6.12 | startup | 1 | Kujo fd | 0.202702 | -0.090746 | -0.093631 | win | no |
| Production cold | linux-6.12 | default | 1 | kujo find | 28.530943 | 49.178273 | -67.210817 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 30.817882 | -115.731127 | -107.894089 | win | no |
| Production cold | linux-6.12 | all | 1 | kujo find | 8.624190 | 150.706212 | 160.370391 | loss | no |
| Production cold | linux-6.12 | extension | 1 | Kujo fd | 0.300939 | -114.668660 | -59.753730 | win | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 1.849340 | -26.362399 | 93.183190 | loss | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 18.809175 | 28.901810 | 22.075028 | loss | no |
| Production cold | linux-6.12 | all | 8 | Kujo fd | 5.454705 | -8.181413 | -10.782097 | win | no |
| Production cold | linux-6.12 | extension | 8 | kujo find | 2.810282 | -3.505996 | -3.897646 | win | no |
| Production cold | linux-6.12 | regex | 8 | kujo find | 2.761505 | -3.957551 | -4.643744 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | Kujo fd | 3.628084 | -5.226388 | 2.550467 | loss | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 3.163046 | -110.189222 | -56.890948 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | kujo find | 2.456096 | 13.371021 | -24.416143 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 8 | kujo find | 0.569505 | -22.172402 | -24.603699 | win | no |
| Wide frontier cold | generated-wide-16384 | default | 8 | Kujo fd | 20.416300 | -9.840653 | -16.023573 | win | no |
| Wide frontier cold | generated-wide-16384 | all | 8 | kujo find | 6.517906 | 23.819828 | 37.053948 | loss | no |
| Wide frontier cold | generated-wide-16384 | extension | 8 | kujo find | 0.287949 | 3.398918 | 0.265308 | loss | no |
