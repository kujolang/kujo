# Local Linux read-only grep controls

This follows the [packed-file comparison](grep-packed-files.md).
The controls run as separate processes on the same read-only ext4
fixture as the two independent searches. Neither control produces
search results or qualifies as a win.

- `open` walks the tree with the parallel ignore walker and opens
  every eligible file relative to its parent directory. It checks
  each descriptor with fstat and closes it without reading data.
- `read` does the same and drains every descriptor into a reusable
  64 KiB buffer per worker. It retries interrupted reads, continues
  after short reads and stops only at a zero-byte read. It does no
  text classification, matching, path rendering or result formatting.

The controls share the [benchmark's](../../benches/grep_pack.rs)
read-only open with NOFOLLOW, NONBLOCK, NOCTTY and CLOEXEC. An
unexpected file type, failed open or read, wrong file count or wrong
byte count invalidates the run. The count checks cover this fixed
fixture. They do not prove file identity on changing trees.

The controls estimate time for this particular traversal and read
strategy. They do not bound all implementations. Overlap between
walking, I/O and matching means subtracting two elapsed times cannot
isolate matcher cost. The normal scanner can also stop reading some
input types early.

## Reproduction

Use the [same Linux fixture and build instructions](grep-packed-files.md#reproduction).
Run as a normal user. Give only the isolated benchmark volume to
rawgrep. Use a pipe or /dev/null for benchmark stdout.

```sh
unset KUJO_GREP_CACHE KUJO_GREP_WATCH RIPGREP_CONFIG_PATH RIPGREP_THREADS
export GREP_PACK_ROOT=/mnt/bench/drivers/net
./pack --check
PACK_AUDIT=1 ./pack --open -j 6 "$GREP_PACK_ROOT" >/dev/null
PACK_AUDIT=1 ./pack --read -j 6 "$GREP_PACK_ROOT" >/dev/null
taskset -c 0-5 ./compare 6 20 --floor
```

The [driver](../../scripts/grep_pack_compare.rs) rotates five cases
after three warmup rounds and alternates query order. Each round uses
two independent invocations of each control. Their TODO and regex
columns identify time slots only. Before and after timing, the driver
compares all sorted numbered records including duplicates with a
single-worker Kujo oracle. It removes rawgrep's extra separator space.
The two reference modes are rawgrep default and its `--no-cache`
option, which [turns off the fragment cache](grep-rig-io.md#what-cache-off-means).
Normal OS page caching remains warm. For each query Kujo must finish
under 46 ms and at or below 80% of both rawgrep means.

## Local measurements on 2026-12-28

The Intel Mac ran Ubuntu 24.04 Linux 6.8.0-155 in a local six-vCPU
Lima VM. Rig remained reserved. The Linux 7.3 drivers/net fixture
contained 6,255 C and header files totaling 151,880,057 bytes.
Kujo used neither a watcher nor an application cache. Only rawgrep
0.3.1 accessed the ext4 loop device. Kujo used ordinary user access.
Both controls failed with PermissionDenied on a mode-000 file. The
benchmark self-check also exercised symlinks, FIFO, directory, missing
file and multiple reads through EOF. The open control counted 6,255
descriptors and the read control counted all files and bytes.

Limited host space restricted the release builds to the search modules
at fc394c33, path security, cancellation helpers, vendored dependencies
and a minimal search entry point or the benchmark at 104b4c87. Rust
1.96.0 built both. Any release speed claim requires full builds.

### Continuous comparison

The [20-round run](evidence/grep-linux-floor-continuous.csv)
started after four consecutive 100% CPU speed limit readings five
seconds apart. The [host readings](evidence/grep-linux-floor-continuous-host.csv)
fell to 46% during the run. The read control averaged 38.91 and
43.83 ms in the two slots. Default rawgrep averaged 43.39 and 46.29 ms
with medians of 25.39 and 25.79 ms. This series includes every outlier.
It cannot establish an unthrottled baseline.

### Short rounds at full reported speed

After the continuous comparison passed its output checks, the same
executables ran in [short rounds](evidence/grep-linux-floor-short.csv).
The [host](evidence/grep-linux-floor-short-host.csv) reported 100%
before, during and after each completed round. The CPU limit fell again
before round five. Disk pressure ended the wait after four of the
planned twenty rounds. This is a preliminary estimate.

The [single-round script](../../scripts/grep_floor_round.sh) times
each fresh guest process with Bash EPOCHREALTIME in microseconds,
excluding SSH startup. It inherits a warmed fixture from the parity
comparison. Run `taskset -c 0-5 bash grep_floor_round.sh 6 1` in the
guest, incrementing the round number after each successful round.
Wait at least five seconds between rounds and check the speed limit
on the host. The short series relies on the preceding parity checks
and checks command status and the controls' internal counts on each
run. It does not recheck sorted output after the last short round.

Mean elapsed milliseconds, six workers.

| Operation | TODO | Regex |
| --- | ---: | ---: |
| Walk, open, validate, close | 13.02 | 14.02 |
| Same plus read to EOF | 30.49 | 27.68 |
| Kujo search | 34.41 | 33.42 |
| rawgrep default | 14.01 | 13.46 |
| rawgrep --no-cache | 29.18 | 30.94 |
| Required against default | 11.21 | 10.77 |
| Required against --no-cache | 23.34 | 24.76 |

The read-only control averaged 29.09 ms across eight runs. Even
opening and validating files without reading them averaged 13.52 ms,
above both default targets. The mean cost of draining files exceeded
both targets against --no-cache. Optimizing matching alone looks
unlikely to suffice on this path. Keep the existing runtime.
