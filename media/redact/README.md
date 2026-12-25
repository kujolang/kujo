# Redact · One launch memo

[Watch the film](Kujo-Redact.mp4) · [Captions](captions.srt) · [Transcript](transcript.txt)

Redact applies rules to local text and Markdown files. The film uses the [synthetic launch memo](https://github.com/kujolang/redact/blob/74acdb8953926c52a0849193fe18055bc195bb77/fixtures/sample.md) and its [sample policy](https://github.com/kujolang/redact/blob/74acdb8953926c52a0849193fe18055bc195bb77/fixtures/sample.policy.yaml).

The [scan](evidence/scan.json) returned 13 detections across 11 categories. Matches can overlap. The bars illustrate edits. In the actual [sanitized copy](evidence/result.md), names become roles, the address becomes a placeholder and the test key disappears. [Verification](evidence/verify.json) returned zero warnings for these checks. Review the copy yourself before sharing it. A policy can miss sensitive details.

## Reproduce the example

Run in a fresh checkout of [Redact 1.1.0](https://github.com/kujolang/redact/tree/74acdb8953926c52a0849193fe18055bc195bb77). This demonstration used Kujo 1.11.0. The project's installation guide pins Kujo 1.5.0.

```sh
kujo run redact.kujo scan fixtures/sample.md --policy fixtures/sample.policy.yaml
kujo run redact.kujo sanitize fixtures/sample.md --policy fixtures/sample.policy.yaml --out result.md
kujo run redact.kujo verify result.md --policy fixtures/sample.policy.yaml
```

Audit directory names change between runs. Keep the audit files local.

## Render

Use Node 26, npm and FFmpeg with FFprobe. Run `npm ci` and `bash render.sh` for the music-only cut. For the narrated cut, first copy script.json to voice.json and restore the private takes directory. New ElevenLabs generation with `node narrate.mjs --allow-tts` incurs charges.

The film uses the Kujo Dither Proof action cue, original shutter and swipe effects, Brian v4 narration, the Kujo site Redact illustration, the official K and Departure Mono.
