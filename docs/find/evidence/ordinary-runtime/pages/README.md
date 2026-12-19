# Linux discovery page attribution, version 1

The control is b21aaf2d, default release features plus find-fd. Each complete run builds both revisions with the same Cargo flags and verifies listings before timing. A win requires a strictly lower median than pinned Blood bfd 0.1.2 on that runner. A different host or run can change the control's score. No diagnostic changes the timed commands.

| Candidate | Integrated vs paired wins /168 | Standalone vs paired wins /168 | Cold losses vs paired /160 |
|---|---:|---:|---:|
| [Separate optional engines](https://github.com/kujolang/kujo/actions/runs/49875455183) | 102 vs 103 | 116 vs 127 | 96 vs 93 |
| [Trace-derived placement and worker batching](https://github.com/kujolang/kujo/actions/runs/49879412170) | 129 vs 97 | 141 vs 109 | 54 vs 105 |
| [Allocator, CPU initialization and walker helpers](https://github.com/kujolang/kujo/actions/runs/49894139324) | 135 vs 107 | 142 vs 125 | 48 vs 87 |

- Retained cb80f01b — [all 168 rows](helpers-scores.md), [cold differences](helpers-cold.md), [file-backed pages](helpers-pages.md), [raw Linux and Windows evidence](helpers.tar.gz).
- [Layout-only run](https://github.com/kujolang/kujo/actions/runs/49876579843) lost contact with the Linux runner during wide-frontier qualification. Only the Windows artifact survived. No Linux scores were assigned.
- Optional engines only — [all rows](optional-scores.md), [cold differences](optional-cold.md), [pages](optional-pages.md), [raw](optional.tar.gz). Rejected.
- Trace-derived placement plus opt-in batching — [all rows](batched-scores.md), [cold differences](batched-cold.md), [pages](batched-pages.md), [raw](batched.tar.gz).
- [Initial batching run](https://github.com/kujolang/kujo/actions/runs/49877504370) failed an existing contract requiring the general walker to launch peers on the second branch. It produced no timings. Find now explicitly requests batching. The original assertion and a new deep-chain and wide-frontier test both pass.

## What occupied the file cache

One cold source-tree first match on run 49879412170, in 4096-byte pages. Code combines the ordinary text and entry sections. Data combines ordinary read-only data and grouped constants. Other includes headers, writable segments, boundary pages and unwinding data. This comparison counts the executable cache, including speculative reads. It is separate from the number of translations present at process exit.

| Executable | Code | Data | Runtime interior | Other | Cached total | Present at exit |
|---|---:|---:|---:|---:|---:|---:|
| Original kujo find | 443 | 102 | 12 | 76 | 633 | 411 |
| Revised kujo find | 216 | 82 | 13 | 78 | 389 | 244 |
| Original Kujo fd | 304 | 71 | 0 | 42 | 417 | 314 |
| Revised Kujo fd | 170 | 71 | 0 | 75 | 316 | 226 |
| Blood bfd | 335 | 40 | 0 | 41 | 416 | 376 |

The original integrated executable cached 217 more pages than Blood. The 12 interior runtime pages were contiguous at its leading edge. Code and constants dominated. Moving code reduced first-match cache use by 244 pages integrated and 101 standalone. Both commands won all eight cold first matches and all eight cold version checks. Default discovery remained costly at 576 and 435 pages versus 424. Per-file offsets in the archive distinguish libgcc_s on Kujo from libm on Blood. Both also mapped libc and the loader.

The independently timed reduced probe used the same Find sources on Linux x86-64, a disposable ext4 volume backed by RAM, executable-only eviction and 21 interleaved measured samples. [Linker probe](entry-narrow.log) and [worker probe](workers-final.log) are diagnostics. The latter compared the scheduling change before opt-in isolation and found a dense tree slowdown from 6.754 to 6.936 ms. [Local contracts](tests-final.log) cover the final opt-in. Only ordinary hosted builds count toward qualification.

## Final ordinary build

On run 49894139324 the integrated first-match executable cache fell from 633 pages to 263, including 137 code and 62 constant pages. The standalone fell from 417 to 191, including 110 code and 43 constant pages. Blood cached 416. No interior runtime page was cached on any of the six integrated traces. Shared library page counts remained similar. The linker map rebuild matched the measured executable byte for byte. The build still has the full runtime and performs CPU detection.

| Cold first match | Paired wins | New wins | Median difference vs paired | Median difference vs Blood |
|---|---:|---:|---:|---:|
| kujo find | 0/8 | 8/8 | −3.693 ms | −1.628 ms |
| Kujo fd | 6/8 | 8/8 | −3.213 ms | −3.472 ms |

Both won all eight cold startup cases. Remaining cold losses were 26 integrated and 22 standalone. In 17 and 22 of those losses respectively, both median major faults and median filesystem input blocks were lower than Blood's. These process counters cannot distinguish device latency, scheduling delays or traversal order. On production trees alone the 11 integrated losses had a median wall gap of 9.197 ms, the 14 standalone losses 3.273 ms. The next measurement should separate directory and metadata wait times from command startup. The 1-million-entry warm set also regressed to 7/8 and 6/8 against paired 8/8 for both.

All 336 candidate comparisons had matching verification results. All 192 fd differential checks passed alongside 26 Linux Find, 23 Linux grep and 16 Windows Find contracts. The strict speed gate failed. ShipCheck checks repository metadata only.
