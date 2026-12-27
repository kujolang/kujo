# How rawgrep avoids per-file opens

On 2026-12-27 the [Rig comparison](grep-rig.md) was repeated with file
descriptor tracing on the same two-vCPU Linux 7.0 guest. One successful
read-only open of the isolated ext4 loop device supplied the filesystem
data for each rawgrep search. Zero C or header files were opened by path.
Kujo opened all 6,255 individually. The old 38–41 openat calls were
process-wide counts including failed calls. They vary with startup and
cache state. They do not measure how many files were searched.

[Rawgrep's design](https://rakivo.github.io/rawgrep-website/#design)
describes reading the filesystem structures on the partition directly.
The [public repository](https://github.com/rakivo/rawgrep) does not
include the implementation. We checked the released Linux x86-64 0.3.1
binary, SHA-256
`be60d1f23e68e057935d390cda545af67ad74a7659892811f63c3ca7aa1a9606`.

## What cache off means

[The benchmark notes](https://rakivo.github.io/rawgrep-website/#bench)
explicitly say `--no-cache` disables the Fragment Cache. Directory
snapshots and binary verdicts remain eligible. The traces showed
attempts to open both auxiliary files returning ENOENT, and a successful
open of the device stale-page memo. Statistics reported **zero of 430**
snapshot hits in all six rawgrep checks. Enabling a cache does not mean
it helped on this tree.

We also ran `--no-cache --no-binary-cache --no-cache-write --cache-dir DIR`
with a separate empty directory. It held zero files afterward. All three
modes matched Kujo's sorted numbered output including duplicates on both
patterns. The stricter check and `--no-cache` each reported searching
6,255 files and 144.84 MiB. With the Fragment Cache warm, rawgrep searched
398 files (26.48 MiB) and 204 files (12.81 MiB). We found no evidence of
fabricated results or missing matches on these tests. These checks cover
a static tree and two queries. They do not establish equivalence on live
edits, inaccessible files or arbitrary regexes.

## Descriptor evidence

Unprivileged runs on a dedicated, read-only ext4 loop mount used
`strace -D -ff -qq -s 0 -yy -e trace=pread64,open,openat,openat2,fstat,close`
with a separate output file per thread. Count all three open calls,
including failures, and count accepted descriptors separately. Sum
successful pread64 returns on the fixture loop descriptor for rawgrep
and on fixture file descriptors for Kujo. These are userspace transfers
and include raw filesystem metadata or repeated bytes as applicable.
Keep tracing and rawgrep `--stats` outside timing. Traces used the earlier
Kujo release build d7e7143e. The number of files searched comes from
separate stats runs.

| Tool | Pattern | Open attempts | Successful | Data preads including EOF | Bytes returned |
| --- | --- | ---: | ---: | ---: | ---: |
| rawgrep default | TODO | 27 | 17 | 1,600 | 32,139,304 |
| rawgrep default | regex | 27 | 17 | 1,332 | 17,793,474 |
| rawgrep --no-cache | TODO | 26 | 16 | 7,857 | 156,265,337 |
| rawgrep --no-cache | regex | 26 | 16 | 7,853 | 156,248,953 |
| rawgrep stricter check | both, each | 26 | 16 | 7,851 | 156,240,761 |
| Kujo | TODO | 6,715 | 6,691 | 13,347 | 151,929,242 |
| Kujo | regex | 6,720 | 6,695 | 13,347 | 151,929,242 |

The [permissions documentation](https://rakivo.github.io/rawgrep-website/#permissions)
explains the access needed for a partition scan. The test account could
read only the disposable fixture device among the host's block devices.
Kujo keeps ordinary directory-relative opens, no-follow checks and regular
file validation. Giving a general-purpose runtime direct access to the
underlying volume would bypass per-file permission checks and would
require independent handling of filesystem consistency.

## Fresh home control

The [harness](../../scripts/grep_head_to_head.rs) now checks output again
after the timed series in `--uncached` mode. For an additional first-use
control set `GREP_BENCH_FRESH_HOMES` to a new absolute directory outside
the fixture. The harness creates a private subdirectory for every process,
including verification and warmups, and sets HOME and XDG_CACHE_HOME
before starting its timer. The caller owns cleanup after any background
work has finished. This isolates state stored in those directories. The
OS page cache remains warm, and processes could use other shared state.

```sh
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
GREP_BENCH_FRESH_HOMES="$PWD/homes" RUNS=20 REQUIRE_WIN=1 \
  ./gate ./release ./previous ./candidate ./rawgrep corpus/drivers/net --uncached
```
