cold-size-linux
| Cold queries | Tool | Cases | Wins | Paired wins | Δ wall vs Blood (ms) | Δ wall vs paired (ms) | Δ major faults vs Blood | Δ input operations vs Blood |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| all | kujo find | 10 | 1 | 2 | 1.928 | 0.423 | 8.5 | 1892 |
| all | Kujo fd | 10 | 3 | 3 | 0.631 | -0.864 | 0 | 500 |
| default | kujo find | 10 | 3 | 2 | 2.534 | -0.049 | 5.5 | 2260 |
| default | Kujo fd | 10 | 5 | 5 | -0.099 | -0.279 | -4 | 872 |
| extension | kujo find | 10 | 4 | 4 | 1.644 | -0.101 | 9 | 1900 |
| extension | Kujo fd | 10 | 4 | 6 | 0.298 | 0.077 | 0 | 504 |
| first | kujo find | 8 | 0 | 0 | 1.917 | 0.372 | 6.5 | 1880 |
| first | Kujo fd | 8 | 0 | 2 | 0.306 | 0.205 | -1.5 | 264 |
| metadata | kujo find | 8 | 2 | 1 | 1.424 | -0.048 | 10.5 | 1916 |
| metadata | Kujo fd | 8 | 4 | 3 | -0.050 | 0.396 | 2 | 528 |
| regex | kujo find | 8 | 3 | 4 | 0.954 | 0.085 | 9.5 | 1884 |
| regex | Kujo fd | 8 | 3 | 4 | 0.200 | -0.605 | 0 | 248 |
| sorted | kujo find | 8 | 3 | 5 | 0.832 | 0.861 | 8.5 | 1892 |
| sorted | Kujo fd | 8 | 5 | 6 | -0.259 | -0.438 | 0 | 500 |
| startup | kujo find | 8 | 3 | 5 | 0.042 | 0.148 | -6 | -448 |
| startup | Kujo fd | 8 | 8 | 8 | -0.396 | 0.339 | -10 | -968 |
| traversal-only | kujo find | 10 | 3 | 3 | 2.198 | 0.325 | 11.5 | 2228 |
| traversal-only | Kujo fd | 10 | 5 | 6 | 0.188 | 0.337 | 3 | 980 |
| Total | kujo find | 80 | 22 | 26 | 1.693 | 0.206 | 9 | 1896 |
| Total | Kujo fd | 80 | 37 | 43 | 0.139 | 0.163 | 0 | 496 |
