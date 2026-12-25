import { reconstruction, raster } from "./replay.js";
import { caseGallery, dossier } from "./cases.js";
import { gestures } from "./gestures.js";
import { specimens } from "./specimens.js";
import { laboratory } from "./core.js";
import { makeRoom } from "./room.js";
import { crop, credit } from "./photos.js";
import { microscope } from "./microscope.js";
import { spill } from "./film.js";
const $ = (s) => document.querySelector(s);
async function load(src) {
    const i = new Image();
    i.src = src;
    await i.decode();
    return i;
}
async function lettering(title, reduced) {
    const canvas = $("#drips"),
        name = canvas.parentElement,
        c = canvas.getContext("2d");
    await document.fonts.load('66px "Departure Mono"');
    c.font = '66px "Departure Mono"';
    const label = name.textContent.trim().toUpperCase();
    c.scale(760 / c.measureText(label).width, 1);
    c.fillText(label, 0, 60);
    title.pixels.set(c.getImageData(0, 0, 760, 256).data);
    title.init();
    c.resetTransform();
    c.clearRect(0, 0, 760, 256);
    const frame = new ImageData(title.pixels, 760, 256);
    let request, timer;
    function paint(now) {
        const next = title.frame(now);
        c.putImageData(frame, 0, 0);
        if (next === 1) request = requestAnimationFrame(paint);
        else if (next > 1) timer = setTimeout(() => paint(performance.now()), next + 1);
        else name.classList.remove("bleeding");
    }
    function bleed(e) {
        cancelAnimationFrame(request);
        clearTimeout(timer);
        const bounds = name.getBoundingClientRect();
        title.start(e ? (e.clientX - bounds.left) / bounds.width : 0.5, reduced.checked);
        name.classList.add("bleeding");
        paint(performance.now());
    }
    name.onpointerenter = (e) => {
        if (e.pointerType === "mouse") bleed(e);
    };
    name.onpointerdown = bleed;
    name.onkeydown = (e) => {
        if (["Enter", " "].includes(e.key)) {
            e.preventDefault();
            bleed();
        }
    };
}
async function start() {
    const { wasm, bay, cards } = window.media;
    const lab = laboratory(Uint8Array.from(atob(wasm), (c) => c.charCodeAt(0)));
    const { files, studies, text } = lab;
    const photos = lab.photos,
        photoFor = (id) => photos[id - 13];
    const [sky, drop] = await Promise.all([bay, window.media.drop].map(load));
    const { previews: images, image } = specimens(lab.fixture, cards, drop);
    const photoImages = await Promise.all(window.media.photos.map(load));
    const [atlas, cases] = await Promise.all([window.media.stains, window.media.cases].map(load));
    for (let i = 0; i < 4; i++) photoImages.push(crop(lab, atlas, 1, i));
    for (const photo of photoImages) {
        const thumbnail = document.createElement("canvas");
        thumbnail.width = thumbnail.height = 240;
        const c = thumbnail.getContext("2d");
        c.scale(0.4, 0.4);
        crop(lab, photo, 0, 0, c);
        images.push(thumbnail);
    }
    const openLens = microscope(lab.touch, photos, photoImages, (n) => {
        lab.select(n, 0);
        ui.input(0, 1);
        run(11);
    });
    lab.select(18);
    const plate = document.createElement("canvas");
    plate.width = plate.height = 1200;
    const ctx = plate.getContext("2d");
    ctx.scale(2, 2);
    const num = (id) => text(4, id, 7);
    const id = () => lab.a[2];
    const stage = $("#room"),
        view = $("#view"),
        v = view.getContext("2d");
    const storage = "miami.lab.v1";

    let station = "bench",
        notes = [""],
        locked = false;
    const reduced = $("#reduce");
    reduced.checked = matchMedia("(prefers-reduced-motion: reduce)").matches;
    await lettering(lab.title, reduced);
    const ui = lab.controls;
    function describe(row, sequence, slide) {
        let line = lab.describe(row, sequence, slide);
        if (row?.[0] === 4 || row?.[0] === 7) line += notes[row[5]] || "removed";
        return line;
    }
    const historyLine = ({ sequence, slide, row }) => describe(row, sequence, slide);
    let timeout;
    function alertUser(message) {
        $("#alert").hidden = false;
        $("#alert").textContent = message;
        clearTimeout(timeout);
        timeout = setTimeout(() => ($("#alert").hidden = true), 4000);
    }
    const snapshot = () => ({
        ...lab.snapshot(),
        notes,
        mode: $("#mode").selectedIndex,
        reduced: reduced.checked,
    });
    function restore(data) {
        if (
            !Array.isArray(data.notes) ||
            !data.notes.length ||
            data.notes.some((n) => typeof n !== "string" || n.length > 1600)
        )
            throw Error("Invalid notes");
        lab.restore(data);
        notes = data.notes;
        reduced.checked = !!data.reduced;
        $("#mode").selectedIndex = [0, 1, 2].includes(data.mode) ? data.mode : 0;
    }
    function save() {
        if (locked) return false;
        try {
            localStorage.setItem(storage, JSON.stringify(snapshot()));
            $("#saved").textContent = "Study saved on this device.";
            return true;
        } catch {
            $("#saved").textContent = "Autosave unavailable. Use Save study to download a copy.";
        }
    }
    try {
        let data = localStorage.getItem(storage);
        if (data) restore(JSON.parse(data));
    } catch {
        locked = true;
        alertUser("Saved study unavailable. Autosave paused to preserve the previous file.");
        $("#saved").textContent = "Autosave paused. Download a copy or open a compatible study.";
    }
    const gallery = caseGallery(lab, cases, photoImages.slice(5));
    const openCase = dossier(lab, gallery, assign, historyLine, (slide, showReport, compare = 0) => {
        lab.select(slide, compare);
        ui.input(0, 1);
        run(showReport ? 11 : 1);
        if (showReport) report(true);
    });
    let room;
    try {
        await document.fonts.load("600 24px Caveat");
        room = makeRoom(stage, sky, plate, lab.room, images, gallery);
    } catch (error) {
        console.warn(error);
        $("#status").textContent = "WebGL unavailable. Use Inspect for the flat workbench.";
    }
    let frame;
    function render(t) {
        frame = 0;
        if (!room || station === "inspect" || !$("#film").hidden) return;
        room.render(t, id(), reduced.checked);
        if (lab.room.running(document.hasFocus(), reduced.checked))
            frame = requestAnimationFrame(render);
    }
    function draw(ms = 0) {
        lab.room.request(ms);
        if (!frame) frame = requestAnimationFrame(render);
    }
    function paint(c, slide, preview = null, wire = false, alternate = ui.alternate) {
        if (photoFor(slide)) crop(lab, photoImages[slide - 13], 0, 0, c);
        else c.drawImage(image(slide - 1), 0, 0, 600, 600);
        return raster(c, lab.styles, lab.drawing(slide, alternate, preview), wire);
    }

    function optics() {
        if (station !== "inspect" || !view.clientWidth || !view.clientHeight) return;
        const zoom = +$("#zoom").value,
            plan = ui.panes(view.clientWidth, view.clientHeight, devicePixelRatio, zoom);
        const [count, d, w, h] = plan;
        view.width = w;
        view.height = h;
        v.scale(d, d);
        $("#fit").textContent = zoom.toFixed(1) + "×  ·  Reset";
        for (let p = 8; p < 8 + count * 12; p += 12) {
            const [slide, left, width, height, x, y, scale, alpha, tx, ty, tw, cursor] = plan.subarray(
                p,
                p + 12,
            );
            v.save();
            v.beginPath();
            v.rect(left, 0, width, height);
            v.clip();
            v.translate(x, y);
            v.scale(scale, scale);
            v.globalAlpha = alpha;
            paint(v, slide, slide === id() ? ui.drag : null);
            if (cursor) {
                v.strokeStyle = "#0c867f";
                v.strokeRect(...plan.subarray(4, 8));
            }
            v.restore();
            v.fillStyle = "#16090d";
            v.fillRect(tx, ty, tw, 24);
            v.fillStyle = "white";
            v.font = "12px 'Departure Mono'";
            v.fillText(text(9, slide, 2), tx + 7, ty + 16, Math.max(tw - 14, 1));
        }
    }
    function display(paper = false) {
        assign(ui.display($("#mode").selectedIndex, !!room, paper), paper);
    }
    function assign(updates, paper = false) {
        const fields = $("#caseFields");
        if (paper) fields.replaceChildren();
        for (const [selector, prop, n, line] of updates) {
            if (prop === 11) {
                const cell = document.createElement("div");
                for (const [tag, text] of [
                    ["dt", selector],
                    ["dd", line],
                ])
                    cell.append(Object.assign(document.createElement(tag), { textContent: text }));
                fields.append(cell);
                continue;
            }
            for (const el of document.querySelectorAll(selector)) {
                if (prop === 0) {
                    if (el.textContent !== line) el.textContent = line;
                } else if (prop === 12 || prop === 13)
                    el.setAttribute("aria-pressed", String(prop === 12 ? !!n : +el.value === n));
                else if (prop === 3) el.classList.toggle("on", !!n);
                else if (prop === 7) el.value = notes[n];
                else if (prop === 8 || prop === 9)
                    el.classList.toggle("on", +(el.dataset.tool ?? el.value) === n);
                else if (prop === 10) el.disabled = +el.value === n;
                else el[["", "hidden", "disabled", "", "value", "max", "selectedIndex"][prop]] = n;
            }
        }
    }
    function update() {
        document.body.dataset.station = station;
        const i = id();
        display();
        credit($("#photoCredit"), photoFor(i));
        $("#amount").textContent = $("#width").value;
        $("#readout").textContent = describe(lab.summary(i).mark);
        if (room) {
            room.threads(paint(ctx, i, null, station === "wall"));
            room.refresh();
        }
        optics();
        draw();
        save();
    }
    const openTrial = reconstruction(lab, save, assign);
    function run(action, value = 0) {
        $("#tip").hidden = true;
        const result = ui.command(action, value, !!room);
        if (result < 0) {
            alertUser(text(7, -result));
            return update();
        }
        if (result === 4) return openLens(id());
        if (result === 5 || result === 6) return report(result === 6);
        if (result === 7) return spill($("#film"), lab, reduced.checked, draw);
        if (result === 8) {
            alertUser(room.switchLight() ? "Night shift · 11:47 PM" : "Day shift · 6:12 AM");
            return draw();
        }
        if (result === 9) {
            $("#mode").selectedIndex = ui.state[25];
            return openTrial();
        }
        if (result === 10) return openCase(ui.state[26], ui.state[27]);
        if (result === 11) {
            $("#zoom").value = 1;
            return optics();
        }
        if (result === 2) {
            station = ui.station;
            room?.view(station);
            draw(1250);
        }
        if (result === 3) draw(1250);
        update();
    }
    $("#compare").add(new Option("Compare…", 0));
    studies.forEach(([name], i) => {
        const n = i + 1,
            b = document.createElement("button");
        b.value = n;
        b.title = name;
        b.innerHTML = '<img alt="" src="' + images[i].toDataURL() + '">' + num(n);
        b.onclick = () => run(n + 31);
        $(text(9, n)).append(b);
        for (const field of ["#choose", "#compare"]) $(field).add(new Option(text(9, n, 1), n));
    });
    for (let action = 1; action <= 31; action++) {
        const selector = text(5, action);
        if (!selector) continue;
        for (const el of document.querySelectorAll(selector)) {
            if (el.tagName === "SELECT")
                el.onchange = () => run(action, el.id === "mode" ? el.selectedIndex : +el.value);
            else el.onclick = () => run(action);
        }
    }
    $("#width").oninput = (e) => {
        $("#amount").textContent = e.target.value;
        input(8);
    };
    $("#width").onchange = () => input(9);
    $("#zoom").oninput = () => {
        ui.input(10);
        optics();
    };
    $("#notes").onchange = (e) => {
        notes.push(e.target.value);
        run(30, notes.length - 1);
    };
    $("#settings").onclick = () => $("#options").showModal();
    reduced.onchange = () => {
        save();
        draw();
    };
    document
        .querySelectorAll("[data-close]")
        .forEach((b) => (b.onclick = () => b.closest("dialog").close()));
    let hover;
    const navigate = (...args) => {
        const effect = lab.room.navigate(...args);
        if (effect === 1) draw();
        return effect;
    };
    gestures(lab.touch, stage, {
        start(e) {
            navigate(0, e.clientX, e.clientY);
            $("#tip").hidden = true;
        },
        move: (e) => navigate(1, e.clientX, e.clientY),
        end(e) {
            if (navigate(2, e.clientX, e.clientY) !== 2) return;
            const hit = room?.pick(e.clientX, e.clientY);
            if (typeof hit === "number") run(hit);
            else if (hit) input(14, ...hit);
        },
        cancel: () => navigate(3),
        pinch: (a, b) => navigate(4, b.x - a.x, b.y - a.y, a.d / b.d),
        hover({ clientX: x, clientY: y }) {
            if (!room || hover || station === "wall") return;
            hover = requestAnimationFrame(() => {
                hover = 0;
                const tip = $("#tip"),
                    hit = room.pick(x, y);
                tip.hidden = !hit || !!lab.room.state[62];
                stage.style.cursor = tip.hidden ? "grab" : "pointer";
                if (tip.hidden) return;
                tip.textContent = text(6, hit);
                tip.style.left = Math.min(innerWidth - 145, x + 14) + "px";
                tip.style.top = y + 16 + "px";
            });
        },
    });
    stage.onwheel = (e) => {
        e.preventDefault();
        navigate(6, e.deltaY);
    };
    function input(op, x = 0, y = 0) {
        const effect = ui.input(op, x, y, Number($("#width").value));
        if (effect === 1) {
            $("#readout").textContent = describe(ui.drag ?? lab.summary(id()).mark);
            optics();
        }
        if (effect === 2 || effect === 3) {
            if (effect === 3) {
                const reason = prompt("Why exclude this area?", ui.label(7));
                if (!reason?.trim()) return optics();
                notes.push(reason.trim().slice(0, 1600));
            }
            run(53, notes.length - 1);
        }
        if (effect === 4) update();
    }
    function pointer(op, e) {
        const b = view.getBoundingClientRect();
        input(op, e.clientX - b.left, e.clientY - b.top);
    }
    gestures(lab.touch, view, {
        start: (e) => pointer(e.shiftKey || e.button === 1 ? 3 : 2, e),
        move: (e) => pointer(4, e),
        end: (e) => pointer(5, e),
        cancel: () => input(6),
        pinch(a, b) {
            const box = view.getBoundingClientRect(),
                zoom = $("#zoom");
            zoom.value = ui.focus(
                box.height,
                +zoom.value,
                a.x - box.left,
                a.y - box.top,
                b.x - a.x,
                b.y - a.y,
                b.d / a.d,
            );
            optics();
        },
    });
    view.onkeydown = (e) => {
        const key = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Enter"].indexOf(e.key);
        if (key < 0) return;
        e.preventDefault();
        input(7, key, e.shiftKey ? 10 : 1);
    };
    document.onkeydown = (e) => {
        if (e.key === "Escape" && !$("#film").hidden) {
            $("#film").onpointerdown?.();
            return;
        }
        if ($("dialog[open]")) return;
        if (station !== "inspect" && e.target === document.body && room) {
            const key = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "+", "-"].indexOf(e.key);
            if (key >= 0) {
                e.preventDefault();
                navigate(5, key);
                return;
            }
        }
        if (e.key !== "Escape") return;
        if (ui.drag) input(6);
        else run(11);
    };
    function result() {
        const rows = lab.rows(id(), 1),
            info = lab.summary(id());
        return {
            label: text(4, id(), 0),
            source: photoFor(id()),
            caseReview: lab.review(id()),
            trainingCase: files[info.file - 1] ?? null,
            slide: id(),
            name: studies[id() - 1][0],
            dimensions: [600, 600],
            units: text(4, id(), 1),
            annotations: rows.map((r) => ({
                type: text(2, r[0]),
                start: r.slice(1, 3),
                ...(r[0] <= 2 ? { end: r.slice(3, 5), width: r[5] } : {}),
                observation: describe(r),
            })),
            note: notes[info.note],
            reference: lab.revealed(id()) ? studies[id() - 1][2] : null,
            status: text(3, info.status),
            study: snapshot(),
        };
    }
    function report(paper = false) {
        const r = result(),
            proof = document.createElement("canvas");
        proof.width = proof.height = 1200;
        const c = proof.getContext("2d");
        c.scale(2, 2);
        paint(c, id(), null, false, false);
        $("#proof").src = proof.toDataURL();
        $("#report").classList.toggle("paper", paper);
        display(true);
        $("#observations").textContent = [
            r.annotations.length
                ? "Recorded marks (" + r.annotations.length + ")"
                : "No marks recorded.",
            ...r.annotations.map((a, i) => i + 1 + ". " + a.observation),
            r.note && "Examiner note — " + r.note,
            r.reference && "Training reference — " + r.reference,
        ]
            .filter(Boolean)
            .join("\n");
        credit($("#reportCredit"), r.source);
        $("#report").showModal();
        $("#report").scrollTop = 0;
    }
    function download() {
        const link = document.createElement("a");
        link.href = URL.createObjectURL(
            new Blob([JSON.stringify(result(), null, 2)], { type: "application/json" }),
        );
        link.download = "Miami-study-" + num(id()) + ".json";
        link.click();
        setTimeout(() => URL.revokeObjectURL(link.href), 5000);
    }
    $("#save").onclick = $("#export").onclick = download;
    $("#print").onclick = () => window.print();
    $("#archive").onclick = () => {
        $("#report").close();
        run(11);
        room?.print();
        draw(1100);
        alertUser(save() ? "Filed on this device." : "Use Save study to keep a copy.");
    };
    $("#restore").onclick = () => $("#file").click();
    $("#file").onchange = async (e) => {
        try {
            const file = e.target.files[0];
            if (!file || file.size > 32000000) throw Error();
            const data = JSON.parse(await file.text());
            if (!confirm("Replace the current session with this saved study?")) return;
            restore(data.study);
            ui.input(0, 1);
            locked = false;
            $("#options").close();
            run(11);
        } catch {
            alert("Incompatible study. The current journal was preserved.");
        } finally {
            e.target.value = "";
        }
    };
    $("#fresh").onclick = () => {
        if (!confirm("Clear all slides and start over? Download a copy first if needed.")) return;
        lab.restore({ version: 1, slide: 1, compare: 0, entries: [] });
        notes = [""];
        locked = false;
        $("#options").close();
        ui.input(0, 1);
        run(11);
    };
    window.onresize = () => {
        optics();
        draw();
    };
    ui.input(0, 1);
    $("#loading").hidden = true;
    update();
}
start().catch((error) => {
    console.error(error);
    $("#loading").textContent = "Unable to load the laboratory. Open the built Laboratory.html file.";
});
