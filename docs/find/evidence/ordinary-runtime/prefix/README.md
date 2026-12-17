# Native Find startup and regex qualification

The ordinary release build at e9bb85d0 won **294 of 336** comparisons.
The same-host 95521e8a control won 292. All strict qualification runs
failed only at the speed gate. All timed workloads passed output checks.

| Trial | kujo find warm | cold | fd warm | cold | Total | Paired control |
|---|---:|---:|---:|---:|---:|---:|
| [CPU clock, 5e6d2df2](https://github.com/kujolang/kujo/actions/runs/49973336572) | 83/88 | 47/80 | 86/88 | 54/80 | 270 | 275 |
| [Monotonic, 95521e8a](https://github.com/kujolang/kujo/actions/runs/49981944844) | 87/88 | 53/80 | 87/88 | 64/80 | 291 | 273 |
| [Repeat, 973afecf](https://github.com/kujolang/kujo/actions/runs/49993507233) | 85/88 | 58/80 | 87/88 | 68/80 | 298 | 296 |
| [Timer layout, e9bb85d0](https://github.com/kujolang/kujo/actions/runs/50006302012) | 87/88 | 56/80 | 87/88 | 64/80 | 294 | 292 |

The first monotonic build won 84/168 integrated and 102/168 standalone head-to-head
against control. The integrated median paired difference was +0.0006 ms
overall, +0.0107 ms warm and −0.1062 ms cold. Standalone differences were
−0.0436, −0.0008 and −0.5102 ms, respectively. Different hosts ran the
trials. Their score difference cannot isolate the timer change. The
previous retained candidate's original 292 wins included 23 wins now lost,
while 22 previous losses flipped to wins.

## Final layout

The first three trials used f51bfcbc as control. The last compared
the timer layout to 95521e8a. Each ran on a separate hosted runner.

The final layout reduced integrated cached executable pages from 363
to 361 on source default and 431 to 428 on generated default at eight
workers. Standalone counts increased from 301 to 302 and 350 to 352.
Both commands beat their controls on both of those cold searches. The
layout is retained for those improvements and two additional wins overall.
Integrated won 143 versus 138 for control. Standalone won 151 versus
154. Compared directly with control, integrated was faster on 89/168
and standalone on 76/168. Median paired changes were −0.0049 ms and
+0.0163 ms respectively. The tradeoff needs replication.

## Independent repeat

[973afecf](https://github.com/kujolang/kujo/actions/runs/49993507233) used
the production sources of 95521e8a and the same f51bfcbc paired control.
It won 298/336 against 296/336 for control. Integrated won 85 warm and
58 cold comparisons. Standalone won 87 warm and 68 cold. Head-to-head
with control, the two commands were faster on 95 and 105 rows respectively.

The new post-timing traces show 30 directory reads for all three tools
on source default at eight workers. Neither Kujo command launched peers
while Blood launched seven. On generated default, all three launched
seven and made 314 reads. Cached executable pages were 363, 301 and 427
on source and 431, 350 and 427 on generated, in order of integrated,
standalone and Blood. No runtime interior pages were present. The
integrated default searches lost by 1.705 and 1.932 ms respectively.
On the cold single-worker kernel regex, integrated won but standalone
lost by 2.530 ms. Full sample ranges appear in the history report.

## What the engine does

Both commands use the shared ignore walker. On Linux a small root where
most records do not queue directories now uses only queue and record
budgets for starting workers. A directory-heavy root can still release
peers after 150 µs elapsed. Elapsed time includes CPU work. Cold traced
unrestricted source runs used 30 directory reads and zero worker launches
instead of seven launches. Tracing can affect scheduling. The separate
parallel page probe cached 297 versus 459 executable pages integrated
and 204 versus 352 standalone. These probes do not measure default rules.

Simple end-anchored regexes use contiguous ASCII masks, with explicit
UTF-8 handling for long s and the Kelvin sign. More complex syntax keeps
the general path. The synthetic one-worker source regex probe requested
84,237 bytes in 68 allocations versus 84,524 in 69. Both trials beat Blood
on the cold single-worker kernel regex row, which had lost six runs in a
row. The 95521e8a medians were 868.255 and 873.645 ms versus 878.786 ms.

## Remaining work

The [ten-run history](history.md) shows all 42 latest losses, including
40 cold cases. Six had every candidate sample slower than every Blood
sample. Overlap does not waive any loss. Both integrated cold default
rows below lost ten times. The other two rows account for both warm losses.

| Case | kujo find ms | fd ms | Blood ms |
|---|---:|---:|---:|
| Source cold default, eight workers | 14.256 | 13.326 | 12.853 |
| Generated cold default, eight workers | 18.648 | 17.765 | 17.815 |
| Source warm default, one worker | 1.080 | 1.064 | 1.064 |
| Million warm unrestricted, eight workers | 219.140 | 221.300 | 219.737 |

Printed values are rounded. Full precision decides the gate. The last
row needs a fixed-host repeat. Standalone samples were 103.705, 227.023
and 221.300 ms versus control 104.126, 104.345 and 220.072 ms. Blood
also moved from 119.778 to 226.414 and 219.737 ms. This is a measured
regression with an unresolved cause. The integrated cold default
deficits were 1.403 and 0.834 ms even after reducing helper page loads.
The next measurements should isolate executable read latency from
directory and parent rule I/O on those paths.

## Evidence

| Trial | Timings | Losses and waits | Pages | Raw Linux and Windows |
|---|---|---|---|---|
| CPU clock | [scores](prefix-scores.md) | [analysis](prefix-analysis.md) | [pages](prefix-pages.md) | [archive](prefix.tar.gz) |
| Monotonic | [scores](monotonic-scores.md) | [analysis](monotonic-analysis.md) | [pages](monotonic-pages.md) | [archive](monotonic.tar.gz) |
| Independent repeat | [scores](repeat-scores.md) | [analysis](repeat-analysis.md) | [pages](repeat-pages.md) | [archive](repeat.tar.gz) |
| Timer layout | [scores](timer-scores.md) | [analysis](timer-analysis.md) | [pages](timer-pages.md) | [archive](timer.tar.gz) |

Each run passed 30 Linux Find, 23 Linux grep, 16 Windows and 192 fd
differential cases. The reduced Linux probe passed 20 unit and four
worker tests for each scheduler variant. The monotonic probe matched the prior implementation
on 240 randomized ignore comparisons.

Replay from the repository root with Bash and the existing Python benchmark
scripts. The history requires verified outputs and matching command arguments
and comparator checksums. Each run keeps its own medians.

```bash
set -eu
d=docs/find/evidence/ordinary-runtime
tmp=$(mktemp -d)
inputs=()
for name in pages/helpers directory-io/{latency,offcpu,peers} parent-scope/{scoped,inode} prefix/{prefix,monotonic,repeat,timer}; do
  tar xzf "$d/$name.tar.gz" -C "$tmp"
  inputs+=("$tmp/${name##*/}-linux")
done
python3 scripts/native_find_history.py "${inputs[@]}" > "$tmp/history.md"
cmp "$tmp/history.md" "$d/prefix/history.md"
python3 scripts/test_native_find_history.py
```
