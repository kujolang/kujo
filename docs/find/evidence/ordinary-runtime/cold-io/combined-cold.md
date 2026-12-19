cold-combined-linux
| Cold queries | Tool | Cases | Wins | Paired wins | Δ wall vs Blood (ms) | Δ wall vs paired (ms) | Δ major faults vs Blood | Δ input operations vs Blood |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| all | kujo find | 10 | 3 | 1 | 0.765 | -0.924 | 7.5 | 1972 |
| all | Kujo fd | 10 | 6 | 6 | -0.454 | 0.076 | -1 | 236 |
| default | kujo find | 10 | 4 | 3 | 2.602 | -0.261 | 4 | 2224 |
| default | Kujo fd | 10 | 3 | 4 | 1.247 | 0.668 | -4 | 620 |
| extension | kujo find | 10 | 4 | 3 | 0.293 | -0.038 | 8 | 1980 |
| extension | Kujo fd | 10 | 8 | 6 | -1.039 | 0.131 | 0 | 244 |
| first | kujo find | 8 | 0 | 0 | 1.259 | -0.177 | 5.5 | 1728 |
| first | Kujo fd | 8 | 5 | 6 | -0.110 | 0.105 | -1.5 | 8 |
| metadata | kujo find | 8 | 4 | 4 | 0.108 | 0.120 | 9.5 | 1996 |
| metadata | Kujo fd | 8 | 5 | 7 | -1.178 | 0.233 | 1 | 260 |
| regex | kujo find | 8 | 4 | 1 | 0.104 | -1.013 | 8 | 2260 |
| regex | Kujo fd | 8 | 5 | 4 | -0.735 | -0.600 | 1 | 612 |
| sorted | kujo find | 8 | 5 | 5 | -0.528 | -0.567 | 7.5 | 1968 |
| sorted | Kujo fd | 8 | 8 | 6 | -1.080 | 0.268 | -1 | 236 |
| startup | kujo find | 8 | 8 | 8 | -0.518 | 0.048 | -6 | -440 |
| startup | Kujo fd | 8 | 8 | 8 | -1.221 | 0.005 | -10 | -968 |
| traversal-only | kujo find | 10 | 2 | 6 | 1.177 | -0.284 | 9.5 | 2236 |
| traversal-only | Kujo fd | 10 | 6 | 6 | -1.324 | -0.056 | 1 | 500 |
| Total | kujo find | 80 | 34 | 31 | 0.553 | -0.229 | 8 | 1992 |
| Total | Kujo fd | 80 | 54 | 53 | -0.679 | 0.074 | -1 | 256 |
