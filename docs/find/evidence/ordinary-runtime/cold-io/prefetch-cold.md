cold-prefetch-linux
| Cold queries | Tool | Cases | Wins | Paired wins | Δ wall vs Blood (ms) | Δ wall vs paired (ms) | Δ major faults vs Blood | Δ input operations vs Blood |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| all | kujo find | 10 | 2 | 2 | 2.862 | -0.488 | 8 | 2220 |
| all | Kujo fd | 10 | 3 | 2 | 0.546 | -0.614 | -2 | 244 |
| default | kujo find | 10 | 2 | 3 | 2.162 | -1.267 | 5 | 2484 |
| default | Kujo fd | 10 | 4 | 5 | 0.890 | -0.877 | -6 | 740 |
| extension | kujo find | 10 | 3 | 4 | 1.441 | -0.212 | 8 | 2216 |
| extension | Kujo fd | 10 | 5 | 5 | -0.413 | -0.184 | -1 | 252 |
| first | kujo find | 8 | 0 | 0 | 2.695 | -0.011 | 6.5 | 1984 |
| first | Kujo fd | 8 | 0 | 0 | 0.669 | -0.007 | -1.5 | 256 |
| metadata | kujo find | 8 | 2 | 3 | 3.198 | -0.351 | 10 | 2240 |
| metadata | Kujo fd | 8 | 2 | 4 | 0.430 | 3.882 | 0 | 268 |
| regex | kujo find | 8 | 3 | 2 | 1.466 | -1.091 | 12 | 2848 |
| regex | Kujo fd | 8 | 3 | 3 | 1.520 | 0.115 | 4 | 916 |
| sorted | kujo find | 8 | 1 | 2 | 3.631 | -0.136 | 8 | 2228 |
| sorted | Kujo fd | 8 | 2 | 3 | 0.575 | -0.583 | -2 | 252 |
| startup | kujo find | 8 | 6 | 7 | -0.227 | -0.055 | -6 | -440 |
| startup | Kujo fd | 8 | 8 | 8 | -1.349 | -0.101 | -10 | -968 |
| traversal-only | kujo find | 10 | 2 | 2 | 2.435 | 0.243 | 9 | 2472 |
| traversal-only | Kujo fd | 10 | 5 | 5 | -0.397 | -1.361 | 0 | 508 |
| Total | kujo find | 80 | 21 | 25 | 2.373 | -0.134 | 8 | 2240 |
| Total | Kujo fd | 80 | 32 | 35 | 0.491 | -0.097 | -1 | 256 |
