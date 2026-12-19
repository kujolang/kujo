# Linux Find directory paths and work transfers

**The retained build won 307/336 against Blood. The strict gate failed.**
The [previous 312](../frontier2/README.md) came from a different host.
The same source rebuilt as control won 304 on the final host. In this
round all three hosts ran both ordinary locked releases, with find-fd
enabled for the optional executable. A win requires verified output
and a strictly lower elapsed median. The harness, workloads, thread
counts and cache policy were unchanged.

| Trial | Integrated warm /88 | Cold /80 | Standalone warm /88 | Cold /80 | Wins /336 | Control /336 | Faster than control /336 |
|---|---:|---:|---:|---:|---:|---:|---:|
| [Borrowed prefixes 840f6907](https://github.com/kujolang/kujo/actions/runs/50427309280) | 87 | 56 | 87 | 58 | 288 | 284 | 200 |
| [Active batch 6252efaf](https://github.com/kujolang/kujo/actions/runs/50427407503) | 86 | 66 | 87 | 71 | 310 | 307 | 167 |
| [Output eligibility b8b55b94](https://github.com/kujolang/kujo/actions/runs/50436715506) | 84 | 65 | 86 | 72 | 307 | 304 | 168 |

The final build reversed 18 of the previous 24 losses. Six persisted and
23 other cases became losses. Relative to its own control it gained 18,
lost 15 and shared 14 losses. The same-host changes are mixed. Direct
time improvements occurred in 95 integrated and 73 standalone comparisons.
The control [varied from 284 to 307 wins](controls.md) across the hosts.
No one build demonstrated an across-the-board speedup.

## Decisions

- Retain synchronous directory borrowing. After the CLI finishes reading
  the entry, the walker can use its allocation as the prefix for its
  children. The existing callback still works for visitors that keep
  entries. The isolated candidate was faster than its control in 106
  of 160 cold cases. Its integrated cold Linux default at one worker
  took 964.863 ms against 1081.252 for the control and 1032.073 for Blood.
- Restore locked batch transfers. The alternative took work before
  registering as idle. It beat its control directly in 75/160 cold cases.
  On a separate cold eight-worker generated default trace, futex calls
  rose from 171 to 178 integrated and 144 to 161 standalone. Blood had 47.
  The three additional strict wins on that runner did not corroborate
  the expected reduction in synchronization.
- Retain the CLI check for directory eligibility with prefix borrowing.
  Non-following searches that exclude directories can omit the output
  callback while still opening directories, applying rules and reporting
  traversal errors. Structured discovery keeps its callbacks. The combined
  change won all 32 wide-frontier comparisons. Its control won 30. The
  comparison cannot separately attribute the improvement to the check.
- Run 50436687581 was canceled before benchmarking to remove an unintended
  function parameter. The corrected revision ran the full matrix.

## Remaining losses

Of 29 losses, 23 were cold, including 15 with one worker. The only
case where every sample was slower than Blood's slowest was integrated
cold generated traversal-only with eight workers. The median gap was
0.864 ms. Cold single-worker sorted Linux source lost in each of the
[four runs](recurrence.md), including the preceding release candidate.
The last gap was 0.555 ms with overlapping ranges. Sorted cases time
the entire pipeline, so elapsed time includes the external sort.

On the million-entry unrestricted eight-worker listing, both tools lost.
Integrated elapsed samples rounded to 105, 225 and 226 ms while process
CPU time was 387, 382 and 381 ms. Blood took 119, 220 and 227 ms elapsed.
The resulting 225.135 and 224.923 ms Kujo medians trailed Blood at
219.884 ms. These samples show large elapsed variation even with similar
CPU consumption. They do not identify a single cause. The gate counts
both losses.

All three completed runs passed 192 upstream fd comparisons each and
failed only the speed gate. The last run passed 46 Find, 17 search CLI
and six native search Linux tests plus 18 Windows tests. The regression
cases cover native path bytes, nested ignores, mixed types, depth limits
and uneven directory trees. See [ShipCheck](shipcheck.json) and
[RunLedger](runledger.json) for repository checks and the partial result.

| Trial | Timings | Prior losses | Counters | Current losses | Pages | Offsets | Raw Linux and Windows |
|---|---|---|---|---|---|---|---|
| borrowed | [Scores](borrowed-scores.md) | [Paired](borrowed-paired.md) | [Analysis](borrowed-analysis.md) | [History](borrowed-history.md) | [Pages](borrowed-pages.md) | [Ranges](borrowed-ranges.md) | [Archive](borrowed.tar.gz) |
| activebatch | [Scores](activebatch-scores.md) | [Paired](activebatch-paired.md) | [Analysis](activebatch-analysis.md) | [History](activebatch-history.md) | [Pages](activebatch-pages.md) | [Ranges](activebatch-ranges.md) | [Archive](activebatch.tar.gz) |
| eligible | [Scores](eligible-scores.md) | [Paired](eligible-paired.md) | [Analysis](eligible-analysis.md) | [History](eligible-history.md) | [Pages](eligible-pages.md) | [Ranges](eligible-ranges.md) | [Archive](eligible.tar.gz) |

## Replay from repository root

```bash
set -eu
d=docs/find/evidence/ordinary-runtime/serial2
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar xzf "$d/../frontier2/leading.tar.gz" -C "$tmp"
for label in borrowed activebatch eligible; do
  tar xzf "$d/$label.tar.gz" -C "$tmp"
  root="$tmp/$label-linux"
  prior="$tmp/leading-linux"
  test "$(cat "$root/baseline-revision.txt")" = 34a3f06f5b41a0d66ad21148d71508500dee782b
  jq -e 'length == 192 and all(.[]; .pass)' "$root/fd-parity.json"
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
python3 scripts/native_find_history.py "$tmp"/{leading,borrowed,activebatch,eligible}-linux >"$tmp/recurrence.md"
cmp "$tmp/recurrence.md" "$d/recurrence.md"
python3 scripts/native_find_paired.py --controls "$tmp"/{borrowed,activebatch,eligible}-linux >"$tmp/controls.md"
cmp "$tmp/controls.md" "$d/controls.md"
```
