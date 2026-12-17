# Parent wildcard and sibling locality qualification

Both trials use the ordinary Linux release with find-fd. A win means a
strictly lower median wall time than Blood bfd on the same validated
workload. Each binary has 88 warm and 80 cold comparisons. Compare with
each build's own control because runner and filesystem latency vary.

## Parent wildcards

[86bf6d74](https://github.com/kujolang/kujo/actions/runs/49952613897)
against 063799d9. [All timings](scoped-scores.md), [loss transitions](scoped-analysis.md)
and [raw artifacts](scoped.tar.gz).

| Command | Warm | Cold | Total | Control |
|---|---:|---:|---:|---:|
| kujo find | 85 | 55 | 140 | 138 |
| Kujo fd | 87 | 65 | 152 | 150 |

The strict gate failed. Twenty of the prior 43 losses became wins, 23
persisted and 21 new losses appeared. Against the same-host control, all
eight source default medians fell. Across all queries the median paired
warm changes were +1.2 µs integrated and +6.6 µs standalone. Cold changes
were −197.5 µs and −55.9 µs. This comparison cannot attribute unrelated
workload changes to the matcher.

A preliminary reduced Linux probe passed 240 randomized path-set comparisons
and the matching-prefix regression. The workflow passed 28 Linux Find,
23 Linux grep and 16 Windows tests and 192 fd comparisons. Optional traces
were disabled. The loss report requires an explicit flag in this case.
Without that flag, missing traces still fail the report.

From the repository root, replay the first comparison with

```sh
d=docs/find/evidence/ordinary-runtime
tmp=$(mktemp -d)
tar xzf "$d/directory-io/offcpu.tar.gz" -C "$tmp"
tar xzf "$d/parent-scope/scoped.tar.gz" -C "$tmp"
python3 scripts/native_find_scheduling.py --without-traces "$tmp/offcpu-linux" "$tmp/scoped-linux"
python3 scripts/native_find_scorecard.py "$tmp/scoped-linux"
```

## Sibling inode order, rejected

[3f1df3e4](https://github.com/kujolang/kujo/actions/runs/49961212755)
against 86bf6d74. [All timings](inode-scores.md), [loss transitions and traces](inode-analysis.md),
[page counts](inode-pages.md) and [raw artifacts](inode.tar.gz).

| Command | Warm | Cold | Total | Control |
|---|---:|---:|---:|---:|
| kujo find | 87 | 51 | 138 | 136 |
| Kujo fd | 88 | 47 | 135 | 142 |

The second runner also measured the retained version as control at
278/336. The candidate won 273/336. For one-worker cold rows excluding
startup, first and sorted queries, the candidate beat its control on
16/28 integrated and 9/28 standalone. The median paired standalone
difference was +15.841 ms. The Linux kernel traversal-only single-worker
median varied from 1046 ms for the integrated control to 2398 ms for the
candidate. Wall-time differences on this host cannot isolate device
latency from the effects of ordering.

The trial passed 29 Linux Find, 23 Linux grep, 16 Windows contracts and
192 fd comparisons. The speed gate failed. Commit 3a9afd73 restored
enumeration order and kept the 90-sibling regression. Production sources,
manifests and workflow match 86bf6d74. To replay after the preceding commands

```sh
tar xzf "$d/parent-scope/inode.tar.gz" -C "$tmp"
python3 scripts/native_find_scheduling.py "$tmp/scoped-linux" "$tmp/inode-linux"
python3 scripts/native_find_scorecard.py "$tmp/inode-linux"
python3 scripts/native_find_page_report.py "$tmp/inode-linux"
```

Across the earlier helpers, elapsed, CPU-aware and worker layout trials
and these two runs, three integrated rows lost every time. They were cold
source and generated default with eight workers and cold Linux regex with
one. Their persistence warrants further investigation. No all-wins claim
is supported by either run.
