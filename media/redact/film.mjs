import { loadImage, createCanvas } from "@napi-rs/canvas";
import { readFileSync, writeFileSync } from "node:fs";
import { once } from "node:events";
import { logo } from "./brand.mjs";
import { plan } from "./timeline.mjs";
const story = JSON.parse(readFileSync("story.json", "utf8"));
const timeline = plan(story);
const { starts, seconds, fps, frames, cuts } = timeline;
const last = starts.length - 1;
const canvas = createCanvas(1920, 1080),
  c = canvas.getContext("2d");
const ink = "#000",
  paper = "#fff";
const clamp = (x) => Math.min(1, Math.max(0, x)),
  ease = (x) => 1 - (1 - clamp(x)) ** 4;
const rect = (x, y, w, h, col) => {
  c.fillStyle = col;
  c.fillRect(x, y, w, h);
};
function line(x, y, X, Y, col = ink, w = 2) {
  c.beginPath();
  c.moveTo(x, y);
  c.lineTo(X, Y);
  c.strokeStyle = col;
  c.lineWidth = w;
  c.stroke();
}
function type(str, x, y, s, col = ink, align = "left") {
  c.font = s + "px 'Departure Mono'";
  c.textAlign = align;
  c.fillStyle = col;
  c.textBaseline = "middle";
  c.fillText(str, x, y);
  return c.measureText(str).width;
}
// Bucket the print by a seeded, irregular diagonal front. Reveal each dot
// once at its native resolution so the halftone stays stable in motion.
const print = createCanvas(1916, 821),
  ctx = print.getContext("2d");
ctx.drawImage(await loadImage("hero.webp"), 244, -42);
const pixels = ctx.getImageData(0, 0, 1916, 821);
const buckets = Array.from({ length: 90 }, () => []);
for (let i = 0; i < pixels.data.length; i += 4) {
  if (pixels.data[i]>127) {pixels.data[i+3]=0;continue;}
  const x = (i / 4) % 1916,
    y = Math.floor(i / 4 / 1916);
  const grain = (Math.imul(i, 2654435761) >>> 0) / 4294967296;
  const edge = (1916 - x) / 1000 + 0.12 * Math.sin(y / 79) + 0.38 * grain;
  if(x<1040+grain*87){pixels.data[i+3]=0;continue;}
  buckets[Math.floor(clamp((edge + 0.12) / 1.55) * 89)].push(i);
  pixels.data[i + 3] = 0;
}
let visible = 0;
function boards(t) {
  const next = Math.round(90 * clamp(t / 1.5) * clamp((4 - t) / 0.55));
  if (next !== visible) {
    for (let j = Math.min(visible, next); j < Math.max(visible, next); j++)
      for (const offset of buckets[j])
        pixels.data[offset + 3] = next > visible ? 255 : 0;
    ctx.putImageData(pixels, 0, 0);
    visible = next;
  }
  c.drawImage(print, 2, 130);
}
const scan=JSON.parse(readFileSync("evidence/scan.json"));
const result=readFileSync("evidence/result.md","utf8");
const verify=JSON.parse(readFileSync("evidence/verify.json"));
const roles=result.match(/\[(FOUNDER|TECH_LEAD|EMAIL_1)\]/g);
function draw(t) {
 const scene=starts.findLastIndex(x=>x<=t), q=t-starts[scene], p=q/((starts[scene+1]??seconds)-starts[scene]);
 const dark=[0,2,5].includes(scene), fg=dark?paper:ink,bg=dark?ink:paper;
 rect(0,0,1920,1080,bg);
 logo(c,78,52,58,dark);
 type("KUJO",151,83,36,fg);
 type(["INTELLIGENCE BRIEF","DOCUMENT SECURITY","REDACT  /  POLICY","REDACT  /  SANITIZE","REDACT  /  VERIFY","REDACT  /  LOCAL MODE","BUILT WITH KUJO"][scene],324,83,26,fg);
 const tag=(str,x,y,s=34)=>{
   const w=type(str,x+15,y,s,fg);
   rect(x,y-s*.8,w+30,s*1.6,fg);type(str,x+15,y,s,bg);
 };
 const ticks=(x,y,w,h,col)=>{
   for(let i of [0,1])for(let j of [0,1]){
     const X=x+i*w,Y=y+j*h;
     rect(X,Y,i?-44:44,3,col);rect(X,Y,3,j?-44:44,col);
   }
 };
 const sweep=(x,y,w,h,f)=>{
   if(f<=0||f>=1)return;
   const Y=y+h*f;
   rect(x,Y,w,4,fg);
   for(let i=1;i<16;i++) { c.globalAlpha=.5*(1-i/16);rect(x,Y-i*5,w,2,fg); }
   c.globalAlpha=1;
 };
 if(scene===0){
   // A file under a moving inspection light.
   type("ONE LAUNCH MEMO.",88,259,74,paper);
   type(String(Math.round(scan.detections*clamp((q-.48)/1.09))).padStart(2,"0"),64,553,410,paper);
   tag("DETECTIONS",94,843,62);
   ticks(962,160,850,820,paper);
   c.save();c.translate(1386,568);c.rotate(-.076+.036*p);c.scale(.92+.07*p,.92+.07*p);
   rect(-331,-364,690,760,"#777");rect(-348,-380,690,760,paper);
   type("LAUNCH NOTE",-288,-282,57);line(-287,-219,278,-219);
   ["Robert and Ashley","Team Updraft","UpdraftCentral","robert@example.com","$12,500","2026-09-18"].forEach((str,i)=>{
     const y=-152+i*70;
     const w=type(str,-288,y,35);
     rect(-294,y-23,(w+19)*ease((q-.48-i*.235)*2.15),46,ink);
   });
   type("SYNTHETIC SAMPLE",-287,310,25);
   for(let i=0;i<94;i++)if((i*37)%11<7)rect(75+i*2.2,284,1+i%3,46,ink);
   c.restore();sweep(950,152,884,836,(q-.1)/2.36);
 }else if(scene===1||scene===last){
   boards(p*4);
   tag(scene===1?"LOCAL REDACTION":"OPEN SOURCE",90,266);
   type(story.tool,75,486,229);
   type(scene===1?"Review before you send.":"Keep control of the copy.",90,679,54);
   tag(scene===1?".TXT   /   .MD":story.url,90,839,43);
 }else if(scene===2){
   type("Set the rules.",84,252,111,paper);
   tag("sample.policy.yaml",1230,260,38);
   const rules=[["person_names","role-preserve"],["emails","placeholder"],["api_keys","remove"],["exact_dates","date-generalize"]];
   rules.forEach(([a,b],i)=>{
      const y=455+i*147,k=ease((q-i*.38)*1.75);
      line(96,y-75,1824,y-75,"#888");
      type(a,108,y,55,paper);
      for(let j=0;j<23*k;j++)rect(675+j*13,y-3,5,5,paper);
      if(k>0)tag(b.slice(0,Math.ceil(k*b.length)),1070,y,51);
   });
 }else if(scene===3){
   type("Keep the context.",87,231,95);
   type("ORIGINAL   /   SAMPLE",105,373,32);
   type("SANITIZED COPY",1062,373,32);
   ["Robert","Ashley","robert@example.com","Test API key"].forEach((a,i)=>{
      const y=482+i*137,k=ease((q-.2-[0,.38,1.32,2.23][i])*1.84);
      line(99,y-65,1823,y-65);
      const w=type(a,107,y,52);
      rect(99,y-36,(w+22)*k,72,ink);
      type("=>",861,y,43);
      if(k>.49)type((roles[i]??"REMOVED").slice(0,Math.ceil((k-.49)*27)),1061,y,60);
   });
 }else if(scene===4){
   tag("VERIFIER REPORT",91,242);
   type(String(verify.warnings.length),75,506,319);
   type("WARNINGS",94,727,91);
   type("Review before sharing.",96,873,48);
   ticks(994,204,818,701,ink);
   type("LOCAL AUDIT",1054,303,54);
   ["detections.jsonl","decisions.jsonl","transformations.jsonl","verifier-report.json"].forEach((v,i)=>{
     const y=459+i*99, k=ease((q-.4-i*.28)*1.8);
     line(1056,y-53,1749,y-53);
     type(v.slice(0,Math.ceil(v.length*k)),1056,y,43);
   });
 }else{
   // A dithered radar sweep with a silent perimeter.
   const x=1397,y=554;
   for(let i=1;i<=5;i++){c.beginPath();c.arc(x,y,80*i,0,Math.PI*2);c.strokeStyle="#aaa";c.lineWidth=2;c.stroke()}
   for(let i=0;i<120;i++){
     const a=4.8+q*2.08-i*.013;
     for(let j=4;j<80;j++)if((i*73+j*17)%121>i)rect(x+5*j*Math.cos(a),y+5*j*Math.sin(a),3,3,paper);
   }
   ticks(x-405,y-405,810,810,paper);
   line(x-411,y,x+411,y,"#aaa");line(x,y-411,x,y+411,"#aaa");
   rect(x-17,y-17,34,34,paper);
   type("NO CLOUD.",85,382,111,paper);
   if(q>.93)type("NO AI CALLS.",85,549,111,paper);
   tag("RUNS ON YOUR MACHINE",94,780,45);
 }
 for(const cut of cuts){
    const u=(t-cut)*5+.5;
    if(u>0&&u<1)for(let i=0;i<15;i++){
      const f=clamp(u*1.3-((i*17)%7)*.044);
      rect(0,150+i*60,1920*Math.sin(f*Math.PI),61,i%3===0?"#161616":ink);
    }
 }
}
if (process.argv[2] === "preview") {
  for (let i = 0; i < starts.length; i++) {
    draw(starts[i] + ((starts[i + 1] ?? seconds) - starts[i]) * 0.8);
    writeFileSync("frame" + i + ".png", canvas.toBuffer("image/png"));
  }
} else
  for (let i = 0; i < frames; i++) {
    draw(i / fps);
    if (!process.stdout.write(Buffer.from(canvas.data())))
      await once(process.stdout, "drain");
  }
