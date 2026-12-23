# Rewind the model call

**25.5 seconds · KUJO · orchestral · 1080p60**

Make this film with $kujo-video-styles in dither-proof mode. Use the [pinned template](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/assets/dither-proof) and [production guide](https://github.com/kujolang/kujo-skills/tree/dd2a4bbb5653533b81c083f1044c6aade134b087/skills/kujo-video-styles/references/dither-proof.md) in a fresh directory. Deliver a finished MP4, plain transcript and timed SRT. Keep the editable inputs. Leave publishing to me.

## Direction

Let the tape metaphor carry the story. Pause after the question, then contrast the hit and miss paths. Use the checked-in fixture. Never show a provider key or a real conversation. Scope the zero to strict replay of the AI request.

Use $generate-kujo-dither-heroes for **a cassette deck with a visible spool of magnetic tape**. Replace hero.webp with a binary 1916 × 821 print, object on the right. Keep the left half clear. Use black and white, the Kujo SVG K and Departure Mono. Omit slide numbers, timer and progress ruler. Use the supplied copy below. Treat demo steps as illustrations unless you have recorded the actual run.

Direct Brian on Eleven v4 like an experienced developer talking to a peer. Keep the wit dry and the pace brisk. Leave room after the hook. Duck the music under speech and bring it back between lines. Use the bundled orchestral cue.

## Narration

| Seconds | Picture | Spoken line |
| --- | --- | --- |
| 0.25–3.32 | Hook | You fixed the parser. |
| 3.85–7.25 | KUJO | Why pay to ask the model again? |
| 7.75–13.22 | Replay the fixture | Save one response. Replay it while you change the code around it. |
| 13.75–17.25 | MATCH / STREAM | Same request? You get the saved answer. |
| 17.75–21.24 | NO MATCH / NETWORK | No match? Strict mode stops right there. |
| 21.85–25.20 | Close | Run the test again. Stay offline. |

## Build

Check the pinned evidence in sources. Commands are screen copy. Use disposable local fixtures for any live demonstration. Save each JSON block under its heading. Run `npm ci`, `node brief.mjs`, `node film.mjs preview` and `node narrate.mjs --plan`. Inspect every frame preview. With authorized ElevenLabs generation, audition the hook using `node narrate.mjs --allow-tts --audition`, then run `node narrate.mjs --allow-tts`. Shorten any overlong lines while preserving meaning. Run `bash render.sh`. Check the complete export for voice clarity, timing, factual scope and zero color.

### story.json

```json
{
  "tool": "KUJO",
  "kind": "demo",
  "music": "orchestral",
  "hook": [
    "SAME AI TEST.",
    "ANOTHER ",
    "API CALL?"
  ],
  "category": "STRICT REPLAY",
  "intro": "Test the code around the model.",
  "detail": "LOCAL AI CASSETTES",
  "closing": "TRY IT",
  "action": "Replay a saved response.",
  "url": "kujolang.ai",
  "sources": [
    "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/docs/AI_RUNTIME.md",
    "https://github.com/kujolang/kujo/blob/e1c29899fcca0f6f445e0f46e169abc19e714d05/examples/ai_enterprise_replay_showcase.kujo"
  ],
  "demo": "Replay the fixture",
  "steps": [
    "KUJO_AI_REPLAY=tests/fixtures/ai_cassettes",
    "KUJO_AI_REPLAY_MODE=strict",
    "Run the same AI request",
    "Look up its request hash"
  ],
  "proof": [
    [
      "MATCH",
      "HIT",
      "local",
      "Read the saved response",
      "STRICT REPLAY",
      "cassette"
    ],
    [
      "STREAM",
      "IN",
      "order",
      "Replay captured chunks",
      "STREAMING FIXTURE",
      "01 02 03"
    ],
    [
      "NO MATCH",
      "MISS",
      "error",
      "Return replay_miss",
      "NO LIVE FALLBACK",
      "Result.err"
    ],
    [
      "NETWORK",
      "0",
      "calls",
      "No provider request",
      "STRICT AI REPLAY ONLY",
      "offline"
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
      "text": "You fixed the parser."
    },
    {
      "start": 3.85,
      "end": 7.25,
      "text": "Why pay to ask the model again?"
    },
    {
      "start": 7.75,
      "end": 13.22,
      "text": "Save one response. Replay it while you change the code around it."
    },
    {
      "start": 13.75,
      "end": 17.25,
      "text": "Same request? You get the saved answer."
    },
    {
      "start": 17.75,
      "end": 21.24,
      "text": "No match? Strict mode stops right there."
    },
    {
      "start": 21.85,
      "end": 25.2,
      "text": "Run the test again. Stay offline."
    }
  ]
}
```
