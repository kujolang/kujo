# Kujo Software Factory

[Watch the reel](Software-Factory.mp4) · [Explore the project](https://github.com/kujolang/software-factory)

The camera follows one task from the workflow definition to an issue board. The code sequence shows selected lines from [factory/dispatch.kujo](https://github.com/kujolang/software-factory/blob/d12f1a4728699f461d279e9b19a437ebfac8a96c/factory/dispatch.kujo#L52-L69). Dispatch routes the work. Workcell isolates generated code while independent checks decide whether a candidate can advance.

The Factory Floor and Issue Tracker panels use stills from [the recorded demo](https://github.com/kujolang/software-factory/blob/8c9d6bc2c4716893fdc91d6e14815cd9f7eba92d/docs/media/software-factory-demo.mp4). Each uiN.png comes from N minus half a second, cropped to the interface and converted to grayscale. See the [history of that run](https://github.com/kujolang/software-factory/blob/8c9d6bc2c4716893fdc91d6e14815cd9f7eba92d/docs/PROVENANCE.md). The final branches show other supported tasks, not additional results from that run.

## Render

Use Node 26, npm and FFmpeg. Run `npm ci`, then `node film.mjs preview` to generate eight stills. Move the existing MP4 aside before running `bash render.sh`. The renderer refuses to overwrite a master.

The animation uses the site K, Departure Mono and the [Dispatch](https://kujolang.ai/assets/images/ecosystem/dispatch-workflow-orchestration.webp) and [Workcell](https://kujolang.ai/assets/images/ecosystem/workcell-contained-execution.webp) illustrations. The instrumental is the Kujo Dither Proof action cue. The [visual reference](https://x.com/samardotdev/status/2136585345819169232) inspired the opening definition, line movement through code and branching finish. All sequences are authored in film.mjs.
