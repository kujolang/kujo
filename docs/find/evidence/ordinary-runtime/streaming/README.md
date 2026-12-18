# Native Find streaming and startup qualification

Each candidate ran beside an ordinary 71eefa73 release on the same host.
The only release feature added was find-fd for the compatibility binary.
A win requires verified output and a strictly lower wall-time median than
Blood bfd. Each command has 88 warm and 80 cold comparisons. The control
column measures the rebuilt baseline against Blood on that trial's host.
The [prior 319/336 result](../compact/README.md) came from a different
host. Compare paired results before attributing a change to code.

| Trial | kujo find warm | cold | Kujo fd warm | cold | Total | Paired control |
|---|---:|---:|---:|---:|---:|---:|
| [Staging 30f0ef62](https://github.com/kujolang/kujo/actions/runs/50286637240) | 84 | 71 | 85 | 69 | 309 | 310 |
| [Early batch 56609d49](https://github.com/kujolang/kujo/actions/runs/50286905222) | 86 | 56 | 87 | 64 | 293 | 302 |
| [Offsets 7d10f48c](https://github.com/kujolang/kujo/actions/runs/50301722605) | 85 | 71 | 86 | 72 | 314 | 308 |
| [Adapters 2084965a](https://github.com/kujolang/kujo/actions/runs/50302045905) | 86 | 58 | 85 | 68 | 297 | 297 |
| [Arguments 16622691](https://github.com/kujolang/kujo/actions/runs/50316867747) | 86 | 64 | 87 | 72 | 309 | 309 |

**The speed gate failed in all five trials.** The retained build won
150/168 integrated and 159/168 standalone. It reversed 15 of the 17
[previous losses](arguments-analysis.md), but 25 other cases now lost.
There were 24 cold losses and three warm losses. The two cold cases
with every sample slower than Blood were integrated source default and
generated traversal-only, both at eight workers. See [recurrence across
six runs](recurrence.md) for observed ranges and paired differences.
Host changes and overlapping ranges limit comparisons between runs.

| Trial | All medians | Previous losses | Current losses | Cached pages | File offsets | Raw evidence |
|---|---|---|---|---|---|---|
| staged | [Scores](staged-scores.md) | [Deltas](staged-analysis.md) | [History](staged-history.md) | [Pages](staged-pages.md) | [Ranges](staged-ranges.md) | [Archive](staged.tar.gz) |
| earlybatch | [Scores](earlybatch-scores.md) | [Deltas](earlybatch-analysis.md) | [History](earlybatch-history.md) | [Pages](earlybatch-pages.md) | [Ranges](earlybatch-ranges.md) | [Archive](earlybatch.tar.gz) |
| offsets | [Scores](offsets-scores.md) | [Deltas](offsets-analysis.md) | [History](offsets-history.md) | [Pages](offsets-pages.md) | [Ranges](offsets-ranges.md) | [Archive](offsets.tar.gz) |
| adapters | [Scores](adapters-scores.md) | [Deltas](adapters-analysis.md) | [History](adapters-history.md) | [Pages](adapters-pages.md) | [Ranges](adapters-ranges.md) | [Archive](adapters.tar.gz) |
| arguments | [Scores](arguments-scores.md) | [Deltas](arguments-analysis.md) | [History](arguments-history.md) | [Pages](arguments-pages.md) | [Ranges](arguments-ranges.md) | [Archive](arguments.tar.gz) |

## Decisions

- Removed marker collection during record staging. It reversed 15 of 17
  previous losses but introduced 25 others. Kept the regression for
  non-ASCII entries, mixed-case dot names and nested negation.
- Removed the early 4 KiB flush. On cold eight-worker sorted Kujo source,
  integrated time rose from 14.269 to 15.229 ms against Blood at 14.698.
  Kept the output contention test in CI.
- Preparing matcher offsets once per directory gained nine cold wins and
  lost three warm wins against the paired control. Both commands beat
  their controls on all four warm Kubernetes default comparisons. On cold
  Kubernetes default at eight workers both still lost to Blood. The
  offsets candidate beat the control directly in just 37/80 cold cases
  per command, so the gate improvement does not imply a general speedup.
- Moving less common adapters out of startup tied its control overall.
  Standalone startup residency fell from 147 to 115 cached pages while
  integrated stayed at 154. The integrated trace included a single
  present page in a separate 32-page cached range at 0x7b000. We restored
  adapter placement and tested just argument decoding and cleanup beside
  the process entry along with the offsets change. Both [adapter](late.log)
  and [argument](args.log) layouts passed reduced GNU ld and LLD checks
  with the same sorted NUL-delimited path set. These diagnostics do not
  contribute to the scores.
- Retained argument placement for the measured cold startup improvement.
  The integrated startup trace cached 122 pages versus 154 and standalone
  cached 114 versus 147. Both won all eight cold startup rows against
  Blood and against their own controls. With the same control, warm wins
  increased from 171 to 173 and cold wins fell from 138 to 136. Only
  30/88 integrated and 24/88 standalone warm medians were faster than
  the control directly. This is a startup improvement with mixed search
  results. The overall score fell by ten from the previous host.

## Verification

Every trial passed all 192 upstream fd comparisons, checked output
before timing, passed the Windows contracts and failed only the final
speed gate. The retained run passed 38 Linux Find contracts, 23 Linux
grep contracts, the output contention test and 17 Windows contracts.
The [seeded check](offsets-differential.log) ran in a reduced Linux
build of the offset implementation. It compared 120 combinations of
ignore rules, four root spellings and one or eight workers with the
ordinary full-path matcher selected by --show-errors. It included
newlines, Unicode and invalid UTF-8. The source for this separate
correctness check is [archived here](offsets-differential.py).
The probe accepts the same arguments as the standalone fd command.

## Replay

From the repository root with Bash, Python 3 and tar, run the following
to reconstruct all five reports per trial and the cross-run history.

```bash
set -eu
d=docs/find/evidence/ordinary-runtime/streaming
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar xzf "$d/../compact/classes.tar.gz" -C "$tmp"
for label in staged earlybatch offsets adapters arguments; do
  tar xzf "$d/$label.tar.gz" -C "$tmp"
  root="$tmp/$label-linux"
  prior="$tmp/classes-linux"
  python3 scripts/native_find_scorecard.py "$root" >"$tmp/scores.md"
  python3 scripts/native_find_scheduling.py "$prior" "$root" --serial >"$tmp/analysis.md"
  python3 scripts/native_find_history.py "$prior" "$root" >"$tmp/history.md"
  python3 scripts/native_find_page_report.py "$root" >"$tmp/pages.md"
  python3 scripts/native_find_page_report.py --regions "$root" >"$tmp/ranges.md"
  for report in scores analysis history pages ranges; do
    cmp "$tmp/$report.md" "$d/$label-$report.md"
  done
done
python3 scripts/native_find_history.py "$tmp"/{classes,staged,earlybatch,offsets,adapters,arguments}-linux >"$tmp/recurrence.md"
cmp "$tmp/recurrence.md" "$d/recurrence.md"
```
