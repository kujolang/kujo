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
  type(["BUILD LOG","SCRIPTING","catalog.kujo","catalog.kujo","catalog.kujo","SCRIPTING"][scene],335,83,26);
  if (!scene) {
    const [first, lead, last] = story.hook;
    const size = fit(
      first.length > lead.length + last.length ? first : lead + last,
      1640,
      99,
    );
    let n = Math.floor(
      ((first.length + lead.length + last.length + 2) * t) / 2.4,
    );
    let w = type(first.slice(0, n), 100, 406, size, ink);
    n -= first.length + 2;
    let z = type(lead.slice(0, Math.max(0, n)), 100, 552, size, ink);
    if (n > lead.length)
      badge(last.slice(0, n - lead.length), 100 + z, 552, size);
    else rect(110 + (n < 0 ? w : z), n < 0 ? 353 : 499, 36, 100, ink);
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
  } else if (scene === 1 || scene === last) {
    boards((q * 4) / ((starts[scene + 1] ?? seconds) - starts[scene]));
    c.save();
    c.translate(-130 * (1 - ease(q * 3)), 0);
    const intro = scene === 1;
    const label = intro ? story.category : story.closing;
    const copy = intro ? story.intro : story.action;
    badge(label, 98, 254, fit(label, 830, 35));
    const size = fit(story.tool, 855, 346);
    type(story.tool, 78, 502, size, ink);
    type(copy, 100, 718, fit(copy, 875, 44));
    if (intro) type(story.detail, 100, 844, fit(story.detail, 870, 31));
    else badge(story.url, 100, 853, fit(story.url, 835, 54));
    c.restore();
  } else {
    const first = scene === 2, restart = scene === 3;
    const scanned = first ? Math.floor(8000 * clamp(q/3.55))
      : restart ? Math.floor(8000 * clamp(q/2.25) + 2000 * clamp((q-2.25)/1.36))
      : Math.floor(10000 * clamp(q/1.25));
    const writes = first ? scanned : restart ? Math.max(0,scanned-8000) : 0;
    const matches = scanned - writes;
    const num = n => n.toLocaleString("en-US");
    const stopped = first && scanned === 8000;
    badge(stopped ? "CONTROLLED STOP" : first ? "BUILD CATALOG" : restart ? "RESTART" : "RUN AGAIN",98,229,39);
    type(num(writes),80,442,213);
    type("PAGES WRITTEN",100,601,53);
    line(100,683,930,683);
    type(first ? "10,000 products" : num(matches)+" verified",100,762,56);
    type(first ? "JSON  →  HTML" : restart ? "read_file(path) == html" : "FILE ACCESS ONLY   /   NETWORK OFF",99,869,35);
    // Each cell represents a product in input order. The cursor is illustrative.
    rect(1050,151,774,774,ink);
    c.fillStyle=paper;
    for(let i=0;i<10000;i++){
      const x=1088+(i%100)*7,y=189+Math.floor(i/100)*7;
      const size=i<matches ? 3 : i<scanned ? 6 : i<(restart?8000:first?0:10000) ? 5 : 1;
      const inset=Math.floor((7-size)/2);
      c.fillRect(x+inset,y+inset,size,size);
    }
    if(scanned && scanned<10000 && !stopped)
      rect(1060,189+Math.floor(scanned/100)*7,754,3,paper);
    type("1 SQUARE = 1 PRODUCT",1050,970,29);
    type("100 × 100",1824,970,29,ink,"right");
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
