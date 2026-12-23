# That screenshot is already out of date

**25.5 seconds · HOWL · launch · 1080p60**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Make this feel like a product reveal. Treat the four outputs as successive pulls from a press. Use a real public example. Keep publishing out of the demo. The gallery is generated locally.

Use $generate-kujo-dither-heroes for **a printing press pulling code samples onto a sheet of proof cards**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the bundled launch cue.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | Changed one line of code? |
| 3.85–7.25 | HOWL | Time to redo that screenshot. Again. |
| 7.75–13.22 | From a project with howl.json | Point Howl at the real example file. Validate the manifest and render. |
| 13.75–17.25 | GRAPHIC / DOCS | Get a graphic and a Markdown card. |
| 17.75–21.24 | WEB / GALLERY | Plus HTML and a gallery you can open locally. |
| 21.85–25.20 | Close | Next edit? Just render again. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "HOWL",
  "kind": "demo",
  "music": "launch",
  "hook": [
    "CHANGED A CODE SAMPLE?",
    "THERE GOES THE ",
    "SCREENSHOT."
  ],
  "category": "SHOWCASE CARDS",
  "intro": "Keep examples tied to source.",
  "detail": "OFFLINE   /   HOWL.JSON",
  "closing": "TRY IT",
  "action": "Render your first gallery.",
  "url": "github.com/kujolang/howl",
  "sources": [
    "https://github.com/kujolang/howl/blob/caf57b3f89da5e4ac25f2c2c7767a8fafc859722/README.md"
  ],
  "demo": "From a project with howl.json",
  "steps": [
    "howl validate",
    "howl list",
    "howl render",
    "dist/howl/"
  ],
  "proof": [
    [
      "GRAPHIC",
      "SVG",
      "card",
      "For a visual example",
      "LOCAL OUTPUT",
      ".svg"
    ],
    [
      "DOCS",
      "MD",
      "card",
      "For the README",
      "LOCAL OUTPUT",
      ".md"
    ],
    [
      "WEB",
      "HTML",
      "card",
      "Open a single example",
      "LOCAL OUTPUT",
      ".html"
    ],
    [
      "GALLERY",
      "INDEX",
      "page",
      "Browse the full set",
      "LOCAL OUTPUT",
      "index.html"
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
      "text": "Changed one line of code?"
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "Time to redo that screenshot. Again."
    },
    {
      "start": 7.75,
      "end": 13.22,
      "text": "Point Howl at the real example file. Validate the manifest and render."
    },
    {
      "start": 13.75,
      "end": 17.25,
      "text": "Get a graphic and a Markdown card."
    },
    {
      "start": 17.75,
      "end": 21.24,
      "text": "Plus HTML and a gallery you can open locally."
    },
    {
      "start": 21.85,
      "end": 25.2,
      "text": "Next edit? Just render again."
    }
  ]
}
```
