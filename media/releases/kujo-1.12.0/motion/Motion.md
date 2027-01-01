# One order. Three requests.

Kujo 1.12.0, 88 seconds at 24 fps. This film follows a fictional order through an animated physical representation of a Kujo program. The sorting line, shipping labels, request paths and machinery are illustrations. The third request completes first. The three results return in input order, including when the promises mix pending and cached values.

Feature sources are the 1.12.0 CHANGELOG.md, docs/RELEASE_NOTES_1_12_0.md, docs/STANDARD_LIBRARY.md, docs/AI_RUNTIME.md, docs/generated/UNSAFE_INVENTORY.md and benchmarks/grace-ichor/IMPROVEMENTS.md. Comparisons refer only to the matched sort peak RSS and immediate top-level JSON array count on the same Mac. The unsafe inventory covers executable matches within inventoried sources only. Live callbacks, HTTP/2 and typed built-ins are opt-in. Standalone compilation is a Linux x86-64 preview.

## Rebuild

Work in a disposable copy of this directory. Copy K.svg, DepartureMono-Regular.woff2, DepartureMono-LICENSE.txt, brand.mjs and Drop.flac from the parent release production. Use npm ci with Node, Chrome, FFmpeg and WebGL 2. Use a fresh rush directory for each edit. The renderer caches completed frames.

1. Run node shoot.mjs for shot previews. Run node shoot.mjs --film for all 3D frames and node labels.mjs for the macro label shots.
2. Only with paid synthesis authorization run node motion-voice.mjs --allow-tts. This uses the existing macOS videoops Keychain entry and stock Brian with ElevenLabs eleven_v4. Keep motion-takes private. Audition new takes because duration varies.
3. Run bash motion-audio.sh. The soundtrack edits the existing original Sound instrumental in Drop.flac and adds procedural scanner, motor, relay and impact effects. See ../Social.md for the score provenance.
4. Run bash finish-motion.sh for the H.264/AAC master and cover. Review cuts and audio before distribution. edit.json maps start times to camera shots. Negative IDs select shipping-label inserts. Captions are in motion.vtt.
5. The dedicated Worker in ../share/deploy-motion.sh takes the production directory. Test the range handler using node --test ../share/motion-worker.test.mjs. Verify the downloaded hash against the master and run node verify-live.mjs after deployment.
