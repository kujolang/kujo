# Additional production controls

The baseline is merged main. First byte and exit are timestamps from the same launch. Frontend measurements are instrumented and exclude process creation. The p95 ratio is candidate divided by control.

| Host | First byte ms | First byte p95 ratio | Parse µs | Bytecode µs | Setup µs |
|---|---:|---:|---:|---:|---:|
| linux-x86_64 | 16.871 → 16.954 | 1.028 | 157.649 → 157.694 | 148.436 → 143.68 | 31.524 → 30.817 |
| linux-aarch64 | 17.688 → 17.718 | 0.989 | 251.824 → 256.856 | 199.415 → 205.79 | 45.105 → 44.818 |
| macos-x86_64 | 8.906 → 8.997 | 0.986 | 315.19 → 306.604 | 253.934 → 246.494 | 78.142 → 71.091 |
| macos-aarch64 | 5.734 → 5.594 | 0.995 | 247.875 → 228.5 | 166.084 → 174.583 | 48.875 → 51.875 |
| windows-x86_64 | 6.92 → 6.869 | 1.003 | 230.7 → 274.9 | 197 → 242.7 | 20.6 → 52.6 |

## Whole process controls

Twelve processes per column. Wall times include the measurement wrapper, program setup, calculation and output. The memory comparison uses explicit VM and automatic execution in the candidate executable. Speedup divides control by candidate time.

| Host | Path | Wall ms | Speedup | Base auto bytes | Trial VM bytes | Trial auto bytes | Excess % | Below 15% |
|---|---|---:|---:|---:|---:|---:|---:|---|
| linux-x86_64 | weighted | 26.481 → 19.935 | 1.328 | 19097600 | 14778368 | 13692928 | -7.345 | true |
| linux-x86_64 | generated | 19.685 → 20.055 | 0.982 | 17301504 | 14608384 | 17367040 | 18.884 | false |
| linux-aarch64 | weighted | 36.857 → 23.477 | 1.57 | 16185344 | 12242944 | 11325440 | -7.494 | true |
| linux-aarch64 | generated | 29.169 → 28.72 | 1.016 | 14471168 | 12111872 | 14471168 | 19.479 | false |
| macos-x86_64 | weighted | 24.123 → 12.591 | 1.916 | 7565312 | 4231168 | 3887104 | -8.132 | true |
| macos-x86_64 | generated | 13.062 → 13.582 | 0.962 | 5181440 | 4222976 | 5177344 | 22.599 | false |
| macos-aarch64 | weighted | 25.639 → 15.656 | 1.638 | 10674176 | 6709248 | 6127616 | -8.669 | true |
| macos-aarch64 | generated | 13.332 → 11.123 | 1.199 | 7979008 | 6504448 | 7979008 | 22.67 | false |
| windows-x86_64 | weighted | 17.343 → 9.966 | 1.74 | 11726848 | 9252864 | 8843264 | -4.427 | true |
| windows-x86_64 | generated | 10.671 → 10.647 | 1.002 | 10104832 | 9226240 | 10141696 | 9.922 | true |

## Linux x64 weighted and helper-call controls

Warm ns per whole invocation. Twelve weighted or eleven helper processes per mode, with 15 warm readings per process. The weighted clock floor is a separate candidate measurement. C executes each source update. Clock quantization matters on small cases.

| Kind | Bound | Base | Trial | C | Clock floor | Gain |
|---|---:|---:|---:|---:|---:|---:|
| weighted | 251 | 3287 | 2162 | 850 | 1171.5 | 1.52 |
| weighted | 258 | 3307.5 | 1369.5 | 873 | 1192 | 2.415 |
| weighted | 259 | 3282.5 | 1373.5 | 877 | 1186 | 2.39 |
| weighted | 2049 | 9409.5 | 2197.5 | 6842 | 1218 | 4.282 |
| weighted | 80003 | 315952 | 2921.5 | 270192.5 | 1211.5 | 108.147 |
| helper | 1 | 2507 | 2472 | 24 | — | 1.014 |
| helper | 2 | 2491 | 2469 | 29 | — | 1.009 |
| helper | 4 | 2505 | 2504 | 39 | — | 1 |
| helper | 8 | 2512 | 2439 | 58 | — | 1.03 |
| helper | 16 | 2546 | 2521 | 96 | — | 1.01 |
| helper | 32 | 2555 | 2529 | 173 | — | 1.01 |
| helper | 64 | 2525 | 2653 | 326 | — | 0.952 |
| helper | 128 | 2489 | 2846 | 632 | — | 0.875 |
| helper | 256 | 2538 | 2453 | 1245 | — | 1.035 |
| helper | 512 | 2511 | 2495 | 2471 | — | 1.006 |
| helper | 1024 | 2541 | 2507 | 4921 | — | 1.014 |
| helper | 2048 | 2613 | 2508 | 9821 | — | 1.042 |
| helper | 4096 | 2687 | 2568 | 19625 | — | 1.046 |
| helper | 8192 | 2900 | 2591 | 39227 | — | 1.119 |
| helper | 16384 | 3364 | 2702 | 78434 | — | 1.245 |
| helper | 32768 | 4189 | 2975 | 156854 | — | 1.408 |
| helper | 80000 | 6581 | 3995 | 387586 | — | 1.647 |
