Run 50462045349 against its same-host control. Gains and losses count changes of strict outcome against Blood. Both lost includes ties. Ahead counts candidate medians faster than control regardless of Blood.

| Tool | Cache | Workers | Cases | Wins | Control wins | Gains | Losses | Both lost | Ahead |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| kujo find | warm | 1 | 44 | 42 | 44 | 0 | 2 | 0 | 27 |
| kujo find | warm | 8 | 44 | 42 | 43 | 0 | 1 | 1 | 25 |
| kujo find | cold | 1 | 40 | 36 | 32 | 6 | 2 | 2 | 27 |
| kujo find | cold | 8 | 40 | 35 | 34 | 3 | 2 | 3 | 30 |
| Kujo fd | warm | 1 | 44 | 44 | 44 | 0 | 0 | 0 | 21 |
| Kujo fd | warm | 8 | 44 | 43 | 43 | 1 | 1 | 0 | 26 |
| Kujo fd | cold | 1 | 40 | 33 | 32 | 5 | 4 | 3 | 27 |
| Kujo fd | cold | 8 | 40 | 37 | 38 | 1 | 2 | 1 | 18 |
| Total |  |  | 336 | 312 | 310 | 16 | 14 | 10 | 201 |

Every loss from run 50436715506 revisited on run 50462045349. Gaps are median milliseconds relative to Blood on each host. Negative values favor Kujo. Separated means every candidate sample was slower than the slowest Blood sample on the current host.

| Matrix | Corpus | Query | Workers | Tool | Previous gap | Control gap | Candidate gap | Outcome | Separated |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic warm | kujo-source | sorted | 1 | kujo find | 0.022000 | -0.047257 | -0.068868 | win | no |
| Synthetic warm | kujo-source | sorted | 1 | Kujo fd | 0.042500 | -0.072518 | -0.083412 | win | no |
| Synthetic warm | kujo-source | startup | 8 | kujo find | 0.015125 | -0.017079 | -0.007246 | win | no |
| Synthetic cold | kujo-source | sorted | 1 | Kujo fd | 0.568648 | 0.195132 | 0.444043 | loss | no |
| Synthetic cold | kujo-source | extension | 8 | kujo find | 0.056081 | -0.103259 | -0.345193 | win | no |
| Synthetic cold | kujo-source | sorted | 8 | kujo find | 0.009829 | -0.034284 | 0.432177 | loss | no |
| Synthetic cold | kujo-source | traversal-only | 8 | kujo find | 0.360112 | 0.368369 | -0.926492 | win | no |
| Synthetic cold | generated-30000 | default | 1 | kujo find | 0.226070 | -1.319532 | -0.970176 | win | no |
| Synthetic cold | generated-30000 | extension | 8 | kujo find | 0.079181 | 0.993597 | 0.664388 | loss | no |
| Synthetic cold | generated-30000 | traversal-only | 8 | kujo find | 0.863664 | 1.236049 | -0.015736 | win | no |
| Million entries warm | generated-1000000 | all | 8 | kujo find | 5.251013 | -11.611874 | 96.623007 | loss | no |
| Million entries warm | generated-1000000 | all | 8 | Kujo fd | 5.039045 | -24.629411 | 78.482659 | loss | no |
| Production warm | linux-6.12 | extension | 1 | kujo find | 0.118708 | -2.207436 | -3.247450 | win | no |
| Production cold | linux-6.12 | default | 1 | Kujo fd | 9.923195 | 14.795939 | -13.193998 | win | no |
| Production cold | linux-6.12 | all | 1 | Kujo fd | 10.349713 | -42.503087 | -6.187464 | win | no |
| Production cold | linux-6.12 | extension | 1 | kujo find | 25.168547 | 10.152841 | -3.182178 | win | no |
| Production cold | linux-6.12 | regex | 1 | kujo find | 8.396076 | -26.638326 | -13.525646 | win | no |
| Production cold | linux-6.12 | regex | 1 | Kujo fd | 0.819544 | -28.741979 | 10.526187 | loss | no |
| Production cold | linux-6.12 | metadata | 1 | kujo find | 10.332249 | -27.102889 | -31.404893 | win | no |
| Production cold | linux-6.12 | sorted | 1 | kujo find | 0.554505 | 4.361299 | -6.105057 | win | no |
| Production cold | linux-6.12 | sorted | 1 | Kujo fd | 11.576497 | -5.282459 | -0.449571 | win | no |
| Production cold | linux-6.12 | traversal-only | 1 | Kujo fd | 3.361906 | -33.071622 | -24.027126 | win | no |
| Production cold | kubernetes-v1.32.0 | all | 1 | kujo find | 5.095188 | -1.958204 | 9.259499 | loss | no |
| Production cold | kubernetes-v1.32.0 | extension | 1 | kujo find | 19.261131 | 16.450467 | -35.933268 | win | no |
| Production cold | kubernetes-v1.32.0 | sorted | 1 | Kujo fd | 0.247229 | 45.874419 | 40.456485 | loss | no |
| Production cold | kubernetes-v1.32.0 | traversal-only | 1 | kujo find | 3.574320 | -17.760524 | -27.590557 | win | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | kujo find | 1.348473 | 1.100169 | 1.071358 | loss | no |
| Production cold | kubernetes-v1.32.0 | default | 8 | Kujo fd | 0.356177 | -0.044816 | 0.297011 | loss | no |
| Production cold | kubernetes-v1.32.0 | regex | 8 | kujo find | 0.049426 | 1.700549 | -0.786890 | win | no |
