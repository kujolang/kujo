# Kujo · 64 nested imports

Play [Kujo.mp4](Kujo.mp4) or rebuild with Node 26, npm and FFmpeg 8
(libx264 and AAC). Run `npm ci` and `bash render.sh` here.
The 25.5-second film uses 1,530 frames at 1080p60 and an original stereo
orchestral score. The loader animation illustrates the fixture, with elapsed film
time in the footer. It is not a recording of a timed run.

- [Fixture](../../benches/v1_perf_benchmarks.rs) generates 64 dotted imports and exports ready.
- [May 21–22, 2026 comparison](../../docs/generated/VM_IMPORT_HEAVY_PERF_COMPARISON.md) reports 350.61 ms then 40.763 ms median cold startup for this workload, down 88.37%.
- [Separate May 22 cache experiment](../../docs/generated/VM_IMPORT_HEAVY_CACHE_LOOKUP.md) reports 35.467 ms median cold startup and 251.22 µs median symbol lookup after preload. These operations differ.
- Kujo K from kujo-command/img/kujo-logomark-black.svg, rendered from its cutout. Departure Mono from site-kit/fonts under the included license.
- [Motion reference](https://x.com/kernveil/status/2135651888108310578). The animation is rendered locally. Sound generated the original stereo cue in `score.flac`. The mix slows playback to 80% for a lower register and longer decay.
- Built-in image generation used the fixed Kujo dither hero contract with “stack of separated processor boards with a central microchip in exploded isometric view”. The hero finalizer produced `boards.webp` at 1916 × 821 with threshold 160 and only black and white pixels. The animation reveals those pixels in a repeatable order.
