# Kujo 1.11.0 · The pursuit of a faster programming language

[Watch the narrated cut](Kujo-1.11-narrated.mp4) · [Transcript](transcript.txt) · [Captions](captions.srt)

The 2m12s narrated edition uses ElevenLabs Brian on Eleven v4. The 22 cues in [voice.json](voice.json) include separate pronunciation text. The score fades down ahead of each line and returns between phrases. The slide count, progress bar and clock are absent throughout.

To rebuild this edition, use the [narration template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) in a fresh directory with story.json, voice.json and the decoded feature-action.wav. Run npm ci and `node narrate.mjs --plan`. Restore the matching local takes directory for an offline build. With authorization, `node narrate.mjs --allow-tts` generates missing takes using provider credits. New performances can vary in timing. Run `bash render.sh` and save film.mp4 as Kujo-1.11-narrated.mp4.

[Watch the instrumental cut](Kujo-1.11.mp4) · [Read Robert DeVore’s article on X](https://x.com/deviorobert/status/2135594507148075300)

This is a condensed, text-led adaptation. The opening question is why faster native execution in selected workloads did not change the default runtime. The film uses 20 scenes across six sections. Each scene in [story.json](story.json) links to the article or the underlying release evidence.

| Start | Section |
| --- | --- |
| 00:07.5 | File discovery, experimental text search and Linux comparisons |
| 00:31.5 | Startup, log processing and warm comparisons with Clang |
| 01:07.5 | Memory overhead and the decision to keep the VM |
| 01:31.5 | Connection pools and PostgreSQL errors |
| 01:43.5 | AI replay and incomplete Git previews |
| 01:55.5 | Lessons, upgrades and supported platforms |

The file discovery charts show elapsed milliseconds on two different warm workloads. The log charts compare development revisions. The Clang charts count selected warmed cases, where Kujo may combine operations. None of these results predicts performance across arbitrary programs.

## Rebuild

Copy the contents of the [Dither Proof template](https://github.com/kujolang/kujo-skills/tree/bd2f7b4ef27fd608412f09d5585da98ed8573081/skills/kujo-video-styles/assets/dither-proof) to a fresh directory. Replace the example story with this folder’s story.json and copy feature-action.flac alongside it. Use Node 26 and FFmpeg 8 with libx264 and AAC.

```sh
npm ci
ffmpeg -i feature-action.flac feature-action.wav
node brief.mjs
node film.mjs preview
bash render.sh
mv film.mp4 Kujo-1.11.mp4
```

The original instrumental score was generated with Sound for this edit. It moves from a driving opening to a quieter passage for the memory tests, then builds toward the release. The supplied recording preserves the actual take. The brief is for future rescoring. The Kujo mark, Departure Mono and monochrome processor artwork come from the [earlier import film](../import-film/README.md).
