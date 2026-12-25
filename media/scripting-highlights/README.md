# Six scripts. One language. All offline.

[Watch the highlight reel](Kujo-Scripting-Highlights.mp4) · [Captions](captions.srt) · [Transcript](transcript.txt)

Each scene shows a Kujo example running on sample data. The panels summarize [the recorded output](evidence.txt). Animation speed follows the narration.

| Example | Result |
| --- | --- |
| [Analyze service logs](../../examples/project_log_analyzer.kujo) | One failed request in four entries. The next entry records a successful retry. |
| [Calculate sales](../../examples/project_data_pipeline.kujo) | Three CSV rows yield 36, 50 and 12 in revenue, for a total of 98. |
| [Validate JSON](../../examples/json_schema_validate.kujo) | One record passes. The other has a short name, a score above 100 and an unexpected key. |
| [Restore a ZIP backup](../../examples/stdlib_compression.kujo) | The script extracts three files. The check confirms each contains data. |
| [Replay a model response](../../examples/ai_replay_cassette.kujo) | A local recording returns a lookup request for Kujo. No live model call runs. |
| [Restart a catalog build](../serious-scripting/catalog.kujo) | After a planned stop, the script checks 8,000 existing pages and writes the missing 2,000. The next run writes zero. |

## Check the examples

From this directory in the full repository, run the following with Kujo 1.11.0.

```sh
sh verify.sh > /tmp/kujo-highlight-results.txt
diff -u evidence.txt /tmp/kujo-highlight-results.txt
```

The scripts run without network access. The archive and catalog examples work in temporary directories. The replay example reads the repository's saved response.

## Render

Install Node 26, FFmpeg and FFprobe. Run `npm ci` and `bash render.sh` for a music-only render. For the narrated version, first copy script.json to voice.json and restore the private takes directory. To record new takes with an authorized ElevenLabs account, run `node narrate.mjs --allow-tts` before rendering. This can incur charges.

The film uses Kujo's Dither Proof artwork and action cue, the site K, Departure Mono and Brian v4.
