# Reducing file validation work in uncached grep

In the [worker profile](grep-read-cost.md), opening a file took 14.2–14.5%
of worker time, validation took 5.0–5.1% and close took 6.2–6.3%. Those
spans overlap between workers. The full 26% is unavailable as a latency
saving because every file still needs to be opened and closed.

For filtered streaming walks on Linux x86-64, 1f889b9d asks the kernel
to enforce regular files during the directory-relative open. The
[Linux openat2 header](https://raw.githubusercontent.com/torvalds/linux/v7.3/include/uapi/linux/openat2.h)
defines OPENAT2_REGULAR above the 32-bit open flags. The lisy wrapper
accepts the full flags and returns an owned descriptor. No-follow,
nonblocking, close-on-exec and no-controlling-terminal flags still apply.
A failed call always goes through the usual open and descriptor check.
EINVAL, ENOSYS and EPERM turn off further attempts for that worker.

This path gets no file length. It starts with the ordinary probe and
still checks live EOF before returning a miss. Larger files can require
extra reads. No file contents, names or descriptors persist across queries.

## Alternatives on Linux 6.8

Temporary C drivers used the same 6,255 names in sorted order, strided
across eight workers with directory handles ready. Each rotated six
methods after four warmups. These are median wall times in ms for 36
rounds without content and 30 with 64 KiB positional reads through EOF
(151,880,057 bytes). They exclude traversal, matching and output.
Compare within each driver against its own control.

| [Descriptor tests](evidence/grep-open-files.csv) | Open, check, close | With reads |
|---|---:|---:|
| 0 ordinary | 14.92 | 37.86 |
| 1 private descriptor tables | 14.04 | 38.59 |
| 2 statx type and size | 15.87 | 39.11 |
| 4 O_NOATIME | 15.21 | 36.59 |
| 8 RESOLVE_CACHED with fallback | 15.33 | 36.68 |
| 16 delayed scalar closes | 15.32 | 37.70 |

Private tables were created before timing. Use workers=8 and timers=0
for this table. Separate runs with timers=1 sum individual spans across
workers. Neither O_NOATIME nor cached lookup eliminates validation.

| [io_uring tests](evidence/grep-open-ring.csv) | Open, check, close | With reads |
|---|---:|---:|
| 0 ordinary | 15.43 | 38.78 |
| 8 batch closes | 18.71 | 43.85 |
| 104 batch opens and closes by 4 | 18.22 | 40.83 |
| 108 by 8 | 17.32 | 42.18 |
| 116 by 16 | 17.87 | 41.38 |
| 208 also batch statx | 62.98 | 76.88 |

The ring tests include setup and teardown. No batch size beat its
control with reads. Production keeps ordinary descriptor ownership.

## Full Linux x64 release comparison

The [primary run](evidence/grep-open-release.csv) used 75 measured
rounds. The [repeat](evidence/grep-open-repeat.csv) used five blocks
of 15 to interleave the two queries more often. Each invocation verified
1,015 TODO and 645 regex matching lines including multiplicity, then
rotated fresh processes with output discarded. Values below are mean
milliseconds. The main slot contains the pre-change build at 222b00bc,
not a checkout of upstream main.

| Build | TODO | `[A-Z]+_SUSPEND` | Repeat TODO | Repeat regex |
|---|---:|---:|---:|---:|
| Kujo v1.11.0 | 69.94 | 292.13 | 71.84 | 302.51 |
| Kujo 222b00bc | 71.93 | 66.52 | 64.01 | 64.98 |
| Kujo 1f889b9d | 60.65 | 60.46 | 63.05 | 59.69 |
| rawgrep 0.3.1 | 38.16 | 39.32 | 37.00 | 44.08 |
| rawgrep --no-cache | 64.39 | 63.85 | 69.13 | 74.57 |

**Both gates failed.** The primary budgets were 30.53 and 31.46 ms.
The primary TODO median was 57.51 ms versus 56.37 ms for rawgrep
--no-cache, so even the mean advantage there was sensitive to outliers.
The host dropped to [46–51% CPU speed](evidence/grep-open-host.csv)
after cooldown and [remained limited](evidence/grep-open-repeat-host.csv).
Rig required login. These results describe this local VM only.

The eight-vCPU, 4 GiB Ubuntu VM ran Linux 7.3.0-9 on an Intel Mac with
the same ext4 loop fixture as the worker profile. OS pages were warm,
Kujo cache and watcher disabled, and rawgrep had device read access.
Separate strace counts for each query showed 6,255 openat2 calls,
6,259 → 4 fstats and 13,347 → 13,414 positional reads. These counts
measure work removed, not elapsed time saved.

Build and run using the [comparison fixture](rawgrep-comparison.md)
and the previous static build as final6. The new executable SHA-256 is
`ec0af6d175b858120e7ba89fa1f6d8dcb424df7012348d3662e5d29e3029092e`.

```sh
bash scripts/build_linux_release.sh
cp target/release/kujo final7
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
REQUIRE_WIN=1 RUNS=75 ./gate ./release ./final6 ./final7 ./rawgrep corpus/drivers/net --uncached
```

The same static executable on Linux 6.8.0-155 issued eight rejected
openat2 calls for TODO (one per worker), then used descriptor checks
(6,259 fstats total). Both queries passed output verification in a
ten-round smoke run. On both kernels the focused search harness passed
113 tests, and the static executable passed 24 CLI and six native tests.

See the [worker startup experiment](grep-worker-start.md) for the next release comparison.
