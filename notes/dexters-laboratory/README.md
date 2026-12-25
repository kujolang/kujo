# Dexter’s Laboratory

Open **Laboratory.html** in a WebGL 2 browser. The built file is self-contained and works offline. To create it from this directory on a fresh checkout, run the commands below. The checked-in WebAssembly module means the web build does not require a Blood compiler.

```sh
npm ci
npm run build
npm test
npm run test:browser
npm run test:mobile
npm run test:archive
npm run test:replay
npm run test:title
```

The browser tests use locally installed Google Chrome. The mobile test sends two-finger input at a 390 × 844 viewport, checks zoom and annotation isolation, and rotates to 844 × 390 for the hidden interactions. It writes bench, drawer, comparison, measurement, wall, report and narrow-screen screenshots plus an exported JSON study under `verification/`. The build embeds the twelve SVG geometry fixtures, synthetic droplet and Miami exterior textures, the renderer and Blood module. Departure Mono, Oswald, Caveat and Barlow Condensed fonts are bundled locally with their license notices alongside the Three.js license. The source template is `index.html`. The original `room.png` is the art reference. The furnishings and instruments are modeled in `scene.blood`. Three.js creates their meshes in `room.js`.

The title and instrument readouts use [Departure Mono](https://github.com/rektdeckard/departure-mono) by Helena Zhang (SIL OFL 1.1, see fonts/LICENSE). Hover or tap the name to start drips near the selected letter. With keyboard focus, press Enter or Space. Reduced motion shows stationary beads.

## Photo archive

The bench starts with S1. **Stain patterns** includes droplets, pooling, a trail and a partial footwear transfer (S1–S4). The four views in slides/stains.webp and six prints in slides/cases.webp are AI-generated training artwork. All case identities and scenes are fictional. Swipe horizontally across the bench to turn toward either board, then tap any pinned photo to open its case. Pinch and drag the enlargement or use the zoom slider. Switch between the portrait, scene and exhibits using thumbnails. Inspect loads the selected stain and Report opens its form. S3 and S4 share the rear lot file. Tap Ruth Bell on the victims board, then **Compare S3 + S4** to inspect both exhibits. The case and report show live mark and exclusion counts. Case activity includes earlier entries even after a clear, and follows undo and redo. The link comes from the fictional case log and implies no scientific match. Existing sessions resume on the saved slide. Select **Photo archive** or **Slides** to use P1–P5. These are full-frame photographs, letterboxed to preserve aspect ratio. Annotations use a 600 × 600 display grid. Values are not physical measurements. Each photograph includes attribution in Inspect and in its report. No answer key applies.

On a phone, turn to landscape and reset the view. Tap the sheet beside the keyboard for a paper report, the red-capped vial for a 3.8-second simulated spill, or a black microscope eyepiece to explore the three photomicrographs. Blood owns spill timing and simulation. The fixed-step solver moves liquid between cells, and Blood shades the film from local thickness and slope and sends the finished pixels to Canvas. Tap the spill to clear it early. Reduced motion uses a brief stationary tint. The lab opens at night. Tap the desk lamp to switch to daylight and again for night. Try the box latch and coffee cup too.

## Early shift

1. Select **Guided shift**, then **Inspect 01**. Drag along the oval's long diameter and adjust the short axis. **Reveal** compares the result to the authored geometry. Choose **Next · 08**.
2. Click where the two shapes merge. Record why an ellipse would be unreliable. Continue to 12.
3. Trace threads through marks on 12. Flag the exception and open **Thread wall**. Drag the wall to inspect the lines, reveal the reference and toggle alternate threads. Use **Report** for a printable overlay. Open the included `sample-study.json` via **? → Open JSON** to review an example.

**Free study** allows direct selection. **Challenge** hides references until a mark is recorded. Use the comparison selector for linked focus, swap and overlay. Shift-drag pans the inspection canvas. In the room, drag to orbit and scroll to zoom. With the page focused, use arrow keys and +/−. On touchscreens, drag the room with one finger. Pinch the bench, thread wall or specimen to zoom. On a magnified specimen, pan with two fingers or tap Reset to fit. A pinch cancels an unfinished gesture before committing a mark. On the overhead canvas use arrows to move, Shift for larger steps and Enter to start and finish. Escape cancels a mark or returns to the bench. The **?** dialog controls reduced motion.

Autosave uses browser-local storage when available. Download JSON before moving the file or clearing browser data. JSON includes all slides and the journal up to the undo cursor. Blood compacts the note table on save. Superseded notes in committed history stay readable, while text referenced only by undone edits stays out of the download and autosave. The live undo and redo history remains intact. Use print for a single-slide report. The journal holds 4,096 operations. Undo and redo work across slides in the current session. Reopening a save restores committed entries up to the undo cursor.

Slides 01–12 remain synthetic exercises. The droplet texture is mapped onto the source ellipses. The first three caliper standards retain precise outlines. The other samples vary the edge texture while preserving center positions and axis angles. Measurements use a 600 × 600 source grid with the origin at top left. Angle is modulo 180 degrees, with no orientation for circles. Authored threads use a 3 px center tolerance. Free observations are recorded without claiming a match. No real evidence intake or physical reconstruction is supported.

## 3D reconstruction

Choose **3D reconstruction** from the Study mode menu above the bench. Drag to orbit, pinch to zoom or use the preset views. Play or scrub the six simulated paths. Select a numbered path and check your answer. Exercises cycle through finding a different launch point, the first landing and the longest flight. Paths toggles the lines, including after playback ends. The simulation uses model units and known starting conditions. It cannot determine an origin from a photograph.

Study format v1 retains the case journal and optionally saves the exercise and score in `reconstruction`. Older studies still open. The 3D exercise runs separately from plate annotation.

## Blood build

The tested compiler was Blood 0.0.22 (#22a8a91f) on Linux x86_64 with Clang and wasm-ld 21. Rebuild in this directory with the compiler and linker on PATH, then repeat the web build and tests.

```sh
blood build lab.main --target wasm32-unknown-unknown --emit cdylib -o lab.wasm
```

Keep all Blood sources together when compiling. The lab runs locally in the browser.

- `main.blood`, `journal.blood` and `reports.blood` own the study journal, validation, grading, case links, report observations and labels.
- `scene.blood`, `camera.blood` and `drawing.blood` describe the 3D lab, animations, board layout and annotation geometry.
- `interaction.blood` and `optics.blood` handle station transitions, inspector tools, gestures and coordinate transforms.
- `liquid.blood` simulates the spill. `reconstruction.blood` and `projection.blood` generate, score and project the trajectory exercises.
- `panels.blood` projects case and exercise controls. `documents.blood` assembles the report, activity log, inspector readout and structured annotation export. `notebook.blood` manages recovery and note references. `shortcuts.blood` routes keyboard input and positions hints.
- `rig.blood`, `mounts.blood`, `printing.blood`, `surfaces.blood` and `textures.blood` build boards, fixtures, materials, lighting and labels. `specimens.blood` reads the bundled ellipse fixtures. `refraction.blood` shades liquid and `lettering.blood` samples rendered glyphs for the drips.
- `commands.blood`, `contacts.blood`, `navigation.blood`, `playback.blood` and `viewport.blood` coordinate touch input, camera motion and frame timing. `catalog.blood` and `display.blood` supply exhibit details and form updates. `session.blood` validates the journal and exercise together before restoring either.

## Source share and browser boundary

Run `npm run -s measure` to print the input files and both measurements. The command counts the Blood package sources and uses esbuild's input graph for the browser JavaScript. It includes the hand-written WebAssembly bindings and renderer adapters. It excludes the package declaration, HTML, CSS, tests, tooling, dependencies and generated artifacts. Formatting affects source counts. They measure neither execution time nor download size.

| Revision | Blood lines | JavaScript lines | Blood share |
| --- | ---: | ---: | ---: |
| 23d9eb73 | 3,597 | 2,268 | 61.3% |
| 852b14eb | 6,954 | 1,594 | 81.4% |
| b7103485 | 7,393 | 1,537 | 82.8% |
| b7103485 excluding blank lines and full-line // comments | 6,735 | 1,520 | 81.6% |

The current browser build still uses JavaScript to instantiate WebAssembly, exchange typed views, wire events and dialogs, load assets, store strings, encode and download JSON, and draw through Three.js, WebGL and Canvas. It also coordinates screen updates. The flat inspection canvas remains available without WebGL.

A path toward an all-Blood application layer is to move the remaining event and rendering sequences into Blood and expose a reusable browser host for DOM, GPU, file and storage calls. A build that still ships that host would continue to include JavaScript. Keep it in the count.

The desktop Chrome smoke test on an Intel i7-9750H with Radeon Pro 5300M via ANGLE Metal at 1340 × 800 measured six synchronized zoom frames at 31, 33, 30, 28, 29 and 28 ms. This small sample includes readback and excludes startup. Mobile checks use Chrome touch emulation.

## Cloudflare Workers

Open [Dexter’s Laboratory](https://dexters-laboratory.devio-digital.workers.dev/) on a phone. The public site serves the same standalone build. Browser saves stay on each device and origin. Use JSON export and import to move a study between them.

Run `npm run build` and check that `worker-assets/` contains only `index.html`. To publish an update from this directory, run `npx wrangler@4.177.0 deploy` with the appropriate Cloudflare account. The static asset directory is separate from the source files, sample study and local test reports.

## Photograph credits

The files in `slides/photos/` are unchanged JPEGs with local filenames. Each retains its own terms. Zoom, annotations and the microscope field are display layers. Credit and license links travel with each exported photograph record.

- P1 · [Blood.jpg](https://commons.wikimedia.org/wiki/File:Blood.jpg), Nyki m · [CC BY 1.0](https://creativecommons.org/licenses/by/1.0/)
- P2 · [Pattern formation in drying blood drops, Figure 1](https://pmc.ncbi.nlm.nih.gov/articles/PMC8405133/figure/RSTA20200391F1/), Michael J. Hertaeg, Rico F. Tabor, Alexander F. Routh and Gil Garnier, The Royal Society · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- P3 · [Normal Adult Blood Smear.JPG](https://commons.wikimedia.org/wiki/File:Normal_Adult_Blood_Smear.JPG), Keith Chambers · [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/)
- P4 · [Humanrbc1000x.jpg](https://commons.wikimedia.org/wiki/File:Humanrbc1000x.jpg), John Alan Elson · [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/)
- P5 · [Sedimented red blood cells.jpg](https://commons.wikimedia.org/wiki/File:Sedimented_red_blood_cells.jpg), MDougM · Public domain

The desk sheet and Report button open the same fictional Homicide Section form. It includes the active exhibit, annotations and notes. Only the S series is assigned to fictional cases. Photographs and diagrams remain reference material. Use Print report for the paper layout, or Export JSON for the study and associated training case.
