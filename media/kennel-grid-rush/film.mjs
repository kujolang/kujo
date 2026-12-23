import { createCanvas, GlobalFonts, Path2D } from "@napi-rs/canvas";
import { readFileSync, writeFileSync } from "node:fs";
import { once } from "node:events";
import woff from "wawoff2";
import { layout } from "./layout.mjs";
const s = JSON.parse(readFileSync("story.json", "utf8"));
const catalog = JSON.parse(readFileSync("index.json")).packages;
const { tiles, step, pitch, width, selected, wins } = layout(s);
if (
  !GlobalFonts.register(
    Buffer.from(
      await woff.decompress(readFileSync("DepartureMono-Regular.woff2")),
    ),
    "Departure",
  )
)
  throw Error("font unavailable");
const K = new Path2D(
  readFileSync("K.svg", "utf8")
    .split(' d="')[1]
    .split('"')[0]
    .trim()
    .replace(/^M0 0 H1527 V1536 H0 Z/, ""),
);
const canvas = createCanvas(1920, 1080),
  c = canvas.getContext("2d");
const B = "#000",
  W = "#fff",
  clamp = (x) => Math.max(0, Math.min(1, x)),
  ease = (x) => 1 - (1 - clamp(x)) ** 4,
  smooth = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x)),
  lerp = (a, b, x) => a + (b - a) * x;
function box(x, y, w, h, color = B) {
  c.fillStyle = color;
  c.fillRect(x, y, w, h);
}
function logo(ctx, x, y, size, color) {
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(size / 1527, size / 1536);
  ctx.fillStyle = color;
  ctx.fill(K, "evenodd");
  ctx.restore();
}
function text(
  str,
  x,
  y,
  size,
  max = 1700,
  color = B,
  anchor = "center",
  weight = 0,
) {
  c.font = size + "px Departure";
  const actual = Math.min(
    size,
    Math.floor((size * max) / Math.max(1, c.measureText(str).width)),
  );
  if (actual < 26 && str.length) throw Error("Shorten " + str);
  c.font = actual + "px Departure";
  c.textBaseline = "middle";
  c.textAlign = anchor;
  c.fillStyle = color;
  if (weight) {
    c.lineWidth = actual * weight;
    c.strokeStyle = color;
    c.lineJoin = "round";
    c.strokeText(str, x, y);
  }
  c.fillText(str, x, y);
}
function parcel(style, size) {
  const surface = createCanvas(size, size),
    d = surface.getContext("2d");
  d.scale(size / 200, size / 200);
  const front = style === 2 ? W : B,
    back = style === 2 ? B : W;
  d.lineWidth = 5;
  d.lineJoin = "round";
  d.strokeStyle = B;
  const face = (path, fill) => {
    const shape = new Path2D(path);
    d.fillStyle = fill;
    d.fill(shape);
    d.stroke(shape);
  };
  face("M12 48 L60 15 H188 L140 48 Z", W);
  face("M140 48 L188 15 V149 L140 182 Z", W);
  face("M12 48 H140 V182 H12 Z", front);
  face("M60 48 L108 15 H141 L93 48 V69 H60 Z", back);
  d.save();
  d.transform(1,-33/48,0,1,140,48);
  d.fillStyle = B;
  if (style===1) {
    for (let x=4;x<46;x+=8) d.fillRect(x,0,4,134);
  } else {
    for (const x of [7,12,20,24,28,36]) d.fillRect(x,91,x%3===0?5:2,32);
  }
  d.restore();
  logo(d, 38, 88, 76, back);
  return surface;
}
const sprites = [0, 1, 2, 3].map((i) => parcel(i, 240)),
  big = parcel(0, 1000);
function tile(x, y, size, kind = 0, angle = 0) {
  if (
    size < 0.5 ||
    x < -size ||
    y < -size ||
    x > 1920 + size ||
    y > 1080 + size
  )
    return;
  c.save();
  c.translate(x, y);
  c.rotate(angle);
  c.drawImage(
    size > 245 && kind === 0 ? big : sprites[kind],
    -size / 2,
    -size / 2,
    size,
    size,
  );
  c.restore();
}
// Stippled diagonal wave printed once, revealed by a moving clipping edge.
const dust = createCanvas(2200, 600),
  d = dust.getContext("2d");
for (let i = 0; i < 550; i++)
  for (let j = 0; j < 150; j++) {
    const a = Math.sin(i * 0.015) * 37 + 75,
      density = Math.exp(-(((j - a) / 29) ** 2));
    if ((i * 73 + j * 47 + i * j * 13) % 101 < density * 98)
      d.fillRect(i * 4, j * 4, 3, 3);
  }
function wipe(t, time) {
  const phase = (t - time) * 4 + 0.5;
  if (phase <= 0 || phase >= 1) return;
  for (let i = 0; i < 90; i++) {
    const p = phase * 2.6 - i * 0.004 - 0.13 * Math.sin(i * 0.21);
    box(1920 * clamp(p - 1), i * 12, 1920 * (clamp(p) - clamp(p - 1)), 13);
  }
}
function draw(t) {
  box(0, 0, 1920, 1080, W);
  if (t < 3.75) {
    const q = t % 1.875;
    const many = t >= 1.875;
    const n = many ? 9 : 1;
    for (let j = 0; j < n; j++) {
      const i = j - (n - 1) / 2,
        p = ease((q - Math.abs(i) * 0.055) * 2.6);
      const beat = Math.exp(-9 * (q % 0.46875));
      tile(
        960 + i * 175 * p,
        440 +
          (1 - p) * 130 -
          (many ? 35 * Math.exp(-10 * (q - 0.85 - i * 0.095) ** 2) : 0),
        many ? lerp(488, 170, p) : 470 + 60 * ease(q * 3) + beat * 23,
        0,
        i * 0.01 * (1 - p),
      );
    }
    text(
      s.hook[Number(many)],
      960,
      853 + 60 * (1 - ease(q * 3)),
      88,
      1660,
      B,
      "center",
      0.026,
    );
  } else if (t < 7.5) {
    const q = t - 3.75;
    c.drawImage(dust, -130 + q * 33, 622);
    box(0, 0, 1920, 710, W);
    text(s.product, 960, 180, 66, 1620);
    text(
      String(Math.round(s.total * ease(q / 1.4))),
      960,
      430,
      360,
      1560,
      B,
      "center",
      0.04,
    );
    text(s.unit, 960, 660, 58);
    box(0, 930, 1920, 150);
    text(s.scope, 960, 1004, 43, 1750, W);
  } else if (t < 11.25) {
    const q = t - 7.5;
    const zoom = 1 + 6 * (1 - ease(q / 1.6));
    const scan = clamp((q - 0.48) / 2.75) * 1.35;
    for (const p of tiles) {
      const diff = scan - (p.x / 1920) * 0.75 - (p.y / 1080) * 0.25;
      const pulse = Math.exp(-((diff * 18) ** 2));
      tile(
        960 + (p.x - 960) * zoom,
        540 + (p.y - 540) * zoom - pulse * 18,
        step * zoom * (0.94 + 0.2 * pulse),
        diff < 0 ? 2 : p.group,
      );
    }
  } else if (t < 15) {
    const q = t - 11.25;
    const move = smooth((q - 0.06) / 1.05);
    const zoom = 1 + 16 * clamp((q - 3.22) / 0.53) ** 3;
    c.save();
    c.translate(960, 540);
    c.scale(zoom, zoom);
    c.translate(
      -lerp(960, selected.tx, clamp((zoom - 1) / 6)),
      -lerp(540, selected.ty, clamp((zoom - 1) / 6)),
    );
    for (const p of tiles) {
      const m = smooth((q - p.lag * 0.34) / 0.82),
        jump = Math.sin(m * Math.PI);
      tile(
        lerp(p.x, p.tx, m) + jump * p.spin * 370,
        lerp(p.y, p.ty, m) - jump * (130 + p.lag * 160),
        lerp(step * 0.94, pitch * 0.97, m),
        p.group,
        p.spin * jump * 2,
      );
    }
    if (move > 0.92) {
      s.groups.forEach((g, j) => {
        const a = ease((q - 0.94 - j * 0.12) * 2.9),
          x = 100 + width * (j + 0.5);
        text(
          String(Math.round(g.count * a)),
          x,
          157 + 55 * (1 - a),
          170,
          width - 42,
          B,
          "center",
          0.038,
        );
        text(g.label, x, 285, 48, width - 38);
      });
      box(0, 918, 1920, 162);
      text(wins + " of " + s.total + " " + s.summary, 960, 997, 62, 1690, W);
    }
    c.restore();
  } else if (t < 18.75) {
    const q = t - 15,
      f = s.focus;
    text(f.title, 110, 165, 98, 1700, B, "left", 0.03);
    text(f.context, 110, 295, 43, 1700, B, "left");
    const max = Math.max(...f.rows.map((r) => +r[1]));
    f.rows.forEach(([name, val], j) => {
      const y = 436 + Math.floor(423 / f.rows.length) * j,
        a = ease((q - j * 0.18) * 1.38);
      text(name, 110, y, 52, 399, B, "left");
      const w = (950 * a * Number(val)) / max;
      box(550, y - 32, w, 64);
      if (j > 0)
        for (let x = 556; x < 540 + w; x += 12) box(x, y - 31, 3, 62, W);
      text(val, 1800, y, 54, 275, B, "right", 0.02);
    });
    text(f.axis, 110, 940, 36, 1550, B, "left");
  } else if (t < 23.4375) {
    const q = t - 18.75;
    box(0,0,1920,140);
    text(s.detail,960,74,60,1750,W);
    for (let col=0; col<3; col++) {
      const x=70+610*col;
      if (col) box(x-32,178,2,838);
      for (let row=0;row<15;row++) {
        const item=catalog[col*15+row];
        const a=ease((q-row*.023-col*.06)*4);
        if (!a) continue;
        const y=203+56.5*row;
        c.save();
        c.globalAlpha=a;
        c.translate(0,(1-a)*42);
        const on = (q<2.1 && item.name==="agents-sdk") || (q>=2.1 && item.name==="ssg");
        if(on) box(x-10,y-26,564,53);
        text(item.name,x,y,35,420,on?W:B,"left");
        text(item.latest,x+540,y,32,116,on?W:B,"right");
        c.restore();
      }
    }
  } else if (t < 26.25) {
    const q = t - 23.4375;
    box(0, 0, 1920, 1080);
    logo(c, 889, 175, 142, W);
    text(s.invitation, 960, 496, 78, 1640, W);
    const command = "$ " + s.command;
    text(
      command.slice(0, Math.floor(command.length * clamp(q / 1.26))),
      960,
      680,
      54,
      1730,
      W,
    );
  } else {
    const q = t - 26.25;
    c.drawImage(dust, -100 + q * 22, 185);
    const a = ease(q * 2.3);
    const size = 390 + 125 * (1 - a);
    box(960 - size / 2, 455 - size / 2, size, size);
    logo(c, 960 - size * 0.43, 455 - size * 0.43, size * 0.86, W);
    text(s.product, 960, 800, 113, 1670, B, "center", 0.035);
    text(s.url, 960, 950, 45);
  }
  for (const time of [3.75, 7.5, 15, 18.75, 23.4375, 26.25]) wipe(t, time);
}
if (process.argv.includes("--preview")) {
  for (const [i, t] of [
    1, 3, 6, 7.88, 9.4, 11.85, 13.6, 17.3, 21, 25.6, 28,
  ].entries()) {
    draw(t);
    writeFileSync("grid-" + i + ".png", canvas.toBuffer("image/png"));
  }
} else
  for (let frame = 0; frame < 900; frame++) {
    draw(frame / 30);
    if (!process.stdout.write(Buffer.from(canvas.data())))
      await once(process.stdout, "drain");
  }
