import {readFileSync, writeFileSync} from "node:fs";
import {plan} from "./timeline.mjs";
const story = JSON.parse(readFileSync("story.json"));
const {starts,seconds}=plan(story);
const lines = [
  "Your agent needs one line. Why send the whole file?",
  "Kujo builds AI into the language runtime.",
  ...story.chapters.map(ch=>ch.caption),
  "Try a quiet check on your own Kujo file."
];
const cues=lines.map((text,i)=>({start:starts[i]+0.23,end:(starts[i+1]??seconds)-0.3,text}));
const time=t=>new Date(Math.round(t*1000)).toISOString().slice(11,23).replace(".",",");
const wrap=str=>str.match(/.{1,49}(?:\s|$)/g).map(x=>x.trim()).join("\n");
writeFileSync("captions.srt",cues.map(({start,end,text},i)=>
  [i+1,time(start)+" --> "+time(end),wrap(text),""].join("\n")).join("\n"));
writeFileSync("transcript.txt",lines.join("\n\n")+"\n");
if(process.argv.includes("--plan"))writeFileSync("voice.json",JSON.stringify({cues}));
