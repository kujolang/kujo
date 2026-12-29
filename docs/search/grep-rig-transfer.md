# Rig filesystem experiments, 2026-12-29 UTC

**Keep the ordinary Kujo reader.** No tested replacement justified
integration. These are I/O controls, not new Kujo command timings.
The [last full release comparison](grep-segmented-probe.md) measured
39.76 and 40.28 ms on perf/grep-warm. This follow-up at d09017a4
tests whether eliminating the cost of opening files could be enough.

## What rawgrep actually opened

On the isolated fixture, strace recorded a failed no-atime device open
followed by one successful ordinary device open and zero C or header
path opens for each pattern and cache mode. With device access denied,
rawgrep 0.3.1 also tried the loop backing file. It returned 1 when
neither the device nor the image was readable, even though the account
could read the mounted files. For timing the image was private to root
and only the fixture device was group-readable by the dedicated test
account. Kujo must continue to enforce ordinary per-file access. A raw
device grant is not a substitute for those checks.

| rawgrep stats | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Default files searched | 398 | 204 |
| Default files skipped by Fragment Cache | 5,857 | 6,051 |
| Default MiB searched | 26.48 | 12.81 |
| --no-cache files searched | 6,255 | 6,255 |
| --no-cache MiB searched | 144.84 | 144.84 |

Even --no-cache reported 382/430 directory snapshot hits in the
traced regex run. See the [earlier trace](grep-rig-io.md) for the
different snapshot behavior there. Both modes matched sorted GNU
grep -Ern output including duplicates, removing one separator space,
1,015 and 645 lines. We found no evidence of fabricated results.

## Three separate series

Mean elapsed ms including launch. The column identifies the rawgrep
benchmark workload for comparison. Each command ran alone. Only
rawgrep produced complete search results. Open and copy controls
do identical work in both columns. Each series rotates six commands
and reverses order, six warmups and 60 measured rounds per pattern.
CSV labels default and off mean rawgrep default and --no-cache.

| [Descriptor tables](evidence/grep-rig-tables.csv) | TODO | Regex |
| --- | ---: | ---: |
| Shared, open only | 15.56 | 15.29 |
| Private, open only | 14.19 | 14.67 |
| Shared, read to EOF | 28.38 | 30.53 |
| Private, read to EOF | 28.13 | 29.76 |
| rawgrep default | 8.90 | 8.59 |
| rawgrep off | 24.96 | 30.55 |
| 80% of default | 7.12 | 6.87 |

The temporary probe enumerated once per invocation, retained open
parent directories and claimed eight entries at a time. Two threads
either shared the descriptor table or each called unshare(CLONE_FILES)
before a barrier. Only pre-existing directory descriptors were used
across workers. Both tried openat with no-follow, nonblocking, no
controlling terminal and close-on-exec, checked regular type by fstat,
optionally drained via 64 KiB pread until zero and closed each file.
Both verified the totals and failed on a mode-000 leaf. Private tables
won 54/60 and 51/60 open pairs but only 39/60 and 42/60 read pairs.
The gain cannot justify changing descriptor ownership across Rust
workers that exchange handles.

| [One contiguous input](evidence/grep-rig-transfer.csv) | TODO | Regex |
| --- | ---: | ---: |
| 16 KiB | 18.37 | 16.20 |
| 64 KiB | 17.15 | 15.53 |
| 256 KiB | 17.89 | 14.91 |
| 1 MiB | 17.98 | 16.74 |
| rawgrep default | 9.53 | 8.84 |
| rawgrep off | 27.62 | 30.39 |

The [transfer control](../../scripts/grep_transfer_floor.rs) split
a synthetic concatenation of all 151,880,057 bytes between two
descriptors. Even without traversal, per-leaf checks or matching,
these buffered copies exceeded twice the respective 7.62 and 7.07 ms
budgets. This is a diagnostic on one host and filesystem. Preparing
a flattened copy outside the timer would be invalid for Kujo search.

| [Read-only mappings](evidence/grep-rig-map.csv) | TODO | Regex |
| --- | ---: | ---: |
| Map per file, shared table | 119.07 | 109.21 |
| Map per file, private tables | 118.43 | 109.53 |
| Single mapped input | 23.48 | 22.19 |
| Buffered 64 KiB copy only | 18.78 | 15.69 |
| rawgrep default | 11.85 | 8.74 |
| rawgrep off | 29.21 | 32.01 |

The mapping prototypes used private read-only mmap and a 64-byte
AVX-512 first/last byte filter with full literal verification. They
counted 1,015 TODO and 664 _SUSPEND occurrences, including across the
two-worker split in the single input. The suffix alone does not
evaluate the regex. These controls include filtering and cannot
isolate page fault cost. Mapping a live file also risks a fault on
truncation. Neither prototype belongs in the runtime.

## Verification and reproduction

Rig Linux 7.0.0-48-generic x86-64, two vCPUs, 4 GB, shared machine,
warm OS pages, reused rawgrep home, two workers, same read-only ext4
Linux 7.3 drivers/net fixture and verified rawgrep binary as before.
CPU steal advanced by zero, one and two ticks respectively. Compare
within each series. Temporary C probes and timing drivers were
discarded. To repeat the standalone control on Linux x86-64 use a
private temporary directory and only the known static fixture.

```sh
rustc --edition=2021 --test scripts/grep_transfer_floor.rs -o "$D/test"
"$D/test"
rustc --edition=2021 -O scripts/grep_transfer_floor.rs -o "$D/transfer"
find "$NET" -type f -print0 | LC_ALL=C sort -z | xargs -0 cat > "$D/stream"
for n in 16 64 256 1024; do "$D/transfer" "$D/stream" "$n"; done
```

Two tests passed, all four sizes returned the exact byte count and
the unprivileged executable failed on a mode-000 file. Formatting and
diff checks passed. No runtime, API, dependencies, capabilities, AI
surface or CI changes. The full runtime suite and release benchmark
were skipped because no production candidate survived these controls.
