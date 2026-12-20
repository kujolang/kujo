# Production qualification

Both campaigns used stock release settings with the native-default feature.
The [first](50661646857.md) and [repeat](50663180523.md) workload tables
include the ten primary workloads, sequential Clang and comparable composed
C controls where available. The following tables use the corresponding
raw [host records](production/). Ratios divide trial elapsed time by control.
Intervals are paired bounds from the committed verifier.

## [Run 50661646857](https://github.com/kujolang/kujo/actions/runs/50661646857)

### Warm recovery in microseconds

| Host | Work | Main | XI | XII | XII / main interval | XII / XI interval | First / main |
|---|---|---:|---:|---:|---|---|---:|
| linux-x86_64 | compact | 58.314 | 60.658 | 14.066 | 0.238–0.242 | 0.23–0.233 | 1.183 |
| linux-x86_64 | sparse | 224.249 | 232.259 | 39.013 | 0.174–0.179 | 0.164–0.171 | 1.051 |
| linux-x86_64 | wide | 435.834 | 459.393 | 72.1 | 0.165–0.166 | 0.156–0.158 | 1.006 |
| macos-x86_64 | dynamic | 18.746 | 21.246 | 9.633 | 0.496–0.515 | 0.426–0.456 | 0.969 |
| windows-x86_64 | tree | 11.2 | 14.8 | 5.7 | 0.504–0.514 | 0.383–0.389 | 0.927 |

### Peak memory and stability

| Host | Primary | Apps | Generated VM bytes | Generated auto bytes | Excess | Upper | Mixed soak iterations | RSS growth bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-aarch64 | 10 | 2 | 12111872.0 | 14602240.0 | 20.56% | 20.56% | 48908245 | 0.0 |
| linux-x86_64 | 10 | 3 | 14716928.0 | 17252352.0 | 17.23% | 17.7% | 36526494 | 0.0 |
| macos-aarch64 | 10 | 1 | 6488064.0 | 8044544.0 | 23.99% | 23.99% | 47479203 | 0.0 |
| macos-x86_64 | 10 | 1 | 4169728.0 | 5070848.0 | 21.61% | 21.61% | 31046585 | 4096.0 |
| windows-x86_64 | 10 | 3 | 9191424.0 | 10080256.0 | 9.67% | 9.72% | 90136389 | 0.0 |

### Startup against XI and cost breakdown

| Host | XI ms | XII ms | Paired interval | p95 ratio | Frontend ratio | First output ratio | Instrumented compiler µs | Native call µs |
|---|---:|---:|---|---:|---:|---:|---:|---:|
| linux-aarch64 | 23.506 | 23.621 | 0.995–1.012 | 1.005 | 1.017 | 0.996 | 6591.904 | 21.109 |
| linux-x86_64 | 32.43 | 32.813 | 1.007–1.015 | 1.019 | 1.002 | 1.009 | 350.292 | 25.473 |
| macos-aarch64 | 6.739 | 6.77 | 0.992–1.046 | 1.078 | 0.977 | 0.949 | 270.083 | 30.313 |
| macos-x86_64 | 9.677 | 9.692 | 0.99–1.008 | 1.002 | 0.913 | 1.001 | 630.339 | 25.035 |
| windows-x86_64 | 9.163 | 9.178 | 0.996–1.012 | 0.996 | 1.198 | 0.998 | 593.35 | 11.55 |

## [Run 50663180523](https://github.com/kujolang/kujo/actions/runs/50663180523)

### Warm recovery in microseconds

| Host | Work | Main | XI | XII | XII / main interval | XII / XI interval | First / main |
|---|---|---:|---:|---:|---|---|---:|
| linux-x86_64 | compact | 58.275 | 61.075 | 14.062 | 0.238–0.242 | 0.227–0.232 | 1.17 |
| linux-x86_64 | sparse | 225.029 | 234.181 | 39.028 | 0.173–0.178 | 0.165–0.17 | 1.061 |
| linux-x86_64 | wide | 436.853 | 461.299 | 72.096 | 0.165–0.167 | 0.156–0.159 | 1.011 |
| macos-x86_64 | dynamic | 18.9 | 21.318 | 9.544 | 0.471–0.505 | 0.418–0.45 | 0.96 |
| windows-x86_64 | tree | 22.6 | 22.3 | 9 | 0.392–0.4 | 0.396–0.404 | 0.832 |

### Peak memory and stability

| Host | Primary | Apps | Generated VM bytes | Generated auto bytes | Excess | Upper | Mixed soak iterations | RSS growth bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-aarch64 | 10 | 2 | 12111872.0 | 14602240.0 | 20.56% | 20.62% | 48957801 | 0.0 |
| linux-x86_64 | 10 | 3 | 14653440.0 | 17248256.0 | 17.71% | 18.64% | 36558996 | 0.0 |
| macos-aarch64 | 10 | 1 | 6488064.0 | 8044544.0 | 23.99% | 23.99% | 47951664 | 0.0 |
| macos-x86_64 | 10 | 1 | 4169728.0 | 5070848.0 | 21.61% | 21.61% | 31898383 | 0.0 |
| windows-x86_64 | 10 | 3 | 9203712.0 | 10086400.0 | 9.59% | 9.71% | 42540328 | 0.0 |

### Startup against XI and cost breakdown

| Host | XI ms | XII ms | Paired interval | p95 ratio | Frontend ratio | First output ratio | Instrumented compiler µs | Native call µs |
|---|---:|---:|---|---:|---:|---:|---:|---:|
| linux-aarch64 | 22.756 | 22.8 | 0.998–1.007 | 1.003 | 0.992 | 1.004 | 6918.465 | 21.159 |
| linux-x86_64 | 32.759 | 33.013 | 1–1.008 | 0.984 | 1.017 | 1.015 | 403.16 | 25.638 |
| macos-aarch64 | 7.444 | 7.774 | 0.981–1.113 | 0.988 | 0.583 | 0.98 | 285.416 | 35.583 |
| macos-x86_64 | 9.72 | 9.718 | 0.989–1.013 | 1.079 | 0.943 | 1.006 | 532.251 | 23.672 |
| windows-x86_64 | 13.893 | 13.804 | 0.991–1.004 | 1.004 | 1.19 | 1.002 | 570.5 | 26.3 |

## Interpretation

Each campaign passed 50/50 primary comparisons, 10/15 application shapes
and 1/5 generated-code comparisons. Each host has ten primary and three
application cases. A generated pass requires the measured compiler,
finalization and native return plus both peak point and upper bound below
1.15. Only Windows cleared that test. These are same-binary VM and
automatic comparisons. The columns do not estimate savings against
another host. The first Intel soak grew 4 KiB. The other nine half-hour
soaks showed zero growth by the verifier's window metric. This does not
exclude leaks outside the exercise or measure retained heap directly.

Both campaigns recovered the three disputed warm paths. XI's historical
Windows loss did not reproduce in the second control pair. The repeat
also flagged Intel fixed8 (119147 → 137922 ns versus main, +15.8%).
The first campaign did not flag it. The wider ring lowering starts at
32 slots and does not explain an eight-slot change.

Launch ratios use 100 pairs per condition. The Intel repeat had similar
median startup but p95 went from 11.328 to 12.218 ms. Apple Silicon missed
p95 in the first run and median and interval in the repeat. Neither
platform qualifies. Frontend and first-output ratios use the main
control from results.json. The repeat Windows frontend took 298.4 µs
versus 250.7 µs and needs review. The separate stage timer includes a
6.918 ms Linux ARM compilation observation. No matched XI internal timer
was recorded. Short calls crossed over at one invocation on all five
repeat hosts. Dynamic scatter crossed at 64 on Apple Silicon and had no
reported sustained crossover on the other four. Null is not zero.

In the [Linux application run](https://github.com/kujolang/kujo/actions/runs/50661087309),
automatic elapsed ratios across shapes ranged from 0.996 to 1.006 for
keyed counts, 0.980 to 1.004 for UTF-8 scans and 0.995 to 0.997 for JSON.
SSG build medians over 11 processes were 228.155 and 227.750 ms. Treat
these differences as inconclusive. The repeated log gains coexist with
slower cold traversal. Strict replay is a correctness check only.

## Intel fixed array follow-up

Two more 36-block comparisons on shared Intel hardware used release builds
of 1a454bd7, 787211ca and a7d2dcaa. All three consumed the same arguments
and returned 2610400548. The order rotated and reversed. Run the Phase XII
recovery and comparison drivers with the selector `fixed8`.

| Block | Main µs | XI µs | XII µs | XII / main interval | XII / XI interval |
|---|---:|---:|---:|---|---|
| [1](engineering/intel-fixed-1.json) | 219.626 | 235.022 | 234.909 | 1.046–1.086 | 0.975–1.005 |
| [2](engineering/intel-fixed-2.json) | 212.075 | 225.447 | 227.387 | 0.967–1.079 | 0.997–1.029 |

Both intervals against XI include parity. The main gap warrants further
review and predates XII in these controls. Other local compilation activity
and throttling preclude certification. The cyclic worker source is unchanged
from XI. Its wide-path branch is skipped for eight slots, though code layout
can still vary. No causal attribution to that branch is established.
