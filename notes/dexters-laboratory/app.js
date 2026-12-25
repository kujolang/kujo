import { reconstruction, raster } from "./replay.js";
import { caseGallery, dossier } from "./cases.js";
import { gestures } from "./gestures.js";
import { specimens } from "./specimens.js";
import { laboratory } from "./core.js";
import { makeRoom } from "./room.js";
import { archive, credit } from "./photos.js";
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
    const label = name.textContent.toUpperCase();
    c.scale(760 / c.measureText(label).width, 1);
    c.fillText(label, 0, 60);
    title.pixels.set(c.getImageData(0, 0, 760, 256).data);
    title.init();
    c.resetTransform();
    c.clearRect(0, 0, 760, 256);
    const frame = new ImageData(title.pixels, 760, 256);
    let request;
    function bleed() {
        cancelAnimationFrame(request);
        const start = performance.now();
        name.classList.add("bleeding");
        function paint(now) {
            const elapsed = (now - start) / 1000;
            const alive = title.frame(reduced.checked ? (elapsed < 1.4 ? 0.88 : 4) : elapsed);
            c.putImageData(frame, 0, 0);
            if (alive) request = requestAnimationFrame(paint);
            else name.classList.remove("bleeding");
        }
        paint(start);
    }
    name.onpointerenter = (e) => {
        if (e.pointerType === "mouse") bleed();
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
    const photos = archive(studies),
        photoFor = (id) => photos[id - 13];
    const [sky, drop] = await Promise.all([bay, window.media.drop].map(load));
    const { previews: images, image } = specimens(lab.brush, cards, drop);
    const photoImages = await Promise.all(window.media.photos.map(load));
    const [atlas, cases] = await Promise.all([window.media.stains, window.media.cases].map(load));
    const size = Math.floor(atlas.width / 2);
    for (let i = 0; i < photos.length - 5; i++) {
        const tile = document.createElement("canvas");
        tile.width = tile.height = size;
        tile.getContext("2d").drawImage(atlas, -(i % 2) * size, -Math.floor(i / 2) * size);
        photoImages.push(tile);
    }
    // Preserve the entire frame and aspect ratio on the square measurement grid.
    function paintPhoto(c, photo) {
        const scale = 600 / Math.max(photo.width, photo.height),
            w = photo.width * scale,
            h = photo.height * scale;
        c.fillStyle = "#eeeae3";
        c.fillRect(0, 0, 600, 600);
        c.drawImage(photo, (600 - w) / 2, (600 - h) / 2, w, h);
    }
    for (const photo of photoImages) {
        const thumbnail = document.createElement("canvas");
        thumbnail.width = thumbnail.height = 240;
        const c = thumbnail.getContext("2d");
        c.scale(0.4, 0.4);
        paintPhoto(c, photo);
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
    const id = () => lab.a[2],
        other = () => lab.a[3];
    const stage = $("#room"),
        view = $("#view"),
        v = view.getContext("2d");
    const storage = "miami.lab.v1";
    let priorMode = 0;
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
    const openCase = dossier(lab, gallery, historyLine, (slide, showReport, compare = 0) => {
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
    let frame,
        until = 0;
    function render(t) {
        frame = 0;
        if (!room || station === "inspect") return;
        const moving = room.render(t, id(), station === "drawer", reduced.checked);
        if (
            (moving ||
                t < until ||
                (station === "bench" && document.hasFocus() && performance.now() - t < 35)) &&
            !reduced.checked
        )
            frame = requestAnimationFrame(render);
    }
    function draw(ms = 0) {
        until = Math.max(until, performance.now() + ms);
        if (!frame) frame = requestAnimationFrame(render);
    }
    function paint(c, slide, preview = null, wire = false, alternate = ui.alternate) {
        if (photoFor(slide)) paintPhoto(c, photoImages[slide - 13]);
        else c.drawImage(image(slide - 1), 0, 0, 600, 600);
        return raster(c, lab.drawing(slide, alternate, preview), wire);
    }

    function optics() {
        const { drag, cursor, overlay } = ui;
        if (station !== "inspect") return;
        const w = view.clientWidth,
            h = view.clientHeight,
            d = Math.min(devicePixelRatio, 2);
        view.width = w * d;
        view.height = h * d;
        v.scale(d, d);
        const pair = !!other() && !overlay;
        const [x, y, scale] = lab.touch.optics(
            w,
            h,
            pair,
            Number($("#zoom").value),
            ui.state.subarray(3, 5),
        );
        $("#fit").textContent = Number($("#zoom").value).toFixed(1) + "×  ·  Reset";

        function show(slide, shift, alpha) {
            v.save();
            v.beginPath();
            v.rect(shift, 0, w / (pair ? 2 : 1), h);
            v.clip();
            v.translate(x + shift, y);
            v.scale(scale, scale);
            v.globalAlpha = alpha;
            paint(v, slide, slide === id() ? drag : null);
            if (slide === id() && cursor) {
                v.strokeStyle = "#0c867f";
                v.strokeRect(cursor[0] - 5, cursor[1] - 5, 10, 10);
            }
            v.restore();
            v.fillStyle = "#16090d";
            v.fillRect(shift + 8, 8, 115, 24);
            v.fillStyle = "white";
            v.font = "12px monospace";
            v.fillText(num(slide) + " / " + studies[slide - 1][0], shift + 15, 24);
        }
        show(id(), 0, 1);
        if (other()) show(other(), pair ? w / 2 : 0, pair ? 1 : 0.4);
    }
    function update() {
        const { tool, overlay, alternate, flag } = ui;
        document.body.dataset.station = station;
        const i = id(),
            [name, q] = studies[i - 1],
            info = lab.summary(i, $("#mode").selectedIndex),
            revealed = !!info.revealed;
        $("#tray").hidden = station !== "drawer";
        $("#back").hidden = station === "bench";
        $("#wallTools").hidden = station !== "wall";
        $("#study").hidden = station !== "inspect";
        for (const el of document.querySelectorAll("header,footer,#room,#shade"))
            el.hidden = station === "inspect";
        $("#inspect").textContent = "Inspect " + num(i);
        $("#task").textContent = ui.label(3);
        $("#choose").value = i;
        $("#compare").value = other();
        const photo = photoFor(i);
        $("#benchLabel").textContent = ui.label(1);
        $("#counter").textContent = ui.label(2);
        credit($("#photoCredit"), photo);
        $("#reveal").hidden = $("#wallReveal").hidden = !!photo;
        $("#mode").selectedIndex = priorMode = ui.state[25] = info.selected;
        $("#title").textContent = name;
        $("#question").textContent = q;
        $("#help").textContent = text(2, tool, 1);
        $("#widthBox").hidden = tool !== 1;
        $("#width").max = info.max;
        $("#width").value = info.width;
        $("#amount").textContent = $("#width").value;
        $("#readout").textContent = describe(info.mark);
        $("#notes").value = notes[info.note];
        $("#undo").disabled = !info.undo;
        $("#redo").disabled = !info.redo;
        $("#overlay").disabled = $("#swap").disabled = !other();
        $("#overlay").classList.toggle("on", overlay);
        $("#advance").hidden = !!photo || $("#mode").selectedIndex !== 0;
        $("#advance").textContent = ui.label(4);
        $("#reveal").textContent = $("#wallReveal").textContent = ui.label(5);
        $("#key").hidden = !revealed;
        $("#key").textContent = ui.label(6);
        $("#wallFlag").classList.toggle("on", flag);
        $("#alternate").classList.toggle("on", alternate);
        for (const b of document.querySelectorAll("[data-tool]"))
            b.classList.toggle("on", Number(b.dataset.tool) === tool);
        for (const b of document.querySelectorAll("#slides button,#photos button,#patterns button"))
            b.classList.toggle("on", Number(b.value) === i);
        for (const option of $("#compare").options) option.disabled = Number(option.value) === i;
        if (room) {
            $("#status").textContent = ui.label(0);
            room.threads(paint(ctx, i, null, station === "wall"));
            room.refresh();
        }
        optics();
        draw();
        save();
    }
    const openTrial = reconstruction(lab, save);
    function run(action, value = 0) {
        $("#tip").hidden = true;
        const result = ui.command(action, value, !!room);
        if (result < 0) {
            alertUser(text(7, -result));
            return update();
        }
        if (result === 4) return openLens(id());
        if (result === 5 || result === 6) return report(result === 6);
        if (result === 7) return spill($("#film"), lab, reduced.checked);
        if (result === 8) {
            alertUser(room.switchLight() ? "Night shift · 11:47 PM" : "Day shift · 6:12 AM");
            return draw();
        }
        if (result === 9) {
            $("#mode").selectedIndex = priorMode;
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
        $(n >= 18 ? "#patterns" : photoFor(n) ? "#photos" : "#slides").append(b);
        $("#choose").add(new Option(num(n) + " · " + name, n));
        $("#compare").add(new Option(num(n) + " · " + name, n));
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
            const prior = Number(zoom.value);
            zoom.value = (prior * b.d) / a.d;
            const ratio = Number(zoom.value) / prior;
            lab.touch.pinch(box.height, a.x - box.left, a.y - box.top, b.x - a.x, b.y - a.y, ratio);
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
        $("#review").hidden = !r.caseReview;
        $("#review").textContent = r.caseReview;
        $("#proof").src = proof.toDataURL();

        $("#heading").textContent = "Blood report · Laboratory examination";
        $("#reportType").textContent = r.label;
        $("#report").classList.toggle("paper", paper);
        const fields = {
            "Case no.": text(4, id(), 2),
            "Exhibit ID": num(id()),
            "Requesting unit": "Homicide / 04",
            Victim: text(4, id(), 3),
            Scene: text(4, id(), 4),
            "Scene log": text(4, id(), 5),
        };
        $("#caseFields").replaceChildren(
            ...Object.entries(fields).map(([name, value]) => {
                const cell = document.createElement("div");
                for (const [tag, text] of [
                    ["dt", name],
                    ["dd", value],
                ]) {
                    const item = document.createElement(tag);
                    item.textContent = text;
                    cell.append(item);
                }
                return cell;
            }),
        );
        $("#exhibitName").textContent = num(id()) + "  /  " + r.name;
        $("#method").textContent = text(4, id(), 6);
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
