# Kujo 1.12.0 release film

This 19-chapter film follows an order report from filtering payments to deploying it. The upgrade section begins at 02:15. All examples target [Kujo v1.12.0](https://github.com/kujolang/kujo/releases/tag/v1.12.0). The release is already public. The film is a separate editorial deliverable.

[Transcript](transcript.txt) · [English captions](captions.srt) · [Example](orders.kujo) · [Story and references](story.json)

## Editorial evidence

The comparison from v1.11.0 to v1.12.0 contains 750 commits including merges. The two tags are dated December 21 and 31, 2026. Release and deployment evidence is pinned to [08e991b2](https://github.com/kujolang/kujo/tree/08e991b2). Story sources are relative to that tree except for the example in this directory.

Run `kujo run orders.kujo` to reproduce the three positive payments, the append, store totals and top two orders. The demonstrations and animated traces illustrate runtime behavior. The example AI response is illustrative. The command excerpts were checked with the published macOS x64 binary. The [Rust inventory](https://github.com/kujolang/kujo/blob/08e991b2/docs/generated/UNSAFE_INVENTORY.md) covers project sources. No external dependency safety claim is intended.

The [sorting and JSON timings](https://github.com/kujolang/kujo/blob/08e991b2/benchmarks/grace-ichor/IMPROVEMENTS.md) compare two development builds, 078b839c and 6639896f, on the same Intel Mac. Sorting compares peak resident memory. The JSON measurement is for immediate array length. Neither measurement estimates general release-to-release speed. See the [publication record](https://github.com/kujolang/kujo/blob/08e991b2/release/kujo-1.12.0-publication.json) for five-platform install, upgrade and npm verification.

## Production

Bloodshot a08a238ef37841e9a03dfda31c40f7a56df5bb70 and Blood 0.0.23 generated the four six-second sequences and their sync ticks from `kujo112.blood`. These are the payment filter, checked VM, request completion order and platform verification lanes. The native renderer verified 576 frames with zero findings. The Kujo canvas compositor adds the graphical data, original K, typography, image reveals, edits and end card. FFmpeg encodes the picture and muxes the master, selectable English captions and chapters.

Use a dedicated prepared Bloodshot checkout to rebuild the plates. Run `BLOODSHOT=/path/to/bloodshot bash bloodshot.sh`. Refresh the extracted cache when changing the source. The supplied plates and sync sound allow an edit without recompiling Bloodshot.

## Rebuild

Use Node 26, FFmpeg with libx264, FFprobe and Python 3 with NumPy and SciPy. Python is used only for offline DSP in this media production. No provider calls are required with the cached takes.

1. Run `npm ci --ignore-scripts`.
2. Run `bash audio.sh` to prepare timing, English captions, chapters, separate stems and the stereo master. If using the supplied master, run just `node prepare.mjs`.
3. Run `bash render.sh` to export the silent and complete 1920×1080 films at 24 fps.
4. Run `bash check.sh` to verify the media and measure loudness.

Keep the takes folder with the local production bundle. The source branch omits the raw voice recordings. With an authorized ElevenLabs account, `node narrate.mjs --allow-tts` generates missing or changed cues and consumes credits. It reads the configured macOS Keychain item. New readings can have different timing. Review animation cues and regenerate the picture when timing changes.

## Credits

- Kujo K SVG, Departure Mono Regular and six original dither images from [kujolang.ai at 5fd7dd0](https://github.com/kujolang/kujolang.ai/tree/5fd7dd014bed3e39d62648bd2a5c530dde2520ec). See the included font license. Existing artwork was used unchanged.
- English narration generated with ElevenLabs Brian, multilingual v2, on the Creator tier. The script and provider timing are in the local production bundle.
- Original 96 BPM score and interface sounds created for the film. No external music or sampled recordings were used.
