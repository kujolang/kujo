# It failed. Why is the exit code zero?

**25.5 seconds · CASEFILE · orchestral · 1080p60**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Use a harmless false command in an initialized disposable checkout. The twist is that capture success and command success answer different questions. Never put real logs or private environment details on screen.

Use $generate-kujo-dither-heroes for **a manila evidence folder with a strip of terminal paper**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the bundled orchestral cue.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | The command failed. |
| 3.85–7.25 | CASEFILE | So why did CaseFile return zero? |
| 7.75–13.22 | Capture a deliberate failure | Because it saved the failure. That’s what you asked it to do. |
| 13.75–17.25 | CAPTURE SAVED / PRESERVE STATUS | Need the original status? Mirror the exit code. |
| 17.75–21.24 | RECORD / NEXT PERSON | The next developer gets the logs and notes. |
| 21.85–25.20 | Close | Give them somewhere to start. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "CASEFILE",
  "kind": "demo",
  "music": "orchestral",
  "hook": [
    "THE COMMAND FAILED.",
    "WHY DID I GET ",
    "ZERO?"
  ],
  "category": "DEBUGGING BUNDLES",
  "intro": "Save the failure while it’s fresh.",
  "detail": "LOCAL   /   PLAINTEXT",
  "closing": "TRY IT",
  "action": "Read the handoff first.",
  "url": "github.com/kujolang/casefile",
  "sources": [
    "https://github.com/kujolang/casefile/blob/92e1d9bee2faaba322476e82dcea7510850885e0/README.md"
  ],
  "demo": "Capture a deliberate failure",
  "steps": [
    "kujo run casefile.kujo -- init",
    "kujo run casefile.kujo -- capture --name t -- false"
  ],
  "proof": [
    [
      "CAPTURE SAVED",
      "0",
      "exit",
      "The bundle was written",
      "DEFAULT CAPTURE",
      "saved"
    ],
    [
      "PRESERVE STATUS",
      "MIRROR",
      "exit",
      "Use --mirror-exit-code",
      "COMMAND STATUS",
      "opt in"
    ],
    [
      "RECORD",
      "JSON",
      "file",
      "case.json marks completion",
      "LOCAL BUNDLE",
      "case.json"
    ],
    [
      "NEXT PERSON",
      "MD",
      "file",
      "Start with handoff.md",
      "REVIEW BEFORE SHARING",
      "handoff"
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
      "text": "The command failed."
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "So why did CaseFile return zero?",
      "spoken": "So why did Case File return zero?"
    },
    {
      "start": 7.75,
      "end": 13.22,
      "text": "Because it saved the failure. That’s what you asked it to do."
    },
    {
      "start": 13.75,
      "end": 17.25,
      "text": "Need the original status? Mirror the exit code."
    },
    {
      "start": 17.75,
      "end": 21.24,
      "text": "The next developer gets the logs and notes."
    },
    {
      "start": 21.85,
      "end": 25.2,
      "text": "Give them somewhere to start."
    }
  ]
}
```
