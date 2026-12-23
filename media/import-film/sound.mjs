import { writeFileSync } from "node:fs";
const rate = 48000,
  out = new Float32Array(rate * 51),
  sin = (x) => Math.sin(2 * Math.PI * x);
let seed = 921,
  noise = () =>
    (seed = (Math.imul(1664525, seed) + 1013904223) >>> 0) / 2147483648 - 1;
function add(start, len, pan, f) {
  for (let i = 0; i < len * rate; i++) {
    let k = 2 * (Math.round(start * rate) + i);
    if (k >= out.length) break;
    let v = f(i / rate) * Math.min(1, (len * rate - i) / 400);
    out[k] += v * Math.sqrt(1 - pan);
    out[k + 1] += v * Math.sqrt(1 + pan);
  }
}
function bell(s, f, amp, p) {
  for (let j = 0; j < 4; j++)
    add(
      s + j * 0.1875,
      0.95,
      p * (-1) ** j,
      (t) =>
        amp *
        0.32 ** j *
        Math.min(1, t * 290) *
        Math.exp(-6 * t) *
        (sin(t * f) + 0.38 * sin(t * f * 2.004) + 0.15 * sin(t * f * 4.01)),
    );
}
for (let i = 0; i < 13; i++) {
  let s = i * 2 - 0.5,
    root = [55, 55, 43.654, 49, 55, 55, 43.654, 49, 55, 43.654, 49, 55, 55][i];
  if (i === 0) s = 0;
  for (let j = 0; j < 4; j++) {
    let f = root * [2, 3, 4, 6][j];
    for (let p of [-1, 1])
      add(
        s,
        2.8,
        p * 0.8,
        (t) =>
          0.036 *
          sin(t * (f + p * 0.51)) *
          Math.min(1, t * 3) *
          Math.min(1, 2.8 - t),
      );
  }
  if (!i) continue;
  for (let j = 0; j < 16; j++) {
    let a = s + j * 0.125;
    if (a > 24.1) break;
    if ([0, 3, 6, 8, 11, 14].includes(j)) {
      add(
        a,
        0.32,
        0,
        (t) =>
          0.265 *
          Math.min(1, t * 180) *
          Math.exp(-8 * t) *
          (sin(root * t) + 0.32 * sin(root * 2 * t)),
      );
      bell(
        a,
        root * [8, 12, 16, 18, 24, 16, 12, 18][(j + i) % 8],
        0.063,
        j % 2 ? 0.4 : -0.4,
      );
    }
    if (j % 4 === 0 && a >= 3.5)
      add(
        a,
        0.34,
        0,
        (t) =>
          0.53 *
          sin(49 * t + 2.9 * (1 - Math.exp(-58 * t))) *
          Math.exp(-13 * t),
      );
    if (j % 8 === 4 && a >= 3.5)
      add(
        a,
        0.26,
        0,
        (t) => (0.22 * noise() + 0.16 * sin(183 * t)) * Math.exp(-21 * t),
      );
    if (a >= 3.5)
      add(
        a,
        0.085,
        0.35 * sin(j / 5),
        (t) => (j % 4 === 2 ? 0.09 : 0.036) * noise() * Math.exp(-70 * t),
      );
  }
}
for (let cut of [3.5, 7.5, 13.5, 15.5, 17.5, 19.5, 21.5]) {
  let low = 0;
  add(cut - 0.32, 0.62, 0, (t) => {
    low += 0.22 * (noise() - low);
    return 0.51 * low * Math.exp(-14 * Math.abs(t - 0.32));
  });
  bell(cut, cut === 21.5 ? 880 : 440, 0.13, 0);
  add(
    cut,
    0.74,
    0,
    (t) => 0.25 * sin(44 * t + 5 * (1 - Math.exp(-28 * t))) * Math.exp(-6 * t),
  );
}
for (let i = 0; i < 44; i++)
  add(
    i / 18,
    0.05,
    noise() * 0.48,
    (t) =>
      0.17 * (noise() + sin((850 + (i % 4) * 86) * t)) * Math.exp(-138 * t),
  );
for (let i = 0; i < 64; i++)
  bell(
    8.15 + i * 0.05,
    440 * 2 ** (Math.floor(i / 8) / 12),
    0.034,
    i / 64 - 0.5,
  );
bell(11.5, 880, 0.12, 0);
bell(21.75, 1320, 0.09, 0.25);
bell(22, 1760, 0.07, -0.25);
for (let i = 0; i < out.length; i++)
  out[i] =
    0.88 *
    Math.tanh(out[i] * 1.62) *
    Math.min(1, (out.length - i) / 115200, i / 600);
writeFileSync("master.f32", out);
