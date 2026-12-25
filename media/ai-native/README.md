# Kujo · AI native

A three-minute instrumental film about how Kujo controls the context an agent receives. The 24 chapters move from runtime calls to the CLI, standard library, ecosystem and opt-in Agents SDK contracts. Captions are an optional reading track.

## Rebuild

Use Node 26 and FFmpeg with libx264 and AAC. From this directory run

```sh
npm ci
node captions.mjs
node film.mjs preview
bash render.sh
bash verify.sh
```

Inspect frame0.png through frame26.png for the chapter layouts. The renderer refuses to overwrite film.mp4. The expected output is 5,400 monochrome frames at 1920 × 1080 and 30 fps. The MP4 and preview images are local exports.

## Evidence

Each story.json chapter cites a repository, revision and file. RepoMap uses a source SHA-256. The artifacts collection is under Kujolang/kujo-repos/artifacts in its parent checkout. Commands use Kujo 1.11.0. Function names with empty parentheses identify APIs. Consult their signatures before calling them.

The two charts use the [Agents SDK offline fixtures](https://github.com/kujolang/agents-sdk/tree/61e9ad9e9d8a2de6beb14c85496313bd93d61246/tests/fixtures/context). The first compares skill_full and skill_initial. The second sums current_input_estimate and optimized_input_estimate once per scenario. All seven fixture_task_success flags were true. The reduction is 100 × (1 − 605 / 7779), rounded to 92.2%. These synthetic inputs cannot establish production quality or provider savings.

## Credits

The Kujo dither-proof preset supplies the processor print, full Kujo mark and Departure Mono. The 22 chapter illustrations are existing Kujo ecosystem prints from kujolang.ai-provider-ecosystem at 9fe542106ac6bfa76c4f5187454850ca2bca485d under assets/images/ecosystem. Sound generated the original instrumental score. The mix uses loudness normalization and a closing fade.

## Public player

[Watch on Cloudflare Workers](https://kujo-ai-native-film-5bd74a.devio-digital.workers.dev/)

From this directory, keep the approved master as Kujo-AI-Native.mp4. Run
`node share/build.mjs` to stage only the public player, captions, artwork,
font, transcript and 4 MiB movie segments. Deploy from share with Wrangler 4
and run `bash share/verify.sh` to compare the served MP4 with the local
master and exercise seeking. The Worker streams one continuous file.
