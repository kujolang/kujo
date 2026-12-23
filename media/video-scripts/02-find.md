# A million entries before the coffee cools

**40 seconds · KUJO · action · 1080p30**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Read the timing like a stopwatch. Animate bars from a common zero. Keep the unit and warm-cache condition on screen. This is the older retained round-four Linux run, separate from the December bgrep campaign.

Use $generate-kujo-dither-heroes for **a deep bank of open file drawers under a scanning head**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the original instrumental score request from node brief.mjs with $generate-audio. Save the 40-second take as feature-action.wav.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | Start the clock. A million entries. |
| 3.85–7.25 | KUJO | One worker. Linux. Warm cache. |
| 7.80–17.18 | Default file discovery | Kujo Find took about a hundred and eleven milliseconds. Blood’s bfd took a hundred twenty-three. Rust’s fd took two sixteen. |
| 17.80–26.18 | Different tree. Different job. | Now change the job. Eight workers checking metadata on Kujo’s source tree. Under a millisecond and a half. |
| 26.80–35.18 | Kujo wins across both commands | Cold starts tell a different story. Across the full run, we lost thirty-eight cold comparisons to Blood. |
| 35.80–39.60 | Close | Try the workload you actually run. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "KUJO",
  "kind": "benchmark",
  "music": "action",
  "hook": [
    "ONE MILLION ENTRIES.",
    "HOW LONG TO ",
    "FIND THEM?"
  ],
  "category": "KUJO FIND",
  "intro": "One worker. A warm cache.",
  "detail": "LINUX   /   ROUND 4   /   D1A69FA3",
  "closing": "EXPLORE",
  "action": "Try kujo find on your tree.",
  "url": "kujolang.ai",
  "sources": [
    "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/find/evidence/ordinary-runtime/round4/window-scores.md",
    "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/find/evidence/ordinary-runtime/round4/README.md"
  ],
  "chapters": [
    {
      "section": "DISCOVERY",
      "title": "Default file discovery",
      "bars": [
        [
          "Kujo Find",
          "110.682"
        ],
        [
          "Blood bfd",
          "122.638"
        ],
        [
          "Rust fd",
          "216.046"
        ]
      ],
      "note": "Median ms  /  1 worker  /  generated million-entry tree  /  warm",
      "energy": "Punch each bar into view.",
      "source": "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/find/evidence/ordinary-runtime/round4/window-scores.md",
      "seconds": 10
    },
    {
      "section": "METADATA",
      "title": "Different tree. Different job.",
      "bars": [
        [
          "Kujo Find",
          "1.397"
        ],
        [
          "Blood bfd",
          "1.853"
        ],
        [
          "Rust fd",
          "5.720"
        ]
      ],
      "note": "Median ms  /  8 workers  /  Kujo source  /  warm Linux cache",
      "energy": "Double the rhythmic subdivision.",
      "source": "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/find/evidence/ordinary-runtime/round4/window-scores.md",
      "seconds": 9
    },
    {
      "section": "FULL RUN",
      "title": "Kujo wins across both commands",
      "lines": [
        "38 cold losses across both Kujo tools.",
        "The sweep included integrated Find",
        "and the standalone fd build."
      ],
      "note": "Against Blood bfd  /  all 176 warm comparisons won",
      "energy": "Let the strings fall away.",
      "source": "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/find/evidence/ordinary-runtime/round4/README.md",
      "seconds": 9,
      "focus": "298/336"
    }
  ]
}
```

### voice.json

```json
{
  "voice_id": "nPczCjzI2devNBz1zQrb",
  "model_id": "eleven_v4",
  "settings": {
    "stability": 0.5
  },
  "bed_db": -4,
  "duck_db": 13,
  "attack_ms": 240,
  "release_ms": 700,
  "cues": [
    {
      "start": 0.25,
      "end": 3.32,
      "text": "Start the clock. A million entries."
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "One worker. Linux. Warm cache."
    },
    {
      "start": 7.8,
      "end": 17.18,
      "text": "Kujo Find took about a hundred and eleven milliseconds. Blood’s bfd took a hundred twenty-three. Rust’s fd took two sixteen.",
      "spoken": "Koo-joe Find took about a hundred and eleven milliseconds. Blood’s bee eff dee took a hundred twenty-three. Rust’s eff dee took two hundred sixteen."
    },
    {
      "start": 17.8,
      "end": 26.18,
      "text": "Now change the job. Eight workers checking metadata on Kujo’s source tree. Under a millisecond and a half.",
      "spoken": "Now change the job. Eight workers checking metadata on Koo-joe’s source tree. Under a millisecond and a half."
    },
    {
      "start": 26.8,
      "end": 35.18,
      "text": "Cold starts tell a different story. Across the full run, we lost thirty-eight cold comparisons to Blood."
    },
    {
      "start": 35.8,
      "end": 39.6,
      "text": "Try the workload you actually run."
    }
  ]
}
```
