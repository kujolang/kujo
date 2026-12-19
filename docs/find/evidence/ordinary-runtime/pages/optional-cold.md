optional-linux
| Cold queries | Tool | Cases | Wins | Paired wins | Δ wall vs Blood (ms) | Δ wall vs paired (ms) | Δ major faults vs Blood | Δ input operations vs Blood |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| all | kujo find | 10 | 2 | 3 | 0.977 | 0.098 | 11 | 1500 |
| all | Kujo fd | 10 | 4 | 6 | 0.401 | 0.906 | 3.5 | -52 |
| default | kujo find | 10 | 2 | 2 | 2.154 | 0.004 | 8 | 1688 |
| default | Kujo fd | 10 | 3 | 4 | 1.176 | 0.850 | 0 | 452 |
| extension | kujo find | 10 | 4 | 3 | 1.486 | -0.093 | 10 | 1544 |
| extension | Kujo fd | 10 | 4 | 4 | 0.440 | 0.126 | 2.5 | -8 |
| first | kujo find | 8 | 0 | 0 | 1.327 | -0.075 | 8.5 | 1232 |
| first | Kujo fd | 8 | 0 | 2 | 0.409 | 0.362 | 1.5 | -184 |
| metadata | kujo find | 8 | 3 | 4 | 0.531 | 0.062 | 13 | 1524 |
| metadata | Kujo fd | 8 | 6 | 6 | -2.108 | 0.198 | 5.5 | -24 |
| regex | kujo find | 8 | 3 | 3 | 1.487 | -0.067 | 8.5 | 1356 |
| regex | Kujo fd | 8 | 3 | 4 | 0.342 | 0.148 | 2 | -68 |
| sorted | kujo find | 8 | 5 | 4 | -0.192 | 0.457 | 11 | 1500 |
| sorted | Kujo fd | 8 | 5 | 3 | -0.225 | 0.260 | 3.5 | -52 |
| startup | kujo find | 8 | 7 | 3 | -0.189 | -0.235 | -6 | -408 |
| startup | Kujo fd | 8 | 8 | 8 | -0.528 | 0.177 | -9 | -968 |
| traversal-only | kujo find | 10 | 2 | 3 | 1.690 | 0.136 | 13.5 | 1884 |
| traversal-only | Kujo fd | 10 | 3 | 5 | 0.635 | 0.716 | 7 | 220 |
| Total | kujo find | 80 | 28 | 25 | 1.310 | -0.024 | 10 | 1380 |
| Total | Kujo fd | 80 | 36 | 42 | 0.353 | 0.357 | 3 | -56 |
