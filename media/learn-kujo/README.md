# Learn Kujo

[Watch the 48-second film](Learn-Kujo.mp4) · [Open the course](https://kujo.robertdevore.com/)

The film follows the same counting problem across separate exercises. The [first build](https://kujo.robertdevore.com/build-1/) accepts alpha and beta. [Lesson 37](https://kujo.robertdevore.com/course/evaluation/) compares a proposed count with the actual list length. Its separate broken example exits 4. The opening juxtaposes those examples. The report itself returned two.

Lessons [37](https://kujo.robertdevore.com/course/evaluation/) and [38](https://kujo.robertdevore.com/course/evidence-and-handoffs/) introduce ecosystem tools. [Kujo Eval exit codes](https://github.com/kujolang/eval/blob/80d22bea12a7f437bd42498cb1efced17d877b9f/README.md) apply to its own suite runner. RunLedger and Casefile are options described in the lessons. The [capstone](https://kujo.robertdevore.com/capstone/) runs independently with strict replay.

## Reproduce the results

From the [course checkout](https://github.com/robertdevore/kujo.robertdevore.com/tree/cf897cfeeb8ceadd5a84d0bfb8316420af8db873) with Kujo 1.11.0, run the following. The first three files matched the copies served on the course site on December 23, 2026.

    kujo run --untrusted projects/report/main.kujo -- jobs alpha beta
    kujo run --untrusted examples/37.kujo
    kujo run --untrusted examples/37-break.kujo

Compare report.txt, pass.txt and break.txt. The last command deliberately fails. For cap.log and evidence.json run the following from the course checkout.

    cd projects/capstone
    mkdir -p work
    kujo package-install --frozen
    kujo test-run --untrusted tests.kujo
    kujo run --untrusted --allow-fs-read --allow-fs-write --allow-ai src/main.kujo

## Production

Copy [Dither Proof](https://github.com/kujolang/kujo-skills/tree/d38ecc1ca56c4e562f9ef739fd6af4e48ec2bbca/skills/kujo-video-styles/assets/dither-proof) into a new working folder. Overlay the production files here. The three PNGs are course captures from the homepage and lessons 37 and 38. The renderer uses the pinned Kujo SVG and Departure Mono, with original orchestral and launch cues joined at the intentional failure.

Run npm ci, node film.mjs --preview, bash master.sh and bash qa.sh in that order. The master script reuses picture.mp4 if present. Start fresh for picture changes. The [narrated edition](Learn-Kujo-Narrated.mp4) uses Brian on ElevenLabs v4. See the [transcript](transcript.txt) and [captions](captions.srt). Use bash master.sh narrated with cached takes. Generating new speech requires separate approval.
