# Integer keys, checked arithmetic and startup against v1.11.0

Follow-up to the [callback comparison](ZERO_UNSAFE_SPEED.md). The tested
runtime is `d90afb6d` on `refactor/zero-unsafe-rust`. The second run at
`bfb9be47` changes the ZIP fixture and CI validation only. All comparisons
use v1.11.0 (`82c79a67`), with the existing native JIT and three explicit
unsafe blocks on the branch. The branch reports 1.10.0.

## Targeted checks on Intel macOS

The [same build settings and control binaries](ZERO_UNSAFE_V111_VERIFICATION.md#macos-performance)
were used throughout. Each result is the median of paired elapsed-time
changes, with alternating launch order and two discarded warmup pairs.
Negative means faster. VM and JIT columns use the in-script timer. The
JIT flag allows VM fallback.

| Change | Workload | VM | JIT requested |
| --- | --- | ---: | ---: |
| [Borrow scalar dictionary hits](evidence/zero-unsafe/launch/keytest.csv) at `dc436370` | Integer keys | −17.01% | −35.92% |
| [Repeat](evidence/zero-unsafe/launch/keys2.csv) | Integer keys | −17.38% | −36.57% |
| [Skip redundant global reads](evidence/zero-unsafe/launch/arithtest.csv) at `6c1f113d` | Checked arithmetic | −22.50% | −16.14% |
| [Final build](evidence/zero-unsafe/launch/launch.csv) | Integer keys | −17.22% | −38.44% |
| Final build | Checked arithmetic | −22.57% | −17.46% |
| Final build | Nested callback | −33.12% | −25.83% |
| Final build | Owned collections | −12.92% | +1.72% |
| Final build | Scalar recursion | +0.32% | +1.24% |

Each row uses 20 pairs per mode. The targeted checks selected the relevant
cases from the paired harness. The arithmetic selection ran twice and the
saved file retains the second set. The full run covered all 16 cases,
including sustained CLI calls (−21.81%). Host load varied. The arithmetic
change avoids a global lookup when the target is already resolved and
reuses the dispatch debug flag. The arithmetic operations and overflow
checks are unchanged. JIT traces showed compiled functions and VM fallback
in the outer script loops, so the timing includes both.

## Startup

The startup changes share the Rust DEFLATE backend, use v1.11.0's packed
Unicode and HTML tables and take the plain-script path for unambiguous
arguments. Options still go through Clap. On supported Unix targets the
synchronous VM uses a guarded 64 MiB stack without starting two threads.
The binary remains self-contained with no separate runtime installation.

| Mac process wall time | Pairs | Version | Short script |
| --- | ---: | ---: | ---: |
| [Targeted](evidence/zero-unsafe/launch/launch-short.csv) | 40 | +3.86% | +1.57% |
| [Full run](evidence/zero-unsafe/launch/launch.csv) | 20 | +3.54% | −6.13% |
| [Matched paths](evidence/zero-unsafe/launch/swap1.csv) | 120 | +2.62% | +1.60% |
| [Paths reversed](evidence/zero-unsafe/launch/swap2.csv) | 120 | +3.25% | +2.72% |

Both longer checks used the same two binaries copied into equal-length
paths. The short script prints 42. Its median wall times with paths reversed
were 22.66 ms for v1.11.0 and 23.07 ms for the branch. Pair-to-pair
dispersion exceeds the differences. These samples do not establish parity.

Raw samples and summaries are in the [evidence directory](evidence/zero-unsafe/launch).
Use `node paired.cjs BASE_DIR BRANCH_DIR startup.json 120 --startup-cli`
from the harness directory to repeat the two startup cases. Swap the
two executable paths for a second run, keeping the baseline first.

## Correctness

The first run had one fixture mismatch in both modes on both systems.
The Rust DEFLATE backend encoded the same ZIP fixture in 177 bytes
instead of 175. Commit `005109f8` restores v1.11.0's fixture for both
encoders and compares the extracted file with its original contents.

The [final Linux regression job](https://github.com/kujolang/kujo/actions/runs/51509640557/job/159187705368)
passed [4,881 Rust tests](evidence/zero-unsafe/launch/regression.json),
including all seven prior regressions, with 30 ignored. The Mac passed
[278 integration tests](evidence/zero-unsafe/launch/mac-tests.csv) and
two image tests. Both hosts passed 150 fixtures and skipped 11 in each
of VM and dual mode. Native Windows performance was not measured.

## Linux x64 release comparisons

The [first performance job](https://github.com/kujolang/kujo/actions/runs/51507540334/job/159180776957)
and [repeat](https://github.com/kujolang/kujo/actions/runs/51509640557/job/159187704752)
each built v1.11.0 and the branch on the same hosted runner using their
locked release settings. The two jobs used different hosts. Both release
summaries were recomputed from the samples. The script and startup
binary hashes matched their respective release comparisons.

| In-script time, median paired change | First | Repeat |
| --- | ---: | ---: |
| VM integer keys | −10.19% | −9.75% |
| JIT integer keys | −35.89% | −35.67% |
| VM checked arithmetic | −24.02% | −21.93% |
| JIT checked arithmetic | −16.34% | −13.05% |
| VM callback | −22.41% | −20.48% |
| JIT callback | −18.82% | −16.51% |
| VM owned collections | −7.37% | −8.91% |
| JIT owned collections | +1.99% | +0.10% |
| VM scalar recursion | −2.22% | −2.20% |
| JIT scalar recursion | +0.71% | +0.50% |

All ten scripts finished faster end to end in every pair on Linux.
With the same Node harness, the short script took 88.60% less time
in the first run and 89.46% less in the repeat (3.14 vs 29.58 ms).
Version-only startup took 68.54% and 66.95% longer in that harness.

The separate release suite compares process medians across 11 runtime
or 21 static pairs. On both hosts the branch was faster in 23 of 24
cases. Sustained calls improved 39.73% and 37.90%. Version-only startup
was slower in all 42 pairs, taking 2.180 vs 0.945 ms in the first job and
1.488 vs 0.702 ms in the repeat. The release and Node harnesses have
different process timing overheads. Compare within each harness.

[First samples and summaries](evidence/zero-unsafe/launch/linux-first)
(artifact 17738935520) · [Repeat samples and summaries](evidence/zero-unsafe/launch/linux-repeat)
(artifact 17739495572).

## Remaining constraints

Across-the-board parity is still open. The branch handles version flags
before runner setup. The Linux loader still processes 75,108 relative
relocations compared with 3,999 for v1.11.0, which defers runtime loading.
The [repeat loader trace](evidence/zero-unsafe/launch/linux-repeat/loader.txt)
recorded 315,408 vs 93,132 cycles inside the loader, collected separately
from the benchmark. This accounts for some of the launch cost. It does
not explain the entire wall-time difference. The branch retains single-file
installation and avoids importing the release's unsafe dynamic loader.
A separate launcher would need an installation and upgrade decision.
