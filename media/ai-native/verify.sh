#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
movie=${1:-film.mp4}
ffprobe -v error -show_entries stream=codec_name,width,height,duration,nb_frames "$movie"
# Every pixel must have neutral chroma after decoding, including transition frames.
ffmpeg -v error -xerror -i "$movie" -filter_complex \
  '[0:v]extractplanes=u+v[u][v];[u][v]hstack,format=gray' -threads 2 -f rawvideo - |
node --input-type=module -e '
let size = 0;
for await (const bytes of process.stdin) {
  if (!bytes.equals(Buffer.alloc(bytes.length,128))) throw Error("Non-neutral chroma");
  size += bytes.length;
}
const frames = size / (1920 * 1080 / 2);
if (frames !== 5400) throw Error("Unexpected chroma plane size");
console.log(frames, "monochrome frames");
'
