cold-suffix-linux
| Cold queries | Tool | Cases | Wins | Paired wins | Δ wall vs Blood (ms) | Δ wall vs paired (ms) | Δ major faults vs Blood | Δ input operations vs Blood |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| all | kujo find | 10 | 3 | 4 | 3.933 | 1.632 | 7 | 1980 |
| all | Kujo fd | 10 | 4 | 5 | 0.065 | 1.760 | -0.5 | 244 |
| default | kujo find | 10 | 4 | 3 | 3.609 | -1.486 | 3 | 2236 |
| default | Kujo fd | 10 | 5 | 5 | -1.015 | -0.031 | -4 | 628 |
| extension | kujo find | 10 | 1 | 4 | 3.786 | 2.385 | 8 | 1984 |
| extension | Kujo fd | 10 | 4 | 6 | 0.730 | 1.684 | 0 | 248 |
| first | kujo find | 8 | 0 | 0 | 3.335 | 0.577 | 5.5 | 1744 |
| first | Kujo fd | 8 | 5 | 4 | -0.251 | -0.298 | -1.5 | 8 |
| metadata | kujo find | 8 | 3 | 4 | 0.610 | 0.681 | 9 | 2004 |
| metadata | Kujo fd | 8 | 6 | 5 | -4.744 | 0.144 | 1.5 | 268 |
| regex | kujo find | 8 | 3 | 3 | 2.269 | -1.215 | 8 | 2268 |
| regex | Kujo fd | 8 | 4 | 3 | -1.514 | -1.679 | 1 | 608 |
| sorted | kujo find | 8 | 2 | 1 | 3.321 | 0.304 | 7 | 1980 |
| sorted | Kujo fd | 8 | 2 | 7 | 0.597 | 0.843 | -0.5 | 244 |
| startup | kujo find | 8 | 8 | 8 | -1.167 | 0.101 | -6 | -432 |
| startup | Kujo fd | 8 | 8 | 8 | -2.703 | 0.044 | -10 | -968 |
| traversal-only | kujo find | 10 | 3 | 3 | 4.195 | -0.664 | 9 | 2240 |
| traversal-only | Kujo fd | 10 | 5 | 6 | -0.277 | -0.035 | 1.5 | 504 |
| Total | kujo find | 80 | 27 | 30 | 3.067 | 0.402 | 7 | 1996 |
| Total | Kujo fd | 80 | 43 | 49 | -0.251 | 0.031 | 0 | 264 |
