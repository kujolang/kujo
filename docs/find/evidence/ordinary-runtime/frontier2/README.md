# Native Find paired Linux qualification

A win requires verified output and a lower wall-time median than Blood
bfd on the same host. Both ordinary locked release binaries use the
existing qualification workflow with find-fd enabled. There are 88 warm
and 80 cold comparisons per command. Every trial rebuilt 39f2641a on the
same machine as the candidate. Each control count is against Blood.
Ahead counts direct wins over the control, regardless of Blood. No
times are combined across machines.

## What changed between 319 and 309

The [319 run](../compact/classes-scores.md) and [309 run](../streaming/arguments-scores.md)
used different hosts. On the second host the 319 implementation rebuilt as
the control also won 309. The [paired comparison](previous-paired.md)
shows 16 gains and 16 losses. Of the 24 cold losses, 14 were control wins
and ten were shared. Of the three warm losses, two were control wins.
The single-worker cold cases account for 17 of 24 cold losses. Only
integrated eight-worker source default and generated traversal-only
lost with every Kujo sample slower than every Blood sample. Neither
measurement overlap nor cross-host reversals count as wins.

## Ordinary release results

| Trial | Integrated warm | Cold | Standalone warm | Cold | Wins / 336 | Control | Ahead | Prior 27 still lost | Prior 24 cold still lost |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [Tables 7cdedd9f](https://github.com/kujolang/kujo/actions/runs/50375656765) | 87 | 65 | 86 | 65 | 303 | 291 | 158 | 6 | 6 |
| [Launch b6bea0a7](https://github.com/kujolang/kujo/actions/runs/50375848097) | 84 | 40 | 84 | 49 | 257 | 260 | 158 | 14 | 14 |
| [Tail wake 33cf5c5d](https://github.com/kujolang/kujo/actions/runs/50376127566) | 84 | 63 | 85 | 72 | 304 | 313 | 130 | 10 | 9 |
| [Index f50013ec](https://github.com/kujolang/kujo/actions/runs/50389169805) | 84 | 58 | 86 | 54 | 282 | 287 | 169 | 9 | 9 |
| [Wildcards c4da4688](https://github.com/kujolang/kujo/actions/runs/50391958589) | 83 | 49 | 86 | 54 | 272 | 271 | 169 | 12 | 12 |
| [Directories cffe390c](https://github.com/kujolang/kujo/actions/runs/50405643221) | 85 | 57 | 86 | 56 | 284 | 277 | 176 | 10 | 10 |
| [Leading classes f99c5f44](https://github.com/kujolang/kujo/actions/runs/50415631181) | 85 | 66 | 87 | 74 | 312 | 289 | 170 | 4 | 4 |

**The speed gate failed in all seven runs.** The retained build won
151/168 integrated and 161/168 standalone. It reversed 23 of the
original 27 losses, including 20 of 24 cold cases. Twenty previously
winning cases lost. Both prior cases with completely separated
samples reversed. All 24 current losses have overlapping sample
ranges and still count. Of the 20 cold losses, 12 used one worker.

The four repeated losses were all cold Linux 6.12 searches. Standalone
default at one worker trailed Blood by 30.818 ms. Integrated all and
sorted at one worker trailed by 8.624 and 18.809 ms. Integrated extension
at eight workers trailed by 2.810 ms. For all and sorted the control
won. For the other two both implementations lost.

The [retained build](leading-paired.md) gained 28 strict wins and lost
five against its control. Nineteen cases lost in both arms. The
candidate was directly faster in 170/336 comparisons, including 85/160
cold. The 23 extra strict wins on this host do not establish an overall
speedup of that size. The same control ranged from 260 to 313 wins.
A different host's 319 remains the highest observed total here.

## Decisions and evidence

- Moving anonymous constants away from the entry gained 12 strict wins
  on its host but increased cached startup pages from 122 to 145 for
  integrated and 114 to 147 for standalone. The candidate beat the control
  directly on 70 of 160 cold comparisons. Restored the original layout.
- Concurrent launch lost three overall. Cold eight-worker source default
  took 14.234 ms integrated versus 10.296 for the control and 10.918 for
  Blood. Restored sequential launch.
- Suppressing the last idle wake reduced futex calls on a separate cold
  eight-worker generated default trace from 181 to 101 integrated and
  217 to 115 standalone. Blood had 41. All had 314 getdents64 calls.
  The candidate beat its control directly in 55 of 160 cold cases.
  Retained normal notifications.
- Doubling the record limit at fixed index size cost five wins and gave
  mixed single-command results. Restored the original listing index.
- The wildcard index reduced warm serial Kubernetes default from 55.164
  to 53.681 ms integrated and from 55.260 to 53.777 standalone. Blood
  took 51.731. The index treats a leading byte as a rejection filter.
  All surviving candidates still go through the original byte matcher.
  The [vendored matcher suite](globset.log) passed on macOS.

- Directory rule reuse and leading character class filtering were retained
  alongside wildcard indexing. The directory trial gained seven wins
  relative to its control. Its integrated serial warm Kubernetes default
  took 52.635 ms against 54.239 for the control and 51.339 for Blood.
  The final trial won all eight Kubernetes default comparisons. Integrated
  cold eight-worker time was 184.753 ms against 215.574 for the control
  and 193.723 for Blood. The control lost that case on all seven hosts.
  The trials compared combined changes to a fixed control, so their
  difference cannot isolate the contribution of classes alone.
- The [final matcher suite](leading-globset.log) passed 361 tests.
  The last archive contains 43 Linux Find, 17 search CLI, six native
  search and 18 Windows runtime passes. Each run passed all 192 fd
  parity cases. The only failed workflow step in each was the strict
  speed gate. [ShipCheck](shipcheck.json) and [RunLedger](runledger.json)
  record the separate repository checks and incomplete qualification.

Each [control row](controls.md) follows one fixed source revision on
each host. The [candidate history](recurrence.md) includes all trials
and both prior runs. Use the paired reports to follow all 27 losses,
including rows that reversed. Scheduling and executable page diagnostics
were recorded separately from timed measurements.

| Trial | Wall times | Prior losses | Scheduling | Remaining losses | Pages | Ranges | Raw Linux and Windows |
|---|---|---|---|---|---|---|---|
| tables | [Scores](tables-scores.md) | [Paired](tables-paired.md) | [Analysis](tables-analysis.md) | [History](tables-history.md) | [Pages](tables-pages.md) | [Ranges](tables-ranges.md) | [Archive](tables.tar.gz) |
| launch | [Scores](launch-scores.md) | [Paired](launch-paired.md) | [Analysis](launch-analysis.md) | [History](launch-history.md) | [Pages](launch-pages.md) | [Ranges](launch-ranges.md) | [Archive](launch.tar.gz) |
| tailwake | [Scores](tailwake-scores.md) | [Paired](tailwake-paired.md) | [Analysis](tailwake-analysis.md) | [History](tailwake-history.md) | [Pages](tailwake-pages.md) | [Ranges](tailwake-ranges.md) | [Archive](tailwake.tar.gz) |
| index | [Scores](index-scores.md) | [Paired](index-paired.md) | [Analysis](index-analysis.md) | [History](index-history.md) | [Pages](index-pages.md) | [Ranges](index-ranges.md) | [Archive](index.tar.gz) |
| wildcards | [Scores](wildcards-scores.md) | [Paired](wildcards-paired.md) | [Analysis](wildcards-analysis.md) | [History](wildcards-history.md) | [Pages](wildcards-pages.md) | [Ranges](wildcards-ranges.md) | [Archive](wildcards.tar.gz) |
| directories | [Scores](directories-scores.md) | [Paired](directories-paired.md) | [Analysis](directories-analysis.md) | [History](directories-history.md) | [Pages](directories-pages.md) | [Ranges](directories-ranges.md) | [Archive](directories.tar.gz) |
| leading | [Scores](leading-scores.md) | [Paired](leading-paired.md) | [Analysis](leading-analysis.md) | [History](leading-history.md) | [Pages](leading-pages.md) | [Ranges](leading-ranges.md) | [Archive](leading.tar.gz) |

## Reproduce the reports from repository root

```bash
set -eu
d=docs/find/evidence/ordinary-runtime/frontier2
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar xzf "$d/../compact/classes.tar.gz" -C "$tmp"
tar xzf "$d/../streaming/arguments.tar.gz" -C "$tmp"
python3 scripts/native_find_paired.py "$tmp/classes-linux" "$tmp/arguments-linux" > "$tmp/previous.md"
cmp "$tmp/previous.md" "$d/previous-paired.md"
for label in tables launch tailwake index wildcards directories leading; do
  tar xzf "$d/$label.tar.gz" -C "$tmp"
  root="$tmp/$label-linux"
  prior="$tmp/arguments-linux"
  python3 scripts/native_find_scorecard.py "$root" >"$tmp/scores.md"
  python3 scripts/native_find_scheduling.py "$prior" "$root" --serial >"$tmp/analysis.md"
  python3 scripts/native_find_history.py "$prior" "$root" >"$tmp/history.md"
  python3 scripts/native_find_paired.py "$prior" "$root" > "$tmp/paired.md"
  python3 scripts/native_find_page_report.py "$root" >"$tmp/pages.md"
  python3 scripts/native_find_page_report.py --regions "$root" >"$tmp/ranges.md"
  for report in scores analysis history pages ranges paired; do
    cmp "$tmp/$report.md" "$d/$label-$report.md"
  done
done
python3 scripts/native_find_history.py "$tmp"/{classes,arguments,tables,launch,tailwake,index,wildcards,directories,leading}-linux >"$tmp/recurrence.md"
cmp "$tmp/recurrence.md" "$d/recurrence.md"
python3 scripts/native_find_paired.py --controls "$tmp"/{tables,launch,tailwake,index,wildcards,directories,leading}-linux >"$tmp/controls.md"
cmp "$tmp/controls.md" "$d/controls.md"
```
