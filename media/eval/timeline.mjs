export function plan(s) {
  const long = s.chapters !== undefined;
  const choices = {
    benchmark: "orchestral",
    release: "launch",
    demo: "action",
    article: "orchestral",
  };
  const kind = s.kind ?? (long ? "article" : "benchmark");
  if (!Object.hasOwn(choices, kind)) throw Error("Unknown story kind");
  const music = !s.music || s.music === "auto" ? choices[kind] : s.music;
  if (!Object.values(choices).includes(music))
    throw Error("Unknown music style");
  const starts = [0, 3.5],
    cuts = [3.5, 7.5];
  let end = 7.5;
  if (long) {
    if (!Array.isArray(s.chapters) || !s.chapters.length)
      throw Error("Missing chapters");
    for (const [i, ch] of s.chapters.entries()) {
      const seconds = ch.seconds ?? 6;
      if (!Number.isInteger(seconds) || seconds < 4 || seconds > 20)
        throw Error("Use 4–20 seconds per chapter");
      if (
        ![ch.section, ch.title, ch.note, ch.source].every(
          (x) => typeof x === "string" && x.trim(),
        ) ||
        !s.sources.includes(ch.source)
      )
        throw Error("Check chapter copy and source " + i);
      if (
        ch.focus !== undefined &&
        (typeof ch.focus !== "string" || !ch.focus.trim() || ch.bars)
      )
        throw Error("Focus requires text lines");
      if (ch.bars !== undefined) {
        if (ch.lines !== undefined) throw Error("Choose lines or bars");
        if (
          !Array.isArray(ch.bars) ||
          !ch.bars.length ||
          ch.bars.length > 5 ||
          !ch.bars.every(
            (r) =>
              Array.isArray(r) &&
              r.length === 2 &&
              typeof r[0] === "string" &&
              r[0].trim() &&
              typeof r[1] === "string" &&
              /^\d+(\.\d+)?$/.test(r[1]) &&
              Number.isFinite(Number(r[1])) &&
              Number(r[1]) > 0,
          )
        )
          throw Error("Expected 1–5 labeled positive decimal strings");
      } else if (
        !Array.isArray(ch.lines) ||
        !ch.lines.length ||
        ch.lines.length > 4 ||
        !ch.lines.every((x) => typeof x === "string" && x.trim())
      )
        throw Error("Expected 1–4 lines");
      if (i && ch.section !== s.chapters[i - 1].section) cuts.push(end);
      starts.push(end);
      end += seconds;
    }
  } else {
    starts.push(end, 13.5, 15.5, 17.5, 19.5);
    cuts.push(13.5);
    end = 21.5;
  }
  starts.push(end);
  cuts.push(end);
  const seconds = end + (long ? 4.5 : 4);
  const fps = long ? 30 : 60;
  return {
    starts,
    cuts,
    seconds,
    fps,
    frames: seconds * fps,
    music,
    track: long
      ? "feature-" + music + ".wav"
      : music === "orchestral"
        ? "score.flac"
        : music + ".flac",
  };
}
