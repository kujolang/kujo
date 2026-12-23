import { loadImage, createCanvas, GlobalFonts, Path2D } from "@napi-rs/canvas";
import { readFileSync, writeFileSync } from "node:fs";
import { once } from "node:events";
import woff from "wawoff2";
if (
    !GlobalFonts.register(
        Buffer.from(
            await woff.decompress(readFileSync("DepartureMono-Regular.woff2")),
        ),
        "Departure",
    )
)
    throw Error("font");
const mark = new Path2D(
    readFileSync("K.svg", "utf8")
        .split(' d="')[1]
        .split('"')[0]
        .trim()
        .replace(/^M0 0 H1527 V1536 H0 Z/, ""),
);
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
function type(str, x, y, s, col = ink, b = 0, align = "left") {
    c.font = s + "px Departure";
    c.textAlign = align;
    c.fillStyle = col;
    c.textBaseline = "middle";
    if (b) {
        c.strokeStyle = col;
        c.lineWidth = b;
        c.lineJoin = "round";
        c.strokeText(str, x, y);
    }
    c.fillText(str, x, y);
    return c.measureText(str).width;
}
function icon(x, y, w, col) {
    c.save();
    c.translate(x, y);
    c.scale(w / 1527, w / 1536);
    c.fillStyle = col;
    c.fill(mark, "evenodd");
    c.restore();
}
function badge(str, x, y, s = 35) {
    c.font = s + "px Departure";
    let width = c.measureText(str).width;
    rect(x, y - s * 0.75, width + 32, s * 1.5, ink);
    type(str, x + 16, y, s, paper, 1);
}

// Bucket the print by a seeded, irregular diagonal front. Reveal each dot
// once at its native resolution so the halftone stays stable in motion.
const print = createCanvas(1916, 821),
    ctx = print.getContext("2d");
ctx.drawImage(await loadImage("boards.webp"), 0, 0);
const pixels = ctx.getImageData(0, 0, 1916, 821);
const buckets = Array.from({ length: 90 }, () => []);
for (let i = 0; i < pixels.data.length; i += 4) {
    if (pixels.data[i]) continue;
    const x = (i / 4) % 1916,
        y = Math.floor(i / 4 / 1916);
    const grain = (Math.imul(i, 2654435761) >>> 0) / 4294967296;
    const edge = (1916 - x) / 1000 + 0.12 * Math.sin(y / 79) + 0.38 * grain;
    if (x < 1000 + grain * 170) continue;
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
    let scene = [3.5, 7.5, 13.5, 15.5, 17.5, 19.5, 21.5].filter(
        (v) => v <= t,
    ).length;
    let q = t - [0, 3.5, 7.5, 13.5, 15.5, 17.5, 19.5, 21.5][scene];
    icon(78, 52, 58, ink);
    type("KUJO", 151, 83, 36, ink, 1.5);
    type(
        [
            "THE QUESTION",
            "LANGUAGE",
            "MODULE LOADER",
            "COLD START",
            "COLD START",
            "CACHE TEST",
            "CACHE TEST",
            "SOURCE",
        ][scene],
        335,
        83,
        24,
        ink,
    );
    type("0" + (scene + 1) + " / 08", 1830, 83, 26, ink, 0, "right");
    line(96, 985, 1510, 985);
    line(96, 985, 96 + (t * 1414) / 25.5, 985, ink, 8);
    for (let k = 0; k < 52; k++) rect(96 + (k * 1414) / 51, 977, 2, 16, ink);
    type(
        "00:" +
            new Date(t * 1000).toISOString().slice(17, 19) +
            ":" +
            String(Math.round(t * 60) % 60).padStart(2, "0"),
        1830,
        985,
        25,
        ink,
        0,
        "right",
    );
    if (!scene) {
        let n = Math.floor(t * 18);
        let w = type("64 NESTED IMPORTS.".slice(0, n), 100, 406, 99, ink, 3);
        let z = type(
            "WHAT DOES ".slice(0, Math.max(0, n - 21)),
            100,
            552,
            99,
            ink,
            3,
        );
        if (n > 31) badge("STARTUP COST?".slice(0, n - 31), 100 + z, 552, 99);
        if (n < 21 || (n >= 21 && n < 32))
            rect(110 + (n < 21 ? w : z), n < 21 ? 353 : 499, 36, 100, ink);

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
    } else if (scene === 1 || scene === 7) {
        boards(q);
        c.save();
        c.translate(-130 * (1 - ease(q * 3)), 0);
        badge(scene === 1 ? "PROGRAMMING LANGUAGE" : "OPEN SOURCE", 98, 254);
        type("KUJO", 78, 502, 346, ink, 16);
        type(
            scene === 1
                ? "Local automation. AI workflows."
                : "Build local-first AI tools.",
            100,
            718,
            44,
        );
        if (scene === 1)
            type("RUST RUNTIME   /   BYTECODE VM", 100, 844, 31, ink);
        else badge("kujolang.ai", 100, 853, 54);
        c.restore();
    } else if (scene === 2) {
        let count = Math.min(64, Math.floor(Math.max(0, q - 0.6) * 20));
        type("entry_nested_import_startup.kujo", 95, 218, 54);
        line(96, 294, 1824, 294);
        line(770, 333, 770, 907);
        type(
            "MODULES    " + String(count).padStart(2, "0") + " / 64",
            105,
            377,
            32,
            ink,
        );
        grid(q, 108, 442, 59, count);
        type("SOURCE", 848, 377, 32, ink);
        let rows = [0, 1, 2, "...", 62, 63, "ready"];
        rows.forEach((i, j) => {
            let y = 472 + 64 * j;
            if (i === "ready") {
                if (q > 4) badge("export ready := 1", 848, y, 36);
                return;
            }
            if (i === "...") {
                if (count > 3) type("...", 848, y, 36, ink);
                return;
            }
            if (count <= i) return;
            const num = String(i).padStart(3, "0");
            type(
                "from src.core.mod_" + num + " import value_" + num,
                848,
                y,
                36,
                ink,
            );
        });
    } else {
        let i = scene - 3;
        badge(["BEFORE", "AFTER", "COLD LOADER", "WARM CACHE"][i], 96, 275);
        let w = type(
            ["350.61", "40.763", "35.467", "251.22"][i],
            79,
            520 + 90 * (1 - ease(q * 3)),
            235,
            ink,
            9,
        );
        type(i === 3 ? "µs" : "ms", 115 + w, 570, 98, ink, 3);
        type(
            i === 3
                ? "Median lookup of “ready”"
                : "Median startup · 64 imports",
            98,
            746,
            53,
        );
        type(
            [
                "21 MAY 2026   /   BASELINE",
                "22 MAY 2026   /   88.37% LESS TIME",
                "22 MAY 2026   /   SEPARATE CACHE TEST",
                "22 MAY 2026   /   PRELOADED MODULE",
            ][i],
            100,
            850,
            32,
            ink,
        );
        if (i < 2) {
            for (let j = 0; j <= i; j++) {
                let y = 435 + j * 165;
                type(j ? "AFTER" : "BEFORE", 1260, y, 30, ink);
                type(
                    j ? "40.763 ms" : "350.61 ms",
                    1820,
                    y,
                    31,
                    ink,
                    0,
                    "right",
                );
                outline(1260, y + 44, 560, 43);
                rect(
                    1260,
                    y + 44,
                    560 *
                        (j ? 40.763 / 350.61 : 1) *
                        (i > j ? 1 : ease(q * 1.6)),
                    43,
                    ink,
                );
            }
        } else {
            grid(q, 1322, 313, 57, i === 2 ? 64 * clamp(q * 0.86) : 70);
            if (i === 3) {
                rect(1296, 490, 505, 103, paper);
                badge("ready = 1", 1373, 540, 51);
                line(1320, 595, 1320 + 450 * ease(q), 595, ink, 3);
            }
        }
    }
    for (let cut of [3.5, 7.5, 13.5, 21.5]) {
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
    for (let i = 0; i < 8; i++) {
        draw([2.8, 5, 12, 14.6, 16.7, 18.9, 20.8, 24][i]);
        writeFileSync("/tmp/frame" + i + ".png", canvas.toBuffer("image/png"));
    }
} else
    for (let i = 0; i < 1530; i++) {
        draw(i / 60);
        if (!process.stdout.write(Buffer.from(canvas.data())))
            await once(process.stdout, "drain");
    }
