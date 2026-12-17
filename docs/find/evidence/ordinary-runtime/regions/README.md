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

## The two recurring cold searches

Both are eight-worker default queries. Each integrated row had lost
the preceding ten runs. The table reports milliseconds, with the same
input and output verification for each tool.

| Revision | Source kujo find | Source Kujo fd | Source bfd | Generated kujo find | Generated Kujo fd | Generated bfd |
|---|---:|---:|---:|---:|---:|---:|
| 030b4404 | 13.901 | 13.303 | 13.385 | 26.204 | 25.064 | 27.337 |
| a3429e6d | 12.441 | 11.481 | 11.898 | 18.347 | 17.947 | 17.690 |
| ff6f23a1 | 13.150 | 12.093 | 13.208 | 34.570 | 32.555 | 33.173 |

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
