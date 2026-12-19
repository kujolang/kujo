# ASCII regex suffix classes

Revision `40a867a2820f64b65969006d2ef415f73c07e9a9` tests a byte bitmap
before decoding a trailing UTF-8 scalar in the fixed-width regex suffix
matcher. The general Unicode class remains available for non-ASCII
suffixes. The prior matcher source is `8eb36ff0`.

An optimized matcher-only diagnostic on Intel macOS using Rust 1.96.0
timed 11 alternating pairs, 128 passes through 30,000 generated names
per sample. Prior and trial match counts were identical. Median times
for `[05]\.rs$`, `\.[kś]$` and `\.[a-z][a-z]$` were 119.620, 54.476
and 117.253 ms before the change and 75.840, 35.885 and 80.979 ms
with the bitmap. The property test compares the same matcher to the
standard regex engine on byte sequences, case folds and malformed UTF-8.

To repeat the matcher diagnostic from the repository root, prepare an
isolated Cargo project using the committed lock and both exact sources.

```bash
trial=$(mktemp -d)
cp -R docs/find/evidence/blood-parity/rule-checked-leaves/ascii-suffix/matcher/. "$trial/"
git show 8eb36ff0:src/find/regex_suffix.rs > "$trial/src/previous.rs"
git show 40a867a2:src/find/regex_suffix.rs > "$trial/src/current.rs"
cargo +1.96.0 test --locked --release --manifest-path "$trial/Cargo.toml"
cargo +1.96.0 run --locked --release --manifest-path "$trial/Cargo.toml"
```

The [paired CLI reports](paired-cli-warm.json) used isolated standalone
probes against upstream fd and Blood bfd v3 in a two-CPU Linux guest.
The probes used the same CLI and walker sources apart from the regex
change. Fifteen trials per tool measured regex, extension and default
listings for one, two and eight workers on a 100,000-entry corpus and a
small Git source tree. All listing hashes matched and the trial passed
[96 fd comparisons](fd-parity.json). Generated-tree regex search emitted
20,000 paths per run. Paired prior-to-trial medians were 54.811 to 51.233,
53.221 to 51.376 and 56.712 to 54.839 ms, respectively. Blood took 66.491,
63.979 and 69.358 ms. The smaller Git-tree regex results and the control
workloads were mixed. The raw report includes every measured row.

The [Linux guest matcher run](matcher-linux-guest.txt) passed the same
four tests. The prior and trial medians for `[05]\.rs$`, `\.[kś]$`,
and `\.[a-z][a-z]$` were 160.334 to 122.128, 58.711 to 40.120,
and 177.408 to 145.258 ms, respectively. Like the macOS diagnostic,
these samples measure the same matcher workload with both implementations
in one process.

A [separate filesystem-cache diagnostic](paired-cli-vfs.json) remounted
only a read-only memory-backed ext4 corpus before each trial. It kept the
executable and backing image warm. Generated regex discovery took 156.105
and 162.834 ms at one and eight workers. The preceding probe took 156.385
and 162.593 ms, while Blood took 169.155 and 177.360 ms. The Git-source
regex trial won at one worker and lost at eight against the preceding
probe. All output checks passed. These results keep filesystem metadata
cache effects separate from physical disk-cold qualification.
