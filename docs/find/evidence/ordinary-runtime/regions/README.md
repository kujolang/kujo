# Native Find cold executable regions

The ordinary release uses the same Find engine in both commands.
All timings include process startup. A win requires verified output
and a strictly lower median wall time than Blood bfd. The first three
trials used 850324c4 as the paired control. The fourth used ff6f23a1.
Hosts vary, so each trial includes its own control.

| Run and revision | kujo find warm | cold | fd warm | cold | Wins /336 | Control /336 |
|---|---:|---:|---:|---:|---:|---:|
| [030b4404](https://github.com/kujolang/kujo/actions/runs/50044770435) | 87 | 56 | 87 | 68 | 298 | 300 |
| [a3429e6d](https://github.com/kujolang/kujo/actions/runs/50060635378) | 84 | 62 | 83 | 69 | 298 | 295 |
| [ff6f23a1](https://github.com/kujolang/kujo/actions/runs/50073174664) | 87 | 59 | 85 | 68 | 299 | 274 |
| [5a59453c](https://github.com/kujolang/kujo/actions/runs/50088673185) | 82 | 68 | 85 | 70 | 305 | 312 |

## The two recurring cold searches

Both are eight-worker default queries. Each integrated row had lost
the preceding ten runs. The table reports milliseconds, with the same
input and output verification for each tool.

| Revision | Source kujo find | Source Kujo fd | Source bfd | Generated kujo find | Generated Kujo fd | Generated bfd |
|---|---:|---:|---:|---:|---:|---:|
| 030b4404 | 13.901 | 13.303 | 13.385 | 26.204 | 25.064 | 27.337 |
| a3429e6d | 12.441 | 11.481 | 11.898 | 18.347 | 17.947 | 17.690 |
| ff6f23a1 | 13.150 | 12.093 | 13.208 | 34.570 | 32.555 | 33.173 |
| 5a59453c | 13.155 | 12.573 | 12.739 | 18.898 | 18.976 | 19.463 |

The first trial grouped the thread-local guard initializer and short
byte-search and cleanup routines with startup. The integrated source
probe fell from 361 cached pages to 299, removing two separate 32-page
ranges. The second placed the embedded grep inventory outside launch
constants. The inventory still ships, and grep manual and completion
generation passed. The source probe stayed at 299 pages. The third
narrowed the I/O and iterator groups and reached 289 pages. Cached
file ranges include kernel readahead and do not measure physical I/O
requests or prove that all cached instructions executed.

The third trial won 113/168 integrated and 91/168 standalone comparisons
directly against control. Median paired cold changes were −0.877 ms
and −0.562 ms. Standalone warm performance regressed by a median
0.016 ms. The integrated source win was only 0.058 ms and the
generated loss was 1.397 ms. A single win does not prove repeatability.

## Evidence

The [history](history.md) counts every strict loss, including overlapping
sample ranges. Analysis tables compare successive trials, while paired
columns use the control on the current host.

| Revision | Timings | Scheduling | Pages | Ranges | Raw Linux and Windows |
|---|---|---|---|---|---|
| 030b4404 | [scores](regions-scores.md) | [analysis](regions-analysis.md) | [pages](regions-pages.md) | [ranges](regions-ranges.md) | [archive](regions.tar.gz) |
| a3429e6d | [scores](inventory-scores.md) | [analysis](inventory-analysis.md) | [pages](inventory-pages.md) | [ranges](inventory-ranges.md) | [archive](inventory.tar.gz) |
| ff6f23a1 | [scores](narrow-scores.md) | [analysis](narrow-analysis.md) | [pages](narrow-pages.md) | [ranges](narrow-ranges.md) | [archive](narrow.tar.gz) |
| 5a59453c | [scores](append-scores.md) | [analysis](append-analysis.md) | [pages](append-pages.md) | [ranges](append-ranges.md) | [archive](append.tar.gz) |

## Retained release code

We reverted the worker grouping after it lost seven wins against the
paired control. The history ends with this rejected experiment. Read
the candidate columns of trial three and the paired columns of trial
four for the two independent measurements of ff6f23a1.

| Host | kujo find | Kujo fd | Total | Cold losses | Warm losses |
|---|---:|---:|---:|---:|---:|
| Trial three | 146/168 | 153/168 | 299/336 | 33 | 4 |
| Trial four | 154/168 | 158/168 | 312/336 | 22 | 2 |

The preceding run had 40 cold and two warm losses. Comparing across
hosts alone cannot establish a speedup. Within trial three all 25
additional wins over 850324c4 came from cold searches. The integrated
source probe dropped from six cached ranges to three and the generated
probe from 428 pages to 401. On the fourth host the retained integrated
command lost both recurring searches (13.432 and 19.658 ms). Standalone
won both (12.582 and 19.274 ms). Neither integrated win repeated reliably.

Only six comparisons lost on both hosts. Values are Kujo median minus
Blood median in milliseconds, computed before rounding. Match by matrix,
corpus, workload, worker count and command across the two scorecards.

| Cold corpus | Search | Workers | Command | Third | Fourth |
|---|---|---:|---|---:|---:|
| generated-30000 | default | 8 | kujo find | 1.397 | 0.194 |
| linux-6.12 | default | 1 | kujo find | 6.925 | 3.032 |
| linux-6.12 | traversal-only | 1 | fd | 17.596 | 55.452 |
| linux-6.12 | regex | 8 | kujo find | 5.003 | 0.975 |
| kubernetes-v1.32.0 | default | 1 | kujo find | 6.840 | 6.457 |
| generated-wide-16384 | all | 1 | kujo find | 7.360 | 5.360 |

Each run passed 192 fd comparisons, 30 Linux Find tests, 23 Linux
grep tests and 16 Windows Find tests. All four failed the strict
336/336 speed gate. No results are pooled.

## Replay from the repository root

```bash
set -eu
d=docs/find/evidence/ordinary-runtime
tmp=$(mktemp -d)
inputs=()
for name in pages/helpers directory-io/{latency,offcpu,peers} parent-scope/{scoped,inode} prefix/{prefix,monotonic,repeat,timer} regions/{regions,inventory,narrow,append}; do
  tar xzf "$d/$name.tar.gz" -C "$tmp"
  inputs+=("$tmp/${name##*/}-linux")
done
python3 scripts/native_find_history.py "${inputs[@]}" > "$tmp/history.md"
cmp "$tmp/history.md" "$d/regions/history.md"
python3 scripts/native_find_page_report.py --regions "$tmp/narrow-linux" > "$tmp/narrow-ranges.md"
cmp "$tmp/narrow-ranges.md" "$d/regions/narrow-ranges.md"
python3 scripts/test_native_find_page_report.py
python3 scripts/test_native_find_history.py
```
