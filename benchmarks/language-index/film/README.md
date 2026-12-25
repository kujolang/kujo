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

## Cloudflare player

[Watch the film](https://kujo-speed-lab-film.devio-digital.workers.dev/) or
[download the MP4](https://kujo-speed-lab-film.devio-digital.workers.dev/Kujo-Speed-Lab.mp4).

To update the separate film Worker, run `sh deploy.sh /absolute/path/to/production`
here with authenticated Wrangler, Node and FFmpeg. The staging directory includes
only the player, shared brand assets, Kujo-Speed-Lab.mp4, Kujo-Speed-Lab.png
and WebVTT converted from captions.srt. The Worker handles single byte ranges
for mobile playback. The dashboard deployment remains independent.
