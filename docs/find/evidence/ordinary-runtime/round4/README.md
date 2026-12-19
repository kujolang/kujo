# Ordinary Linux Find output and directory reads

**The retained build won 298/336 against Blood. All 176 warm comparisons
won. The 38 cold losses fail the strict gate.** The [prior build](../round3/README.md)
won 312 on its earlier host and 287 when rebuilt on this final host.
The candidate was faster than that control in 148 of 336 direct timings.
It gained 24 strict wins, lost 13 and shared 25 losses with the control.
This is a mixed result. The best run below is a different revision.

The same ordinary locked release with optional find-fd, workloads, verification,
cache commands, repetition counts and strict median gate ran on each host.
Every trial rebuilt 564e2848 as control. Ahead counts medians faster
than that control regardless of Blood. The new sorted pipe traces ran
only after scoring. Timings include the identical external sort for each
sorted comparison. Diagnostic syscall times overlap and include tracing
overhead.

| Trial and revision | Integrated warm /88 | Cold /80 | Standalone warm /88 | Cold /80 | Wins /336 | Control /336 | Ahead /336 |
|---|---:|---:|---:|---:|---:|---:|---:|
| [credits 1811dcfd](https://github.com/kujolang/kujo/actions/runs/50487073157) | 87 | 54 | 88 | 61 | 290 | 302 | 154 |
| [singlebuf 1f7d5550](https://github.com/kujolang/kujo/actions/runs/50487222068) | 87 | 53 | 88 | 55 | 283 | 279 | 199 |
| [fairbatch 77915d16](https://github.com/kujolang/kujo/actions/runs/50495476696) | 84 | 67 | 85 | 71 | 307 | 313 | 193 |
| [writerpages b06f194a](https://github.com/kujolang/kujo/actions/runs/50495541109) | 86 | 69 | 87 | 68 | 310 | 316 | 173 |
| [argpages bc045acf](https://github.com/kujolang/kujo/actions/runs/50502116070) | 87 | 75 | 85 | 69 | 316 | 314 | 168 |
| [occupied 72e7214e](https://github.com/kujolang/kujo/actions/runs/50502254872) | 86 | 65 | 86 | 70 | 307 | 305 | 185 |
| [coalesced a4d0480a](https://github.com/kujolang/kujo/actions/runs/50510473723) | 88 | 61 | 88 | 67 | 304 | 307 | 160 |
| [flushpages d821ee3c](https://github.com/kujolang/kujo/actions/runs/50519254092) | 85 | 54 | 87 | 56 | 282 | 286 | 186 |
| [primary eee83f4b](https://github.com/kujolang/kujo/actions/runs/50526963696) | 84 | 71 | 87 | 76 | 318 | 313 | 208 |
| [ownedpages ff52b0ba](https://github.com/kujolang/kujo/actions/runs/50527091552) | 85 | 65 | 87 | 70 | 307 | 304 | 145 |
| [window d1a69fa3](https://github.com/kujolang/kujo/actions/runs/50535763654) | 88 | 57 | 88 | 65 | 298 | 287 | 148 |

## Decisions and limits

* Discarded outstanding notification accounting and bounded steals.
  Neither improved strict wins over its control. Also dropped early
  promotion based on queue occupancy alone after seeing seven tail
  writes on both sides of that experiment and no clear scheduling benefit.
* The serial writer now passes complete records through with zero
  additional buffer capacity. Parallel short tails are combined again.
  Both cold eight-worker sorted source probes returned to one write
  from seven. The final traces show 62 and 73 microseconds in write.
  They do not measure downstream sorting or prove the source of all waits.
* Placing write, argument insertion and flush helpers with the native
  entry removed isolated executable page ranges. The extension probe
  cached 233 vs 264 pages integrated and 185 vs 218 standalone. All-file
  output cached 230 vs 229 and 185 vs 186 respectively. Cached counts
  include read-ahead.
* The 318 trial used a parent descriptor to infer recursion. Link and
  device policies can clear that descriptor. The retained worker owns
  a reusable 32 KiB primary read buffer with 8 KiB for recursive descent,
  costing up to 24 KiB extra per active streaming worker. Both wide
  serial probes made 8,198 directory reads, matching Blood vs 8,210 on
  the control. Timings varied considerably even at equal read counts.
* The final worker launch policy measures two directories at a time.
  The warm eight-worker source metadata query took 1.397 and 1.351 ms
  vs control 1.892 and 1.925 ms and Blood 1.853 ms. Comparisons to
  564e2848 include all retained changes.

The [original losses](previous-profile.md) include five warm and
19 cold comparisons. All five warm and 12 cold became wins. Seven
persisted and 31 other cold rows lost. Of 38 final losses, 35 used less
CPU than Blood. The two with every sample slower were integrated
single-worker sorted generated output (+6.745 ms) and eight-worker Linux
extension search (+16.076 ms). Both used less CPU. The sorted case
was faster than control. Elapsed time alone cannot separate device
latency, descheduling and pipe waits. The most recurrent remaining
losses were integrated eight-worker source sorting and standalone
single-worker unrestricted Kubernetes listing, each seven of twelve
runs including the prior build. See [recurrence](recurrence.md),
[control variation](controls.md) and [paired changes](window-paired.md).
No trial met the release speed criterion.

## Evidence

Each archive contains 192 passing parity checks, Linux and Windows
runtime logs, workflow results and the post-timing probes. The retained
revision passed 51 Linux Find contracts, 17 search CLI tests, six native
search tests, two output unit tests and 18 Windows runtime tests.
See [ShipCheck](shipcheck.json) and the [partial RunLedger receipt](runledger.json).

| Trial | Medians | Control | CPU and I/O | Recurrence | Scheduling | Pages | Regions | Raw data |
|---|---|---|---|---|---|---|---|---|
| credits | [Scores](credits-scores.md) | [Paired](credits-paired.md) | [Profile](credits-profile.md) | [History](credits-history.md) | [Scheduling](credits-analysis.md) | [Pages](credits-pages.md) | [Ranges](credits-ranges.md) | [Archive](credits.tar.gz) |
| singlebuf | [Scores](singlebuf-scores.md) | [Paired](singlebuf-paired.md) | [Profile](singlebuf-profile.md) | [History](singlebuf-history.md) | [Scheduling](singlebuf-analysis.md) | [Pages](singlebuf-pages.md) | [Ranges](singlebuf-ranges.md) | [Archive](singlebuf.tar.gz) |
| fairbatch | [Scores](fairbatch-scores.md) | [Paired](fairbatch-paired.md) | [Profile](fairbatch-profile.md) | [History](fairbatch-history.md) | [Scheduling](fairbatch-analysis.md) | [Pages](fairbatch-pages.md) | [Ranges](fairbatch-ranges.md) | [Archive](fairbatch.tar.gz) |
| writerpages | [Scores](writerpages-scores.md) | [Paired](writerpages-paired.md) | [Profile](writerpages-profile.md) | [History](writerpages-history.md) | [Scheduling](writerpages-analysis.md) | [Pages](writerpages-pages.md) | [Ranges](writerpages-ranges.md) | [Archive](writerpages.tar.gz) |
| argpages | [Scores](argpages-scores.md) | [Paired](argpages-paired.md) | [Profile](argpages-profile.md) | [History](argpages-history.md) | [Scheduling](argpages-analysis.md) | [Pages](argpages-pages.md) | [Ranges](argpages-ranges.md) | [Archive](argpages.tar.gz) |
| occupied | [Scores](occupied-scores.md) | [Paired](occupied-paired.md) | [Profile](occupied-profile.md) | [History](occupied-history.md) | [Scheduling](occupied-analysis.md) | [Pages](occupied-pages.md) | [Ranges](occupied-ranges.md) | [Archive](occupied.tar.gz) |
| coalesced | [Scores](coalesced-scores.md) | [Paired](coalesced-paired.md) | [Profile](coalesced-profile.md) | [History](coalesced-history.md) | [Scheduling](coalesced-analysis.md) | [Pages](coalesced-pages.md) | [Ranges](coalesced-ranges.md) | [Archive](coalesced.tar.gz) |
| flushpages | [Scores](flushpages-scores.md) | [Paired](flushpages-paired.md) | [Profile](flushpages-profile.md) | [History](flushpages-history.md) | [Scheduling](flushpages-analysis.md) | [Pages](flushpages-pages.md) | [Ranges](flushpages-ranges.md) | [Archive](flushpages.tar.gz) |
| primary | [Scores](primary-scores.md) | [Paired](primary-paired.md) | [Profile](primary-profile.md) | [History](primary-history.md) | [Scheduling](primary-analysis.md) | [Pages](primary-pages.md) | [Ranges](primary-ranges.md) | [Archive](primary.tar.gz) |
| ownedpages | [Scores](ownedpages-scores.md) | [Paired](ownedpages-paired.md) | [Profile](ownedpages-profile.md) | [History](ownedpages-history.md) | [Scheduling](ownedpages-analysis.md) | [Pages](ownedpages-pages.md) | [Ranges](ownedpages-ranges.md) | [Archive](ownedpages.tar.gz) |
| window | [Scores](window-scores.md) | [Paired](window-paired.md) | [Profile](window-profile.md) | [History](window-history.md) | [Scheduling](window-analysis.md) | [Pages](window-pages.md) | [Ranges](window-ranges.md) | [Archive](window.tar.gz) |

Reproduce from the repository root with Bash, jq and Python 3.

```bash
set -eu
d=docs/find/evidence/ordinary-runtime/round4
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar xzf "$d/../round3/reserved.tar.gz" -C "$tmp"
for label in credits singlebuf fairbatch writerpages argpages occupied coalesced flushpages primary ownedpages window; do
  tar xzf "$d/$label.tar.gz" -C "$tmp"
  root="$tmp/$label-linux"
  prior="$tmp/reserved-linux"
  test "$(cat "$root/baseline-revision.txt")" = 564e28484246b3ea9f1a4fdfd6197c141cf011f8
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
python3 scripts/native_find_history.py "$tmp"/{reserved,credits,singlebuf,fairbatch,writerpages,argpages,occupied,coalesced,flushpages,primary,ownedpages,window}-linux >"$tmp/recurrence.md"
cmp "$tmp/recurrence.md" "$d/recurrence.md"
python3 scripts/native_find_paired.py --controls "$tmp"/{credits,singlebuf,fairbatch,writerpages,argpages,occupied,coalesced,flushpages,primary,ownedpages,window}-linux >"$tmp/controls.md"
cmp "$tmp/controls.md" "$d/controls.md"
python3 scripts/native_find_loss_profile.py "$tmp/reserved-linux" >"$tmp/previous-profile.md"
cmp "$tmp/previous-profile.md" "$d/previous-profile.md"
```
