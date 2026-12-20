# Additional production controls

The baseline is merged main. First byte and exit are timestamps from the same launch. Frontend measurements are instrumented and exclude process creation. The p95 ratio is candidate divided by control.

| Host | First byte ms | First byte p95 ratio | Parse µs | Bytecode µs | Setup µs |
|---|---:|---:|---:|---:|---:|
| linux-x86_64 | 13.427 → 13.454 | 0.962 | 151.184 → 144.59 | 134.39 → 140.232 | 26.479 → 25.209 |
| linux-aarch64 | 18.814 → 18.709 | 0.993 | 254.259 → 262.579 | 200.224 → 202.448 | 46.139 → 50.362 |
| macos-x86_64 | 9.307 → 9.298 | 0.957 | 318.215 → 323.568 | 254.515 → 250.674 | 82.561 → 74.791 |
| macos-aarch64 | 7.182 → 7.023 | 0.928 | 296.333 → 257.709 | 169.167 → 175.125 | 46.709 → 51 |
| windows-x86_64 | 9.969 → 10.03 | 0.976 | 325 → 370.7 | 277.5 → 330.7 | 25.1 → 61.3 |

## Whole process controls

Twelve processes per column. Wall times include the measurement wrapper, program setup, calculation and output. The memory comparison uses explicit VM and automatic execution in the candidate executable. Speedup divides control by candidate time.

| Host | Path | Wall ms | Speedup | Base auto bytes | Trial VM bytes | Trial auto bytes | Excess % | Below 15% |
|---|---|---:|---:|---:|---:|---:|---:|---|
| linux-x86_64 | weighted | 24.217 → 17.362 | 1.395 | 19159040 | 14686208 | 13699072 | -6.722 | true |
| linux-x86_64 | generated | 17.42 → 17.349 | 1.004 | 17344512 | 14729216 | 17420288 | 18.27 | false |
| linux-aarch64 | weighted | 40.12 → 24.255 | 1.654 | 16183296 | 12107776 | 11194368 | -7.544 | true |
| linux-aarch64 | generated | 31.715 → 31.522 | 1.006 | 14471168 | 12111872 | 14209024 | 17.315 | false |
| macos-x86_64 | weighted | 24.721 → 13.008 | 1.9 | 7565312 | 4222976 | 3899392 | -7.662 | true |
| macos-x86_64 | generated | 14.036 → 13.994 | 1.003 | 5181440 | 4210688 | 5189632 | 23.249 | false |
| macos-aarch64 | weighted | 25.386 → 14.477 | 1.754 | 10371072 | 6553600 | 6094848 | -7 | true |
| macos-aarch64 | generated | 12.516 → 11.839 | 1.057 | 7979008 | 6488064 | 7929856 | 22.222 | false |
| windows-x86_64 | weighted | 24.348 → 13.265 | 1.836 | 11726848 | 9228288 | 8822784 | -4.394 | true |
| windows-x86_64 | generated | 14.078 → 14.186 | 0.992 | 10102784 | 9207808 | 10125312 | 9.964 | true |

## Linux x64 weighted and helper-call controls

Warm ns per whole invocation. Twelve weighted or eleven helper processes per mode, with 15 warm readings per process. The weighted clock floor is a separate candidate measurement. C executes each source update. Clock quantization matters on small cases.

| Kind | Bound | Base | Trial | C | Clock floor | Gain |
|---|---:|---:|---:|---:|---:|---:|
| weighted | 251 | 3735 | 2428.5 | 852 | 1392 | 1.538 |
| weighted | 258 | 3650.5 | 1642.5 | 881 | 1387 | 2.223 |
| weighted | 259 | 3760.5 | 1647 | 881 | 1392 | 2.283 |
| weighted | 2049 | 10616 | 2463.5 | 6940 | 1407 | 4.309 |
| weighted | 80003 | 349157.5 | 3430 | 270691 | 1412 | 101.795 |
| helper | 1 | 2824 | 2815 | 20 | — | 1.003 |
| helper | 2 | 2804 | 2774 | 20 | — | 1.011 |
| helper | 4 | 2814 | 2824 | 30 | — | 0.996 |
| helper | 8 | 2825 | 2874 | 50 | — | 0.983 |
| helper | 16 | 2854 | 2794 | 80 | — | 1.021 |
| helper | 32 | 2934 | 2884 | 150 | — | 1.017 |
| helper | 64 | 2824 | 3014 | 291 | — | 0.937 |
| helper | 128 | 2834 | 3215 | 571 | — | 0.881 |
| helper | 256 | 2845 | 2815 | 1122 | — | 1.011 |
| helper | 512 | 2835 | 2784 | 2233 | — | 1.018 |
| helper | 1024 | 2844 | 2824 | 4447 | — | 1.007 |
| helper | 2048 | 2904 | 2824 | 8883 | — | 1.028 |
| helper | 4096 | 3034 | 2854 | 17756 | — | 1.063 |
| helper | 8192 | 3265 | 2995 | 35493 | — | 1.09 |
| helper | 16384 | 3685 | 3075 | 70966 | — | 1.198 |
| helper | 32768 | 4536 | 3365 | 141930 | — | 1.348 |
| helper | 80000 | 7020 | 4596 | 346484 | — | 1.527 |
