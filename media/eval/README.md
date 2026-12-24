# Eval • Where are the sources?

[Narrated film](Kujo-Eval-Narrated.mp4) · [Captions](captions.srt) · [Instrumental](Kujo-Eval.mp4) · [Read the script](transcript.txt) · [Inspect the failed check](evidence/missing.md)

A downstream app expects sources with every response. An agent can report high confidence even when the response lacks that field. Eval can catch the omission in CI before the app tries to use the result.

## Reproduce the three runs

Use a disposable checkout of [Eval at 80d22bea](https://github.com/kujolang/eval/tree/80d22bea12a7f437bd42498cb1efced17d877b9f) with Kujo 1.11.0. The film uses Eval 2.0.0 and the repository's JSON fixture. No model call is involved.

Run `kujo run main.kujo run examples/enterprise_agent_output_gate.json --output-dir baseline --json`. Delete only the sources property from `examples/fixtures/agent_output_result.json` and repeat with output directory missing. Restore the original file and run again with output directory restored.

| Response | Checks passed | Exit |
|---|---|---|
| [Original](evidence/baseline.md) | 6 of 6 | 0 |
| [Without sources](evidence/missing.md) | 5 of 6 | 1 |
| [Restored](evidence/restored.md) | 6 of 6 | 0 |

The second check requires four JSON keys. The third reads the confidence label. They run independently. This suite checks that the sources field exists. It cannot establish whether the listed documents support the answer.

## Edit the film

Run `npm ci`, `node film.mjs preview` and `bash render.sh` here with Node 26 and FFmpeg. The renderer creates film.mp4. Keep that working copy separate from Kujo-Eval.mp4. The narrated version uses Brian on ElevenLabs v4. To reuse the six locally archived takes, restore the takes folder, copy script.json to voice.json and run bash render.sh in a fresh production directory. The instrumental uses the original Sound action cue from [Kujo Dither Proof](https://github.com/kujolang/kujo-skills/tree/f7a4bbe/skills/kujo-video-styles/assets/dither-proof). The official Kujo K and Departure Mono Regular are checked at startup. The Eval quality gates print comes from the Kujo site assets, ecosystem/eval-quality-gates.webp. All type and ink are black on white.

| Seconds | Picture and purpose |
|---|---|
| 0–3.5 | A confident agent raises a question about sources. |
| 3.5–7.5 | The Eval print introduces the CI check. |
| 7.5–13.5 | Four required fields appear alongside a decorative grid. |
| 13.5–21.5 | Six squares follow suite order. The cross marks the failed shape check. |
| 21.5–25.5 | The repository link stays visible as the score resolves. |

See story.json for copy and evidence, timing.json for the cue map and script.json for voice timings.
