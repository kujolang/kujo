# Kujo Speed Lab

Open [public/index.html](public/index.html) directly or serve the public directory
as a static site. It uses the logo, chip illustration, Departure Mono and layout
from the Kujo Tiny Builds dashboard. The font license ships with the assets.
The site needs no service or network connection for charts or exports.

## Refresh the data

Use the upstream checkout pinned in the [benchmark runbook](../../../docs/LANGUAGE_INDEX_BENCHMARKS.md)
at b17ba1b1cd7c8157bf80695a66cea4156b93a5c3. Set INDEX to its absolute path.
Run these commands from this directory. The maintenance script calls upstream
Python directly for the original tasks, expected answer hashes and session costs.

```sh
site="$PWD"
(cd "$INDEX" && PYTHONPATH=. python3 -B "$site/prepare.py")
node share.cjs
node export.mjs /tmp/Kujo-Speed-Lab.html
node verify.cjs
node verify.cjs /tmp/Kujo-Speed-Lab.html
```

Use Python 3.11+, Node with Playwright, zip and Chromium. Set CHROME to an
installed Chrome executable to override Playwright's browser. Use a fresh
export filename. The single HTML file includes all six PNGs and the ZIP.

The generator checks the Edition 12 archive digest and startup linkage,
then validates every measured batch against the upstream schedule. Each
arm stores a suite summary followed by the 96 original programs in order.
Metrics are wall ms, CPU ms, peak KiB and batch p95 ms. The summary adds
startup median and p95. Original data uses one trial. For each later round,
the dashboard compares medians across three trials. This differs slightly
from the engineering gate's median of ratios.

Source and final native checks use separate machines. Their labels describe
two execution modes on main. Historical bars have no causal speedup claim.
The [Phase 3 stripped control](../../../docs/LANGUAGE_INDEX_PHASE_3.md)
supplies file sizes for the two runners. The native-final, edit-final and
main-check/final/native manifests supply ELF sizes.
