# Kennel · Grid Rush

[Watch the film](Kujo-Kennel.mp4) · [Transcript](transcript.txt) · [Captions](captions.srt)

Pause at 21 seconds for all 45 package names and latest versions. The [Kennel registry](https://kennel.kujolang.ai/) snapshot from December 23, 2026 contains 158 non-yanked versions. Each box represents one unique package. Grouping by the latest version gives 31 at v1.x, two at v2.x and 12 at v0.x.

The [public index](https://kennel.kujolang.ai/api/v1/index.json) and 45 package records are saved here with their original relative paths. Tile IDs follow group order, then index order within each group. The fifth v1.x tile is Changebucket. Its [release metadata](featured.json) and [archive listing](files.txt) support the chart. The downloaded archive matched the published SHA-256. The registry home page supplies the add command.

## Reproduce

Use a fresh copy of [Grid Rush assets](https://github.com/kujolang/kujo-skills/tree/f4eedab51b2ef500b2ac30422aadcb648e7a202b/skills/kujo-grid-rush/assets) and [narrate.mjs](https://github.com/kujolang/kujo-skills/blob/f4eedab51b2ef500b2ac30422aadcb648e7a202b/skills/kujo-video-styles/assets/dither-proof/narrate.mjs). Overlay this directory, including film.mjs. Use Node and FFmpeg.

    npm ci
    node verify-kennel.mjs
    node film.mjs --preview
    node narrate.mjs --plan

Reuse cached takes for Brian on Eleven v4. Generating missing takes with node narrate.mjs --allow-tts requires separate approval and provider access. Run bash render.sh to produce Grid-Rush.mp4. The shipped SRT has manually balanced line breaks. Keep the 45-entry catalog layout and narration in sync if refreshing the data.

## Brand assets

Use the complete [Kujo header SVG](https://kujolang.ai/assets/images/kujo-logomark.svg) on white, including its square and transparent cutout. The renderer supplies the SVG viewport dimensions and leaves all geometry intact. On dark surfaces a white border separates the mark from its surroundings. Use the site's [Departure Mono Regular](https://kujolang.ai/assets/sitekit/fonts/DepartureMono-Regular.woff2) without synthetic strokes. The [font license](DepartureMono-LICENSE.txt) is included.

The revised master retains the first edition's AAC stream. Check the bundled assets from this directory with the following command.

    shasum -a 256 -c brand.sha256
