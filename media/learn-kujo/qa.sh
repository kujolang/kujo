set -eo pipefail
ffprobe -v error -show_entries stream=codec_name,width,height,duration,nb_frames "${1:-Learn-Kujo.mp4}"
ffmpeg -i "${1:-Learn-Kujo.mp4}" -vn -af ebur128=peak=true -f null - 2>&1|tail -13
ffmpeg -y -v error -xerror -i "${1:-Learn-Kujo.mp4}" -filter_complex "[0:v]split=2[a][b];[a]extractplanes=u+v[u][v];[u][v]hstack[uv];[b]fps=1,scale=240:-2,tile=6x8[p]" -map '[p]' -frames:v 1 review.jpg -map '[uv]' -pix_fmt gray -f rawvideo - | node --input-type=module -e 'let n=0;for await(const b of process.stdin){if(!b.equals(Buffer.alloc(b.length,128)))throw Error("chroma");n+=b.length}console.log(n/1036800,"monochrome frames")'
