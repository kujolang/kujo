# Kujo versus the original Language Index field

[Main regression check](LANGUAGE_INDEX_MAIN.md) · The final native build scored 73.87 versus 73.86 for the performance branch in a separate paired run.

**Edit distance dropped from 3.413 to 0.909 ms per 160 answers.**
Native Kujo finished ahead of C and C++ on that task in all three trials.
It also beat both on 95 of 96 tasks for wall and CPU in every trial.
Partition was the only exception, within 1.8% of C's wall time.

The new median index was **73.37**, up from **72.77** for the same-host
Phase 5 control. Replacing only Kujo in the original 94-entry field
would place it **fourth**, behind BuildLang (78.30) and ahead of Omega
(71.03). That estimate held after dropping any one family. **Published
edition 12 Kujo remains 69th at 22.57.** This experimental Linux x86-64
executable has not been submitted.

[All 96 tasks, CSV](../benchmarks/language-index/evidence/linux/edit-final/tasks.csv) ·
[Edit-distance report](LANGUAGE_INDEX_EDIT.md) ·
[Checklist](LANGUAGE_INDEX_ROADMAP.md#edit-distance-follow-up) ·
[Replay](../benchmarks/language-index/README.md#native-edit-distance-follow-up)

## After the edit-distance fix

Medians of three paired trials on the same AMD EPYC 7763. The first
three cost columns cover the full suite using upstream aggregation.
The last column isolates edit distance. Compilation is outside timing.

| Implementation | Wall ms | CPU ms | Peak KiB | Index | Edit wall ms |
|---|---:|---:|---:|---:|---:|
| **Kujo optimized** | **0.352** | **0.261** | **53.83** | **73.37** | **0.909** |
| Kujo Phase 5 | 0.371 | 0.281 | 53.83 | 72.77 | 3.413 |
| C | 0.716 | 0.625 | 1,766.67 | 50.00 | 1.007 |
| C++ | 0.715 | 0.622 | 1,766.50 | 49.99 | 1.005 |
| Go | 2.188 | 1.790 | 2,161.33 | 40.22 | 3.751 |
| Rust | 1.974 | 1.292 | 2,175.99 | 35.93 | 2.493 |
| Python | 29.511 | 29.395 | 15,395.67 | 22.24 | 61.412 |

Every task had lower median paired wall and CPU costs than Phase 5.
Batch p95 fell 33.1%. Aggregate peak RSS was effectively flat, with
small increases on some tasks. Native time, memory and source scores
were 67.43, 97.00 and 55.68. The earlier 73.45 below came from a
different CPU and C reference. Use 72.77 for this before/after comparison.

## Phase 5 on one Linux host

Medians across three paired trials of the unchanged 96-program suite.
Wins count tasks where native Kujo used less wall time, CPU or peak RSS
than the row's implementation. Counts are medians across trials.

| Implementation | Wall ms | CPU ms | Peak KiB | Index | Native wins wall / CPU / RSS |
|---|---:|---:|---:|---:|---:|
| **Kujo native** | **0.195** | **0.141** | **54** | **73.45** | — |
| C | 0.428 | 0.370 | 1,895 | 50.00 | 90 / 90 / 96 |
| C++ | 0.428 | 0.370 | 1,895 | 49.98 | 90 / 90 / 96 |
| Kujo Phase 4 | 1.058 | 0.990 | 2,098 | 43.32 | 96 / 96 / 96 |
| Go | 0.951 | 0.765 | 2,161 | 42.94 | 95 / 94 / 96 |
| Rust | 0.984 | 0.636 | 2,308 | 37.34 | 95 / 92 / 96 |
| Python | 19.609 | 19.536 | 15,437 | 22.39 | 96 / 96 / 96 |

The [original Phase 5 panel](../benchmarks/language-index/evidence/linux/native-final/)
puts native **30.13 points above Phase 4** with unchanged source points.
Native scored 67.46 for time, 97.20 for memory and 55.68 for source.
These are separate medians of upstream scores. Edit distance was the
largest gap against C in every trial. The native run excludes compilation
and requires the experimental batch profile.

## Earlier Phase 4 comparison

| Configuration | Index | Time | Memory | Source | Position in original field |
|---|---:|---:|---:|---:|---:|
| Published Kujo 1.11.0 | 22.57 | 1.45 | 10.57 | 55.68 | 69 |
| Current source, no cache | 23.69 | 4.53 | 10.85 | 55.68 | ≈65 |
| Phase 2 artifact | 25.40 | 6.48 | 14.04 | 55.68 | ≈62 |
| Phase 3 light artifact | 40.54 | 18.22 | 47.73 | 55.68 | ≈39 |
| **Phase 4 light artifact** | **43.42** | **26.31** | **48.27** | **55.68** | **≈31** |
| Original fifth place, H0 | 69.57 | 50.10 | 90.65 | 67.95 | 5 |

The four new rows use the same machine and the same Kujo source. The
published row came from different hardware and a different build. Each
estimated position replaces only the original Kujo score while holding
the other 93 scores fixed. The launcher and source command are distinct
choices. Phase 4 adds 2.88 points over Phase 3, mostly through faster
execution. The largest gain came in Phase 3 when the launcher reduced
both startup and memory use.

## Earlier nine configurations on one Linux host

Lower wall, CPU and peak RSS are better. Higher index scores are better.
The last column counts the tasks where Phase 4 used less wall time than
the named implementation. Each task has 160 answers per timed launch.

| Implementation | Wall ms | CPU ms | Peak KiB | Index | Phase 4 wall wins |
|---|---:|---:|---:|---:|---:|
| C++ | 0.429 | 0.364 | 1,894 | 50.02 | 0/96 |
| C | 0.432 | 0.365 | 1,895 | 50.00 | 0/96 |
| **Kujo Phase 4** | **1.091** | **1.012** | **2,029** | **43.42** | — |
| Go | 1.153 | 0.971 | 2,162 | 41.53 | 62/96 |
| Kujo Phase 3 | 1.722 | 1.643 | 2,074 | 40.54 | — |
| Rust | 1.026 | 0.658 | 2,303 | 37.08 | 38/96 |
| Kujo Phase 2 | 5.509 | 4.931 | 11,607 | 25.40 | — |
| Kujo source | 8.013 | 7.436 | 15,558 | 23.69 | — |
| Python | 20.974 | 20.890 | 15,464 | 22.35 | 96/96 |

**Rust finished sooner overall and used less CPU on all 96 tasks.**
Kujo's higher composite score reflects a shorter source entry and
lower peak RSS. Kujo beat Go on aggregate wall time, while Go used
less CPU overall. Phase 4 used less peak memory than Go, Rust and
Python on all 96 tasks. C and C++ beat it on every task for all three
runtime measures. The upstream C and C++ emitters generated identical
source text for this suite and used different compilers.

## Progress against fifth

Time, memory and source each contribute one third of the index.
With Kujo's source held at 55.68, matching C on time and memory would
give only **51.89**. To tie fifth, the time and memory scores must sum
to about **153.03**. Phase 4 achieved **74.58**.

- **Phase 4 passed** the Linux execution, allocation, correctness and
  Josephus recovery gates. The [Mac diagnostic](LANGUAGE_INDEX_PHASE_4.md#supplemental-macos-diagnostic)
  missed the timing targets and had excessive variation.
- **Phase 5 passed the aggregate gate.** Native time and memory sum to
  164.66. The original Phase 5 panel met the stricter task budgets on 75/96 for wall,
  79–81/96 for CPU and 96/96 for memory.
- **Publication remains open.** Confirm eligible commands, recheck the
  current field and qualify a supported release. The original fifth-place
  threshold plus the planned two-point margin is 71.57.

## Phase 4 evidence and limits

The [comparison job](https://github.com/kujolang/kujo/actions/runs/51625200676/job/159570650569)
used an Intel Xeon 6973P-C. It rebuilt C and C++ with GCC/G++ 13.3,
Rust with 1.100.1, Go with 1.26.11 and Python with 3.12.3. The
[receipts](../benchmarks/language-index/evidence/linux/field/) identify
every tool, emitted source and binary by digest. The four Kujo binaries
and artifact match the [Phase 4 qualification panel](../benchmarks/language-index/evidence/linux/vm-final/).
The ordinary CLI used the same network-only release profile as the other
Kujo builds. Bytecode compilation and native compilation are excluded
from timed execution. The ordinary source command pays its frontend
cost each time.

The [pinned upstream revision](https://github.com/ParkerrDev/language-index/tree/b17ba1b1cd7c8157bf80695a66cea4156b93a5c3)
supplies the emitters, fixtures, token counts, external meter and scorer.
Two sessions across 96 tasks and nine configurations verified 1,105,920
timed answers, plus warmups and separate RSS launches. Each task is
scored relative to C. The index averages within 24 families and then
across families. Ratios of headline medians do not reproduce it. The
separate three-pair VM panel is the basis for the engineering gates.
This comparison is one two-session measurement, so small differences
and the exact estimated rank may vary on another host.

<details>
<summary>Original edition 12 standings for all 94 entries</summary>

| Rank | Entry | Index | Time | Memory | Source |
|---:|---|---:|---:|---:|---:|
| 1 | Metal | 82.21 | 66.74 | 98.30 | 81.59 |
| 2 | Sweat | 80.69 | 65.91 | 97.87 | 78.29 |
| 3 | BuildLang | 78.30 | 64.13 | 98.21 | 72.55 |
| 4 | Omega | 71.03 | 63.57 | 96.14 | 53.38 |
| 5 | H0 | 69.57 | 50.10 | 90.65 | 67.95 |
| 6 | Ultra | 69.19 | 56.61 | 93.96 | 57.01 |
| 7 | Rattle | 63.61 | 54.38 | 88.28 | 48.18 |
| 8 | Truss | 58.68 | 40.86 | 88.28 | 46.88 |
| 9 | Pascal | 57.10 | 50.18 | 75.53 | 45.59 |
| 10 | Gig | 57.05 | 50.40 | 91.47 | 29.26 |
| 11 | Alien | 56.12 | 46.13 | 83.52 | 38.72 |
| 12 | Sigil | 54.84 | 33.86 | 87.99 | 42.66 |
| 13 | C | 50.00 | 50.00 | 50.00 | 50.00 |
| 14 | Omega (CathedralOS) | 48.30 | 19.12 | 96.30 | 29.48 |
| 15 | Blood | 48.12 | 45.59 | 50.68 | 48.09 |
| 16 | Pomarlang | 48.00 | 46.66 | 47.36 | 49.98 |
| 17 | With | 47.79 | 37.78 | 50.07 | 55.51 |
| 18 | ZeroLang | 47.16 | 42.77 | 53.67 | 45.04 |
| 19 | H | 47.06 | 43.76 | 44.11 | 53.30 |
| 20 | Modula-9 | 47.00 | 45.78 | 50.36 | 44.86 |
| 21 | Millipede | 46.84 | 15.46 | 80.86 | 44.19 |
| 22 | Nim | 46.29 | 41.36 | 45.91 | 51.59 |
| 23 | Objective-C | 45.93 | 41.96 | 46.79 | 49.03 |
| 24 | Koru | 45.47 | 47.76 | 53.93 | 34.71 |
| 25 | Zig | 45.30 | 46.19 | 47.75 | 41.97 |
| 26 | Kova | 45.23 | 39.27 | 48.15 | 48.27 |
| 27 | Goose | 45.03 | 39.68 | 44.91 | 50.51 |
| 28 | MoonBit | 44.95 | 40.93 | 44.32 | 49.61 |
| 29 | Ada | 44.58 | 43.02 | 48.37 | 42.35 |
| 30 | Fire | 43.99 | 47.27 | 51.84 | 32.86 |
| 31 | Quod | 42.75 | 35.71 | 44.95 | 47.60 |
| 32 | SEMAPRAX | 42.58 | 35.90 | 46.08 | 45.76 |
| 33 | D | 42.53 | 37.20 | 40.24 | 50.16 |
| 34 | Go | 41.79 | 24.71 | 50.55 | 50.09 |
| 35 | Intent | 41.78 | 32.48 | 45.39 | 47.46 |
| 36 | Tacit | 41.06 | 35.17 | 53.72 | 34.28 |
| 37 | Prove | 40.70 | 44.09 | 44.15 | 33.86 |
| 38 | NanoLang | 40.67 | 36.04 | 38.41 | 47.57 |
| 39 | Vow | 39.64 | 34.90 | 37.07 | 46.96 |
| 40 | Rust | 39.07 | 38.67 | 45.54 | 32.99 |
| 41 | OCaml | 38.86 | 36.74 | 39.00 | 40.83 |
| 42 | Vala | 38.76 | 34.56 | 36.77 | 44.94 |
| 43 | V | 38.42 | 27.04 | 36.79 | 51.43 |
| 44 | Raptor | 38.26 | 25.22 | 38.17 | 51.40 |
| 45 | C++ | 36.96 | 28.83 | 32.07 | 50.00 |
| 46 | Fortran | 36.85 | 32.08 | 39.38 | 39.10 |
| 47 | Lua | 35.63 | 15.66 | 41.76 | 49.46 |
| 48 | LLMLang | 35.33 | 24.55 | 40.20 | 41.24 |
| 49 | Aver | 35.23 | 33.36 | 43.30 | 29.02 |
| 50 | Faber | 32.93 | 20.24 | 30.43 | 48.14 |
| 51 | AICore | 32.60 | 20.31 | 27.09 | 50.38 |
| 52 | Hale | 30.67 | 16.44 | 27.71 | 47.86 |
| 53 | Crystal | 29.97 | 15.78 | 32.33 | 41.79 |
| 54 | Agentica | 29.17 | 11.48 | 21.73 | 54.29 |
| 55 | Dart | 28.90 | 13.84 | 23.38 | 49.47 |
| 56 | Codong | 27.94 | 9.82 | 18.70 | 55.30 |
| 57 | Ultraviolet | 27.71 | 15.58 | 24.09 | 43.47 |
| 58 | ilo | 27.68 | 3.29 | 17.18 | 62.57 |
| 59 | AWK | 27.62 | 7.17 | 26.77 | 48.91 |
| 60 | Swift | 27.22 | 14.66 | 17.17 | 49.83 |
| 61 | Lom | 26.56 | 2.43 | 25.81 | 51.45 |
| 62 | Perl | 24.84 | 6.10 | 22.62 | 45.79 |
| 63 | Lean | 24.33 | 14.59 | 17.71 | 40.68 |
| 64 | Bash/Shell | 24.11 | 1.22 | 29.75 | 41.35 |
| 65 | Lumen | 23.61 | 3.78 | 14.02 | 53.04 |
| 66 | F* | 23.55 | 12.28 | 19.66 | 38.70 |
| 67 | Tcl | 23.11 | 5.06 | 21.19 | 43.08 |
| 68 | Python | 22.84 | 2.28 | 12.04 | 54.19 |
| 69 | Kujo | 22.57 | 1.45 | 10.57 | 55.68 |
| 70 | Common Lisp | 21.89 | 10.70 | 11.16 | 43.81 |
| 71 | Scheme | 21.39 | 5.86 | 15.87 | 42.43 |
| 72 | Ruby | 21.14 | 1.10 | 10.87 | 51.45 |
| 73 | Astra | 20.51 | 0.17 | 9.34 | 52.02 |
| 74 | PHP | 20.33 | 4.08 | 8.75 | 48.17 |
| 75 | Calor | 20.08 | 2.12 | 6.67 | 51.44 |
| 76 | Goth | 19.88 | 1.84 | 21.20 | 36.60 |
| 77 | C# | 19.27 | 2.09 | 6.61 | 49.09 |
| 78 | Java | 18.46 | 1.49 | 4.99 | 48.90 |
| 79 | JavaScript | 18.35 | 1.63 | 3.65 | 49.76 |
| 80 | VibeLang | 18.12 | 1.63 | 3.65 | 49.07 |
| 81 | Visual Basic (.NET) | 17.61 | 2.11 | 6.64 | 44.08 |
| 82 | R | 17.46 | 0.24 | 2.74 | 49.40 |
| 83 | TypeScript | 17.31 | 0.46 | 2.40 | 49.07 |
| 84 | ll-lang | 16.96 | 1.58 | 5.88 | 43.41 |
| 85 | F# | 16.81 | 1.95 | 6.71 | 41.77 |
| 86 | Kotlin | 16.76 | 0.85 | 4.69 | 44.75 |
| 87 | Clank | 15.80 | 1.66 | 11.09 | 34.67 |
| 88 | Scala | 15.57 | 0.28 | 3.86 | 42.55 |
| 89 | Vera | 14.19 | 7.02 | 8.36 | 27.19 |
| 90 | Idris | 14.06 | 0.85 | 4.16 | 37.18 |
| 91 | AILANG | 13.40 | 0.69 | 3.22 | 36.29 |
| 92 | Haskell | 12.87 | 6.50 | 7.64 | 24.48 |
| 93 | Hot | 12.77 | 0.37 | 1.41 | 36.53 |
| 94 | BHC (Haskell) | 10.45 | 2.03 | 4.83 | 24.48 |

</details>
