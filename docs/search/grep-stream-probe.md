# Skipping path and output work on Linux grep misses

See the [file read and worker follow-up](grep-refills.md).

This follows the [directory measurements](grep-streaming-directories.md).
The baseline is perf/grep-warm 3f7b748b, the same runtime as e7a186f6.
The change is 05cc9c1b. The rawgrep and Kujo binaries, Linux 7.3
drivers/net C and header fixture, warm OS cache and rotating order
follow the previous setup, with a fresh eight-vCPU Ubuntu 24.04 VM.
The fixture occupies 151,880,057 bytes on a dedicated ext4 loop volume.
Only rawgrep accesses the block device directly. All Kujo commands run
as fresh processes with KUJO_GREP_CACHE and KUJO_GREP_WATCH unset.

## What the walker can skip

For eligible numbered searches, each worker uses its own reusable buffers
to check a required literal before constructing a path. A negative result
requires a complete prefix and an explicit EOF check. A size hint alone
cannot settle the result. Possible matches use the same reader in the
scanner. A BOM takes the decoder path. Inverted searches and modes needing
context or spans keep their normal processing. The change preserves
regular-file validation, no-follow opens, ignore handling and diagnostics.

In a separate instrumented build, counters at regular leaf admission and
inside the lazy path constructor gave the following counts. The baseline
constructed a path unconditionally for every such leaf. Skipping the path
also skips per-file output setup, accounting and spool reset. Every leaf
still needs to be opened and read.

| Query | Leaves | Paths built | Paths avoided | Records |
|---|---:|---:|---:|---:|
| TODO | 6,255 | 424 | 5,831 | 1,015 |
| `[A-Z]+_SUSPEND` | 6,255 | 228 | 6,027 | 645 |

## Focused trials

Each CSV contains three groups of 21 rotating measured rounds per query
after five warmups per group. The harness verified sorted paths, line
numbers, contents and multiplicity. The base and prototype slots contain
optimized search-only builds. The full_before slot uses the previous
static release build. These trials guided selection, with separate full
release comparisons below.

* [First trial](evidence/grep-leaf-pilot4.csv) moved the probe into the
  walker (fused). Aligning buffers to 4 KiB (aligned) and also prioritizing
  directories (sched) both increased the means over fused for both queries.
* [Second trial](evidence/grep-leaf-pilot5.csv) delayed reader construction
  (defer) and then gave workers their own buffers (worker). Mean times in
  ms changed from 48.03 / 47.88 for base to 47.22 / 45.88 for worker.
* [Third trial](evidence/grep-leaf-pilot6.csv) repeated base at 48.33 /
  50.46 and worker at 47.04 / 45.95. Raising the probe limit to 1 MiB
  (sized) took 52.25 / 51.59. The implementation keeps the 256 KiB limit.

In the last two trials worker beat rawgrep --no-cache on the regex mean
only. Both rawgrep default means remained lower. The shared Intel Mac
throttled during testing. Small timing differences need replication.

## Full release check

Both builds used scripts/build_linux_release.sh with Rust 1.96.0 and
default features. The new static Linux x86-64 binary has SHA-256
`37221f9e339ddcd8b076eb6595dd16daa55411769a94407b6cf4b59b35cffbc8`.
Source files under src, Cargo.toml and Cargo.lock matched the checkout.
The guest used Ubuntu 24.04.5 and kernel 6.8.0-155. In both tables main
in the CSV denotes the previous branch binary, not a new build of trunk.
Release is published Kujo 1.11.0. Rawgrep is generic x86-64 0.3.1.
All times are mean (median) milliseconds including process startup with
output to /dev/null. Every parity check returned the counts above.

```sh
rustc --edition=2021 -O scripts/grep_head_to_head.rs -o gate
REQUIRE_WIN=1 RUNS=75 ./gate ./release ./updated ./final4 ./rawgrep corpus/drivers/net --uncached
```

[75 rounds](evidence/grep-leaf-full4.csv) per query followed five warmups.
The Mac never recovered full CPU speed during a [five-minute cooldown](evidence/grep-leaf-cool4.csv).
It reported [46–51% speed limits](evidence/grep-leaf-temp4.csv) in the run.

| Binary | TODO | Regex |
|---|---:|---:|
| Published | 59.21 (57.75) | 232.03 (228.26) |
| Previous | 56.81 (56.67) | 50.91 (49.70) |
| Candidate | 57.31 (55.30) | 49.22 (47.35) |
| rawgrep | 32.86 (32.06) | 27.02 (26.40) |
| rawgrep --no-cache | 52.31 (50.61) | 48.86 (46.67) |

[Five groups of 15 rounds](evidence/grep-leaf-blocks4.csv) repeated both
queries with verification and five warmups each time. The
[host](evidence/grep-leaf-blockhost4.csv) remained throttled. These
samples are independent of the first table and are reported separately.

| Binary | TODO | Regex |
|---|---:|---:|
| Published | 52.46 (50.46) | 230.16 (230.87) |
| Previous | 52.50 (49.11) | 50.71 (48.21) |
| Candidate | 50.70 (48.66) | 50.92 (47.56) |
| rawgrep | 27.48 (25.30) | 29.20 (25.01) |
| rawgrep --no-cache | 45.13 (43.54) | 48.91 (47.54) |

The gate exited 1. Neither query met the 46 ms budget or beat either
rawgrep mean in either series. Against the previous build, all four
medians improved slightly but the mean changes went in opposite directions
between series. The reduction in path work is measurable. A consistent
elapsed-time win remains unproven.

Separate strace -f -qq -c runs showed identical pread64 counts before and
after (12,865 TODO and 12,796 regex) and 6,259 fstat calls per query.
Further work should measure how much of the read cost comes from filesystem
access versus scheduling on an unthrottled Linux host before increasing
buffer sizes or reworking output again.

The search-only driver passed 105 unit tests and 24 CLI contracts.
The full release passed 24 CLI and 6 native contracts compiled using
rustc --test against the release dependencies. Tests cover matches beyond
the probe, BOM decoding, inverted selection, ignored files and links.
The gate unit test, cargo fmt --check and git diff --check passed.
Verification targeted Linux default search. Other platforms, optional
features and unrelated runtime suites were outside this benchmark.
