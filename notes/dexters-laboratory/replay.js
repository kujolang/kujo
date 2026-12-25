import { gestures } from "./gestures.js";

const colors = [
    "#008278",
    "#197fb1",
    "#dc730a",
    "#ce6205",
    "#50615f",
    "#52333b",
    "#92626a",
    "#f14250",
    "#ffbe68",
    "#a10e25",
    "#ffe3ce",
    "#efb558",
    "#69efc1",
    "#92677e",
];
export function raster(c, data, wire = false) {
    const lines = [];
    c.save();
    c.font = "bold 14px monospace";
    c.textAlign = "center";
    c.textBaseline = "middle";
    for (let j = 0; j < data[0]; j++) {
        const i = 1 + j * 8;
        const [kind, ink, x, y, u, v, angle, width] = data.subarray(i, i + 8);
        if (kind === 3) {
            lines.push([x, y, u, v, ink === 2]);
            if (wire) continue;
        }
        c.lineWidth = width;
        c.strokeStyle = c.fillStyle = colors[ink];
        c.setLineDash(ink === 2 ? [9, 6] : ink === 1 ? [7, 5] : []);
        c.beginPath();
        if (kind === 1 || kind === 3) {
            c.moveTo(x, y);
            c.lineTo(u, v);
        } else c.ellipse(x, y, u, v, kind === 5 ? 0 : angle, 0, Math.PI * 2);
        if (kind === 4) c.fill();
        else if (kind === 5) {
            c.fill();
            c.fillStyle = "#20080a";
            c.fillText(angle, x, y + 1);
        } else c.stroke();
    }
    c.restore();
    return lines;
}

export function reconstruction({ trial, touch }, save) {
    const $ = (id) => document.getElementById(id),
        dialog = $("trial"),
        canvas = $("volume"),
        c = canvas.getContext("2d"),
        s = trial.state;
    let frame;
    function paint() {
        cancelAnimationFrame(frame);
        if (!dialog.open) return;
        const w = canvas.clientWidth,
            h = canvas.clientHeight,
            d = Math.min(devicePixelRatio, 2);
        canvas.width = Math.round(w * d);
        canvas.height = Math.round(h * d);
        c.scale(d, d);
        raster(c, trial.draw(w, h, performance.now()));
        ["round", "mission", "feedback", "reading", "elapsed", "play"].forEach((key, i) => {
            const value = trial.text(i);
            if ($(key).textContent !== value) $(key).textContent = value;
        });
        $("timeSlider").value = s[9];
        $("check").disabled = !s[2] || !!s[3];
        $("hint").disabled = !!s[3];
        for (const button of $("choices").children) {
            button.setAttribute("aria-pressed", String(+button.value === s[2]));
            button.disabled = !!s[3];
        }
        dialog.querySelector('[data-trial="10"]').setAttribute("aria-pressed", String(!!s[15]));
        if (s[10]) frame = requestAnimationFrame(paint);
    }
    function act(code, x = 0, y = 0) {
        trial.command(code, x, y, performance.now());
        paint();
        if ([0, 3, 4, 5, 6, 17].includes(code)) save();
    }
    for (let i = 1; i <= 6; i++) {
        const b = document.createElement("button");
        b.textContent = b.value = i;
        b.onclick = () => act(4, i);
        $("choices").append(b);
    }
    for (const b of dialog.querySelectorAll("[data-trial]")) b.onclick = () => act(+b.dataset.trial);
    $("play").onclick = () => act(8);
    $("timeSlider").oninput = (e) => act(7, +e.target.value);
    gestures(touch, canvas, {
        start: (e) => act(15, e.offsetX, e.offsetY),
        move: (e) => act(16, e.offsetX, e.offsetY),
        end: (e) => act(17, e.offsetX, e.offsetY),
        cancel: () => act(18),
        pinch: (a, b) => act(2, b.d / a.d),
    });
    canvas.onwheel = (e) => {
        e.preventDefault();
        act(2, Math.exp(-e.deltaY * 0.001));
    };
    new ResizeObserver(paint).observe(canvas);
    dialog.onclose = () => act(12);
    return () => {
        dialog.showModal();
        if (!s[0]) act(0, Math.floor(Math.random() * 2147483646));
        else paint();
    };
}
