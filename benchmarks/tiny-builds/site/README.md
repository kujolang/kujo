# Tiny Builds dashboard

Cloudflare Worker with static assets. The build step reads the sibling
[compatibility run](../compat/results), checks binary hashes across suites
and recalculates medians from all ten measured pairs before copying raw
files. The browser computes percentages from the unrounded values. Each
metric has a shared linear scale starting at zero. Both GNU and Kujo leads
are displayed, including differences within timing noise.

From this directory with Node and Wrangler installed, run:

```sh
node prepare.mjs && wrangler dev
node prepare.mjs && wrangler deploy
```

Refresh all four result files together. For references.json use the byte
length, SHA-256 and first --version line of each /usr/bin executable on
the same guest. No user content, environment files or executables belong
in public/. The K mark is from kujolang.ai. Departure Mono is bundled with
its SIL Open Font License in public/.
