# Tribunal • Who’s on call?

[Watch the film](Kujo-Tribunal.mp4) · [Captions](captions.srt) · [Voice script](transcript.txt)

A team of eight engineers has one person responsible for operations and a four-hour recovery target. Should they keep their modular monolith or split it into event-driven services? A design can be feasible and still lack a rollback owner.

## Inside the hearing

The film follows the [architecture example](evidence/docket.md). Each of the five roles submitted an independent first pass. The [Builder](evidence/testimony/builder.md) saw a feasible first step. The [Operator](evidence/testimony/operator.md) wanted clear ownership and a rollback plan. Read the [cross-examination](evidence/cross-examination.md), [fatal flaw review](evidence/kill-pass.md), [conditional ruling](evidence/ruling.md) and [decision packet](evidence/decision-packet.md).

The film paraphrases the roles. This is a real offline execution of Tribunal’s deterministic mock panel. No live model reviewed the proposal. The hearing illustrates how to document a decision. It does not establish which architecture the team should choose.

## Run the examples

Use [Tribunal 1.0.2 at the filmed revision](https://github.com/kujolang/tribunal/tree/580ef939d29edbfb1035a519a2c3b19bc3327993) with Kujo on PATH. These runs used Kujo 1.11.0. From the Tribunal root run the following.

```sh
./bin/tribunal review examples/gallery/architecture.md --panel strategic-five --mock
./bin/tribunal review examples/gallery/launch.md --panel fast-two-model --mock
./bin/tribunal review examples/gallery/incident.md --panel executioner-only --mock
```

Use the returned run ID with ./bin/tribunal verify RUN_ID and ./bin/tribunal replay RUN_ID. The [30-artifact architecture record](evidence/verification.json) passed verification and replay. Also included are two companion cases, a [regional launch](evidence/launch/docket.md) and a [47-minute queue outage](evidence/incident/docket.md). Verification checks the files against their manifest. These runs were unsigned. This folder retains selected outputs and verification summaries.

## Production

Kujo Dither Proof with the official site hero tribunal-adversarial-hearing.webp, K.svg, Departure Mono Regular and original Sound launch cue. The opening question leads to the staffing constraints at 3.48 seconds. Tribunal appears at 8.05. Role tabs switch between Builder and Operator at 11.86 and 14.35. The ruling lands at 17.72 and the invitation at 21.52.

Use a fresh production copy with Node 26 and FFmpeg. Run npm ci and node film.mjs preview. Reuse the local Brian v4 takes folder and copy script.json to voice.json for the narrated version. Run bash render.sh. With no voice.json the renderer makes an instrumental cut. Preserve the edited captions before rendering. See timing.json for cues and story.json for sources.
