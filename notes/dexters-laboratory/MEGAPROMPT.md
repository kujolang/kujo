# Dexter's Laboratory

Build a fully interactive 3D bloodstain observation studio in the Blood programming language. The player is a civilian analyst on the early shift at a fictional Miami lab. Give them one question worth turning a room upside down for. **Which of these marks breaks the pattern, and can you show your work?**

Use the adjacent room.png for art direction, slides/01.svg through 12.svg as the actual synthetic input set, and index.html as a clickable interaction sketch. Open it locally and try 01, 08 and 12 first. Build the final room from 3D geometry. The still is a mood reference. Keep the project separate from the Kujo runtime.

## A ninety-second first shift

- **0–15 seconds.** Start seated, close enough to read the stamped numbers on a walnut slide box. A desk fan turns in the reflection on a glass divider. A folded note says “One of twelve points away. Check the bench first.” Opening the brass latch fans out twelve glass carriers. Pick 01. Let the player skip directly to any slide.
- **15–35 seconds.** Slide the carrier under the camera. Turn the stage knob. The oval seems to shrink as the table tips. Hit the overhead stop and drag two calipers across the long and short diameters. The CRT draws a second outline using those measurements. A good fit gives 216 × 108 source pixels and a ratio of 0.50. Keep the player's outline visible alongside the reference when they differ.
- **35–50 seconds.** Pull 08. Two marks run together. The useful move here is to put down the calipers, circle the shared edge and stamp “Cannot measure reliably.” Reward the reason. Show where a single fitted outline would span empty space.
- **50–80 seconds.** Bring 12 to the illuminated drafting wall. Pin the center and trace several long axes. Each trace becomes a fine taut thread anchored to the plane. Orbit the wall. Hide alternate threads. One near ten o'clock misses the center. Let the player flag it before pulling the reveal lever. Show a dashed line for that exception and solid lines for the rest.
- **80–90 seconds.** Feed the marked card into a desktop printer. It comes out with the player's actual overlay, measurements, exclusions and a one-sentence observation. Example copy — “Eleven axes cross the center guide. The upper-left mark misses it. This diagram cannot tell us why.” File it or reopen any measurement.

## Give the room a specific identity

Capture the bright, uneasy calm of Dexter Morgan's workplace in the live-action crime drama. Use an original floor plan, props, lettering and cast-free presentation. No show footage, actors, voice imitation, logos or copied set shots.

Frame the microscope at left, a pale illuminated square below center, and a chunky instrument monitor angled inward on the right. Through sea-green wired glass, an empty corridor ends in hard morning light. Venetian blinds cast long amber stripes over brushed steel. Scatter a few period details with purpose — curled paper labels, grease-pencil ticks on the focus wheel, a half-empty coffee cup safely off the sample bench. Reserve deep oxblood for specimen material. Use warm ivory paper, dark petrol enamel and cool turquoise measurement guides. Pair condensed station lettering with monospaced instrument values. Keep the neutral inspection lamp independent of room lighting so the specular highlights never obscure an edge.

Make the box, hinge, carriers, stage rails, focus assembly, printer feed and thread anchors real meshes with contact shadows and plausible pivot points. A slide lifts clear of its slot before rotating. The microscope objective stops above the glass. Show the previous slide returning to its slot when a new one loads. Give each interaction a visible end state. Keep tools in the room and instructions close to the active surface. No permanent dashboard over the scene.

## Twelve studies, three drawers

| Slide | Task | Reference check |
|---|---|---|
| 01 Oblique | Set perpendicular calipers | 216 × 108 px, −25° in image space |
| 02 Round | Turn the axis dial | 200 px diameter, orientation undefined |
| 03 Needle | Compare with 01 at equal zoom | 320 × 48 px, ratio 0.15 |
| 04 Satellites | Outline only the central disc | Exclude detached dots |
| 05 Taper | Sort by apparent size | Seven marks shrink left to right |
| 06 Fan | Trace three distinct orientations | Compare the spread visually |
| 07 Mist | Zoom until dots merge or separate | Distinguish visible components from generated marks |
| 08 Overlap | Mark interrupted contours | Decline a single fit |
| 09 Crop | Flag missing boundaries | Left and bottom frame edges |
| 10 Brush | Toggle a proposed ellipse | Reject the irregular streaks |
| 11 Arc | Pin local axes along the bend | Orientation changes around the arc |
| 12 Outlier | Test a center guide | Mark at approximately (130,202), axis 15° instead of 30° modulo 180° |

Offer a guided shift and free study. In free study let two carriers sit side by side. Link zoom, swap left and right, or place one outline over the other on clear acetate. A challenge mode hides the reference until the player commits an observation. Score reproducibility, correct exclusions and explicit uncertainty. Never reward a guess about a person or event.

## Build contract

1. Inspect the available Blood compiler, examples, package support, graphics bindings and target platform. Record the exact version and a working build command. Prove a textured rotating plate, picking and a Blood-owned state update first. If native graphics support is missing, use the smallest supported foreign renderer boundary and explain its cost. Keep specimen state, geometry, comparison, history and reports in Blood. Do not invent compiler switches, packages or APIs. If compilation is blocked, document the precise failure and separate runnable prototypes from verified Blood work.
2. Package every asset locally. Rasterize the SVGs at build time if necessary, preserving the 600 × 600 source coordinate system. Keep reference annotations in separate data. The original images must remain immutable. Read the user's marks independently of the answer key. Reveal only on request.
3. Raycast the pointer into the specimen plane. Convert UV coordinates to source pixels with top-left origin, positive y down. Store all annotations there. Fit a long diameter between two endpoints and a perpendicular width through its midpoint. Reject zero length, swapped axes and off-image inputs with a recoverable explanation. Compute width divided by length. Treat orientation modulo 180°. Enable precise editing in orthographic overhead view. Reproject the marks when orbiting. Keep units in pixels.
4. On 12, measure perpendicular distance from the center guide (300,300) to each extended axis. Use a 3 px tolerance for the authored reference to allow integer center rounding. Separately show the player's deviations. Render the thread overlay slightly above the surface to avoid flicker. Never imply the threads recover a physical 3D origin.
5. Support orbit, zoom, focus, reset, undo, redo, keyboard selection, arrow-key fine adjustment, Escape to release a tool and reduced motion. Provide labeled controls and a flat inspection mode with identical results. Preserve edits across station changes. Save locally with a schema version, slide ID, image dimensions, endpoints, exclusions, reason, notes and reveal state. Export a readable report and deterministic JSON. Handle missing files and incompatible saves without losing the user's work.
6. Keep the exercise fictional and offline. Label the drawer, report and export “Synthetic training study.” No real evidence intake, biological identification, weapon attribution, impact reconstruction or forensic validity claims. Separate measured values, authored reference values and interpretation in every report.

## Proof of completion

Ship one complete loop for 01, 08 and 12 before polishing the rest. Then exercise all twelve. Test ratios, undefined orientation, overlap rejection, clipping, outlier distance, undo across slides, save/reopen and export round trips. Verify that a mark stays within one source pixel after camera and window changes. Check desktop and narrow layouts, keyboard-only play and reduced motion. Profile the room on the actual test machine and report frame time with hardware and resolution. Include source, local assets, build instructions, tests, a sample report, and captures of the drawer, overhead comparison and thread wall. State exactly what ran and what remains unverified.
