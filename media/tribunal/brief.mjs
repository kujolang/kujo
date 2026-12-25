import { readFileSync } from "node:fs";
import { plan } from "./timeline.mjs";
const story = JSON.parse(readFileSync("story.json", "utf8"));
const timing = plan(story);
const styles = {
  launch:
    "124 BPM. Upbeat cinematic reveal, bright piano, rising strings, live drums and brass.",
  action:
    "120 BPM. Modern action thriller, syncopated cello, muted guitar, analog bass and tight breakbeats.",
  orchestral:
    "80 BPM. Reflective orchestral score, felt piano, bowed bass, warm chamber strings and restrained percussion.",
};
const sections = [];
if (story.chapters) {
  sections.push({
    start: 0,
    end: 7.5,
    description: "Introduce a memorable motif. First reveal at 3.5 seconds.",
  });
  for (const [i, ch] of story.chapters.entries()) {
    const start = timing.starts[i + 2],
      end = timing.starts[i + 3];
    const description =
      ch.energy ??
      (ch.bars
        ? "Thin the arrangement under the data."
        : ch.focus
          ? "Emphasize the reveal then leave space."
          : "Carry the motif with steady forward motion.");
    if (typeof description !== "string" || !description.trim())
      throw Error("Invalid energy cue");
    if (sections.at(-1).description === description) sections.at(-1).end = end;
    else sections.push({ start, end, description });
  }
  sections.push({
    start: timing.starts.at(-1),
    end: timing.seconds,
    description: "Resolve with one clean final chord and a natural tail.",
  });
}
console.log(
  JSON.stringify(
    {
      timing,
      score: story.chapters
        ? {
            seconds: timing.seconds,
            caption: {
              description:
                "Original instrumental film score. " +
                styles[timing.music] +
                " No vocals or chiptune. Wide, dynamic mix.",
            },
            sections,
          }
        : null,
    },
    null,
    2,
  ),
);
