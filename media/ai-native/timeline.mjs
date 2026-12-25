// Fixed opening and end card, with a wipe between sections.
export function plan(story) {
  const starts = [0, 3.5];
  const cuts = [3.5, 7.5];
  let end = 7.5;
  for (const [i, chapter] of story.chapters.entries()) {
    const {section, title, seconds, source, references, lines, bars, art, note, caption} = chapter;
    if (![section,title,note,caption].every(x=>x?.trim()) ||
        ![source,...references].every(ref=>story.sources.includes(ref)) ||
        !(bars?.length === 2 || (art && lines?.length >= 1 && lines.length <= 4)) ||
        seconds !== 7) throw Error("Invalid chapter " + i);
    if (i && section !== story.chapters[i-1].section) cuts.push(end);
    starts.push(end);
    end += seconds;
  }
  starts.push(end);
  cuts.push(end);
  const seconds = end + 4.5;
  const fps = 30;
  return {starts,cuts,seconds,fps,frames:seconds*fps};
}
