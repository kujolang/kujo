# Tiny Builds dashboard

Cloudflare Worker with static assets. The build step reads the sibling
[verification records](../compat/verification) and [original run](../compat/results).
It checks candidate hashes across both hosts and the GNU suites, then recalculates
medians for the original ten pairs and all 18-trial replications. The browser computes percentages from the unrounded values. Each
size bar shares one scale. Time bars share a zero-based scale within each command. Both GNU and Kujo leads
are displayed, including differences within timing noise.

From this directory with Node and Wrangler installed, run:

```sh
node prepare.mjs && wrangler dev
node prepare.mjs && wrangler deploy
```

Keep the original four files intact. Refresh verification files together according to the replication guide. For verification/references.json use the byte
length, SHA-256 and first --version line of each /usr/bin executable on
the same guest. No user content, environment files or executables belong
in public/. The K mark is from kujolang.ai. Departure Mono is bundled with
its SIL Open Font License in public/.

The Cat lab and New run selectors read verification/cat. The suite build
remains the source for sizes, CLI results and the full upstream comparison.
Use verification/coverage.json for the two supplemental passes on the
suite binaries. The replay reports failed and unfinished tests separately.

## Current verification and social cards

Run `node prepare.mjs` before serving. The slim directory supplies the
six current runs, the strategy comparisons and the latest suite ledgers.
The pre-size trials compare the previous grep directly with its compact
replacement. Binary size shows the paired medians. GNU suites has separate
GitHub and Lima ledgers. The repeat directory preserves earlier runs.

With Playwright on the Node module path, run `node share.cjs`. Set
CHROME_BIN for a system Chromium executable. The renderer embeds the site's
Departure Mono font and the K mark from https://kujolang.ai/assets/images/kujo-logomark.svg.
Each PNG is a 1080 × 1350 chart of pooled raw medians on the indicated
runner group. Repack from public/share with `zip -X kujo-charts.zip *.png -x "phase5-*.png"`.

Run `node share.cjs overview` to render just the combined, time, grep size and overall size
PNGs. These use GNU as the denominator and check executable hashes against
all three hosted runs. Times pool the 54 file-input observations for each
binary. The combined chart uses cat, default wc and fixed-string grep.

## Phase 5 standalone compiler

The /phase-5 page separates native versus VM process measurements from
the historical GNU comparisons. The two public phase5 TSVs reproduce the
results and timing summaries from [the final Linux job](https://github.com/kujolang/kujo/actions/runs/51655571732/job/159671968364)
at 65e6c51e3ba7d05bd20124671a932d698846a2f3. Launch throughput includes
startup, execution and I/O. Use the unrounded ratio of the reported rates
and round once for display.

With Playwright and Chrome configured as for share.cjs, run from this directory.

```sh
node prepare.mjs
node phase5-cards.cjs
(cd public/share && zip -X phase5.zip phase5-*.png)
node verify-phase5.cjs
wrangler deploy
# For the integrated production site, run node verify.cjs https://tiny.kujolang.ai from ../portal.
```

Keep the Phase 5 ZIP separate from the original GNU chart archive.

## Batch 2 experimental results

Run `node batch2.cjs` here with Playwright and Chromium installed. Set
`CHROME_BIN` for a system browser. The renderer reads committed Linux reports
in ../batch2/results, verifies program hashes and script counts, and renders
public/batch-2.html plus four PNGs for size, short timings, larger workloads
and the yes comparison across both runners. Its checks cover both 360 and 1280 pixel viewports. The previous
versus current section uses three-way VM measurements and is separate from
the GNU comparison. Regeneration is local and does not deploy the site.

## Batch 3 developer tools

Run `node prepare.mjs` and `node batch3.cjs` in this directory with Playwright and Chrome configured. The renderer verifies both measurements and the script ledgers, exercises every host and metric combination at three viewport widths and creates six 1600 × 900 graphics. Keep public/batch3.js alongside public/batch-3.html. The primary charts use the first complete samples and the dashboard reports repeat outcomes separately.

The GNU compatibility tables read the unadjusted per-command ledgers from ../batch3/results/hardening/*-gnu.txt. The hosted baseline is the first inventory before the compatibility changes. Keep all DejaGNU record types, including multiple diagnostics for one case, separate from the 106 Automake scripts. Rebuild all six PNGs when the binaries change.

## All 17 tools

Run `node prepare.mjs`, then `node batch3.cjs` and `node showcase.cjs` with
Playwright, Chrome and zip/unzip installed. The showcase uses the committed
Batch 1 and 2 graphics. Regenerate them first if their inputs change.
The generator checks 38 workload medians per runner, builds /showcase and two
1200 × 1500 overview charts, and bundles all 24 utility PNGs into
public/share/tiny-builds-17.zip. Phase 5 compares native and VM execution
and has its own archive. Deploy only after all renderers succeed.
