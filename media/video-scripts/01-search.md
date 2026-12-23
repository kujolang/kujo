# Two losses worth showing

**33 seconds · KUJO · action · 1080p30**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Open on the two losses. Let the full score land before the Rust comparison. Use the standalone Kujo rg executable throughout. Count pass comparisons, not distinct workloads. Compare only within the named Linux runner. Do not claim general language superiority.

Use $generate-kujo-dither-heroes for **a mechanical scanner sweeping a fan of source listings**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the original instrumental score request from node brief.mjs with $generate-audio. Save the 33-second take as feature-action.wav.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | We lost twice. Out of how many? |
| 3.85–7.25 | KUJO | Seventy-eight. Here’s what we tested. |
| 7.80–14.18 | Same runner, same job | Kujo’s standalone search tool faced Blood’s published bgrep on Linux. |
| 14.80–21.18 | Kujo rg wins out of 78 | Seventy-six wins. Against Rust’s ripgrep? All seventy-eight. |
| 21.80–28.18 | Blood 0.0.19 build | On another runner with another Blood build, that drops to sixty-three. |
| 28.80–32.60 | Close | That’s why we publish the whole run. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "KUJO",
  "kind": "benchmark",
  "music": "action",
  "hook": [
    "WE LOST TWICE.",
    "OUT OF ",
    "HOW MANY?"
  ],
  "category": "SEARCH / V1.11.0",
  "intro": "Kujo’s standalone rg",
  "detail": "UBUNTU 24.04 X64   /   DEC 22, 2026",
  "closing": "EXPLORE",
  "action": "Explore the search results.",
  "url": "kujolang.ai",
  "sources": [
    "https://github.com/kujolang/kujo/blob/4912b50864377d5169cd7be9298d668b5d385b51/docs/find/evidence/blood-1.11.0/README.md"
  ],
  "chapters": [
    {
      "section": "SEARCH",
      "title": "Same runner, same job",
      "lines": [
        "Print matches. Count them. List files.",
        "Compare elapsed times on the same host.",
        "Check that the outputs agree."
      ],
      "note": "Standalone Kujo rg  /  published bgrep  /  Linux x64",
      "energy": "Start a muted guitar pulse.",
      "source": "https://github.com/kujolang/kujo/blob/4912b50864377d5169cd7be9298d668b5d385b51/docs/find/evidence/blood-1.11.0/README.md",
      "seconds": 7
    },
    {
      "section": "SEARCH",
      "title": "Kujo rg wins out of 78",
      "bars": [
        [
          "vs published bgrep",
          "76"
        ],
        [
          "vs Rust ripgrep",
          "78"
        ]
      ],
      "note": "Stable runner  /  pass comparisons  /  lower time wins",
      "energy": "Two decisive percussion hits.",
      "source": "https://github.com/kujolang/kujo/blob/4912b50864377d5169cd7be9298d668b5d385b51/docs/find/evidence/blood-1.11.0/README.md",
      "seconds": 7
    },
    {
      "section": "BUILD CHANGE",
      "title": "Blood 0.0.19 build",
      "lines": [
        "Wins for Kujo rg against tag bgrep",
        "on a separate Linux runner."
      ],
      "note": "Host and build both changed. No isolated cause.",
      "energy": "Drop to bass for the qualification.",
      "source": "https://github.com/kujolang/kujo/blob/4912b50864377d5169cd7be9298d668b5d385b51/docs/find/evidence/blood-1.11.0/README.md",
      "seconds": 7,
      "focus": "63 / 78"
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
      "text": "We lost twice. Out of how many?"
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "Seventy-eight. Here’s what we tested."
    },
    {
      "start": 7.8,
      "end": 14.18,
      "text": "Kujo’s standalone search tool faced Blood’s published bgrep on Linux.",
      "spoken": "Koo-joe’s standalone search tool faced Blood’s published bee grep on Linux."
    },
    {
      "start": 14.8,
      "end": 21.18,
      "text": "Seventy-six wins. Against Rust’s ripgrep? All seventy-eight."
    },
    {
      "start": 21.8,
      "end": 28.18,
      "text": "On another runner with another Blood build, that drops to sixty-three."
    },
    {
      "start": 28.8,
      "end": 32.6,
      "text": "That’s why we publish the whole run."
    }
  ]
}
```
