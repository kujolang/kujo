# Single-child scheduling and queued siblings

These ordinary Linux releases use f3e15fd2 as their same-host control.
The strict gate counts a win only for verified output and a lower
median wall time than Blood bfd. Each command has 88 warm and 80 cold
comparisons. Hosts differ, so compare each candidate to its own control.

| Trial | kujo find warm | cold | Kujo fd warm | cold | Total | Control |
|---|---:|---:|---:|---:|---:|---:|
| [85332fb2](https://github.com/kujolang/kujo/actions/runs/50132716608) | 81 | 60 | 85 | 69 | 295/336 | 303/336 |
| [a7056145](https://github.com/kujolang/kujo/actions/runs/50134139033) | 88 | 59 | 88 | 65 | 300/336 | 303/336 |
| [24df9052](https://github.com/kujolang/kujo/actions/runs/50151667243) | 87 | 53 | 88 | 62 | 290/336 | 296/336 |
| [5775852f](https://github.com/kujolang/kujo/actions/runs/50168001109) | 84 | 58 | 86 | 71 | 299/336 | 293/336 |
| [0a25b61f](https://github.com/kujolang/kujo/actions/runs/50169323403) | 84 | 58 | 87 | 68 | 297/336 | 310/336 |
| [53e98b54](https://github.com/kujolang/kujo/actions/runs/50180652491) | 88 | 61 | 88 | 63 | 300/336 | 302/336 |

## Recurring cold searches

Integrated kujo find median minus Blood median in milliseconds.
Negative means Kujo won. All three had lost in the preceding
[path recycling trial](../reuse/README.md) and on both earlier hosts.

| Trial | Generated default, 8 workers | Linux regex, 8 workers | Kubernetes default, 1 worker |
|---|---:|---:|---:|
| 85332fb2 | +0.257 | −1.442 | +16.637 |
| a7056145 | +0.976 | −2.589 | +27.946 |
| 24df9052 | +0.332 | −5.304 | +0.686 |
| 5775852f | +0.687 | −1.243 | +0.087 |
| 0a25b61f | +0.219 | −1.403 | +43.555 |
| 53e98b54 | +0.084 | −3.820 | +2.546 |

The first trial kept a single child on the shared deque without waking
a peer. On generated default at eight workers the cold integrated
trace recorded 82 futex calls versus 199 for the control and 54 for
Blood. The second trial added a serial parent descriptor. Its counts
were 66, 182 and 47. All read directories 314 times. These separate
traces include instrumentation overhead. Fewer wakeups did not
guarantee faster end-to-end searches.

The second trial lost six cold wins relative to its control. We removed
the descriptor cache. A separate [reduced probe](parent.txt) on Linux
tmpfs had moved 739 opens to openat on a three-level tree with nine
children per level. A 33-run rotating warm comparison after output
validation took 11.851 ms before, 11.111 ms after and 11.367 ms for
Blood. [Descriptor limits](limits.txt) and [100 differential checks](differential.txt)
passed. These are diagnostics, excluded from release scores.

The [initial reduced scheduling trace](trace.txt) used the repository
30k generator, one, two and eight workers for output checks and five
eight-worker traces. Median futex counts were 217 before, 34 after
and 52 for Blood. All sorted NUL path hashes matched.

## Full evidence

| Trial | Timings | Scheduling | Linux and Windows archives |
|---|---|---|---|
| 85332fb2 | [scores](solo-scores.md) | [analysis](solo-analysis.md) | [archive](solo.tar.gz) |
| a7056145 | [scores](siblings-scores.md) | [analysis](siblings-analysis.md) | [archive](siblings.tar.gz) |
| 24df9052 | [scores](private-scores.md) | [analysis](private-analysis.md) | [archive](private.tar.gz) |
| 5775852f | [scores](ancestors-scores.md) | [analysis](ancestors-analysis.md) | [archive](ancestors.tar.gz) |
| 0a25b61f | [scores](retry-scores.md) | [analysis](retry-analysis.md) | [archive](retry.tar.gz) |
| 53e98b54 | [scores](isolated-scores.md) | [analysis](isolated-analysis.md) | [archive](isolated.tar.gz) |

## Removing the first child from the shared queue

The third trial reserved the first child for its producer and narrowed
ignore marker checks in complete listings. Cold integrated futex calls
fell from 261 to 71 versus Blood's 44. The [local trace](private-trace.txt)
and [100 path comparisons](private-diff.txt) also passed. This candidate
lost six wins against its control. We removed both changes. All three
scheduling trials lost the same two integrated cold searches, generated
default at eight workers and Kubernetes default at one worker.

## Serial handles and ignore correctness

The fourth trial retained up to 16 ancestor handles. A [reduced probe](ancestors.txt)
moved 819 child opens onto parent descriptors. It passed [ordinary limit
checks](ancestor-limits.txt) and [100 differential checks](ancestor-diff.txt).
The release won six additional cases against its paired control, but
a deeper test exposed a bug also present in the original baseline.

At a five-descriptor soft limit, the [baseline](before.txt) emitted
451 files instead of 432. When the queue filled, the open parent and
child listings left no descriptor for .fdignore. The loader treated
exhaustion like an absent file. The [first fix](retry.txt) passed all
14 deep-tree comparisons. It lost 13 wins against its paired control.
We removed ancestor retention and isolated the retry in a cold helper.
The [revised probe](isolated.txt) passed all 14 cases and [100 additional
comparisons](isolated-diff.txt) with Blood and the original build.

The deep test uses two roots and 40 nested levels per root. Three
sibling directories at each level each contain keep.rs and drop.rs.
Every fifth level starting at level zero has a .fdignore in each
sibling excluding drop.rs. Exact sorted NUL path membership is required
for 432 ordinary and 480 unrestricted paths at descriptor limits
5, 6, 7, 10, 18, 20 and 64. The hosted regression also forces
queue overflow with 96 siblings and two independent ignore files.

## Retained build and outstanding losses

53e98b54 keeps the descriptor exhaustion fix. It restores the original
worker scheduling and directory opening strategy. The final run won
149/168 integrated and 151/168 standalone. All 176 warm comparisons
won, as did 124/160 cold. The [history](history.md) records all 36
losses including 34 with overlapping sample ranges. Seven synthetic
and 29 production comparisons lost. There were no wide-frontier losses.

The prior 39 cold losses and this run's 36 came from different hosts.
The paired control won 302/336 on this host. The candidate directly
beat that control on 40/80 integrated and 49/80 standalone cold rows.
Median paired cold changes were −0.004 ms and −0.224 ms respectively.
Warm changes were +0.056 ms and +0.128 ms with only 22 and 17 direct
wins out of 88 each. Retain the correctness fix without claiming an
overall speedup.

| Cold search | Workers | kujo find ms | Kujo fd ms | Blood ms |
|---|---:|---:|---:|---:|
| Generated default | 8 | 22.019 | 20.800 | 21.935 |
| Linux 6.12 regex | 8 | 304.083 | 302.933 | 307.903 |
| Kubernetes 1.32 default | 1 | 709.967 | 694.727 | 707.422 |
| Linux 6.12 traversal-only | 1 | 839.037 | 829.327 | 831.640 |

All six new runs passed 192 fd comparisons each and failed only the
strict speed gate. Final contracts passed 34 Linux Find, 23 Linux grep
and 16 Windows Find tests. Separate walker suites passed
[227 Linux](linux-walker.txt) and [223 macOS](macos-walker.txt) tests.

## Replay from repository root

The analyses compare each trial to the previous path recycling run
and to its own same-host control. Bash replay checks complete outputs,
scorecards, per-sample reports and history from the archives.

```bash
set -eu
d=docs/find/evidence/ordinary-runtime/solo
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar xzf "$d/../reuse/paths.tar.gz" -C "$tmp"
inputs=("$tmp/paths-linux")
for name in solo siblings private ancestors retry isolated; do
  tar xzf "$d/$name.tar.gz" -C "$tmp"
  inputs+=("$tmp/$name-linux")
  python3 scripts/native_find_scorecard.py "$tmp/$name-linux" > "$tmp/$name-scores.md"
  cmp "$tmp/$name-scores.md" "$d/$name-scores.md"
  python3 scripts/native_find_scheduling.py "$tmp/paths-linux" "$tmp/$name-linux" --serial > "$tmp/$name-analysis.md"
  cmp "$tmp/$name-analysis.md" "$d/$name-analysis.md"
done
python3 scripts/native_find_history.py "${inputs[@]}" > "$tmp/history.md"
cmp "$tmp/history.md" "$d/history.md"
```
