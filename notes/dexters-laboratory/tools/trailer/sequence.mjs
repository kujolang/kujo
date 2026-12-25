// Film-only composition. Playback is driven by the frame clock, not wall time.
window.prepare = async (data) => {
    const { lab, room, stage, photoImages, raster } = window.take;
    const make = (w = 1920, h = 1080) =>
        Object.assign(document.createElement("canvas"), { width: w, height: h });
    const canvas = make(),
        c = canvas.getContext("2d", { alpha: false });
    const shots = {};
    for (const [n, s] of Object.entries(data)) {
        const img = new Image();
        img.src = "data:image/jpeg;base64," + s;
        await img.decode();
        shots[n] = img;
    }
    await document.fonts.load("600 180px Oswald");
    await document.fonts.load('65px "Departure Mono"');
    const W = 1920,
        H = 1080,
        red = "#ff353b",
        paper = "#f7f1e6",
        black = "#070708";
    const clock = { seconds: 0 },
        tl = gsap.timeline({ paused: true }).to(clock, { seconds: 48, duration: 48, ease: "none" });
    window.__timelines = { "night-shift": tl };
    const mix = (a, b, k) => a + (b - a) * k,
        clamp = (x) => Math.max(0, Math.min(1, x)),
        ease = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x));
    const m = (a, b, k) => a.map((v, i) => mix(v, b[i], k));
    const trial = lab.trial;
    trial.command(0, 1719);
    trial.command(6);
    const spill = lab.spill(W / H, 914),
        liquid = make(spill.width, spill.height),
        drip = make(760, 256);
    const fluid = liquid.getContext("2d"),
        letters = drip.getContext("2d");
    const rgba = new ImageData(spill.data, spill.width, spill.height),
        ink = new ImageData(lab.title.pixels, 760, 256);
    const grain = make(640, 360),
        g = grain.getContext("2d"),
        noise = g.createImageData(640, 360);
    let seed = 1729;
    for (let i = 0; i < noise.data.length; i += 4) {
        seed = (seed * 16807) % 2147483647;
        noise.data[i] = noise.data[i + 1] = noise.data[i + 2] = seed % 256;
        noise.data[i + 3] = 255;
    }
    g.putImageData(noise, 0, 0);
    let titleStart,
        day = false;
    function fill(color, x = 0, y = 0, w = W, h = H) {
        c.fillStyle = color;
        c.fillRect(x, y, w, h);
    }
    function text(s, x, y, size, color = paper, space = 0, align = "left", font = "mono") {
        c.font = font === "mono" ? size + 'px "Departure Mono"' : "600 " + size + "px Oswald";
        c.letterSpacing = space + "px";
        c.textAlign = align;
        c.fillStyle = color;
        c.fillText(s, x, y);
    }
    function shot(eye, at, fov, t) {
        window.shot = { eye, at, fov };
        room.render(4000 + t * 1000, 20, false);
        c.drawImage(stage, 0, 0, W, H);
    }
    function shade(left = true) {
        const a = c.createLinearGradient(left ? 0 : W, 0, left ? 1180 : 740, 0);
        a.addColorStop(0, "#030408fa");
        a.addColorStop(0.43, "#030408db");
        a.addColorStop(1, "#03040800");
        fill(a);
    }
    function label(no, what, title, t) {
        shade();
        c.save();
        c.globalAlpha = ease(t / 0.32);
        const x = 120 + 32 * (1 - ease(t / 0.48));
        fill(red, x, 656, 56, 4);
        text(no + "  /  " + what, x, 714, 26, red, 3);
        text(title, x, 846, 113, paper, 0, "left", "bold");
        c.restore();
    }
    function photo(image, cx, cy, width, angle = 0) {
        c.save();
        c.translate(960, 540);
        c.rotate(angle);
        c.scale(W / width, W / width);
        c.drawImage(image, -cx, -cy);
        c.restore();
    }
    function vignette() {
        const grad = c.createRadialGradient(960, 535, 315, 960, 535, 1140);
        grad.addColorStop(0, "#00000000");
        grad.addColorStop(1, "#0202059a");
        fill(grad);
    }
    function tag(s, x = 116, y = 918) {
        fill("#08080aed", x, y - 41, 23 * s.length + 52, 58);
        fill(red, x, y - 41, 5, 58);
        text(s, x + 24, y, 30, paper, 2);
    }
    function cursor(x, y) {
        c.strokeStyle = "#e5212b";
        c.lineWidth = 3;
        c.beginPath();
        c.arc(x, y, 20, 0, 7);
        c.stroke();
        fill(red, x - 3, y - 3, 6, 6);
    }
    function titles(s, small, t) {
        c.save();
        c.translate(960, 540);
        const k = 1 + 0.038 * t;
        c.scale(k, k);
        text(s, 0, 63, 220, red, 12, "center", "bold");
        text(small, 0, 174, 30, paper, 7, "center");
        c.restore();
    }
    window.direct = (index) => {
        tl.seek(index / 30);
        const t = clock.seconds;
        c.setTransform(1, 0, 0, 1, 0, 0);
        c.globalAlpha = 1;
        fill(black);
        if (t < 2.6) {
            const k = t / 2.6;
            shot(m([-0.84, 1.25, 3.8], [0.12, 1.05, 2.94], k), [0, 0.49, -0.12], 40, t);
            vignette();
            tag("MIAMI   /   23:47");
        } else if (t < 5.5) {
            const k = (t - 2.6) / 2.9,
                im = photoImages[7];
            photo(
                im,
                im.width * (0.31 + k * 0.23),
                im.height * (0.32 + k * 0.22),
                im.width * (0.51 - 0.11 * k),
                -0.13,
            );
            vignette();
            tag("EXHIBIT S3   /   DRIP TRAIL");
        } else if (t < 8.3) {
            const k = (t - 5.5) / 2.8,
                im = photoImages[8];
            photo(
                im,
                im.width * (0.62 - 0.08 * k),
                im.height * (0.46 + 0.05 * k),
                im.width * (0.52 + 0.42 * k),
                0.08 - 0.12 * k,
            );
            vignette();
            tag("EXHIBIT S4   /   TREAD TRANSFER");
        } else if (t < 10.3) {
            const k = (t - 8.3) / 2;
            shot([2.04 + k * 0.64, 1.75, 0.8 - 0.88 * k], [4.7, 1.47, -0.52], 40, t);
            vignette();
        } else if (t < 12.25) {
            const k = (t - 10.3) / 1.95;
            photo(shots.file, 962 + 93 * k, 530, 1440 - 236 * k);
            vignette();
        } else if (t < 15.1) {
            const k = (t - 12.25) / 2.85;
            photo(shots.pair, 778, 532, 1640 - 104 * k);
            tag("S3   /   S4      HC 06-04316");
        } else if (t < 16.75) {
            const k = (t - 15.1) / 1.65;
            shot([-1.54 + k * 0.49, 1.1, 1.26], [-1.84, 0.73, 0.03], 35, t);
            vignette();
        } else if (t < 20.75) {
            const k = (t - 16.75) / 4;
            const center = 779,
                span = 1360 - 335 * k;
            photo(shots.clean, center, 538, span);
            const x = 779 - 160 + 320 * ease(k * 1.62),
                y = 540 + 75 - 150 * ease(k * 1.62);
            const z = W / span;
            const X = 960 + (x - center) * z,
                Y = 540 + (y - 538) * z;
            c.save();
            c.beginPath();
            c.rect(0, 0, X + ease((k - 0.57) / 0.12) * 170, H);
            c.clip();
            photo(shots.marks, center, 538, span);
            c.restore();
            if (k < 0.62) cursor(X, Y);
            if (k > 0.62) {
                c.globalAlpha = ease((k - 0.62) / 0.12);
                fill("#111012ed", 1340, 816, 440, 104);
                text("RATIO   0.50", 1390, 882, 39, paper, 3);
                c.globalAlpha = 1;
            }
            tag("01   /   CALIPERS     216 × 108 PX");
        } else if (t < 26.8) {
            const k = (t - 20.75) / 6.05;
            const f = k < 0.3 ? 1 - ease(k / 0.3) : ease((k - 0.31) / 0.65);
            trial.state[6] = 0.05 + 1.05 * k;
            trial.state[7] = 0.62 + 0.14 * Math.sin(k * 3.14);
            trial.command(7, f, 0, t * 1000);
            c.save();
            c.translate(510, 100);
            c.scale(1.85, 1.85);
            raster(c, lab.styles, trial.draw(715, 475, t * 1000));
            c.restore();
            label("02", "SIMULATION", "SIX DROPS", t - 20.75);
            text(k < 0.3 ? "REWIND" : "PLAYBACK", 124, 905, 25, paper, 4);
            fill("#493235", 122, 934, 366, 5);
            fill(red, 122, 934, 366 * f, 5);
        } else if (t < 30.8) {
            const k = (t - 26.8) / 4;
            photo(shots.paper, 980, 300 + 305 * ease(k), 1210 + 210 * k, -0.045 + 0.05 * k);
            vignette();
            tag("03   /   EXAMINER REPORT");
        } else if (t < 34.9) {
            const k = (t - 30.8) / 4.1;
            shot([-0.96 + 0.83 * k, 0.96 - 0.37 * k, 2.46 - 1.2 * k], [0, 0.12, 0.25], 37, t);
            vignette();
            if (t >= 33.27) {
                spill.frame((t - 33.27) * 0.88);
                fluid.putImageData(rgba, 0, 0);
                c.drawImage(liquid, 0, 0, W, H);
            }
        } else if (t < 36.98) {
            titles("BLOOD", "THE PROGRAMMING LANGUAGE", t - 34.9);
        } else if (t < 39.55) {
            const k = (t - 36.98) / 2.57;
            shot([-2 - 0.8 * k, 1.36, -0.58 + 0.86 * k], [-4.7, 1.53, 0], 43, t);
            shade();
            shade();
            text("BLOOD    /    LIQUID.BLOOD", 117, 311, 30, red, 4);
            fill(red, 117, 352, 94, 4);
            window.sample.forEach((line, i) => {
                c.globalAlpha = ease((k - 0.055 * i) / 0.13);
                text(line, 117, 442 + 66 * i, 35, i === 2 ? "#ff6c67" : paper);
            });
            c.globalAlpha = 1;
        } else if (t < 42.36) {
            if (!day) {
                take.run(9);
                day = true;
            }
            const k = (t - 39.55) / 2.81;
            shot([0.65 - 0.93 * k, 1.21 + 0.33 * k, 2.34 + 1.94 * k], [0, 0.56, -0.1], 39, t);
            vignette();
            tag("100% BLOOD   /   APPLICATION SOURCE");
        } else {
            if (!titleStart) {
                lab.title.start(0.27, false);
                titleStart = performance.now();
            }
            const k = t - 42.36;
            const y = 537,
                left = 200;
            c.save();
            c.translate(960, 540);
            c.scale(0.98 + 0.009 * k, 0.98 + 0.009 * k);
            c.translate(-960, -540);
            const name = "DEXTER’S LABORATORY";
            text("A   B L O O D   A P P L I C A T I O N", 960, 330, 23, "#d2bdb0", 3, "center");
            lab.title.frame(titleStart + Math.max(0, k - 0.25) * 555);
            letters.putImageData(ink, 0, 0);
            c.drawImage(drip, left, y - 120, 1520, 512);
            text(name, left, y, 132, red);
            c.globalAlpha = ease((k - 1.8) / 0.64);
            text("YOUR SHIFT STARTS NOW", 960, 876, 31, paper, 8, "center");
            c.restore();
        }
        c.save();
        c.globalAlpha = 0.039;
        c.imageSmoothingEnabled = false;
        c.drawImage(grain, -index % 41, -index % 33, 2010, 1150);
        c.restore();
        for (let cut of [2.6, 5.5, 8.3, 12.25, 15.1, 20.75, 26.8, 30.8, 34.9, 36.98, 39.55, 42.36]) {
            if (t >= cut && t < cut + 0.1) {
                c.globalAlpha = (1 - (t - cut) * 10) * 0.22;
                fill("#ffebcf");
                c.globalAlpha = 1;
            }
        }
        fill("#000", 0, 0, W, 90);
        fill("#000", 0, 990, W, 90);
        c.globalAlpha = 1 - ease(t / 0.65) * ease((48 - t) / 0.87);
        fill("#000");
        return canvas.toDataURL("image/jpeg", 0.945).split(",")[1];
    };
};
