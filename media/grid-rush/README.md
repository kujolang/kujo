# Kujo Find · Grid Rush

[Watch the 30-second instrumental demo](Kujo-Find.mp4) · [Open the standalone skill](https://github.com/kujolang/kujo-skills/tree/f4eedab51b2ef500b2ac30422aadcb648e7a202b/skills/kujo-grid-rush)

Each folder represents one comparison in the [retained Linux run](../../docs/find/evidence/ordinary-runtime/round4/README.md). The [timing table](../../docs/find/evidence/ordinary-runtime/round4/window-scores.md) covers 168 rows for both integrated Kujo Find and standalone Kujo fd. Against Blood bfd they won all 176 warm comparisons and 122 of 160 cold ones. The remaining 38 cold losses mean the strict gate failed.

The camera follows a warm integrated Find win into the one-worker million-entry discovery chart. Rust fd appears only as context in this example. The closing command is a usage example.

Rebuild from the linked skill's assets in a fresh folder. Run `npm ci`, `node verify-find.mjs`, then `bash render.sh`. The demo uses the bundled original Sound instrumental, Kujo SVG, Departure Mono and procedural dither. No narration or factory integration is required.
