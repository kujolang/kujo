# Reproduction and publication

The trial data and scripts remain separate from the historical scripting
archives. Use README.md for the local entrypoint and METHODOLOGY.md for
statistical boundaries. Never run the performance matrix alongside builds,
graphics generation or other campaigns. Controllers use private empty
scratch paths. The services only listen on IPv4 loopback and use trusted
synthetic data. No provider credentials or model downloads are needed.

## Rebuild

From the repository root in a disposable worktree, build at
04e4d11ab40f322c7b39bc233a88d9345b6378eb using
`cargo build --release --locked --bin kujo`. Preserve the artifact
separately. Rebuild at 6e8350e1 with the same command. The repository
release profile enables fat LTO and one codegen unit, stripping symbols.
The first 21 pairs used the suite at 522eb553. The supplemental cohorts
and control runner used b315ad0c. These changes did not alter measured
baseline application files. All measurements are default VM vs CPython
except the equal-source runtime control, which compares two VM executables.
Use raw config.environment for exact build details and hashes. A path
starting with ~ is relative to the local home. Pin the OS, compiler,
SQLite implementation, filesystem, CPU power limits and dependency closure
for close replication. A local rebuild need not give byte-identical
executables. Use its own observed hashes and separate receipts.

Example for the saved binary comparison, from this directory on the
optimized checkout after building both versions and creating virtualenvs.

```sh
export PYTHON=/tmp/rwa314/bin/python
./suite compare output/kujo-04e4d11a ../../../target/release/kujo output/new-controls
./suite check
```

The command makes 17 rounds per application and 17 per scripting task.
Use the worktree release binary for check. One historical integration
test asserts that exact path. The ordinary runtime comparison can accept
arbitrary absolute paths. The regression rule is a triage heuristic.

## Inspect, verify and render offline

Reconstruct a fresh trial directory from the baseline and extended evidence
subdirectories. The per-application JSON contains all warmups and measured
samples. See reports/paired for the two-build control. No database, raw
log corpus or virtualenv is committed.

```sh
mkdir -p output/reproduced
cp -R reports/baseline/* reports/extended/* output/reproduced/
./suite verify --out output/reproduced
./suite report --out output/reproduced
```

Start with the existing, verified Benchmark Center asset tree at
output/public. For local UI checks only, copy center.css from
../serious-scripting/site to output/public/center and provide the
existing k.svg and DepartureMono-Regular.woff2 at the public root.
The export updates the center landing page and adds center/applications.
It does not regenerate historical data. Use a fresh staging copy.
Serve output/public on loopback, e.g.
`python3 -m http.server 8876 --bind 127.0.0.1 --directory output/public`.
Use Node 22+ with playwright-core in NODE_PATH and installed Chrome.
Run `./suite graphics` then `python3 verify_site.py local`.
The renderer checks filters, mobile and desktop widths and decodes all
generated SVG and PNG pairs. ZIP timestamps can differ across renders.

Before replacing any Worker, compare the original staging tree with
`python3 verify_site.py history` before running report. Preserve the
existing Worker name, public directory and compatibility date from the
authorized staging wrangler.jsonc. Stop on unrelated drift. Run the existing
Wrangler deployment from that staging directory. After deployment,
`python3 verify_site.py live` compares application files and center HTML
byte for byte. Check the older pages independently. SHA256SUMS covers
individual files and both archives. Externally hosted source links use
immutable commits. The Git repository is the reference for application
sources, tests and the independently rerunnable control.

## HTTP control

Preserve the SQLite-only executable at 6e8350e1 and rebuild at 94767d49.
Use the same release command above. With the suite at 6ee283fc or later,
run from this directory, using distinct fresh output names.

```sh
./suite compare output/kujo-6e8350e1 ../../../target/release/kujo output/new-http --apps 01,10
"$PYTHON" -B windows.py output/kujo-6e8350e1 ../../../target/release/kujo output/new-windows.json
./suite run --apps 01,10 --clients 1,4 --out output/new-short
./suite run --apps 10 --clients 4 --rounds 1 --warmups 0 --seconds 300 --out output/new-fixed
```

The sustained control runs three paired 45-second windows in alternating
order. It uses the same eight-call warmup, HTTP and final SQLite checks
as application 10. Calculate the median of three within-round after/before
ratios. This short diagnostic trades repetitions for window duration.
Keep it separate from the 15-pair startup controls and the two five-minute
comparisons against Python.

## Build planning observations

The three release builds on the Intel i7-9750H took 40m18s from a fresh
target, then 24m04s and 19m58s with cached dependencies after Rust edits.
These are individual Cargo wall times with fat LTO and one codegen unit.
The two rebuilds averaged 22m01s. Allow extra time for load and thermal
variation. No unchanged rebuild or alternate profile was timed. To assess
iteration speed, collect cargo build --timings on repeated matched edits
with separate target directories for each profile. Compare thin LTO and
more codegen units separately. Recheck executable size, tests and application
performance before considering any release profile change.

builds.json maps binary SHA-256 to its build revision and observed duration.
The raw runtime_revision can name a later suite checkout with identical
runtime sources. The exporter uses the exact build when the hash is known.

For the additional version and gigabyte cases, with the original release
in KUJO_BIN and an absolute virtual environment path in PY312, run

```sh
PYTHON="$PY312" ./suite run --runtime-reference reports/baseline/primary/01-*.json --out output/new312
./suite run --runtime-reference reports/baseline/primary/01-*.json --out output/newGB --apps 08 --tier 2 --rounds 3
```
