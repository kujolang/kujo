# The speedup you might never see

**34 seconds · KUJO · orchestral · 1080p30**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Start fast, cut the percussion on the word slower, then explain why the first calls matter. Scope every result to the matched Linux development builds and the dynamic log workload. Do not call these release-to-release gains.

Use $generate-kujo-dither-heroes for **a paper tape reader with log strips feeding a mechanical counter**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the original instrumental score request from node brief.mjs with $generate-audio. Save the 34-second take as feature-orchestral.wav.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | Four and a half times as fast. |
| 3.85–7.25 | KUJO | Sounds great. How often does your code run? |
| 7.80–14.18 | Wide logs, repeated arithmetic | On wide logs, the median fell from three hundred thirty microseconds to about seventy-two. |
| 14.80–21.18 | Speedup by input shape | Different inputs, different gains. Even the smallest speedup here was over threefold. |
| 21.80–29.18 | The first two calls got slower. | But the first two calls got slower. One identifies the input. The next packs it for reuse. |
| 29.80–33.60 | Close | Run once? You might never cash in. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "KUJO",
  "kind": "benchmark",
  "music": "orchestral",
  "hook": [
    "4.56x AS FAST.",
    "WOULD YOU ",
    "TAKE IT?"
  ],
  "category": "RUNTIME LAB",
  "intro": "Repeated log processing",
  "detail": "LINUX   /   DEVELOPMENT BUILDS",
  "closing": "EXPLORE",
  "action": "Measure your first call, too.",
  "url": "kujolang.ai",
  "sources": [
    "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/audits/native-runtime-phase-12.md"
  ],
  "chapters": [
    {
      "section": "LOG PROCESSING",
      "title": "Wide logs, repeated arithmetic",
      "bars": [
        [
          "Earlier build",
          "330.57"
        ],
        [
          "Candidate",
          "72.49"
        ]
      ],
      "note": "Microseconds  /  median of calls 2–12  /  matched trial flags",
      "energy": "Build a low string figure.",
      "source": "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/audits/native-runtime-phase-12.md",
      "seconds": 7
    },
    {
      "section": "LOG PROCESSING",
      "title": "Speedup by input shape",
      "bars": [
        [
          "Compact",
          "3.09"
        ],
        [
          "Wide",
          "4.56"
        ],
        [
          "Sparse",
          "4.20"
        ]
      ],
      "note": "Earlier time divided by candidate time  /  repeated calls",
      "energy": "Lift the orchestra on the wide case.",
      "source": "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/audits/native-runtime-phase-12.md",
      "seconds": 7
    },
    {
      "section": "SETUP COST",
      "title": "The first two calls got slower.",
      "lines": [
        "Identify the input.",
        "Pack its fields.",
        "Reuse that work on later calls."
      ],
      "note": "One-shot scripts pay the setup cost.",
      "energy": "Strip back to solo piano.",
      "source": "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/audits/native-runtime-phase-12.md",
      "seconds": 8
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
      "text": "Four and a half times as fast."
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "Sounds great. How often does your code run?"
    },
    {
      "start": 7.8,
      "end": 14.18,
      "text": "On wide logs, the median fell from three hundred thirty microseconds to about seventy-two."
    },
    {
      "start": 14.8,
      "end": 21.18,
      "text": "Different inputs, different gains. Even the smallest speedup here was over threefold."
    },
    {
      "start": 21.8,
      "end": 29.18,
      "text": "But the first two calls got slower. One identifies the input. The next packs it for reuse."
    },
    {
      "start": 29.8,
      "end": 33.6,
      "text": "Run once? You might never cash in."
    }
  ]
}
```
