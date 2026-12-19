# Native Find directory I/O qualification

The ordinary Linux build still misses the strict 336/336 gate. Each row
compares median elapsed time against Blood bfd after output validation.
Each host also ran control 660ab47e. Host and storage variation make the
control essential. The [previous run](https://github.com/kujolang/kujo/actions/runs/49894139324)
won 277/336, leaving 59 losses.

| Trial and logs | kujo find /168 | fd /168 | Total /336 | Control /336 | Previous losses now won | New losses |
|---|---:|---:|---:|---:|---:|---:|
| [Elapsed time](https://github.com/kujolang/kujo/actions/runs/49913075190) | 149 | 160 | 309 | 300 | 48 | 16 |
| [CPU-aware, retained](https://github.com/kujolang/kujo/actions/runs/49925514941) | 143 | 150 | 293 | 287 | 43 | 27 |
| [Worker layout](https://github.com/kujolang/kujo/actions/runs/49936806723) | 142 | 153 | 295 | 301 | 38 | 20 |

| Retained 12ea9123 | Warm /88 | Cold /80 | Faster than control cold /80 | Median cold delta vs control |
|---|---:|---:|---:|---:|
| kujo find | 86 | 57 | 53 | −0.348 ms |
| fd | 82 | 68 | 48 | −0.202 ms |

## Why this version

In the retained single-worker wide tree trace, 8,210 getdents64 calls
took 410.681 ms cold and 45.002 ms warm. Blood made 8,198 calls taking
442.681 and 43.983 ms. Both spend much of the cold walk waiting for
directory reads. These are traced syscall totals collected after timing.
Tracing changes scheduling and can trigger worker promotion. It cannot
establish untraced launch counts or explain every loss.

Elapsed time alone promoted small cached walks during CPU-intensive ignore
processing. Warm eight-worker source default rose from 1.008 to 1.382 ms
integrated and 0.965 to 1.326 ms standalone. The retained version subtracts
thread CPU time before releasing queued siblings after 150 µs of waiting.
Descheduling also counts as waiting. It keeps the previous queue and record
thresholds if the clock is unavailable. It also groups ignore parsing helpers,
reducing default cached executable pages from 458 to 329 and 333 to 287.
The two changes were measured together. Warm default times were 1.037 and
1.004 ms against controls of 1.025 and 0.978 ms. Standalone still lost
warm comparisons against its control, with a median increase of 0.019 ms.
The extra worker layout lost six wins against control and was reverted.

Six rows lost across all four runs, all integrated. They were warm source
default at one worker, cold source and generated default at eight, and
cold single-worker Linux regex plus Kubernetes extension and regex.
The retained run lost 16 of the original 59 and another 27 elsewhere.
Repeating until a favorable host appears would overstate performance.

## Evidence and replay

Each run passed 192 fd differential cases, 27 Linux Find tests, 23 Linux
grep tests and 16 Windows contracts. All three strict speed gates failed.

| Commit | Timings | Loss transitions and syscalls | Pages | Cold | Raw logs |
|---|---|---|---|---|---|
| 5e6101e8 | [scores](latency-scores.md) | [analysis](latency-analysis.md) | [pages](latency-pages.md) | [cold](latency-cold.md) | [archive](latency.tar.gz) |
| 12ea9123 | [scores](offcpu-scores.md) | [analysis](offcpu-analysis.md) | [pages](offcpu-pages.md) | [cold](offcpu-cold.md) | [archive](offcpu.tar.gz) |
| f9ddaa95 | [scores](peers-scores.md) | [analysis](peers-analysis.md) | [pages](peers-pages.md) | [cold](peers-cold.md) | [archive](peers.tar.gz) |

From the repository root, regenerate the retained comparison with the
existing Python qualification scripts.

```sh
d=docs/find/evidence/ordinary-runtime
tmp=$(mktemp -d)
tar xzf "$d/pages/helpers.tar.gz" -C "$tmp"
tar xzf "$d/directory-io/offcpu.tar.gz" -C "$tmp"
python3 scripts/native_find_scheduling.py "$tmp/helpers-linux" "$tmp/offcpu-linux"
python3 scripts/native_find_scorecard.py "$tmp/offcpu-linux"
```
