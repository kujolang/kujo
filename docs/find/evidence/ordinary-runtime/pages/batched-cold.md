batched-linux
| Cold queries | Tool | Cases | Wins | Paired wins | Δ wall vs Blood (ms) | Δ wall vs paired (ms) | Δ major faults vs Blood | Δ input operations vs Blood |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| all | kujo find | 10 | 4 | 2 | 0.619 | -4.327 | -3 | -120 |
| all | Kujo fd | 10 | 6 | 3 | -1.087 | -2.759 | -10 | -744 |
| default | kujo find | 10 | 4 | 4 | 1.614 | -0.485 | 0.5 | 960 |
| default | Kujo fd | 10 | 3 | 2 | 1.163 | -0.354 | -7 | -12 |
| extension | kujo find | 10 | 5 | 2 | 0.518 | -1.953 | -3 | -116 |
| extension | Kujo fd | 10 | 6 | 3 | -1.025 | -1.749 | -10 | -748 |
| first | kujo find | 8 | 8 | 0 | -0.278 | -2.410 | -3.5 | -216 |
| first | Kujo fd | 8 | 8 | 0 | -1.823 | -2.263 | -10.5 | -800 |
| metadata | kujo find | 8 | 3 | 4 | 1.067 | -0.753 | 0 | 0 |
| metadata | Kujo fd | 8 | 6 | 4 | -3.936 | -1.106 | -7 | -656 |
| regex | kujo find | 8 | 4 | 1 | 0.207 | -2.309 | -4 | -160 |
| regex | Kujo fd | 8 | 7 | 3 | -1.874 | -3.009 | -11 | -764 |
| sorted | kujo find | 8 | 5 | 2 | -0.667 | -2.595 | -3 | -116 |
| sorted | Kujo fd | 8 | 7 | 3 | -2.109 | -2.255 | -10 | -744 |
| startup | kujo find | 8 | 8 | 8 | -1.004 | -0.623 | -7 | -856 |
| startup | Kujo fd | 8 | 8 | 8 | -1.872 | -0.668 | -11 | -1176 |
| traversal-only | kujo find | 10 | 7 | 3 | -0.985 | -3.274 | -1 | 192 |
| traversal-only | Kujo fd | 10 | 7 | 3 | -0.808 | -2.825 | -8 | -476 |
| Total | kujo find | 80 | 48 | 26 | -0.234 | -2.223 | -2 | -32 |
| Total | Kujo fd | 80 | 58 | 29 | -1.762 | -1.987 | -9 | -700 |
