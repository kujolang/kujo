# Learn Kujo in 40 lessons

[Download the film](Kujo-40.mp4) · [Jump to a lesson](lessons.md) · [Transcript](transcript.txt) · [Captions](Kujo-40.srt)

The two-minute film shows the benefits of each exercise across six builds and the capstone. Each lesson has 2.5 seconds on screen. Pause on any example or use the guide for the complete program. Cards show source or command fragments and selected output, with the full standard output in runs.json. All 40 positive examples ran successfully on Kujo 1.11.0. The deliberate failure exercises are separate.

## Verification

Use the [course checkout](https://github.com/robertdevore/kujo.robertdevore.com/tree/cf897cfeeb8ceadd5a84d0bfb8316420af8db873) at the linked revision. Review the example permissions before running. The verifier executes the course's untrusted examples with the individual flags in course.json, including strict AI replay.

    node verify.cjs /path/to/course
    node validate.cjs /path/to/course

## Production

Copy the [Dither Proof assets](https://github.com/kujolang/kujo-skills/tree/d38ecc1ca56c4e562f9ef739fd6af4e48ec2bbca/skills/kujo-video-styles/assets/dither-proof) into an empty folder. Overlay these files. Install from the lockfile with npm ci. The homepage is a course capture. The skyline and towers are original canvas drawings. The master pairs Brian on ElevenLabs v4 with an edit of the [Grid Rush instrumental](https://github.com/kujolang/kujo-skills/blob/d38ecc1ca56c4e562f9ef739fd6af4e48ec2bbca/skills/kujo-grid-rush/assets/score.flac). The mix uses a 96 BPM pulse with the music ducked under speech. Keep the Grid Rush skill installed or pass the path to its score.flac to mux.sh. Use the cached takes for the voice pass. Fresh synthesis requires separate authorization.

    node film.mjs --preview
    bash build.sh
    node narrate.mjs
    bash mux.sh
    bash qa.sh

The English caption track is optional. Shorter subtitle boundaries are estimated within each timed narration cue.
