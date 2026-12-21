# Corrected mask-loop candidate

Repetition of the [Intel Mac experiment](../README.md) on 274dfea6 with
the same Phase XII control. Both launch orders include identical-binary
controls. The reverse file has the candidate as denominator. Rows show
medians of 12 process medians. Every pass matched the sequential result.

| Steps | XII ns | Trial ns | Speedup | Composed C ns |
|---:|---:|---:|---:|---:|
| 1 | 14339 | 14366.25 | 1 | 4.06 |
| 2 | 14335.25 | 14203.5 | 1.01 | 4.64 |
| 4 | 14793.5 | 14053.75 | 1.05 | 7.68 |
| 8 | 14916.5 | 14806.75 | 1.01 | 20.35 |
| 16 | 14825.25 | 14920.75 | 0.99 | 5.04 |
| 32 | 14990.5 | 15345.25 | 0.98 | 6.42 |
| 64 | 14818 | 14409 | 1.03 | 10.87 |
| 128 | 14849.5 | 14202.25 | 1.05 | 24.51 |
| 256 | 14819.75 | 14000 | 1.06 | 5.25 |
| 512 | 14195.75 | 14074.5 | 1.01 | 7.42 |
| 1024 | 14685.75 | 14146.5 | 1.04 | 11.72 |
| 2048 | 14171 | 14272.25 | 0.99 | 21.48 |
| 4096 | 14407.75 | 14141 | 1.02 | 54.69 |
| 8192 | 14403.25 | 14162.5 | 1.02 | 146 |
| 16384 | 14960.25 | 14031.5 | 1.07 | 3.42 |
| 32768 | 15435.75 | 14179 | 1.09 | 5.86 |
| 80000 | 17481 | 14441.75 | 1.21 | 352.78 |

Forward trial/control launch ratio was 1.008 (0.963–1.094), p95 ratio
1.063. Reverse control/trial was 0.991 (0.954–1.052), p95 ratio 0.941.
Reported CPU speed limits were 53% and 48%. Both intervals span parity.
Dedicated verification remains open.
