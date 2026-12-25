# Speed Lab film

The 32-second instrumental dither cut follows the [dashboard](../site/README.md)
from the warm cache through the experimental native compiler. Run
`node verify.mjs` here to compare the [storyboard](story.json) with the
dashboard snapshot. The [text alternative](script.json) uses seconds from
the start of the video.

Each scene compares builds within a single Linux experiment. Speedups use
ratios of the dashboard summaries before rounding. Peak RSS uses the relative
reduction. Each comparison has its own baseline, so the ratios cannot be
multiplied to claim a cumulative speedup. The native comparison excludes
compilation time. No ranking is implied.

The production master, editable motion project and original soundtrack are
kept outside the runtime checkout.
