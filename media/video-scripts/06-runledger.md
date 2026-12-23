# What did the cheap run cost you?

**25.5 seconds · RUNLEDGER · orchestral · 1080p60**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Treat this as a worked example. Use the README’s sample entries anonymized as A and B. Keep the example label visible. These are user-entered costs and verdicts, never measured provider prices or a model ranking.

Use $generate-kujo-dither-heroes for **a receipt printer feeding two itemized paper rolls**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the bundled orchestral cue.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | Two agents. Same assignment. |
| 3.85–7.25 | RUNLEDGER | One costs less. Which one do you keep? |
| 7.75–13.22 | Compare two example runs | Log each attempt under the same task. Record the cost and your verdict. |
| 13.75–17.25 | RUN B / FOLLOW-UP | Ninety-two cents sounds good. It still needs tests. |
| 17.75–21.24 | RUN A / VERDICT | A dollar eighteen, and a clean handoff. |
| 21.85–25.20 | Close | What’s your next hour worth? |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "RUNLEDGER",
  "kind": "demo",
  "music": "orchestral",
  "hook": [
    "SAME PROMPT.",
    "WHICH RUN ",
    "COST LESS?"
  ],
  "category": "AGENT RUNS",
  "intro": "Two receipts. One decision.",
  "detail": "ILLUSTRATIVE README DATA",
  "closing": "TRY IT",
  "action": "Compare your own runs.",
  "url": "github.com/kujolang/runledger",
  "sources": [
    "https://github.com/kujolang/runledger/blob/ab0ec5d2edb7ffd913f48d092aa6fc17cab58d13/README.md"
  ],
  "demo": "Compare two example runs",
  "steps": [
    "Task = Build Tool X",
    "Record cost and verdict per run",
    "runledger compare --task \"Build Tool X\""
  ],
  "proof": [
    [
      "RUN B",
      "0.92",
      "USD",
      "Lower recorded cost",
      "README EXAMPLE",
      "partial"
    ],
    [
      "FOLLOW-UP",
      "JSON",
      "tests",
      "Still on the list",
      "README EXAMPLE",
      "run B"
    ],
    [
      "RUN A",
      "1.18",
      "USD",
      "Higher recorded cost",
      "README EXAMPLE",
      "pass"
    ],
    [
      "VERDICT",
      "CLEAN",
      "handoff",
      "Reviewer’s assessment",
      "README EXAMPLE",
      "run A"
    ]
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
      "text": "Two agents. Same assignment."
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "One costs less. Which one do you keep?"
    },
    {
      "start": 7.75,
      "end": 13.22,
      "text": "Log each attempt under the same task. Record the cost and your verdict."
    },
    {
      "start": 13.75,
      "end": 17.25,
      "text": "Ninety-two cents sounds good. It still needs tests."
    },
    {
      "start": 17.75,
      "end": 21.24,
      "text": "A dollar eighteen, and a clean handoff."
    },
    {
      "start": 21.85,
      "end": 25.2,
      "text": "What’s your next hour worth?"
    }
  ]
}
```
