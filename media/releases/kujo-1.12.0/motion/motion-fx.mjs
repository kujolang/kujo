// The conveyor motor, scanner passes, relays and impacts follow picture edits.
import fs from 'node:fs';
const rate = 48000,
    seconds = 88,
    N = seconds * rate,
    b = Buffer.alloc(N * 4);
let seed = 421,
    air = 0;
const cuts = JSON.parse(fs.readFileSync('edit.json'))
    .map((a) => a[0])
    .concat(84.56);
const hits = [
    0.1, 1.22, 2.55, 4, 7.2, 10.4, 12, 13.5, 15.2, 18.4, 19.26, 20.1, 20.96,
    21.6, 24.8, 26.46, 28.54, 29.6, 31.1, 31.9, 32.6, 33.6, 35.33, 37.6, 39.6,
    42.4, 44.45, 46.4, 48.52, 52.8, 56.8, 58.1, 59.2, 60.8, 64, 65.45,
]
    .map(
        (t) =>
            t +
            3.2 *
                [10.4, 24.8, 46.4, 56.8, 60.8, 64].filter((v) => v <= t).length,
    )
    .concat([10.4, 28, 52.8, 66.4, 73.6, 80]);
let phase = 0;
for (let j = 0; j < N; j++) {
    const t = j / rate;
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    const noise = seed / 2147483648 - 1;
    air += 0.12 * (noise - air);
    let pan = 0.5,
        y = 0,
        w = 0;
    if (t < 84.5) {
        phase +=
            ((66 + 11 * Math.sin(1.4 * t) + 20 * Math.cos(t * 2.4)) * 6.283) /
            rate;
        y =
            0.017 * Math.sin(phase) +
            0.012 * Math.sin(phase * 1.997) +
            air * 0.056;
        y += noise * 0.06 * Math.exp(-110 * (t % 0.12));
    }
    for (let k = 0; k < cuts.length; k++) {
        let d = t - cuts[k];
        if (d < -0.72 || d > 0.4) continue;
        let power = Math.exp(-10 * (d + 0.09) ** 2);
        w +=
            power *
            (0.38 * air +
                0.018 * noise +
                0.038 * Math.sin(d * 610 - 320 * d * d));
        pan = 0.5 + (k % 2 ? 1 : -1) * 0.47 * Math.tanh(5 * d);
    }
    for (let h of hits) {
        let d = t - h;
        if (d < 0 || d > 0.94) continue;
        y +=
            0.36 *
                Math.sin(2 * Math.PI * (44 * d + 4 * (1 - Math.exp(-18 * d)))) *
                Math.exp(-7 * d) +
            0.34 * noise * Math.exp(-110 * d) +
            0.09 * Math.sin(11300 * d) * Math.exp(-42 * d);
    }
    b.writeInt16LE(31000 * Math.tanh(y + w * pan), 4 * j);
    b.writeInt16LE(31000 * Math.tanh(y + w * (1 - pan)), 4 * j + 2);
}
fs.writeFileSync('motion.pcm', b);
