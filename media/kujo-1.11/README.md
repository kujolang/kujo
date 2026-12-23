# Kujo 1.11.0 · The pursuit of a faster programming language

[Watch the 2m12s film](Kujo-1.11.mp4) · [Read Robert DeVore’s article on X](https://x.com/deviorobert/status/2135594507148075300)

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
