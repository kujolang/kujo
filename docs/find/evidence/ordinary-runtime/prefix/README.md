# Native Find startup and regex qualification

The ordinary release build at 95521e8a won **291 of 336** comparisons.
The same-host f51bfcbc control won 273. Both strict qualification runs
failed only at the speed gate. All timed workloads passed output checks.

| Trial | kujo find warm | cold | fd warm | cold | Total | Paired control |
|---|---:|---:|---:|---:|---:|---:|
| [CPU clock, 5e6d2df2](https://github.com/kujolang/kujo/actions/runs/49973336572) | 83/88 | 47/80 | 86/88 | 54/80 | 270 | 275 |
| [Monotonic, 95521e8a](https://github.com/kujolang/kujo/actions/runs/49981944844) | 87/88 | 53/80 | 87/88 | 64/80 | 291 | 273 |

The final build won 84/168 integrated and 102/168 standalone head-to-head
against control. The integrated median paired difference was +0.0006 ms
overall, +0.0107 ms warm and −0.1062 ms cold. Standalone differences were
−0.0436, −0.0008 and −0.5102 ms, respectively. Different hosts ran the
trials. Their score difference cannot isolate the timer change. The
previous retained candidate's original 292 wins included 23 wins now lost,
while 22 previous losses flipped to wins.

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
row. The latest medians were 868.255 and 873.645 ms versus 878.786 ms.

## Remaining work

The [eight-run history](history.md) ranks current losses by recurrence.
Eight of 45 losses had every candidate sample slower than every Blood
sample. Overlap does not waive any loss or show statistical equivalence.
The two eight-worker cold default cases below lost on every integrated
run. The last row accounts for both warm losses.

| Case | kujo find ms | fd ms | Blood ms |
|---|---:|---:|---:|
| Source cold default, eight workers | 12.538 | 10.821 | 11.049 |
| Generated cold default, eight workers | 39.417 | 37.471 | 38.393 |
| Source warm default, one worker | 1.134 | 1.102 | 1.094 |

Profile default parallel ignore loading directly on both binaries.
Current page probes separate serial default and unrestricted parallel
searches. The remaining cold production losses also need lower directory
I/O latency. A repeatable 336/336 requires a margin larger than host
variation and independent confirmation with the same output checks.

## Evidence

| Trial | Timings | Losses and waits | Pages | Raw Linux and Windows |
|---|---|---|---|---|
| CPU clock | [scores](prefix-scores.md) | [analysis](prefix-analysis.md) | [pages](prefix-pages.md) | [archive](prefix.tar.gz) |
| Monotonic | [scores](monotonic-scores.md) | [analysis](monotonic-analysis.md) | [pages](monotonic-pages.md) | [archive](monotonic.tar.gz) |

Each run passed 30 Linux Find, 23 Linux grep, 16 Windows and 192 fd
differential cases. The reduced Linux probe passed 20 unit and four
worker tests per trial. The final probe matched the prior implementation
on 240 randomized ignore comparisons.

Replay from the repository root with Bash and the existing Python benchmark
scripts. The history requires verified outputs and matching command arguments
and comparator checksums. Each run keeps its own medians.

```bash
set -eu
d=docs/find/evidence/ordinary-runtime
tmp=$(mktemp -d)
inputs=()
for name in pages/helpers directory-io/{latency,offcpu,peers} parent-scope/{scoped,inode} prefix/{prefix,monotonic}; do
  tar xzf "$d/$name.tar.gz" -C "$tmp"
  inputs+=("$tmp/${name##*/}-linux")
done
python3 scripts/native_find_history.py "${inputs[@]}" > "$tmp/history.md"
cmp "$tmp/history.md" "$d/prefix/history.md"
python3 scripts/test_native_find_history.py
```
