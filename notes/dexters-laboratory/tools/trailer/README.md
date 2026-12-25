# Night Shift

A 48-second, 30 fps trailer for Dexter’s Laboratory. Follow the tread through a fictional investigation and then see the Blood source behind the lab. The camera moves and close-ups are for the film. The case materials, annotations, report, simulation data, spill, and title effect come from the app. All production tooling stays outside the application build.

| Seconds | Picture |
| --- | --- |
| 0–8 | Enter the night lab, then cut from a trail to a shoe print |
| 8–15 | Open the case file and compare two exhibits |
| 15–21 | Enlarge a training slide and reveal the measurement |
| 21–27 | Rewind six simulated drops and replay their landing |
| 27–31 | Read the report |
| 31–37 | Liquid fills the frame for the language reveal |
| 37–42 | Read the loop from liquid.blood and return to the browser lab in daylight |
| 42–48 | Hold on the dripping title and final invitation |

## Recut locally

Run from the lab root with its normal dependencies and compiled lab.wasm, desktop Chrome with WebGL, Node and FFmpeg with libx264. Set FILM to an absolute workspace outside the repository. Keep the original masters there. The production uses GSAP 3.15.0 from HyperFrames and original Sound narration, music and effects. Place gsap.min.js, narration.wav (48 seconds), score.wav (48 seconds) and foley.wav (7 seconds) under $FILM/assets. Keep associated generation metadata private. A replacement voice track requires retiming Night-Shift.srt and the cuts. The effects mix uses specific offsets in the original recording.

```sh
export FILM="$HOME/Movies/Dexters-Laboratory"
node tools/trailer/capture.mjs --proof
node tools/trailer/capture.mjs
sh tools/trailer/mix.sh
sh tools/trailer/export.sh
```

Inspect the proof JPEGs first, especially the slide measurement and report. The private capture build injects camera controls into generated modules in memory and depends on their names and the current interface layout. Check these hooks if the lab changes. The full capture streams 1,440 frames into FFmpeg. Export writes the 1080p master, a lighter 720p phone copy, a poster, and a separate SRT. Both MP4s include selectable English captions.

For a two-track preview, copy index.html into a HyperFrames 0.10.70 project with assets/picture.mp4, assets/mix.wav and assets/gsap.min.js. Run npm run dev there. Edit individual shots in sequence.mjs and rerun capture. Export adds captions after the preview stage.

## Public trailer

[Watch Night Shift](https://dexters-laboratory-night-shift.devio-digital.workers.dev/) on a separate static Worker. From the lab root with FILM set as above, run `sh tools/trailer/share/prepare.sh` then `cd tools/trailer/share && npx wrangler@4.176.0 deploy`. Verify that public/ contains just the player, poster, mobile MP4, WebVTT captions, font and font license before deploying. Keep the full production folder private.

The trailer Worker serves the video through range.mjs for mobile byte-range playback. Test with a request for bytes 0-5 and expect HTTP 206 with six bytes. This transport is independent of the lab application.
