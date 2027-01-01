# Widescreen narrated social trailer

The 1920 × 1080 version of Social.md uses a new side-by-side composition with the same benchmark scope, art, Bloodshot plates and music. It leaves both earlier productions intact.

Run npm ci in a disposable copy. For fresh narration, node voice.mjs --allow-tts uses paid ElevenLabs v4 with stock Brian through the existing macOS videoops Keychain entry. It caches MP3 takes and timing metadata locally. Do not commit takes. Run bash wide.sh with cached takes and FFmpeg to render the picture, mix and WebVTT. The 25.6 second trailer uses scene-timed English captions. New voice renders may differ in pacing, so audition before distributing. The dedicated share/deploy-wide.sh checks the approved master hash.
