# Single-worker directory allocation and cold waits

Both ordinary Linux trials used f1246601 as a same-host control. Wins
require verified output and strictly lower median wall time than Blood
bfd 0.1.2. The two hosts had different storage latency. Keep each
candidate paired with its own control.

| Trial | kujo find warm | cold | Kujo fd warm | cold | Total | Control |
|---|---:|---:|---:|---:|---:|---:|
| [Listing pool](https://github.com/kujolang/kujo/actions/runs/50112216179) | 86 | 55 | 86 | 60 | 287/336 | 279/336 |
| [Path recycling](https://github.com/kujolang/kujo/actions/runs/50113184046) | 88 | 56 | 88 | 65 | 297/336 | 289/336 |

## Six prior recurring losses

Cold median wall milliseconds for 59eef8b7. Negative gaps favor Kujo.
The paired column is the earlier ordinary Kujo build on this host.

| Corpus | Query | Workers | Command | Paired | Candidate | Blood | Gap |
|---|---|---:|---|---:|---:|---:|---:|
| Generated 30k | default | 8 | kujo find | 27.042 | 30.251 | 26.117 | +4.134 |
| Linux 6.12 | default | 1 | kujo find | 1086.906 | 1075.059 | 1082.517 | −7.458 |
| Linux 6.12 | traversal-only | 1 | fd | 1046.181 | 1063.590 | 1075.754 | −12.164 |
| Linux 6.12 | regex | 8 | kujo find | 321.483 | 322.829 | 312.761 | +10.068 |
| Kubernetes 1.32 | default | 1 | kujo find | 970.344 | 990.072 | 947.414 | +42.657 |
| Wide 16k | all | 1 | kujo find | 714.197 | 704.109 | 729.311 | −25.202 |

Standalone Linux traversal beat Blood but took 17.409 ms longer than
the paired executable. Integrated traversal took 1084.161 ms and lost
by 8.407 ms. Candidate standalone median CPU was 252.603 ms and median
wall minus CPU was 815.940 ms, spanning 779.616–859.748 ms. Blood's
corresponding range was 794.541–845.730 ms. This residual includes
scheduler delays and process overhead. It cannot isolate disk latency.

Across the full matrix path recycling beat the control directly in
73/168 integrated and 81/168 standalone cases. Median cold paired
changes were +0.471 ms integrated and −0.048 ms standalone. The gain
in wins against Blood does not establish a uniform speedup.

## Allocation evidence

The listing pool added a request in the reduced probe. The path
recycler replaced it. The ordinary release allocation probe on the
generated 30k single-worker unrestricted search went from 593 to 160
requests integrated and 592 to 159 standalone. On Kujo source both
increased by three. See linux-warm.json in the path archive.

[Separate untimed Linux probe](paths-alloc.txt) on 4,096 directories
and 16,384 files, using generate_wide, the repository glibc allocation
interposer and a reduced CLI. The baseline, listing pool, path recycler
and Blood produced identical sorted NUL output for each query.
Unrestricted file output used 4,164, 4,165, 138 and 30 requests.
These probes do not contribute to the release score.

## Evidence and replay

Each run passed 192 fd comparisons, 31 Linux Find tests, 23 grep tests
and 16 Windows Find tests. Both failed the strict 336/336 speed gate.

| Trial | Full matrix | Cold residuals and scheduling | Raw Linux and Windows |
|---|---|---|---|
| fa0f7c27 | [scores](reuse-scores.md) | [analysis](reuse-analysis.md) | [archive](reuse.tar.gz) |
| 59eef8b7 | [scores](paths-scores.md) | [analysis](paths-analysis.md) | [archive](paths.tar.gz) |

The previous columns in the analyses refer to the [narrow layout](../regions/README.md).
Replay with Bash from the repository root.

```bash
set -eu
d=docs/find/evidence/ordinary-runtime/reuse
tmp=$(mktemp -d)
tar xzf "$d/../regions/narrow.tar.gz" -C "$tmp"
for name in reuse paths; do
  tar xzf "$d/$name.tar.gz" -C "$tmp"
  python3 scripts/native_find_scorecard.py "$tmp/$name-linux" > "$tmp/$name-scores.md"
  cmp "$tmp/$name-scores.md" "$d/$name-scores.md"
  set -- --serial
  if [[ $name == reuse ]]; then set -- "$@" --without-traces; fi
  python3 scripts/native_find_scheduling.py "$tmp/narrow-linux" "$tmp/$name-linux" "$@" > "$tmp/$name-analysis.md"
  cmp "$tmp/$name-analysis.md" "$d/$name-analysis.md"
done
python3 scripts/test_native_find_scheduling.py
```

## Rejected shallow descriptor experiment

On an x86-64 Linux tmpfs tree with nine children at each of three
levels and six files per leaf directory, an experimental serial walker
opened children at depths 1–3 immediately relative to the live parent.
[Trace and probe](relative.txt) show 819 opens moved to openat, but
allocation requests rose from 92 to 244 and requested bytes from
222,296 to 958,469. Nested listings held multiple pages alive.
The reduced probe verified sorted NUL file output against Blood before
33 rotating warm runs with file output. Median elapsed time increased
from 10.728 to 11.621 ms versus 11.320 ms for Blood. We discarded the
experiment before ordinary release qualification.
