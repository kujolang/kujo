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
if (!story.chapters) {
  for (const key of ["demo", "steps", "proof"]) check(story[key]);
  if (
    !Array.isArray(story.proof) ||
    story.proof.length !== 4 ||
    story.proof.some((row) => !Array.isArray(row) || row.length !== 6) ||
    !Array.isArray(story.steps) ||
    story.steps.length > 6
  )
    throw Error("Expected 1–6 steps and four 6-field proofs");
}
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
function outline(x, y, w, h) {
  c.strokeStyle = ink;
  c.lineWidth = 2;
  c.strokeRect(x, y, w, h);
}
function grid(t, x, y, size, count) {
  for (let i = 0; i < 64; i++) {
    let X = x + (i % 8) * size,
      Y = y + Math.floor(i / 8) * size,
      d = clamp(count - i);
    outline(X, Y, size - 7, size - 7);
    if (d) rect(X, Y + (1 - d) * 25, size - 7, size - 7, ink);
  }
}
function draw(t) {
  rect(0, 0, 1920, 1080, paper);
  const scene = starts.findLastIndex((v) => v <= t),
    q = t - starts[scene];
  logo(c, 78, 52, 58);
  type("KUJO", 151, 83, 36, ink);
  const chapter = story.chapters?.[scene - 2];
  const section =
    scene === 0
      ? "QUESTION"
      : scene === 1
        ? story.tool
        : scene === last
          ? "SOURCE"
          : (chapter?.section ?? (scene === 2 ? "WORKFLOW" : "PROOF"));
  type(section.replace(/^\d+\s*\/\s*/, ""), 335, 83, 24, ink);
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
  } else if (chapter) {
    const { title, bars, lines, note } = chapter;
    const progress = q / (starts[scene + 1] - starts[scene]);
    type(title, 96, 248 + 55 * (1 - ease(q * 2)), fit(title, 1700, 84), ink);
    line(96, 334, 1824, 334);
    if (chapter.focus) {
      const size = fit(chapter.focus, 815, 220);
      type(
        chapter.focus,
        88,
        555 + 80 * (1 - ease(q)),
        size,
        ink,
      );
      lines.forEach((row, j) => {
        const n = Math.ceil(row.length * ease(q - 0.25 - j * 0.4));
        type(row.slice(0, n), 975, 460 + j * 88, fit(row, 835, 43));
      });
      for (let j = 0; j < 140; j++) {
        const h = 10 + Math.pow(Math.sin(j * 0.034 + q), 2) * 68;
        for (let k = 0; k < h; k += 6) rect(100 + j * 6, 770 - k, 4, 4, ink);
      }
    } else if (bars) {
      const max = Math.max(...bars.map((r) => Number(r[1])));
      bars.forEach(([label, value], j) => {
        let y = 416 + j * (400 / bars.length);
        type(label, 100, y, fit(label, 425, 40));
        outline(560, y - 21, 976, 42);
        rect(
          560,
          y - 21,
          ((976 * Number(value)) / max) * ease(q - j * 0.18),
          42,
          ink,
        );
        type(value, 1820, y, fit(value, 254, 42), ink, "right");
      });
    } else {
      const step = lines.length;
      for (let j = 0; j < step; j++) {
        const phase = q - 0.18 - j * 0.48;
        const y = 405 + j * 100;
        if (phase < 0) continue;
        const size = fit(lines[j], 1390, 54);
        rect(110, y - 3, 58, 6, ink);
        type(
          lines[j].slice(0, Math.ceil(lines[j].length * ease(phase * 1.35))),
          250,
          y,
          size,
        );
      }
      for (let j = 0; j < step; j++)
        rect(1710, 378 + j * 100, 55, 55 * clamp(progress * step - j), ink);
    }
    badge(note, 96, 866, fit(note, 1650, 37));
  } else if (scene === 2) {
    type(story.demo, 95, 218, fit(story.demo, 1700, 54));
    line(96, 294, 1824, 294);
    line(734, 333, 734, 907);
    const progress = clamp(q / 4.3);
    grid(q, 108, 393, 59, 64 * progress);
    story.steps.forEach((row, i) => {
      const phase = q - (4 * i) / story.steps.length;
      if (phase < 0) return;
      const y = 408 + i * 85;
      const size = fit(row, 975, 39);
      if (i === story.steps.length - 1) badge(row, 786, y, size);
      else
        type(
          row.slice(0, Math.ceil(row.length * ease(phase * 1.6))),
          786,
          y,
          size,
        );
    });
  } else {
    const [label, value, unit, caption, scope, result] = story.proof[scene - 3];
    badge(label, 96, 275, fit(label, 1040, 35));
    const size = fit(value, 810, 235);
    const w = type(
      value,
      79,
      520 + 90 * (1 - ease(q * 3)),
      size,
      ink,
    );
    type(unit, 115 + w, 570, fit(unit, 280, 98), ink);
    type(caption, 98, 746, fit(caption, 1090, 53));
    type(scope, 100, 850, fit(scope, 1090, 32));
    // Suite order, with the second check failing on the missing key.
    for (let i=0;i<6;i++){
      const x=1323+155*(i%3), y=i<3?318:640;
      const fill=ease((q-i*.055)*3);
      outline(x,y,136,136);
      if(i===1 && (scene===4||scene===5)){
        line(x+28,y+28,x+28+80*fill,y+28+80*fill,ink,12);
        line(x+108,y+28,x+108-80*fill,y+28+80*fill,ink,12);
      }else rect(x,y+136*(1-fill),136,136*fill,ink);
    }
    rect(1296, 490, 505, 103, paper);
    const resultSize = fit(result, 410, 48);
    type(result, 1546, 542, resultSize, ink, "center");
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
