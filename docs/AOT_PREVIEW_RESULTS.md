# Experimental Linux x86-64 preview · 2026-12-24

All three examples matched the VM and passed their
[predeclared budgets](https://github.com/kujolang/kujo/blob/81599f41e7329ed630f5cd0a1f2ed9e11ae58292/benchmarks/aot-preview/budgets.tsv).
This is a baseline for short, single-use programs. It measures process
startup, execution and I/O together. No conclusion about sustained compute,
large streams, other languages or GNU utilities follows from these runs.

| Program | Header B | Code B | Literal B | File B | Stack spills B | File limit B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| filter | 176 | 889 | 14 | 1,079 | 0 | 2,048 |
| spills | 176 | 3,550 | 12 | 3,738 | 88 | 6,144 |
| quote | 176 | 725 | 1 | 902 | 0 | 3,072 |

The header includes a 56-byte non-executable stack declaration in addition
to the 120 bytes needed for the ELF header and load segment. Code includes
input validation, checked operations and stream handling where used. Stack
slots occupy memory during execution. The pressure case also emits loads and
stores. The [historical pong](../benchmarks/aot-preview/pong.kujo) used
a different backend and permissions. Its 783 bytes are historical only.
Here the unchanged source fails at http_listen. The denied fixture fails
at print. Both return status 4 without creating a file.

| Program | Compile ms | Cold ELF ms | Cold VM ms | Warm ELF runs/s | Warm VM runs/s | Peak KiB compiler / ELF / VM |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| filter | 23.247 | 0.329 | 66.906 | 4,450.00 | 49.79 | 15,724 / 264 / 14,748 |
| spills | 24.269 | 0.323 | 65.856 | 4,333.80 | 50.18 | 15,580 / 264 / 14,780 |
| quote | 21.965 | 0.336 | 67.695 | 4,493.65 | 49.28 | 15,176 / 264 / 14,904 |

GitHub-hosted AMD EPYC 9V74, four virtual CPUs, Ubuntu 24.04.5,
Linux 7.0.0-1020-azure, Rust 1.96.0. The release host uses thin LTO,
16 codegen units, locked dependencies and only experimental-aot enabled.
It loads libc and libgcc_s. The emitted programs have no dynamic dependencies.
The baseline runs the same CLI with `./kujo run --vm filter.kujo <filter.in`
and equivalent commands for spills and quote. Compare with `./filter <filter.in`.

Times are medians of 11 launches. Cold samples request file cache eviction
without flushing all OS caches. Warm rates use 31 new processes per engine
in alternating order. Peak RSS is the maximum of three GNU time readings.
See the [method](../benchmarks/aot-preview/METHOD.md) and the sample
standard deviations below. The highest cold VM sample for quote was 206 ms.

## Reproduction and evidence

Use [the pinned checkout](https://github.com/kujolang/kujo/tree/69e1d36252ca22d7db85dd873ee1292ce639a1f6)
and [source build steps](EXPERIMENTAL_AOT.md#phase-5-preview-measurements).
The [three-job workflow](https://github.com/kujolang/kujo/actions/runs/51651067009)
built and measured the kit, verified checksums and rebuilt the programs
on a separate runner without a checkout. A third runner executed them
with an empty environment and no Kujo installation. The [temporary kit](https://github.com/kujolang/kujo/actions/runs/51651067009/artifacts/17796386112)
requires GitHub access and expires January 23, 2027. It includes the host,
source, raw samples and provenance. No GitHub release was created.
Public download and independent reviewer verification remain pending.

After extracting the CI zip, follow the [kit instructions](../benchmarks/aot-preview/README.md).
Verify SHA256SUMS against this digest before extracting either tarball.

```text
4ca63d4670333374420944f3ed2656e9efbb7ea5dbd860f83ee38f3ca58b2523  SHA256SUMS
```

Compare future runs on equivalent hardware with this baseline. Investigate
differences in each byte category, output and timing distribution. Document
any safety or compatibility cost before revising a budget.

## Original summaries

```tsv
workload	header_B	code_B	literal_B	elf_B	spill_B	compile_ms	compile_kib	elf_kib	vm_kib	elf_cold_ms	vm_cold_ms	elf_per_s	vm_per_s	budget
filter	176	889	14	1079	0	23.246605	15724	264	14748	0.329245	66.905686	4450.00	49.79	PASS
spills	176	3550	12	3738	88	24.268839	15580	264	14780	0.322546	65.855569	4333.80	50.18	PASS
quote	176	725	1	902	0	21.964678	15176	264	14904	0.335666	67.694903	4493.65	49.28	PASS
workload	mode	n	median_ms	mean_ms	sd_ms	min_ms	max_ms
filter	compile	11	23.246605	23.209495	0.560710	22.150874	24.220452
filter	elf_cold	11	0.329245	0.333124	0.024474	0.295585	0.367244
filter	vm_cold	11	66.905686	69.612758	6.973355	63.601588	83.972776
filter	elf_warm	31	0.250186	0.224719	0.050033	0.162926	0.298089
filter	vm_warm	31	20.037837	20.085458	0.213934	19.759328	20.651261
spills	compile	11	24.268839	24.240708	0.436533	23.465179	25.184413
spills	elf_cold	11	0.322546	0.381087	0.179303	0.300382	0.918803
spills	vm_cold	11	65.855569	72.600847	14.220522	64.581239	102.037779
spills	elf_warm	31	0.261133	0.230745	0.062719	0.161213	0.322626
spills	vm_warm	31	19.819368	19.927891	0.296283	19.557213	20.880166
quote	compile	11	21.964678	21.919423	0.318211	21.246197	22.351301
quote	elf_cold	11	0.335666	0.347643	0.067009	0.296767	0.543589
quote	vm_cold	11	67.694903	88.459650	42.688347	64.631530	206.209432
quote	elf_warm	31	0.241734	0.222536	0.053253	0.157327	0.323176
quote	vm_warm	31	20.257077	20.290664	0.268094	19.912939	20.876310
```
