# Kujo · Built for serious scripting

[Watch the film](Kujo-Scripting.mp4) · [Captions](captions.srt) · [Transcript](transcript.txt)

A catalog build stops after 8,000 of 10,000 product pages. Which files are safe to skip?

[The script](catalog.kujo) renders each product in memory. If the file exists, the script compares its contents with the expected HTML. It stops on a mismatch and writes only missing pages. This retry policy lives in the script.

Run `sh verify.sh` with Kujo 1.11.0. The test builds a temporary sample catalog, checks the file counts and [JSON output](results.jsonl), then edits a page and checks that the script leaves it alone.

| Run | Existing pages matched | Pages written |
| --- | ---: | ---: |
| Controlled stop | 0 | 8,000 |
| Restart | 8,000 | 2,000 |
| Repeat | 10,000 | 0 |

The demo uses numeric sample data, one writer and a planned stop between files. A partial file needs review. The script runs with filesystem read and write access only. Each square stands for one SKU. The animation illustrates the counts, not elapsed time.

## Render

Install Node, FFmpeg and FFprobe, then run `npm ci` and `bash render.sh` for a music-only copy. The render writes film.mp4. For narration, copy script.json to voice.json and restore the private takes directory before rendering. With permission to incur ElevenLabs charges, you can instead generate new takes with `node narrate.mjs --allow-tts`. The original mix uses Brian v4 and the Kujo Dither Proof action cue.
