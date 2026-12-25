# Undertow

An alternate, instrumental trailer for Dexter’s Laboratory. [Watch the phone cut](https://dexters-laboratory-undertow.devio-digital.workers.dev/). The [narrated version](https://dexters-laboratory-night-shift.devio-digital.workers.dev/) remains on its own Worker.

## Timing and art direction

The [visual reference](https://x.com/triston_armstr/status/2136195589507588278) runs 35.4 seconds at 60 fps. Video-only frame inspection showed a drop hitting at 2 seconds, a reflected wordmark across about 90% of the screen, feature cards, a countdown at 18 seconds, half-second reversals at 27 seconds and a closing reflection. The adaptation uses the same duration at 30 fps. Libre Bodoni 600 with custom horizontal scaling approximates the serif. Departure Mono supplies the small labels. The ripple uses an inverted copy of each line of the title with changing displacement and attenuation.

The new images come from the lab’s own Night Shift capture. The soundtrack uses an original Sound instrumental cut to quarter notes at 120 BPM with effects from the previous production. No reference footage or audio is included. There is no spoken dialogue. The white camera flash at 12 seconds and black/red cuts at 27–29 seconds are intentional.

## Build

Use the prerequisites and local FILM workspace from the parent README. Keep the paired Sound masters and private metadata in the local workspace. This edit needs the new score.wav in Undertow/assets, plus the previous picture.mp4, stills, foley.wav and GSAP under FILM/assets. The font setup downloads Libre Bodoni and its OFL license from Google Fonts.

From this directory, run the following with the lab dependencies installed.

```sh
export FILM="$HOME/Movies/Dexters-Laboratory"
sh prepare.sh
sh mix.sh
node render.mjs --proof
node render.mjs
sh export.sh
sh share/prepare.sh
```

Review the 24 proof frames before rendering. The renderer awaits each frame’s images across four pages, then pipes frames in chronological order to FFmpeg. The editable composition lives in index.html and motion.js. Preview the prepared project in HyperFrames. Use the frame renderer for final exports since image decoding is asynchronous.

Before publishing, check that share/public contains only the mobile MP4, poster, player, Departure Mono and license. Run `cd share && npx wrangler@4.176.0 deploy` with the intended Cloudflare account. The Worker reuses the parent trailer’s HTTP range handler. Verify playback and a seek on the public page. Only the presentation files and release tools belong in Git.
