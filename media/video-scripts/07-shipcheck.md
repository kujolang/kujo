# Friday afternoon release

**25.5 seconds · SHIPCHECK · action · 1080p60**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Start like a Friday conversation between maintainers. Let the 1 and 0 each get a clean beat. Use the CLI from its own checkout. Explain exit codes as documented conditions, never a fabricated scan. Keep alpha status visible.

Use $generate-kujo-dither-heroes for **a mechanical inspection stamp hovering over a release checklist**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the bundled action cue.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | Friday. One minute to five. |
| 3.85–7.25 | SHIPCHECK | Somebody just asked if we can ship. |
| 7.75–13.22 | From the ShipCheck checkout | Run the scan for the team. Give the gate to your build. |
| 13.75–17.25 | ERROR / WARNINGS ONLY | An error trips it. Warnings alone don’t. |
| 17.75–21.24 | AUTOMATION / HUMAN REVIEW | Your build reads JSON. You get a checklist. |
| 21.85–25.20 | Close | You still make the call. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "SHIPCHECK",
  "kind": "demo",
  "music": "action",
  "hook": [
    "FRIDAY. 4:59 PM.",
    "DO WE ",
    "SHIP?"
  ],
  "category": "RELEASE CHECKS",
  "intro": "See what would block the release.",
  "detail": "ALPHA   /   LOCAL REPOSITORY",
  "closing": "TRY IT",
  "action": "Check before you tag.",
  "url": "github.com/kujolang/shipcheck",
  "sources": [
    "https://github.com/kujolang/shipcheck/blob/7eedd9e02d8730d65e06e16f4984d909d23539bc/README.md"
  ],
  "demo": "From the ShipCheck checkout",
  "steps": [
    "kujo run shipcheck.kujo scan",
    "kujo run shipcheck.kujo gate --format json"
  ],
  "proof": [
    [
      "ERROR",
      "1",
      "exit",
      "Error check failed",
      "GATE MODE",
      "block"
    ],
    [
      "WARNINGS ONLY",
      "0",
      "exit",
      "No error checks failed",
      "GATE MODE",
      "continue"
    ],
    [
      "AUTOMATION",
      "JSON",
      "report",
      "Read the findings",
      "CI",
      "parse"
    ],
    [
      "HUMAN REVIEW",
      "MD",
      "report",
      "Review the checklist",
      "NO CERTIFICATION",
      "review"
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
      "text": "Friday. One minute to five."
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "Somebody just asked if we can ship."
    },
    {
      "start": 7.75,
      "end": 13.22,
      "text": "Run the scan for the team. Give the gate to your build."
    },
    {
      "start": 13.75,
      "end": 17.25,
      "text": "An error trips it. Warnings alone don’t."
    },
    {
      "start": 17.75,
      "end": 21.24,
      "text": "Your build reads JSON. You get a checklist."
    },
    {
      "start": 21.85,
      "end": 25.2,
      "text": "You still make the call."
    }
  ]
}
```
