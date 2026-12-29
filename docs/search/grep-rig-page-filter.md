# Searching file pages inside a disposable Rig guest

On 2026-12-29 UTC two kernel filters reduced positional-read bytes by
81% and 91% on the two queries. Both increased mean search time.
Keep the existing Kujo reader. These are focused search builds from
8826a4ce. The [last full release comparison](grep-segmented-probe.md)
ran directly on Rig and should be kept separate.

## Timed searches

Mean (median) ms from immediately before opening the output sink
and forking through child exit. The target is 80% of the faster
rawgrep mean for each query, also subject to the 46 ms limit.

| [AVX2 series](evidence/grep-rig-avx2.csv) | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Kujo unchanged | 38.07 (35.37) | 40.70 (34.80) |
| Kujo with filter | 41.16 (38.19) | 44.66 (39.01) |
| rawgrep default | 10.20 (9.01) | 10.64 (9.00) |
| rawgrep --no-cache | 27.70 (25.40) | 35.55 (31.00) |
| Target | 8.16 | 8.51 |

| [AVX-512 with early exit](evidence/grep-rig-avx512.csv) | TODO | `[A-Z]+_SUSPEND` |
| --- | ---: | ---: |
| Kujo unchanged | 45.16 (41.36) | 36.50 (35.43) |
| Kujo with filter | 53.16 (44.32) | 46.54 (43.38) |
| rawgrep default | 14.33 (11.12) | 10.19 (9.71) |
| rawgrep --no-cache | 35.06 (30.87) | 33.82 (31.13) |
| Target | 11.47 | 8.15 |

Each series ran four warmups and 40 measured rounds per pattern,
rotating and reversing process order. CSV labels before, after,
rawgrep and off follow table order. The first filter beat its
unchanged build 4/40 and 7/40 times. The second won 13/40 and 1/40.
Guest scheduling varied. Compare within a series. The second series
changed both vector width and exit behavior.

## Work removed and work retained

| Separate strace checks | TODO | Regex |
| --- | ---: | ---: |
| Unchanged pread64 bytes returned | 153,387,670 | 152,899,083 |
| Filtered pread64 bytes returned | 29,239,993 | 13,977,494 |
| Confirmed misses | 5,857 | 6,057 |
| Files forwarded to Kujo | 398 | 198 |
| Numbered result lines | 1,015 | 645 |

Both filters gave the same counts. These are process-wide positional
reads, not all memory traffic. The filter still inspects file pages,
opens every file and transfers possible hits to the ordinary scanner.
The timing includes kernel calls, page handling and vector state
management. It does not isolate their individual costs.

Unlike the [earlier sendfile sink](grep-kernel-filter.md), the
experimental device accepted one request per eligible file containing
an already-open descriptor and the matcher's single required literal
of up to 32 bytes. It accepted no paths. The guest checked readable
regular files on a read-only filesystem, verified read ranges with
rw_verify_area and used splice_direct_to_actor to inspect page
fragments without copying the whole file to userspace. A first and
last byte comparison selected candidates for exact comparison.
The filter carried up to literal length minus one bytes across
fragments and required EOF for a miss. Possible hits, ambiguous
encoding prefixes and errors went to the ordinary Kujo reader.
The second variant stopped the transfer on a hit.

## Verification and limits

- Rig hosted a network-isolated two-vCPU, 1 GiB KVM guest running
  Linux 7.0.0-48-generic. Only the disposable guest loaded a module.
  No changes to Rig's kernel or host device permissions were needed.
  Both Kujo processes ran without block device access, cache or watcher.
  Only rawgrep 0.3.1 received group read access to the fixture device.
- The read-only ext4 disk held the same 6,255 Linux 7.3 drivers/net
  C and header files, 151,880,057 bytes. Warm OS pages, reused home,
  two workers, separate invocations, numbered output to /dev/null.
  Each series compared sorted pipe output including duplicates before
  and after timing, removing rawgrep's extra separator space. Regular
  file redirection disables Kujo's streaming path, so the counters
  above also used a pipe. Traces ran separately from timed samples.
- The guest checked eight literal placements around 64 KiB, a miss,
  unchanged descriptor offsets, denied mode-000 and path-only inputs,
  and denied raw disk access for the Kujo identity.
- Rust 1.96.0 cargo build --release used the repository search modules,
  path checks, signal helpers and vendored patches with a small CLI
  entry point. Both builds used the same dependencies. The temporary
  module and experimental Rust interface were discarded. Reproducing
  the timings requires rebuilding those prototypes. Neither belongs
  on a shared host. No runtime changes, new dependency or deployment
  requirement. No full suite or full release rebuild was run because
  neither experiment improved the focused comparison.
