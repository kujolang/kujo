import { readFileSync, writeFileSync, copyFileSync, mkdirSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
process.chdir(fileURLToPath(new URL(".", import.meta.url)));
const movie = process.argv[2] || "../Kujo-AI-Native.mp4";
const bytes = readFileSync(movie);
const size = 4 * 1024 * 1024;
mkdirSync("public", {recursive:true});
for (let i=0; i*size<bytes.length; i++) {
  writeFileSync("public/part-"+i+".bin",bytes.subarray(i*size,(i+1)*size));
}
writeFileSync("public/length.txt",String(bytes.length));
writeFileSync("public/captions.vtt","WEBVTT\n\n"+readFileSync("../captions.srt","utf8").replace(/(\d\d:\d\d:\d\d),(\d{3})/g,"$1.$2"));
for(const file of ["K.svg","DepartureMono-Regular.woff2","DepartureMono-LICENSE.txt","transcript.txt"]) copyFileSync("../"+file,"public/"+file);
copyFileSync("index.html","public/index.html");
execFileSync("ffmpeg",["-loglevel","error","-y","-ss","5.8","-i",movie,"-frames:v","1","public/poster.png"]);
