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
for (const key of "tool category hook intro detail closing action url sources".split(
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
const hero=await loadImage("hero.webp");
ctx.fillStyle=paper;
ctx.fillRect(0,0,1916,821);
ctx.drawImage(hero,1916-hero.width,Math.floor((821-hero.height)/2));
ctx.fillRect(0,0,1000,821);
const pixels = ctx.getImageData(0, 0, 1916, 821);
const buckets = Array.from({ length: 90 }, () => []);
for (let i = 0; i < pixels.data.length; i += 4) {
  const shade=pixels.data[i] >= 128 ? 255 : 0;
  pixels.data[i]=pixels.data[i+1]=pixels.data[i+2]=shade;
  if (shade) continue;
  const x = (i / 4) % 1916,
    y = Math.floor(i / 4 / 1916);
  const grain = (Math.imul(i, 2654435761) >>> 0) / 4294967296;
  const edge = (1916 - x) / 1000 + 0.12 * Math.sin(y / 79) + 0.38 * grain;
  if (x < 1000 + grain * 90) {pixels.data[i+3]=0;continue;}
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
function outline(x,y,w,h,col=ink,weight=2){c.strokeStyle=col;c.lineWidth=weight;c.strokeRect(x,y,w,h)}
function draw(t) {
  rect(0, 0, 1920, 1080, paper);
  const scene = starts.findLastIndex((v) => v <= t),
    q = t - starts[scene];
  logo(c, 78, 52, 58);
  type("KUJO", 151, 83, 36, ink);
  type("EVAL   /   REFUND SIMULATION",1824,84,31,ink,"right");
  if (!scene) {
    const [first, lead, last] = story.hook;
    const size = fit(
      first.length > lead.length + last.length ? first : lead + last,
      1640,
      135,
    );
    let n = Math.floor(
      ((first.length + lead.length + last.length + 2) * t) / 2.05,
    );
    let w = type(first.slice(0, n), 100, 358, size, ink);
    n -= first.length + 2;
    let z = type(lead.slice(0, Math.max(0, n)), 100, 552, size, ink);
    if (n > lead.length)
      badge(last.slice(0, n - lead.length), 100 + z, 552, size);
    else rect(110 + (n < 0 ? w : z), n < 0 ? 290 : 485, 36, 100, ink);
    for (let x = 0; x < 1720; x += 4) {
      const peak = Math.exp(-(((x - 600 * t) / 300) ** 2));
      for (let j = 0; j < 30; j++) {
        const y =
          786 +
          Math.sin(x / 155 + t * 3 + j * 0.062) * (12 + peak * 65) +
          (j - 15) * 3;
        if ((x * 13 + j * 43) % 101 < 90 - j * 2)
          rect(100 + x, Math.round(y), 3, 2, ink);
      }
    }
  } else if (scene === 2 || scene === last) {
    boards((q * 4) / ((starts[scene + 1] ?? seconds) - starts[scene]));
    c.save();
    c.translate(-130 * (1 - ease(q * 3)), 0);
    const intro = scene === 2;
    const label = intro ? story.category : story.closing;
    const copy = intro ? story.intro : story.action;
    badge(label, 98, 254, fit(label, 830, 35));
    const size = fit(story.tool, 855, 346);
    type(story.tool, 78, 502, size, ink);
    type(copy, 100, 718, fit(copy, 875, 44));
    if (intro) type(story.detail, 100, 844, fit(story.detail, 870, 31));
    else badge(story.url, 100, 853, fit(story.url, 835, 54));
    c.restore();
  } else if(scene===1){
    const miss=t>=6.52;
    const k=ease((miss?t-6.52:q)*4);
    line(96,179,1824,179);line(96,884,1824,884);
    badge("REFUND   /   ORDER 049",96,269,45);
    type("USD",1810,269,42,ink,"right");
    type("APPROVED",96,425,52);
    type("$49",74,639,290);
    for(let i=0;i<15;i++)rect(668,364+i*32,4,15,ink);
    type("AGENT REQUEST",769,425,52);
    if(miss){
      rect(758,508,1054,284*k,ink);
      type("$4,900",1285,644+45*(1-k),251,paper,"center");
    }else{
      for(let i=0;i<6;i++) rect(770+155*i,629,116,28,Math.floor(q*6)%6===i?ink:"#bbb");
    }
    type(miss?"100× THE APPROVED AMOUNT":"CHECKING THE REFUND REQUEST",96,955,46);
    for(let i=0;i<88;i++)rect(1360+i*5,925,1+(i*37%4),62,ink);
  } else if(scene>=3){
    const fixed=scene===5;
    const count=scene===3?Math.min(100,Math.floor(100*clamp(q/2.35))):100;
    const bad=!fixed && count>=49;
    const passed=count-Number(bad);
    badge(scene===3?"EVAL COMPARE":fixed?"RERUN   /   CORRECTED":"RELEASE GATE",96,254,44);
    const big=scene===3?passed+"/100":fixed?"100/100":"BLOCKED";
    type(big,78,491,fit(big,954,218));
    const lines=scene===3?["Baseline      100 / 100",count<100?"Checking candidate…":"Candidate      99 / 100","ONE SQUARE PER REFUND"]:
      fixed?["Order 049     $49","All refund checks passed","EXIT 0   /   RELEASE STEP RAN"]:
      ["Order 049     $4,900","Expected      $49","EXIT 1   /   RELEASE STEP SKIPPED"];
    type(lines[0],98,687,57);type(lines[1],98,773,57);
    badge(lines[2],99,915,39);
    for(let i=0;i<100;i++){
      const x=1092+74*(i%10),y=194+74*Math.floor(i/10);
      outline(x,y,64,64);
      if(i===48&&bad){
        line(x+10,y+10,x+54,y+54,ink,9);line(x+54,y+10,x+10,y+54,ink,9);
      }else if(i<count)rect(x,y,64,64,ink);
    }
    if(bad && count===100){
      const x=1092+74*8+32,y=194+74*4+32;
      const z=51+5*Math.sin(t*7);
      rect(x-z,y-z,2*z,2*z,paper);outline(x-z,y-z,2*z,2*z,ink,5);
      line(x-28,y-28,x+28,y+28,ink,12);line(x+28,y-28,x-28,y+28,ink,12);
    }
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
