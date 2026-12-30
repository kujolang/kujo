# Kujo builds on the same Linux VM

Lower times are better. The comparison column shows the percent change in median time. Negative means faster. All times include startup. See the [method and binary identifiers](README.md#reproduction).

| Workload | 1.11.0 ms | Main ms | Main vs 1.11.0 | Optimized ms | Optimized vs main |
|---|---:|---:|---:|---:|---:|
| collatz | 4,771.60 | 74,842.35 | +1,468.50% | 152.21 | -99.80% |
| sort | 3,053.75 | 6,594.28 | +115.94% | 130.39 | -98.02% |
| tail_lcg | 2,113.34 | 16,471.52 | +679.41% | 7.10 | -99.96% |
| mandelbrot | 70,632.45 | 415,273.46 | +487.94% | 85,981.16 | -79.30% |
| vec_sum | 9,269.84 | 9,771.23 | +5.41% | 523.18 | -94.65% |
| json | 931.35 | 666.58 | -28.43% | 56.54 | -91.52% |
| sha256 | 882.02 | 715.58 | -18.87% | 725.14 | +1.34% |
| base64 | 335.58 | 276.81 | -17.51% | 269.95 | -2.48% |

## All rounds

Main and optimized ran in alternating order. The published release ran separately on the same guest. Round numbers within each series show run order. They do not imply simultaneous trials.

| Workload | Build | Round 1 ms | Round 2 ms | Round 3 ms | Median ms |
|---|---|---:|---:|---:|---:|
| collatz | 1.11.0 | 4,771.60 | 4,483.50 | 5,139.93 | 4,771.60 |
| collatz | main | 74,842.35 | 74,947.89 | 74,002.68 | 74,842.35 |
| collatz | optimized | 152.21 | 156.59 | 148.22 | 152.21 |
| sort | 1.11.0 | 3,224.65 | 2,665.85 | 3,053.75 | 3,053.75 |
| sort | main | 6,639.51 | 6,521.60 | 6,594.28 | 6,594.28 |
| sort | optimized | 137.65 | 130.39 | 125.30 | 130.39 |
| tail_lcg | 1.11.0 | 2,140.28 | 2,113.34 | 2,073.54 | 2,113.34 |
| tail_lcg | main | 17,154.03 | 16,471.52 | 16,266.55 | 16,471.52 |
| tail_lcg | optimized | 7.10 | 6.33 | 13.27 | 7.10 |
| mandelbrot | 1.11.0 | 76,075.42 | 70,632.45 | 69,906.92 | 70,632.45 |
| mandelbrot | main | 413,608.66 | 434,686.46 | 415,273.46 | 415,273.46 |
| mandelbrot | optimized | 95,371.34 | 85,981.16 | 82,821.19 | 85,981.16 |
| vec_sum | 1.11.0 | 9,061.08 | 9,269.84 | 9,449.19 | 9,269.84 |
| vec_sum | main | 9,655.63 | 10,678.67 | 9,771.23 | 9,771.23 |
| vec_sum | optimized | 523.18 | 519.08 | 524.09 | 523.18 |
| json | 1.11.0 | 4,933.92 | 931.35 | 866.07 | 931.35 |
| json | main | 724.24 | 635.85 | 666.58 | 666.58 |
| json | optimized | 55.33 | 56.54 | 60.24 | 56.54 |
| sha256 | 1.11.0 | 775.72 | 1,196.01 | 882.02 | 882.02 |
| sha256 | main | 715.58 | 713.24 | 717.69 | 715.58 |
| sha256 | optimized | 725.14 | 745.58 | 708.30 | 725.14 |
| base64 | 1.11.0 | 366.47 | 330.03 | 335.58 | 335.58 |
| base64 | main | 294.68 | 276.81 | 276.28 | 276.81 |
| base64 | optimized | 274.51 | 268.82 | 269.95 | 269.95 |
