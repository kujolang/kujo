# Show me the click

**25.5 seconds · LENS · action · 1080p60**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Play the skeptical reviewer. Use the documented local flow from a disposable demo app. Set the execution command on one line, then pair the report and timeline. If using real footage, inspect every pixel for private data first.

Use $generate-kujo-dither-heroes for **an optical inspection lens suspended above a web page proof**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the bundled action cue.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | The button works. Great. |
| 3.85–7.25 | LENS | Can I see what you clicked? |
| 7.75–13.22 | Record a test flow | Give Lens a browser flow. Validate it, then record the run. |
| 13.75–17.25 | CAPTURE / ACTIONS | Watch the pointer. Follow the steps. |
| 17.75–21.24 | ORDER / HANDOFF | Now you can see where it went sideways. |
| 21.85–25.20 | Close | Send the walkthrough with the fix. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "LENS",
  "kind": "demo",
  "music": "action",
  "hook": [
    "THE BUTTON WORKS.",
    "CAN I ",
    "SEE IT?"
  ],
  "category": "BROWSER EVIDENCE",
  "intro": "Watch the flow your agent ran.",
  "detail": "PLAYWRIGHT   /   LOCAL DEMO",
  "closing": "TRY IT",
  "action": "Review the walkthrough.",
  "url": "github.com/kujolang/lens",
  "sources": [
    "https://github.com/kujolang/lens/blob/20071d8e30220d5ddbb8c548a1f3be25695a821f/README.md"
  ],
  "demo": "Record a test flow",
  "steps": [
    "lens flow flow.json --validate",
    "lens flow flow.json --execute --record --walkthrough",
    "Open walkthrough.html"
  ],
  "proof": [
    [
      "CAPTURE",
      "PLAY",
      "back",
      "Review the recording",
      "EXECUTED FLOW",
      "video"
    ],
    [
      "ACTIONS",
      "SEE",
      "clicks",
      "Pointer highlights",
      "RECORDING ENABLED",
      "pointer"
    ],
    [
      "ORDER",
      "STEP",
      "list",
      "Read the timeline",
      "EXECUTED FLOW",
      "timeline"
    ],
    [
      "HANDOFF",
      "HTML",
      "file",
      "Open walkthrough.html",
      "REVIEW LOCALLY",
      "flow"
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
      "text": "The button works. Great."
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "Can I see what you clicked?"
    },
    {
      "start": 7.75,
      "end": 13.22,
      "text": "Give Lens a browser flow. Validate it, then record the run."
    },
    {
      "start": 13.75,
      "end": 17.25,
      "text": "Watch the pointer. Follow the steps."
    },
    {
      "start": 17.75,
      "end": 21.24,
      "text": "Now you can see where it went sideways."
    },
    {
      "start": 21.85,
      "end": 25.2,
      "text": "Send the walkthrough with the fix."
    }
  ]
}
```
