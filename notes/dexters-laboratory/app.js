import { fileFor, caseGallery, dossier } from "./cases.js";
import { gestures } from "./gestures.js";
import { specimens } from "./specimens.js";
import { laboratory } from "./core.js";
import { makeRoom } from "./room.js";
import { studies as diagrams } from "./studies.js";
import { photos, patterns, photoFor, credit } from "./photos.js";
import { microscope } from "./microscope.js";
import { spill } from "./film.js";
const studies = [
    ...diagrams,
    ...[...photos, ...patterns].map((p) => [p.title, p.prompt, p.work + " · " + p.author]),
];
const $ = (s) => document.querySelector(s);
async function load(src) {
    const i = new Image();
    i.src = src;
    await i.decode();
    return i;
}
async function start() {
    const { wasm, bay, cards } = window.media;
    const lab = laboratory(Uint8Array.from(atob(wasm), (c) => c.charCodeAt(0)));
    const [sky, drop] = await Promise.all([bay, window.media.drop].map(load));
    const { previews: images, image } = specimens(cards, drop);
    const photoImages = await Promise.all(window.media.photos.map(load));
    const [atlas, cases] = await Promise.all([window.media.stains, window.media.cases].map(load));
    const size = Math.floor(atlas.width / 2);
    for (let i = 0; i < patterns.length; i++) {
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
    const openLens = microscope(photoImages, (n) => {
        select(n, 0);
        go("bench");
    });
    lab.select(18);
    const plate = document.createElement("canvas");
    plate.width = plate.height = 1200;
    const ctx = plate.getContext("2d");
    ctx.scale(2, 2);
    const num = (id) =>
        id >= 18 ? "S" + (id - 17) : id > 12 ? "P" + (id - 12) : String(id).padStart(2, "0");
    const id = () => lab.a[2],
        other = () => lab.a[3];
    const a = lab.a,
        stage = $("#room"),
        view = $("#view"),
        v = view.getContext("2d");
    const storage = "miami.lab.v1";
    let station = "bench",
        tool = 1,
        overlay = false,
        alternate = false,
        flag = false,
        drag = null,
        cursor = null,
        pan = [0, 0],
        notes = [""],
        locked = false;
    const reduced = $("#reduce");
    reduced.checked = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const read = () => lab.rows(id());
    const last = (code) => read().findLast((row) => row[0] === code);
    const note = () => notes[last(7)?.[5] || 0];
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
            data.notes.some((n) => typeof n !== "string" || n.length > 1600) ||
            data.entries.some(
                (value, i) =>
                    i % 7 === 6 &&
                    [4, 7].includes(data.entries[i - 5]) &&
                    (!Number.isInteger(value) || typeof data.notes[value] !== "string"),
            )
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
    const gallery = caseGallery(cases, photoImages.slice(5));
    const openCase = dossier(gallery, (slide, showReport) => {
        select(slide, 0);
        go(showReport ? "bench" : "inspect");
        if (showReport) report(true);
    });
    let room;
    try {
        await document.fonts.load("600 24px Caveat");
        room = makeRoom(stage, sky, plate, lab.pose, images, gallery);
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
    const names = ["", "Calipers", "Thread", "Flag", "Exclusion"];
    const instructions = [
        "",
        "Drag along the long diameter. Set the short axis below.",
        "Drag through a mark to extend its axis across the card.",
        "Select a point to flag it for review.",
        "Select an unreliable boundary and give a reason.",
    ];
    const labels = [
        "Pending",
        "Recorded",
        "Within reference tolerance",
        "Review the mark",
        "Excluded with reason",
    ];
    const round = (n) => Math.round(n * 100) / 100;
    function describe(row) {
        if (!row) return "No marks yet";
        const [op, x, y, u, w, width] = row;
        if (op >= 3)
            return (
                names[op] + " at " + round(x) + ", " + round(y) + (op === 4 ? " · " + notes[width] : "")
            );
        const [length, ratio, angle, miss] = lab.metrics(row);
        const bearing = angle < 0 ? "undefined" : round(angle) + "°";
        return op === 1
            ? round(length) +
                  " × " +
                  round(width) +
                  " px  /  " +
                  round(ratio) +
                  "\nOrientation " +
                  bearing
            : "Axis " + bearing + " · Center offset " + round(miss) + " px";
    }
    function paint(c, slide, preview = null, wire = false) {
        if (photoFor(slide)) paintPhoto(c, photoImages[slide - 13]);
        else c.drawImage(image(slide - 1), 0, 0, 600, 600);
        const lines = [];
        function line(x, y, u, w) {
            c.beginPath();
            c.moveTo(x, y);
            c.lineTo(u, w);
            c.stroke();
        }
        function mark(row, reference = false) {
            const [op, x, y, u, w, width] = row;
            if (op > 4) return;
            c.save();
            c.lineWidth = 2.5;
            c.strokeStyle = reference ? "#197fb1" : "#008278";
            if (reference) c.setLineDash([7, 5]);
            if (op === 1) {
                const len = Math.hypot(u - x, w - y);
                c.translate((x + u) / 2, (y + w) / 2);
                c.rotate(Math.atan2(w - y, u - x));
                c.beginPath();
                c.ellipse(0, 0, len / 2, width / 2, 0, 0, Math.PI * 2);
                c.stroke();
                line(-len / 2, 0, len / 2, 0);
                line(0, -width / 2, 0, width / 2);
            } else if (op === 2 && Math.hypot(u - x, w - y) > 0) {
                const endpoints = lab.extend(row),
                    bad = slide === 12 && lab.metrics(row)[3] > 3;
                if (bad) {
                    c.strokeStyle = "#dc730a";
                    c.setLineDash([9, 6]);
                }
                lines.push([...endpoints, bad]);
                if (!wire) line(...endpoints);
                line(x, y, u, w);
            } else if (op >= 3) {
                c.strokeStyle = op === 4 ? "#ce6205" : "#008278";
                c.beginPath();
                c.arc(x, y, op === 4 ? 36 : 17, 0, Math.PI * 2);
                c.stroke();
                line(x - 6, y, x + 6, y);
                line(x, y - 6, x, y + 6);
            }
            c.restore();
        }
        if (slide === 12) {
            c.save();
            c.strokeStyle = "#50615f";
            c.lineWidth = 2;
            line(290, 300, 310, 300);
            line(300, 290, 300, 310);
            c.restore();
        }
        const rows = lab.rows(slide);
        let n = 0;
        for (const row of rows) {
            if (row[0] === 1 && row !== rows.findLast((r) => r[0] === 1)) continue;
            if (row[0] === 2 && alternate && n++ % 2) continue;
            mark(row);
        }
        if (preview) mark(preview);
        if (lab.revealed(slide)) {
            if (slide <= 3) {
                const [r, d, angle] = [
                    [108, 108, -25],
                    [100, 200, 0],
                    [160, 48, 45],
                ][slide - 1];
                const x = r * Math.cos((angle * Math.PI) / 180),
                    y = r * Math.sin((angle * Math.PI) / 180);
                mark([1, 300 - x, 300 - y, 300 + x, 300 + y, d], true);
            }
            if (slide === 12)
                lab.references.forEach((row, i) => {
                    if (!alternate || i % 2 === 0) mark(row, true);
                });
        }
        return lines;
    }
    let bounds;
    function optics() {
        if (station !== "inspect") return;
        const w = view.clientWidth,
            h = view.clientHeight,
            d = Math.min(devicePixelRatio, 2);
        view.width = w * d;
        view.height = h * d;
        v.scale(d, d);
        const pair = other() && !overlay,
            side = Math.min(w / (pair ? 2 : 1), h) * 0.91,
            scale = (side * Number($("#zoom").value)) / 600;
        const constrain = (n, axis) =>
            Math.min(
                Math.max(0, (600 * scale - axis) / 2),
                Math.max(-Math.max(0, (600 * scale - axis) / 2), n),
            );
        pan = [constrain(pan[0], pair ? w / 2 : w), constrain(pan[1], h)];
        $("#fit").textContent = Number($("#zoom").value).toFixed(1) + "×  ·  Reset";
        const x = w / (pair ? 4 : 2) - scale * 300 + pan[0],
            y = h / 2 - scale * 300 + pan[1];
        bounds = { x, y, scale };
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
        document.body.dataset.station = station;
        const i = id(),
            [name, q, key] = studies[i - 1],
            revealed = lab.revealed(i);
        $("#tray").hidden = station !== "drawer";
        $("#back").hidden = station === "bench";
        $("#wallTools").hidden = station !== "wall";
        $("#study").hidden = station !== "inspect";
        for (const el of document.querySelectorAll("header,footer,#room,#shade"))
            el.hidden = station === "inspect";
        $("#inspect").textContent = "Inspect " + num(i);
        $("#task").textContent = num(i) + " · " + name + " — " + q;
        $("#choose").value = i;
        $("#compare").value = other();
        const photo = photoFor(i);
        $("#benchLabel").textContent = photo
            ? (i >= 18 ? "Miami · Pattern " : "Miami · Photo ") + num(i) + " / " + photo.title
            : "Miami · Synthetic training study";
        $("#counter").textContent = photo
            ? i >= 18
                ? "Pattern " + (i - 17) + " of 4 · 600 × 600 grid"
                : "Photograph " + (i - 12) + " of 5 · 600 × 600 grid"
            : "Synthetic study  /  " + num(i) + " of 12";
        credit($("#photoCredit"), photo);
        $("#reveal").hidden = $("#wallReveal").hidden = !!photo;
        $("#mode").value = photo
            ? i >= 18
                ? "Stain patterns"
                : "Photo archive"
            : $("#mode").selectedIndex >= 3
              ? "Guided shift"
              : $("#mode").value;
        $("#title").textContent = name;
        $("#question").textContent = q;
        $("#help").textContent = instructions[tool];
        $("#widthBox").hidden = tool !== 1;
        const prev = last(1);
        $("#width").max = prev ? lab.metrics(prev)[0] : 600;
        $("#width").value = prev ? prev[5] : Math.min(108, Number($("#width").max));
        $("#amount").textContent = $("#width").value;
        $("#readout").textContent = describe(read().findLast((r) => r[0] <= 4));
        $("#notes").value = note();
        $("#undo").disabled = !a[0];
        $("#redo").disabled = a[0] === a[1];
        $("#overlay").disabled = $("#swap").disabled = !other();
        $("#overlay").classList.toggle("on", overlay);
        $("#advance").hidden = !!photo || $("#mode").selectedIndex !== 0;
        $("#advance").textContent =
            i === 12 ? "File report" : i === 1 ? "Next · 08" : i === 8 ? "Next · 12" : "Continue";
        $("#reveal").textContent = $("#wallReveal").textContent = revealed ? "Hide reference" : "Reveal";
        $("#key").hidden = !revealed;
        $("#key").textContent = labels[lab.outcome(i)] + " · " + key;
        $("#wallFlag").classList.toggle("on", flag);
        $("#alternate").classList.toggle("on", alternate);
        for (const b of document.querySelectorAll("[data-tool]"))
            b.classList.toggle("on", Number(b.dataset.tool) === tool);
        for (const b of document.querySelectorAll("#slides button,#photos button,#patterns button"))
            b.classList.toggle("on", Number(b.value) === i);
        for (const option of $("#compare").options) option.disabled = Number(option.value) === i;
        if (room) {
            $("#status").textContent =
                station === "clasp"
                    ? "Private collection · Six unlisted slides"
                    : station === "coffee"
                      ? "Saturday shift · One last doughnut"
                      : station === "wall"
                        ? flag
                            ? "Pick a mark on the wall"
                            : revealed
                              ? key
                              : "Orbit the card · Trace axes in Inspect · Select Flag mark to pin a point"
                        : station === "drawer"
                          ? "Choose a glass carrier or select a numbered slide"
                          : "Drag to orbit · Pinch or scroll to zoom";
            room.threads(paint(ctx, i, null, station === "wall"));
            room.refresh();
        }
        optics();
        draw();
        save();
    }
    function edit(...args) {
        try {
            lab.edit(...args);
            if (other() === id()) lab.select(id());
            update();
            return true;
        } catch (error) {
            alertUser(error.message);
            optics();
            return false;
        }
    }
    function select(i, compare = other()) {
        if (i !== id()) {
            tool = lab.tool(i);
            draw(1250);
        }
        lab.select(i, compare);
        drag = cursor = null;
        pan = [0, 0];
        alternate = flag = false;
        if (!other()) overlay = false;
        update();
    }
    function go(name) {
        $("#tip").hidden = true;
        if (name.startsWith("case:")) {
            const [, index, n] = name.split(":");
            return openCase(+index, +n);
        }
        if (name === "lens") {
            openLens(id());
            return;
        }
        if (name === "spill") {
            spill($("#film"), lab.flow, reduced.checked);
            return;
        }
        if (name === "sheet") {
            report(true);
            return;
        }
        if (name === "lamp") {
            alertUser(room.switchLight() ? "Night shift · 11:47 PM" : "Day shift · 6:12 AM");
            draw();
            return;
        }
        if ((name === "clasp" || name === "coffee") && station === name) name = "bench";
        if (name === "report") {
            report();
            return;
        }
        if (name.startsWith("slide")) {
            select(Number(name.slice(5)));
            name = "bench";
        }
        if (name === "wall" && !room) {
            name = "inspect";
            tool = 2;
        }
        station = name;
        flag = false;
        drag = cursor = null;
        room?.view(name);
        update();
        draw(850);
    }
    function reveal() {
        if (!lab.revealed(id()) && $("#mode").selectedIndex === 2 && !lab.outcome(id())) {
            alertUser("Commit a mark before revealing the reference.");
            return;
        }
        edit(lab.revealed(id()) ? 8 : 6);
    }
    $("#compare").add(new Option("Compare…", 0));
    studies.forEach(([name], i) => {
        const n = i + 1,
            b = document.createElement("button");
        b.value = n;
        b.title = name;
        b.innerHTML = '<img alt="" src="' + images[i].toDataURL() + '">' + num(n);
        b.onclick = () => {
            select(n);
            go("bench");
        };
        $(n >= 18 ? "#patterns" : photoFor(n) ? "#photos" : "#slides").append(b);
        $("#choose").add(new Option(num(n) + " · " + name, n));
        $("#compare").add(new Option(num(n) + " · " + name, n));
    });
    document.querySelectorAll("[data-go]").forEach((b) => (b.onclick = () => go(b.dataset.go)));
    document.querySelectorAll("[data-tool]").forEach(
        (b) =>
            (b.onclick = () => {
                tool = Number(b.dataset.tool);
                drag = null;
                update();
            }),
    );
    $("#choose").onchange = (e) => select(Number(e.target.value));
    $("#prev").onclick = () =>
        select(id() === 18 ? 21 : id() > 12 ? (id() === 13 ? 17 : id() - 1) : ((id() + 10) % 12) + 1);
    $("#next").onclick = () => select(lab.next(id(), 0));
    $("#advance").onclick = () => (lab.next(id(), 1) ? select(lab.next(id(), 1)) : report());
    $("#compare").onchange = (e) => select(id(), Number(e.target.value));
    $("#swap").onclick = () => select(other(), id());
    $("#overlay").onclick = () => {
        overlay = !overlay;
        update();
    };
    $("#undo").onclick = () => edit(9);
    $("#redo").onclick = () => edit(10);
    $("#clear").onclick = () => edit(5);
    $("#reveal").onclick = $("#wallReveal").onclick = reveal;
    $("#alternate").onclick = () => {
        alternate = !alternate;
        update();
    };
    $("#wallFlag").onclick = () => {
        flag = !flag;
        update();
    };
    $("#width").oninput = (e) => {
        const prev = last(1);
        $("#amount").textContent = e.target.value;
        if (prev) {
            drag = [...prev.slice(0, 5), Number(e.target.value)];
            optics();
        }
    };
    $("#width").onchange = () => {
        if (drag) {
            const row = drag;
            drag = null;
            if (!edit(...row)) update();
        }
    };
    $("#fit").onclick = () => {
        $("#zoom").value = 1;
        $("#zoom").oninput();
    };
    $("#zoom").oninput = () => {
        pan = [0, 0];
        optics();
    };
    $("#notes").onchange = (e) => {
        notes.push(e.target.value);
        edit(7, 0, 0, 0, 0, notes.length - 1);
    };
    $("#mode").onchange = () => {
        if ($("#mode").selectedIndex === 4) return select(18, 0);
        if ($("#mode").selectedIndex === 3) {
            select(15, 0);
            return;
        }
        if (photoFor(id())) select(1, 0);
        if ($("#mode").selectedIndex === 2) {
            const current = id(),
                comparison = other();
            for (let n = 1; n <= 12; n++)
                if (lab.revealed(n)) {
                    lab.select(n);
                    lab.edit(8);
                }
            lab.select(current, comparison);
        }
        update();
    };
    $("#reset").onclick = () => go("bench");
    $("#settings").onclick = () => $("#options").showModal();
    reduced.onchange = () => {
        save();
        draw();
    };
    document
        .querySelectorAll("[data-close]")
        .forEach((b) => (b.onclick = () => b.closest("dialog").close()));
    let down = null,
        moved = false,
        hover;
    gestures(stage, {
        start(e) {
            down = [e.clientX, e.clientY];
            moved = false;
            stage.setPointerCapture(e.pointerId);
            $("#tip").hidden = true;
        },
        move(e) {
            if (!room) return;
            const x = e.clientX,
                y = e.clientY;
            if (down) {
                const dx = x - down[0],
                    dy = y - down[1];
                if (moved || Math.hypot(dx, dy) > 3) {
                    moved = true;
                    room.orbit(-dx * 0.004, dy * 0.004, 1);
                    down = [x, y];
                    draw();
                }
                return;
            }
        },
        pinch(a, b) {
            room?.orbit((a.x - b.x) * 0.002, (b.y - a.y) * 0.002, a.d / b.d);
            draw();
        },
        hover(e) {
            const x = e.clientX,
                y = e.clientY;
            if (!room || hover || station === "wall") return;
            hover = requestAnimationFrame(() => {
                hover = 0;
                const pick = room.pick(x, y),
                    tip = $("#tip");
                tip.hidden = typeof pick !== "string" || !!down;
                stage.style.cursor = tip.hidden ? "grab" : "pointer";
                if (tip.hidden) return;
                tip.textContent = pick.startsWith("case:")
                    ? "Open case file"
                    : pick.startsWith("slide")
                      ? "Load " + num(pick.slice(5))
                      : {
                            inspect: "Inspect specimen",
                            drawer: "Slide archive",
                            wall: "Thread wall",
                            report: "File report",
                            clasp: "Brass latch",
                            coffee: "Coffee break",
                            lamp: "Desk lamp",
                            sheet: "Folded report",
                            lens: "Eyepiece",
                            spill: "Sample vial",
                        }[pick];
                tip.style.left = Math.min(innerWidth - 145, x + 14) + "px";
                tip.style.top = y + 16 + "px";
            });
        },
        cancel() {
            down = null;
            moved = true;
        },
        end(e) {
            down = null;
            if (moved || !room) return;
            const hit = room.pick(e.clientX, e.clientY);
            if (typeof hit === "string") go(hit);
            else if (flag && hit) {
                flag = false;
                edit(3, ...hit);
            }
        },
    });
    stage.onwheel = (e) => {
        e.preventDefault();
        room?.orbit(0, 0, Math.exp(e.deltaY * 0.001));
        draw();
    };
    const limit = (x) => Math.max(0, Math.min(600, x));
    function point(e) {
        const b = view.getBoundingClientRect();
        return [
            (e.clientX - b.left - bounds.x) / bounds.scale,
            (e.clientY - b.top - bounds.y) / bounds.scale,
        ];
    }
    function begin([x, y]) {
        if (tool === 4) {
            const reason = prompt(
                "Why exclude this area?",
                { 8: "Overlapping boundaries", 9: "Clipped by frame", 10: "Irregular streaks" }[id()] ||
                    "",
            );
            if (reason?.trim()) {
                notes.push(reason.trim().slice(0, 1600));
                edit(4, x, y, 0, 0, notes.length - 1);
            }
            return;
        }
        if (tool === 3) {
            edit(3, x, y);
            return;
        }
        drag = [tool, x, y, x, y, 0];
    }
    function move([x, y]) {
        if (!drag) return;
        drag[3] = x;
        drag[4] = y;
        drag[5] =
            tool === 1 ? Math.min(Math.hypot(x - drag[1], y - drag[2]), Number($("#width").value)) : 0;
        $("#readout").textContent = describe(drag);
        optics();
    }
    function finish(pt) {
        if (drag) {
            move(pt);
            const row = drag;
            drag = null;
            if (!edit(...row)) update();
        }
    }
    let panning, pending;
    gestures(view, {
        start(e) {
            cursor = null;
            if (e.shiftKey || e.button === 1) {
                panning = [e.clientX - pan[0], e.clientY - pan[1]];
                return;
            }
            const pt = point(e);
            if (pt.some((n) => n < 0 || n > 600)) {
                pending = null;
                return;
            }
            if (tool >= 3) pending = pt;
            else begin(pt);
        },
        move(e) {
            if (panning) {
                pan = [e.clientX - panning[0], e.clientY - panning[1]];
                optics();
            } else if (drag) move(point(e).map(limit));
        },
        end(e) {
            panning = null;
            if (pending) {
                const pt = pending;
                pending = null;
                begin(pt);
            } else if (drag) finish(point(e));
        },
        cancel() {
            drag = pending = panning = null;
            $("#readout").textContent = describe(read().findLast((r) => r[0] <= 4));
            optics();
        },
        pinch(a, b) {
            const box = view.getBoundingClientRect(),
                zoom = $("#zoom");
            const prior = Number(zoom.value);
            zoom.value = (prior * b.d) / a.d;
            const ratio = Number(zoom.value) / prior;
            const pane = other() && !overlay ? box.width / 2 : box.width;
            const centerX = box.left + pane * (a.x - box.left > pane ? 1.5 : 0.5);
            pan = [
                pan[0] * ratio + (a.x - centerX) * (1 - ratio) + b.x - a.x,
                pan[1] * ratio + (a.y - box.top - box.height / 2) * (1 - ratio) + b.y - a.y,
            ];
            optics();
        },
    });
    view.onkeydown = (e) => {
        const arrows = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] };
        if (!arrows[e.key] && e.key !== "Enter") return;
        e.preventDefault();
        cursor ??= [300, 300];
        if (e.key === "Enter") {
            if (drag) finish(cursor);
            else begin(cursor);
        } else {
            cursor = cursor.map((x, i) => limit(x + arrows[e.key][i] * (e.shiftKey ? 10 : 1)));
            move(cursor);
        }
        optics();
    };
    document.onkeydown = (e) => {
        if (e.key === "Escape" && !$("#film").hidden) {
            $("#film").onpointerdown?.();
            return;
        }
        if ($("dialog[open]")) return;
        if (station !== "inspect" && e.target === document.body && room) {
            const move = {
                ArrowLeft: [-0.07, 0, 1],
                ArrowRight: [0.07, 0, 1],
                ArrowUp: [0, 0.07, 1],
                ArrowDown: [0, -0.07, 1],
                "+": [0, 0, 0.9],
                "-": [0, 0, 1.1],
            }[e.key];
            if (move) {
                e.preventDefault();
                room.orbit(...move);
                draw();
                return;
            }
        }
        if (e.key !== "Escape") return;
        if (drag) {
            drag = null;
            update();
        } else go("bench");
    };
    function result() {
        const rows = read()
            .filter((r) => r[0] <= 4)
            .filter((r, i, all) => r[0] !== 1 || i === all.findLastIndex((mark) => mark[0] === 1));
        return {
            label:
                id() >= 18
                    ? "AI-generated training reconstruction"
                    : photoFor(id())
                      ? "Photographic reference"
                      : "Synthetic training study",
            source: photoFor(id()),
            trainingCase: fileFor(id()),
            slide: id(),
            name: studies[id() - 1][0],
            dimensions: [600, 600],
            units: photoFor(id()) ? "600 × 600 display grid pixels" : "source pixels",
            annotations: rows.map((r) => ({
                type: names[r[0]],
                start: r.slice(1, 3),
                ...(r[0] <= 2 ? { end: r.slice(3, 5), width: r[5] } : {}),
                observation: describe(r),
            })),
            note: note(),
            reference: lab.revealed(id()) ? studies[id() - 1][2] : null,
            status: lab.revealed(id())
                ? labels[lab.outcome(id())]
                : rows.length
                  ? "Recorded"
                  : "Pending",
            study: snapshot(),
        };
    }
    function report(paper = false) {
        const r = result(),
            proof = document.createElement("canvas");
        proof.width = proof.height = 1200;
        const c = proof.getContext("2d");
        c.scale(2, 2);
        const prev = alternate;
        alternate = false;
        paint(c, id());
        alternate = prev;
        $("#proof").src = proof.toDataURL();
        const file = r.trainingCase;
        $("#heading").textContent = "Blood report · Laboratory examination";
        $("#reportType").textContent = r.label;
        $("#report").classList.toggle("paper", paper);
        const fields = {
            "Case no.": file ? "HC " + file.number : "Reference only",
            "Exhibit ID": num(id()),
            "Requesting unit": "Homicide / 04",
            Victim: file?.name ?? "Unassigned",
            Scene: file?.scene ?? "Reference library",
            "Scene log": file ? file.date + " " + file.time : "N/A",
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
        $("#method").textContent =
            (r.source?.description ?? "") +
            " Visual inspection on a 600 × 600 grid. Measurements are in " +
            r.units.replace("600 × 600 ", "") +
            ".";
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
        go("bench");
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
            tool = lab.tool(id());
            locked = false;
            $("#options").close();
            go("bench");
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
        select(1);
        go("bench");
    };
    window.onresize = () => {
        optics();
        draw();
    };
    tool = lab.tool(id());
    $("#loading").hidden = true;
    update();
}
start().catch((error) => {
    console.error(error);
    $("#loading").textContent = "Unable to load the laboratory. Open the built Laboratory.html file.";
});
