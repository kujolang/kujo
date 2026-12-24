// Run from this directory. stdout is a raw RGBA stream for ffmpeg.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const { once } = require("node:events");
const { createCanvas, GlobalFonts, loadImage } = require("@napi-rs/canvas");
const { decompress } = require("wawoff2");
const sharp = require("sharp");
const four = process.argv.includes("--four");
const dog = four || process.argv.includes("--retriever");
const local = dog || process.argv.includes("--local");
const results = require("../results.json");
const W = 1800,
  H = 1080,
  fps = 60;
const screen = createCanvas(W, H),
  ctx = screen.getContext("2d");
const clamp = (x) => Math.min(1, Math.max(0, x));
const smooth = (x) => ((x = clamp(x)), x * x * (3 - 2 * x));
const black = "#0a0a0a",
  white = "#ffffff";
let logo;
function text(s, x, y, size, align = "left", ink = black) {
  ctx.font = size + 'px "Departure Mono"';
  ctx.fillStyle = ink;
  ctx.textAlign = align;
  ctx.textBaseline = "middle";
  ctx.fillText(s, x, y);
}
function box(x, y, w, h, color = black) {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}
function mark(x, y, h) {
  ctx.drawImage(logo, x, y, (h * 1527) / 1536, h);
}
const source = fs.readFileSync(dog ? "../retriever/dog.gray" : "../cat.gray");
// Downsample using the actual area coverage to retain the halftone at video scale.
async function bitmap(values, side) {
  const raw = await sharp(values, {
    raw: { width: 1000, height: 1000, channels: 1 },
  })
    .resize(side, side)
    .ensureAlpha()
    .raw()
    .toBuffer();
  const canvas = createCanvas(side, side);
  const g = canvas.getContext("2d");
  const img = g.createImageData(side, side);
  img.data.set(raw);
  g.putImageData(img, 0, 0);
  return canvas;
}
// Show enlarged samples in the mixed states so individual pixels survive
// recompression. The final portrait uses the full input.
function mosaic(values, cells) {
  const canvas = createCanvas(side, side);
  const g = canvas.getContext("2d");
  for (let y = 0; y < cells; y++)
    for (let x = 0; x < cells; x++) {
      const i =
        Math.floor((1000 * y) / cells) * 1000 + Math.floor((1000 * x) / cells);
      const shade =
        (values[i] * 3 + values[i + 1] + values[i + 1000] + values[i + 1001]) /
        6;
      const v = Math.round(shade);
      g.fillStyle = "rgb(" + v + "," + v + "," + v + ")";
      g.fillRect(
        Math.round((x * side) / cells),
        Math.round((y * side) / cells),
        Math.ceil(side / cells),
        Math.ceil(side / cells),
      );
    }
  return canvas;
}
let seed = 42;
function random() {
  return (seed = (seed * 48271) % 2147483647);
}
function shuffled(n) {
  const p = Uint32Array.from({ length: n }, (_, i) => i);
  for (let i = n - 1; i > 0; i--) {
    let j = random() % (i + 1);
    const tmp = p[i];
    p[i] = p[j];
    p[j] = tmp;
  }
  return p;
}
// First measured shuffle, following the warm-up. Middle image is the
// column pass in transposed display order. Tile reveals are illustrative.
shuffled(1000000);
const order = shuffled(1000000);
const noise = Buffer.alloc(1000000),
  columns = Buffer.alloc(1000000);
const count = new Uint32Array(1000);
order.forEach((v, i) => {
  noise[i] = source[v];
  const x = v % 1000;
  columns[count[x]++ * 1000 + x] = source[v];
});
const tiles = shuffled(100);
const packed = dog || process.argv.includes("--packed");
const data = require("../packed-results.json");
function mean(key) {
  const runs = [data.default_first, data.serial_first].flatMap((set) => {
    const values = set[key].runs;
    assert.equal(values.length, 108);
    assert(values.every((t) => Number.isFinite(t) && t > 0));
    return values;
  });
  return runs.reduce((a, b) => a + b, 0) / runs.length;
}
if (packed && !dog) {
  assert.equal(data.unit, "ms");
  assert.equal(
    require("node:crypto").createHash("sha256").update(source).digest("hex"),
    data.image_sha256,
  );
}
const single = dog && require("../retriever/report.cjs");
const lanes = dog
  ? [
      ["Kujo", single.kujo, "1 worker"],
      ...(four ? [["Rattle", single.rattle, "1 worker"]] : []),
      ["Blood", single.blood, "1 worker"],
      ["Rust", single.rust, "1 worker"],
    ]
  : packed && local
    ? [
        ["Kujo", mean("kujo"), "Up to 6 workers"],
        ["Kujo", mean("serial"), "1 worker"],
        ["Rust", mean("rust"), "1 thread"],
      ]
    : local
      ? [
          ["Rust", results.rust.mean],
          ["Kujo", results.kujo.mean],
        ]
      : [
          ["Rattle", 9.87],
          ["Blood", 10.58],
          ["Rust", 10.67],
          ["Kujo", packed ? mean("kujo") : results.kujo.mean],
        ];
const winner = lanes.reduce(
  (best, lane, i) => (lane[1] < lanes[best][1] ? i : best),
  0,
);
const side = four ? 406 : packed && local ? 530 : local ? 610 : 406,
  gap = four ? 30 : packed && local ? 48 : local ? 70 : 30;
const left = (W - lanes.length * (side + gap) + gap) / 2;
const top = four ? 330 : packed && local ? 268 : local ? 211 : 322;
const switchMs = local ? Math.ceil(results.rust.mean * 144) / 144 : 10.75;
const introFrames = 156;
const switchFrame = introFrames + Math.round(switchMs * 144);
const endFrame = packed
  ? introFrames + Math.ceil(Math.max(...lanes.map((lane) => lane[1])) * 144)
  : switchFrame + 186;
const frames = packed ? (local ? endFrame + 204 : 2040) : endFrame + 150;
const runLabel = four
  ? "4 × 108 runs"
  : dog
    ? "3 × 108 runs"
    : packed
      ? local
        ? "2 × 108 runs"
        : "108 runs per set"
      : "108 runs";
let portrait, scrambled, middle, restored;

function intro(t) {
  mark(83, 74, 85);
  text("Kujo", 194, 118, 55);
  text("Radix", 72, 418, 201);
  text("Sort", 72, 615, 201);
  box(86, 792, 602, 3);
  text("1,000,000 pixels", 82, 863, 49);
  text(runLabel, 82, 941, 49);
  ctx.save();
  ctx.translate(1390 - 45 * t, 540);
  ctx.rotate(-0.22 + 0.065 * t);
  const pitch = 104 + 6 * t;
  const d = 100;
  for (let i = 0; i < 100; i++) {
    let x = i % 10,
      y = Math.floor(i / 10);
    const k = tiles[i];
    const move = smooth((t * 1.65 - 0.31 - y * 0.041 - x * 0.027) / 0.41);
    let ox = (x - 4.5) * pitch - 50,
      oy = (y - 4.5) * pitch - 50;
    let sx = ((k % 10) - 4.5) * pitch - 50,
      sy = (Math.floor(k / 10) - 4.5) * pitch - 50;
    ctx.drawImage(
      portrait,
      x * d,
      y * d,
      d,
      d,
      ox + (sx - ox) * move,
      oy + (sy - oy) * move,
      d,
      d,
    );
  }
  ctx.restore();
}
function glint(x, y, r) {
  ctx.beginPath();
  ctx.moveTo(x - r, y);
  ctx.quadraticCurveTo(x, y, x, y - r * 1.5);
  ctx.quadraticCurveTo(x, y, x + r, y);
  ctx.quadraticCurveTo(x, y, x, y + r * 1.5);
  ctx.quadraticCurveTo(x, y, x - r, y);
  ctx.fillStyle = white;
  ctx.fill();
}
function reveal(from, to, p, vertical) {
  ctx.drawImage(from, 0, 0);
  if (p <= 0) return;
  if (p >= 1) {
    ctx.drawImage(to, 0, 0);
    return;
  }
  const cells = 42,
    d = side / cells;
  const pos = p * (cells + 6) - 3;
  // Staggered leading edge of a left-to-right or top-to-bottom wipe.
  for (let j = 0; j < cells; j++) {
    const a = Math.round(j * d),
      b = Math.round((j + 1) * d);
    const edge = pos + Math.sin(j * 62.41) * 0.79 + Math.sin(j * 3.1) * 0.36;
    const k = Math.floor(edge);
    const done = Math.round(clamp(k / cells) * side);
    if (done) {
      const args = vertical ? [a, 0, b - a, done] : [0, a, done, b - a];
      ctx.drawImage(to, ...args, ...args);
    }
    for (let z = k; z <= k + 2; z++) {
      if (z < 0 || z >= cells) continue;
      const v = Math.round(z * d),
        w = Math.round((z + 1) * d) - v;
      const s = Math.abs(edge - z - 0.54) * 0.42;
      const [x, y, width, height] = vertical
        ? [a, v, b - a, w]
        : [v, a, w, b - a];
      box(x, y, width, height, white);
      ctx.drawImage(
        z === k ? to : from,
        x,
        y,
        width,
        height,
        x + (s * width) / 2,
        y + (s * height) / 2,
        width * (1 - s),
        height * (1 - s),
      );
    }
  }
}
function race(f) {
  const fast = !packed && f >= switchFrame;
  const ms = fast
    ? switchMs + (results.kujo.mean - switchMs) * clamp((f - switchFrame) / 186)
    : (f - introFrames) / 144;
  mark(53, 40, 72);
  text("Kujo", 147, 79, 47);
  text("Radix Sort", 900, 77, 66, "center");
  text(runLabel, 1747, 79, 39, "right");
  if (four) {
    box(left, 148, W - 2 * left, 2);
    text("Same Linux guest   /   Timed separately", W / 2, 183, 30, "center");
  } else if (!local) {
    box(left, 159, 3 * side + 2 * gap, 2);
    box(left + 3 * (side + gap), 159, side, 2);
    text(
      "Reported by @bebuu_ai",
      left + (3 * side + 2 * gap) / 2,
      198,
      32,
      "center",
    );
    text(
      packed ? "Local × 2 sets" : "Local mean",
      left + 3 * (side + gap) + side / 2,
      198,
      32,
      "center",
    );
  }
  lanes.forEach(([name, time, label], i) => {
    const x = left + i * (side + gap),
      mid = x + side / 2;
    const p = clamp(ms / time);
    const finished = f >= endFrame || ms >= time;
    const highlight =
      packed && finished && i === (dog ? winner : local ? 0 : 3);
    text(name, mid, top - (label ? 90 : 51), local ? 47 : 54, "center");
    if (label) text(label, mid, top - 38, 29, "center");
    ctx.save();
    ctx.translate(x, top);
    if (p < 0.37) reveal(scrambled, middle, p / 0.37, false);
    else reveal(middle, restored, (p - 0.37) / 0.63, true);
    if (finished) {
      ctx.lineWidth = 5;
      ctx.strokeStyle = black;
      ctx.strokeRect(-6, -6, side + 12, side + 12);
      const phase =
        (f -
          (!packed && i === lanes.length - 1
            ? endFrame
            : introFrames + time * 144)) /
        60;
      for (let m = 0; m < 3; m++) {
        const a = clamp((phase - m * 0.24) / 0.68);
        glint(
          side * [0.28, 0.64, 0.8][m],
          side * [0.39, 0.46, 0.21][m],
          Math.sin(Math.PI * a) * side * 0.065,
        );
      }
    }
    ctx.restore();
    const y = top + side + 36;
    box(x, y, side, 3, "#cccccc");
    box(x, y, p * side, 7);
    if (highlight) box(x, y + 20, side, 86);
    text(
      (finished ? time : ms).toFixed(2) + " ms",
      mid,
      y + 64,
      local && !four ? 55 : 49,
      "center",
      highlight ? white : black,
    );
  });
  const note =
    dog && f >= endFrame
      ? lanes[winner][0] + " finished first   /   Single-worker means"
      : packed
        ? f >= endFrame
          ? local
            ? "Kujo  " +
              (mean("rust") / mean("kujo")).toFixed(2) +
              "× Rust speed   /   " +
              (mean("rust") / mean("serial")).toFixed(2) +
              "× with one worker"
            : "Kujo  /  Up to 6 workers  /  Intel i7-9750H"
          : "2,400× slow motion   /   Illustrated replay"
        : f >= endFrame
          ? local
            ? "Local means  /  Intel i7-9750H"
            : "Different setups  /  Quoted times for context"
          : fast
            ? "Kujo  /  " +
              ((3.1 * 1000) / (results.kujo.mean - switchMs)).toFixed(2) +
              "× slow motion"
            : "2,400× slow motion   /   Illustrated replay";
  box(0, 974, W, 106);
  text(note, 54, 1026, 33, "left", white);
  text(
    packed ? (local ? "Intel i7-9750H" : "Different hosts") : "1000 × 1000 px",
    1746,
    1026,
    33,
    "right",
    white,
  );
}
async function main() {
  const font = Buffer.from(
    await decompress(fs.readFileSync("DepartureMono-Regular.woff2")),
  );
  assert(
    GlobalFonts.register(font, "Departure Mono") &&
      GlobalFonts.has("Departure Mono"),
  );
  logo = await loadImage("kujo-logomark.svg");
  [portrait, scrambled, middle, restored] = await Promise.all([
    bitmap(source, 1000),
    mosaic(noise, 62),
    mosaic(columns, 83),
    bitmap(source, side),
  ]);
  console.error({ frames, switchFrame, endFrame, side });
  const preview = process.argv.includes("--preview");
  const picks = [
    0,
    96,
    155,
    156,
    430,
    1000,
    1578,
    switchFrame - 1,
    switchFrame,
    switchFrame + 1,
    endFrame - 90,
    endFrame,
    frames - 1,
  ];
  for (let f = 0; f < frames; f++) {
    if (preview && !picks.includes(f)) continue;
    box(0, 0, W, H, white);
    if (f < introFrames) intro(f / introFrames);
    else race(f);
    if (preview)
      fs.writeFileSync(
        "preview-" + String(f).padStart(4, "0") + ".png",
        screen.toBuffer("image/png"),
      );
    else if (!process.stdout.write(screen.data()))
      await once(process.stdout, "drain");
  }
}
main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
