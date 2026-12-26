# Archived subset run · 2026-12-23

**Do not use these results for GNU-equivalent claims.** This run predates the
decision to require full drop-in parity. It covers the limited programs at
[bb505ae5](https://github.com/kujolang/kujo/tree/bb505ae5/benchmarks/tiny-builds).
The [compatibility candidates](../compat) are separate programs. Never pair
their pass counts with the prototype sizes or speeds.

## Evidence and measurement

The compiler host used Rust/Cargo 1.96.0, the locked dependencies, development
profile with debug information and incremental compilation disabled, and
`--no-default-features --features runtime-network`. The ELF backend has one
emission mode. Rebuilding with an empty tool path produced identical bytes.
The Ubuntu 24.04.4 x86-64 guest had 2 virtual CPUs and 2 GiB RAM, with no Kujo
installed. Other builds shared the host during parts of this run. The VM was
not isolated or CPU-pinned. These observations have no independent replication.

[Checks](checks.txt) include output, status, stderr presence and SHA-256.
The encoder places 120 bytes of headers before instructions, followed immediately
by literal data. No strip, packing or padding stage. File lengths exclude the
host compiler, source, allocated disk blocks and memory. GNU references are
distribution packages with an interpreter and dynamic segment. Their shared
objects are excluded from the recorded path sizes.

| Prototype | Header B | Code B | Literal B | File B |
|---|---:|---:|---:|---:|
| cat | 120 | 331 | 10 | 461 |
| wc | 120 | 2,205 | 18 | 2,343 |
| wc-l | 120 | 827 | 12 | 959 |
| grep | 120 | 1,829 | 11 | 1,960 |

[Raw JSON lines](raw.jsonl) include hashes, exact argv, first warmups, seven
alternating trials and medians. Each observation gives wall nanoseconds, user
and system microseconds, and wait4 peak RSS in KiB. RSS includes the parent
process high-water mark around exec and cannot distinguish these binaries.
No memory or cold-start claim. No outlier exclusion. Timed commands have a
240-second limit. Warm tmpfs inputs use seed 2301, 100-byte synthetic ASCII
records and LC_ALL=C. Stdin redirects a regular file. Pipe checks are separate.

The 1,000,000,000-byte corpus was used for cat, literal ERROR search and
wc -l. The default wc also matched the gigabyte counts (10,000,000 lines,
50,000,000 words, 1,000,000,000 bytes) by path and stdin. Default wc timing
used the first 32,000,000 bytes. No timings for the line-only variant.
Output hashing happens outside timed regions. Both cat implementations first
streamed the entire input to a checksum and were timed with /dev/null as sink.
Both grep and wc wrote to temporary regular files and every result was hashed.
No speed ranking is inferred from this run.
