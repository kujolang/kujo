latency-linux
| Cold queries | Tool | Cases | Wins | Paired wins | Δ wall vs Blood (ms) | Δ wall vs paired (ms) | Δ major faults vs Blood | Δ input operations vs Blood |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| all | kujo find | 10 | 8 | 7 | -0.700 | -0.751 | -4 | -708 |
| all | Kujo fd | 10 | 9 | 10 | -1.699 | -0.057 | -11 | -1436 |
| default | kujo find | 10 | 4 | 4 | 0.698 | 0.244 | -4 | 260 |
| default | Kujo fd | 10 | 9 | 8 | -1.169 | -0.350 | -11.5 | -472 |
| extension | kujo find | 10 | 7 | 5 | -0.320 | -0.524 | -3 | -452 |
| extension | Kujo fd | 10 | 10 | 8 | -1.661 | -0.342 | -10 | -1180 |
| first | kujo find | 8 | 8 | 8 | -1.029 | -0.030 | -6.5 | -1224 |
| first | Kujo fd | 8 | 8 | 8 | -1.607 | -0.143 | -13.5 | -1808 |
| metadata | kujo find | 8 | 8 | 7 | -2.806 | -0.613 | -1 | -552 |
| metadata | Kujo fd | 8 | 8 | 8 | -2.697 | -0.470 | -8 | -1276 |
| regex | kujo find | 8 | 5 | 5 | -0.646 | 0.142 | -4 | -492 |
| regex | Kujo fd | 8 | 8 | 8 | -1.851 | -0.061 | -11 | -1196 |
| sorted | kujo find | 8 | 7 | 6 | -1.958 | 0.409 | -4 | -708 |
| sorted | Kujo fd | 8 | 7 | 7 | -1.947 | -0.156 | -11 | -1436 |
| startup | kujo find | 8 | 8 | 8 | -0.981 | 0.131 | -10 | -1520 |
| startup | Kujo fd | 8 | 8 | 8 | -1.241 | -0.126 | -13 | -1696 |
| traversal-only | kujo find | 10 | 7 | 5 | -0.180 | 0.454 | 1 | 188 |
| traversal-only | Kujo fd | 10 | 7 | 6 | -0.664 | -0.024 | -6 | -604 |
| Total | kujo find | 80 | 62 | 55 | -0.961 | 0.020 | -4 | -628 |
| Total | Kujo fd | 80 | 74 | 71 | -1.508 | -0.116 | -11 | -1320 |
