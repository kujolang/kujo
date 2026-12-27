# Output preparation after the Linux grep file probe

**Decision.** Reverted 027ccde7 in ae26dd58. The experiment removed
allocations but lost more paired rounds than it won against the existing
Kujo build on both queries. The runtime remains at 36e7818b.

The [worker startup build](grep-worker-start.md) passed every file larger
than the 64 KiB plus BOM window to the record scanner, including misses.
For numbered tree output the scanner converted the path and reserved
space for a prefix even if it never printed a record.

In 027ccde7 a worker reused its output prefix vector for streamed files.
Each scan cleared the bytes and started with fresh formatting state. Plain
output built its prefix at the first selected record. Nothing survives
the search. The change does not discard or skip input.

## Measuring avoided work

Temporary optimized search drivers counted reservations before the
change and [observed capacity changes](evidence/grep-prefix-counts.csv)
around the path reservation afterwards. Instrumented runs were excluded
from timing. These counts concern only the printer prefix vector.

| Query | Previously reserved | Experimental paths formatted | Capacity increases in five runs |
|---|---:|---:|---:|
| TODO | 786 | 398 | 16 each |
| `[A-Z]+_SUSPEND` | 659 | 197 | 14–16 |

A temporary regression test mixed files with no hits and differently sized names
with hits after 70,000 bytes. It checked line numbers, byte offsets, NUL
path separators, custom field separators and the final unterminated line.

## Alternatives tested

* [Read controls](evidence/grep-prefix-io.csv) rotated 12 cases over
  36 rounds after four warmups. A temporary C driver split sorted paths
  across eight workers with parent directories open. Each opened every
  assigned regular file, read to EOF and checked its length. It verified
  151,880,057 bytes total. Case 0 used positional reads (64 KiB plus
  three bytes initially, 64 KiB thereafter) into a buffer 16 bytes past
  a page boundary. Cases 1–4 used offsets 0, 64, 256 and 2048. Cases 5–7
  used read, preadv and preadv2 with RWF_NOWAIT and ordinary fallback.
  Cases 8–10 used 128, 256 and 32 KiB. Case 11 requested one byte at the
  expected EOF. No method cut the 40.55 ms control mean by even 1%.
* [Search driver](evidence/grep-prefix-windows.csv) modes 0–4 used
  ordinary, page-aligned, 64-byte aligned, 256-byte aligned and sequential
  reads. Modes 5/6 tested 128/256 KiB buffers. Modes 7/8 also retained
  partial tails on a static fixture, unsuitable for live append semantics.
  None improved both means over 0.
* [Scanner trials](evidence/grep-prefix-scan.csv) combined returning to
  the prefilter after one miss (bit 1), classifying isolated candidates
  directly (bit 2) and deferring plain path preparation (bit 4).
  Modes 0 and 8 are controls. Only path deferral advanced, with additional
  buffer reuse to remove a measurable source of allocation.
  Both driver trials used 33 rotating rounds after four warmups with
  query order alternating. Pilot and full are prior unmodified controls.
* In the [55-round focused check](evidence/grep-prefix-check.csv), the
  uninstrumented search-only build moved from 47.11 / 50.02 ms to
  47.85 / 48.44 ms. Output matched. This did not show a uniform speedup.

## Full release decision

Linux x86-64 static builds used the same 6,255-file ext4 fixture as the
worker startup report in a fresh eight-vCPU Linux 7.3.0-9 VM. Kujo cache
and watcher were off and OS pages warm. Rawgrep 0.3.1 could read the
fixture device. The existing Rig CLI required authentication.
The [primary](evidence/grep-prefix-host.csv) and [repeat](evidence/grep-prefix-repeat-host.csv)
host measurements showed CPU limits of 46–55% after cooldown.

Each cell gives mean milliseconds for TODO / `[A-Z]+_SUSPEND`. The first
two series rotated the old five-tool order. The third alternated queries
and used every order of the four tools four times after four warmups.
All searches ran as new processes with stdout discarded during timing.
Output was checked before timing (1,015 / 645 numbered records).

| Tool | [75 rounds](evidence/grep-prefix-release.csv) | [5 × 15](evidence/grep-prefix-repeat.csv) | [96 rounds](evidence/grep-prefix-orders.csv) |
|---|---:|---:|---:|
| v1.11.0 | 52.55 / 231.45 | 62.99 / 275.07 | omitted |
| Retained Kujo (main slot) | 42.63 / 46.23 | 57.33 / 56.86 | 51.66 / 55.12 |
| Experiment (candidate) | 44.41 / 48.11 | 56.22 / 58.64 | 52.75 / 54.20 |
| rawgrep | 26.06 / 28.52 | 38.34 / 38.05 | 35.84 / 36.41 |
| rawgrep --no-cache | 44.53 / 51.54 | 56.62 / 61.77 | 57.41 / 61.72 |

Against rawgrep --no-cache the retained build won 155 / 195 of 246
rounds per query. The experiment won 149 / 194 respectively. Against
the retained build it won only 105 / 121. Despite fewer allocations
there was no reliable overall improvement. A [worker sweep](evidence/grep-prefix-threads.csv)
with 44 rounds per query compared automatic selection to -j5 through
-j12. No explicit count beat the automatic median on both queries.

## Balanced confirmation

The updated Rust harness prints paired wins before sorting and computes
even medians using both central values. The Linux harness passed three
tests, including the ten-round order check. The experimental driver
passed 115 focused tests (116 with worker EOF enabled), and its static
binary passed 24 CLI and six native contracts.

For the [final 100 rounds](evidence/grep-prefix-balanced.csv) the
retained binary ran in the candidate slot and the experiment in main.
The host was heavily loaded (one-minute load 109.94 immediately after
timing). Retained Kujo averaged 119.90 / 93.28 ms, rawgrep 53.51 /
55.18 and rawgrep --no-cache 135.42 / 103.97. Retained Kujo beat
the experiment in 51 / 53 rounds and uncached rawgrep in 60 / 55.
Across all four series it beat uncached rawgrep in 215 / 250 of 346
rounds per query and default rawgrep in 17 / 20. Both performance gates
remain open. These counts describe paired observations on one variable
host and are not predictions of another machine's win rate.

The build script was `scripts/build_linux_release.sh`. SHA-256 for final8
was `693aa301ba96bcf74ca13dc2850555353205368ee87a310c66758c97c0a6f7db`
and for final9 `6ff175c1ee3833327a023be7867b0f3cb4c53b44c4736ccce9cfba6f6f1d574b`.

```sh
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o balanced
RUNS=100 REQUIRE_WIN=1 ./balanced ./release ./final9 ./final8 ./rawgrep corpus/drivers/net --uncached
```
