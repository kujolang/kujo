# Standard Kujo release binary on Linux x64

The [package job](https://github.com/kujolang/kujo/actions/runs/51606779720)
built Kujo from main at `aa321eda` with only harness and CI changes at
`c1374af9`. It used Ubuntu 22.04, rustc 1.101.0 and
`cargo build --release --locked`. The default executable was archived,
extracted, compared with the build output and checked with all five help
commands. This is an unreleased candidate. The version string still says
1.11.0. The published 1.11.0 lacks the three new utilities.

All runners verified the same 51,121,112-byte executable before timing.
Its SHA-256 is `b744f7a8ceaf69f9dbd3cb73fc45288c8b0bde3342a39179618704fc8e38ad2c`.

[Run 1](https://github.com/kujolang/kujo/actions/runs/51611138370)
and [runs 2 and 3](https://github.com/kujolang/kujo/actions/runs/51611842087)
used separate GitHub-hosted runners. They ran the extracted executable
and all reference programs together in an Ubuntu 26.04 container with
network disabled. See the [methods and workload definitions](../README.md).
The optimized Rig snapshots used different hardware and packaging, so the
difference between scores cannot be attributed to the binary layout alone.

The originals were GNU du 9.7, GNU Awk 5.3.2, jq 1.8.1, GNU find 4.10.0
and GNU grep 3.12. Blood versions were bdu 0.1.3, bawk 0.1.3, bjq 0.1.2,
bfd 0.1.5 and bgrep 0.1.9. Each run checked output equality before timing.
Each input size and output destination counts as one case. Times include
startup. Wins require a strictly lower median rounded to microseconds,
matching the chart convention. Ratios above 1 favor Kujo. Geometric means
weight every case and runner equally. Small margins can vary by host.

Runs 1 and 3 reported AMD EPYC 9V45. Run 2 reported AMD EPYC 7763.
Each runner exposed four logical CPUs.

## Results across three runs

| Tool | Wins vs original | Speed vs original | Wins vs Blood | Speed vs Blood | Beat both |
|---|---:|---:|---:|---:|---:|
| du | 24/36 | 1.26× | 20/36 | 0.89× | 8/36 |
| awk | 36/36 | 2.14× | 19/36 | 1.25× | 19/36 |
| jq | 36/36 | 5.18× | 36/36 | 1.16× | 36/36 |
| find | 18/36 | 1.33× | 24/36 | 1.02× | 18/36 |
| grep | 6/36 | 0.84× | 36/36 | 1.21× | 6/36 |
| utilities | 96/108 | 2.41× | 75/108 | 1.09× | 63/108 |
| search | 24/72 | 1.06× | 60/72 | 1.11× | 24/72 |
| all | 120/180 | 1.73× | 135/180 | 1.10× | 87/180 |

## Wins against both on each runner

| Tool | Run 1 | Run 2 | Run 3 | Same cases won every time |
|---|---:|---:|---:|---:|
| du | 4/12 | 0/12 | 4/12 | 0/12 |
| awk | 7/12 | 6/12 | 6/12 | 6/12 |
| jq | 12/12 | 12/12 | 12/12 | 12/12 |
| find | 6/12 | 6/12 | 6/12 | 6/12 |
| grep | 2/12 | 2/12 | 2/12 | 2/12 |
| utilities | 23/36 | 18/36 | 22/36 | 18/36 |
| search | 8/24 | 8/24 | 8/24 | 8/24 |
| all | 31/60 | 26/60 | 30/60 | 26/60 |

## Case medians in microseconds

Each cell lists **original / Blood / Kujo**. Bold marks the fastest rounded time.

| Case | Size | Sink | Run 1 | Run 2 | Run 3 |
|---|---:|---|---:|---:|---:|
| du summary | 1 | null | **272** / 394 / 376 | **737** / 1133 / 1098 | **252** / 375 / 352 |
| du summary | 1 | file | **270** / 409 / 379 | **759** / 1155 / 1093 | **251** / 377 / 356 |
| du directories | 1 | null | **260** / 385 / 369 | **763** / 1135 / 1101 | **248** / 365 / 350 |
| du directories | 1 | file | **258** / 386 / 365 | **751** / 1129 / 1083 | **252** / 370 / 356 |
| awk filter | 1 | null | 524 / **335** / 359 | 1481 / **973** / 1027 | 502 / **318** / 331 |
| awk filter | 1 | file | 527 / 352 / **345** | 1491 / **986** / 1033 | 509 / **326** / 345 |
| awk group | 1 | null | 521 / **339** / 359 | 1489 / **997** / 1051 | 503 / **334** / 352 |
| awk group | 1 | file | 523 / **350** / 359 | 1514 / **1008** / 1051 | 510 / **342** / 345 |
| jq extract | 1 | null | 912 / 385 / **346** | 2185 / 1114 / **1014** | 912 / 380 / **348** |
| jq extract | 1 | file | 934 / 388 / **356** | 2194 / 1147 / **1048** | 913 / 382 / **353** |
| jq construct | 1 | null | 920 / 382 / **359** | 2199 / 1133 / **1040** | 917 / 385 / **352** |
| jq construct | 1 | file | 928 / 394 / **358** | 2196 / 1134 / **1044** | 922 / 392 / **352** |
| du summary | 1000 | null | 1224 / 931 / **888** | 4693 / **2957** / 3117 | 1219 / 1017 / **971** |
| du summary | 1000 | file | 1236 / 937 / **888** | 4687 / **2980** / 3124 | 1205 / 921 / **886** |
| du directories | 1000 | null | 1217 / 925 / **878** | 4701 / **2959** / 3102 | 1201 / 910 / **863** |
| du directories | 1000 | file | 1249 / 939 / **893** | 4772 / **2975** / 3131 | 1217 / 923 / **877** |
| awk filter | 1000 | null | 627 / 393 / **365** | 1739 / 1099 / **1061** | 608 / 380 / **354** |
| awk filter | 1000 | file | 622 / 400 / **362** | 1761 / 1099 / **1071** | 616 / 387 / **360** |
| awk group | 1000 | null | 633 / **407** / 416 | 1832 / **1158** / 1207 | 644 / **411** / 420 |
| awk group | 1000 | file | 670 / **433** / **433** | 1847 / **1159** / 1235 | 647 / **418** / 419 |
| jq extract | 1000 | null | 1485 / 443 / **390** | 3398 / 1243 / **1098** | 1456 / 440 / **377** |
| jq extract | 1000 | file | 1460 / 434 / **392** | 3422 / 1269 / **1103** | 1468 / 443 / **391** |
| jq construct | 1000 | null | 1923 / 464 / **404** | 4266 / 1299 / **1150** | 1922 / 465 / **403** |
| jq construct | 1000 | file | 1949 / 482 / **415** | 4294 / 1342 / **1171** | 1933 / 475 / **411** |
| du summary | 100000 | null | 195042 / **63316** / 98619 | 449908 / **152893** / 218446 | 187183 / **60792** / 92670 |
| du summary | 100000 | file | 195194 / **63375** / 98926 | 450855 / **153179** / 218507 | 187222 / **60896** / 93009 |
| du directories | 100000 | null | 196378 / **63569** / 98364 | 451747 / **153023** / 218675 | 186902 / **60976** / 92519 |
| du directories | 100000 | file | 198375 / **64432** / 99867 | 455864 / **152809** / 218921 | 187166 / **60800** / 92368 |
| awk filter | 100000 | null | 11784 / 7080 / **2046** | 25742 / 10909 / **4533** | 11413 / 5982 / **1899** |
| awk filter | 100000 | file | 11958 / 7217 / **2185** | 26118 / 11192 / **4812** | 11593 / 6070 / **2014** |
| awk group | 100000 | null | 13979 / 6839 / **4685** | 35351 / 13828 / **10894** | 13463 / 6630 / **4451** |
| awk group | 100000 | file | 14002 / 6886 / **4732** | 35379 / 13820 / **10913** | 13714 / 6748 / **4554** |
| jq extract | 100000 | null | 58289 / 5623 / **4331** | 126342 / 11120 / **10359** | 58034 / 5090 / **3845** |
| jq extract | 100000 | file | 59114 / 5752 / **4454** | 126210 / 11599 / **10930** | 57990 / 5212 / **3959** |
| jq construct | 100000 | null | 103437 / 8366 / **6246** | 209370 / 16425 / **14073** | 102328 / 7728 / **5477** |
| jq construct | 100000 | file | 103890 / 8709 / **6561** | 212168 / 18137 / **15861** | 103211 / 8156 / **5973** |
| find all | 1 | null | **381** / 451 / 426 | **1110** / 1294 / 1225 | **384** / 462 / 422 |
| find all | 1 | file | **389** / 466 / 422 | **1118** / 1301 / 1243 | **392** / 460 / 427 |
| find alias | 1 | null | **383** / 440 / 625 | **1129** / 1266 / 1715 | **392** / 432 / 621 |
| find alias | 1 | file | **393** / 432 / 622 | **1135** / 1263 / 1715 | **394** / 437 / 624 |
| grep dense | 1 | null | **282** / 445 / 382 | **850** / 1378 / 1192 | **279** / 443 / 382 |
| grep dense | 1 | file | **287** / 450 / 393 | **864** / 1391 / 1196 | **283** / 444 / 398 |
| grep sparse | 1 | null | **283** / 445 / 391 | **852** / 1372 / 1178 | **280** / 440 / 381 |
| grep sparse | 1 | file | **300** / 471 / 410 | **873** / 1379 / 1194 | **291** / 455 / 389 |
| find all | 1000 | null | 633 / 698 / **602** | 1875 / 1972 / **1747** | 638 / 703 / **600** |
| find all | 1000 | file | 645 / 724 / **611** | 1911 / 2033 / **1746** | 630 / 711 / **601** |
| find alias | 1000 | null | **631** / 671 / 802 | **1876** / **1876** / 2196 | **628** / 655 / 804 |
| find alias | 1000 | file | **638** / 678 / 795 | **1878** / 1925 / 2220 | **639** / 675 / 809 |
| grep dense | 1000 | null | **294** / 477 / 403 | **877** / 1452 / 1232 | **314** / 508 / 415 |
| grep dense | 1000 | file | **333** / 493 / 416 | **985** / 1487 / 1265 | **327** / 498 / 413 |
| grep sparse | 1000 | null | **288** / 453 / 391 | **875** / 1411 / 1200 | **290** / 455 / 388 |
| grep sparse | 1000 | file | **313** / 459 / 393 | **922** / 1412 / 1215 | **317** / 463 / 402 |
| find all | 100000 | null | 25644 / 10246 / **7583** | 75119 / 26587 / **20720** | 24126 / 9579 / **7003** |
| find all | 100000 | file | 24971 / 9993 / **7343** | 77387 / 27152 / **21461** | 24578 / 9744 / **7179** |
| find alias | 100000 | null | 24408 / 8560 / **7742** | 75128 / 25307 / **23570** | 23946 / 8373 / **7588** |
| find alias | 100000 | file | 24344 / 8648 / **7748** | 74591 / 23679 / **21844** | 23994 / 8415 / **7612** |
| grep dense | 100000 | null | **315** / 1910 / 1121 | **910** / 4313 / 2703 | **303** / 1894 / 1107 |
| grep dense | 100000 | file | 3623 / 2704 / **1859** | 10765 / 7086 / **6242** | 3559 / 2564 / **1819** |
| grep sparse | 100000 | null | **313** / 679 / 597 | **908** / 1959 / 1643 | **301** / 651 / 562 |
| grep sparse | 100000 | file | 3176 / 719 / **628** | 5099 / 1973 / **1663** | 2937 / 665 / **570** |

The archive did not reproduce the 36/36 optimized snapshot. At 100,000
inputs, awk and jq beat both alternatives throughout. For du, Blood won
all 12 large-tree comparisons while GNU won the smallest ones. Small awk
cases were sensitive to startup. In run 1, grouping 1,000 rows to a file
took 432.634 µs for Kujo and 433.144 µs for Blood, a tie at chart precision.

For search, find won all large cases and grep won both large file-output
cases on every runner. GNU grep won when writing to /dev/null and on the
smaller cases. These synthetic cases do not establish general superiority.

## Evidence

Each run directory includes runs.csv and search-runs.csv with nanoseconds
for each launch, plus summary.csv and search.csv with medians, p95 and
separate peak RSS samples. There are 12,960 timed invocations across the
three programs per case, 60 cases, 24 rounds and three runs. All 12 files
matched their job checksums. All median and p95 columns were recomputed
from the raw samples. See [the measurement code](../compare.rs).
