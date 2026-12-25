import { readFileSync } from "node:fs";
import test from "node:test";
import assert from "node:assert/strict";
import { emitModules, generatedModule, verifyPackages } from "./tools/generate.mjs";
verifyPackages();
const { laboratory } = await generatedModule(emitModules(), "core.js");
// Direct probes for isolated native exports. No diagnostic wrappers or
// reference tables are instantiated by the shipping browser.
function probes(
    api,
    {
        e,
        p,
        size,
        scope,
        stations,
        roomPtr,
        layout,
        synopsis,
        offsets,
        simulation,
        utf8,
        decode,
        grid,
        gridSize,
        surface,
    },
) {
    const { a, text } = api;
    const contact = layout;
    const pixels = surface;
    function liquid(aspect, seed = Math.floor(Math.random() * 2147483646)) {
        const width = e.lab_film_start(grid, gridSize, aspect, seed),
            height = 112;
        const data = new Uint8Array(e.memory.buffer, pixels, width * height);
        return {
            width,
            height,
            advance(t) {
                e.lab_film_frame(grid, gridSize, pixels, data.length, width, t);
                return data;
            },
        };
    }
    api.liquid = liquid;
    const last = (id, kind) => e.lab_last(p, size, id, kind);
    function edit(op, x = 0, y = 0, u = 0, v = 0, w = 0) {
        const code = e.lab_edit(p, size, op, x, y, u, v, w);
        if (code) throw Error(text(7, code));
    }
    function rows(id, mode = 0) {
        const n = e.lab_records(p, size, offsets, 4096, id, mode);
        return Array.from(new Uint32Array(e.memory.buffer, offsets, n), (index) =>
            mode === 2
                ? { sequence: 1 + (index - 4) / 7, slide: a[index], row: a.slice(index + 1, index + 7) }
                : Array.from(a.slice(index + 1, index + 7)),
        );
    }
    function summary(id, mode = 0) {
        e.lab_summary(p, size, synopsis, 14, id, mode);
        const keys =
            "group number count selected revealed score status note mark max width undo redo file".split(
                " ",
            );
        const values = new Float64Array(e.memory.buffer, synopsis, 14);
        const result = Object.fromEntries(keys.map((key, i) => [key, values[i]]));
        const k = result.mark;
        result.mark = k ? a.slice(k + 1, k + 7) : null;
        return result;
    }
    const metrics = ([op, ...points]) => [0, 1, 2, 3].map((k) => e.lab_metric(k, ...points));
    const references = Array.from({ length: 12 }, (_, i) => [
        2,
        ...[0, 1, 2, 3].map((k) => e.lab_ref(i, k)),
        0,
    ]);

    Object.assign(api, {
        edit,
        metrics,
        references,
        rows,
        summary,
        describe: (row, sequence = 0, id = 0) =>
            decode(e.lab_describe(utf8, 2048, sequence, id, ...(row ?? [0, 0, 0, 0, 0, 0]))),
        prev: e.lab_prev,
        caseId: e.lab_case,
        review: (id) => decode(e.lab_review(p, size, id, utf8, 2048)),
        revealAction: (challenge) => e.lab_reveal(p, size, +challenge),
        mode: (m) => e.lab_mode(p, size, m),
        pose: e.lab_pose,
        flow: e.lab_flow,
        next: e.lab_next,
        tool: e.lab_tool,
        extend: ([, x, y, u, v]) => [0, 1, 2, 3].map((k) => e.lab_clip(k, x, y, u, v)),
        revealed: (id) => a[last(id, 6) + 1] === 6 && last(id, 6) > 0,
        outcome: (id) => e.lab_outcome(p, size, id),
    });
    Object.assign(api.touch, {
        pair(x, y, u, v) {
            e.lab_pair(contact, 3, x, y, u, v);
            const [cx, cy, d] = new Float64Array(e.memory.buffer, contact, 3);
            return { x: cx, y: cy, d };
        },
        pan: e.lab_pan,
        preview: e.lab_preview,
        optics: (w, h, pair, zoom, pan) => {
            e.lab_optics(scope, 8, w, h, +pair, zoom, ...pan);
            return new Float64Array(e.memory.buffer, scope, 8);
        },
        point: (x, y, limit) => {
            e.lab_point(scope, 8, x, y, +limit);
            return Array.from(new Float64Array(e.memory.buffer, scope + 48, 2));
        },
        pinch: (h, x, y, dx, dy, ratio) => {
            e.lab_pinch(scope, 8, h, x, y, dx, dy, ratio);
            return Array.from(new Float64Array(e.memory.buffer, scope + 24, 2));
        },
    });
    Object.assign(api.controls, {
        visit: (name, graphics) => stations[e.lab_visit(scope, 32, stations.indexOf(name), +graphics)],
    });
    Object.assign(api.room, {
        visible: (i) => !!e.lab_visible(roomPtr, 432, i),
        board(right) {
            e.lab_board(layout, 256, +right);
            return new Float64Array(e.memory.buffer, layout, 256);
        },
        orbit: (x, y, z) => e.lab_orbit(roomPtr, 432, x, y, z),
    });
    Object.assign(api.trial, {
        text: (field) => decode(e.lab_trial_text(simulation, 192, utf8, 2048, field)),
    });
}
const lab = () => laboratory(readFileSync("lab.wasm"), probes);
test("calipers, edges, circle and center distances", () => {
    const l = lab();
    assert.throws(() => l.edit(1, 0, 0, 0, 0, 1));
    assert.throws(() => l.edit(1, 0, 0, 200, 0, 10));
    assert.throws(() => l.edit(1, 20, 20, 30, 20, 11));
    assert.deepEqual(l.metrics([1, 200, 300, 400, 300, 200]), [200, 1, -1, 0]);
    assert.equal(l.metrics([1, 192, 300, 408, 300, 108])[1], 0.5);
    assert.deepEqual(
        l.references.map((r) => l.metrics(r)[3] > 3),
        Array.from({ length: 12 }, (_, i) => i === 7),
    );
    l.select(12);
    l.edit(3, 130, 202);
    assert.equal(l.outcome(12), 2);
});
test("undo across stations, branch, save, restore and rollback", () => {
    const l = lab();
    l.edit(6);
    l.select(8);
    l.edit(4, 10, 10, 0, 0, 1);
    assert.equal(l.outcome(8), 4);
    l.edit(5);
    assert.equal(l.rows(8).length, 0);
    l.select(2);
    l.edit(9);
    assert.equal(l.a[2], 8);
    assert.equal(l.rows(8).length, 1);
    l.edit(10);
    l.edit(9);
    l.edit(3, 10, 20);
    l.edit(10);
    const data = l.snapshot(),
        other = lab();
    other.restore(data);
    assert.deepEqual(other.snapshot(), data);
    assert.ok(other.revealed(1));
    assert.throws(() => other.restore({ ...data, entries: [1, 1, 0, 0, 0, 0, 2] }));
    assert.deepEqual(other.snapshot(), data);
});
test("Blood clips oblique and vertical threads and sequences the guided shift", () => {
    const l = lab();
    assert.deepEqual(l.extend([2, 150, 200, 150, 400]), [150, 0, 150, 600]);
    assert.deepEqual(l.extend([2, 100, 100, 120, 120]), [0, 0, 600, 600]);
    assert.deepEqual(
        [1, 8, 12].map((i) => l.next(i, 1)),
        [8, 12, 0],
    );
    assert.deepEqual(
        [1, 8, 12].map((i) => l.tool(i)),
        [1, 4, 2],
    );
    assert.equal(l.pose(0.5, 1), 1);
});
test("Real plates support annotations without a synthetic grade. Flow clears at 3.8 seconds.", () => {
    const l = lab();
    for (let n = 13; n <= 21; n++) {
        l.select(n, 2);
        l.edit(3, 121, 85);
        assert.equal(l.outcome(n), 1);
    }
    assert.equal(l.next(21, 0), 18);
    assert.equal(l.next(17, 0), 13);
    const copy = lab();
    copy.restore(l.snapshot());
    assert.equal(copy.rows(21).length, 1);
    assert.equal(copy.rows(17).length, 1);
    assert.equal(l.flow(0, 0), 0);
    assert.equal(l.flow(1.5, 0), 1);
    assert.equal(l.flow(2, 1), 0);
    assert.ok(l.flow(3.8, 1) > 0.9999);
});

test("Spill streams merge into a full film and drain in both orientations", () => {
    const { liquid } = lab();
    for (const aspect of [390 / 844, 844 / 390]) {
        const film = liquid(aspect, 39314);
        const coverage = (t) => {
            const pixels = film.advance(t);
            return pixels.filter((x) => x > 15).length / pixels.length;
        };
        assert.equal(coverage(0), 0);
        const lead = coverage(0.65);
        assert.ok(lead > 0.15 && lead < 0.91);
        assert.ok(coverage(1.65) > 0.99);
        const retreat = coverage(2.85);
        assert.ok(retreat > 0.05 && retreat < 0.95);
        assert.equal(coverage(3.8), 0);
    }
});
test("Blood frames both boards, resets stations, and animates slide exchange", () => {
    const { room: r } = lab(),
        s = r.state;
    assert.equal(r.light(), true);
    assert.equal(r.light(), false);
    r.orbit(-4, 0, 1);
    r.frame(100, 2, 18, false);
    assert.equal(s[4], 4.62);
    r.orbit(4, 0, 1);
    r.frame(300, 2, 19, false);
    assert.equal(s[4], -4.62);
    assert.equal(s[21], 18);
    assert.equal(s[23], 1);
    r.station("bench");
    r.frame(1600, 2, 19, false);
    assert.equal(s[23], 0);
    assert.equal(s[4], 0);
    r.station("clasp");
    r.frame(1601, 2, 21, true);
    assert.equal(s[30], 1);
    assert.equal(s[23], 0);
});
test("Paired inspection keeps touch coordinates and calibrated aspect", () => {
    const { touch } = lab();
    assert.deepEqual(touch.pair(0, 0, 6, 8), { x: 3, y: 4, d: 10 });
    touch.optics(800, 400, true, 1, [0, 0]);
    assert.deepEqual(touch.point(200, 200, false), [300, 300]);
    assert.deepEqual(touch.pinch(400, 620, 230, 2, 3, 2), [-18, -27]);
    assert.equal(touch.preview(1, 10, 10, 13, 14, 9), 5);
});
test("Case chronology survives a clear, filters unrelated exhibits, honors undo and persists", () => {
    const l = lab();
    l.select(20);
    l.edit(3, 20, 70);
    l.edit(5);
    l.select(18);
    l.edit(3, 40, 90);
    l.select(21);
    l.edit(7, 0, 0, 0, 0, 1);
    assert.equal(l.exhibit(3, 3), 21);
    assert.equal(l.exhibit(1, 3), 0);
    assert.equal(l.caseId(15), 0);
    assert.deepEqual(
        l.rows(20, 2).map((e) => e.sequence),
        [1, 2, 4],
    );
    assert.equal(l.rows(20).length, 0);
    const save = { ...l.snapshot(), notes: ["", "test"] };
    l.edit(9);
    assert.equal(l.rows(21, 2).length, 2);
    assert.throws(() => l.restore({ ...save, notes: [""] }));
    assert.equal(l.rows(21, 2).length, 2);
    l.restore(save);
    assert.equal(l.summary(21).note, 1);
    assert.equal(l.summary(21).selected, 4);
    assert.equal(l.rows(21, 2).length, 3);
});
test("Blood selects report rows and handles challenge transitions atomically", () => {
    const l = lab();
    l.edit(1, 10, 10, 40, 10, 3);
    l.edit(1, 10, 10, 50, 10, 4);
    assert.equal(l.rows(1, 1).length, 1);
    assert.equal(l.summary(1).max, 40);
    l.edit(6);
    l.select(2);
    l.edit(6);
    assert.equal(l.mode(2), 2);
    assert.equal(l.revealed(1), false);
    assert.equal(l.revealed(2), false);
    assert.equal(l.revealAction(true), 0);
    assert.equal(l.prev(18), 21);
    l.select(1);
    l.edit(6);
    for (let i = l.a[0]; i < 4096; i++) l.edit(3, 10, 11);
    assert.equal(l.mode(2), 0);
    assert.equal(l.revealed(1), true);
});
test("Blood supplies a complete acyclic room graph and all animated handles", () => {
    const model = lab().room.model();
    const handles = new Set(),
        actions = new Set();
    assert.ok(model.length > 800 * 16);
    for (let i = 16; i < model.length; i += 16) {
        const record = model.subarray(i, i + 16);
        assert.ok(record.every(Number.isFinite));
        assert.ok(record[1] >= 0 && record[1] < i / 16);
        assert.ok(record[0] >= 0 && record[0] <= 10);
        assert.ok(record[2] >= 0 && record[2] < 96);
        if (record[14]) {
            assert.ok(!handles.has(record[14]));
            handles.add(record[14]);
        }
        actions.add(record[13]);
    }
    for (let id = 1; id <= 17; id++) assert.ok(handles.has(id));
    for (let id = 1; id <= 10; id++) assert.ok(actions.has(id));
    for (let id = 32; id < 44; id++) assert.ok(handles.has(id) && actions.has(id));
});
test("The Blood catalog and report writer preserve UTF-8, units, bearings and case labels", () => {
    const l = lab();
    assert.ok(l.studies.every(([name, prompt]) => name && prompt));
    assert.equal(l.files[0].name, "Elena Ríos");
    assert.equal(l.text(4, 21, 2), "HC 06-04316");
    assert.equal(l.text(4, 15, 2), "Reference only");
    assert.equal(l.text(4, 13, 7), "P1");
    assert.equal(l.describe([3, 1.5, 20.158, 0, 0, 0], 9, 18), "#9 · S1 · Flag at 1.5, 20.16");
    assert.equal(l.describe([1, 10, 10, 50, 10, 20]), "40 × 20 px  /  0.5\nOrientation 0°");
});
test("Blood projects wall links and shares annotation geometry between report and viewer", () => {
    const l = lab();
    for (const right of [true, false]) {
        const board = l.room.board(right);
        assert.equal(board[0], 13);
        assert.equal(board[1], 15);
        assert.ok(board.slice(180, 210).every((pin) => pin >= 1 && pin <= 13));
    }
    l.select(12);
    l.edit(6);
    assert.equal(l.drawing(12, false)[0], 26);
    assert.equal(l.drawing(12, true)[0], 14);
    l.select(1);
    l.edit(1, 20, 30, 50, 30, 20);
    assert.deepEqual([...l.drawing(1, false).slice(1, 8)], [2, 0, 35, 30, 15, 10, 0]);
    assert.equal(l.drawing(1, false, [3, 80, 80, 0, 0, 0])[0], 6);
    assert.equal(l.rows(1).length, 1);
});
test("Seeded reconstruction uses actual landing order, stable hit targets and replayable answers", () => {
    const l = lab(),
        t = l.trial,
        s = t.state;
    t.command(0, 1719);
    for (let round = 0; round < 12; round++) {
        const paths = Array.from({ length: 6 }, (_, i) => s.subarray(32 + i * 16, 48 + i * 16));
        const duration = paths.map((row) => row[6]);
        const expected =
            [
                paths.findIndex((row) => row[0] > 0),
                duration.indexOf(Math.min(...duration)),
                duration.indexOf(Math.max(...duration)),
            ][round % 3] + 1;
        assert.equal(s[12], expected);
        assert.ok(t.draw(350, 300, 0).every(Number.isFinite));
        const winner = paths[expected - 1];
        assert.ok(Math.abs(winner[0] + winner[3] * winner[6] - winner[7]) < 1e-6);
        assert.ok(Math.abs(winner[1] + winner[4] * winner[6] - 3.2 * winner[6] ** 2) < 1e-6);
        t.command(3, winner[12], winner[13]);
        assert.equal(s[2], expected);
        t.command(5);
        t.command(5);
        assert.equal(s[4], round + 1);
        assert.match(t.text(2), /Correct/);
        const saved = l.snapshot();
        t.command(6);
        l.restore(saved);
        assert.equal(s[12], expected);
        assert.equal(s[3], 1);
        assert.throws(() => l.restore({ ...saved, reconstruction: [0] }));
        assert.deepEqual(l.snapshot(), saved);
        t.command(6);
    }
});
test("Blood inspector coordinates keyboard, canceled taps and wall flags", () => {
    const l = lab(),
        u = l.controls;
    l.select(1);
    u.input(0, 1);
    u.input(1, 1);
    assert.match(u.label(3), /01/);
    u.input(7, 4, 1, 5);
    u.input(7, 1, 10, 5);
    assert.equal(u.input(7, 4, 1, 5), 2);
    assert.deepEqual([...u.state.slice(10, 16)], [1, 300, 300, 310, 300, 5]);
    l.edit(...u.state.slice(10, 16));
    u.input(8, 0, 0, 3);
    assert.equal(u.drag[5], 3);
    assert.equal(u.input(9), 2);
    l.touch.optics(600, 600, false, 1, [0, 0]);
    u.input(1, 3);
    u.input(2, 300, 300);
    u.input(6);
    assert.equal(u.input(5, 310, 310), 1);
    assert.equal(u.visit("wall", false), "inspect");
    assert.equal(u.visit("wall", true), "wall");
    l.room.station("wall");
    assert.equal(l.room.visible(7), false);
    u.input(13);
    assert.equal(u.input(14, 41, 80), 2);
    assert.deepEqual([...u.state.slice(10, 16)], [3, 41, 80, 0, 0, 0]);
    assert.equal(u.flag, false);
    assert.equal(u.visit("coffee", true), "coffee");
    assert.equal(u.visit("coffee", true), "bench");
});
test("Case review counts only active report marks across linked plates", () => {
    const l = lab();
    assert.equal(l.companion(19), 0);
    assert.equal(l.companion(20), 21);
    assert.equal(l.companion(21), 20);
    l.select(20);
    l.edit(1, 20, 20, 30, 20, 5);
    l.edit(1, 20, 20, 30, 20, 6);
    l.select(21);
    l.edit(4, 10, 10, 0, 0, 1);
    assert.equal(l.review(21), "S3 · 1 mark  /  S4 · 0 marks, 1 exclusion");
    l.edit(5);
    assert.equal(l.review(20), "S3 · 1 mark  /  S4 · 0 marks");
    l.edit(9);
    assert.match(l.review(20), /1 exclusion/);
    assert.equal(l.review(12), "");
});
test("Board materials, textures and typesetting use stable native records", () => {
    const { room } = lab();
    const model = room.model();
    assert.ok(model.length > 1024 * 16);
    for (let i = 16; i < model.length; i += 16) {
        const [kind, , mat] = model.subarray(i);
        if (kind && kind <= 6) assert.ok(room.surfaces[mat * 9] > 0);
    }
    assert.deepEqual([...room.inscription(90)].at(-1).at(-1), "S3 / Drip trail");
    assert.equal([...room.inscription(52)].at(-1).at(-1), "08:42  /  06 OCT");
    const cork = room.pixels(23, 1024, 512);
    assert.equal(cork[3], 255);
    assert.equal(cork[0] - cork[1], 35);
    assert.equal(room.pixels(34, 128, 128)[3], 0);
});
test("Station controls use the same native commands for ray hits and keyboard controls", () => {
    const { a, controls: u, room: r, touch: t } = lab();
    u.input(0, 1);
    assert.equal(u.command(5, 0, false), 2);
    assert.equal(u.station, "inspect");
    assert.equal(u.command(67, 0, true), 0);
    assert.equal(u.command(75, 0, true), 10);
    assert.deepEqual([...u.state.slice(26, 28)], [2, 3]);
    assert.equal(u.command(33, 0, true), 2);
    assert.equal(a[2], 2);
    u.command(28, 3, true);
    u.command(19, 0, true);
    assert.deepEqual([...a.slice(2, 4)], [3, 2]);
    assert.equal(u.command(29, 5, true), 9);
    r.navigate(0, 40, 60);
    assert.equal(r.navigate(1, 42, 61), 0);
    assert.equal(r.navigate(2, 42, 61), 2);
    r.navigate(0, 40, 60);
    assert.equal(r.navigate(1, 60, 60), 1);
    assert.equal(r.navigate(2, 60, 60), 0);
    const zoom = t.photo();
    zoom(0, 400, 400, 4, 0, 0, 0, 0, 1);
    assert.deepEqual([...zoom(3, 400, 400, 4, 10, 20, 10, 20, 2)], [-10, -20, 2]);
    assert.equal(t.micro(15, -1), 17);
});
test("Blood catalog retains credits and preserves photographic aspect ratios", () => {
    const l = lab();
    assert.deepEqual(
        l.photos.filter((p) => p.file).map((p) => p.file),
        ["drops", "glass", "smear", "cells", "dye"],
    );
    assert.match(l.photos[2].url, /Normal_Adult_Blood_Smear.JPG$/);
    assert.match(l.photos[4].terms, /#Licensing$/);
    assert.equal(l.photos[6].author, "Laboratory");
    assert.deepEqual([...l.crop(0, 0, 400, 300)], [0, 0, 400, 300, 0, 75, 600, 450]);
    assert.deepEqual([...l.crop(2, 5, 1536, 1024)], [1028, 516, 504, 504, 0, 0, 504, 504]);
});
test("Native display projects photo and challenge states and report fields", () => {
    const l = lab(),
        u = l.controls;
    l.select(18);
    u.input(0, 1);
    const table = (paper) =>
        Object.fromEntries(
            [...u.display(0, true, paper)].map(([key, kind, n, line]) => [
                key,
                kind === 0 || kind === 11 ? line : n,
            ]),
        );
    assert.equal(table(false)["#mode"], 4);
    assert.equal(table(true)["Exhibit ID"], "S1");
    assert.equal(table(true)["Case no."], "HC 06-04182");
    assert.equal(table(true)["Victim"], "Elena Ríos");
    u.command(29, 2, true);
    const items = [...u.display(2, true, false)];
    assert.ok(items.some(([key, kind, n]) => key === "#key" && kind === 1 && n === 1));
    assert.equal(u.command(24, 0, true), -5);
});
test("Native spill shading covers the glass, transmits light, and clears its last frame", () => {
    const l = lab();
    for (const aspect of [0.46, 2.18]) {
        const film = l.spill(aspect, 88);
        const coverage = (t) => {
            film.frame(t);
            let n = 0;
            for (let i = 3; i < film.data.length; i += 4) if (film.data[i] > 0) n++;
            return n / (film.width * film.height);
        };
        assert.equal(coverage(0), 0);
        const early = coverage(0.65);
        assert.ok(early > 0.2 && early < 0.85);
        assert.equal(coverage(1.8), 1);
        assert.ok(film.data[3] < 255 && film.data[3] > 100);
        assert.ok(film.data[0] > film.data[1]);
        assert.ok(coverage(3.1) < early);
        assert.equal(coverage(3.8), 0);
    }
});
test("Blood transforms the slide from rack to carrier and controls wall visibility", () => {
    const { room: r } = lab();
    r.model();
    const s = r.state;
    const position = (k) => [...s.slice(64 + 8 * k, 67 + 8 * k)];
    const visible = (k) => s[71 + 8 * k] === 1;
    r.frame(0, 1, 1, true);
    assert.ok(position(3).every((v, i) => Math.abs(v - [0, 0.104, 0.23][i]) < 1e-10));
    assert.ok(visible(24) && !visible(23) && !visible(32));
    r.frame(10, 1, 2, false);
    assert.ok(visible(23));
    r.frame(535, 1, 2, false);
    assert.ok(position(3)[0] < -1);
    r.station("wall");
    r.frame(1100, 1, 2, true);
    assert.ok(visible(19) && !visible(30) && !visible(3));
    assert.ok(Math.abs(r.thread([0, 300, 600, 300, false])[2] - 2.29) < 1e-8);
});
test("Two or more contacts cancel tools until every contact has lifted", () => {
    const { track, pair } = lab().touch.contacts();
    assert.equal(track(0, 19, 0, 0), 1);
    assert.equal(track(0, 27, 6, 8), 4);
    assert.equal(track(1, 27, 12, 16), 5);
    assert.deepEqual(pair(2), { x: 3, y: 4, d: 10 });
    assert.deepEqual(pair(5), { x: 6, y: 8, d: 20 });
    assert.equal(track(0, 28, 3, 4), 0);
    assert.equal(track(3, 19, 0, 0), 0);
    assert.equal(track(1, 27, 6, 8), 5);
    assert.deepEqual(pair(5), { x: 4.5, y: 6, d: 5 });
    assert.equal(track(2, 28, 3, 4), 0);
    assert.equal(track(1, 27, 0, 0), 0);
    assert.equal(track(2, 27, 0, 0), 0);
    assert.equal(track(0, 19, 0, 0), 1);
    assert.equal(track(2, 19, 0, 0), 3);
    assert.equal(track(3, 19, 0, 0), 0);
});
test("Pane clips, overlaid labels, pointer projection and zoom bounds", () => {
    const l = lab(),
        u = l.controls;
    l.select(1, 2);
    u.input(0, 1);
    const split = u.panes(800, 400, 2, 1);
    assert.equal(split[10], 400);
    assert.equal(split[21], 400);
    assert.equal(u.focus(400, 1, 200, 200, 0, 0, 8), 5);
    u.input(11);
    const overlay = u.panes(800, 400, 2, 1);
    assert.equal(overlay[10], 800);
    assert.equal(overlay[21], 0);
    assert.equal(overlay[27], 0.4);
    assert.ok(overlay[29] > overlay[17]);
    assert.deepEqual([...l.room.ray(400, 200, { left: 0, top: 0, width: 800, height: 400 })], [0, 0]);
    assert.deepEqual([...l.room.wallHit({ x: 0.3, y: 0.25 })], [180, 450]);
    assert.equal(l.styles[1].color, "#197fb1");
});
test("All twelve authored SVG fixtures retain source geometry and centered standards", () => {
    const l = lab();
    const counts = [1, 1, 1, 23, 7, 64, 430, 2, 2, 95, 24, 12];
    counts.forEach((n, i) => {
        const file = readFileSync("slides/" + String(i + 1).padStart(2, "0") + ".svg");
        const { paths, pixels } = l.fixture(i, file);
        assert.equal(paths.length, 209 * n);
        assert.ok(paths.every(Number.isFinite));
        assert.equal(pixels[3], 255);
        if (i < 3) assert.deepEqual([...paths.slice(4, 6)], [300, 300]);
    });
    assert.throws(
        () => l.fixture(0, Buffer.from('<ellipse transform="translate(4 9)" />')),
        /Invalid slide/,
    );
});
test("Title response follows the contact and respects reduced motion", () => {
    const { title } = lab();
    for (let i = 0; i < 760; i++) title.pixels[4 * (60 * 760 + i) + 3] = 255;
    assert.equal(title.init(), 15);
    title.start(0, false);
    const now = performance.now();
    assert.equal(title.frame(now + 250), 1);
    const wet = (x) => {
        for (let y = 61; y < 256; y++)
            for (let i = x; i < x + 38; i++) if (title.pixels[4 * (y * 760 + i) + 3]) return true;
        return false;
    };
    assert.ok(wet(0));
    assert.ok(!wet(720));
    title.start(1, true);
    assert.equal(title.frame(performance.now()), 1400);
    assert.ok(wet(720));
    assert.equal(title.frame(performance.now() + 1500), 0);
    assert.ok(!wet(720));
});
test("Trial drag moves the camera without saving it or selecting a mark", () => {
    const { trial: t } = lab();
    t.command(0, 43, 0, 1);
    t.draw(600, 600, 5);
    const before = t.state[6];
    t.command(15, 90, 50, 12);
    t.command(16, 140, 50, 15);
    assert.notEqual(t.state[6], before);
    assert.equal(t.command(17, 140, 50, 20), 0);
    assert.equal(t.state[2], 0);
    assert.equal(t.command(4, 2, 0, 21), 1);
    assert.equal(t.state[128], 1);
    assert.equal(t.command(5, 0, 0, 22), 1);
    assert.equal(t.state[129], 1);
});

test("A failed combined restore preserves the journal and current exercise", () => {
    const l = lab();
    l.trial.command(0, 15);
    l.edit(3, 5, 6);
    const original = l.snapshot();
    assert.throws(
        () => l.restore({ ...original, entries: [], reconstruction: [1, 1, 0, 0, 0, 1] }),
        /Invalid exercise/,
    );
    assert.deepEqual(l.snapshot(), original);
    const other = lab();
    other.trial.command(0, 94);
    assert.throws(() => l.restore({ ...other.snapshot(), entries: [1, 1, 0, 0, 0, 0, 2] }));
    assert.deepEqual(l.snapshot(), original);
    l.restore({ version: 1, entries: [], slide: 1, compare: 0 });
    assert.equal(l.snapshot().reconstruction, undefined);
});

test("Blood projects the selected case, partner and exercise controls", () => {
    const l = lab();
    const panel = (...args) =>
        Object.fromEntries(
            Array.from(l.controls.panel(...args), ([key, prop, n, line]) => [key, prop ? n : line]),
        );
    const linked = panel(3, 3, 5);
    assert.equal(linked["#fileReport"], "Report S4");
    assert.equal(linked["#historyLabel"], "Case activity (5)");
    assert.equal(linked["#paired"], 0);
    assert.equal(panel(1)["#paired"], 1);
    assert.equal(panel(1)["#history"], "No activity yet.");
    l.trial.command(0, 42);
    assert.equal(panel()["#check"], 1);
    l.trial.command(4, 3);
    assert.equal(panel()["#check"], 0);
    assert.equal(panel()["#choices button"], 3);
});

test("Paper, JSON and history share exclusions without rounding saved coordinates", () => {
    const l = lab(),
        notes = ["", "tape 🔍", "line\ntwo"];
    l.select(20);
    assert.equal(l.document(3, notes), "No marks recorded.");
    l.edit(4, 1.125, 5, 0, 0, 1);
    l.edit(7, 0, 0, 0, 0, 2);
    const r = l.document(1, notes);
    assert.deepEqual(r.dimensions, [600, 600]);
    assert.equal(r.trainingCase.name, l.files[2].name);
    assert.equal(r.source.title, l.photos[7].title);
    assert.equal(r.note, notes[2]);
    assert.equal(r.annotations.length, 1);
    assert.deepEqual(r.annotations[0].start, [1.125, 5]);
    assert.equal(r.annotations[0].width, undefined);
    assert.equal(
        l.document(3, notes),
        "Recorded marks (1)\n1. " + r.annotations[0].observation + "\nExaminer note — " + notes[2],
    );
    const history = l.document(2, notes, 21);
    assert.match(history[0], /^#2 .*line\ntwo$/);
    assert.match(history[1], /^#1 .*tape 🔍$/);
    l.select(1);
    l.edit(1, 50, 50, 150, 150, 20);
    const standard = l.document(1, notes);
    assert.deepEqual(standard.annotations[0].end, [150, 150]);
    assert.equal(standard.annotations[0].width, 20);
    assert.equal(standard.trainingCase, null);
    assert.equal(standard.source, undefined);
});

test("A download excludes abandoned notes and keeps reused references intact", () => {
    const l = lab(),
        notes = ["", "shared", "abandoned", "active"];
    l.select(20);
    const note = (n) => l.edit(7, 0, 0, 0, 0, n);
    note(3);
    note(1);
    note(3);
    note(2);
    l.edit(9);
    const before = l.snapshot(),
        saved = l.snapshot(notes);
    assert.deepEqual(saved.notes, ["", "active", "shared"]);
    assert.deepEqual(
        saved.entries.filter((_, i) => i % 7 === 6),
        [1, 2, 1],
    );
    assert.deepEqual(l.snapshot(), before);
    assert.throws(() => l.snapshot([""]));
    l.edit(10);
    assert.equal(l.document(1, notes).note, "abandoned");
    l.restore(saved);
    assert.equal(l.document(1, saved.notes).note, "active");
    assert.equal(l.document(2, saved.notes).length, 3);
});
test("Autosave stays paused through ordinary edits until explicit recovery", () => {
    const l = lab();
    assert.equal(l.storage(0), 1);
    l.storage(1);
    l.edit(3, 100, 120);
    assert.equal(l.storage(0), 0);
    assert.equal(l.storage(3, 32000001), 0);
    assert.equal(l.storage(3, 32000000), 1);
    assert.equal(l.storage(0), 0);
    assert.equal(l.storage(2, 5), 0);
    assert.equal(l.storage(0), 1);
    assert.equal(l.storage(2, 2), 2);
});

test("Blood routes shortcuts, lights and synchronized stations without DOM state", () => {
    const { room, controls: u } = lab();
    assert.deepEqual(u.key(5, false, false, true, false, false, true).slice(0, 2), [5, 4]);
    assert.equal(u.key(7, false, false, true, true, false, true)[0], 0);
    assert.equal(u.key(7, false, false, true, true, true, true)[0], 1);
    assert.deepEqual([...u.hint(9, 380, 836, 390, 844)], [245, 796]);
    u.command(9, 0, true);
    assert.equal(room.state[10], 1);
    assert.equal(u.state[29], 10);
    u.command(9, 0, true);
    assert.equal(room.state[10], 0);
    assert.equal(u.state[29], 11);
    u.command(5, 0, true);
    assert.equal(room.onWall(), true);
    assert.equal(u.hint(9, 380, 836, 390, 844), undefined);
    u.command(1, 0, true);
    assert.equal(room.onWall(), false);
    assert.deepEqual(u.key(1, true, true, false, false, false, true), [4, 1, 10]);
    assert.equal(u.key(1, true, false, false, false, false, true)[0], 0);
});
