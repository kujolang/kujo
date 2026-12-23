# From a Friday bug to a release

**66 seconds · KUJO · launch · 1080p30**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Follow a single fictional checkout bug. Present these as separate tools a developer chooses, never an automatic integration. Show a small selection of real command fragments. Use the closing hit to return to the developer who makes the decision.

Use $generate-kujo-dither-heroes for **an engineer’s workbench with a continuous paper trail threaded between instruments**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the original instrumental score request from node brief.mjs with $generate-audio. Save the 66-second take as feature-launch.wav.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | Checkout broke. Again. |
| 3.85–7.25 | KUJO | Here’s how I’d go from bug to release. |
| 7.80–15.18 | Find the checkout code | First, I’d search the code for checkout. Kujo can do that right in the project. |
| 15.80–23.18 | Lens | Then I’d record the broken flow in Lens. Now everyone can see the same click. |
| 23.80–31.18 | CaseFile | I’d use CaseFile to save the failing test and leave a handoff for whoever picks it up. |
| 31.80–39.18 | RunLedger | Two agents propose fixes. I’d record both runs and see which one still needs work. |
| 39.80–46.18 | Kennel | Time to check the release. Kennel installs ShipCheck, right from the terminal. |
| 46.80–53.18 | ShipCheck | Run the gate on the repo. Read the blockers before making the call. |
| 53.80–61.18 | Howl | Once the fix is in, I’d turn the working example into a card for the docs. |
| 61.80–65.60 | Close | That’s how I’d ship it. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "KUJO",
  "kind": "article",
  "music": "launch",
  "hook": [
    "CHECKOUT BROKE.",
    "WHAT CAN YOU ",
    "PROVE?"
  ],
  "category": "THE KUJO ECOSYSTEM",
  "intro": "One bug. Six tools.",
  "detail": "ILLUSTRATIVE WORKFLOW",
  "closing": "EXPLORE",
  "action": "Explore the Kujo ecosystem.",
  "url": "kujolang.ai",
  "sources": [
    "https://github.com/kujolang/kennel/blob/8e128969f1bfa9914b9f6567b9efa56159d6ae13/README.md",
    "https://github.com/kujolang/lens/blob/20071d8e30220d5ddbb8c548a1f3be25695a821f/README.md",
    "https://github.com/kujolang/casefile/blob/92e1d9bee2faaba322476e82dcea7510850885e0/README.md",
    "https://github.com/kujolang/runledger/blob/ab0ec5d2edb7ffd913f48d092aa6fc17cab58d13/README.md",
    "https://github.com/kujolang/shipcheck/blob/7eedd9e02d8730d65e06e16f4984d909d23539bc/README.md",
    "https://github.com/kujolang/howl/blob/caf57b3f89da5e4ac25f2c2c7767a8fafc859722/README.md",
    "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/RELEASE_NOTES_1_11_0.md"
  ],
  "chapters": [
    {
      "section": "DISCOVER",
      "title": "Find the checkout code",
      "lines": [
        "kujo grep 'checkout' .",
        "Review the matching lines."
      ],
      "note": "Native text search is experimental in v1.11.",
      "energy": "Start a low percussion pulse.",
      "source": "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/RELEASE_NOTES_1_11_0.md",
      "seconds": 8
    },
    {
      "section": "REPRODUCE",
      "title": "Lens",
      "lines": [
        "Validate a local checkout flow.",
        "Record the steps with test data.",
        "Review walkthrough.html."
      ],
      "note": "Use a demo store with no live orders.",
      "energy": "Add plucked strings.",
      "source": "https://github.com/kujolang/lens/blob/20071d8e30220d5ddbb8c548a1f3be25695a821f/README.md",
      "seconds": 8
    },
    {
      "section": "REPRODUCE",
      "title": "CaseFile",
      "lines": [
        "Capture the failing test.",
        "Keep its output with the notes.",
        "Open handoff.md."
      ],
      "note": "Review the local bundle before sharing.",
      "energy": "Pull the rhythm back.",
      "source": "https://github.com/kujolang/casefile/blob/92e1d9bee2faaba322476e82dcea7510850885e0/README.md",
      "seconds": 8
    },
    {
      "section": "COMPARE",
      "title": "RunLedger",
      "lines": [
        "Record both attempts under one task.",
        "Log test outcomes and follow-ups.",
        "runledger compare"
      ],
      "note": "The developer records the verdict.",
      "energy": "Bring back the bass pulse.",
      "source": "https://github.com/kujolang/runledger/blob/ab0ec5d2edb7ffd913f48d092aa6fc17cab58d13/README.md",
      "seconds": 8
    },
    {
      "section": "RELEASE",
      "title": "Kennel",
      "lines": [
        "kennel tool install shipcheck",
        "shipcheck --help"
      ],
      "note": "With Kennel installed on macOS or Linux.",
      "energy": "Rising strings and a short pause.",
      "source": "https://github.com/kujolang/kennel/blob/8e128969f1bfa9914b9f6567b9efa56159d6ae13/README.md",
      "seconds": 7
    },
    {
      "section": "RELEASE",
      "title": "ShipCheck",
      "lines": [
        "Scan for release blockers.",
        "Gate on errors.",
        "Review the checklist."
      ],
      "note": "An alpha readiness check. The release decision is yours.",
      "energy": "Land a low drum accent.",
      "source": "https://github.com/kujolang/shipcheck/blob/7eedd9e02d8730d65e06e16f4984d909d23539bc/README.md",
      "seconds": 7
    },
    {
      "section": "DOCUMENT",
      "title": "Howl",
      "lines": [
        "Point a card at the working example.",
        "howl validate",
        "howl render"
      ],
      "note": "Produce local SVG, Markdown and HTML cards.",
      "energy": "Open into the closing brass theme.",
      "source": "https://github.com/kujolang/howl/blob/caf57b3f89da5e4ac25f2c2c7767a8fafc859722/README.md",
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
      "text": "Checkout broke. Again."
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "Here’s how I’d go from bug to release."
    },
    {
      "start": 7.8,
      "end": 15.18,
      "text": "First, I’d search the code for checkout. Kujo can do that right in the project.",
      "spoken": "First, I’d search the code for checkout. Koo-joe can do that right in the project."
    },
    {
      "start": 15.8,
      "end": 23.18,
      "text": "Then I’d record the broken flow in Lens. Now everyone can see the same click."
    },
    {
      "start": 23.8,
      "end": 31.18,
      "text": "I’d use CaseFile to save the failing test and leave a handoff for whoever picks it up.",
      "spoken": "I’d use Case File to save the failing test and leave a handoff for whoever picks it up."
    },
    {
      "start": 31.8,
      "end": 39.18,
      "text": "Two agents propose fixes. I’d record both runs and see which one still needs work."
    },
    {
      "start": 39.8,
      "end": 46.18,
      "text": "Time to check the release. Kennel installs ShipCheck, right from the terminal.",
      "spoken": "Time to check the release. Kennel installs Ship Check, right from the terminal."
    },
    {
      "start": 46.8,
      "end": 53.18,
      "text": "Run the gate on the repo. Read the blockers before making the call."
    },
    {
      "start": 53.8,
      "end": 61.18,
      "text": "Once the fix is in, I’d turn the working example into a card for the docs."
    },
    {
      "start": 61.8,
      "end": 65.6,
      "text": "That’s how I’d ship it."
    }
  ]
}
```
