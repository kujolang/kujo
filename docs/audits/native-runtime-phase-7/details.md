# Process controls and live memory

Primary comparisons use 100 pairs with equal path and first-slot assignments, after staging. Startup runs a minimal script. Check uses the primary probe source. The interval is a deterministic paired bootstrap for the median ratio. Tail controls compare identical copies of the earlier and later binary respectively. These shared runners do not isolate cold filesystem state.

| Platform | Action | VI ms | VII ms | Median ratio | Paired median | 95% interval | p95 ratio | A/A p95 | B/B p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-x86_64 | startup | 3.0653 | 2.8851 | 0.9412 | 0.9496 | 0.9132–0.9935 | 0.7809 | 0.973 | 0.935 |
| linux-x86_64 | check | 3.394 | 3.0846 | 0.9088 | 0.8931 | 0.8774–0.9375 | 0.9134 | 1.0093 | 0.9148 |
| linux-aarch64 | startup | 2.3967 | 2.3541 | 0.9822 | 0.9868 | 0.9744–0.9995 | 0.9916 | 1.0257 | 0.9465 |
| linux-aarch64 | check | 2.7817 | 2.4862 | 0.8938 | 0.9124 | 0.8968–0.927 | 0.9252 | 1.0108 | 0.9875 |
| macos-x86_64 | startup | 10.7502 | 10.4665 | 0.9736 | 0.9738 | 0.9625–0.9998 | 1.0162 | 1.0583 | 1.0339 |
| macos-x86_64 | check | 11.7391 | 10.9278 | 0.9309 | 0.9492 | 0.9382–0.961 | 0.9174 | 0.9006 | 1.0611 |
| macos-aarch64 | startup | 10.2941 | 10.4364 | 1.0138 | 1.0158 | 0.9675–1.067 | 0.9503 | 0.9599 | 1.1057 |
| macos-aarch64 | check | 10.9979 | 10.6034 | 0.9641 | 0.964 | 0.9051–1.01 | 0.9036 | 1.0009 | 0.9894 |
| windows-x86_64 | startup | 7.7384 | 7.5651 | 0.9776 | 0.9771 | 0.9725–0.9799 | 0.987 | 0.9678 | 1.0058 |
| windows-x86_64 | check | 8.4621 | 7.8237 | 0.9246 | 0.9168 | 0.9123–0.9195 | 0.9025 | 1.0075 | 0.9971 |

The last Intel comparison below uses Phase V in the baseline column. It was built and run independently of the VI control.

| Platform | Action | V ms | VII ms | Median ratio | Paired median | 95% interval | p95 ratio | A/A p95 | B/B p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| macos-x86_64 | startup | 10.5249 | 10.1834 | 0.9676 | 0.9695 | 0.9613–0.9755 | 0.9656 | 1.0349 | 1.0567 |
| macos-x86_64 | check | 11.4992 | 10.4694 | 0.9104 | 0.9116 | 0.9026–0.9184 | 0.9054 | 0.9871 | 1.0118 |

## First touch and retention

One staged affine process per row. All deltas in bytes. First touch compares call 1 with the ready handshake. Retention compares call 1000 with call 1. A dash means the OS or inspector did not supply that measurement. Memory categories can overlap.

| Target | Binary | Mode | Ready RSS | First Δ RSS | First Δ text | First Δ heap | First Δ stack | First Δ private commit | First Δ faults | Later Δ RSS |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| linux-x86_64 | control | vm | 25198592 | 262144 | 262144 | – | – | – | – | 8265728 |
| linux-x86_64 | candidate | auto-jit | 25190400 | 327680 | 196608 | – | – | – | – | 196608 |
| linux-x86_64 | candidate | vm | 25247744 | 393216 | 393216 | – | – | – | – | 8273920 |
| linux-x86_64 | control | auto-jit | 22933504 | 3702784 | 3670016 | – | – | – | – | 6922240 |
| linux-aarch64 | control | vm | 21377024 | 131072 | 131072 | – | – | – | – | 6713344 |
| linux-aarch64 | candidate | auto-jit | 21377024 | 196608 | 196608 | – | – | – | – | 0 |
| linux-aarch64 | candidate | vm | 21377024 | 131072 | 131072 | – | – | – | – | 6713344 |
| linux-aarch64 | control | auto-jit | 20783104 | 3047424 | 3014656 | – | – | – | – | 5533696 |
| macos-x86_64 | control | vm | 5156864 | 81920 | 81920 | 2688 | 0 | – | – | 65536 |
| macos-x86_64 | candidate | auto-jit | 5173248 | 86016 | 53248 | 336 | 0 | – | – | 28672 |
| macos-x86_64 | candidate | vm | 5160960 | 77824 | 77824 | 2688 | 0 | – | – | 94208 |
| macos-x86_64 | control | auto-jit | 5169152 | 1642496 | 1462272 | 8208 | 28672 | – | – | 65536 |
| macos-aarch64 | control | vm | 8290304 | 131072 | 131072 | 2688 | 0 | – | – | 0 |
| macos-aarch64 | candidate | auto-jit | 8077312 | 196608 | 147456 | 320 | 0 | – | – | 114688 |
| macos-aarch64 | candidate | vm | 7946240 | 147456 | 147456 | 2688 | 0 | – | – | 196608 |
| macos-aarch64 | control | auto-jit | 7979008 | 2310144 | 1900544 | 20464 | 16384 | – | – | 98304 |
| windows-x86_64 | control | vm | 8876032 | 221184 | – | – | – | 12288 | 54 | 0 |
| windows-x86_64 | candidate | auto-jit | 8884224 | 217088 | – | – | – | 8192 | 53 | 0 |
| windows-x86_64 | candidate | vm | 8855552 | 233472 | – | – | – | 24576 | 57 | 0 |
| windows-x86_64 | control | auto-jit | 8863744 | 1794048 | – | – | – | 118784 | 449 | 0 |

## Process peaks by matched workload

Median peak MiB across 11 fresh processes for each executable and mode. Savings subtract VII automatic from VI automatic. Gate uses exact VII medians before display rounding.

### linux-x86_64

| Workload | VI VM | VI auto | VII VM | VII auto | Saved bytes | VII extra bytes | Overhead % | Verdict |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| arithmetic | 32.3555 | 35.582 | 32.4023 | 24.6133 | 11501568 | -8167424 | -24.0386 | PASS |
| calls | 32.418 | 29.4414 | 32.3945 | 24.6406 | 5033984 | -8130560 | -23.9358 | PASS |
| dynamic | 35.3672 | 35.3438 | 35.6797 | 35.6328 | -303104 | -49152 | -0.1314 | PASS |
| fib | 32.4414 | 31.3398 | 32.3477 | 24.7852 | 6873088 | -7929856 | -23.3788 | PASS |
| fixed8 | 32.4023 | 29.3242 | 32.457 | 24.9375 | 4599808 | -7884800 | -23.1676 | PASS |
| invoice | 33.4219 | 33.2461 | 33.5938 | 33.4219 | -184320 | -180224 | -0.5116 | PASS |
| lucas | 32.3398 | 31.3711 | 32.3594 | 24.7656 | 6926336 | -7962624 | -23.4669 | PASS |
| short | 32.4531 | 35.1953 | 32.4688 | 31.3594 | 4022272 | -1163264 | -3.4167 | PASS |
| strided7 | 32.4063 | 27.4375 | 32.5 | 24.9102 | 2650112 | -7958528 | -23.3534 | PASS |
| tree | 32.457 | 31.0625 | 32.3633 | 24.6016 | 6774784 | -8138752 | -23.9831 | PASS |

### linux-aarch64

| Workload | VI VM | VI auto | VII VM | VII auto | Saved bytes | VII extra bytes | Overhead % | Verdict |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| arithmetic | 27.0781 | 30.0078 | 27.0859 | 20.8633 | 9588736 | -6524928 | -22.9738 | PASS |
| calls | 27.0859 | 25.0352 | 27.1016 | 20.9883 | 4243456 | -6410240 | -22.5569 | PASS |
| dynamic | 31.3984 | 31.3984 | 31.5156 | 31.5117 | -118784 | -4096 | -0.0124 | PASS |
| fib | 27.082 | 26.8086 | 27.0898 | 20.9805 | 6111232 | -6406144 | -22.5523 | PASS |
| fixed8 | 27.1016 | 24.9141 | 27.1016 | 20.8633 | 4247552 | -6541312 | -23.0182 | PASS |
| invoice | 29.3984 | 29.5 | 29.5156 | 29.5156 | -16384 | 0 | 0 | PASS |
| lucas | 27.0781 | 24.8086 | 27.0938 | 20.9883 | 4005888 | -6402048 | -22.5346 | PASS |
| short | 27.1016 | 29.5938 | 27.0859 | 25.9844 | 3784704 | -1155072 | -4.0669 | PASS |
| strided7 | 27.1055 | 24.9258 | 27.0938 | 20.8633 | 4259840 | -6533120 | -22.996 | PASS |
| tree | 27.1016 | 24.6836 | 27.1016 | 20.9844 | 3878912 | -6414336 | -22.5713 | PASS |

### macos-x86_64

| Workload | VI VM | VI auto | VII VM | VII auto | Saved bytes | VII extra bytes | Overhead % | Verdict |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| arithmetic | 5.4258 | 6.7148 | 5.3672 | 5.2852 | 1499136 | -86016 | -1.5284 | PASS |
| calls | 5.3828 | 6.7461 | 5.375 | 5.293 | 1523712 | -86016 | -1.5262 | PASS |
| dynamic | 7.6133 | 7.6094 | 7.582 | 7.582 | 28672 | 0 | 0 | PASS |
| fib | 5.4336 | 6.8984 | 5.418 | 5.3008 | 1675264 | -122880 | -2.1629 | PASS |
| fixed8 | 5.3867 | 6.7695 | 5.3633 | 5.3008 | 1540096 | -65536 | -1.1653 | PASS |
| invoice | 7.1328 | 7.125 | 7.1094 | 7.1055 | 20480 | -4096 | -0.0549 | PASS |
| lucas | 5.3906 | 6.957 | 5.3789 | 5.2969 | 1740800 | -86016 | -1.5251 | PASS |
| short | 5.3867 | 6.918 | 5.3672 | 5.4023 | 1589248 | 36864 | 0.655 | PASS |
| strided7 | 5.3945 | 6.8125 | 5.3633 | 5.3008 | 1585152 | -65536 | -1.1653 | PASS |
| tree | 5.3711 | 6.9531 | 5.3633 | 5.3008 | 1732608 | -65536 | -1.1653 | PASS |

### macos-aarch64

| Workload | VI VM | VI auto | VII VM | VII auto | Saved bytes | VII extra bytes | Overhead % | Verdict |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| arithmetic | 8.3281 | 9.8906 | 8.25 | 8.125 | 1851392 | -131072 | -1.5152 | PASS |
| calls | 8.1875 | 9.9375 | 8.125 | 8.0938 | 1933312 | -32768 | -0.3846 | PASS |
| dynamic | 10.5781 | 10.5781 | 10.4844 | 10.4844 | 98304 | 0 | 0 | PASS |
| fib | 8.3125 | 10.0625 | 8.2656 | 8.1406 | 2015232 | -131072 | -1.5123 | PASS |
| fixed8 | 8.1719 | 9.9063 | 8.2344 | 8.1719 | 1818624 | -65536 | -0.759 | PASS |
| invoice | 10.1094 | 10.1094 | 10.0313 | 10.0313 | 81920 | 0 | 0 | PASS |
| lucas | 8.375 | 10.1406 | 8.3125 | 8.1406 | 2097152 | -180224 | -2.0677 | PASS |
| short | 8.4375 | 10.0938 | 8.375 | 8.3906 | 1785856 | 16384 | 0.1866 | PASS |
| strided7 | 8.2969 | 9.9375 | 8.2344 | 8.1719 | 1851392 | -65536 | -0.759 | PASS |
| tree | 8.3125 | 10.0625 | 8.125 | 8.125 | 2031616 | 0 | 0 | PASS |

### windows-x86_64

| Workload | VI VM | VI auto | VII VM | VII auto | Saved bytes | VII extra bytes | Overhead % | Verdict |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| arithmetic | 10.3789 | 11.7852 | 9.3438 | 9.3398 | 2564096 | -4096 | -0.0418 | PASS |
| calls | 10.375 | 11.8359 | 9.3477 | 9.3633 | 2592768 | 16384 | 0.1672 | PASS |
| dynamic | 13.25 | 13.2461 | 12.0703 | 12.207 | 1089536 | 143360 | 1.1327 | PASS |
| fib | 10.3945 | 11.8906 | 9.3711 | 9.3711 | 2641920 | 0 | 0 | PASS |
| fixed8 | 10.3438 | 11.8477 | 9.3398 | 9.3828 | 2584576 | 45056 | 0.4601 | PASS |
| invoice | 12.3125 | 12.293 | 11.1445 | 11.1563 | 1191936 | 12288 | 0.1052 | PASS |
| lucas | 10.3867 | 11.9375 | 9.3633 | 9.3672 | 2695168 | 4096 | 0.0417 | PASS |
| short | 10.4297 | 11.9023 | 9.4219 | 9.4453 | 2576384 | 24576 | 0.2488 | PASS |
| strided7 | 10.3633 | 11.875 | 9.3555 | 9.3867 | 2609152 | 32768 | 0.334 | PASS |
| tree | 10.3828 | 11.8906 | 9.3555 | 9.3633 | 2650112 | 8192 | 0.0835 | PASS |
