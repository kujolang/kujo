# Production qualification

Both campaigns used stock release settings with the native-default feature.
The [first](50710768762.md) and [repeat](50710772695.md) workload tables
include the ten primary workloads, sequential Clang and comparable composed
C controls where available. The following tables use the corresponding
raw [host records](production/). Ratios divide trial elapsed time by control.
Previous refers to Phase XII. Main refers to 1a454bd7. Intervals are paired bounds from the committed verifier.

## [Run 50710768762](https://github.com/kujolang/kujo/actions/runs/50710768762)

### Warm recovery in microseconds

| Host | Work | Historical main | XII | Trial | Trial / main interval | Trial / XII interval | First / main |
|---|---|---:|---:|---:|---|---|---:|
| linux-aarch64 | fixed8 | 86.063 | 86.187 | 71.102 | 0.824–0.827 | 0.824–0.826 | 0.807 |
| linux-x86_64 | compact | 52.033 | 6.561 | 6.524 | 0.124–0.126 | 0.988–1.002 | 1.062 |
| linux-x86_64 | fixed8 | 171.404 | 74.244 | 74.353 | 0.433–0.435 | 1–1.004 | 0.469 |
| linux-x86_64 | sparse | 207.516 | 15.577 | 15.546 | 0.074–0.076 | 0.992–1.005 | 0.925 |
| linux-x86_64 | wide | 432.222 | 26.806 | 26.702 | 0.061–0.063 | 0.992–1.004 | 0.863 |
| macos-aarch64 | fixed8 | 98.396 | 98.312 | 68.479 | 0.694–0.712 | 0.693–0.706 | 0.723 |
| macos-x86_64 | dynamic | 18.831 | 9.542 | 9.437 | 0.462–0.505 | 0.935–1.08 | 0.954 |
| macos-x86_64 | fixed8 | 119.084 | 137.788 | 113.258 | 0.945–0.952 | 0.818–0.823 | 0.962 |
| windows-x86_64 | fixed8 | 113.5 | 114.8 | 121.7 | 1.065–1.084 | 1.058–1.061 | 1.083 |
| windows-x86_64 | tree | 22.5 | 8.7 | 8.7 | 0.382–0.388 | 0.988–1 | 0.835 |

### Peak memory and stability

| Host | Primary | Apps | Generated VM bytes | Generated auto bytes | Excess | Upper | Mixed soak iterations | RSS growth bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-aarch64 | 10 | 3 | 12242944.0 | 14340096.0 | 17.13% | 17.17% | 51555117 | 0.0 |
| linux-x86_64 | 10 | 2 | 14770176.0 | 17356800.0 | 17.51% | 18.49% | 43704983 | 0.0 |
| macos-aarch64 | 10 | 1 | 6496256.0 | 8077312.0 | 24.34% | 24.49% | 48202904 | 16384.0 |
| macos-x86_64 | 10 | 1 | 4214784.0 | 5128192.0 | 21.67% | 21.67% | 33327209 | 4096.0 |
| windows-x86_64 | 10 | 3 | 9191424.0 | 10076160.0 | 9.63% | 9.76% | 43165907 | 0.0 |

### Startup against Phase XII and cost breakdown

| Host | XII ms | Trial ms | Paired interval | p95 ratio | Frontend ratio | First output ratio | Instrumented compiler µs | Native call µs |
|---|---:|---:|---|---:|---:|---:|---:|---:|
| linux-aarch64 | 15.848 | 15.885 | 0.997–1.004 | 0.983 | 1.035 | 1 | 7142.627 | 14.578 |
| linux-x86_64 | 20.376 | 20.386 | 0.992–1.003 | 1.011 | 1.073 | 0.991 | 230.23 | 7.803 |
| macos-aarch64 | 6.063 | 6.067 | 0.992–1.017 | 1.034 | 1.006 | 1.015 | 302.855 | 31.334 |
| macos-x86_64 | 9.005 | 8.995 | 0.992–1.011 | 0.988 | 0.938 | 0.995 | 532.507 | 23.15 |
| windows-x86_64 | 11.996 | 12.052 | 0.997–1.006 | 0.991 | 1.241 | 0.999 | 598.4 | 25.1 |

## [Run 50710772695](https://github.com/kujolang/kujo/actions/runs/50710772695)

### Warm recovery in microseconds

| Host | Work | Historical main | XII | Trial | Trial / main interval | Trial / XII interval | First / main |
|---|---|---:|---:|---:|---|---|---:|
| linux-aarch64 | fixed8 | 112.996 | 112.972 | 87.283 | 0.768–0.773 | 0.77–0.773 | 0.76 |
| linux-x86_64 | compact | 58.264 | 14.087 | 14.247 | 0.242–0.247 | 1.006–1.022 | 1.194 |
| linux-x86_64 | fixed8 | 118.401 | 116.718 | 112.745 | 0.951–0.954 | 0.965–0.968 | 0.922 |
| linux-x86_64 | sparse | 223.728 | 38.948 | 40.19 | 0.178–0.184 | 1.028–1.036 | 1.057 |
| linux-x86_64 | wide | 437.287 | 72.09 | 74.67 | 0.17–0.173 | 1.034–1.038 | 1.043 |
| macos-aarch64 | fixed8 | 98.166 | 98.125 | 67.625 | 0.688–0.704 | 0.68–0.702 | 0.726 |
| macos-x86_64 | dynamic | 19.603 | 9.695 | 9.63 | 0.477–0.508 | 0.959–1.065 | 0.983 |
| macos-x86_64 | fixed8 | 119.063 | 137.752 | 112.716 | 0.94–0.951 | 0.813–0.822 | 0.953 |
| windows-x86_64 | fixed8 | 97.35 | 102.4 | 102.2 | 1.007–1.07 | 0.961–1.027 | 1.087 |
| windows-x86_64 | tree | 17.6 | 6.6 | 6.6 | 0.375–0.379 | 1–1.015 | 0.863 |

### Peak memory and stability

| Host | Primary | Apps | Generated VM bytes | Generated auto bytes | Excess | Upper | Mixed soak iterations | RSS growth bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-aarch64 | 10 | 3 | 12242944.0 | 14340096.0 | 17.13% | 17.13% | 49040490 | 0.0 |
| linux-x86_64 | 10 | 3 | 14802944.0 | 17301504.0 | 16.88% | 27.92% | 36578809 | 0.0 |
| macos-aarch64 | 10 | 1 | 6504448.0 | 8077312.0 | 24.18% | 24.49% | 46458868 | 0.0 |
| macos-x86_64 | 10 | 2 | 4218880.0 | 5132288.0 | 21.65% | 21.65% | 28567302 | 0.0 |
| windows-x86_64 | 10 | 3 | 9195520.0 | 10082304.0 | 9.64% | 9.76% | 51673942 | 0.0 |

### Startup against Phase XII and cost breakdown

| Host | XII ms | Trial ms | Paired interval | p95 ratio | Frontend ratio | First output ratio | Instrumented compiler µs | Native call µs |
|---|---:|---:|---|---:|---:|---:|---:|---:|
| linux-aarch64 | 23.168 | 23.168 | 0.997–1.013 | 1.006 | 1.001 | 0.999 | 6341.315 | 20.493 |
| linux-x86_64 | 31.78 | 31.707 | 0.993–1.001 | 1 | 1.025 | 1.013 | 351.58 | 25.448 |
| macos-aarch64 | 8.306 | 7.97 | 0.944–1.019 | 0.945 | 0.803 | 1.004 | 182.376 | 28.855 |
| macos-x86_64 | 12.311 | 12.548 | 0.976–1.022 | 0.941 | 0.95 | 1.002 | 660.32 | 29.242 |
| windows-x86_64 | 9.337 | 9.317 | 0.994–1.005 | 1.035 | 1.195 | 0.999 | 454.3 | 22.2 |
