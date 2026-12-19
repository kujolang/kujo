# Native Find on ordinary Linux releases

Each cell counts strict median wall-time wins over Blood bfd after output
validation. Each binary has 88 warm and 80 cold comparisons. The first
three runs rebuilt 1ddf61fd as the control. Siblings used
f1a1f3a5 and Classes used a1e4f317. Both arms used the normal locked release with the optional fd
binary enabled. CPU, cache and trace diagnostics were outside scoring.
The hosts varied, so use the paired columns to assess the changes.

| Run and revision | kujo find warm | cold | Kujo fd warm | cold | Total | Same-host control |
|---|---:|---:|---:|---:|---:|---:|
| [Front 000ef7a9](https://github.com/kujolang/kujo/actions/runs/50195427291) | 87 | 56 | 87 | 65 | 295/336 | 301/336 |
| [Workers f1a1f3a5](https://github.com/kujolang/kujo/actions/runs/50207775016) | 86 | 67 | 87 | 72 | 312/336 | 309/336 |
| [Contiguous 53bc2889](https://github.com/kujolang/kujo/actions/runs/50209350236) | 82 | 70 | 84 | 71 | 307/336 | 314/336 |
| [Siblings a1e4f317](https://github.com/kujolang/kujo/actions/runs/50219419986) | 87 | 71 | 87 | 71 | 316/336 | 316/336 |
| [Classes e52786eb](https://github.com/kujolang/kujo/actions/runs/50228355080) | 88 | 72 | 88 | 71 | 319/336 | 314/336 |

**The strict speed gate failed in all five runs.** The final build won
160/168 integrated and 159/168 standalone. [31 of the original 36 cold
losses reversed](original-to-classes.md). Five remained and 12 other
comparisons became losses. The [17 remaining losses](classes-history.md)
include two where every measured sample was slower than Blood's slowest
sample. Both were standalone eight-worker runs, sorted Kujo source and
generated default. Both had won in the preceding run. Fifteen losses had
overlapping sample ranges, which still count as losses.

| Trial | All medians | Against prior run | Losses | Cached pages | File offsets | Raw evidence |
|---|---|---|---|---|---|---|
| front | [Scores](front-scores.md) | [Deltas](front-analysis.md) | [History](front-history.md) | [Pages](front-pages.md) | [Ranges](front-ranges.md) | [Archive](front.tar.gz) |
| peersfront | [Scores](peersfront-scores.md) | [Deltas](peersfront-analysis.md) | [History](peersfront-history.md) | [Pages](peersfront-pages.md) | [Ranges](peersfront-ranges.md) | [Archive](peersfront.tar.gz) |
| contiguous | [Scores](contiguous-scores.md) | [Deltas](contiguous-analysis.md) | [History](contiguous-history.md) | [Pages](contiguous-pages.md) | [Ranges](contiguous-ranges.md) | [Archive](contiguous.tar.gz) |
| siblings | [Scores](siblings-scores.md) | [Deltas](siblings-analysis.md) | [History](siblings-history.md) | [Pages](siblings-pages.md) | [Ranges](siblings-ranges.md) | [Archive](siblings.tar.gz) |
| classes | [Scores](classes-scores.md) | [Deltas](classes-analysis.md) | [History](classes-history.md) | [Pages](classes-pages.md) | [Ranges](classes-ranges.md) | [Archive](classes.tar.gz) |

## Layout decision

Moving initialization and entry code ahead of the embedded runtime alone
lost six wins. Grouping worker launch, work stealing and the version
adapter with that code won three more comparisons than its own control.
On the generated default probe, executable pages cached after the walk
fell from 403 to 267 for kujo find and from 319 to 203 for Kujo fd.
Blood cached 427. These counts include speculative read-ahead.

The worker layout beat the paired control directly on 62/80 integrated
and 65/80 standalone cold cases. Median differences across those cases
were −0.582 and −0.848 ms. Warm direct wins were 57/88 and 41/88.
Moving the remaining code and data after BSS further reduced integrated
generated residency to 264 pages but increased standalone residency to
213. The contiguous layout tied its control on cold wins and lost seven
warm wins. We removed that change and kept the ELF checks for both
executables, including segment permissions, unwind headers and RELRO.

The [worker comparison](peersfront-analysis.md) reversed 31 of the
[previous 36 losses](../solo/README.md) and introduced 19 losses.
Its two fully separated sample ranges were integrated cold source
default and metadata at eight workers. A separate scheduling trial
restarted the timer after a leaf-heavy root to detect slow child reads.

## Recurring cold searches

Integrated kujo find median minus Blood median in ms, rounded from the
scorecards. Negative values favor Kujo.

| Trial | Generated default, 8 | Linux regex, 8 | Kubernetes default, 1 | Linux traversal, 1 |
|---|---:|---:|---:|---:|
| Front | +1.911 | −5.505 | +39.269 | −36.010 |
| Workers | −6.408 | −3.811 | −23.576 | +4.733 |
| Contiguous | −0.668 | −3.652 | +11.893 | +15.159 |
| Siblings | −0.028 | −2.959 | +4.972 | −3.909 |
| Classes | −0.369 | −2.500 | −8.420 | −7.493 |

## Scheduling decision

Under the sibling policy the integrated cold source default fell from
13.057 ms for the paired control to 12.454 ms, against Blood at 12.726 ms.
Metadata fell from 9.769 to 9.006 ms, against 9.734 ms. Standalone also
improved on both. We retained this change for slow child reads. Overall
wins tied the control. Integrated gained three wins, standalone lost
three. [Thirty of the original 36 losses reversed](original-to-siblings.md).
Fourteen other cases now lost. All 20 losing sample ranges overlapped.

## Ignore rules

Four cold default comparisons on the pinned Kubernetes tree still lost.
The root ignore rules contain adjacent classes and classes separated by
a star. Check short sequences with fixed ASCII masks and at most one star.
Keep the automaton for unsupported cases. This applies to general glob
matching, including ignore rules in the shared traversal library.

Both one-worker Kubernetes default comparisons now beat Blood. At eight
workers, integrated and standalone improved by 0.393 and 0.687 ms against
their respective controls but still lost to Blood by 4.698 and 2.481 ms.
Across all cold cases the candidate beat its control directly on 53/80
integrated and 57/80 standalone. The respective median deltas were
−0.307 and −0.371 ms. Host differences preclude attributing all 19
additional wins over the earlier 300/336 run to code changes.

The [isolated matcher diagnostic](classes.rs) ran on x86_64 macOS with
rustc 1.96.0. Run `bash docs/find/evidence/ordinary-runtime/compact/classes.sh`
from a checkout containing both revisions with dependencies cached.
The [ten samples per revision](classes.txt) gave 392,522 versus 20,559.5 ns
median to compile three rules and 184 versus 162.5 ns per path. Each
sample checked the same 300,000 matches. These timings are separate from
the Linux scores.

## Verification

All five runs passed 192 upstream fd comparisons each and verified the
benchmark outputs. The last run passed 36 Linux Find tests, 23 Linux
grep tests and 17 Windows contracts, including the new ignore-order
case on both platforms. The isolated vendored globset suite passed
361 tests on macOS, including differential tests over all byte values.
Reduced linker probes for [front](init.log), [workers](peers.log) and
[contiguous](tail.log) used LLD and GNU ld with an inert 40 MiB section
and matching sorted NUL-delimited output. The archives include actual
release segment maps, checksums, job outcomes and failed speed gates.

## Replay the archived comparisons

Run from the repository root with Python 3 and tar.

```bash
set -eu
d=docs/find/evidence/ordinary-runtime/compact
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar xzf "$d/../solo/isolated.tar.gz" -C "$tmp"
for label in front peersfront contiguous siblings classes; do
  tar xzf "$d/$label.tar.gz" -C "$tmp"
  root="$tmp/$label-linux"
  prior="$tmp/isolated-linux"
  if [ "$label" = siblings ]; then prior="$tmp/peersfront-linux"; fi
  if [ "$label" = classes ]; then prior="$tmp/siblings-linux"; fi
  python3 scripts/native_find_scorecard.py "$root" >"$tmp/scores.md"
  python3 scripts/native_find_scheduling.py "$prior" "$root" --serial >"$tmp/analysis.md"
  python3 scripts/native_find_history.py "$prior" "$root" >"$tmp/history.md"
  python3 scripts/native_find_page_report.py "$root" >"$tmp/pages.md"
  python3 scripts/native_find_page_report.py --regions "$root" >"$tmp/ranges.md"
  for report in scores analysis history pages ranges; do
    cmp "$tmp/$report.md" "$d/$label-$report.md"
  done
done
for label in siblings classes; do
  python3 scripts/native_find_scheduling.py "$tmp/isolated-linux" "$tmp/$label-linux" --serial >"$tmp/delta.md"
  cmp "$tmp/delta.md" "$d/original-to-$label.md"
done
```
