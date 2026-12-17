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
