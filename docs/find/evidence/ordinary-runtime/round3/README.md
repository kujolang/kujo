# Ordinary Linux Find filtering and output

**312/336 wins against Blood. The strict speed gate failed on all eight runs.**
Each run built the ordinary locked release with the optional find-fd
executable and rebuilt aa6c9e1d on the same host. The [previous run](../serial2/README.md)
won 307. Rebuilding that control eight times gave 283–318 wins.
Each win requires correct output and a strictly faster median. Ahead
counts faster medians against the same-host control, independent of Blood.
Timing, destinations, cache handling and workload selection are unchanged.

| Trial | Integrated warm /88 | Cold /80 | Standalone warm /88 | Cold /80 | Wins /336 | Control /336 | Ahead /336 |
|---|---:|---:|---:|---:|---:|---:|---:|
| [Predicates 03f2669e](https://github.com/kujolang/kujo/actions/runs/50443428013) |87|68|86|69|310|308|193|
| [Stop flag ef0001b1](https://github.com/kujolang/kujo/actions/runs/50443520912) |79|65|82|67|293|283|185|
| [Grouped siblings d4ac5780](https://github.com/kujolang/kujo/actions/runs/50443679861) |84|55|85|61|285|289|155|
| [Combined deaf7798](https://github.com/kujolang/kujo/actions/runs/50449520679) |84|63|87|78|312|311|168|
| [Anchors da8cf9a8](https://github.com/kujolang/kujo/actions/runs/50455751887) |86|67|88|72|313|305|204|
| [Matcher placement e2d97062](https://github.com/kujolang/kujo/actions/runs/50455815539) |85|71|86|74|316|313|201|
| [Shared filters 7000a6fa](https://github.com/kujolang/kujo/actions/runs/50461989006) |83|71|86|76|316|318|175|
| [Lazy capacity c404ffc0](https://github.com/kujolang/kujo/actions/runs/50462045349) |84|71|87|70|312|310|201|

## Diagnosis and decisions

The [previous loss profile](previous-profile.md) shows less CPU time in
27 of 29 losses. All 15 cold serial losses used fewer input blocks and
less CPU than Blood. The elapsed gap includes scheduling and filesystem
waits. Process counters cannot identify which wait dominated.

Tested the first three changes separately. Dropped grouped traversal
after it lost to its control. Combined one-time predicate selection and
stop flag isolation with depth-first traversal. All three fully separated
losses in that run used anchored searches. For plain literals, determine
smart case without parsing an AST. Keep regex parsing for expressions.
Place filename checks near filter setup and share compiled strings.
The additional untimed anchored probe on the last host showed 252 vs
348 cached executable pages for integrated Find and 196 vs 293 for
standalone compared with control. Extension counts were mixed at
264 vs 265 and 218 vs 217. Cached pages include read-ahead.

Keep the final build with lazy output capacity for predictable buffer
growth. It beat its control on 109 integrated and 92 standalone timings.
This compares the whole patch against aa6c9e1d. It cannot isolate a speed
benefit from capacity reservation alone. Both million-entry eight-worker
unrestricted listings lost despite lower CPU. Their sample ranges overlap
Blood's. The previous 316 host also scored eight more control wins than
the last host.

Of the original 29 losses, 19 became wins and 14 other rows became losses.
Against the paired control the final candidate gained 16 and lost 14
with ten shared losses. Cold wins rose from 136 to 141 while warm wins
fell from 174 to 171 against that control. Of 19 cold losses, 17 used
less CPU. All 24 losses won at least one indexed repetition. The
[recurrence report](recurrence.md) shows eight-worker cold source sorting
lost six times in nine runs for integrated Find. Trace pipe blocking,
directory reads and scheduler delays separately before changing queue
policy again. See [control variability](controls.md).

## Verification

Each trial passed 192 fd parity cases. The final run passed 50 Linux
Find contracts, 17 search CLI tests, six native search tests and 18
Windows runtime tests. See the archived runtime logs, jobs and parity
records for exact coverage. The [ShipCheck gate](shipcheck.json) and
[RunLedger receipt](runledger.json) are separate from the speed gate.

| Trial | Medians | Control | CPU and I/O | Recurrence | Scheduling | Pages | Regions | Raw data |
|---|---|---|---|---|---|---|---|---|
| predicates | [Scores](predicates-scores.md) | [Paired](predicates-paired.md) | [Profile](predicates-profile.md) | [History](predicates-history.md) | [Scheduling](predicates-analysis.md) | [Pages](predicates-pages.md) | [Ranges](predicates-ranges.md) | [Archive](predicates.tar.gz) |
| stopflag | [Scores](stopflag-scores.md) | [Paired](stopflag-paired.md) | [Profile](stopflag-profile.md) | [History](stopflag-history.md) | [Scheduling](stopflag-analysis.md) | [Pages](stopflag-pages.md) | [Ranges](stopflag-ranges.md) | [Archive](stopflag.tar.gz) |
| grouped | [Scores](grouped-scores.md) | [Paired](grouped-paired.md) | [Profile](grouped-profile.md) | [History](grouped-history.md) | [Scheduling](grouped-analysis.md) | [Pages](grouped-pages.md) | [Ranges](grouped-ranges.md) | [Archive](grouped.tar.gz) |
| combined | [Scores](combined-scores.md) | [Paired](combined-paired.md) | [Profile](combined-profile.md) | [History](combined-history.md) | [Scheduling](combined-analysis.md) | [Pages](combined-pages.md) | [Ranges](combined-ranges.md) | [Archive](combined.tar.gz) |
| anchored | [Scores](anchored-scores.md) | [Paired](anchored-paired.md) | [Profile](anchored-profile.md) | [History](anchored-history.md) | [Scheduling](anchored-analysis.md) | [Pages](anchored-pages.md) | [Ranges](anchored-ranges.md) | [Archive](anchored.tar.gz) |
| nearby | [Scores](nearby-scores.md) | [Paired](nearby-paired.md) | [Profile](nearby-profile.md) | [History](nearby-history.md) | [Scheduling](nearby-analysis.md) | [Pages](nearby-pages.md) | [Ranges](nearby-ranges.md) | [Archive](nearby.tar.gz) |
| shared | [Scores](shared-scores.md) | [Paired](shared-paired.md) | [Profile](shared-profile.md) | [History](shared-history.md) | [Scheduling](shared-analysis.md) | [Pages](shared-pages.md) | [Ranges](shared-ranges.md) | [Archive](shared.tar.gz) |
| reserved | [Scores](reserved-scores.md) | [Paired](reserved-paired.md) | [Profile](reserved-profile.md) | [History](reserved-history.md) | [Scheduling](reserved-analysis.md) | [Pages](reserved-pages.md) | [Ranges](reserved-ranges.md) | [Archive](reserved.tar.gz) |

Reproduce from the repository root with Bash, jq and Python 3.

```bash
set -eu
d=docs/find/evidence/ordinary-runtime/round3
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar xzf "$d/../serial2/eligible.tar.gz" -C "$tmp"
for label in predicates stopflag grouped combined anchored nearby shared reserved; do
  tar xzf "$d/$label.tar.gz" -C "$tmp"
  root="$tmp/$label-linux"
  prior="$tmp/eligible-linux"
  test "$(cat "$root/baseline-revision.txt")" = aa6c9e1df85b6ef119dee9d0a0090c15d1eb52ec
  jq -e 'length == 192 and all(.[]; .pass)' "$root/fd-parity.json"
  python3 scripts/native_find_scorecard.py "$root" >"$tmp/scores.md"
  python3 scripts/native_find_loss_profile.py "$root" >"$tmp/profile.md"
  python3 scripts/native_find_scheduling.py "$prior" "$root" --serial >"$tmp/analysis.md"
  python3 scripts/native_find_history.py "$prior" "$root" >"$tmp/history.md"
  python3 scripts/native_find_paired.py "$prior" "$root" > "$tmp/paired.md"
  python3 scripts/native_find_page_report.py "$root" >"$tmp/pages.md"
  python3 scripts/native_find_page_report.py --regions "$root" >"$tmp/ranges.md"
  for report in scores analysis history pages ranges paired profile; do
    cmp "$tmp/$report.md" "$d/$label-$report.md"
  done
done
python3 scripts/native_find_history.py "$tmp"/{eligible,predicates,stopflag,grouped,combined,anchored,nearby,shared,reserved}-linux >"$tmp/recurrence.md"
cmp "$tmp/recurrence.md" "$d/recurrence.md"
python3 scripts/native_find_paired.py --controls "$tmp"/{predicates,stopflag,grouped,combined,anchored,nearby,shared,reserved}-linux >"$tmp/controls.md"
cmp "$tmp/controls.md" "$d/controls.md"
python3 scripts/native_find_loss_profile.py "$tmp/eligible-linux" >"$tmp/previous-profile.md"
cmp "$tmp/previous-profile.md" "$d/previous-profile.md"
```
