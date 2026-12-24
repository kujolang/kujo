# Would you ship it?

[Watch the narrated film](Kujo-Eval-Refunds.mp4) · [Captions](captions.srt) · [Script](transcript.txt)

A refund agent proposes $4,900 on a $49 order. The other 99 orders are correct. Which one would you want to see before you release?

## Try the example

Use a disposable checkout of [Eval 2.0.0](https://github.com/kujolang/eval/tree/80d22bea12a7f437bd42498cb1efced17d877b9f) with Kujo 1.11.0. Copy [refund.kujo](evidence/refund.kujo) and [demo.sh](evidence/demo.sh) into its root. Run these commands there.

```sh
bash demo.sh
kujo run main.kujo compare original/last_run.json regression/last_run.json --summary-only --json
```

The Kujo example creates 100 proposed refund amounts in cents and 100 required checks. It simulates a unit conversion error on order 49. The shell script runs the same suite three times. It only prints the release message after a successful exit. No model, payment system or live deployment is involved.

| Run | Order 49 in cents | Passed | Exit | Demo release step |
|---|---:|---:|---:|---|
| [Original](evidence/original.md) | 4900 | 100 | 0 | Ran |
| [Candidate](evidence/regression.md) | 490000 | 99 | 1 | Skipped |
| [Corrected](evidence/restored.md) | 4900 | 100 | 0 | Ran |

[Eval compare](evidence/compare.json) found one change in outcome and no changes to check definitions. For your own agent, save its proposed action before dispatch. Check it against your approved amounts. Have CI require a successful Eval exit before proceeding.

## Production

The opening question leads into the two refund amounts at 3.4 seconds. Kujo Eval appears at 8.42 seconds. Each square from 11.55 seconds represents a real check in suite order. The animation illustrates the results at editorial speed. The demo gate blocks at 16.45 seconds. The corrected run appears at 19.55 seconds. The closing invitation starts at 21.55 seconds.

Adapted from [Kujo Dither Proof](../eval/) with the original Kujo SVG, Departure Mono Regular, Eval quality gates hero, monochrome ink transitions and Sound action music. Six ElevenLabs v4 Brian takes use the timing in script.json. The music drops 11 dB under speech.

Run npm ci and node film.mjs preview with Node 26. For the narrated master restore the local takes directory, copy script.json to voice.json and use bash render.sh with FFmpeg. Without voice.json the renderer makes an instrumental cut. Use a fresh copy to preserve the edited captions. See timing.json for frame and cue metadata.
