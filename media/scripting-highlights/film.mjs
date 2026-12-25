import { loadImage, createCanvas } from "@napi-rs/canvas";
import { readFileSync, writeFileSync } from "node:fs";
import { once } from "node:events";
import { logo } from "./brand.mjs";
import { plan } from "./timeline.mjs";
const story = JSON.parse(readFileSync("story.json", "utf8"));
function check(value) {
  if (Array.isArray(value)) {
    if (!value.length) throw Error("Empty list");
    value.forEach(check);
    return;
  }
  if (typeof value !== "string" || !value.trim())
    throw Error("Missing story copy");
}
for (const key of "tool hook closing action url sources cards".split(
  " ",
))
  check(story[key]);
if (
  !Array.isArray(story.hook) ||
  story.hook.length !== 3 ||
  !Array.isArray(story.sources)
)
  throw Error("Expected a three-part hook and sources");
const timeline = plan(story);
const { starts, seconds, fps, frames, cuts } = timeline;
const last = starts.length - 1;
function fit(text, width, max) {
  c.font = max + "px 'Departure Mono'";
  const size = Math.min(
    max,
    Math.floor((max * width) / c.measureText(text).width),
  );
  if (size < 28) throw Error("Shorten copy: " + text);
  return size;
}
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
function badge(str, x, y, s = 35) {
  c.font = s + "px 'Departure Mono'";
  let width = c.measureText(str).width;
  rect(x, y - s * 0.75, width + 32, s * 1.5, ink);
  type(str, x + 16, y, s, paper);
}

// Bucket the print by a seeded, irregular diagonal front. Reveal each dot
// once at its native resolution so the halftone stays stable in motion.
const print = createCanvas(1916, 821),
  ctx = print.getContext("2d");
ctx.drawImage(await loadImage("hero.webp"), 0, 0);
const pixels = ctx.getImageData(0, 0, 1916, 821);
const buckets = Array.from({ length: 90 }, () => []);
for (let i = 0; i < pixels.data.length; i += 4) {
  if (pixels.data[i]) continue;
  const x = (i / 4) % 1916,
    y = Math.floor(i / 4 / 1916);
  const grain = (Math.imul(i, 2654435761) >>> 0) / 4294967296;
  const edge = (1916 - x) / 1000 + 0.12 * Math.sin(y / 79) + 0.38 * grain;
  if (x < 990 + grain * 113) { pixels.data[i + 3] = 0; continue; }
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
function draw(t) {
  rect(0, 0, 1920, 1080, paper);
  const scene = starts.findLastIndex((v) => v <= t),
    q = t - starts[scene];
  logo(c, 78, 52, 58);
  type("KUJO", 151, 83, 36, ink);
  const card = story.cards[scene-1];
  type(card ? card[0] : "SERIOUS SCRIPTING",335,83,29);
  if (!scene) {
    const [first,lead,punch]=story.hook;
    type(first,94,347,143);
    type(lead,101,518,102);
    if(q>1.99) badge(punch,100,690,100);
    for(let i=0;i<6;i++){
      const x=1230+i*102;
      for(let j=0;j<93;j++){
        const h=clamp((q-i*0.13)*1.7)*(0.68+0.23*Math.sin(q*3+i*2));
        for(let k=0;k<10;k++){
          const size=j<93*h?Math.max(1,8-6*j/93):1;
          rect(x+k*9,924-j*9,size,size,ink);
        }
      }
    }
  } else if(scene===last){
    boards(q*4/(seconds-starts[last]));
    badge(story.closing,98,254,35);
    type(story.tool,78,502,fit(story.tool,855,346));
    type(story.action,100,718,fit(story.action,875,44));
    badge(story.url,100,853,54);
  } else {
    const [,a,b,code,result,title,rows]=card;
    const file=story.sources[scene-1].split("/").pop();
    const phase=q/(starts[scene+1]-starts[scene]);
    const size=fit(a.length>b.length?a:b,910,141);
    type(a,90,309+45*(1-ease(q*4)),size);
    type(b,90,471+45*(1-ease(q*4)),size);
    type(code.slice(0,Math.ceil(code.length*ease(q*1.3))),99,652,fit(code,910,43));
    badge(result,99,835,fit(result,860,54));
    // A screened, moving ink field surrounds the output window.
    rect(1070,151,758,790,ink);
    c.fillStyle=paper;
    for(let j=0;j<98;j++) for(let i=0;i<94;i++){
      if(i>5&&i<88&&j>13&&j<84)continue;
      const d=Math.hypot(i-47-25*Math.sin(q*2),j-49-26*Math.cos(q*2));
      const s=1+5*(.5+.5*Math.cos(d*.151-q*2));
      c.fillRect(1074+i*8,155+j*8,s,s);
    }
    rect(1113,254,672,584,paper);
    rect(1118,259,662,574,ink);
    type(title,1153,322,39,paper);
    line(1153,380,1745,380,paper);
    if(scene===6){
      const n=Math.floor(2000*clamp((phase-.22)*2.3));
      type(rows[0],1153,468,48,paper);
      type((2000-n).toLocaleString("en-US")+" missing",1153,562,48,paper);
      for(let i=0;i<100;i++)
        rect(1154+i%20*30,651+Math.floor(i/20)*26,i<80?13:i<80+n/100?24:3,18,paper);
    }else rows.forEach((row,i)=>{
      const p=ease(q*3.6-.52*i);
      if(!p)return;
      const y=478+i*(rows.length===4?94:118);
      const focus=scene===1&&i===2||scene===3&&i===1||scene===5&&i===2;
      if(focus)rect(1136,y-36,624*p,72,paper);
      const x=1153+26*(1-p);
      type(row.slice(0,Math.ceil(p*row.length)),x,y,fit(row,572,scene===2?53:42),focus?ink:paper);
      if(scene===2)rect(1153,y+45,11*[36,50,12][i]*p,12,paper);
      if(scene===4&&p>.98)type("OK",1736,y,39,paper,"right");
    });
    type(file,1449,991,32,ink,"center");
  }
  for (let cut of cuts) {
    for (let j = 0; j < 13; j++) {
      let p = (t - cut) * 3.5 + 0.5 - 0.045 * Math.sin(j * 3);
      if (p > 0 && p < 1)
        rect(
          64 + 1792 * clamp(2 * p - 1),
          151 + j * 60,
          1792 * (1 - Math.abs(2 * p - 1)),
          61,
          ink,
        );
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
