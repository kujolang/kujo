// Draw in 1280 × 720 design units, with a full-resolution backing store.
const screenCanvas = document.querySelector("canvas"),
    c = screenCanvas.getContext("2d", { alpha: false, willReadFrequently: true });
const layer = (w, h) => {
    const canvas = document.createElement("canvas");
    canvas.width = w;
    canvas.height = h;
    return canvas.getContext("2d", { willReadFrequently: true });
};
const title = layer(1920, 330),
    blur = layer(320, 180),
    haze = layer(320, 180),
    grain = layer(640, 360);
const R = "#ef062c",
    K = "#050103",
    W = 1280,
    H = 720;
const sat = (x) => Math.max(0, Math.min(1, x)),
    out = (x) => 1 - (1 - sat(x)) ** 4,
    ramp = (x) => sat(x) ** 2 * (3 - 2 * sat(x));
let seed = 228;
const random = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const noise = grain.createImageData(640, 360);
for (let i = 0; i < noise.data.length; i += 4) {
    noise.data.fill(random() * 255, i, i + 3);
    noise.data[i + 3] = 255;
}
grain.putImageData(noise, 0, 0);
function fill(color, x = 0, y = 0, w = W, h = H) {
    c.fillStyle = color;
    c.fillRect(x, y, w, h);
}
function label(str, x, y, size = 15, align = "left", color = R, spacing = 3) {
    c.save();
    c.fillStyle = color;
    c.font = size + "px Mono";
    c.letterSpacing = spacing + "px";
    c.textAlign = align;
    c.fillText(str, x, y);
    c.restore();
}
function display(str, x, base, w, h, color = R, ctx = c) {
    ctx.save();
    ctx.font = "200px Bodoni";
    ctx.letterSpacing = "-2px";
    ctx.textAlign = "left";
    const box = ctx.measureText(str);
    ctx.translate(x, base);
    ctx.scale(
        w / (box.actualBoundingBoxLeft + box.actualBoundingBoxRight),
        h / box.actualBoundingBoxAscent,
    );
    ctx.fillStyle = color;
    ctx.fillText(str, box.actualBoundingBoxLeft, 0);
    ctx.restore();
}
function appear(str, x, base, w, h, age) {
    if (age < 0) return;
    const k = out(age / 0.23);
    c.save();
    c.globalAlpha = k;
    c.translate(x + (1 - k) * 88, base);
    c.transform(1, 0, 0, 0.3 + 0.7 * k, 0, 0);
    display(str, 0, 0, w, h);
    c.restore();
}
function mirror(t, age, last) {
    let k = out(age / 0.32),
        z = k * (0.965 + 0.035 * sat(age / 3.8)),
        w = 1170 * z,
        h = 165 * z;
    const y = 463;
    title.setTransform(1.5, 0, 0, 1.5, 0, 0);
    title.clearRect(0, 0, 1280, 220);
    display("DEXTER’S LABORATORY", 640 - w / 2, 205, w, h, R, title);
    c.drawImage(title.canvas, 0, y - 205, 1280, 220);
    for (let i = 0; i < 210; i++) {
        const a = i / 210,
            dist = 1 + 12 * a + 21 * Math.exp(-age * 2);
        const dx =
            (Math.sin(i * 0.072 - 6 * t) +
                0.65 * Math.sin(i * 0.138 - 5 * t) +
                0.35 * Math.sin(i * 0.47 + 9 * t)) *
                dist +
            Math.sin(1.3 * i + t * 10) * 1.7;
        c.globalAlpha = (1 - a ** 2) * (0.76 + 0.13 * Math.sin(i * 0.59 + t * 5) ** 2);
        const yy = 307 - 1.26 * i + Math.sin(i * 0.29 + t * 4) * 1.7;
        c.drawImage(title.canvas, 0, yy, 1920, 2.8, dx, y + 3 + i, 1280, 1.6);
    }
    c.globalAlpha = 1;
    const glow = c.createLinearGradient(0, y, 0, y + 200);
    glow.addColorStop(0, "#b0001f1b");
    glow.addColorStop(1, "#63000400");
    fill(glow, 0, y, 1280, 200);
    fill("#ff1a373a", 50, y, 1180, 2);
    const txt = last ? "A 3D FORENSIC LAB BUILT IN BLOOD" : "ONE TRAIL. ONE PRINT. A CASE TO SOLVE.";
    label(txt.slice(0, Math.floor(42 * Math.max(0, age - 0.42))), 640, last ? 151 : 186, 16, "center");
    if (last && age > 1) {
        const command = "> enter laboratory";
        label(
            command.slice(0, Math.floor((age - 1) * 12)) +
                (age < 2.7 || Math.floor(t * 3) % 2 ? "▉" : ""),
            640,
            208,
            23,
            "center",
            "#ff7178",
            2,
        );
    }
}
function drop(t) {
    const y = 200 + 16 * t + 244 * Math.pow(t / 2, 11),
        s = 1 + t * 0.025;
    fill("#6c0011", 230, 463, 820, 1);
    c.save();
    c.translate(640, y);
    c.scale(s, s);
    c.strokeStyle = R;
    c.lineWidth = 1.4;
    if (t < 1.78) {
        c.beginPath();
        c.moveTo(0, -y);
        c.lineTo(0, -84);
        c.stroke();
    }
    const path = new Path2D("M0 -86 C-9 -55 -53 -16 -51 18 C-50 87 51 87 51 18 C53 -16 10 -54 0 -86");
    const g = c.createRadialGradient(5, 35, 2, 0, 2, 68);
    g.addColorStop(0, "#ff0a2f");
    g.addColorStop(0.65, "#d20020");
    g.addColorStop(1, "#500017");
    c.fillStyle = g;
    c.fill(path);
    c.stroke(path);
    c.fillStyle = "#ffb5b5";
    c.beginPath();
    c.ellipse(-26, 6, 5, 19, 0.4, 0, 7);
    c.fill();
    c.restore();
    for (let i = 0; i < 75; i++) {
        const d = (463 - y) * 0.69 + i;
        c.globalAlpha = 0.32 * (1 - i / 75);
        fill(
            R,
            640 - 34 * Math.sin(i * 0.042) + 6 * Math.cos(t * 6 + i * 0.5),
            463 + d,
            68 * Math.sin(i * 0.042),
            1,
        );
    }
    c.globalAlpha = 1;
}
const images = new Map();
async function image(name) {
    if (!images.has(name)) {
        const im = new Image();
        im.src = "assets/" + name + ".jpg";
        images.set(
            name,
            im.decode().then(() => im),
        );
        if (images.size > 20) images.delete(images.keys().next().value);
    }
    return images.get(name);
}
// Perspective projection in thin vertical strips keeps the display content legible.
async function panel(name, x, y, w, h, tilt = 0, crop = [0, 0, 1, 1], highlight = false) {
    const im = await image(name),
        [u, v, sw, sh] = crop;
    c.save();
    c.translate(x, y);
    const edge = (i) => tilt * (i / w - 0.5);
    fill("#0c0509", 0, 0, w, h);
    for (let i = 0; i < w; i += 3) {
        let f = edge(i);
        c.drawImage(
            im,
            (u + (sw * i) / w) * im.width,
            v * im.height,
            ((sw * 3.4) / w) * im.width,
            sh * im.height,
            i,
            (-h * f) / 2,
            3.4,
            h * (1 + f),
        );
    }
    c.globalCompositeOperation = "multiply";
    fill(highlight ? "#ffb2aa" : "#ff9995", 0, -0.14 * h, w, h * 1.28);
    c.globalCompositeOperation = "source-over";
    c.strokeStyle = "#bf0923";
    c.lineWidth = 1.4;
    c.beginPath();
    for (let i of [0, w]) c.lineTo(i, (-h * edge(i)) / 2);
    for (let i of [w, 0]) c.lineTo(i, h + (h * edge(i)) / 2);
    c.closePath();
    c.stroke();
    c.restore();
}
function shadow(at) {
    const g = c.createLinearGradient(at - 230, 0, at + 270, 0);
    g.addColorStop(0, "#030001");
    g.addColorStop(0.45, "#030001ee");
    g.addColorStop(1, "#03000100");
    fill(g);
}
const clip = (name, x, count) => name + Math.min(count - 1, Math.floor(Math.max(0, x) * 30));
async function scene(t) {
    if (t < 2) {
        drop(t);
        return;
    }
    if (t < 6) {
        mirror(t, t - 2, false);
        return;
    }
    if (t < 8) {
        const k = out((t - 7.74) / 0.25);
        c.translate(-450 * k, 0);
        c.transform(1, -k * 0.16, 0, 1, 0, 0);
        ["FIND IT.", "TRACE IT.", "PROVE IT."].forEach((s, i) =>
            appear(s, 84, 239 + i * 190, [522, 710, 739][i], 164, t - 6 - i * 0.5),
        );
        return;
    }
    if (t < 12) {
        const a = t - 8,
            shift = out(a / 0.42);
        let name = a < 1.5 ? clip("lab", a, 53) : a < 2.5 ? clip("board", a - 1.5, 44) : "file";
        const z = 1 + 0.07 * (a % 1.5);
        await panel(
            name,
            640 - 505 * z + 900 * (1 - shift),
            350 - 266 * z,
            1010 * z,
            536 * z,
            0.33 * (1 - shift) + 0.12 * Math.cos(a * 2),
            name === "file" ? [0.22, 0.16, 0.56, 0.68] : undefined,
            true,
        );
        label("CASE  06-04316     /     NIGHT SHIFT", 70, 46, 13);
        return;
    }
    if (t < 12.5) {
        fill("#db0020");
        display("CLUE.", 112, 548, 1056, 372, K);
        if (t < 12.033) fill("#fff");
        return;
    }
    if (t < 18) {
        const a = t - 12.5,
            n = Math.min(4, Math.floor(Math.max(0, t - 13))),
            u = n === 0 ? a : a - n - 0.5;
        const [heading, sub, name, crop] = [
            ["FIND.", "FOLLOW THE TRAIL", clip("board", u, 44), [0.28, 0, 0.69, 1]],
            ["PAIR.", "COMPARE EXHIBITS", "pair", [0, 0.15, 0.8, 0.7]],
            ["ZOOM.", "INSPECT THE SLIDE", clip("scope", u, 37), [0.25, 0, 0.7, 1]],
            ["TRACE.", "MEASURE THE AXIS", u < 0.3 ? "clean" : "marks", [0.16, 0.08, 0.51, 0.84]],
            ["FILE.", "EXAMINER REPORT", "paper", [0.295, 0.04, 0.405, 0.92]],
        ][n];
        const z = 1 + 0.08 * u,
            b = out(u / 0.22);
        let w = [1000, 920, 950, 720, 512][n] * z;
        await panel(
            name,
            855 - w * 0.5 + (1 - b) * 465,
            360 - 306 * z,
            w,
            612 * z,
            0.17 - 0.24 * u,
            crop,
        );
        shadow(428);
        appear(heading, 52, 411, [351, 357, 416, 445, 299][n], 115, u - 0.07);
        if (u > 0.19) label(sub, 56, 457, 14);
        return;
    }
    if (t < 19.5) {
        const a = t - 18;
        c.strokeStyle = R;
        c.lineWidth = 3;
        c.beginPath();
        c.arc(640, 360, 309, -Math.PI / 2, -Math.PI / 2 + (2 * Math.PI * a) / 1.5);
        c.stroke();
        const scale = 1 + 0.19 * (1 - out((a % 0.5) * 5));
        display(
            String(3 - Math.floor(a * 2)),
            640 - 87 * scale,
            360 + 178 * scale,
            174 * scale,
            357 * scale,
        );
        return;
    }
    if (t < 21.5) {
        const a = t - 19.5;
        await panel(
            "marks",
            773 + 450 * (1 - out(a / 0.3)),
            48,
            435,
            624,
            -0.12,
            [0.725, 0, 0.275, 1],
            true,
        );
        label("●  SLIDE 01   /   OBLIQUE", 60, 62, 16);
        ["WIDTH.", "LENGTH.", "ANGLE."].forEach((s, i) =>
            appear(s, 62, 284 + i * 166, [508, 554, 489][i], 134, a - 0.22 - i * 0.46),
        );
        return;
    }
    if (t < 23.5) {
        const a = t - 21.5;
        for (let i = 0; i < 3; i++) {
            const x = 60,
                y = 139 + i * 218;
            appear(["DROPS", "STAIN", "TRAIL"][i], x, y + 56, 348, 112, a - i * 0.12);
            const v = sat((a - 0.08 * i) * 2);
            c.save();
            c.beginPath();
            c.rect(540, y - 98, 678 * v, 196);
            c.clip();
            await panel(
                i === 1 ? "clean" : "pair",
                530 - 45 * a,
                y - 91,
                824,
                182,
                0,
                [
                    [0.09, 0.3, 0.29, 0.13],
                    [0.29, 0.401, 0.23, 0.16],
                    [0.12, 0.47, 0.23, 0.117],
                ][i],
            );
            c.restore();
        }
        fill("#ff9399", 550 + 310 * a, 18, 1.5, 680);
        return;
    }
    if (t < 26) {
        const a = t - 23.5,
            z = 1 + 0.16 * ramp((a - 0.6) / 1.6);
        await panel(
            clip("sim", a * 2.27, 172),
            738 - 581 * z,
            360 - 277 * z,
            1162 * z,
            554 * z,
            0.13 - 0.125 * a,
            [0.31, 0, 0.68, 1],
            true,
        );
        shadow(370);
        appear(a < 1.15 ? "REWIND." : "REPLAY.", 45, 397, 482, 125, a < 1.15 ? a : a - 1.15);
        label("SIX SIMULATED DROPS", 50, 451, 15);
        return;
    }
    if (t < 27) {
        await panel(clip("day", t - 26, 74), 353, 70, 960, 580, -0.12, [0.1, 0, 0.84, 1], true);
        shadow(345);
        appear("ENTER.", 50, 414, 420, 120, t - 26);
        return;
    }
    if (t < 29) {
        const n = Math.floor((t - 27) * 2),
            a = (t - 27) % 0.5,
            ink = n % 2 ? K : R;
        if (n % 2) fill("#e00324");
        const w = [679, 829, 1012, 995][n];
        display("NO", 69, 244, 162, 95, ink);
        display(["LOGIN", "INSTALL", "PLUGINS", "PAYWALL"][n], 63, 580, w, 302, ink);
        c.save();
        c.translate(45, 452);
        c.rotate(-0.05);
        fill(n % 2 ? K : "#ff5265", 0, -9, (w + 72) * out((a - 0.13) * 6), 19);
        c.restore();
        return;
    }
    if (t < 29.5) {
        c.beginPath();
        c.arc(640, 360, 4 + 68 * ((t - 29) * 2) ** 5, 0, 7);
        c.fillStyle = R;
        c.fill();
        return;
    }
    if (t < 31) {
        fill("#dd0325");
        let s = 1.13 - 0.13 * out((t - 29.5) / 0.5);
        display("WRITTEN IN", 352, 218, 576, 107, K);
        display("BLOOD.", 640 - 570 * s, 581, 1140 * s, 338, K);
        fill("rgba(0,0,0," + ramp((t - 30.62) / 0.38) + ")");
        return;
    }
    mirror(t, t - 31, true);
}
const edge = c.createRadialGradient(640, 360, 165, 640, 360, 795);
edge.addColorStop(0, "#0000");
edge.addColorStop(0.7, "#00000020");
edge.addColorStop(1, "#00000072");
async function draw(t) {
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.globalAlpha = 1;
    c.globalCompositeOperation = "source-over";
    c.scale(1.5, 1.5);
    c.save();
    fill("#030203");
    await scene(t);
    c.restore();
    haze.drawImage(screenCanvas, 0, 0, 320, 180);
    c.save();
    c.globalCompositeOperation = "screen";
    c.globalAlpha = 0.51;
    blur.filter = "blur(2px)";
    blur.clearRect(0, 0, 320, 180);
    blur.drawImage(haze.canvas, 0, 0);
    c.drawImage(blur.canvas, 0, 0, W, H);
    c.globalAlpha = 0.31;
    blur.filter = "blur(8px)";
    blur.clearRect(0, 0, 320, 180);
    blur.drawImage(haze.canvas, 0, 0);
    c.drawImage(blur.canvas, 0, 0, W, H);
    c.restore();
    fill(edge);
    c.save();
    c.globalAlpha = 0.017;
    c.globalCompositeOperation = "overlay";
    c.drawImage(grain.canvas, -((t * 840) % 73), -((t * 600) % 50), 1360, 780);
    c.restore();
    fill("rgba(0,0,0," + ramp((t - 34.5) / 0.9) + ")");
}
const fonts = Promise.all([document.fonts.load("200px Bodoni"), document.fonts.load("16px Mono")]);
window.ready = fonts.then(() => draw(0));
window.paint = draw;
const clock = { time: 0 };
let painting = false;
async function refresh() {
    if (painting) return;
    painting = true;
    try {
        let t;
        do {
            t = clock.time;
            await draw(t);
        } while (t !== clock.time);
    } finally {
        painting = false;
    }
}
window.__timelines = {
    undertow: gsap
        .timeline({ paused: true })
        .to(clock, { time: 35.4, duration: 35.4, ease: "none", onUpdate: refresh }),
};
